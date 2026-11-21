// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Duration ISO 8601 text: `to_iso`, `to_iso_time`, `from_iso`,
//! `from_iso_time` (R§4.7, R§4.8, R§5.10).
//!
//! Every expected value in the tables at the end of this file is the output
//! of Luxon master f427515 for the same input.
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

#[macro_use]
mod common;

use common::{Rng, assert_err_kind, assert_invalid, iters};
use xtime::{
    ConversionAccuracy, DateField, Duration, DurationObject, DurationOptions, ErrorKind, IsoFormat,
    IsoOptions, NumberingSystem, Unit,
};

type Pairs = &'static [(&'static str, f64)];

fn dur(pairs: &[(&str, f64)]) -> Duration {
    Duration::from_object(DurationObject::from_pairs(pairs).unwrap()).unwrap()
}

/// The set units with the bit patterns of their values.
fn bits(d: &Duration) -> Vec<(String, u64)> {
    let obj = d.to_object();
    Unit::ALL
        .into_iter()
        .filter_map(|u| obj.get(u).map(|v| (u.to_string(), v.to_bits())))
        .collect()
}

#[track_caller]
fn assert_values(actual: &Duration, expected: &[(&str, f64)], context: &str) {
    let want: Vec<(String, u64)> = expected
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_bits()))
        .collect();
    assert_eq!(
        bits(actual),
        want,
        "{context}: got {actual:?}, want {expected:?}"
    );
}

// ---------------------------------------------------------------- to_iso

#[test]
fn to_iso_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, expected) in TO_ISO {
        let d = dur(input);
        assert_eq!(d.to_iso(), *expected, "{input:?}");
        assert_eq!(d.to_json(), *expected);
        assert_eq!(d.to_string(), *expected);
    }
}

#[test]
fn to_iso_never_prints_an_exponent_quirk_8_fixed() {
    let _guard = common::zoned_ctx_utc();
    // Luxon: "PT1e+21S", "P1e+21D", "P1.5e+22D".
    assert_eq!(
        dur(&[("seconds", 1e21)]).to_iso(),
        "PT1000000000000000000000S"
    );
    assert_eq!(dur(&[("days", 1e21)]).to_iso(), "P1000000000000000000000D");
    assert_eq!(
        dur(&[("days", 1.5e22)]).to_iso(),
        "P15000000000000000000000D"
    );
    assert_eq!(
        dur(&[("years", -1e21)]).to_iso(),
        "P-1000000000000000000000Y"
    );
    // The largest float: 309 digits, no exponent, and it reads back.
    let iso = dur(&[("hours", f64::MAX)]).to_iso();
    assert!(iso.starts_with("PT1797693134862315") && iso.ends_with('H'));
    assert_eq!(iso.len(), 2 + 309 + 1);
    let digits = iso.trim_start_matches("PT").trim_end_matches('H');
    assert_eq!(digits.parse::<f64>().unwrap(), f64::MAX);
    // Small magnitudes are expanded too (Luxon does this as well).
    assert_eq!(dur(&[("hours", 1e-7)]).to_iso(), "PT0.0000001H");
    assert_eq!(dur(&[("hours", 5e-324)]).to_iso(), "PT0H");
    // Sums that would overflow stay finite.
    let iso = dur(&[("quarters", f64::MAX), ("months", f64::MAX)]).to_iso();
    assert!(iso.ends_with('M') && !iso.contains("inf") && !iso.contains("Infinity"));
    let iso = dur(&[("seconds", f64::MAX), ("milliseconds", f64::MAX)]).to_iso();
    assert!(iso.ends_with('S') && !iso.contains("inf") && !iso.contains("NaN"));
}

#[test]
fn to_iso_weeks_and_signs() {
    let _guard = common::zoned_ctx_utc();
    // Weeks next to other units, as Luxon prints them (quirk 8, copied).
    assert_eq!(dur(&[("weeks", 2.0), ("days", 3.0)]).to_iso(), "P2W3D");
    assert_eq!(
        dur(&[("years", 1.0), ("weeks", 2.0), ("hours", 3.0)]).to_iso(),
        "P1Y2WT3H"
    );
    // Each component keeps its own sign; "-P" is never produced.
    assert_eq!(
        dur(&[("hours", -1.0), ("minutes", 30.0)]).to_iso(),
        "PT-1H30M"
    );
    assert_eq!(
        dur(&[("years", -1.0), ("months", -2.0)]).to_iso(),
        "P-1Y-2M"
    );
    // Display is the ISO text; a negative zero prints as zero.
    assert_eq!(format!("{}", Duration::from_days(2)), "P2D");
    assert_eq!(dur(&[("days", -0.0)]).to_iso(), "PT0S");
    // The numbering system does not affect ISO text.
    let o = DurationOptions::new().numbering_system(NumberingSystem::Arab);
    let d = Duration::from_object_with(DurationObject::new().hours(12), &o).unwrap();
    assert_eq!(d.to_iso(), "PT12H");
}

// ---------------------------------------------------------------- to_iso_time

#[test]
fn to_iso_time_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    let eleven = Duration::from_hours(11);
    // R§4.8
    assert_eq!(eleven.to_iso_time().as_deref(), Some("11:00:00.000"));
    let o = IsoOptions::new().suppress_milliseconds(true);
    assert_eq!(eleven.to_iso_time_with(&o).as_deref(), Some("11:00:00"));
    let o = IsoOptions::new().suppress_seconds(true);
    assert_eq!(eleven.to_iso_time_with(&o).as_deref(), Some("11:00"));
    let o = IsoOptions::new().include_prefix(true);
    assert_eq!(
        eleven.to_iso_time_with(&o).as_deref(),
        Some("T11:00:00.000")
    );
    let o = IsoOptions::new().format(IsoFormat::Basic);
    assert_eq!(eleven.to_iso_time_with(&o).as_deref(), Some("110000.000"));
    assert_eq!(Duration::from_hours(24).to_iso_time(), None);
    assert_eq!(Duration::from_hours(-1).to_iso_time(), None);
    assert_eq!(Duration::from_millis(-1).to_iso_time(), None);
    assert_eq!(
        dur(&[("days", 0.5), ("minutes", 3.0)])
            .to_iso_time()
            .as_deref(),
        Some("12:03:00.000")
    );
    assert_eq!(dur(&[]).to_iso_time().as_deref(), Some("00:00:00.000"));
    assert_eq!(
        Duration::from_millis(86_399_999).to_iso_time().as_deref(),
        Some("23:59:59.999")
    );
    assert_eq!(Duration::from_millis(86_400_000).to_iso_time(), None);
    // A fraction of a millisecond is cut.
    assert_eq!(
        dur(&[("milliseconds", 1.7)]).to_iso_time().as_deref(),
        Some("00:00:00.001")
    );
    // Mixed signs are fine while the total is within the day.
    let mixed = dur(&[
        ("hours", 2.0),
        ("minutes", -30.0),
        ("seconds", 5.0),
        ("milliseconds", 7.0),
    ]);
    assert_eq!(mixed.to_iso_time().as_deref(), Some("01:30:05.007"));
    let o = IsoOptions::new()
        .format(IsoFormat::Basic)
        .include_prefix(true)
        .suppress_seconds(true);
    assert_eq!(
        dur(&[("hours", 1.0), ("minutes", 2.0)])
            .to_iso_time_with(&o)
            .as_deref(),
        Some("T0102")
    );
    // Suppression only applies to zero fields.
    let o = IsoOptions::new().suppress_seconds(true);
    assert_eq!(
        dur(&[("hours", 1.0), ("seconds", 2.0)])
            .to_iso_time_with(&o)
            .as_deref(),
        Some("01:00:02.000")
    );
    let o = IsoOptions::new().suppress_milliseconds(true);
    assert_eq!(
        dur(&[("hours", 1.0), ("milliseconds", 2.0)])
            .to_iso_time_with(&o)
            .as_deref(),
        Some("01:00:00.002")
    );
    // The offset option is ignored: a duration has none.
    let o = IsoOptions::new().include_offset(true).extended_zone(true);
    assert_eq!(
        Duration::from_hours(1).to_iso_time_with(&o).as_deref(),
        Some("01:00:00.000")
    );
    // The year uses the duration's own conversion table.
    let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    let d = Duration::from_object_with(DurationObject::new().years(0.001), &o).unwrap();
    assert_eq!(d.to_iso_time().as_deref(), Some("08:45:56.951"));
    assert_eq!(
        dur(&[("years", 0.001)]).to_iso_time().as_deref(),
        Some("08:45:36.000")
    );
}

#[test]
fn to_iso_time_precision() {
    let _guard = common::zoned_ctx_utc();
    let d = dur(&[
        ("hours", 1.0),
        ("minutes", 2.0),
        ("seconds", 3.0),
        ("milliseconds", 4.0),
    ]);
    let with = |field| d.to_iso_time_with(&IsoOptions::new().precision(field));
    assert_eq!(with(DateField::Hour).as_deref(), Some("01"));
    assert_eq!(with(DateField::Minute).as_deref(), Some("01:02"));
    assert_eq!(with(DateField::Second).as_deref(), Some("01:02:03"));
    assert_eq!(
        with(DateField::Millisecond).as_deref(),
        Some("01:02:03.004")
    );
    // Luxon prints no time at all at date precisions.
    assert_eq!(with(DateField::Day).as_deref(), Some(""));
    assert_eq!(with(DateField::Month).as_deref(), Some(""));
    assert_eq!(with(DateField::Year).as_deref(), Some(""));
    let o = IsoOptions::new()
        .precision(DateField::Day)
        .include_prefix(true);
    assert_eq!(d.to_iso_time_with(&o).as_deref(), Some("T"));
    // Luxon throws "Invalid unit week" for anything else.
    assert_eq!(with(DateField::WeekNumber), None);
    assert_eq!(with(DateField::Weekday), None);
    assert_eq!(with(DateField::Quarter), None);
    assert_eq!(with(DateField::Ordinal), None);
}

// ---------------------------------------------------------------- from_iso

#[test]
fn from_iso_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (text, expected) in FROM_ISO {
        match expected {
            Some(values) => {
                let d = Duration::from_iso(text)
                    .unwrap_or_else(|e| panic!("{text:?} should parse: {e}"));
                assert_values(&d, values, &format!("from_iso {text:?}"));
                let parsed: Duration = text.parse().unwrap();
                assert_eq!(bits(&parsed), bits(&d));
            }
            None => {
                let e = assert_err_kind(Duration::from_iso(text), ErrorKind::Unparsable);
                assert_eq!(e.reason(), "unparsable", "{text:?}");
                assert!(text.parse::<Duration>().is_err());
            }
        }
    }
}

#[test]
fn from_iso_failure_text() {
    let _guard = common::zoned_ctx_utc();
    assert_invalid(
        Duration::from_iso("pt1m"),
        "unparsable",
        Some("the input \"pt1m\" can't be parsed as ISO 8601"),
    );
    assert_invalid(
        Duration::from_iso(""),
        "unparsable",
        Some("the input \"\" can't be parsed as ISO 8601"),
    );
    assert_invalid(
        Duration::from_iso_time("11:22.5"),
        "unparsable",
        Some("the input \"11:22.5\" can't be parsed as ISO 8601"),
    );
}

#[test]
fn from_iso_sign_rules() {
    let _guard = common::zoned_ctx_utc();
    // R§5.10
    let d = Duration::from_iso("-P1Y2M").unwrap();
    assert_eq!(d.to_object(), DurationObject::new().years(-1).months(-2));
    let d = Duration::from_iso("P-1Y2M").unwrap();
    assert_eq!(d.to_object(), DurationObject::new().years(-1).months(2));
    let d = Duration::from_iso("-P-1Y").unwrap();
    assert_eq!(d.to_object(), DurationObject::new().years(1));
    let d = Duration::from_iso("PT-0.5S").unwrap();
    assert_eq!(
        d.to_object(),
        DurationObject::new().seconds(0).milliseconds(-500)
    );
    let d = Duration::from_iso("-PT1.5S").unwrap();
    assert_eq!(
        d.to_object(),
        DurationObject::new().seconds(-1).milliseconds(-500)
    );
    // The fraction of the seconds is cut to whole milliseconds.
    let d = Duration::from_iso("PT1.23456S").unwrap();
    assert_eq!(
        d.to_object(),
        DurationObject::new().seconds(1).milliseconds(234)
    );
    let d = Duration::from_iso("PT0.0001S").unwrap();
    assert_eq!(
        d.to_object(),
        DurationObject::new().seconds(0).milliseconds(0)
    );
    // Empty forms.
    for empty in ["P", "PT"] {
        let d = Duration::from_iso(empty).unwrap();
        assert_eq!(d.to_object(), DurationObject::new(), "{empty}");
        assert_eq!(d.to_iso(), "PT0S");
    }
    // Weeks mixed with other units.
    let d = Duration::from_iso("P1Y2W3DT4H").unwrap();
    assert_eq!(
        d.to_object(),
        DurationObject::new().years(1).weeks(2).days(3).hours(4)
    );
}

#[test]
fn from_iso_options_and_caps() {
    let _guard = common::zoned_ctx_utc();
    let o = DurationOptions::new()
        .locale("en-GB")
        .numbering_system(NumberingSystem::Deva)
        .conversion_accuracy(ConversionAccuracy::Longterm);
    let d = Duration::from_iso_with("P1Y", &o).unwrap();
    assert_eq!(d.locale(), "en-GB");
    assert_eq!(d.numbering_system(), Some(NumberingSystem::Deva));
    assert_eq!(d.as_unit(Unit::Day), 365.2425);
    let d = Duration::from_iso_time_with("01:30", &o).unwrap();
    assert_eq!(d.locale(), "en-GB");
    assert_eq!(d.conversion_accuracy(), ConversionAccuracy::Longterm);

    // 1024 bytes is the cap; longer input is refused before any parsing.
    let long = format!("P{}Y", "1".repeat(2000));
    let e = assert_err_kind(Duration::from_iso(&long), ErrorKind::InputTooLong);
    assert_eq!(e.reason(), "input too long");
    let long = format!("11:22:33.{}", "1".repeat(2000));
    assert_err_kind(Duration::from_iso_time(&long), ErrorKind::InputTooLong);
    // At the cap the grammar decides (here: too many digits).
    let at_cap = format!("P{}Y", "1".repeat(1022));
    assert_eq!(at_cap.len(), 1024);
    assert_err_kind(Duration::from_iso(&at_cap), ErrorKind::Unparsable);
    // The error echoes at most 120 characters of the input.
    let junk = "x".repeat(1000);
    let e = Duration::from_iso(&junk).unwrap_err();
    assert!(e.explanation().unwrap().len() < 200);
}

// ---------------------------------------------------------------- from_iso_time

#[test]
fn from_iso_time_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (text, expected) in FROM_ISO_TIME {
        match expected {
            Some(values) => {
                let d = Duration::from_iso_time(text)
                    .unwrap_or_else(|e| panic!("{text:?} should parse: {e}"));
                assert_values(&d, values, &format!("from_iso_time {text:?}"));
            }
            None => {
                let e = assert_err_kind(Duration::from_iso_time(text), ErrorKind::Unparsable);
                assert_eq!(e.reason(), "unparsable", "{text:?}");
            }
        }
    }
}

#[test]
fn from_iso_time_has_no_range_checks_quirk_9() {
    let _guard = common::zoned_ctx_utc();
    let d = Duration::from_iso_time("25:00").unwrap();
    assert_eq!(
        d.to_object(),
        DurationObject::new().hours(25).minutes(0).seconds(0)
    );
    assert_eq!(d.to_iso_time(), None);
    let d = Duration::from_iso_time("11:60").unwrap();
    assert_eq!(d.minutes(), 60.0);
    // Milliseconds are only set when a fraction is written.
    assert!(
        !Duration::from_iso_time("11:22:33")
            .unwrap()
            .has(Unit::Millisecond)
    );
    assert!(
        Duration::from_iso_time("11:22:33.0")
            .unwrap()
            .has(Unit::Millisecond)
    );
}

// ---------------------------------------------------------------- round trips and hostile input

#[test]
fn iso_round_trip() {
    let _guard = common::zoned_ctx_utc();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let units = [
        Unit::Year,
        Unit::Month,
        Unit::Week,
        Unit::Day,
        Unit::Hour,
        Unit::Minute,
        Unit::Second,
    ];
    for i in 0..iters().min(5000) {
        let mut pairs: Vec<(&str, f64)> = Vec::new();
        for unit in units {
            if rng.coin() {
                // Quarter steps are exact in binary and in decimal.
                let v = rng.range_i64(-4_000_000, 4_000_000) as f64 / 4.0;
                let v = if unit == Unit::Second { v.trunc() } else { v };
                pairs.push((unit.plural(), v));
            }
        }
        let d = dur(&pairs);
        let iso = d.to_iso();
        let back = Duration::from_iso(&iso)
            .unwrap_or_else(|e| panic!("seed {seed} iteration {i}: {iso}: {e}"));
        assert_eq!(back, d, "seed {seed} iteration {i}: {iso}");
        assert_eq!(back.to_iso(), iso, "seed {seed} iteration {i}");
    }
    // Times of day.
    for i in 0..iters().min(5000) {
        let ms = rng.range_i64(0, 86_399_999);
        let d = Duration::from_millis(ms);
        let text = d.to_iso_time().unwrap();
        let back = Duration::from_iso_time(&text).unwrap();
        assert_eq!(
            back.to_millis(),
            ms as f64,
            "seed {seed} iteration {i}: {text}"
        );
        let basic = d
            .to_iso_time_with(
                &IsoOptions::new()
                    .format(IsoFormat::Basic)
                    .include_prefix(true),
            )
            .unwrap();
        assert_eq!(
            Duration::from_iso_time(&basic).unwrap().to_millis(),
            ms as f64
        );
    }
}

#[test]
fn parsers_never_panic() {
    let _guard = common::zoned_ctx_utc();
    let mut rng = Rng::from_env();
    let alphabet: Vec<char> = "PTYMWDHS0123456789.,-+: \u{0}\u{e9}\u{661}\u{1f600}ptZ"
        .chars()
        .collect();
    for _ in 0..iters() {
        let len = rng.below(40);
        let text = rng.string_from(&alphabet, len);
        for result in [Duration::from_iso(&text), Duration::from_iso_time(&text)] {
            match result {
                Ok(d) => {
                    for unit in Unit::ALL {
                        assert!(d.get(unit).is_finite(), "{text:?}");
                    }
                    let _ = d.to_iso();
                    let _ = d.to_iso_time();
                }
                Err(e) => assert_eq!(e.kind(), ErrorKind::Unparsable, "{text:?}"),
            }
        }
    }
    // Mutations of valid inputs.
    let seeds = [
        "P3Y6M1W4DT12H30M5S",
        "-PT1.5S",
        "PT0,123S",
        "11:22:33.444",
        "T112233,5",
    ];
    for _ in 0..iters() {
        let base = *rng.pick(&seeds);
        let mut chars: Vec<char> = base.chars().collect();
        for _ in 0..=rng.below(3) {
            let at = rng.below(chars.len() + 1);
            match rng.below(3) {
                0 => chars.insert(at, *rng.pick(&alphabet)),
                1 if at < chars.len() => {
                    chars.remove(at);
                }
                _ if at < chars.len() => chars[at] = *rng.pick(&alphabet),
                _ => {}
            }
        }
        let text: String = chars.into_iter().collect();
        let _ = Duration::from_iso(&text);
        let _ = Duration::from_iso_time(&text);
    }
}

// ---------------------------------------------------------------- Luxon's outputs

const TO_ISO: &[(Pairs, &str)] = &[
    (&[("years", 3.0), ("seconds", 45.0)], "P3YT45S"),
    (&[("months", 4.0), ("seconds", 45.0)], "P4MT45S"),
    (&[("milliseconds", 6.0)], "PT0.006S"),
    (&[], "PT0S"),
    (&[("quarters", 1.0), ("months", 1.0)], "P4M"),
    (&[("seconds", 1.0), ("milliseconds", -500.0)], "PT0.5S"),
    (&[("hours", -1.0), ("minutes", 30.0)], "PT-1H30M"),
    (&[("seconds", 1e-7)], "PT0S"),
    (&[("milliseconds", 1234567.0)], "PT1234.567S"),
    (&[("weeks", 2.0), ("days", 3.0)], "P2W3D"),
    (
        &[
            ("years", 1.0),
            ("months", 2.0),
            ("weeks", 3.0),
            ("days", 4.0),
            ("hours", 5.0),
            ("minutes", 6.0),
            ("seconds", 7.0),
            ("milliseconds", 8.0),
        ],
        "P1Y2M3W4DT5H6M7.008S",
    ),
    (&[("years", 1.5), ("hours", 0.25)], "P1.5YT0.25H"),
    (&[("seconds", 1.0005)], "PT1.001S"),
    (&[("seconds", 0.1), ("milliseconds", 0.2)], "PT0.1S"),
    (&[("hours", 1e-7)], "PT0.0000001H"),
    (
        &[("years", -1.0), ("months", -2.0), ("days", -3.0)],
        "P-1Y-2M-3D",
    ),
    (&[("milliseconds", -1.0)], "PT-0.001S"),
    (&[("seconds", 59.9995)], "PT60S"),
    (&[("days", 0.0)], "PT0S"),
    (&[("quarters", 2.0)], "P6M"),
    (&[("quarters", -1.0), ("months", 3.0)], "P0M"),
    (
        &[("seconds", 123456789012345680000.0)],
        "PT123456789012345680000S",
    ),
    (&[("hours", 1e-21)], "PT0H"),
    (&[("minutes", 1.5e-7)], "PT0.00000015M"),
    (&[("milliseconds", 0.4)], "PT0S"),
    (&[("milliseconds", 0.5)], "PT0.001S"),
    (&[("seconds", -0.0005)], "PT0S"),
    (&[("days", 9007199254740992.0)], "P9007199254740992D"),
    (
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
        "PT0S",
    ),
    (&[("weeks", 1.0)], "P1W"),
    (&[("weeks", -1.5), ("days", 2.0)], "P-1.5W2D"),
    (&[("hours", 36.0)], "PT36H"),
    (&[("minutes", 90.0)], "PT90M"),
    (&[("seconds", 0.001)], "PT0.001S"),
    (&[("seconds", -1.0), ("milliseconds", 500.0)], "PT-0.5S"),
    (&[("milliseconds", 999.0)], "PT0.999S"),
    (&[("milliseconds", 1000.0)], "PT1S"),
    (&[("milliseconds", 1000000000000000.0)], "PT1000000000000S"),
    (
        &[("days", 100000000000000000000.0)],
        "P100000000000000000000D",
    ),
    (&[("quarters", 0.5)], "P1.5M"),
    (
        &[("months", 0.1), ("days", 0.2), ("minutes", 0.3)],
        "P0.1M0.2DT0.3M",
    ),
    (&[("seconds", 1.2345)], "PT1.235S"),
    (&[("seconds", 2.0015)], "PT2.002S"),
    (&[("seconds", 5.0), ("milliseconds", 5.5)], "PT5.006S"),
    (&[("days", -0.0)], "PT0S"),
    (&[("years", 123456789.125)], "P123456789.125Y"),
    (
        &[("hours", 999999999999999900000.0)],
        "PT999999999999999900000H",
    ),
    (&[("minutes", 0.000001)], "PT0.000001M"),
    (&[("minutes", 1.23e-10)], "PT0.000000000123M"),
    (&[("days", -2.5e-9)], "P-0.0000000025D"),
];

const FROM_ISO: &[(&str, Option<Pairs>)] = &[
    (
        "P3Y6M1W4DT12H30M5S",
        Some(&[
            ("years", 3.0),
            ("months", 6.0),
            ("weeks", 1.0),
            ("days", 4.0),
            ("hours", 12.0),
            ("minutes", 30.0),
            ("seconds", 5.0),
        ]),
    ),
    ("PT0.5S", Some(&[("seconds", 0.0), ("milliseconds", 500.0)])),
    ("-P1Y2M", Some(&[("years", -1.0), ("months", -2.0)])),
    ("P-1Y2M", Some(&[("years", -1.0), ("months", 2.0)])),
    ("PT1,5S", Some(&[("seconds", 1.0), ("milliseconds", 500.0)])),
    (
        "PT-0.5S",
        Some(&[("seconds", 0.0), ("milliseconds", -500.0)]),
    ),
    (
        "-PT1.5S",
        Some(&[("seconds", -1.0), ("milliseconds", -500.0)]),
    ),
    ("P0D", Some(&[("days", 0.0)])),
    ("P1.5W", Some(&[("weeks", 1.5)])),
    ("P", Some(&[])),
    ("PT", Some(&[])),
    ("P1YT", Some(&[("years", 1.0)])),
    ("-P-1Y", Some(&[("years", 1.0)])),
    (
        "PT0.0001S",
        Some(&[("seconds", 0.0), ("milliseconds", 0.0)]),
    ),
    (
        "PT1.23456S",
        Some(&[("seconds", 1.0), ("milliseconds", 234.0)]),
    ),
    ("pt1m", None),
    ("P1M", Some(&[("months", 1.0)])),
    ("PT1M", Some(&[("minutes", 1.0)])),
    ("P1Y1Y", None),
    ("P1D1Y", None),
    ("PT1S1M", None),
    ("P1,5Y", None),
    ("P1.5Y", Some(&[("years", 1.5)])),
    ("PT1.5H", Some(&[("hours", 1.5)])),
    ("PT1,5H", None),
    ("PT1.5M", Some(&[("minutes", 1.5)])),
    ("PT1.5.5S", None),
    ("PT1.-5S", Some(&[("seconds", 1.0), ("milliseconds", 0.0)])),
    (
        "PT-1.-5S",
        Some(&[("seconds", -1.0), ("milliseconds", -0.0)]),
    ),
    ("-PT0S", Some(&[("seconds", 0.0)])),
    ("-PT-0S", Some(&[("seconds", 0.0)])),
    ("PT-0S", Some(&[("seconds", 0.0)])),
    ("-P0Y", Some(&[("years", 0.0)])),
    ("P00000000000000000001Y", Some(&[("years", 1.0)])),
    ("P000000000000000000001Y", None),
    ("P1.00000000000000000001Y", Some(&[("years", 1.0)])),
    ("P1.000000000000000000001Y", None),
    (
        "P99999999999999999999Y",
        Some(&[("years", 100000000000000000000.0)]),
    ),
    ("P1Y ", None),
    (" P1Y", None),
    ("", None),
    ("-", None),
    ("P-", None),
    ("PT-", None),
    ("P1", None),
    ("PT1", None),
    ("P1T1S", None),
    ("P1YT1", None),
    ("PT.5S", None),
    ("P.5Y", None),
    ("P1.Y", None),
    ("PT1.S", None),
    ("P+1Y", None),
    ("P1y", None),
    ("PT1H1H", None),
    ("P1W1D", Some(&[("weeks", 1.0), ("days", 1.0)])),
    ("P1D1W", None),
    (
        "PT1H2M3.004S",
        Some(&[
            ("hours", 1.0),
            ("minutes", 2.0),
            ("seconds", 3.0),
            ("milliseconds", 4.0),
        ]),
    ),
    (
        "PT0.9999S",
        Some(&[("seconds", 0.0), ("milliseconds", 999.0)]),
    ),
    (
        "PT0.999S",
        Some(&[("seconds", 0.0), ("milliseconds", 999.0)]),
    ),
    (
        "PT0.0019S",
        Some(&[("seconds", 0.0), ("milliseconds", 1.0)]),
    ),
    (
        "-PT0.5S",
        Some(&[("seconds", 0.0), ("milliseconds", -500.0)]),
    ),
    ("-P1Y-2M", Some(&[("years", -1.0), ("months", 2.0)])),
    (
        "P1Y2M3W4DT5H6M7.008S",
        Some(&[
            ("years", 1.0),
            ("months", 2.0),
            ("weeks", 3.0),
            ("days", 4.0),
            ("hours", 5.0),
            ("minutes", 6.0),
            ("seconds", 7.0),
            ("milliseconds", 8.0),
        ]),
    ),
    ("PT5S5S", None),
    ("PTT1S", None),
    ("PT1ST", None),
    ("P1YT1Y", None),
    ("P1HT1S", None),
    ("PT36H", Some(&[("hours", 36.0)])),
    ("PT0,123456789012345678901S", None),
    (
        "PT0,12345678901234567890S",
        Some(&[("seconds", 0.0), ("milliseconds", 123.0)]),
    ),
    ("P\u{661}Y", None),
    ("P1Y\n", None),
    ("PT1.5S.", None),
    ("--P1Y", None),
    (
        "-PT1M-30.5S",
        Some(&[
            ("minutes", -1.0),
            ("seconds", 30.0),
            ("milliseconds", -500.0),
        ]),
    ),
    (
        "PT1M-30,25S",
        Some(&[
            ("minutes", 1.0),
            ("seconds", -30.0),
            ("milliseconds", -250.0),
        ]),
    ),
    ("PT100000000000000000000S", None),
    ("P0.1Y0.2M", Some(&[("years", 0.1), ("months", 0.2)])),
    (
        "PT0.29S",
        Some(&[("seconds", 0.0), ("milliseconds", 290.0)]),
    ),
    (
        "PT0.57S",
        Some(&[("seconds", 0.0), ("milliseconds", 570.0)]),
    ),
    ("PT1.005S", Some(&[("seconds", 1.0), ("milliseconds", 5.0)])),
    (
        "PT4.35S",
        Some(&[("seconds", 4.0), ("milliseconds", 350.0)]),
    ),
    ("P1Y2M", Some(&[("years", 1.0), ("months", 2.0)])),
    ("P2W", Some(&[("weeks", 2.0)])),
    ("P1DT12H", Some(&[("days", 1.0), ("hours", 12.0)])),
    ("PT0S", Some(&[("seconds", 0.0)])),
    (
        "P0Y0M0W0DT0H0M0S",
        Some(&[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
        ]),
    ),
    (
        "-P0Y0M0W0DT0H0M0.0S",
        Some(&[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ]),
    ),
    ("P-0.5D", Some(&[("days", -0.5)])),
    ("-P-0.5D", Some(&[("days", 0.5)])),
    (
        "PT-1H-2M-3.5S",
        Some(&[
            ("hours", -1.0),
            ("minutes", -2.0),
            ("seconds", -3.0),
            ("milliseconds", -500.0),
        ]),
    ),
    (
        "-PT-1H-2M-3.5S",
        Some(&[
            ("hours", 1.0),
            ("minutes", 2.0),
            ("seconds", 3.0),
            ("milliseconds", -500.0),
        ]),
    ),
    ("P1Q", None),
    ("P1YM", None),
    ("PY", None),
    ("PTS", None),
    ("PT1.5", None),
    ("P1.5", None),
    ("P1Y2", None),
    ("P1T", None),
    ("T1S", None),
    ("1Y", None),
    ("P1Y2M3W4D5H", None),
    ("PT1D", None),
    ("P1S", None),
    ("PT1Y", None),
    ("PT1W", None),
    ("P1WT1M", Some(&[("weeks", 1.0), ("minutes", 1.0)])),
    ("-P1WT1M", Some(&[("weeks", -1.0), ("minutes", -1.0)])),
    (
        "P12345678901234567890D",
        Some(&[("days", 12345678901234567000.0)]),
    ),
    (
        "PT12345678901234567890.12345678901234567890S",
        Some(&[("seconds", 12345678901234567000.0), ("milliseconds", 123.0)]),
    ),
    ("PT0.-0S", Some(&[("seconds", 0.0), ("milliseconds", 0.0)])),
    (
        "PT-0.-0S",
        Some(&[("seconds", 0.0), ("milliseconds", -0.0)]),
    ),
    (
        "-PT-0.5S",
        Some(&[("seconds", 0.0), ("milliseconds", -500.0)]),
    ),
    ("-PT0.0S", Some(&[("seconds", 0.0), ("milliseconds", 0.0)])),
    (
        "PT00.500S",
        Some(&[("seconds", 0.0), ("milliseconds", 500.0)]),
    ),
    ("PT1.5S ", None),
    ("P 1Y", None),
    ("P1Y-", None),
    (
        "P1Y2M3DT",
        Some(&[("years", 1.0), ("months", 2.0), ("days", 3.0)]),
    ),
    ("P1YT2H", Some(&[("years", 1.0), ("hours", 2.0)])),
    ("P1MT1M", Some(&[("months", 1.0), ("minutes", 1.0)])),
    ("PT1H1S", Some(&[("hours", 1.0), ("seconds", 1.0)])),
    ("PT1M1H", None),
    ("P1W1M", None),
    (
        "P1.5Y1.5M1.5W1.5DT1.5H1.5M1.5S",
        Some(&[
            ("years", 1.5),
            ("months", 1.5),
            ("weeks", 1.5),
            ("days", 1.5),
            ("hours", 1.5),
            ("minutes", 1.5),
            ("seconds", 1.0),
            ("milliseconds", 500.0),
        ]),
    ),
    ("PT1e3S", None),
    ("PT0x10S", None),
    ("PT1_0S", None),
    ("\u{a0}P1Y", None),
    ("P1Y\u{0}", None),
    ("P\u{bd}Y", None),
    ("PT1\u{ff0e}5S", None),
    ("P1\u{663}Y", None),
    ("PT1.S5", None),
    ("PT,5S", None),
    ("PT1,S", None),
    ("PT-,5S", None),
    ("PT--1S", None),
    ("P--1Y", None),
    ("P-Y", None),
    ("PT1.5.S", None),
];

const FROM_ISO_TIME: &[(&str, Option<Pairs>)] = &[
    (
        "11:22:33.444",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 444.0),
        ]),
    ),
    (
        "T1100",
        Some(&[("hours", 11.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "1100",
        Some(&[("hours", 11.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "11",
        Some(&[("hours", 11.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "25:00",
        Some(&[("hours", 25.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "11:60",
        Some(&[("hours", 11.0), ("minutes", 60.0), ("seconds", 0.0)]),
    ),
    (
        "11:22:33,5",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 500.0),
        ]),
    ),
    (
        "T11:22",
        Some(&[("hours", 11.0), ("minutes", 22.0), ("seconds", 0.0)]),
    ),
    (
        "112233",
        Some(&[("hours", 11.0), ("minutes", 22.0), ("seconds", 33.0)]),
    ),
    (
        "112233.123456789",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 123.0),
        ]),
    ),
    (
        "11:2233",
        Some(&[("hours", 11.0), ("minutes", 22.0), ("seconds", 33.0)]),
    ),
    (
        "1122:33",
        Some(&[("hours", 11.0), ("minutes", 22.0), ("seconds", 33.0)]),
    ),
    ("11:22:33.", None),
    ("1", None),
    ("111", None),
    (
        "11:22:33.123456789012345678901234567890",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 123.0),
        ]),
    ),
    ("11:22:33.1234567890123456789012345678901", None),
    ("", None),
    ("T", None),
    ("t11", None),
    (
        "11:22:33.9999",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 999.0),
        ]),
    ),
    (
        "99:99:99.999",
        Some(&[
            ("hours", 99.0),
            ("minutes", 99.0),
            ("seconds", 99.0),
            ("milliseconds", 999.0),
        ]),
    ),
    ("11:22.5", None),
    (" 11", None),
    ("11:22:33Z", None),
    ("-11:00", None),
    ("11.5", None),
    (
        "24:00:00",
        Some(&[("hours", 24.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "00:00:00.0009",
        Some(&[
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ]),
    ),
    (
        "00",
        Some(&[("hours", 0.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "T00:00",
        Some(&[("hours", 0.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "00:00:00",
        Some(&[("hours", 0.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "000000",
        Some(&[("hours", 0.0), ("minutes", 0.0), ("seconds", 0.0)]),
    ),
    (
        "T000000,000",
        Some(&[
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ]),
    ),
    ("11:", None),
    ("11:22:", None),
    ("11::22", None),
    ("1122334", None),
    ("11:22:33.4.5", None),
    ("11:22:33 ", None),
    ("TT11", None),
    ("11T", None),
    (
        "11:22:33.29",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 290.0),
        ]),
    ),
    (
        "11:22:33.57",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 570.0),
        ]),
    ),
    (
        "11:22:33.001",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 1.0),
        ]),
    ),
    (
        "11:22:33,999999",
        Some(&[
            ("hours", 11.0),
            ("minutes", 22.0),
            ("seconds", 33.0),
            ("milliseconds", 999.0),
        ]),
    ),
    ("\u{661}\u{661}:00", None),
    ("11:22:33.\u{664}", None),
    ("11:22:33+01:00", None),
    (
        "12:34:56.789",
        Some(&[
            ("hours", 12.0),
            ("minutes", 34.0),
            ("seconds", 56.0),
            ("milliseconds", 789.0),
        ]),
    ),
    (
        "23:59:59.999",
        Some(&[
            ("hours", 23.0),
            ("minutes", 59.0),
            ("seconds", 59.0),
            ("milliseconds", 999.0),
        ]),
    ),
    ("11-22", None),
    ("11:22:33.4a", None),
    ("+11", None),
    ("11 :22", None),
];
