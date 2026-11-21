// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Zones built from POSIX TZ strings (`IanaZone::from_posix_tz`). These
//! need no time zone database.

mod common;
mod zone_support;

use xtime::{
    DateTime, DateTimeOptions, Error, ErrorKind, IanaZone, IsoOptions, LocalResolution, TimeZone,
    ToZone, TzDataError, TzDataSource, Zone, ZoneKind,
};
use zone_support::{MAX_TS, assert_zone_sane, utc_ms};

const H: i32 = 3600;

fn posix(tz: &str) -> IanaZone {
    IanaZone::from_posix_tz(tz).unwrap_or_else(|e| panic!("{tz}: {e:?}"))
}

fn at(z: &IanaZone, y: i64, mo: i64, d: i64, h: i64, mi: i64) -> i32 {
    z.offset_seconds(utc_ms(y, mo, d, h, mi, 0))
}

#[test]
fn fixed_offsets() {
    for (tz, offset) in [
        ("UTC0", 0),
        ("EST5", -5 * H),
        ("EST+5", -5 * H),
        ("JST-9", 9 * H),
        ("<+0530>-5:30", 19_800),
        ("<-03>3", -3 * H),
        ("<+0545>-5:45", 20_700),
        ("LMT4:56:02", -17_762),
        ("XXX24", -24 * H),
        ("XXX-24", 24 * H),
    ] {
        let z = posix(tz);
        assert_eq!(z.name(), tz);
        assert_eq!(z.kind(), ZoneKind::Iana);
        assert_eq!(z.source(), TzDataSource::User);
        for ts in [-MAX_TS, 0, utc_ms(2020, 7, 1, 0, 0, 0), MAX_TS] {
            assert_eq!(z.offset_seconds(ts), offset, "{tz} at {ts}");
        }
        assert_eq!(
            z.resolve_local(0),
            LocalResolution::Unique {
                ts: -i64::from(offset) * 1000,
                offset
            }
        );
        assert_zone_sane(&z, tz);
    }
}

#[test]
fn northern_hemisphere() {
    let z = posix("EST5EDT,M3.2.0,M11.1.0");
    assert_eq!(at(&z, 2020, 3, 8, 6, 59), -5 * H);
    assert_eq!(at(&z, 2020, 3, 8, 7, 0), -4 * H);
    assert_eq!(at(&z, 2020, 11, 1, 5, 59), -4 * H);
    assert_eq!(at(&z, 2020, 11, 1, 6, 0), -5 * H);
    // The rule applies to every year, past and future.
    assert_eq!(at(&z, 1800, 7, 1, 0, 0), -4 * H);
    assert_eq!(at(&z, 9999, 1, 1, 0, 0), -5 * H);
    assert_eq!(
        z.resolve_local(utc_ms(2020, 3, 8, 2, 30, 0)),
        LocalResolution::Gap {
            offset_before: -5 * H,
            offset_after: -4 * H
        }
    );
    assert_eq!(
        z.resolve_local(utc_ms(2020, 11, 1, 1, 30, 0)),
        LocalResolution::Ambiguous {
            earlier: (utc_ms(2020, 11, 1, 5, 30, 0), -4 * H),
            later: (utc_ms(2020, 11, 1, 6, 30, 0), -5 * H),
        }
    );
    // Without rules the United States rule is assumed.
    let bare = posix("EST5EDT");
    for (mo, d) in [(1, 15), (3, 8), (3, 9), (7, 1), (11, 1), (11, 2)] {
        assert_eq!(at(&bare, 2020, mo, d, 12, 0), at(&z, 2020, mo, d, 12, 0));
    }
}

#[test]
fn southern_hemisphere() {
    let sydney = posix("AEST-10AEDT,M10.1.0,M4.1.0/3");
    assert_eq!(at(&sydney, 2020, 1, 15, 0, 0), 11 * H);
    assert_eq!(at(&sydney, 2020, 7, 15, 0, 0), 10 * H);
    assert_eq!(at(&sydney, 2020, 12, 31, 23, 59), 11 * H);
    assert_eq!(at(&sydney, 2021, 1, 1, 0, 0), 11 * H);
    assert_eq!(at(&sydney, 2020, 4, 4, 15, 59), 11 * H);
    assert_eq!(at(&sydney, 2020, 4, 4, 16, 0), 10 * H);
    assert_eq!(at(&sydney, 2020, 10, 3, 15, 59), 10 * H);
    assert_eq!(at(&sydney, 2020, 10, 3, 16, 0), 11 * H);
    // Lord Howe: half an hour of daylight time.
    let lh = posix("<+1030>-10:30<+11>-11,M10.1.0,M4.1.0");
    assert_eq!(at(&lh, 2020, 1, 15, 0, 0), 11 * H);
    assert_eq!(at(&lh, 2020, 7, 15, 0, 0), 37_800);
    assert_eq!(
        lh.resolve_local(utc_ms(2020, 10, 4, 2, 15, 0)),
        LocalResolution::Gap {
            offset_before: 37_800,
            offset_after: 39_600
        }
    );
    // Chatham: +12:45 and +13:45, changing at 02:45 and 03:45.
    let chatham = posix("<+1245>-12:45<+1345>,M9.5.0/2:45,M4.1.0/3:45");
    assert_eq!(at(&chatham, 2020, 1, 15, 0, 0), 49_500);
    assert_eq!(at(&chatham, 2020, 7, 15, 0, 0), 45_900);
}

#[test]
fn julian_day_rules_and_rule_times() {
    // Jn never counts February 29; n does.
    let j = posix("AAA0BBB,J60/0,J305/0");
    assert_eq!(at(&j, 2020, 2, 29, 23, 59), 0);
    assert_eq!(at(&j, 2020, 3, 1, 0, 0), H);
    assert_eq!(at(&j, 2021, 3, 1, 0, 0), H);
    assert_eq!(at(&j, 2021, 2, 28, 23, 59), 0);
    let n = posix("AAA0BBB,59/0,304/0");
    assert_eq!(at(&n, 2020, 2, 28, 23, 59), 0);
    assert_eq!(at(&n, 2020, 2, 29, 0, 0), H);
    assert_eq!(at(&n, 2021, 3, 1, 0, 0), H);
    assert_eq!(at(&n, 2021, 2, 28, 23, 59), 0);
    // Negative and large times (TZif version 3): Nuuk changes at -1:00,
    // that is 23:00 the day before the last Sunday.
    let nuuk = posix("<-02>2<-01>,M3.5.0/-1,M10.5.0/0");
    assert_eq!(at(&nuuk, 2024, 3, 31, 0, 59), -2 * H);
    assert_eq!(at(&nuuk, 2024, 3, 31, 1, 0), -H);
    assert_eq!(at(&nuuk, 2024, 10, 27, 0, 59), -H);
    assert_eq!(at(&nuuk, 2024, 10, 27, 1, 0), -2 * H);
    // Daylight time all year, the form the database uses for it.
    let always = posix("XXX5YYY,0/0,J365/25");
    for ts in [
        -MAX_TS,
        0,
        utc_ms(2020, 1, 1, 0, 0, 0),
        utc_ms(2020, 12, 31, 23, 59, 59),
        MAX_TS,
    ] {
        assert_eq!(always.offset_seconds(ts), -4 * H, "at {ts}");
    }
    // Dublin: standard time is the summer one, "daylight" time is winter.
    let dublin = posix("IST-1GMT0,M10.5.0,M3.5.0/1");
    assert_eq!(at(&dublin, 2020, 1, 15, 0, 0), 0);
    assert_eq!(at(&dublin, 2020, 7, 15, 0, 0), H);
    for z in [&j, &n, &nuuk, &always, &dublin] {
        assert_zone_sane(z, &z.name());
    }
}

#[test]
fn invalid_strings() {
    for tz in [
        "",
        " ",
        "UTC",
        "5",
        "EST5EDT,",
        "EST5EDT,M3.2.0",
        "EST5EDT,M3.2.0,M11.1.0,M1.1.1",
        "EST5EDT,M3.2.0,M11.1.0 ",
        "EST5EDT,M13.1.0,M11.1.0",
        "EST5EDT,M3.2.0/168,M11.1.0",
        "EST25",
        "EST5:60",
        "ES5",
        "<+5>5",
        "America/New_York",
        "../../etc/passwd",
        "EST5\0",
        "EST5\n",
        "ÉST5",
        "EST٥",
    ] {
        let error =
            common::assert_err_kind(IanaZone::from_posix_tz(tz), ErrorKind::UnsupportedZone);
        assert!(
            matches!(
                error,
                Error::UnsupportedZone {
                    detail: Some(TzDataError::Malformed(_)),
                    ..
                }
            ),
            "{tz:?}: {error:?}"
        );
    }
    let long = format!("EST5EDT{}", ",".repeat(250));
    assert_eq!(long.len(), 257);
    assert_eq!(
        IanaZone::from_posix_tz(&long).unwrap_err(),
        Error::InputTooLong { len: 257, max: 256 }
    );
    let huge = "A".repeat(1 << 20);
    assert_eq!(
        IanaZone::from_posix_tz(&huge).unwrap_err().kind(),
        ErrorKind::InputTooLong
    );
}

#[test]
fn random_strings_never_panic() {
    let mut rng = common::Rng::from_env();
    let alphabet: Vec<char> = "ESTDabc<>+-0123456789:,./JM \0é".chars().collect();
    let seeds = [
        "EST5EDT,M3.2.0,M11.1.0",
        "<+1030>-10:30<+11>-11,M10.1.0,M4.1.0",
        "XXX5YYY,0/0,J365/25",
        "<-02>2<-01>,M3.5.0/-1,M10.5.0/0",
    ];
    for i in 0..common::iters() {
        let text = if rng.coin() {
            let len = rng.below(40);
            rng.string_from(&alphabet, len)
        } else {
            // A valid string with a few characters replaced.
            let mut chars: Vec<char> = rng.pick(&seeds).chars().collect();
            for _ in 0..=rng.below(3) {
                let at = rng.below(chars.len());
                chars[at] = *rng.pick(&alphabet);
            }
            chars.into_iter().collect()
        };
        if let Ok(z) = IanaZone::from_posix_tz(&text) {
            let context = format!("{text:?} (seed {}, iteration {i})", rng.seed());
            assert_zone_sane(&z, &context);
        }
    }
}

/// Review finding 1 (zones): a TZ string is not a zone name a reader can
/// look up, and printed in the bracket of extended ISO text
/// (`[<+03>-3]`, `[CET-1CEST,M3.5.0,M10.5.0/3]`) it does not parse at all.
/// Such a zone names itself by its numeric offset instead.
#[test]
fn bracket_name_is_the_numeric_offset() {
    let _guard = common::fixed_ctx_utc();
    let summer = utc_ms(2020, 7, 1, 12, 0, 0);
    let winter = utc_ms(2020, 1, 15, 12, 0, 0);
    for (tz, in_winter, in_summer) in [
        ("<+03>-3", "+03:00", "+03:00"),
        ("UTC0", "+00:00", "+00:00"),
        ("EST5", "-05:00", "-05:00"),
        ("<+0545>-5:45", "+05:45", "+05:45"),
        ("CET-1CEST,M3.5.0,M10.5.0/3", "+01:00", "+02:00"),
        ("EST5EDT,M3.2.0,M11.1.0", "-05:00", "-04:00"),
        ("AEST-10AEDT,M10.1.0,M4.1.0/3", "+11:00", "+10:00"),
    ] {
        let zone = posix(tz);
        assert_eq!(zone.name(), tz);
        assert_eq!(zone.iana_name_at(winter), in_winter, "{tz}");
        assert_eq!(zone.iana_name_at(summer), in_summer, "{tz}");
        // Without an instant: the offset of standard time.
        let standard = if tz.starts_with("AEST") {
            in_summer
        } else {
            in_winter
        };
        assert_eq!(zone.iana_name(), standard, "{tz}");
        // The same through the handle.
        let handle: TimeZone = zone.to_zone().unwrap();
        assert_eq!(handle.iana_name_at(summer), in_summer, "{tz}");
        assert_eq!(handle.iana_name(), standard, "{tz}");
        // What is printed is always something the bracket grammar reads.
        for name in [zone.iana_name(), zone.iana_name_at(summer)] {
            let text = format!("2020-07-01T12:00:00{name}[{name}]");
            let opts = DateTimeOptions::new().set_zone(true);
            let read = DateTime::from_iso_with(&text, &opts);
            assert!(read.is_ok(), "{tz}: {text}: {read:?}");
        }
    }
}

/// Extended ISO output of a value in a POSIX-rule zone reads back to the
/// same instant and offset.
#[test]
fn extended_iso_round_trips() {
    let _guard = common::fixed_ctx_utc();
    let extended = IsoOptions::new().extended_zone(true);
    let keep = DateTimeOptions::new().set_zone(true);
    let instants = [
        utc_ms(2020, 1, 15, 12, 0, 0),
        utc_ms(2020, 7, 1, 12, 0, 0),
        utc_ms(1995, 3, 26, 0, 59, 59),
        utc_ms(2031, 10, 26, 1, 0, 0),
    ];
    for tz in [
        "<+03>-3",
        "UTC0",
        "EST5",
        "<+0545>-5:45",
        "CET-1CEST,M3.5.0,M10.5.0/3",
        "EST5EDT,M3.2.0,M11.1.0",
        "<+1030>-10:30<+11>-11,M10.1.0,M4.1.0",
    ] {
        let zone: TimeZone = posix(tz).to_zone().unwrap();
        for ts in instants {
            let dt = DateTime::from_millis(ts).unwrap().set_zone(&zone).unwrap();
            let text = dt.to_iso_with(&extended).unwrap();
            // Never the TZ string itself.
            assert!(!text.contains(tz), "{text}");
            let bracket = zone.iana_name_at(ts);
            let numeric = bracket.len() == 6
                && bracket.starts_with(['+', '-'])
                && bracket.as_bytes()[3] == b':';
            assert!(numeric, "{tz}: {bracket}");
            if text.ends_with(&format!("[{bracket}]")) {
                let back = DateTime::from_iso_with(&text, &keep)
                    .unwrap_or_else(|e| panic!("{tz}: {text}: {e:?}"));
                assert_eq!(back.to_millis(), ts, "{tz}: {text}");
                assert_eq!(back.offset_seconds(), dt.offset_seconds(), "{tz}: {text}");
            } else {
                // The writer printed the name without the instant
                // (`Zone::iana_name`, the offset of standard time). Such
                // text is refused by the reader, never read as another
                // instant.
                assert!(text.ends_with(&format!("[{}]", zone.iana_name())), "{text}");
                match DateTime::from_iso_with(&text, &keep) {
                    Ok(back) => assert_eq!(back.to_millis(), ts, "{tz}: {text}"),
                    Err(e) => assert_eq!(e.reason(), "offset mismatch", "{tz}: {text}"),
                }
            }
        }
        // Values in standard time always round-trip exactly.
        let standard = instants
            .into_iter()
            .find(|ts| zone.iana_name_at(*ts) == zone.iana_name())
            .unwrap();
        let dt = DateTime::from_millis(standard)
            .unwrap()
            .set_zone(&zone)
            .unwrap();
        let text = dt.to_iso_with(&extended).unwrap();
        let back = DateTime::from_iso_with(&text, &keep).unwrap();
        assert_eq!(
            (back.to_millis(), back.offset_seconds()),
            (dt.to_millis(), dt.offset_seconds()),
            "{tz}: {text}"
        );
    }
}
