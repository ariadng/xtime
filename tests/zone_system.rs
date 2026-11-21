// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The system zone through the public API. Detection from hostile `TZ`
//! values, links and files is covered by the unit tests of
//! `src/zone/system.rs`, which can inject them without touching the
//! process environment.

mod common;
mod zone_support;

use xtime::{
    IanaZone, LocalResolution, Locale, OffsetNameFormat, Settings, SettingsOverride, SystemZone,
    SystemZoneDetection, TimeZone, TzSource, Zone, ZoneKind,
};

#[test]
fn system_zone_basics() {
    let zone = SystemZone::instance();
    assert_eq!(zone, SystemZone);
    assert_eq!(zone.kind(), ZoneKind::System);
    assert!(!zone.is_universal());
    assert!(zone.is_valid());
    assert!(!zone.name().is_empty());
    if SystemZone::detection() == SystemZoneDetection::FallbackUtc {
        // Nothing was detected: the fixed UTC zone, which an ISO bracket
        // names `Etc/UTC`.
        assert_eq!(
            (zone.name().as_str(), zone.iana_name().as_str()),
            ("UTC", "Etc/UTC")
        );
    } else {
        assert_eq!(zone.iana_name(), zone.name());
    }
    // Every system zone equals every other, and nothing else.
    assert!(zone.equals(&SystemZone));
    assert!(zone.equals(&TimeZone::system()));
    assert!(!zone.equals(&TimeZone::UTC));
    assert_eq!(TimeZone::system(), TimeZone::parse("system").unwrap());
    assert_eq!(TimeZone::system(), TimeZone::parse("local").unwrap());
}

#[test]
fn every_source_gives_a_usable_zone() {
    let dir = zone_support::TempDir::new("system");
    for source in [
        TzSource::Auto,
        TzSource::System,
        TzSource::Embedded,
        TzSource::Dir(dir.path().to_path_buf()),
        TzSource::Dir("/nonexistent/zoneinfo".into()),
    ] {
        let _scope = Settings::scoped(SettingsOverride::new().tz_source(source.clone()));
        let zone = SystemZone::instance();
        let how = SystemZone::detection();
        // The answer is stable.
        assert_eq!(SystemZone::detection(), how, "{source:?}");
        let name = zone.name();
        assert_eq!(zone.name(), name);
        if how == SystemZoneDetection::FallbackUtc {
            assert_eq!(name, "UTC", "{source:?}");
            assert_eq!(zone.offset_seconds(common::FIXED_NOW), 0);
        }
        for ts in [i64::MIN, -1, 0, common::FIXED_NOW, i64::MAX] {
            let offset = zone.offset_seconds(ts);
            assert!(offset.abs() < 26 * 3600, "{source:?} at {ts}");
            assert_eq!(zone.offset(ts), f64::from(offset) / 60.0);
            let _ = zone.offset_name(ts, OffsetNameFormat::Short, &Locale::resolve("en-US"));
            let _ = zone.offset_name(ts, OffsetNameFormat::Long, &Locale::resolve("en-US"));
        }
        match zone.resolve_local(common::FIXED_NOW) {
            LocalResolution::Unique { ts, offset } => {
                assert_eq!(ts, common::FIXED_NOW - i64::from(offset) * 1000);
            }
            LocalResolution::Ambiguous { earlier, later } => assert!(earlier.0 < later.0),
            LocalResolution::Gap { .. } => {}
        }
    }
}

#[test]
fn reset_keeps_the_answer() {
    let _scope = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Embedded));
    let before = (SystemZone.name(), SystemZone::detection());
    IanaZone::reset_cache();
    Settings::reset_caches();
    assert_eq!((SystemZone.name(), SystemZone::detection()), before);
}

#[test]
fn concurrent_detection() {
    let threads: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                let source = if i % 2 == 0 {
                    TzSource::Embedded
                } else {
                    TzSource::Auto
                };
                let _scope = Settings::scoped(SettingsOverride::new().tz_source(source));
                let name = SystemZone.name();
                for round in 0..200 {
                    assert_eq!(SystemZone.name(), name);
                    if round % 64 == 0 {
                        IanaZone::reset_cache();
                    }
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
}
