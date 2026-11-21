// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The embedded time zone database: its index, every zone in it, and its
//! agreement with the system files when they are the same tzdata version.
#![cfg(feature = "embedded-tzdb")]

#[macro_use]
mod common;
mod zone_support;

use std::collections::HashSet;
use std::path::Path;
use xtime::{IanaZone, Settings, SettingsOverride, TzDataSource, TzSource, Zone};
use zone_support::{assert_zone_sane, blob, utc_ms};

fn embedded() -> xtime::SettingsGuard {
    Settings::scoped(SettingsOverride::new().tz_source(TzSource::Embedded))
}

#[test]
fn header_and_version() {
    let db = blob::read();
    assert_eq!(Some(db.version.as_str()), xtime::TZDB_VERSION);
    // A tzdata version is a year and a letter.
    let (year, letter) = db.version.split_at(4);
    assert!(year.parse::<u32>().unwrap() >= 2026, "{}", db.version);
    assert!(letter.bytes().all(|b| b.is_ascii_lowercase()) && !letter.is_empty());
    // About 0.3 MB.
    assert!(blob::BYTES.len() < 400_000, "{} bytes", blob::BYTES.len());
}

#[test]
fn index_is_sorted_unique_and_complete() {
    let db = blob::read();
    assert!(db.names.len() >= 590, "{} names", db.names.len());
    for pair in db.names.windows(2) {
        assert!(
            pair[0].0.to_ascii_lowercase() < pair[1].0.to_ascii_lowercase(),
            "{} then {}",
            pair[0].0,
            pair[1].0
        );
    }
    // Every block is used, and no two blocks are equal.
    let used: HashSet<usize> = db.names.iter().map(|(_, block)| *block).collect();
    assert_eq!(used.len(), db.blocks.len());
    let distinct: HashSet<&[u8]> = db.blocks.iter().copied().collect();
    assert_eq!(distinct.len(), db.blocks.len());
    // Names that must be there, old spellings included.
    let names: HashSet<&str> = db.names.iter().map(|(n, _)| n.as_str()).collect();
    for name in [
        "UTC",
        "Etc/UTC",
        "GMT",
        "Etc/GMT+12",
        "Etc/GMT-14",
        "EST5EDT",
        "America/New_York",
        "America/Argentina/Buenos_Aires",
        "America/Indiana/Indianapolis",
        "Europe/Paris",
        "Europe/London",
        "Asia/Kolkata",
        "Asia/Calcutta",
        "Asia/Tokyo",
        "Australia/Lord_Howe",
        "Australia/Sydney",
        "Pacific/Apia",
        "Pacific/Kiritimati",
        "Africa/Cairo",
        "Antarctica/Troll",
        "US/Eastern",
        "US/Pacific",
        "Europe/Kiev",
        "Europe/Kyiv",
    ] {
        assert!(names.contains(name), "{name} is missing");
    }
    // Nothing that is not a zone.
    for name in &names {
        let lower = name.to_ascii_lowercase();
        assert!(
            !lower.starts_with("posix/") && !lower.starts_with("right/"),
            "{name}"
        );
        assert!(lower != "localtime" && lower != "posixrules", "{name}");
        assert!(!lower.contains(".."), "{name}");
        assert!(
            name.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._+-".contains(&b)),
            "{name}"
        );
    }
}

#[test]
fn every_block_parses_and_is_sane() {
    let db = blob::read();
    for (i, block) in db.blocks.iter().enumerate() {
        let name = &db.names.iter().find(|(_, b)| *b == i).unwrap().0;
        // Stored slim: version 2+, empty 32-bit block.
        assert_eq!(&block[..4], b"TZif", "{name}");
        assert!(matches!(block[4], b'2' | b'3' | b'4'), "{name}");
        assert_eq!(
            &block[20..44],
            &[
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1
            ],
            "{name}"
        );
        assert_eq!(&block[51..55], b"TZif", "{name}");
        let zone = IanaZone::from_tzif_bytes(name, block)
            .unwrap_or_else(|e| panic!("{name} does not parse: {e:?}"));
        assert_zone_sane(&zone, name);
    }
}

#[test]
fn every_name_resolves_through_the_public_api() {
    let _scope = embedded();
    let db = blob::read();
    let probes = [
        utc_ms(1800, 1, 1, 0, 0, 0),
        utc_ms(1950, 6, 1, 0, 0, 0),
        utc_ms(2020, 1, 15, 0, 0, 0),
        utc_ms(2020, 7, 15, 0, 0, 0),
        utc_ms(2100, 7, 15, 0, 0, 0),
    ];
    for (name, block) in &db.names {
        let zone = IanaZone::create(name).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(zone.name(), *name);
        assert_eq!(zone.source(), TzDataSource::Embedded);
        assert_eq!(
            IanaZone::normalize_zone(&name.to_ascii_uppercase()).as_deref(),
            Some(name.as_str())
        );
        assert!(IanaZone::is_valid_zone(&name.to_ascii_lowercase()));
        // The zone served is the block the index points to.
        let direct = IanaZone::from_tzif_bytes(name, db.blocks[*block]).unwrap();
        for ts in probes {
            assert_eq!(
                zone.offset_seconds(ts),
                direct.offset_seconds(ts),
                "{name} at {ts}"
            );
        }
    }
}

#[test]
fn aliases_share_their_target() {
    let db = blob::read();
    for (alias, target) in [
        ("Asia/Calcutta", "Asia/Kolkata"),
        ("US/Eastern", "America/New_York"),
        ("Europe/Kiev", "Europe/Kyiv"),
        ("UTC", "Etc/UTC"),
        ("GB", "Europe/London"),
        ("Japan", "Asia/Tokyo"),
    ] {
        assert!(
            std::ptr::eq(db.tzif(alias), db.tzif(target)),
            "{alias} and {target} must share one block"
        );
    }
}

/// The part of a TZif file from its second header on.
fn wide_part(bytes: &[u8]) -> &[u8] {
    let count = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let (isut, isstd, leap, time, typ, chars) = (
        count(20),
        count(24),
        count(28),
        count(32),
        count(36),
        count(40),
    );
    &bytes[44 + time * 5 + typ * 6 + chars + leap * 8 + isstd + isut..]
}

#[test]
fn matches_the_system_files_of_the_same_version() {
    let root = Path::new("/usr/share/zoneinfo");
    let system_version = std::fs::read_to_string(root.join("tzdata.zi"))
        .ok()
        .and_then(|text| {
            text.lines()
                .next()
                .and_then(|l| l.strip_prefix("# version "))
                .map(|v| v.trim().to_string())
        });
    let db = blob::read();
    if system_version.as_deref() != Some(db.version.as_str()) {
        println!(
            "skipped: system tzdata is {system_version:?}, embedded is {}",
            db.version
        );
        return;
    }
    let mut compared = 0;
    for (name, block) in &db.names {
        let Ok(bytes) = std::fs::read(root.join(name)) else {
            // An alias this system does not install.
            continue;
        };
        assert_eq!(
            wide_part(&bytes),
            wide_part(db.blocks[*block]),
            "{name} differs from the system file"
        );
        compared += 1;
    }
    assert!(compared > 400, "only {compared} zones compared");

    // And through the public API: both sources answer alike.
    let system =
        Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(root.to_path_buf())));
    let from_system: Vec<IanaZone> = ["America/New_York", "Europe/Paris", "Pacific/Apia"]
        .iter()
        .map(|n| IanaZone::create(n).unwrap())
        .collect();
    drop(system);
    let _scope = embedded();
    let mut rng = common::Rng::from_env();
    for zone in from_system {
        assert_eq!(zone.source(), TzDataSource::System);
        let other = IanaZone::create(&zone.name()).unwrap();
        assert_eq!(other.source(), TzDataSource::Embedded);
        for _ in 0..2000 {
            let ts = rng.range_i64(utc_ms(1800, 1, 1, 0, 0, 0), utc_ms(2200, 1, 1, 0, 0, 0));
            assert_eq!(
                zone.offset_seconds(ts),
                other.offset_seconds(ts),
                "{} at {ts}, seed {}",
                zone.name(),
                rng.seed()
            );
        }
    }
}

/// Review finding 2 (zones): every zone, through both sources, gives the
/// same answers. This is the one test that drives the system-file reader
/// over the whole database while the embedded data is there to compare
/// with.
#[test]
fn every_zone_agrees_between_the_embedded_and_the_system_source() {
    let root = Path::new("/usr/share/zoneinfo");
    let system_version = std::fs::read_to_string(root.join("tzdata.zi"))
        .ok()
        .and_then(|text| {
            text.lines()
                .next()
                .and_then(|l| l.strip_prefix("# version "))
                .map(|v| v.trim().to_string())
        });
    let db = blob::read();
    if system_version.as_deref() != Some(db.version.as_str()) {
        println!(
            "skipped: system tzdata is {system_version:?}, embedded is {}",
            db.version
        );
        return;
    }
    let load = |source: TzSource, name: &str| {
        let _scope = Settings::scoped(SettingsOverride::new().tz_source(source));
        IanaZone::create(name)
    };
    let from = utc_ms(1800, 1, 1, 0, 0, 0);
    let to = utc_ms(2200, 1, 1, 0, 0, 0);
    let mut rng = common::Rng::from_env();
    let mut compared = 0usize;
    let mut not_installed = 0usize;
    for (name, _) in &db.names {
        let embedded = load(TzSource::Embedded, name).unwrap();
        assert_eq!(embedded.source(), TzDataSource::Embedded, "{name}");
        let system = match load(TzSource::Dir(root.to_path_buf()), name) {
            Ok(zone) => zone,
            Err(e) => {
                // An old name this system does not install: the only
                // acceptable reason is that the file is not there.
                assert!(!root.join(name).exists(), "{name}: {e:?}");
                not_installed += 1;
                continue;
            }
        };
        assert_eq!(system.source(), TzDataSource::System, "{name}");
        assert_eq!(system.name(), embedded.name());
        // `TzSource::System` and `TzSource::Auto` read the same file
        // (unless TZDIR points somewhere else).
        if std::env::var_os("TZDIR").is_none() {
            for source in [TzSource::System, TzSource::Auto] {
                let other = load(source.clone(), name).unwrap();
                assert_eq!(other.source(), TzDataSource::System, "{name} {source:?}");
                assert!(other.equals(&system), "{name} {source:?}");
            }
        }
        // Same data, so the zones are equal whatever their origin.
        assert!(system.equals(&embedded), "{name}");
        // Every year from 1800 to 2200 at a random instant, the ends of
        // the time line, and the local times around each sample.
        let mut samples = vec![
            i64::MIN,
            -zone_support::MAX_TS,
            0,
            zone_support::MAX_TS,
            i64::MAX,
        ];
        for year in 1800..2200 {
            let start = utc_ms(year, 1, 1, 0, 0, 0);
            samples.push(rng.range_i64(start, utc_ms(year + 1, 1, 1, 0, 0, 0) - 1));
        }
        for _ in 0..50 {
            samples.push(rng.range_i64(from, to));
        }
        for ts in samples {
            let offset = embedded.offset_seconds(ts);
            assert_eq!(
                system.offset_seconds(ts),
                offset,
                "{name} at {ts}, seed {}",
                rng.seed()
            );
            if (from..to).contains(&ts) {
                let local = ts + i64::from(offset) * 1000;
                assert_eq!(
                    system.resolve_local(local),
                    embedded.resolve_local(local),
                    "{name} local {local}, seed {}",
                    rng.seed()
                );
                assert_eq!(
                    system.offset_name(
                        ts,
                        xtime::OffsetNameFormat::Short,
                        &xtime::Locale::resolve("en-US")
                    ),
                    embedded.offset_name(
                        ts,
                        xtime::OffsetNameFormat::Short,
                        &xtime::Locale::resolve("en-US")
                    ),
                    "{name} at {ts}"
                );
            }
        }
        compared += 1;
    }
    println!("{compared} zones compared, {not_installed} not installed on this system");
    assert!(compared > 400, "only {compared} zones compared");
    // And the other way round: nothing the system offers is missing from
    // the embedded database.
    let system_names = {
        let _scope =
            Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(root.to_path_buf())));
        xtime::Info::available_zones()
    };
    assert!(
        system_names.len() > 400,
        "{} system zones",
        system_names.len()
    );
    for name in system_names {
        assert!(
            load(TzSource::Embedded, &name).is_ok(),
            "{name} is on the system but not embedded"
        );
    }
}
