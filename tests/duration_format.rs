// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Duration `to_format` and `to_human` (R§4.9, R§4.10).
//!
//! Every expected value in the tables at the end of this file is the output
//! of Luxon master f427515 (Node 22, full ICU) for the same input.
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

#[macro_use]
mod common;

use common::{Rng, iters};
use xtime::{
    Duration, DurationFormatOptions, DurationObject, DurationOptions, HumanOptions, ListStyle,
    Locale, NumberingSystem, SignMode, Unit, UnitDisplay,
};

type Pairs = &'static [(&'static str, f64)];
/// Input, format, floor, sign mode, Luxon's result.
type FormatCase = (Pairs, &'static str, bool, SignMode, &'static str);
/// Input, list style, unit display, show zeros, maximum fraction digits,
/// Luxon's result.
type HumanCase = (
    Pairs,
    ListStyle,
    UnitDisplay,
    bool,
    Option<u8>,
    &'static str,
);

fn object(pairs: &[(&str, f64)]) -> DurationObject {
    DurationObject::from_pairs(pairs).unwrap()
}

fn dur(pairs: &[(&str, f64)]) -> Duration {
    Duration::from_object(object(pairs)).unwrap()
}

fn dur_in(pairs: &[(&str, f64)], locale: &str) -> Duration {
    Duration::from_object_with(object(pairs), &DurationOptions::new().locale(locale)).unwrap()
}

/// `true` when the shipped data of `tag` has unit and list patterns. The
/// locale tables are filled by the locale-data package; a test that needs
/// the patterns of a particular locale skips itself until they exist.
fn has_unit_data(tag: &str) -> bool {
    let locale = Locale::resolve(tag);
    let data = locale.data();
    let served = data.tag.eq_ignore_ascii_case(tag)
        || tag
            .split('-')
            .next()
            .is_some_and(|lang| data.tag.eq_ignore_ascii_case(lang));
    served
        && !data.lists[0].pair.is_empty()
        && !data.units.units[Unit::Hour as usize][0].other.is_empty()
}

// ---------------------------------------------------------------- to_format

#[test]
fn to_format_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, fmt, floor, sign_mode, expected) in TO_FORMAT {
        let o = DurationFormatOptions {
            floor: *floor,
            sign_mode: *sign_mode,
        };
        let got = dur(input).to_format_with(fmt, o);
        assert_eq!(
            got, *expected,
            "{input:?} {fmt:?} floor={floor} {sign_mode:?}"
        );
        if o == DurationFormatOptions::default() {
            assert_eq!(dur(input).to_format(fmt), *expected);
        }
    }
}

#[test]
fn to_format_verified_list_of_the_research_report() {
    let _guard = common::zoned_ctx_utc();
    // R§4.9
    let d = dur(&[("years", 1.0), ("days", 6.0), ("seconds", 2.0)]);
    assert_eq!(d.to_format("y d s"), "1 6 2");
    assert_eq!(d.to_format("yy dd sss"), "01 06 002");
    assert_eq!(d.to_format("M S"), "12 518402000");
    assert_eq!(Duration::from_minutes(90).to_format("hh:mm:ss"), "01:30:00");
    assert_eq!(Duration::from_millis(1500).to_format("s.SSS"), "1.500");
    assert_eq!(Duration::from_days(1).to_format("w d 'days'"), "0 1 days");
    assert_eq!(Duration::from_hours(2).to_format("q Q x"), "q Q x");
    // Quirk 7 (copied): the default floors, away from zero for negatives.
    assert_eq!(dur(&[("hours", -1.5)]).to_format("h"), "-2");
    assert_eq!(dur(&[("hours", 1.5)]).to_format("h"), "1");
    let no_floor = DurationFormatOptions {
        floor: false,
        ..Default::default()
    };
    assert_eq!(dur(&[("hours", 1.5)]).to_format_with("h", no_floor), "1.5");
    // Sign modes.
    let d = dur(&[("days", -6.0), ("seconds", -2.0)]);
    assert_eq!(d.to_format("d s"), "-6 -2");
    let all = DurationFormatOptions {
        sign_mode: SignMode::All,
        ..Default::default()
    };
    assert_eq!(d.to_format_with("d s", all), "-6 -2");
    assert_eq!(d.negate().to_format_with("d s", all), "+6 +2");
    let largest = DurationFormatOptions {
        sign_mode: SignMode::NegativeLargestOnly,
        ..Default::default()
    };
    assert_eq!(d.to_format_with("d s", largest), "-6 2");
    let d = dur(&[("minutes", -1.0), ("seconds", -30.0)]);
    assert_eq!(d.to_format_with("m:ss", largest), "-1:30");
    let d = dur(&[("seconds", -30.0)]);
    assert_eq!(d.to_format_with("m:ss", largest), "-0:30");
}

#[test]
fn to_format_numbering_systems_match_icu() {
    let _guard = common::zoned_ctx_utc();
    // R§4.9: arab {hours: 1, minutes: 2} "hh:mm".
    let o = DurationOptions::new().numbering_system(NumberingSystem::Arab);
    let d = Duration::from_object_with(object(&[("hours", 1.0), ("minutes", 2.0)]), &o).unwrap();
    assert_eq!(d.to_format("hh:mm"), "\u{660}\u{661}:\u{660}\u{662}");

    let no_floor = DurationFormatOptions {
        floor: false,
        ..Default::default()
    };
    let all = DurationFormatOptions {
        floor: false,
        sign_mode: SignMode::All,
    };
    for (ns, padded, fractional, signed) in NUMBERING {
        let o = DurationOptions::new().numbering_system(*ns);
        let d = Duration::from_object_with(object(&[("hours", -12.0), ("minutes", -34.5)]), &o)
            .unwrap();
        assert_eq!(d.to_format("hh:mm"), *padded, "{ns:?}");
        assert_eq!(d.to_format_with("h m", no_floor), *fractional, "{ns:?}");
        assert_eq!(d.negate().to_format_with("hhh m", all), *signed, "{ns:?}");
    }
    // The numbering system of the settings applies to new durations.
    let _scope = xtime::Settings::scoped(
        xtime::SettingsOverride::new().numbering_system(NumberingSystem::Deva),
    );
    assert_eq!(Duration::from_hours(12).to_format("hh"), "\u{967}\u{968}");
}

#[test]
fn to_format_decimal_separator_follows_the_locale() {
    let _guard = common::zoned_ctx_utc();
    let no_floor = DurationFormatOptions {
        floor: false,
        ..Default::default()
    };
    assert_eq!(
        dur_in(&[("hours", -1.5)], "en-GB").to_format_with("hh", no_floor),
        "-01.5"
    );
    // Luxon: de "1,5", fr "-1,5".
    for (tag, value, expected) in [("de", 1.5, "1,5"), ("fr", -1.5, "-1,5")] {
        if Locale::resolve(tag).data().decimal_separator != ',' {
            println!("skipped: no {tag} locale data");
            continue;
        }
        assert_eq!(
            dur_in(&[("hours", value)], tag).to_format_with("h", no_floor),
            expected
        );
    }
}

#[test]
fn to_format_long_and_odd_formats() {
    let _guard = common::zoned_ctx_utc();
    let d = Duration::from_hours(5);
    // Padding is as wide as the token.
    assert_eq!(d.to_format(&"h".repeat(50)), format!("{}5", "0".repeat(49)));
    // Only the first 1024 bytes of a format are used.
    let long = "h".repeat(5000);
    let out = d.to_format(&long);
    assert_eq!(out.len(), 1024);
    assert!(out.ends_with('5'));
    let long = format!("{}h", "é".repeat(600));
    let out = d.to_format(&long);
    assert_eq!(out, "é".repeat(512));
    // Non-ASCII literals are copied.
    assert_eq!(d.to_format("h 'heures' ☃"), "5 heures ☃");
    // Random formats never panic.
    let mut rng = Rng::from_env();
    let alphabet: Vec<char> = "SsmhdwMyqQx:.' -\u{e9}\u{1f600}0\n".chars().collect();
    for _ in 0..iters().min(5000) {
        let len = rng.below(30);
        let fmt = rng.string_from(&alphabet, len);
        let v = rng.range_i64(-1_000_000_000, 1_000_000_000) as f64 / 8.0;
        let d = dur(&[("hours", v), ("seconds", -v)]);
        for sign_mode in [
            SignMode::Negative,
            SignMode::All,
            SignMode::NegativeLargestOnly,
        ] {
            for floor in [true, false] {
                let _ = d.to_format_with(&fmt, DurationFormatOptions { floor, sign_mode });
            }
        }
    }
}

// ---------------------------------------------------------------- to_human

#[test]
fn to_human_matches_luxon_en_us() {
    let _guard = common::zoned_ctx_utc();
    // These hold with the locale tables and with the built-in English
    // fallback, which is the same CLDR text.
    for (input, list_style, unit_display, show_zeros, max_frac, expected) in TO_HUMAN {
        let mut o = HumanOptions::new()
            .list_style(*list_style)
            .unit_display(*unit_display)
            .show_zeros(*show_zeros);
        if let Some(digits) = max_frac {
            o = o.maximum_fraction_digits(*digits);
        }
        let d = dur(input);
        assert_eq!(
            d.to_human_with(&o),
            *expected,
            "{input:?} {list_style:?} {unit_display:?} zeros={show_zeros} frac={max_frac:?}"
        );
    }
}

#[test]
fn to_human_verified_list_of_the_research_report() {
    let _guard = common::zoned_ctx_utc();
    // R§4.10
    let d = dur(&[
        ("months", 1.0),
        ("weeks", 0.0),
        ("hours", 5.0),
        ("minutes", 6.0),
    ]);
    assert_eq!(d.to_human(), "1 month, 0 weeks, 5 hours, 6 minutes");
    assert_eq!(
        d.to_human_with(&HumanOptions::new().list_style(ListStyle::Long)),
        "1 month, 0 weeks, 5 hours, and 6 minutes"
    );
    assert_eq!(
        d.to_human_with(&HumanOptions::new().unit_display(UnitDisplay::Short)),
        "1 mth, 0 wks, 5 hr, 6 min"
    );
    assert_eq!(
        d.to_human_with(&HumanOptions::new().show_zeros(false)),
        "1 month, 5 hours, 6 minutes"
    );
    assert_eq!(
        dur(&[("quarters", 2.0), ("months", 1.0)]).to_human(),
        "7 months"
    );
    assert_eq!(dur(&[]).to_human(), "");
    assert_eq!(dur(&[("seconds", 1.5)]).to_human(), "1.5 seconds");
    assert_eq!(dur(&[("days", -2.0)]).to_human(), "-2 days");
    // Nothing is normalized.
    assert_eq!(dur(&[("minutes", 90.0)]).to_human(), "90 minutes");
    // Defaults.
    assert_eq!(d.to_human_with(&HumanOptions::default()), d.to_human());
}

#[test]
fn to_human_numbering_systems() {
    let _guard = common::zoned_ctx_utc();
    let o = DurationOptions::new().numbering_system(NumberingSystem::Arab);
    let d = Duration::from_object_with(object(&[("hours", 1.0), ("minutes", 2.0)]), &o).unwrap();
    assert_eq!(d.to_human(), "\u{661} hour, \u{662} minutes");
    let d = Duration::from_object_with(object(&[("hours", 1.5), ("minutes", -2.0)]), &o).unwrap();
    assert_eq!(
        d.to_human(),
        "\u{661}\u{66b}\u{665} hours, \u{61c}-\u{662} minutes"
    );
}

#[test]
fn to_human_uses_the_conversion_table_for_quarters() {
    let _guard = common::zoned_ctx_utc();
    let o = DurationOptions::new().conversion_accuracy(xtime::ConversionAccuracy::Longterm);
    let d = Duration::from_object_with(object(&[("quarters", 1.0), ("months", 1.0)]), &o).unwrap();
    assert_eq!(d.to_human(), "4 months");
    // A zero quarter does not create a months entry.
    assert_eq!(dur(&[("quarters", 0.0)]).to_human(), "");
    assert_eq!(
        dur(&[("quarters", 0.0), ("months", 0.0)]).to_human(),
        "0 months"
    );
}

#[test]
fn to_human_en_gb() {
    let _guard = common::zoned_ctx_utc();
    if !has_unit_data("en-GB") {
        println!("skipped: no en-GB unit and list patterns yet");
        return;
    }
    let d = dur_in(
        &[
            ("months", 1.0),
            ("weeks", 2.0),
            ("hours", 5.0),
            ("minutes", 6.0),
        ],
        "en-GB",
    );
    assert_eq!(d.to_human(), "1 month, 2 weeks, 5 hours, 6 minutes");
    assert_eq!(
        d.to_human_with(&HumanOptions::new().list_style(ListStyle::Long)),
        "1 month, 2 weeks, 5 hours and 6 minutes"
    );
    assert_eq!(
        d.to_human_with(&HumanOptions::new().list_style(ListStyle::Short)),
        "1 month, 2 weeks, 5 hours and 6 minutes"
    );
    assert_eq!(
        d.to_human_with(&HumanOptions::new().unit_display(UnitDisplay::Short)),
        "1 mth, 2 wks, 5 hrs, 6 mins"
    );
    assert_eq!(
        d.to_human_with(&HumanOptions::new().unit_display(UnitDisplay::Narrow)),
        "1m, 2w, 5h, 6m"
    );
}

#[test]
fn to_human_other_locales() {
    let _guard = common::zoned_ctx_utc();
    // R§4.10: fr {hours: 1, minutes: 2}.
    if has_unit_data("fr") {
        let d = dur_in(&[("hours", 1.0), ("minutes", 2.0)], "fr");
        assert_eq!(d.to_human(), "1\u{a0}heure, 2 minutes");
    } else {
        println!("skipped: no fr unit and list patterns");
    }
    if has_unit_data("de") {
        let d = dur_in(&[("hours", 1.5)], "de");
        assert_eq!(d.to_human(), "1,5 Stunden");
    } else {
        println!("skipped: no de unit and list patterns");
    }
}

#[test]
fn to_human_never_panics() {
    let _guard = common::zoned_ctx_utc();
    let mut rng = Rng::from_env();
    for _ in 0..iters().min(5000) {
        let mut pairs: Vec<(&str, f64)> = Vec::new();
        for unit in Unit::ALL {
            if rng.coin() {
                let v = match rng.below(4) {
                    0 => 0.0,
                    1 => rng.range_i64(-5, 5) as f64,
                    2 => (rng.unit_f64() - 0.5) * 1e6,
                    _ => (rng.unit_f64() - 0.5) * 1e300,
                };
                pairs.push((unit.plural(), v));
            }
        }
        let d = dur(&pairs);
        for list_style in [ListStyle::Long, ListStyle::Short, ListStyle::Narrow] {
            for unit_display in [UnitDisplay::Long, UnitDisplay::Short, UnitDisplay::Narrow] {
                let o = HumanOptions::new()
                    .list_style(list_style)
                    .unit_display(unit_display)
                    .show_zeros(rng.coin())
                    .maximum_fraction_digits(u8::try_from(rng.below(256)).unwrap());
                let text = d.to_human_with(&o);
                assert!(!text.contains("NaN") && !text.contains("inf"), "{text}");
                if pairs.is_empty() {
                    assert_eq!(text, "");
                }
            }
        }
    }
}

// ---------------------------------------------------------------- Luxon's outputs

const TO_FORMAT: &[FormatCase] = &[
    (
        &[("years", 1.0), ("days", 6.0), ("seconds", 2.0)],
        "y d s",
        true,
        SignMode::Negative,
        "1 6 2",
    ),
    (
        &[("years", 1.0), ("days", 6.0), ("seconds", 2.0)],
        "yy dd sss",
        true,
        SignMode::Negative,
        "01 06 002",
    ),
    (
        &[("years", 1.0), ("days", 6.0), ("seconds", 2.0)],
        "M S",
        true,
        SignMode::Negative,
        "12 518402000",
    ),
    (
        &[("minutes", 90.0)],
        "hh:mm:ss",
        true,
        SignMode::Negative,
        "01:30:00",
    ),
    (
        &[("milliseconds", 1500.0)],
        "s.SSS",
        true,
        SignMode::Negative,
        "1.500",
    ),
    (
        &[("days", 1.0)],
        "w d 'days'",
        true,
        SignMode::Negative,
        "0 1 days",
    ),
    (
        &[("hours", 2.0)],
        "q Q x",
        true,
        SignMode::Negative,
        "q Q x",
    ),
    (&[("hours", -1.5)], "h", true, SignMode::Negative, "-2"),
    (&[("hours", 1.5)], "h", true, SignMode::Negative, "1"),
    (
        &[("days", -6.0), ("seconds", -2.0)],
        "d s",
        true,
        SignMode::Negative,
        "-6 -2",
    ),
    (
        &[("minutes", -1.0), ("seconds", -30.0)],
        "m:ss",
        true,
        SignMode::Negative,
        "-1:-30",
    ),
    (
        &[("seconds", -30.0)],
        "m:ss",
        true,
        SignMode::Negative,
        "0:-30",
    ),
    (
        &[("hours", 1.0), ("minutes", 2.0), ("seconds", 3.0)],
        "h 'hours' m 'minutes'",
        true,
        SignMode::Negative,
        "1 hours 2 minutes",
    ),
    (
        &[("hours", 1.0)],
        "hh'h'mm'm'",
        true,
        SignMode::Negative,
        "01h00m",
    ),
    (&[("hours", 1.0)], "", true, SignMode::Negative, ""),
    (
        &[("hours", 1.0)],
        "'literal only'",
        true,
        SignMode::Negative,
        "literal only",
    ),
    (
        &[("seconds", 3661.0)],
        "h:mm:ss",
        true,
        SignMode::Negative,
        "1:01:01",
    ),
    (
        &[("seconds", 3661.0)],
        "hhhhh:m:s",
        true,
        SignMode::Negative,
        "00001:1:1",
    ),
    (
        &[("milliseconds", 123456789.0)],
        "d h m s S",
        true,
        SignMode::Negative,
        "1 10 17 36 789",
    ),
    (
        &[("years", 2.0), ("months", 3.0)],
        "y M",
        true,
        SignMode::Negative,
        "2 3",
    ),
    (
        &[("years", 2.0), ("months", 3.0)],
        "M",
        true,
        SignMode::Negative,
        "27",
    ),
    (&[("weeks", 3.0)], "d", true, SignMode::Negative, "21"),
    (&[("weeks", 3.0)], "w d", true, SignMode::Negative, "3 0"),
    (&[("quarters", 2.0)], "M", true, SignMode::Negative, "6"),
    (&[("quarters", 2.0)], "y M", true, SignMode::Negative, "0 6"),
    (&[("hours", 1.5)], "h m", true, SignMode::Negative, "1 30"),
    (&[("hours", 1.0)], "h''m", true, SignMode::Negative, "1'0"),
    (
        &[("hours", 1.0)],
        "h 'it''s' m",
        true,
        SignMode::Negative,
        "1 its 0",
    ),
    (
        &[("seconds", 0.5)],
        "s S",
        true,
        SignMode::Negative,
        "0 500",
    ),
    (&[("seconds", 59.9999)], "s", true, SignMode::Negative, "59"),
    (&[], "h:mm", true, SignMode::Negative, "0:00"),
    (&[("hours", 0.0)], "h", true, SignMode::Negative, "0"),
    (
        &[("seconds", 1e21)],
        "s",
        true,
        SignMode::Negative,
        "1000000000000000000000",
    ),
    (
        &[("seconds", 12345678.0)],
        "s",
        true,
        SignMode::Negative,
        "12345678",
    ),
    (
        &[("hours", 1.0), ("minutes", -90.0)],
        "h m",
        true,
        SignMode::Negative,
        "0 -30",
    ),
    (
        &[("hours", -1.0), ("minutes", 90.0)],
        "h m",
        true,
        SignMode::Negative,
        "0 30",
    ),
    (
        &[("days", 2.0), ("hours", 5.0)],
        "dd-hh-mm-ss-SSS",
        true,
        SignMode::Negative,
        "02-05-00-00-000",
    ),
    (&[("hours", 25.0)], "d:h", true, SignMode::Negative, "1:1"),
    (
        &[("milliseconds", 999.6)],
        "S",
        true,
        SignMode::Negative,
        "999",
    ),
    (
        &[("milliseconds", 0.5)],
        "SSS",
        true,
        SignMode::Negative,
        "000",
    ),
    (
        &[("hours", 2.0)],
        "hh:mm:ss.SSS XYZ y",
        true,
        SignMode::Negative,
        "02:00:00.000 XYZ 0",
    ),
    (
        &[("minutes", 5.0)],
        "mmm sss SSSSS",
        true,
        SignMode::Negative,
        "005 000 00000",
    ),
    (&[("seconds", 90.0)], "m", true, SignMode::Negative, "1"),
    (
        &[("seconds", 90.0)],
        "mm ss",
        true,
        SignMode::Negative,
        "01 30",
    ),
    (&[("years", 1.0)], "yyyy", true, SignMode::Negative, "0001"),
    (
        &[("hours", 2.0)],
        "h\tm\n s",
        true,
        SignMode::Negative,
        "2\t0\n 0",
    ),
    (&[("hours", 2.0)], "hmS", true, SignMode::Negative, "200"),
    (
        &[("days", 1.0)],
        "ddd d dd",
        true,
        SignMode::Negative,
        "001 1 01",
    ),
    (
        &[("hours", 1.0)],
        "h 'unterminated m",
        true,
        SignMode::Negative,
        "1 unterminated m",
    ),
    (&[("hours", 1.0)], "'", true, SignMode::Negative, ""),
    (&[("hours", 1.0)], "''", true, SignMode::Negative, "'"),
    (&[("hours", 1.0)], "h'''m", true, SignMode::Negative, "1'm"),
    (
        &[("hours", 5.0)],
        "h h hh",
        true,
        SignMode::Negative,
        "5 5 05",
    ),
    (
        &[("days", 3.0)],
        "D H Y W",
        true,
        SignMode::Negative,
        "D H Y W",
    ),
    (
        &[("hours", 1.0), ("minutes", 30.0)],
        "h\u{e9}m",
        true,
        SignMode::Negative,
        "1\u{e9}30",
    ),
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
        "y M w d h m s S",
        true,
        SignMode::Negative,
        "1 2 3 4 5 6 7 8",
    ),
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
        "S s m h d w M y",
        true,
        SignMode::Negative,
        "8 7 6 5 4 3 2 1",
    ),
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
        "d",
        true,
        SignMode::Negative,
        "450",
    ),
    (
        &[("quarters", 1.0), ("hours", 1.0)],
        "h",
        true,
        SignMode::Negative,
        "2185",
    ),
    (&[("hours", 1.5)], "h", false, SignMode::Negative, "1.5"),
    (&[("hours", -1.5)], "h", false, SignMode::Negative, "-1.5"),
    (
        &[("seconds", 1.23456)],
        "s",
        false,
        SignMode::Negative,
        "1.235",
    ),
    (
        &[("seconds", 1.2345)],
        "s",
        false,
        SignMode::Negative,
        "1.235",
    ),
    (
        &[("seconds", 1.0005)],
        "ss",
        false,
        SignMode::Negative,
        "01.001",
    ),
    (
        &[("seconds", 59.9996)],
        "s",
        false,
        SignMode::Negative,
        "60",
    ),
    (
        &[("seconds", -0.0004)],
        "s",
        false,
        SignMode::Negative,
        "-0",
    ),
    (&[("hours", 1.5)], "h m", false, SignMode::Negative, "1 30"),
    (
        &[("minutes", 0.3333333333333333)],
        "mm",
        false,
        SignMode::Negative,
        "00.333",
    ),
    (
        &[("seconds", 2.5)],
        "sss",
        false,
        SignMode::Negative,
        "002.5",
    ),
    (
        &[("seconds", 1e21)],
        "s",
        false,
        SignMode::Negative,
        "1000000000000000000000",
    ),
    (&[("seconds", 1.5e-7)], "s", false, SignMode::Negative, "0"),
    (
        &[("milliseconds", 0.5)],
        "S",
        false,
        SignMode::Negative,
        "0.5",
    ),
    (
        &[("seconds", 1234.5)],
        "s",
        false,
        SignMode::Negative,
        "1234.5",
    ),
    (
        &[("seconds", 0.0005)],
        "s",
        false,
        SignMode::Negative,
        "0.001",
    ),
    (&[("seconds", 0.00049)], "s", false, SignMode::Negative, "0"),
    (
        &[("seconds", 2.0015)],
        "s",
        false,
        SignMode::Negative,
        "2.002",
    ),
    (
        &[("seconds", 1.0005)],
        "s",
        false,
        SignMode::Negative,
        "1.001",
    ),
    (&[("days", 1.25)], "d h", false, SignMode::Negative, "1 6"),
    (
        &[("hours", 0.1), ("minutes", 0.2)],
        "s",
        false,
        SignMode::Negative,
        "372",
    ),
    (
        &[("seconds", 999.9995)],
        "s",
        false,
        SignMode::Negative,
        "1000",
    ),
    (
        &[("seconds", 9.9995)],
        "ss",
        false,
        SignMode::Negative,
        "10",
    ),
    (
        &[("days", -6.0), ("seconds", -2.0)],
        "d s",
        true,
        SignMode::Negative,
        "-6 -2",
    ),
    (
        &[("days", -6.0), ("seconds", -2.0)],
        "d s",
        false,
        SignMode::Negative,
        "-6 -2",
    ),
    (
        &[("days", 6.0), ("seconds", 2.0)],
        "d s",
        true,
        SignMode::Negative,
        "6 2",
    ),
    (
        &[("days", 6.0), ("seconds", 2.0)],
        "d s",
        false,
        SignMode::Negative,
        "6 2",
    ),
    (
        &[("minutes", -1.0), ("seconds", -30.0)],
        "m:ss",
        true,
        SignMode::Negative,
        "-1:-30",
    ),
    (
        &[("minutes", -1.0), ("seconds", -30.0)],
        "m:ss",
        false,
        SignMode::Negative,
        "-1:-30",
    ),
    (
        &[("seconds", -30.0)],
        "m:ss",
        true,
        SignMode::Negative,
        "0:-30",
    ),
    (
        &[("seconds", -30.0)],
        "m:ss",
        false,
        SignMode::Negative,
        "0:-30",
    ),
    (
        &[("seconds", 30.0)],
        "m:ss",
        true,
        SignMode::Negative,
        "0:30",
    ),
    (
        &[("seconds", 30.0)],
        "m:ss",
        false,
        SignMode::Negative,
        "0:30",
    ),
    (&[], "h:mm", true, SignMode::Negative, "0:00"),
    (&[], "h:mm", false, SignMode::Negative, "0:00"),
    (
        &[("hours", 1.0), ("minutes", -90.0)],
        "h:mm",
        true,
        SignMode::Negative,
        "0:-30",
    ),
    (
        &[("hours", 1.0), ("minutes", -90.0)],
        "h:mm",
        false,
        SignMode::Negative,
        "0:-30",
    ),
    (
        &[("hours", -1.0), ("minutes", 30.0)],
        "h:mm:ss",
        true,
        SignMode::Negative,
        "0:-30:00",
    ),
    (
        &[("hours", -1.0), ("minutes", 30.0)],
        "h:mm:ss",
        false,
        SignMode::Negative,
        "0:-30:00",
    ),
    (
        &[("seconds", -3661.0)],
        "hh:mm:ss",
        true,
        SignMode::Negative,
        "-01:-01:-01",
    ),
    (
        &[("seconds", -3661.0)],
        "hh:mm:ss",
        false,
        SignMode::Negative,
        "-01:-01:-01",
    ),
    (
        &[("seconds", -1.0)],
        "h:mm:ss",
        true,
        SignMode::Negative,
        "0:00:-01",
    ),
    (
        &[("seconds", -1.0)],
        "h:mm:ss",
        false,
        SignMode::Negative,
        "0:00:-01",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss",
        true,
        SignMode::Negative,
        "0:00:-01",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss",
        false,
        SignMode::Negative,
        "0:00:-00.001",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss.SSS",
        true,
        SignMode::Negative,
        "0:00:00.-001",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss.SSS",
        false,
        SignMode::Negative,
        "0:00:00.-001",
    ),
    (&[("hours", -1.5)], "h", true, SignMode::Negative, "-2"),
    (&[("hours", -1.5)], "h", false, SignMode::Negative, "-1.5"),
    (
        &[("days", -1.0), ("hours", -2.0)],
        "h 'h' d 'd'",
        true,
        SignMode::Negative,
        "-2 h -1 d",
    ),
    (
        &[("days", -1.0), ("hours", -2.0)],
        "h 'h' d 'd'",
        false,
        SignMode::Negative,
        "-2 h -1 d",
    ),
    (
        &[("seconds", -0.5)],
        "m s",
        true,
        SignMode::Negative,
        "0 -1",
    ),
    (
        &[("seconds", -0.5)],
        "m s",
        false,
        SignMode::Negative,
        "0 -0.5",
    ),
    (&[("hours", 0.0)], "h", true, SignMode::Negative, "0"),
    (&[("hours", 0.0)], "h", false, SignMode::Negative, "0"),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        "m s",
        true,
        SignMode::Negative,
        "1 -1",
    ),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        "m s",
        false,
        SignMode::Negative,
        "1 -0.5",
    ),
    (&[("hours", -5.0)], "x", true, SignMode::Negative, "x"),
    (&[("hours", -5.0)], "x", false, SignMode::Negative, "x"),
    (
        &[("hours", -2.0), ("minutes", -3.0)],
        "h m h m",
        true,
        SignMode::Negative,
        "-2 -3 -2 -3",
    ),
    (
        &[("hours", -2.0), ("minutes", -3.0)],
        "h m h m",
        false,
        SignMode::Negative,
        "-2 -3 -2 -3",
    ),
    (
        &[("days", -6.0), ("seconds", -2.0)],
        "d s",
        true,
        SignMode::All,
        "-6 -2",
    ),
    (
        &[("days", -6.0), ("seconds", -2.0)],
        "d s",
        false,
        SignMode::All,
        "-6 -2",
    ),
    (
        &[("days", 6.0), ("seconds", 2.0)],
        "d s",
        true,
        SignMode::All,
        "+6 +2",
    ),
    (
        &[("days", 6.0), ("seconds", 2.0)],
        "d s",
        false,
        SignMode::All,
        "+6 +2",
    ),
    (
        &[("minutes", -1.0), ("seconds", -30.0)],
        "m:ss",
        true,
        SignMode::All,
        "-1:-30",
    ),
    (
        &[("minutes", -1.0), ("seconds", -30.0)],
        "m:ss",
        false,
        SignMode::All,
        "-1:-30",
    ),
    (&[("seconds", -30.0)], "m:ss", true, SignMode::All, "+0:-30"),
    (
        &[("seconds", -30.0)],
        "m:ss",
        false,
        SignMode::All,
        "+0:-30",
    ),
    (&[("seconds", 30.0)], "m:ss", true, SignMode::All, "+0:+30"),
    (&[("seconds", 30.0)], "m:ss", false, SignMode::All, "+0:+30"),
    (&[], "h:mm", true, SignMode::All, "+0:+00"),
    (&[], "h:mm", false, SignMode::All, "+0:+00"),
    (
        &[("hours", 1.0), ("minutes", -90.0)],
        "h:mm",
        true,
        SignMode::All,
        "+0:-30",
    ),
    (
        &[("hours", 1.0), ("minutes", -90.0)],
        "h:mm",
        false,
        SignMode::All,
        "+0:-30",
    ),
    (
        &[("hours", -1.0), ("minutes", 30.0)],
        "h:mm:ss",
        true,
        SignMode::All,
        "+0:-30:+00",
    ),
    (
        &[("hours", -1.0), ("minutes", 30.0)],
        "h:mm:ss",
        false,
        SignMode::All,
        "+0:-30:+00",
    ),
    (
        &[("seconds", -3661.0)],
        "hh:mm:ss",
        true,
        SignMode::All,
        "-01:-01:-01",
    ),
    (
        &[("seconds", -3661.0)],
        "hh:mm:ss",
        false,
        SignMode::All,
        "-01:-01:-01",
    ),
    (
        &[("seconds", -1.0)],
        "h:mm:ss",
        true,
        SignMode::All,
        "+0:+00:-01",
    ),
    (
        &[("seconds", -1.0)],
        "h:mm:ss",
        false,
        SignMode::All,
        "+0:+00:-01",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss",
        true,
        SignMode::All,
        "+0:+00:-01",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss",
        false,
        SignMode::All,
        "+0:+00:-00.001",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss.SSS",
        true,
        SignMode::All,
        "+0:+00:+00.-001",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss.SSS",
        false,
        SignMode::All,
        "+0:+00:+00.-001",
    ),
    (&[("hours", -1.5)], "h", true, SignMode::All, "-2"),
    (&[("hours", -1.5)], "h", false, SignMode::All, "-1.5"),
    (
        &[("days", -1.0), ("hours", -2.0)],
        "h 'h' d 'd'",
        true,
        SignMode::All,
        "-2 h -1 d",
    ),
    (
        &[("days", -1.0), ("hours", -2.0)],
        "h 'h' d 'd'",
        false,
        SignMode::All,
        "-2 h -1 d",
    ),
    (&[("seconds", -0.5)], "m s", true, SignMode::All, "+0 -1"),
    (&[("seconds", -0.5)], "m s", false, SignMode::All, "+0 -0.5"),
    (&[("hours", 0.0)], "h", true, SignMode::All, "+0"),
    (&[("hours", 0.0)], "h", false, SignMode::All, "+0"),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        "m s",
        true,
        SignMode::All,
        "+1 -1",
    ),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        "m s",
        false,
        SignMode::All,
        "+1 -0.5",
    ),
    (&[("hours", -5.0)], "x", true, SignMode::All, "x"),
    (&[("hours", -5.0)], "x", false, SignMode::All, "x"),
    (
        &[("hours", -2.0), ("minutes", -3.0)],
        "h m h m",
        true,
        SignMode::All,
        "-2 -3 -2 -3",
    ),
    (
        &[("hours", -2.0), ("minutes", -3.0)],
        "h m h m",
        false,
        SignMode::All,
        "-2 -3 -2 -3",
    ),
    (
        &[("days", -6.0), ("seconds", -2.0)],
        "d s",
        true,
        SignMode::NegativeLargestOnly,
        "-6 2",
    ),
    (
        &[("days", -6.0), ("seconds", -2.0)],
        "d s",
        false,
        SignMode::NegativeLargestOnly,
        "-6 2",
    ),
    (
        &[("days", 6.0), ("seconds", 2.0)],
        "d s",
        true,
        SignMode::NegativeLargestOnly,
        "6 2",
    ),
    (
        &[("days", 6.0), ("seconds", 2.0)],
        "d s",
        false,
        SignMode::NegativeLargestOnly,
        "6 2",
    ),
    (
        &[("minutes", -1.0), ("seconds", -30.0)],
        "m:ss",
        true,
        SignMode::NegativeLargestOnly,
        "-1:30",
    ),
    (
        &[("minutes", -1.0), ("seconds", -30.0)],
        "m:ss",
        false,
        SignMode::NegativeLargestOnly,
        "-1:30",
    ),
    (
        &[("seconds", -30.0)],
        "m:ss",
        true,
        SignMode::NegativeLargestOnly,
        "-0:30",
    ),
    (
        &[("seconds", -30.0)],
        "m:ss",
        false,
        SignMode::NegativeLargestOnly,
        "-0:30",
    ),
    (
        &[("seconds", 30.0)],
        "m:ss",
        true,
        SignMode::NegativeLargestOnly,
        "0:30",
    ),
    (
        &[("seconds", 30.0)],
        "m:ss",
        false,
        SignMode::NegativeLargestOnly,
        "0:30",
    ),
    (&[], "h:mm", true, SignMode::NegativeLargestOnly, "0:00"),
    (&[], "h:mm", false, SignMode::NegativeLargestOnly, "0:00"),
    (
        &[("hours", 1.0), ("minutes", -90.0)],
        "h:mm",
        true,
        SignMode::NegativeLargestOnly,
        "-0:30",
    ),
    (
        &[("hours", 1.0), ("minutes", -90.0)],
        "h:mm",
        false,
        SignMode::NegativeLargestOnly,
        "-0:30",
    ),
    (
        &[("hours", -1.0), ("minutes", 30.0)],
        "h:mm:ss",
        true,
        SignMode::NegativeLargestOnly,
        "-0:30:00",
    ),
    (
        &[("hours", -1.0), ("minutes", 30.0)],
        "h:mm:ss",
        false,
        SignMode::NegativeLargestOnly,
        "-0:30:00",
    ),
    (
        &[("seconds", -3661.0)],
        "hh:mm:ss",
        true,
        SignMode::NegativeLargestOnly,
        "-01:01:01",
    ),
    (
        &[("seconds", -3661.0)],
        "hh:mm:ss",
        false,
        SignMode::NegativeLargestOnly,
        "-01:01:01",
    ),
    (
        &[("seconds", -1.0)],
        "h:mm:ss",
        true,
        SignMode::NegativeLargestOnly,
        "-0:00:01",
    ),
    (
        &[("seconds", -1.0)],
        "h:mm:ss",
        false,
        SignMode::NegativeLargestOnly,
        "-0:00:01",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss",
        true,
        SignMode::NegativeLargestOnly,
        "-0:00:00",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss",
        false,
        SignMode::NegativeLargestOnly,
        "-0:00:00.001",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss.SSS",
        true,
        SignMode::NegativeLargestOnly,
        "-0:00:00.001",
    ),
    (
        &[("milliseconds", -1.0)],
        "h:mm:ss.SSS",
        false,
        SignMode::NegativeLargestOnly,
        "-0:00:00.001",
    ),
    (
        &[("hours", -1.5)],
        "h",
        true,
        SignMode::NegativeLargestOnly,
        "-2",
    ),
    (
        &[("hours", -1.5)],
        "h",
        false,
        SignMode::NegativeLargestOnly,
        "-1.5",
    ),
    (
        &[("days", -1.0), ("hours", -2.0)],
        "h 'h' d 'd'",
        true,
        SignMode::NegativeLargestOnly,
        "2 h -1 d",
    ),
    (
        &[("days", -1.0), ("hours", -2.0)],
        "h 'h' d 'd'",
        false,
        SignMode::NegativeLargestOnly,
        "2 h -1 d",
    ),
    (
        &[("seconds", -0.5)],
        "m s",
        true,
        SignMode::NegativeLargestOnly,
        "-0 0",
    ),
    (
        &[("seconds", -0.5)],
        "m s",
        false,
        SignMode::NegativeLargestOnly,
        "-0 0.5",
    ),
    (
        &[("hours", 0.0)],
        "h",
        true,
        SignMode::NegativeLargestOnly,
        "0",
    ),
    (
        &[("hours", 0.0)],
        "h",
        false,
        SignMode::NegativeLargestOnly,
        "0",
    ),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        "m s",
        true,
        SignMode::NegativeLargestOnly,
        "1 1",
    ),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        "m s",
        false,
        SignMode::NegativeLargestOnly,
        "1 0.5",
    ),
    (
        &[("hours", -5.0)],
        "x",
        true,
        SignMode::NegativeLargestOnly,
        "x",
    ),
    (
        &[("hours", -5.0)],
        "x",
        false,
        SignMode::NegativeLargestOnly,
        "x",
    ),
    (
        &[("hours", -2.0), ("minutes", -3.0)],
        "h m h m",
        true,
        SignMode::NegativeLargestOnly,
        "-2 3 -2 3",
    ),
    (
        &[("hours", -2.0), ("minutes", -3.0)],
        "h m h m",
        false,
        SignMode::NegativeLargestOnly,
        "-2 3 -2 3",
    ),
];

const NUMBERING: &[(NumberingSystem, &str, &str, &str)] = &[
    (
        NumberingSystem::Arab,
        "\u{61c}-\u{661}\u{662}:\u{61c}-\u{663}\u{665}",
        "\u{61c}-\u{661}\u{662} \u{61c}-\u{663}\u{664}\u{66b}\u{665}",
        "\u{61c}+\u{660}\u{661}\u{662} \u{61c}+\u{663}\u{664}\u{66b}\u{665}",
    ),
    (
        NumberingSystem::Arabext,
        "\u{200e}-\u{200e}\u{6f1}\u{6f2}:\u{200e}-\u{200e}\u{6f3}\u{6f5}",
        "\u{200e}-\u{200e}\u{6f1}\u{6f2} \u{200e}-\u{200e}\u{6f3}\u{6f4}\u{66b}\u{6f5}",
        "\u{200e}+\u{200e}\u{6f0}\u{6f1}\u{6f2} \u{200e}+\u{200e}\u{6f3}\u{6f4}\u{66b}\u{6f5}",
    ),
    (
        NumberingSystem::Bali,
        "-\u{1b51}\u{1b52}:-\u{1b53}\u{1b55}",
        "-\u{1b51}\u{1b52} -\u{1b53}\u{1b54}.\u{1b55}",
        "+\u{1b50}\u{1b51}\u{1b52} +\u{1b53}\u{1b54}.\u{1b55}",
    ),
    (
        NumberingSystem::Beng,
        "-\u{9e7}\u{9e8}:-\u{9e9}\u{9eb}",
        "-\u{9e7}\u{9e8} -\u{9e9}\u{9ea}.\u{9eb}",
        "+\u{9e6}\u{9e7}\u{9e8} +\u{9e9}\u{9ea}.\u{9eb}",
    ),
    (
        NumberingSystem::Deva,
        "-\u{967}\u{968}:-\u{969}\u{96b}",
        "-\u{967}\u{968} -\u{969}\u{96a}.\u{96b}",
        "+\u{966}\u{967}\u{968} +\u{969}\u{96a}.\u{96b}",
    ),
    (
        NumberingSystem::Fullwide,
        "-\u{ff11}\u{ff12}:-\u{ff13}\u{ff15}",
        "-\u{ff11}\u{ff12} -\u{ff13}\u{ff14}.\u{ff15}",
        "+\u{ff10}\u{ff11}\u{ff12} +\u{ff13}\u{ff14}.\u{ff15}",
    ),
    (
        NumberingSystem::Gujr,
        "-\u{ae7}\u{ae8}:-\u{ae9}\u{aeb}",
        "-\u{ae7}\u{ae8} -\u{ae9}\u{aea}.\u{aeb}",
        "+\u{ae6}\u{ae7}\u{ae8} +\u{ae9}\u{aea}.\u{aeb}",
    ),
    (
        NumberingSystem::Hanidec,
        "-\u{4e00}\u{4e8c}:-\u{4e09}\u{4e94}",
        "-\u{4e00}\u{4e8c} -\u{4e09}\u{56db}.\u{4e94}",
        "+\u{3007}\u{4e00}\u{4e8c} +\u{4e09}\u{56db}.\u{4e94}",
    ),
    (
        NumberingSystem::Khmr,
        "-\u{17e1}\u{17e2}:-\u{17e3}\u{17e5}",
        "-\u{17e1}\u{17e2} -\u{17e3}\u{17e4}.\u{17e5}",
        "+\u{17e0}\u{17e1}\u{17e2} +\u{17e3}\u{17e4}.\u{17e5}",
    ),
    (
        NumberingSystem::Knda,
        "-\u{ce7}\u{ce8}:-\u{ce9}\u{ceb}",
        "-\u{ce7}\u{ce8} -\u{ce9}\u{cea}.\u{ceb}",
        "+\u{ce6}\u{ce7}\u{ce8} +\u{ce9}\u{cea}.\u{ceb}",
    ),
    (
        NumberingSystem::Laoo,
        "-\u{ed1}\u{ed2}:-\u{ed3}\u{ed5}",
        "-\u{ed1}\u{ed2} -\u{ed3}\u{ed4}.\u{ed5}",
        "+\u{ed0}\u{ed1}\u{ed2} +\u{ed3}\u{ed4}.\u{ed5}",
    ),
    (NumberingSystem::Latn, "-12:-35", "-12 -34.5", "+012 +34.5"),
    (
        NumberingSystem::Limb,
        "-\u{1947}\u{1948}:-\u{1949}\u{194b}",
        "-\u{1947}\u{1948} -\u{1949}\u{194a}.\u{194b}",
        "+\u{1946}\u{1947}\u{1948} +\u{1949}\u{194a}.\u{194b}",
    ),
    (
        NumberingSystem::Mlym,
        "-\u{d67}\u{d68}:-\u{d69}\u{d6b}",
        "-\u{d67}\u{d68} -\u{d69}\u{d6a}.\u{d6b}",
        "+\u{d66}\u{d67}\u{d68} +\u{d69}\u{d6a}.\u{d6b}",
    ),
    (
        NumberingSystem::Mong,
        "-\u{1811}\u{1812}:-\u{1813}\u{1815}",
        "-\u{1811}\u{1812} -\u{1813}\u{1814}.\u{1815}",
        "+\u{1810}\u{1811}\u{1812} +\u{1813}\u{1814}.\u{1815}",
    ),
    (
        NumberingSystem::Mymr,
        "-\u{1041}\u{1042}:-\u{1043}\u{1045}",
        "-\u{1041}\u{1042} -\u{1043}\u{1044}.\u{1045}",
        "+\u{1040}\u{1041}\u{1042} +\u{1043}\u{1044}.\u{1045}",
    ),
    (
        NumberingSystem::Orya,
        "-\u{b67}\u{b68}:-\u{b69}\u{b6b}",
        "-\u{b67}\u{b68} -\u{b69}\u{b6a}.\u{b6b}",
        "+\u{b66}\u{b67}\u{b68} +\u{b69}\u{b6a}.\u{b6b}",
    ),
    (
        NumberingSystem::Tamldec,
        "-\u{be7}\u{be8}:-\u{be9}\u{beb}",
        "-\u{be7}\u{be8} -\u{be9}\u{bea}.\u{beb}",
        "+\u{be6}\u{be7}\u{be8} +\u{be9}\u{bea}.\u{beb}",
    ),
    (
        NumberingSystem::Telu,
        "-\u{c67}\u{c68}:-\u{c69}\u{c6b}",
        "-\u{c67}\u{c68} -\u{c69}\u{c6a}.\u{c6b}",
        "+\u{c66}\u{c67}\u{c68} +\u{c69}\u{c6a}.\u{c6b}",
    ),
    (
        NumberingSystem::Thai,
        "-\u{e51}\u{e52}:-\u{e53}\u{e55}",
        "-\u{e51}\u{e52} -\u{e53}\u{e54}.\u{e55}",
        "+\u{e50}\u{e51}\u{e52} +\u{e53}\u{e54}.\u{e55}",
    ),
    (
        NumberingSystem::Tibt,
        "-\u{f21}\u{f22}:-\u{f23}\u{f25}",
        "-\u{f21}\u{f22} -\u{f23}\u{f24}.\u{f25}",
        "+\u{f20}\u{f21}\u{f22} +\u{f23}\u{f24}.\u{f25}",
    ),
];

const TO_HUMAN: &[HumanCase] = &[
    (
        &[
            ("months", 1.0),
            ("weeks", 0.0),
            ("hours", 5.0),
            ("minutes", 6.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 month, 0 weeks, 5 hours, 6 minutes",
    ),
    (
        &[
            ("months", 1.0),
            ("weeks", 0.0),
            ("hours", 5.0),
            ("minutes", 6.0),
        ],
        ListStyle::Long,
        UnitDisplay::Long,
        true,
        None,
        "1 month, 0 weeks, 5 hours, and 6 minutes",
    ),
    (
        &[
            ("months", 1.0),
            ("weeks", 0.0),
            ("hours", 5.0),
            ("minutes", 6.0),
        ],
        ListStyle::Short,
        UnitDisplay::Long,
        true,
        None,
        "1 month, 0 weeks, 5 hours, & 6 minutes",
    ),
    (
        &[
            ("months", 1.0),
            ("weeks", 0.0),
            ("hours", 5.0),
            ("minutes", 6.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Short,
        true,
        None,
        "1 mth, 0 wks, 5 hr, 6 min",
    ),
    (
        &[
            ("months", 1.0),
            ("weeks", 0.0),
            ("hours", 5.0),
            ("minutes", 6.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Narrow,
        true,
        None,
        "1m, 0w, 5h, 6m",
    ),
    (
        &[
            ("months", 1.0),
            ("weeks", 0.0),
            ("hours", 5.0),
            ("minutes", 6.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Long,
        false,
        None,
        "1 month, 5 hours, 6 minutes",
    ),
    (
        &[("quarters", 2.0), ("months", 1.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "7 months",
    ),
    (
        &[("quarters", 2.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "6 months",
    ),
    (
        &[("quarters", 0.0), ("months", 0.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "0 months",
    ),
    (
        &[("quarters", 0.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "",
    ),
    (&[], ListStyle::Narrow, UnitDisplay::Long, true, None, ""),
    (
        &[("seconds", 1.5)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1.5 seconds",
    ),
    (
        &[("days", -2.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "-2 days",
    ),
    (
        &[("days", -1.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "-1 day",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Long,
        UnitDisplay::Long,
        true,
        None,
        "1 year, 1 month, 1 week, 1 day, 1 hour, 1 minute, 1 second, and 1 millisecond",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Long,
        UnitDisplay::Long,
        true,
        None,
        "2 years, 2 months, 2 weeks, 2 days, 2 hours, 2 minutes, 2 seconds, and 2 milliseconds",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Short,
        UnitDisplay::Long,
        true,
        None,
        "1 year, 1 month, 1 week, 1 day, 1 hour, 1 minute, 1 second, & 1 millisecond",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Short,
        UnitDisplay::Long,
        true,
        None,
        "2 years, 2 months, 2 weeks, 2 days, 2 hours, 2 minutes, 2 seconds, & 2 milliseconds",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 year, 1 month, 1 week, 1 day, 1 hour, 1 minute, 1 second, 1 millisecond",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "2 years, 2 months, 2 weeks, 2 days, 2 hours, 2 minutes, 2 seconds, 2 milliseconds",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Long,
        UnitDisplay::Short,
        true,
        None,
        "1 yr, 1 mth, 1 wk, 1 day, 1 hr, 1 min, 1 sec, and 1 ms",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Long,
        UnitDisplay::Short,
        true,
        None,
        "2 yrs, 2 mths, 2 wks, 2 days, 2 hr, 2 min, 2 sec, and 2 ms",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Short,
        UnitDisplay::Short,
        true,
        None,
        "1 yr, 1 mth, 1 wk, 1 day, 1 hr, 1 min, 1 sec, & 1 ms",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Short,
        UnitDisplay::Short,
        true,
        None,
        "2 yrs, 2 mths, 2 wks, 2 days, 2 hr, 2 min, 2 sec, & 2 ms",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Short,
        true,
        None,
        "1 yr, 1 mth, 1 wk, 1 day, 1 hr, 1 min, 1 sec, 1 ms",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Short,
        true,
        None,
        "2 yrs, 2 mths, 2 wks, 2 days, 2 hr, 2 min, 2 sec, 2 ms",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Long,
        UnitDisplay::Narrow,
        true,
        None,
        "1y, 1m, 1w, 1d, 1h, 1m, 1s, and 1ms",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Long,
        UnitDisplay::Narrow,
        true,
        None,
        "2y, 2m, 2w, 2d, 2h, 2m, 2s, and 2ms",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Short,
        UnitDisplay::Narrow,
        true,
        None,
        "1y, 1m, 1w, 1d, 1h, 1m, 1s, & 1ms",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Short,
        UnitDisplay::Narrow,
        true,
        None,
        "2y, 2m, 2w, 2d, 2h, 2m, 2s, & 2ms",
    ),
    (
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Narrow,
        true,
        None,
        "1y, 1m, 1w, 1d, 1h, 1m, 1s, 1ms",
    ),
    (
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 2.0),
            ("seconds", 2.0),
            ("milliseconds", 2.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Narrow,
        true,
        None,
        "2y, 2m, 2w, 2d, 2h, 2m, 2s, 2ms",
    ),
    (
        &[("hours", 1.0)],
        ListStyle::Long,
        UnitDisplay::Long,
        true,
        None,
        "1 hour",
    ),
    (
        &[("hours", 1.0), ("minutes", 2.0)],
        ListStyle::Long,
        UnitDisplay::Long,
        true,
        None,
        "1 hour and 2 minutes",
    ),
    (
        &[("hours", 1.0), ("minutes", 2.0), ("seconds", 3.0)],
        ListStyle::Long,
        UnitDisplay::Long,
        true,
        None,
        "1 hour, 2 minutes, and 3 seconds",
    ),
    (
        &[
            ("days", 4.0),
            ("hours", 1.0),
            ("minutes", 2.0),
            ("seconds", 3.0),
        ],
        ListStyle::Long,
        UnitDisplay::Long,
        true,
        None,
        "4 days, 1 hour, 2 minutes, and 3 seconds",
    ),
    (
        &[("hours", 1.0)],
        ListStyle::Short,
        UnitDisplay::Long,
        true,
        None,
        "1 hour",
    ),
    (
        &[("hours", 1.0), ("minutes", 2.0)],
        ListStyle::Short,
        UnitDisplay::Long,
        true,
        None,
        "1 hour & 2 minutes",
    ),
    (
        &[("hours", 1.0), ("minutes", 2.0), ("seconds", 3.0)],
        ListStyle::Short,
        UnitDisplay::Long,
        true,
        None,
        "1 hour, 2 minutes, & 3 seconds",
    ),
    (
        &[
            ("days", 4.0),
            ("hours", 1.0),
            ("minutes", 2.0),
            ("seconds", 3.0),
        ],
        ListStyle::Short,
        UnitDisplay::Long,
        true,
        None,
        "4 days, 1 hour, 2 minutes, & 3 seconds",
    ),
    (
        &[("hours", 1.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 hour",
    ),
    (
        &[("hours", 1.0), ("minutes", 2.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 hour, 2 minutes",
    ),
    (
        &[("hours", 1.0), ("minutes", 2.0), ("seconds", 3.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 hour, 2 minutes, 3 seconds",
    ),
    (
        &[
            ("days", 4.0),
            ("hours", 1.0),
            ("minutes", 2.0),
            ("seconds", 3.0),
        ],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "4 days, 1 hour, 2 minutes, 3 seconds",
    ),
    (
        &[("seconds", 12345.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "12345 seconds",
    ),
    (
        &[("seconds", 1234567.891)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1234567.891 seconds",
    ),
    (
        &[("seconds", 1.23456)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1.235 seconds",
    ),
    (
        &[("seconds", 1.0004)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 second",
    ),
    (
        &[("seconds", 0.9996)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 second",
    ),
    (
        &[("seconds", 1.23456)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        Some(0),
        "1 second",
    ),
    (
        &[("seconds", 1.5)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        Some(0),
        "2 seconds",
    ),
    (
        &[("seconds", 2.5)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        Some(0),
        "3 seconds",
    ),
    (
        &[("seconds", 1.23456)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        Some(5),
        "1.23456 seconds",
    ),
    (
        &[("seconds", 1.23456)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        Some(1),
        "1.2 seconds",
    ),
    (
        &[("hours", 0.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "0 hours",
    ),
    (
        &[("hours", 0.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        false,
        None,
        "",
    ),
    (
        &[("hours", 0.0), ("minutes", 0.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        false,
        None,
        "",
    ),
    (
        &[("hours", -0.0001)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "-0 hours",
    ),
    (
        &[("hours", 1.0), ("minutes", -30.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 hour, -30 minutes",
    ),
    (
        &[("seconds", 1e21)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1000000000000000000000 seconds",
    ),
    (
        &[("seconds", 1e-7)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "0 seconds",
    ),
    (
        &[("quarters", 1.5), ("months", 0.5)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "5 months",
    ),
    (
        &[("years", 1.0), ("quarters", 1.0)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        false,
        None,
        "1 year, 3 months",
    ),
    (
        &[("seconds", -1.5), ("milliseconds", 1.0)],
        ListStyle::Narrow,
        UnitDisplay::Narrow,
        true,
        None,
        "-1.5s, 1ms",
    ),
    (
        &[("seconds", -1.5), ("milliseconds", 1.0)],
        ListStyle::Narrow,
        UnitDisplay::Short,
        true,
        None,
        "-1.5 sec, 1 ms",
    ),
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
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "0 years, 0 months, 0 weeks, 0 days, 0 hours, 0 minutes, 0 seconds, 0 milliseconds",
    ),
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
        ListStyle::Narrow,
        UnitDisplay::Long,
        false,
        None,
        "",
    ),
    (
        &[("years", 1.0), ("days", 0.0), ("seconds", 1.0)],
        ListStyle::Long,
        UnitDisplay::Long,
        false,
        None,
        "1 year and 1 second",
    ),
    (
        &[("hours", 0.5)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "0.5 hours",
    ),
    (
        &[("hours", 1.9999)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "2 hours",
    ),
    (
        &[("hours", 0.99999)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "1 hour",
    ),
    (
        &[("minutes", -1.0001)],
        ListStyle::Narrow,
        UnitDisplay::Long,
        true,
        None,
        "-1 minute",
    ),
];

// ---------------------------------------------------------------------
// Review findings (docs/review/duration-interval-info.md)

/// Finding 7: in the `arab` numbering system French writes U+200F before
/// the plus sign; the other locales write U+061C (as before the minus).
#[test]
fn arab_plus_sign_follows_the_locale() {
    let all = DurationFormatOptions::new().sign_mode(SignMode::All);
    let one = |tag: &str| {
        let o = DurationOptions::new()
            .locale(tag)
            .numbering_system(NumberingSystem::Arab);
        Duration::from_object_with(DurationObject::new().hours(1), &o).unwrap()
    };
    assert_eq!(one("en-US").to_format_with("h", all), "\u{61c}+١");
    assert_eq!(one("en-US").negate().to_format_with("h", all), "\u{61c}-١");
    if Locale::is_available("fr") {
        assert_eq!(one("fr").to_format_with("h", all), "\u{200f}+١");
        assert_eq!(one("fr").negate().to_format_with("h", all), "\u{61c}-١");
        assert_eq!(one("de").to_format_with("h", all), "\u{61c}+١");
        assert_eq!(one("ru").to_format_with("h", all), "\u{61c}+١");
    }
    // A registered locale that leaves the signs empty gets the default.
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "tlw".into();
    data.arab_signs = ["".into(), "".into()];
    Locale::register(data).unwrap();
    assert_eq!(one("tlw").to_format_with("h", all), "\u{61c}+١");
}

/// Finding 8: `DurationFormatOptions` has the builder style of the other
/// option types, and the struct literal still works.
#[test]
fn format_options_builders() {
    const O: DurationFormatOptions = DurationFormatOptions::new()
        .floor(false)
        .sign_mode(SignMode::NegativeLargestOnly);
    assert_eq!(
        O,
        DurationFormatOptions {
            floor: false,
            sign_mode: SignMode::NegativeLargestOnly
        }
    );
    assert_eq!(
        DurationFormatOptions::new(),
        DurationFormatOptions::default()
    );
    let d = Duration::from_object(DurationObject::new().minutes(-1).seconds(-30.5)).unwrap();
    assert_eq!(d.to_format_with("m:ss", O), "-1:30.5");
}

/// Finding 2: an opposite-sign remainder smaller than one unit is kept, in
/// `shift_to` and in `normalize` (Luxon master does the same).
#[test]
fn sign_of_a_small_opposite_remainder_is_kept() {
    let d = Duration::from_object(DurationObject::new().quarters(-17).minutes(11559)).unwrap();
    let s = d.shift_to(Unit::Day | Unit::Hour);
    assert_eq!((s.days(), s.hours()), (-1539.0, 0.65));
    let d = Duration::from_object(DurationObject::new().minutes(1).seconds(-0.5)).unwrap();
    let n = d.normalize();
    assert_eq!((n.minutes(), n.seconds()), (1.0, -0.5));
}

/// Finding 1: the reference is Luxon master at commit f427515. These are
/// the values of that commit; the published 3.7.2 release returns the
/// values in the comments (`docs/plan/deviations.md`, "Luxon master").
#[test]
fn values_follow_luxon_master_not_the_published_release() {
    let weeks = Duration::from_object(DurationObject::new().weeks(66)).unwrap();
    let s = weeks.shift_to(Unit::Year | Unit::Second);
    // 3.7.2: {years: 1, seconds: 8380800}.
    assert_eq!((s.years(), s.seconds()), (1.0, 8_467_200.0));
    let d = Duration::from_object(DurationObject::new().days(1.1)).unwrap();
    // 3.7.2: 2.4000000000000004.
    assert_eq!(
        d.shift_to(Unit::Day | Unit::Hour).hours(),
        2.400000000000002
    );
    let q = Duration::from_object(DurationObject::new().quarters(2).months(1)).unwrap();
    // 3.7.2 throws a RangeError.
    assert_eq!(q.to_human(), "7 months");
    let tiny = Duration::from_object(DurationObject::new().hours(1e-7)).unwrap();
    // 3.7.2: "PT1e-7H".
    assert_eq!(tiny.to_iso(), "PT0.0000001H");
    let neg = Duration::from_object(DurationObject::new().hours(0).minutes(-30)).unwrap();
    let largest = DurationFormatOptions::new().sign_mode(SignMode::NegativeLargestOnly);
    // 3.7.2: "0:30".
    assert_eq!(neg.to_format_with("h:mm", largest), "-0:30");
    let days = Duration::from_object(DurationObject::new().days(400)).unwrap();
    // 3.7.2: {years: 1, months: 2, weeks: 1, days: 1}.
    assert_eq!(
        days.rescale().to_object(),
        DurationObject::new().years(1).months(1).days(5)
    );
}
