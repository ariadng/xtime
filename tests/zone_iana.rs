// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! IANA zones against known offsets (real tzdata, as Luxon reports them).

#[macro_use]
mod common;
mod zone_support;

use xtime::{
    ErrorKind, IanaZone, LocalResolution, Locale, OffsetNameFormat, OffsetStyle, TimeZone, Zone,
    ZoneKind,
};
use zone_support::{MAX_TS, utc_ms};

const H: i32 = 3600;

fn zone(name: &str) -> IanaZone {
    IanaZone::create(name).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// The offset in seconds at a UTC civil time.
fn at(z: &IanaZone, y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> i32 {
    z.offset_seconds(utc_ms(y, mo, d, h, mi, s))
}

#[test]
fn new_york_dst_2020() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let ny = zone("America/New_York");
    assert_eq!(ny.kind(), ZoneKind::Iana);
    assert_eq!(ny.name(), "America/New_York");
    assert_eq!(ny.iana_name(), "America/New_York");
    assert!(!ny.is_universal());
    assert!(ny.is_valid());
    assert_eq!(ny.source(), common::test_tz_data_source());
    // Spring forward at 2020-03-08T07:00:00Z.
    assert_eq!(at(&ny, 2020, 3, 8, 6, 59, 59), -5 * H);
    assert_eq!(at(&ny, 2020, 3, 8, 7, 0, 0), -4 * H);
    // Fall back at 2020-11-01T06:00:00Z.
    assert_eq!(at(&ny, 2020, 11, 1, 5, 59, 59), -4 * H);
    assert_eq!(at(&ny, 2020, 11, 1, 6, 0, 0), -5 * H);
    // Luxon's offset() in minutes.
    assert_eq!(ny.offset(common::FIXED_NOW), -240.0);
    assert_eq!(ny.offset(utc_ms(2020, 1, 15, 12, 0, 0)), -300.0);
    assert_eq!(
        ny.format_offset(common::FIXED_NOW, OffsetStyle::Short),
        "-04:00"
    );
    assert_eq!(
        ny.format_offset(common::FIXED_NOW, OffsetStyle::Narrow),
        "-4"
    );
    assert_eq!(
        ny.format_offset(common::FIXED_NOW, OffsetStyle::Techie),
        "-0400"
    );
    // Milliseconds just before a transition belong to the old offset.
    assert_eq!(ny.offset_seconds(utc_ms(2020, 3, 8, 7, 0, 0) - 1), -5 * H);
}

#[test]
fn new_york_history() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let ny = zone("America/New_York");
    // Local mean time until 1883-11-18T17:00:00Z: -4:56:02.
    assert_eq!(at(&ny, 1800, 1, 1, 0, 0, 0), -17_762);
    assert_eq!(
        ny.offset(utc_ms(1800, 1, 1, 0, 0, 0)),
        -296.033_333_333_333_36
    );
    assert_eq!(at(&ny, 1883, 11, 18, 16, 59, 59), -17_762);
    assert_eq!(at(&ny, 1883, 11, 18, 17, 0, 0), -5 * H);
    assert_eq!(at(&ny, 1, 1, 1, 0, 0, 0), -17_762);
    assert_eq!(ny.offset_seconds(-MAX_TS), -17_762);
    // War time, 1942 to 1945: daylight time all year.
    assert_eq!(at(&ny, 1943, 1, 15, 12, 0, 0), -4 * H);
    // 1974 began daylight time on January 6.
    assert_eq!(at(&ny, 1974, 1, 10, 12, 0, 0), -4 * H);
    // Before 2007 the change was in April and October.
    assert_eq!(at(&ny, 2006, 3, 20, 12, 0, 0), -5 * H);
    assert_eq!(at(&ny, 2007, 3, 20, 12, 0, 0), -4 * H);
}

#[test]
fn paris() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let paris = zone("Europe/Paris");
    assert_eq!(at(&paris, 2020, 1, 1, 0, 0, 0), H);
    assert_eq!(at(&paris, 2020, 7, 1, 0, 0, 0), 2 * H);
    // Both changes are at 01:00 UTC.
    assert_eq!(at(&paris, 2020, 3, 29, 0, 59, 59), H);
    assert_eq!(at(&paris, 2020, 3, 29, 1, 0, 0), 2 * H);
    assert_eq!(at(&paris, 2020, 10, 25, 0, 59, 59), 2 * H);
    assert_eq!(at(&paris, 2020, 10, 25, 1, 0, 0), H);
    // The epoch: CET, no daylight time in 1970.
    assert_eq!(paris.offset(0), 60.0);
    // Paris mean time before 1911: +0:09:21.
    assert_eq!(at(&paris, 1800, 1, 1, 0, 0, 0), 561);
    assert_eq!(at(&paris, 1900, 1, 1, 0, 0, 0), 561);
    // Occupation: Central European Summer Time in winter 1941.
    assert_eq!(at(&paris, 1941, 1, 15, 0, 0, 0), 2 * H);
}

#[test]
fn kolkata() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let kolkata = zone("Asia/Kolkata");
    assert_eq!(at(&kolkata, 2020, 1, 1, 0, 0, 0), 19_800);
    assert_eq!(at(&kolkata, 2020, 7, 1, 0, 0, 0), 19_800);
    assert_eq!(kolkata.offset(common::FIXED_NOW), 330.0);
    assert_eq!(
        kolkata.format_offset(common::FIXED_NOW, OffsetStyle::Short),
        "+05:30"
    );
    // Local mean time +5:53:28 until 1854.
    assert_eq!(at(&kolkata, 1800, 1, 1, 0, 0, 0), 21_208);
    // Madras time +5:21:10 around 1900.
    assert_eq!(at(&kolkata, 1900, 1, 1, 0, 0, 0), 19_270);
    // War time +6:30 in 1943.
    assert_eq!(at(&kolkata, 1943, 1, 1, 0, 0, 0), 23_400);
    // The old spelling is the same zone under its own name.
    if !common::backward_names_available() {
        println!("skipped: the old zone names are not installed");
        return;
    }
    let calcutta = zone("Asia/Calcutta");
    assert_eq!(calcutta.name(), "Asia/Calcutta");
    assert_eq!(at(&calcutta, 2020, 1, 1, 0, 0, 0), 19_800);
    assert!(!calcutta.equals(&kolkata));
}

#[test]
fn lord_howe_half_hour_dst() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let lh = zone("Australia/Lord_Howe");
    assert_eq!(at(&lh, 2020, 1, 15, 0, 0, 0), 11 * H);
    assert_eq!(at(&lh, 2020, 7, 15, 0, 0, 0), 10 * H + 1800);
    // Daylight time ends 2020-04-05 02:00 (+11:00) = 2020-04-04T15:00:00Z.
    assert_eq!(at(&lh, 2020, 4, 4, 14, 59, 59), 11 * H);
    assert_eq!(at(&lh, 2020, 4, 4, 15, 0, 0), 10 * H + 1800);
    // It starts 2020-10-04 02:00 (+10:30) = 2020-10-03T15:30:00Z.
    assert_eq!(at(&lh, 2020, 10, 3, 15, 29, 59), 10 * H + 1800);
    assert_eq!(at(&lh, 2020, 10, 3, 15, 30, 0), 11 * H);
    // The overlap is half an hour: 01:30 to 02:00 happens twice.
    let local = utc_ms(2020, 4, 5, 1, 45, 0);
    assert_eq!(
        lh.resolve_local(local),
        LocalResolution::Ambiguous {
            earlier: (local - 39_600_000, 39_600),
            later: (local - 37_800_000, 37_800),
        }
    );
    assert!(matches!(
        lh.resolve_local(utc_ms(2020, 4, 5, 1, 29, 59)),
        LocalResolution::Unique { offset: 39_600, .. }
    ));
    assert!(matches!(
        lh.resolve_local(utc_ms(2020, 4, 5, 2, 0, 0)),
        LocalResolution::Unique { offset: 37_800, .. }
    ));
    // The gap is half an hour too: 02:00 to 02:30 does not exist.
    assert_eq!(
        lh.resolve_local(utc_ms(2020, 10, 4, 2, 15, 0)),
        LocalResolution::Gap {
            offset_before: 37_800,
            offset_after: 39_600
        }
    );
    assert!(matches!(
        lh.resolve_local(utc_ms(2020, 10, 4, 2, 30, 0)),
        LocalResolution::Unique { offset: 39_600, .. }
    ));
}

#[test]
fn apia_skips_a_day() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let apia = zone("Pacific/Apia");
    // At 2011-12-30T10:00:00Z the zone moved across the date line.
    assert_eq!(at(&apia, 2011, 12, 30, 9, 59, 59), -10 * H);
    assert_eq!(at(&apia, 2011, 12, 30, 10, 0, 0), 14 * H);
    // The whole local day 2011-12-30 does not exist.
    for hour in [0, 6, 12, 18, 23] {
        assert_eq!(
            apia.resolve_local(utc_ms(2011, 12, 30, hour, 30, 0)),
            LocalResolution::Gap {
                offset_before: -10 * H,
                offset_after: 14 * H
            },
            "hour {hour}"
        );
    }
    let last = utc_ms(2011, 12, 29, 23, 59, 59);
    assert_eq!(
        apia.resolve_local(last),
        LocalResolution::Unique {
            ts: utc_ms(2011, 12, 30, 9, 59, 59),
            offset: -10 * H
        }
    );
    let first = utc_ms(2011, 12, 31, 0, 0, 0);
    assert_eq!(
        apia.resolve_local(first),
        LocalResolution::Unique {
            ts: utc_ms(2011, 12, 30, 10, 0, 0),
            offset: 14 * H
        }
    );
    // Samoa dropped daylight time in 2021.
    assert_eq!(at(&apia, 2020, 1, 15, 0, 0, 0), 14 * H);
    assert_eq!(at(&apia, 2022, 1, 15, 0, 0, 0), 13 * H);
    assert_eq!(at(&apia, 2100, 1, 15, 0, 0, 0), 13 * H);
}

#[test]
fn local_time_resolution_in_new_york() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let ny = zone("America/New_York");
    // 02:30 on 2020-03-08 does not exist.
    assert_eq!(
        ny.resolve_local(utc_ms(2020, 3, 8, 2, 30, 0)),
        LocalResolution::Gap {
            offset_before: -5 * H,
            offset_after: -4 * H
        }
    );
    assert_eq!(
        ny.resolve_local(utc_ms(2020, 3, 8, 1, 59, 59) + 999),
        LocalResolution::Unique {
            ts: utc_ms(2020, 3, 8, 6, 59, 59) + 999,
            offset: -5 * H
        }
    );
    assert_eq!(
        ny.resolve_local(utc_ms(2020, 3, 8, 3, 0, 0)),
        LocalResolution::Unique {
            ts: utc_ms(2020, 3, 8, 7, 0, 0),
            offset: -4 * H
        }
    );
    // 01:30 on 2020-11-01 happens twice.
    assert_eq!(
        ny.resolve_local(utc_ms(2020, 11, 1, 1, 30, 0)),
        LocalResolution::Ambiguous {
            earlier: (utc_ms(2020, 11, 1, 5, 30, 0), -4 * H),
            later: (utc_ms(2020, 11, 1, 6, 30, 0), -5 * H),
        }
    );
    assert!(matches!(
        ny.resolve_local(utc_ms(2020, 11, 1, 0, 59, 59)),
        LocalResolution::Unique {
            offset: -14_400,
            ..
        }
    ));
    assert!(matches!(
        ny.resolve_local(utc_ms(2020, 11, 1, 2, 0, 0)),
        LocalResolution::Unique {
            offset: -18_000,
            ..
        }
    ));
    // The 1883 change from local mean time: 3 minutes 58 seconds repeat.
    assert_eq!(
        ny.resolve_local(utc_ms(1883, 11, 18, 12, 0, 0)),
        LocalResolution::Ambiguous {
            earlier: (utc_ms(1883, 11, 18, 12, 0, 0) + 17_762_000, -17_762),
            later: (utc_ms(1883, 11, 18, 17, 0, 0), -5 * H),
        }
    );
    // Far in the future the footer rule decides: 2500-03-14 is the second
    // Sunday of March 2500.
    assert_eq!(
        ny.resolve_local(utc_ms(2500, 3, 14, 2, 30, 0)),
        LocalResolution::Gap {
            offset_before: -5 * H,
            offset_after: -4 * H
        }
    );
}

#[test]
fn midnight_gaps_and_base_offset_changes() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    // Sao Paulo: daylight time began at midnight; 2018-11-04 00:00 to
    // 01:00 did not exist.
    let sp = zone("America/Sao_Paulo");
    assert_eq!(
        sp.resolve_local(utc_ms(2018, 11, 4, 0, 0, 0)),
        LocalResolution::Gap {
            offset_before: -3 * H,
            offset_after: -2 * H
        }
    );
    assert_eq!(
        sp.resolve_local(utc_ms(2018, 11, 4, 1, 0, 0)),
        LocalResolution::Unique {
            ts: utc_ms(2018, 11, 4, 3, 0, 0),
            offset: -2 * H
        }
    );
    // Brazil has had no daylight time since 2019.
    assert_eq!(at(&sp, 2020, 1, 15, 0, 0, 0), -3 * H);
    // Moscow changed its base offset from +4 to +3 on 2014-10-26.
    let moscow = zone("Europe/Moscow");
    assert_eq!(at(&moscow, 2014, 10, 25, 21, 59, 59), 4 * H);
    assert_eq!(at(&moscow, 2014, 10, 25, 22, 0, 0), 3 * H);
    assert_eq!(at(&moscow, 2020, 7, 1, 0, 0, 0), 3 * H);
    // Kiritimati: -10:40 until 1979, then -10, and across the date line
    // to +14 at the end of 1994.
    let kiritimati = zone("Pacific/Kiritimati");
    assert_eq!(at(&kiritimati, 1970, 6, 1, 0, 0, 0), -38_400);
    assert_eq!(at(&kiritimati, 1994, 6, 1, 0, 0, 0), -10 * H);
    assert_eq!(at(&kiritimati, 1995, 6, 1, 0, 0, 0), 14 * H);
    // Nepal: +5:45.
    assert_eq!(at(&zone("Asia/Kathmandu"), 2020, 1, 1, 0, 0, 0), 20_700);
    // Dublin: "negative" daylight time in the data, +1 in summer either way.
    let dublin = zone("Europe/Dublin");
    assert_eq!(at(&dublin, 2020, 1, 15, 0, 0, 0), 0);
    assert_eq!(at(&dublin, 2020, 7, 15, 0, 0, 0), H);
}

#[test]
fn far_future_uses_the_footer_rule() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let ny = zone("America/New_York");
    for year in [2038, 2100, 2500, 9999, 100_000, 275_000] {
        assert_eq!(at(&ny, year, 1, 15, 12, 0, 0), -5 * H, "January {year}");
        assert_eq!(at(&ny, year, 7, 15, 12, 0, 0), -4 * H, "July {year}");
    }
    // 2100: second Sunday of March is the 14th, first of November the 7th.
    assert_eq!(at(&ny, 2100, 3, 14, 6, 59, 59), -5 * H);
    assert_eq!(at(&ny, 2100, 3, 14, 7, 0, 0), -4 * H);
    assert_eq!(at(&ny, 2100, 11, 7, 5, 59, 59), -4 * H);
    assert_eq!(at(&ny, 2100, 11, 7, 6, 0, 0), -5 * H);
    // The largest instant (September 275760) is in daylight time.
    assert_eq!(ny.offset_seconds(MAX_TS), -4 * H);
    // Southern hemisphere.
    let sydney = zone("Australia/Sydney");
    assert_eq!(at(&sydney, 2500, 1, 15, 0, 0, 0), 11 * H);
    assert_eq!(at(&sydney, 2500, 7, 15, 0, 0, 0), 10 * H);
    let lh = zone("Australia/Lord_Howe");
    assert_eq!(at(&lh, 2500, 1, 15, 0, 0, 0), 11 * H);
    assert_eq!(at(&lh, 2500, 7, 15, 0, 0, 0), 10 * H + 1800);
    // No daylight time: one offset for ever.
    let tokyo = zone("Asia/Tokyo");
    assert_eq!(at(&tokyo, 2500, 7, 15, 0, 0, 0), 9 * H);
    assert_eq!(tokyo.offset_seconds(MAX_TS), 9 * H);
}

#[test]
fn any_instant_is_safe() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let mut rng = common::Rng::from_env();
    for name in [
        "America/New_York",
        "Australia/Lord_Howe",
        "Asia/Gaza",
        "Etc/UTC",
    ] {
        let z = zone(name);
        for ts in [
            i64::MIN,
            i64::MIN + 1,
            -MAX_TS - 1,
            MAX_TS + 1,
            i64::MAX - 1,
            i64::MAX,
        ] {
            let offset = z.offset_seconds(ts);
            assert!(offset.abs() < 26 * H, "{name} at {ts}");
            let _ = z.offset(ts);
            let _ = z.format_offset(ts, OffsetStyle::Short);
            let _ = z.resolve_local(ts);
            let _ = z.offset_name(ts, OffsetNameFormat::Short, &Locale::resolve("en-US"));
        }
        for i in 0..2000 {
            let ts = rng.any_i64();
            let offset = z.offset_seconds(ts);
            assert!(
                offset.abs() < 26 * H,
                "{name} at {ts} (seed {}, {i})",
                rng.seed()
            );
            let _ = z.resolve_local(ts);
        }
    }
}

#[test]
fn round_trip_instant_to_local_and_back() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let mut rng = common::Rng::from_env();
    let names = [
        "America/New_York",
        "Europe/Paris",
        "Asia/Kolkata",
        "Australia/Lord_Howe",
        "Pacific/Apia",
        "America/Sao_Paulo",
        "Asia/Gaza",
        "Africa/Casablanca",
        "Europe/Dublin",
        "America/Nuuk",
        "Antarctica/Troll",
        "Asia/Tehran",
        "Pacific/Chatham",
    ];
    let zones: Vec<IanaZone> = names.iter().map(|n| zone(n)).collect();
    let iterations = common::iters();
    for i in 0..iterations {
        let z = rng.pick(&zones);
        let ts = if rng.coin() {
            rng.range_i64(utc_ms(1850, 1, 1, 0, 0, 0), utc_ms(2150, 1, 1, 0, 0, 0))
        } else {
            rng.range_i64(-MAX_TS, MAX_TS)
        };
        let offset = z.offset_seconds(ts);
        let local = ts + i64::from(offset) * 1000;
        let context = format!("{} at {ts} (seed {}, iteration {i})", z.name(), rng.seed());
        match z.resolve_local(local) {
            LocalResolution::Unique { ts: t, offset: o } => {
                assert_eq!((t, o), (ts, offset), "{context}");
            }
            LocalResolution::Ambiguous { earlier, later } => {
                assert!(earlier.0 < later.0, "{context}");
                assert!(
                    earlier == (ts, offset) || later == (ts, offset),
                    "{context}"
                );
                assert_eq!(z.offset_seconds(earlier.0), earlier.1, "{context}");
                assert_eq!(z.offset_seconds(later.0), later.1, "{context}");
            }
            LocalResolution::Gap { .. } => panic!("{context}: a real instant fell in a gap"),
        }
    }
}

#[test]
fn gaps_are_real_gaps() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    // Walk two years of local time in 10-minute steps: a gap is exactly a
    // local time no instant maps to, with a larger offset after it.
    for name in [
        "America/New_York",
        "Australia/Lord_Howe",
        "Europe/Dublin",
        "America/Nuuk",
    ] {
        let z = zone(name);
        let mut local = utc_ms(2023, 1, 1, 0, 0, 0);
        let end = utc_ms(2025, 1, 1, 0, 0, 0);
        let (mut gaps, mut overlaps) = (0, 0);
        while local < end {
            match z.resolve_local(local) {
                LocalResolution::Unique { ts, offset } => {
                    assert_eq!(z.offset_seconds(ts), offset, "{name} at {local}");
                }
                LocalResolution::Ambiguous { earlier, later } => {
                    assert_eq!(z.offset_seconds(earlier.0), earlier.1, "{name} at {local}");
                    assert_eq!(z.offset_seconds(later.0), later.1, "{name} at {local}");
                    assert!(earlier.1 > later.1, "{name} at {local}");
                    overlaps += 1;
                }
                LocalResolution::Gap {
                    offset_before,
                    offset_after,
                } => {
                    assert!(offset_after > offset_before, "{name} at {local}");
                    for offset in [offset_before, offset_after] {
                        let ts = local - i64::from(offset) * 1000;
                        assert_ne!(z.offset_seconds(ts), offset, "{name} at {local}");
                    }
                    gaps += 1;
                }
            }
            local += 600_000;
        }
        assert!(
            gaps >= 4 && overlaps >= 4,
            "{name}: {gaps} gaps, {overlaps} overlaps"
        );
    }
}

#[test]
fn names_are_case_insensitive_and_canonical() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    assert_eq!(zone("america/new_york").name(), "America/New_York");
    assert_eq!(zone("AMERICA/NEW_YORK").name(), "America/New_York");
    assert_eq!(
        zone("america/argentina/buenos_aires").name(),
        "America/Argentina/Buenos_Aires"
    );
    assert_eq!(zone("utc").name(), "UTC");
    assert_eq!(zone("etc/gmt+5").name(), "Etc/GMT+5");
    assert_eq!(
        IanaZone::normalize_zone("europe/paris").as_deref(),
        Some("Europe/Paris")
    );
    assert_eq!(IanaZone::normalize_zone("Fantasia/Castle"), None);
    assert_eq!(IanaZone::normalize_zone(""), None);
    // Luxon's validity table.
    for name in [
        "America/New_York",
        "america/new_york",
        "UTC",
        "EST",
        "EST5EDT",
        "Etc/GMT-14",
    ] {
        assert!(IanaZone::is_valid_zone(name), "{name}");
    }
    if common::backward_names_available() {
        for name in ["Asia/Calcutta", "US/Eastern"] {
            assert!(IanaZone::is_valid_zone(name), "{name}");
        }
    }
    for name in [
        "Fantasia/Castle",
        "Z",
        "",
        "America",
        "America/",
        "New_York",
        "+05:00",
        "UTC+5",
    ] {
        assert!(!IanaZone::is_valid_zone(name), "{name}");
    }
    // POSIX-style Etc zones have the sign the other way round.
    assert_eq!(zone("Etc/GMT+5").offset_seconds(0), -5 * H);
    assert_eq!(zone("Etc/GMT-14").offset_seconds(0), 14 * H);
    assert_eq!(zone("EST").offset_seconds(common::FIXED_NOW), -5 * H);
    assert_eq!(zone("EST5EDT").offset_seconds(common::FIXED_NOW), -4 * H);
    assert_eq!(zone("UTC").offset_seconds(common::FIXED_NOW), 0);
}

#[test]
fn unknown_zones_are_errors_with_luxon_wording() {
    let _guard = common::zoned_ctx();
    common::assert_invalid(
        IanaZone::create("Fantasia/Castle"),
        "unsupported zone",
        Some("the zone \"Fantasia/Castle\" is not supported"),
    );
    common::assert_err_kind(
        TimeZone::iana("Fantasia/Castle"),
        ErrorKind::UnsupportedZone,
    );
    common::assert_err_kind(
        TimeZone::parse("Fantasia/Castle"),
        ErrorKind::UnsupportedZone,
    );
    common::assert_err_kind(
        "Fantasia/Castle".parse::<TimeZone>(),
        ErrorKind::UnsupportedZone,
    );
}

#[test]
fn equality_cache_and_handles() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let a = zone("America/New_York");
    let b = zone("america/new_york");
    assert!(a.equals(&b));
    assert!(!a.equals(&zone("America/Toronto")));
    assert!(!a.equals(&TimeZone::UTC));
    // Resetting the cache changes nothing observable.
    IanaZone::reset_cache();
    let c = zone("America/New_York");
    assert!(a.equals(&c));
    assert_eq!(
        a.offset_seconds(common::FIXED_NOW),
        c.offset_seconds(common::FIXED_NOW)
    );
    // Through the generic handle.
    let handle = TimeZone::parse("europe/paris").unwrap();
    assert_eq!(handle.kind(), ZoneKind::Iana);
    assert_eq!(handle.name(), "Europe/Paris");
    assert_eq!(handle.to_string(), "Europe/Paris");
    assert_eq!(
        handle.as_iana().unwrap().source(),
        common::test_tz_data_source()
    );
    assert_eq!(handle, TimeZone::iana("Europe/Paris").unwrap());
    assert_ne!(handle, TimeZone::fixed(60).unwrap());
    assert_eq!(
        handle.resolve_local(utc_ms(2020, 3, 29, 2, 30, 0)),
        LocalResolution::Gap {
            offset_before: H,
            offset_after: 2 * H
        }
    );
    // Clones share the data and can cross threads.
    let moved = a.clone();
    let offset = std::thread::spawn(move || moved.offset_seconds(common::FIXED_NOW))
        .join()
        .unwrap();
    assert_eq!(offset, -4 * H);
}

#[test]
fn offset_names_come_from_the_zone_data() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let ny = zone("America/New_York");
    let locale = Locale::resolve("en-US");
    // Whatever the wording, a name is always available and never empty.
    for format in [OffsetNameFormat::Short, OffsetNameFormat::Long] {
        for ts in [
            common::FIXED_NOW,
            utc_ms(2020, 1, 15, 0, 0, 0),
            utc_ms(1800, 1, 1, 0, 0, 0),
        ] {
            let name = ny.offset_name(ts, format, &locale).unwrap();
            assert!(!name.is_empty());
        }
    }
}

#[test]
fn concurrent_lookups() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let names = [
        "America/New_York",
        "Europe/Paris",
        "Asia/Kolkata",
        "Pacific/Apia",
    ];
    let threads: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                let _scope = common::zoned_ctx();
                for round in 0..200 {
                    let name = names[(i + round) % names.len()];
                    let z = IanaZone::create(name).unwrap();
                    assert_eq!(z.name(), name);
                    if round % 50 == 0 {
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
