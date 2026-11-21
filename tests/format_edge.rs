// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Formatting edge cases: input caps, hostile format strings, the research
//! report's formatting rows (R§7.6) and the relative-time rows of R§3.11
//! that depend on the clock.

#[macro_use]
mod common;
mod format_support;

use format_support::*;
use xtime::{
    DateTime, Duration, DurationObject, FormatOptions, FormatOverrides, IsoOptions, LocaleOptions,
    NumberingSystem, RelativeOptions, RelativeStyle, Rounding, Unit,
};

/// R§7.6, rows 1 to 8, 11 and 14 (rows 9 and 10 need the Islamic and
/// Hebrew calendars, which are not built in; rows 12, 13 and 15 belong to
/// Duration and Interval).
#[test]
#[rustfmt::skip]
fn research_edge_case_rows() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 13, 7, 4, 54);
    eq(dt.to_format("yyyyy"), "yyyyy");
    eq(utc(-44, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy yyyyyy G GG GGGGG"), "-44 44 -0044 -000044 BC Before Christ B");
    eq(utc(5, 3, 15, 0, 0, 0, 0).to_format("y yy yyyy"), "5 05 0005");
    eq(dt.to_format("MMM d ''yy"), "Aug 6 '14");
    eq(dt.to_format("'it''s'"), "its");
    #[cfg(feature = "locales")]
    eq(dt.set_locale("ru").to_format("LLLL | MMMM"), "август | августа");
    let arab = dt.reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Arab)).unwrap();
    eq(arab.to_format("yyyy-MM-dd"), "٢٠١٤-٠٨-٠٦");
    eq(dt.set_locale("en-US-u-nu-thai").to_format("yyyy"), "๒๐๑๔");
    eq(DateTime::now().to_relative().unwrap(), "in 0 seconds");
    done();
}

#[test]
fn research_row_11_local_mean_time() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    assert_eq!(
        ny(1800, 1, 1, 0, 0, 0, 0).to_iso(),
        "1800-01-01T00:00:00.000-04:56"
    );
}

/// Only the first 1024 bytes of a format string are used, cut at a
/// character boundary, and the output grows linearly with the format.
#[test]
fn long_format_strings_are_capped() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 13, 7, 4, 54);

    let exact = "d ".repeat(512);
    assert_eq!(dt.to_format(&exact), "6 ".repeat(512));
    let long = "d ".repeat(100_000);
    assert_eq!(dt.to_format(&long), "6 ".repeat(512));

    // 3-byte characters: 341 fit in 1024 bytes, the 342nd is not split.
    let wide = "年".repeat(5000);
    assert_eq!(dt.to_format(&wide), "年".repeat(341));

    // The largest expansion per byte: one-letter zone and macro tokens.
    for unit in ["FFFF ", "z ", "ZZZZZ ", "'x' ", "yyyyyy"] {
        let fmt = unit.repeat(50_000);
        let out = dt.to_format(&fmt);
        assert!(out.len() <= 1024 * 64, "{unit}: {}", out.len());
    }
    let overrides = FormatOverrides::new();
    // The fallible form reports a format over the cap instead of cutting.
    assert_eq!(
        dt.to_format_with(&long, &overrides).unwrap_err().kind(),
        xtime::ErrorKind::InputTooLong
    );
    assert_eq!(
        dt.to_format_with(&"d ".repeat(512), &overrides).unwrap(),
        "6 ".repeat(512)
    );
    assert_eq!(
        DateTime::expand_format(&long, &LocaleOptions::new()),
        "d ".repeat(512)
    );
    let macros = "D ".repeat(100_000);
    assert_eq!(
        DateTime::expand_format(&macros, &LocaleOptions::new()),
        "M/d/yyyyy ".repeat(512)
    );
}

/// No format string makes a formatter panic, whatever it holds.
#[test]
fn hostile_format_strings() {
    let _guard = common::zoned_ctx();
    let values = [
        utc(2014, 8, 6, 13, 7, 4, 54),
        utc(-271821, 4, 20, 0, 0, 0, 0),
        utc(275760, 9, 13, 0, 0, 0, 0),
        at_millis(8_640_000_000_000_000, "UTC+14"),
        at_millis(-8_640_000_000_000_000, "UTC-12"),
        in_zone("UTC+5:30", 2014, 8, 6, 13, 7, 4, 54)
            .reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Arab))
            .unwrap(),
    ];
    let fixed = [
        "",
        "'",
        "''",
        "'''",
        "\0",
        "\u{feff}yyyy",
        "y\u{0301}y",
        "😀'😀",
        "'unterminated yyyy",
        "{0} {1}",
        "%s %d %n",
        "\\'\\'",
        "ZZZZZZZZZZZZZZZZ",
        "\u{202e}yyyy\u{202c}",
    ];
    for dt in &values {
        for fmt in fixed {
            let _ = dt.to_format(fmt);
            let _ = DateTime::expand_format(fmt, &LocaleOptions::new());
        }
    }
    // Random strings over the token alphabet, quotes and multi-byte text.
    let alphabet: Vec<char> = "SusmhHZzadcELMyGkWniodqXxDtTfF'' :/-.,\t年é😀Qwbj{}0123"
        .chars()
        .collect();
    let mut rng = common::Rng::from_env();
    for i in 0..2000 {
        let len = rng.below(40);
        let fmt = rng.string_from(&alphabet, len);
        let dt = &values[i % values.len()];
        let out = dt.to_format(&fmt);
        assert!(out.len() <= 64 * (fmt.len() + 1), "{fmt:?} -> {out:?}");
        let _ = DateTime::expand_format(&fmt, &LocaleOptions::new());
    }
}

/// Every output method on the first and last instants and on the values
/// next to them.
#[test]
fn every_writer_at_the_limits() {
    let _guard = common::zoned_ctx();
    for ms in [
        -8_640_000_000_000_000,
        -8_639_999_999_999_999,
        -1,
        0,
        1,
        8_639_999_999_999_999,
        8_640_000_000_000_000,
    ] {
        for zone in ["utc", "UTC+14", "UTC-12", "UTC+0:01"] {
            let dt = at_millis(ms, zone);
            assert!(!dt.to_iso().is_empty());
            assert!(!dt.to_iso_date().is_empty());
            assert!(!dt.to_iso_time().is_empty());
            assert!(!dt.to_iso_week_date().is_empty());
            assert!(!dt.to_rfc2822().is_empty());
            assert!(!dt.to_http().is_empty());
            assert!(!dt.to_sql().is_empty());
            assert!(!dt.to_json().is_empty());
            assert!(!dt.to_string().is_empty());
            assert!(!format!("{dt:?}").is_empty());
            assert!(
                dt.to_iso_with(&IsoOptions::new().extended_zone(true))
                    .is_ok()
            );
            assert!(
                !dt.to_locale_string(FormatOptions::DATETIME_HUGE_WITH_SECONDS)
                    .is_empty()
            );
            assert!(!dt.to_locale_parts(FormatOptions::DATETIME_FULL).is_empty());
            assert!(!dt.to_format("FFFF x X kkkk WW o q iiii nn").is_empty());
            // Relative time may fail next to the limits, but never panics.
            let _ = dt.to_relative();
            let _ = dt.to_relative_calendar();
            let _ = dt.to_relative_with(&RelativeOptions::new().padding(i64::MAX));
            let _ = dt.to_relative_with(&RelativeOptions::new().padding(i64::MIN));
            for unit in Unit::ALL {
                let _ = dt.to_relative_with(&RelativeOptions::new().unit(unit));
                let _ = dt.to_relative_calendar_with(&RelativeOptions::new().unit(unit));
            }
        }
    }
    // The ISO year is signed and six digits wide at both ends.
    assert_eq!(
        at_millis(8_640_000_000_000_000, "utc").to_iso(),
        "+275760-09-13T00:00:00.000Z"
    );
    assert_eq!(
        at_millis(-8_640_000_000_000_000, "utc").to_iso(),
        "-271821-04-20T00:00:00.000Z"
    );
}

/// Relative time against the pinned clock (no explicit base): "now" is
/// taken in the zone of the value.
#[test]
#[rustfmt::skip]
fn relative_to_the_clock() {
    let _guard = common::zoned_ctx();
    let now = DateTime::now();
    let plus = |d: DurationObject| now.plus(d).unwrap();
    eq(now.to_relative().unwrap(), "in 0 seconds");
    eq(now.minus(Duration::from_millis(1)).unwrap().to_relative().unwrap(), "0 seconds ago");
    eq(plus(DurationObject::new().minutes(-30)).to_relative_with(&RelativeOptions::new().unit(Unit::Hour)).unwrap(), "0 hours ago");
    eq(now.to_relative_with(&RelativeOptions::new().unit(Unit::Hour)).unwrap(), "in 0 hours");
    eq(plus(DurationObject::new().minutes(59).seconds(50)).to_relative_with(&RelativeOptions::new().padding(60_000)).unwrap(), "in 1 hour");
    eq(plus(DurationObject::new().minutes(-59).seconds(-50)).to_relative_with(&RelativeOptions::new().padding(60_000)).unwrap(), "1 hour ago");
    eq(plus(DurationObject::new().days(1)).to_relative_calendar().unwrap(), "tomorrow");
    eq(now.to_utc().to_relative_calendar().unwrap(), "today");
    // Options compose.
    let o = RelativeOptions::new().style(RelativeStyle::Short).rounding(Rounding::Ceil).unit(Unit::Hour);
    eq(plus(DurationObject::new().minutes(61)).to_relative_with(&o).unwrap(), "in 2 hr.");
    // A value in another zone is compared as an instant.
    let tokyo = plus(DurationObject::new().hours(5)).set_zone("UTC+9").unwrap();
    eq(tokyo.to_relative().unwrap(), "in 5 hours");
    done();
}

/// `Display`, `Debug` and `to_json`.
#[test]
#[rustfmt::skip]
fn display_debug_json() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let dt = ny(2017, 5, 15, 9, 10, 23, 0);
    eq(dt.to_string(), "2017-05-15T09:10:23.000-04:00");
    eq(format!("{dt}"), "2017-05-15T09:10:23.000-04:00");
    eq(dt.to_json(), "2017-05-15T09:10:23.000-04:00");
    eq(format!("{dt:?}"), "DateTime { ts: 2017-05-15T09:10:23.000-04:00, zone: America/New_York, locale: en-US }");
    eq(format!("{:?}", dt.set_locale("en-GB").to_utc()), "DateTime { ts: 2017-05-15T13:10:23.000Z, zone: UTC, locale: en-GB }");
    done();
}
