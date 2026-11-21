// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `DateTime::from_format`, `from_format_explain`, `TokenParser` and
//! `from_format_parser`: the parse token table (R§5.3, L369–L385) and the
//! edge cases of R§7.5 with exact results and failure reasons.
//!
//! "Luxon" is the project's reference: `moment/luxon` `master` at commit
//! f427515, later than the published 3.7.2 release and not released (see
//! `docs/plan/deviations.md`, "Luxon reference version").
//!
//! Expected values come from that real Luxon (default zone UTC, now =
//! 2020-07-15T12:34:56.789Z).

#[macro_use]
mod common;
#[macro_use]
mod parse_support;

use common::assert_invalid;
use parse_support::{iso, iso_r, keep, locale_available};
use std::time::{Duration, Instant};
use xtime::{
    DateObject, DateTime, DateTimeOptions, ErrorKind, LocaleOptions, MatchValue, NumberingSystem,
    Settings, SettingsOverride, TokenParser,
};

fn ff(text: &str, fmt: &str) -> String {
    iso_r(DateTime::from_format(text, fmt))
}

fn ff_loc(text: &str, fmt: &str, locale: &str) -> String {
    iso_r(DateTime::from_format_with(
        text,
        fmt,
        &DateTimeOptions::new().locale(locale),
    ))
}

fn unparsable(text: &str, fmt: &str) {
    assert_invalid(
        DateTime::from_format(text, fmt),
        "unparsable",
        Some(&format!(
            "the input \"{text}\" can't be parsed as format {fmt}"
        )),
    );
}

fn out_of_range(text: &str, fmt: &str, value: i64, unit: &str) {
    assert_invalid(
        DateTime::from_format(text, fmt),
        "unit out of range",
        Some(&format!(
            "you specified {value} (of type number) as a {unit}, which is invalid"
        )),
    );
}

// ---- tokens -------------------------------------------------------------

#[test]
fn year_tokens() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("1982", "y"), "1982-01-01T00:00:00.000Z");
    assert_eq!(ff("5", "y"), "0005-01-01T00:00:00.000Z");
    assert_eq!(ff("123456", "y"), "+123456-01-01T00:00:00.000Z");
    unparsable("1234567", "y");
    assert_eq!(ff("1982", "yyyy"), "1982-01-01T00:00:00.000Z");
    assert_eq!(ff("0044", "yyyy"), "0044-01-01T00:00:00.000Z");
    unparsable("982", "yyyy");
    unparsable("19820", "yyyy");
    assert_eq!(ff("1982", "yyyyy"), "1982-01-01T00:00:00.000Z");
    assert_eq!(ff("12345", "yyyyy"), "+012345-01-01T00:00:00.000Z");
    assert_eq!(ff("123456", "yyyyy"), "+123456-01-01T00:00:00.000Z");
    unparsable("982", "yyyyy");
    assert_eq!(ff("001982", "yyyyyy"), "1982-01-01T00:00:00.000Z");
    unparsable("1982", "yyyyyy");
    // Beyond the supported range.
    assert_invalid(DateTime::from_format("999999", "y"), "invalid input", None);
}

#[test]
fn two_digit_years_and_the_cutoff() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("60", "yy"), "2060-01-01T00:00:00.000Z");
    assert_eq!(ff("61", "yy"), "1961-01-01T00:00:00.000Z");
    assert_eq!(ff("00", "yy"), "2000-01-01T00:00:00.000Z");
    assert_eq!(ff("1960", "yy"), "1960-01-01T00:00:00.000Z");
    assert_eq!(ff("114", "yy"), "0114-01-01T00:00:00.000Z");
    assert_eq!(ff("8/6/14", "M/d/yy"), "2014-08-06T00:00:00.000Z");
    assert_eq!(ff("8/6/2014", "M/d/yy"), "2014-08-06T00:00:00.000Z");
    unparsable("5", "yy");
    unparsable("12345", "yy");
    {
        // Luxon stores the cutoff modulo 100.
        let _scope = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(2050));
        assert_eq!(ff("50", "yy"), "2050-01-01T00:00:00.000Z");
        assert_eq!(ff("51", "yy"), "1951-01-01T00:00:00.000Z");
        assert_eq!(ff("51 1", "kk W"), "1951-01-01T00:00:00.000Z");
    }
    {
        let _scope = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(0));
        assert_eq!(ff("00", "yy"), "2000-01-01T00:00:00.000Z");
        assert_eq!(ff("01", "yy"), "1901-01-01T00:00:00.000Z");
    }
    assert_eq!(ff("61", "yy"), "1961-01-01T00:00:00.000Z");
}

#[test]
fn month_and_day_tokens() {
    let _guard = common::zoned_ctx_utc();
    for fmt in ["M yyyy", "L yyyy"] {
        assert_eq!(ff("8 2014", fmt), "2014-08-01T00:00:00.000Z");
        assert_eq!(ff("08 2014", fmt), "2014-08-01T00:00:00.000Z");
        assert_eq!(ff("12 2014", fmt), "2014-12-01T00:00:00.000Z");
    }
    for fmt in ["MM yyyy", "LL yyyy"] {
        assert_eq!(ff("08 2014", fmt), "2014-08-01T00:00:00.000Z");
        assert_eq!(ff("8 2014", fmt), "ERR unparsable");
    }
    out_of_range("13 2014", "M yyyy", 13, "month");
    out_of_range("0 2014", "M yyyy", 0, "month");
    assert_eq!(ff("6/8/2014", "d/M/yyyy"), "2014-08-06T00:00:00.000Z");
    assert_eq!(ff("06/08/2014", "dd/MM/yyyy"), "2014-08-06T00:00:00.000Z");
    unparsable("6/08/2014", "dd/MM/yyyy");
    out_of_range("29 Feb 2015", "d MMM yyyy", 29, "day");
    out_of_range("31 4 2015", "d M yyyy", 31, "day");
    // Missing higher units come from now (2020-07-15); lower ones are zero.
    assert_eq!(ff("6", "d"), "2020-07-06T00:00:00.000Z");
    assert_eq!(ff("8", "M"), "2020-08-01T00:00:00.000Z");
}

#[test]
fn month_names() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("Aug 6 2014", "MMM d yyyy"), "2014-08-06T00:00:00.000Z");
    assert_eq!(
        ff("August 6 2014", "MMMM d yyyy"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(ff("Aug 6 2014", "LLL d yyyy"), "2014-08-06T00:00:00.000Z");
    assert_eq!(
        ff("August 6 2014", "LLLL d yyyy"),
        "2014-08-06T00:00:00.000Z"
    );
    // Case does not matter; abbreviations must be the locale's own.
    assert_eq!(ff("may 25 1982", "LLL d yyyy"), "1982-05-25T00:00:00.000Z");
    assert_eq!(
        ff("AUGUST 6 2014", "MMMM d yyyy"),
        "2014-08-06T00:00:00.000Z"
    );
    unparsable("Sept 25 1982", "LLL d yyyy");
    unparsable("Aug 6 1982", "MMMM d yyyy");
    unparsable("August 6 1982", "MMM d yyyy");
    // "May" is both the short and the long name.
    assert_eq!(ff("May 6 2014", "MMMM d yyyy"), "2014-05-06T00:00:00.000Z");
    // A name followed by more letters is matched as far as the format says.
    assert_eq!(ff("Marx", "MMM'x'"), "2020-03-01T00:00:00.000Z");
}

#[test]
fn ordinal_tokens() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("200", "o"), "2020-07-18T00:00:00.000Z");
    assert_eq!(ff("2014 200", "yyyy ooo"), "2014-07-19T00:00:00.000Z");
    assert_eq!(ff("2014 5", "yyyy o"), "2014-01-05T00:00:00.000Z");
    unparsable("2014 5", "yyyy ooo");
    assert_eq!(ff("1982 365", "yyyy o"), "1982-12-31T00:00:00.000Z");
    out_of_range("1982 366", "yyyy o", 366, "ordinal");
    assert_invalid(
        DateTime::from_format("2014 200 8", "yyyy ooo M"),
        "Can't mix ordinal dates with month/day",
        None,
    );
}

#[test]
fn time_tokens() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("13:07:04", "HH:mm:ss"), "2020-07-15T13:07:04.000Z");
    assert_eq!(ff("3:7:4", "H:m:s"), "2020-07-15T03:07:04.000Z");
    assert_eq!(ff("03:07:04", "H:m:s"), "2020-07-15T03:07:04.000Z");
    unparsable("3:07:04", "HH:mm:ss");
    assert_eq!(ff("130704", "HHmmss"), "2020-07-15T13:07:04.000Z");
    out_of_range("25:00", "HH:mm", 25, "hour");
    out_of_range("12:60", "HH:mm", 60, "minute");
    out_of_range("12:00:60", "HH:mm:ss", 60, "second");
    // 24:00 is the next midnight.
    assert_eq!(ff("24:00", "HH:mm"), "2020-07-16T00:00:00.000Z");
    out_of_range("24:01", "HH:mm", 24, "hour");
    // Lower units than the ones given are zero, higher ones come from now.
    assert_eq!(ff("07", "mm"), "2020-07-15T12:07:00.000Z");
    assert_eq!(ff("04", "ss"), "2020-07-15T12:34:04.000Z");
}

#[test]
fn milliseconds_and_fractions() {
    let _guard = common::zoned_ctx_utc();
    // `S` is an integer count of milliseconds, `u` a fraction of a second.
    assert_eq!(ff("04.5", "ss.S"), "2020-07-15T12:34:04.005Z");
    assert_eq!(ff("04.5", "ss.u"), "2020-07-15T12:34:04.500Z");
    assert_eq!(ff("123", "S"), "2020-07-15T12:34:56.123Z");
    assert_eq!(ff("054", "SSS"), "2020-07-15T12:34:56.054Z");
    unparsable("54", "SSS");
    unparsable("1000", "S");
    assert_eq!(ff("5", "u"), "2020-07-15T12:34:56.500Z");
    assert_eq!(ff("05", "u"), "2020-07-15T12:34:56.050Z");
    assert_eq!(ff("123456789", "u"), "2020-07-15T12:34:56.123Z");
    assert_eq!(ff("999999999", "u"), "2020-07-15T12:34:56.999Z");
    unparsable("1234567890", "u");
    assert_eq!(ff("5", "uu"), "2020-07-15T12:34:56.500Z");
    assert_eq!(ff("57", "uu"), "2020-07-15T12:34:56.570Z");
    unparsable("570", "uu");
    assert_eq!(ff("5", "uuu"), "2020-07-15T12:34:56.500Z");
    unparsable("05", "uuu");
    assert_eq!(
        ff("2014-08-06T13:07:04.054", "yyyy-MM-dd'T'HH:mm:ss.SSS"),
        "2014-08-06T13:07:04.054Z"
    );
}

#[test]
fn meridiem_and_twelve_hour_clock() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("1:07 PM", "h:mm a"), "2020-07-15T13:07:00.000Z");
    assert_eq!(ff("1:07 AM", "h:mm a"), "2020-07-15T01:07:00.000Z");
    assert_eq!(ff("12:00 AM", "h:mm a"), "2020-07-15T00:00:00.000Z");
    assert_eq!(ff("12:00 PM", "h:mm a"), "2020-07-15T12:00:00.000Z");
    assert_eq!(ff("01:07 pm", "hh:mm a"), "2020-07-15T13:07:00.000Z");
    assert_eq!(ff("PM 1", "a h"), "2020-07-15T13:00:00.000Z");
    // Without a meridiem `h` takes 0–23 as it is.
    assert_eq!(ff("13:07", "h:mm"), "2020-07-15T13:07:00.000Z");
    assert_eq!(ff("12", "h"), "2020-07-15T12:00:00.000Z");
    // With a meridiem the hour must be 1–12 (R§7.5 row 6). The reason is
    // the whole message; there is no explanation.
    assert_invalid(
        DateTime::from_format("13:07 PM", "h:mm a"),
        "the 12-hour value \"13\" is not in the [1, 12] range",
        None,
    );
    assert_invalid(
        DateTime::from_format("0:30 AM", "h:mm a"),
        "the 12-hour value \"0\" is not in the [1, 12] range",
        None,
    );
    assert_eq!(
        DateTime::from_format("13:07 PM", "h:mm a")
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidHour12
    );
    // A meridiem alone says nothing about the date.
    unparsable("PM", "a");
    unparsable("1:07 XM", "h:mm a");
}

#[test]
fn meridiem_with_a_24_hour_token_is_a_conflict() {
    let _guard = common::zoned_ctx_utc();
    // R§7.5 row 7, quirk 14: Luxon throws; xtime returns the same message.
    let err = DateTime::from_format("13:07 PM", "H:mm a").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::ConflictingSpecification);
    assert_eq!(
        err.reason(),
        "Can't include meridiem when specifying 24-hour format"
    );
    assert_eq!(err.explanation(), None);
    let err = DateTime::from_format("12 PM 13", "h a H").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::ConflictingSpecification);
    // Only when the text matches at all.
    unparsable("13:07", "H:mm a");
}

#[test]
fn weekday_tokens() {
    let _guard = common::zoned_ctx_utc();
    // A weekday alone picks the day of the current week (R§7.5 row 9).
    assert_eq!(ff("Mon", "EEE"), "2020-07-13T00:00:00.000Z");
    assert_eq!(ff("sunday", "EEEE"), "2020-07-19T00:00:00.000Z");
    assert_eq!(ff("Fri", "ccc"), "2020-07-17T00:00:00.000Z");
    assert_eq!(ff("Friday", "cccc"), "2020-07-17T00:00:00.000Z");
    assert_eq!(ff("5", "E"), "2020-07-17T00:00:00.000Z");
    assert_eq!(ff("5", "c"), "2020-07-17T00:00:00.000Z");
    out_of_range("8", "E", 8, "weekday");
    // Next to a date it only validates (R§7.5 row 8).
    assert_eq!(
        ff("Wed 2014-08-06", "EEE yyyy-MM-dd"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_invalid(
        DateTime::from_format("Thu 2014-08-06", "EEE yyyy-MM-dd"),
        "mismatched weekday",
        Some("you can't specify both a weekday of 4 and a date of 2014-08-06T00:00:00.000Z"),
    );
    assert_eq!(
        ff("Tuesday May 25 1982", "cccc LLLL d yyyy"),
        "1982-05-25T00:00:00.000Z"
    );
    assert_eq!(
        ff("1982-05-25 2", "yyyy-MM-dd c"),
        "1982-05-25T00:00:00.000Z"
    );
    assert_invalid(
        DateTime::from_format("1982-05-25 5", "yyyy-MM-dd c"),
        "mismatched weekday",
        Some("you can't specify both a weekday of 5 and a date of 1982-05-25T00:00:00.000Z"),
    );
    unparsable("Mo", "EEE");
    unparsable("Monday", "EEE");
}

#[test]
fn week_tokens() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("2014-W33-3", "kkkk-'W'WW-E"), "2014-08-13T00:00:00.000Z");
    assert_eq!(ff("2014 33 3", "kkkk W E"), "2014-08-13T00:00:00.000Z");
    assert_eq!(ff("14-33-3", "kk-WW-E"), "2014-08-13T00:00:00.000Z");
    assert_eq!(ff("14 1", "kk W"), "2013-12-30T00:00:00.000Z");
    assert_eq!(ff("5 3", "E W"), "2020-01-17T00:00:00.000Z");
    out_of_range("2014 54", "kkkk W", 54, "week");
    unparsable("2014 3", "kkkk WW");
    assert_invalid(
        DateTime::from_format("2014 33 8", "yyyy WW M"),
        "Can't mix weekYear/weekNumber units with year/month/day or ordinals",
        None,
    );
}

#[test]
fn quarter_tokens() {
    let _guard = common::zoned_ctx_utc();
    // R§7.5 row 10.
    assert_eq!(ff("Q3 2014", "'Q'q yyyy"), "2014-07-01T00:00:00.000Z");
    assert_eq!(ff("4 1982", "q yyyy"), "1982-10-01T00:00:00.000Z");
    assert_eq!(ff("02 1982", "qq yyyy"), "1982-04-01T00:00:00.000Z");
    assert_eq!(ff("2", "q"), "2020-04-01T00:00:00.000Z");
    // No range check on the quarter itself; the month it gives is checked.
    out_of_range("5 1982", "q yyyy", 13, "month");
    // The quarter overrides a parsed month.
    assert_eq!(ff("11 1 1982", "M q yyyy"), "1982-01-01T00:00:00.000Z");
}

#[test]
fn era_tokens() {
    let _guard = common::zoned_ctx_utc();
    // R§7.5 row 11, quirk 13: BC negates the year (BC 44 is year -44).
    assert_eq!(ff("BC 44", "G y"), "-000044-01-01T00:00:00.000Z");
    assert_eq!(ff("44 BC", "y G"), "-000044-01-01T00:00:00.000Z");
    assert_eq!(ff("AD 44", "G y"), "0044-01-01T00:00:00.000Z");
    assert_eq!(ff("ad 2014", "G yyyy"), "2014-01-01T00:00:00.000Z");
    assert_eq!(ff("0 BC", "y G"), "0000-01-01T00:00:00.000Z");
    assert_eq!(
        ff("Anno Domini 2014", "GG yyyy"),
        "2014-01-01T00:00:00.000Z"
    );
    assert_eq!(
        ff("before christ 2014", "GG yyyy"),
        "-002014-01-01T00:00:00.000Z"
    );
    // An era alone says nothing about the date.
    unparsable("AD", "G");
    unparsable("CE 44", "G y");
}

#[test]
fn offset_tokens() {
    let _guard = common::zoned_ctx_utc();
    let hm = "yyyy-MM-dd HH:mm";
    // R§7.5 row 21.
    let dt = DateTime::from_format_with("2014-08-06 13:07 +0530", &format!("{hm} ZZZ"), &keep())
        .unwrap();
    assert_eq!(iso(&dt), "2014-08-06T13:07:00.000+05:30");
    assert_eq!(dt.zone_name(), "UTC+5:30");
    assert_eq!(
        ff("2014-08-06 13:07 +0530", &format!("{hm} ZZZ")),
        "2014-08-06T07:37:00.000Z"
    );
    assert_eq!(
        ff("2014-08-06 13:07 +05:30", &format!("{hm} ZZ")),
        "2014-08-06T07:37:00.000Z"
    );
    assert_eq!(
        ff("2014-08-06 13:07 -5", &format!("{hm} Z")),
        "2014-08-06T18:07:00.000Z"
    );
    assert_eq!(
        ff("2014-08-06 13:07 -05", &format!("{hm} ZZZ")),
        "2014-08-06T18:07:00.000Z"
    );
    assert_eq!(
        ff("2014-08-06 13:07 +14:00", &format!("{hm} ZZ")),
        "2014-08-05T23:07:00.000Z"
    );
    // The minutes take the sign of the hours, also for -0.
    assert_eq!(
        ff("2014-08-06 13:07 -00:30", &format!("{hm} ZZ")),
        "2014-08-06T13:37:00.000Z"
    );
    assert_eq!(
        ff("2014-08-06 13:07 -0030", &format!("{hm} ZZZ")),
        "2014-08-06T13:37:00.000Z"
    );
    // `Z`/`ZZ` want a colon, `ZZZ` wants none.
    unparsable("2014-08-06 13:07 +0530", &format!("{hm} ZZ"));
    unparsable("2014-08-06 13:07 +05:30", &format!("{hm} ZZZ"));
    unparsable("2014-08-06 13:07 0530", &format!("{hm} ZZZ"));
    unparsable("2014-08-06 13:07 Z", &format!("{hm} ZZ"));
    // An offset alone is "now" in that zone.
    let dt = DateTime::from_format_with("+05:30", "Z", &keep()).unwrap();
    assert_eq!(iso(&dt), "2020-07-15T18:04:56.789+05:30");
    assert_eq!(ff("+05:30", "Z"), "2020-07-15T12:34:56.789Z");
    let dt = DateTime::from_format_with("5 +05:30", "d Z", &keep()).unwrap();
    assert_eq!(iso(&dt), "2020-07-05T00:00:00.000+05:30");
    // Minutes above 59 are not an offset (Luxon reads +9960 as +100:00).
    for (text, fmt) in [
        ("2014 +9960", "yyyy ZZZ"),
        ("2014 +05:60", "yyyy ZZ"),
        ("2014 -5:99", "yyyy Z"),
        ("2014 +0599", "yyyy ZZZ"),
    ] {
        assert_eq!(
            DateTime::from_format(text, fmt).unwrap_err().kind(),
            ErrorKind::Unparsable,
            "{text}"
        );
    }
    let dt = DateTime::from_format_with("2014 +9959", "yyyy ZZZ", &keep()).unwrap();
    assert_eq!(dt.offset(), 5999);
}

#[test]
fn zone_name_token() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    let fmt = "yyyy-MM-dd HH:mm z";
    // R§7.5 row 20.
    let dt = DateTime::from_format_with("2014-08-06 13:07 Europe/Paris", fmt, &keep()).unwrap();
    assert_eq!(iso(&dt), "2014-08-06T13:07:00.000+02:00");
    assert_eq!(dt.zone_name(), "Europe/Paris");
    assert_eq!(
        ff("2014-08-06 13:07 Europe/Paris", fmt),
        "2014-08-06T11:07:00.000Z"
    );
    let dt = DateTime::from_format_with(
        "2014-08-06 13:07 america/argentina/buenos_aires",
        fmt,
        &keep(),
    )
    .unwrap();
    assert_eq!(dt.zone_name(), "America/Argentina/Buenos_Aires");
    assert_invalid(
        DateTime::from_format("2014-08-06 13:07 Fantasia/Castle", fmt),
        "unsupported zone",
        Some("the zone \"Fantasia/Castle\" is not supported"),
    );
    // Only IANA names: no "local", no fixed-offset specifiers.
    assert_invalid(
        DateTime::from_format("2020 local", "yyyy z"),
        "unsupported zone",
        Some("the zone \"local\" is not supported"),
    );
    // Quirk 13, fixed: digits are part of a zone name.
    let dt = DateTime::from_format_with("2020 Etc/GMT+5", "yyyy z", &keep()).unwrap();
    assert_eq!(iso(&dt), "2020-01-01T00:00:00.000-05:00");
    // A zone alone is "now" in that zone.
    let dt = DateTime::from_format_with("America/New_York", "z", &keep()).unwrap();
    assert_eq!(iso(&dt), "2020-07-15T08:34:56.789-04:00");
    // The zone token is lazy: it stops where the rest of the format fits.
    let dt = DateTime::from_format_with("2014 Europe/Paris 5", "yyyy z d", &keep()).unwrap();
    assert_eq!(iso(&dt), "2014-01-05T00:00:00.000+01:00");
}

#[test]
fn zone_and_offset_together() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    // The zone comes from `z`; the offset picks between repeated times.
    let fmt = "yyyy-MM-dd HH:mm z ZZ";
    let first =
        DateTime::from_format_with("2016-11-06 01:30 America/New_York -04:00", fmt, &keep())
            .unwrap();
    let second =
        DateTime::from_format_with("2016-11-06 01:30 America/New_York -05:00", fmt, &keep())
            .unwrap();
    assert_eq!(iso(&first), "2016-11-06T01:30:00.000-04:00");
    assert_eq!(iso(&second), "2016-11-06T01:30:00.000-05:00");
    assert_eq!(first.zone_name(), "America/New_York");
}

#[test]
fn zone_handling_of_the_luxon_docs() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let fmt = "yyyy-MM-dd'T'HH:mm:ss z";
    let dt = DateTime::from_format("2017-05-15T09:10:23 Europe/Paris", fmt).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T03:10:23.000-04:00");
    let dt = DateTime::from_format_with("2017-05-15T09:10:23 Europe/Paris", fmt, &keep()).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:10:23.000+02:00");
    assert_eq!(dt.zone_name(), "Europe/Paris");
    // Without a zone in the text: wall time in the default or given zone.
    let dt = DateTime::from_format("2017-05-15 09:10", "yyyy-MM-dd HH:mm").unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:10:00.000-04:00");
    let tokyo = DateTimeOptions::new().zone("Asia/Tokyo");
    let dt = DateTime::from_format_with("2017-05-15 09:10", "yyyy-MM-dd HH:mm", &tokyo).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:10:00.000+09:00");
}

// ---- literals -----------------------------------------------------------

#[test]
fn literals() {
    let _guard = common::zoned_ctx_utc();
    // R§7.5 rows 13–15.
    unparsable("2014  08", "yyyy MM");
    assert_eq!(ff("2014 08", "yyyy MM"), "2014-08-01T00:00:00.000Z");
    assert_eq!(ff("HELLO 2014", "'hello' yyyy"), "2014-01-01T00:00:00.000Z");
    unparsable("1407287224", "X");
    unparsable("1407287224000", "x");
    // Unknown letters are literals too, and match without regard to case.
    assert_eq!(ff("x2014", "X yyyy").as_str(), "ERR unparsable");
    assert_eq!(ff("X 2014", "X yyyy"), "2014-01-01T00:00:00.000Z");
    assert_eq!(ff("x 2014", "X yyyy"), "2014-01-01T00:00:00.000Z");
    // Quotes.
    assert_eq!(ff("it's 2014", "'it''s' yyyy"), "ERR unparsable");
    assert_eq!(ff("its 2014", "'it''s' yyyy"), "2014-01-01T00:00:00.000Z");
    assert_eq!(ff("2014'", "yyyy''"), "2014-01-01T00:00:00.000Z");
    assert_eq!(ff("2014 abc", "yyyy 'abc"), "2014-01-01T00:00:00.000Z");
    assert_eq!(ff("2014 ABC", "yyyy 'abc"), "2014-01-01T00:00:00.000Z");
    // Regex metacharacters are plain text.
    assert_eq!(
        ff("2014 (.*)+?[x]{2}|^$\\", "yyyy (.*)+?[x]{2}|^$\\"),
        "2014-01-01T00:00:00.000Z"
    );
    unparsable("2014 a", "yyyy .");
    // Non-ASCII literals, also case-insensitively.
    assert_eq!(
        ff("2014年8月6日", "yyyy年M月d日"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(ff("ÉTÉ 2014", "'été' yyyy"), "2014-01-01T00:00:00.000Z");
    // Unsupported output tokens are literal text.
    unparsable("EDT", "ZZZZ");
    assert_eq!(ff("2014 ZZZZ", "yyyy ZZZZ"), "2014-01-01T00:00:00.000Z");
    // Nothing parsed at all is unparsable, even when the text matches.
    unparsable("", "");
    unparsable("x", "'x'");
    unparsable("", "yyyy");
}

#[test]
fn adjacent_tokens_backtrack_like_luxon_s_regex() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(ff("20140806", "yyyyMMdd"), "2014-08-06T00:00:00.000Z");
    assert_eq!(ff("1232014", "dMyyyy"), "2014-03-12T00:00:00.000Z");
    assert_eq!(ff("12122014", "dMyyyy"), "2014-12-12T00:00:00.000Z");
    assert_eq!(ff("122014", "dMyyyy"), "2014-02-01T00:00:00.000Z");
    unparsable("12014", "dMyyyy");
    // Greedy first: 12 is the day, then the month gets what is left.
    out_of_range("12342014", "dMyyyy", 34, "month");
    // The later token of a letter wins.
    assert_eq!(ff("1 2", "d d"), "2020-07-02T00:00:00.000Z");
    assert_eq!(ff("1 2", "h H"), "2020-07-15T02:00:00.000Z");
    assert_eq!(ff("1 2", "H h"), "2020-07-15T02:00:00.000Z");
}

// ---- numbering systems -------------------------------------------------------

const NUMBERINGS: [&str; 21] = [
    "latn", "arab", "arabext", "bali", "beng", "deva", "fullwide", "gujr", "hanidec", "khmr",
    "knda", "laoo", "limb", "mlym", "mong", "mymr", "orya", "tamldec", "telu", "thai", "tibt",
];

fn in_digits(text: &str, ns: NumberingSystem) -> String {
    let digits = ns.digits();
    text.chars()
        .map(|c| match c.to_digit(10) {
            Some(v) => digits[v as usize],
            None => c,
        })
        .collect()
}

#[test]
fn every_numbering_system() {
    let _guard = common::zoned_ctx_utc();
    for name in NUMBERINGS {
        let ns: NumberingSystem = name.parse().unwrap();
        let opts = keep().numbering_system(ns);
        let text = in_digits("1982-05-25 09:10:23.456 7 +05:30", ns);
        let dt = DateTime::from_format_with(&text, "yyyy-MM-dd HH:mm:ss.SSS u ZZ", &opts)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        // `u` comes last and wins over `SSS`.
        assert_eq!(iso(&dt), "1982-05-25T09:10:23.700+05:30", "{name}");
        assert_eq!(dt.numbering_system(), Some(ns), "{name}");
        let text = in_digits("89/367", ns);
        let dt = DateTime::from_format_with(&text, "yy/o", &opts);
        assert_eq!(iso_r(dt), "ERR unit out of range", "{name}");
        if ns != NumberingSystem::Latn {
            // Only the digits of the chosen system count.
            let r = DateTime::from_format_with("1982", "yyyy", &opts);
            assert_eq!(iso_r(r), "ERR unparsable", "{name}");
            let mixed = format!("19{}", in_digits("82", ns));
            let r = DateTime::from_format_with(&mixed, "yyyy", &opts);
            assert_eq!(iso_r(r), "ERR unparsable", "{name}");
        }
    }
}

#[test]
fn numbering_system_rows_of_the_report() {
    let _guard = common::zoned_ctx_utc();
    // R§7.5 row 18.
    let arab = DateTimeOptions::new().numbering_system(NumberingSystem::Arab);
    let dt = DateTime::from_format_with("١٩٨٢", "yyyy", &arab).unwrap();
    assert_eq!(iso(&dt), "1982-01-01T00:00:00.000Z");
    assert_invalid(
        DateTime::from_format_with("1982", "yyyy", &arab),
        "unparsable",
        Some("the input \"1982\" can't be parsed as format yyyy"),
    );
    let hanidec = DateTimeOptions::new().numbering_system(NumberingSystem::Hanidec);
    let dt = DateTime::from_format_with("一九八二年五月二五日", "yyyy年M月d日", &hanidec).unwrap();
    assert_eq!(iso(&dt), "1982-05-25T00:00:00.000Z");
    // Without a numbering system only ASCII digits are digits.
    unparsable("١٩٨٢", "yyyy");
    unparsable("１９８２", "yyyy");
    // The default numbering system of the settings applies.
    let _scope = Settings::scoped(SettingsOverride::new().numbering_system(NumberingSystem::Thai));
    assert_eq!(ff("๑๙๘๒", "yyyy"), "1982-01-01T00:00:00.000Z");
    // Luxon's own digit table for `fullwide` stops at 7; xtime reads 8 and 9.
    let fullwide = DateTimeOptions::new().numbering_system(NumberingSystem::Fullwide);
    let dt = DateTime::from_format_with("１９８９", "yyyy", &fullwide).unwrap();
    assert_eq!(dt.year(), 1989);
}

// ---- locales -----------------------------------------------------------------

#[test]
fn english_locales() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(
        ff_loc("6 Aug 2014", "d MMM yyyy", "en-GB"),
        "2014-08-06T00:00:00.000Z"
    );
    // en-GB abbreviates September as "Sept".
    assert_eq!(
        ff_loc("6 Sept 2014", "d MMM yyyy", "en-GB"),
        "2014-09-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("6 Sep 2014", "d MMM yyyy", "en-GB"),
        "ERR unparsable"
    );
    assert_eq!(
        ff_loc("6 Sep 2014", "d MMM yyyy", "en-US"),
        "2014-09-06T00:00:00.000Z"
    );
    // The result carries the locale.
    let opts = DateTimeOptions::new().locale("en-GB");
    let dt = DateTime::from_format_with("6 Aug 2014", "d MMM yyyy", &opts).unwrap();
    assert_eq!(dt.locale(), "en-GB");
    // The default locale of the settings applies; without one it is en-US.
    let _scope = Settings::scoped(SettingsOverride::new().locale("en-GB"));
    assert_eq!(ff("6 Sept 2014", "d MMM yyyy"), "2014-09-06T00:00:00.000Z");
}

#[test]
fn french() {
    let _guard = common::zoned_ctx_utc();
    if !locale_available("fr") {
        println!("skipped: locale data not built in");
        return;
    }
    // R§7.5 row 19.
    assert_eq!(
        ff_loc("25 mai 1982", "dd MMMM yyyy", "fr"),
        "1982-05-25T00:00:00.000Z"
    );
    // The dot of an abbreviation is optional; case does not matter.
    assert_eq!(
        ff_loc("5 sept. 2014", "d MMM yyyy", "fr"),
        "2014-09-05T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("5 sept 2014", "d MMM yyyy", "fr"),
        "2014-09-05T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("5 SEPT. 2014", "d LLL yyyy", "fr"),
        "2014-09-05T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("mercredi 6 août 2014", "EEEE d MMMM yyyy", "fr"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("MERCREDI 6 AOÛT 2014", "EEEE d MMMM yyyy", "fr"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("25 May 1982", "dd MMMM yyyy", "fr"),
        "ERR unparsable"
    );
}

#[test]
fn other_locales() {
    let _guard = common::zoned_ctx_utc();
    if !["de", "es", "ja", "ru"].into_iter().all(locale_available) {
        println!("skipped: locale data not built in");
        return;
    }
    // Spanish meridiems have dots and a narrow space; any white space will do.
    assert_eq!(
        ff_loc("1:07 p. m.", "h:mm a", "es"),
        "2020-07-15T13:07:00.000Z"
    );
    assert_eq!(
        ff_loc("1:07 P\u{00A0}M", "h:mm a", "es"),
        "2020-07-15T13:07:00.000Z"
    );
    assert_eq!(
        ff_loc("1:07 a.\u{202F}m.", "h:mm a", "es"),
        "2020-07-15T01:07:00.000Z"
    );
    assert_eq!(ff_loc("1:07 p.m.", "h:mm a", "es"), "ERR unparsable");
    assert_eq!(
        ff_loc("44 antes de Cristo", "y GG", "es"),
        "-000044-01-01T00:00:00.000Z"
    );
    // Japanese.
    assert_eq!(
        ff_loc("8月 2014", "MMM yyyy", "ja"),
        "2014-08-01T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("午後1:07", "ah:mm", "ja"),
        "2020-07-15T13:07:00.000Z"
    );
    // German.
    assert_eq!(
        ff_loc("6. August 2014", "d. MMMM yyyy", "de"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("Mi, 6. Aug 2014", "EEE, d. MMM yyyy", "de"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("Mi., 6. Aug. 2014", "ccc, d. MMM yyyy", "de"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("44 v. Chr.", "y G", "de"),
        "-000044-01-01T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("44 v Chr", "y G", "de"),
        "-000044-01-01T00:00:00.000Z"
    );
    // Russian: the format form (genitive) and the stand-alone form differ.
    assert_eq!(
        ff_loc("6 августа 2014", "d MMMM yyyy", "ru"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("август 2014", "LLLL yyyy", "ru"),
        "2014-08-01T00:00:00.000Z"
    );
    assert_eq!(ff_loc("августа 2014", "LLLL yyyy", "ru"), "ERR unparsable");
}

#[test]
fn weekday_names_of_both_forms_are_read() {
    let _guard = common::zoned_ctx_utc();
    if !locale_available("de") {
        println!("skipped: locale data not built in");
        return;
    }
    // German writes "Mi." inside a date and "Mi" alone. Luxon's parser has
    // the two forms the wrong way round (`EEE` reads only "Mi"), so it
    // cannot read back what its own formatter writes. xtime reads both.
    for fmt in ["EEE, d. MMM yyyy", "ccc, d. MMM yyyy"] {
        assert_eq!(
            ff_loc("Mi., 6. Aug. 2014", fmt, "de"),
            "2014-08-06T00:00:00.000Z",
            "{fmt}"
        );
        assert_eq!(
            ff_loc("Mi, 6. Aug. 2014", fmt, "de"),
            "2014-08-06T00:00:00.000Z",
            "{fmt}"
        );
    }
}

// ---- macro tokens (expanded by the formatting package) ------------------

#[test]
fn macro_tokens() {
    let _guard = common::zoned_ctx_utc();
    macros_or_skip!();
    // R§7.5 rows 16 and 17.
    assert_eq!(ff("8/6/2014, 1:07 PM", "f"), "2014-08-06T13:07:00.000Z");
    unparsable("August 6, 2014 at 1:07 PM EDT", "fff");
    assert_eq!(ff("8/6/2014", "D"), "2014-08-06T00:00:00.000Z");
    assert_eq!(ff("08/06/2014", "D"), "2014-08-06T00:00:00.000Z");
    unparsable("8/6/14", "D");
    assert_eq!(ff("Aug 6, 2014", "DD"), "2014-08-06T00:00:00.000Z");
    assert_eq!(ff("August 6, 2014", "DDD"), "2014-08-06T00:00:00.000Z");
    assert_eq!(
        ff("Wednesday, August 6, 2014", "DDDD"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(ff("1:07 PM", "t"), "2020-07-15T13:07:00.000Z");
    assert_eq!(ff("1:07 pm", "t"), "2020-07-15T13:07:00.000Z");
    assert_eq!(ff("1:07:04 PM", "tt"), "2020-07-15T13:07:04.000Z");
    assert_eq!(ff("13:07", "T"), "2020-07-15T13:07:00.000Z");
    assert_eq!(ff("13:07:04", "TT"), "2020-07-15T13:07:04.000Z");
    // White space that a macro token produced matches any single space
    // character that is not a line break (U+202F before "PM", for example).
    assert_eq!(ff("1:07\u{202F}PM", "t"), "2020-07-15T13:07:00.000Z");
    assert_eq!(ff("1:07\u{00A0}PM", "t"), "2020-07-15T13:07:00.000Z");
    unparsable("1:07PM", "t");
    unparsable("1:07  PM", "t");
    assert_invalid(
        DateTime::from_format("13:07 PM", "t"),
        "the 12-hour value \"13\" is not in the [1, 12] range",
        None,
    );
    // Macro tokens mix with plain ones; `T` is a macro token, not a letter.
    assert_eq!(ff("2014 13:07", "yyyy T"), "2014-01-01T13:07:00.000Z");
    unparsable("2014-08-06T13:07:04.054", "yyyy-MM-ddTHH:mm:ss.SSS");
    assert_eq!(
        ff_loc("Wednesday, 6 August 2014", "DDDD", "en-GB"),
        "2014-08-06T00:00:00.000Z"
    );
    assert_eq!(
        ff_loc("06/08/2014, 13:07", "f", "en-GB"),
        "2014-08-06T13:07:00.000Z"
    );
}

#[test]
fn macro_tokens_agree_with_expand_format() {
    let _guard = common::zoned_ctx_utc();
    macros_or_skip!();
    // Parsing with a macro token is parsing with its expansion.
    let loc = LocaleOptions::new();
    for (macro_token, text) in [
        ("D", "8/6/2014"),
        ("DD", "Aug 6, 2014"),
        ("DDD", "August 6, 2014"),
        ("DDDD", "Wednesday, August 6, 2014"),
        ("t", "1:07 PM"),
        ("tt", "1:07:04 PM"),
        ("T", "13:07"),
        ("TT", "13:07:04"),
        ("f", "8/6/2014, 1:07 PM"),
        ("ff", "Aug 6, 2014, 1:07 PM"),
        ("F", "8/6/2014, 1:07:04 PM"),
        ("FF", "Aug 6, 2014, 1:07:04 PM"),
    ] {
        let expanded = DateTime::expand_format(macro_token, &loc);
        let a = DateTime::from_format(text, macro_token)
            .unwrap_or_else(|e| panic!("{macro_token}: {e}"));
        let b =
            DateTime::from_format(text, &expanded).unwrap_or_else(|e| panic!("{expanded}: {e}"));
        assert_eq!(a, b, "{macro_token} / {expanded}");
        let parser = TokenParser::new(macro_token, &loc).unwrap();
        assert!(parser.tokens().len() > 1, "{macro_token}");
    }
}

#[test]
fn macro_letters_do_not_break_parsing_while_unexpanded() {
    let _guard = common::zoned_ctx_utc();
    // Holds before and after the formatting package lands: a macro letter
    // never makes the call fail in any way other than "unparsable".
    for fmt in [
        "D", "DD", "t", "T", "f", "F", "ffff", "FFFF", "tttt", "TTTT",
    ] {
        let r = DateTime::from_format("definitely not a date", fmt);
        assert_eq!(r.unwrap_err().kind(), ErrorKind::Unparsable, "{fmt}");
        let parser = TokenParser::new(fmt, &LocaleOptions::new()).unwrap();
        assert!(!parser.tokens().is_empty());
        assert!(!parser.pattern().is_empty());
    }
}

// ---- explain ----------------------------------------------------------------

#[test]
fn explain_when_the_text_does_not_match() {
    let _guard = common::zoned_ctx_utc();
    let e = DateTime::from_format_explain("Aug 6 1982", "MMMM d yyyy", &DateTimeOptions::new());
    assert_eq!(e.input, "Aug 6 1982");
    let tokens: Vec<(bool, &str)> = e
        .tokens
        .iter()
        .map(|t| (t.literal, t.val.as_str()))
        .collect();
    assert_eq!(
        tokens,
        [
            (false, "MMMM"),
            (true, " "),
            (false, "d"),
            (true, " "),
            (false, "yyyy")
        ]
    );
    // The body of Luxon's regular expression.
    assert_eq!(
        e.pattern,
        "^(January|February|March|April|May|June|July|August|September|October|November|December)(\\ )(\\d{1,2})(\\ )(\\d{4})$"
    );
    assert_eq!(e.raw_matches, None);
    assert!(e.matches.is_empty());
    assert_eq!(e.result, DateObject::new());
    assert!(e.zone.is_none());
    assert_eq!(e.specific_offset, None);
    let err = e.error.unwrap();
    assert_eq!(err.reason(), "unparsable");
    assert_eq!(
        err.explanation().as_deref(),
        Some("the input \"Aug 6 1982\" can't be parsed as format MMMM d yyyy")
    );
}

#[test]
fn explain_when_the_text_matches() {
    let _guard = common::zoned_ctx_utc();
    let e = DateTime::from_format_explain("August 32 1982", "MMMM d yyyy", &DateTimeOptions::new());
    assert_eq!(e.raw_matches.unwrap(), ["August", " ", "32", " ", "1982"]);
    assert_eq!(
        e.matches,
        [
            ('M', MatchValue::Number(8)),
            ('d', MatchValue::Number(32)),
            ('y', MatchValue::Number(1982))
        ]
    );
    assert_eq!(e.result, DateObject::ymd(1982, 8, 32));
    // The day is only rejected when the DateTime is built.
    assert!(e.error.is_none());
    assert_invalid(
        DateTime::from_format("August 32 1982", "MMMM d yyyy"),
        "unit out of range",
        Some("you specified 32 (of type number) as a day, which is invalid"),
    );
}

#[test]
fn explain_shows_the_post_processing() {
    let _guard = common::zoned_ctx_utc();
    let e = DateTime::from_format_explain(
        "Q3 2014 1 PM +05:30",
        "'Q'q yyyy h a Z",
        &DateTimeOptions::new(),
    );
    assert_eq!(
        e.pattern,
        "^(Q)(\\d{1,2})(\\ )(\\d{4})(\\ )(\\d{1,2})(\\ )(AM|PM)(\\ )(([+-]\\d{1,2})(?::(\\d{2}))?)$"
    );
    assert_eq!(
        e.raw_matches.unwrap(),
        ["Q", "3", " ", "2014", " ", "1", " ", "PM", " ", "+05:30"]
    );
    // Luxon: {"q":3,"y":2014,"h":13,"a":1,"Z":330,"M":7}
    assert_eq!(
        e.matches,
        [
            ('q', MatchValue::Number(3)),
            ('y', MatchValue::Number(2014)),
            ('h', MatchValue::Number(13)),
            ('a', MatchValue::Number(1)),
            ('Z', MatchValue::Offset(330)),
            ('M', MatchValue::Number(7)),
        ]
    );
    assert_eq!(e.result, DateObject::new().year(2014).month(7).hour(13));
    // Minutes, as in Luxon.
    assert_eq!(e.specific_offset, Some(330));
    let zone = e.zone.unwrap();
    assert_eq!(zone.to_string(), "UTC+5:30");
    assert!(e.error.is_none());
}

#[test]
fn explain_fractions_zones_and_errors() {
    let _guard = common::zoned_ctx_utc();
    let opts = DateTimeOptions::new();
    let e = DateTime::from_format_explain("04.5", "ss.u", &opts);
    // Luxon: {"s":4,"u":"5","S":500}
    assert_eq!(
        e.matches,
        [
            ('s', MatchValue::Number(4)),
            ('u', MatchValue::Text("5".to_string())),
            ('S', MatchValue::Number(500)),
        ]
    );
    assert_eq!(e.result, DateObject::new().second(4).millisecond(500));

    let e = DateTime::from_format_explain("13 PM", "h a", &opts);
    assert_eq!(e.raw_matches.unwrap(), ["13", " ", "PM"]);
    assert_eq!(e.result, DateObject::new().hour(13));
    assert_eq!(
        e.error.unwrap().reason(),
        "the 12-hour value \"13\" is not in the [1, 12] range"
    );

    let e = DateTime::from_format_explain("13 PM", "H a", &opts);
    assert_eq!(
        e.error.unwrap().reason(),
        "Can't include meridiem when specifying 24-hour format"
    );

    let e = DateTime::from_format_explain("2020 Not/AZone", "yyyy z", &opts);
    assert!(e.zone.is_none());
    assert_eq!(e.result, DateObject::new().year(2020));
    assert_eq!(e.error.unwrap().kind(), ErrorKind::UnsupportedZone);

    // Matches, but there is nothing to build a date from.
    let e = DateTime::from_format_explain("AM", "a", &opts);
    assert_eq!(e.raw_matches.unwrap(), ["AM"]);
    assert_eq!(e.matches, [('a', MatchValue::Number(0))]);
    assert_eq!(e.error.unwrap().kind(), ErrorKind::Unparsable);

    // Never fails: caps are reported in `error`.
    let e = DateTime::from_format_explain(&"1".repeat(3000), "y", &opts);
    assert_eq!(e.error.unwrap().kind(), ErrorKind::InputTooLong);
    assert!(e.input.chars().count() <= 200);
    let e = DateTime::from_format_explain("1", &"y ".repeat(600), &opts);
    assert_eq!(e.error.unwrap().kind(), ErrorKind::InputTooLong);
}

#[test]
fn explain_with_a_zone_name() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    let e = DateTime::from_format_explain("04.5 Europe/Paris", "ss.u z", &DateTimeOptions::new());
    assert_eq!(
        e.pattern,
        "^(\\d{2})(\\.)(\\d{1,9})(\\ )([a-z0-9_+-/]{1,256}?)$"
    );
    assert_eq!(
        e.raw_matches.unwrap(),
        ["04", ".", "5", " ", "Europe/Paris"]
    );
    assert_eq!(
        e.matches,
        [
            ('s', MatchValue::Number(4)),
            ('u', MatchValue::Text("5".to_string())),
            ('z', MatchValue::Text("Europe/Paris".to_string())),
            ('S', MatchValue::Number(500)),
        ]
    );
    assert_eq!(e.zone.unwrap().to_string(), "Europe/Paris");
    assert_eq!(e.specific_offset, None);
    assert!(e.error.is_none());
}

// ---- TokenParser ---------------------------------------------------------------

#[test]
fn token_parser_is_reusable() {
    let _guard = common::zoned_ctx_utc();
    let parser = TokenParser::new("yyyy-MM-dd HH:mm", &LocaleOptions::new()).unwrap();
    assert_eq!(parser.format(), "yyyy-MM-dd HH:mm");
    assert_eq!(parser.locale(), "en-US");
    assert_eq!(parser.tokens().len(), 9);
    assert_eq!(
        parser.pattern(),
        "^(\\d{4})(\\-)(\\d{2})(\\-)(\\d{2})(\\ )(\\d{2})(:)(\\d{2})$"
    );
    let opts = DateTimeOptions::new();
    for (text, want) in [
        ("2014-08-06 13:07", "2014-08-06T13:07:00.000Z"),
        ("1999-12-31 23:59", "1999-12-31T23:59:00.000Z"),
        ("2014-08-06 24:00", "2014-08-07T00:00:00.000Z"),
    ] {
        assert_eq!(
            iso_r(DateTime::from_format_parser(text, &parser, &opts)),
            want
        );
    }
    assert_invalid(
        DateTime::from_format_parser("2014-08-06", &parser, &opts),
        "unparsable",
        Some("the input \"2014-08-06\" can't be parsed as format yyyy-MM-dd HH:mm"),
    );
    // The parser is a plain value: clone it, send it to another thread.
    let clone = parser.clone();
    let handle = std::thread::spawn(move || {
        let _guard = common::zoned_ctx_utc();
        DateTime::from_format_parser("2014-08-06 13:07", &clone, &DateTimeOptions::new())
            .unwrap()
            .to_millis()
    });
    assert_eq!(handle.join().unwrap(), 1_407_330_420_000);
}

#[test]
fn token_parser_locale_must_match() {
    let _guard = common::zoned_ctx_utc();
    // R§7.5 row 26.
    let fr = TokenParser::new("yyyy", &LocaleOptions::new().locale("fr")).unwrap();
    assert_eq!(fr.locale(), "fr");
    let err = DateTime::from_format_parser("x", &fr, &DateTimeOptions::new()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidArgument);
    assert_eq!(
        err.reason(),
        "fromFormatParser called with a locale of Locale(en-US, null, null), but the format parser was created for Locale(fr, null, null)"
    );
    let fr_beng = TokenParser::new(
        "yyyy",
        &LocaleOptions::new()
            .locale("fr")
            .numbering_system(NumberingSystem::Beng),
    )
    .unwrap();
    let opts = DateTimeOptions::new()
        .locale("en-GB")
        .output_calendar(xtime::Calendar::Buddhist);
    let err = DateTime::from_format_parser("x", &fr_beng, &opts).unwrap_err();
    // The output calendar plays no part in parsing.
    assert_eq!(
        err.reason(),
        "fromFormatParser called with a locale of Locale(en-GB, null, null), but the format parser was created for Locale(fr, beng, null)"
    );
    let opts = DateTimeOptions::new()
        .locale("fr")
        .output_calendar(xtime::Calendar::Buddhist);
    let dt = DateTime::from_format_parser("1982", &fr, &opts).unwrap();
    assert_eq!(iso(&dt), "1982-01-01T00:00:00.000Z");
    assert_eq!(dt.output_calendar(), Some(xtime::Calendar::Buddhist));
}

#[test]
fn token_parser_uses_the_settings_of_the_call() {
    let _guard = common::zoned_ctx_utc();
    // The cutoff year and "now" are read when parsing, not when compiling.
    let parser = TokenParser::new("yy", &LocaleOptions::new()).unwrap();
    let opts = DateTimeOptions::new();
    assert_eq!(
        iso_r(DateTime::from_format_parser("55", &parser, &opts)),
        "2055-01-01T00:00:00.000Z"
    );
    let _scope = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(50));
    assert_eq!(
        iso_r(DateTime::from_format_parser("55", &parser, &opts)),
        "1955-01-01T00:00:00.000Z"
    );
}

// ---- caps and worst cases ------------------------------------------------------

#[test]
fn caps() {
    let _guard = common::zoned_ctx_utc();
    // Text: 2048 bytes.
    let text = "1".repeat(2049);
    let err = DateTime::from_format(&text, "y").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InputTooLong);
    assert_eq!(
        err.explanation().as_deref(),
        Some("the input is 2049 bytes long, the limit is 2048 bytes")
    );
    assert_eq!(
        DateTime::from_format(&"1".repeat(2048), "y")
            .unwrap_err()
            .kind(),
        ErrorKind::Unparsable
    );
    // Format: 1024 bytes.
    let err = DateTime::from_format("1", &"y".repeat(1025)).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InputTooLong);
    assert_eq!(
        DateTime::from_format("1", &"y".repeat(1024))
            .unwrap_err()
            .kind(),
        ErrorKind::Unparsable
    );
    // Tokens: 256.
    let parser = TokenParser::new(&"y ".repeat(128), &LocaleOptions::new()).unwrap();
    assert_eq!(parser.tokens().len(), 256);
    let err = TokenParser::new(&"y ".repeat(129), &LocaleOptions::new()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidArgument);
    assert_eq!(
        DateTime::from_format("1", &"y ".repeat(129))
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidArgument
    );
    // The error message repeats at most 120 characters of each.
    let fmt = format!("'{}'", "q".repeat(900));
    let err = DateTime::from_format(&"x".repeat(2000), &fmt).unwrap_err();
    assert!(err.explanation().unwrap().chars().count() < 400);
}

/// The worst cases for a backtracking matcher: many ambiguous tokens over
/// long input. Each must finish quickly, whatever the answer.
#[test]
fn hostile_format_and_input_pairs_finish_quickly() {
    let _guard = common::zoned_ctx_utc();
    let cases: Vec<(String, String)> = vec![
        // 128 lazy zone tokens (up to 256 choices each) over 2048 characters.
        ("z'a'".repeat(128), "a".repeat(2048)),
        ("z'a'".repeat(128), format!("{}!", "a".repeat(2047))),
        ("z ".repeat(128), "a ".repeat(1024)),
        ("z-".repeat(128), "-".repeat(2048)),
        // 256 one-or-two-digit tokens: 2^256 ways to split without the memo.
        ("dM".repeat(128), "1".repeat(300)),
        ("dM".repeat(128), format!("{}x", "1".repeat(300))),
        ("dM".repeat(128), "1".repeat(2048)),
        // Fractions (1–9 digits) next to years (1–6 digits).
        ("uy".repeat(128), "7".repeat(1500)),
        ("uy".repeat(128), format!("{}x", "7".repeat(1500))),
        // Offsets that can give digits back, next to digit tokens.
        ("ZZZH".repeat(64), "+1234".repeat(100)),
        ("ZZZH".repeat(64), format!("{}!", "+1234".repeat(64))),
        // Names that share prefixes with the text that follows.
        ("MMMM'M'".repeat(64), "MayM".repeat(64)),
        ("aG".repeat(128), "AMAD".repeat(512)),
        // Multi-byte text.
        ("'é'z".repeat(64), "éa".repeat(600)),
        ("z'日'".repeat(100), "日".repeat(600)),
    ];
    for (fmt, text) in cases {
        assert!(fmt.len() <= 1024 && text.len() <= 2048, "{fmt:.20}");
        let started = Instant::now();
        let result = DateTime::from_format(&text, &fmt);
        let explain = DateTime::from_format_explain(&text, &fmt, &DateTimeOptions::new());
        let elapsed = started.elapsed();
        assert!(
            elapsed < Duration::from_secs(10),
            "{fmt:.20} / {text:.20} took {elapsed:?}"
        );
        // The answers themselves are covered elsewhere; both calls agree
        // on whether the text matches.
        assert_eq!(explain.input, text);
        if explain.raw_matches.is_none() {
            assert_eq!(
                result.unwrap_err().kind(),
                ErrorKind::Unparsable,
                "{fmt:.20}"
            );
        }
    }
}

// ---- review findings (docs/review/parsing-and-verification.md) ------------------

/// Finding 4: white space inside the literal text of a macro expansion
/// accepts any white space that is not a line break. Luxon prints U+202F
/// before the Russian "г." in UTC and a plain space in an IANA zone, and
/// reads back only the form its own expansion holds.
#[test]
fn review_4_white_space_in_macro_literals() {
    let _guard = common::zoned_ctx_utc();
    if !locale_available("ru") {
        println!("skipped: locale data not built in");
        return;
    }
    let want = "1990-12-07T00:00:00.000Z";
    for space in [' ', '\u{202F}', '\u{00A0}', '\u{2009}', '\t'] {
        let text = format!("7 дек. 1990{space}г.");
        assert_eq!(ff_loc(&text, "DD", "ru"), want, "{text:?}");
        let text = format!("7{space}дек.{space}1990{space}г.");
        assert_eq!(ff_loc(&text, "DD", "ru"), want, "{text:?}");
        let text = format!("7 декабря 1990{space}г.");
        assert_eq!(ff_loc(&text, "DDD", "ru"), want, "{text:?}");
    }
    // What xtime prints reads back, with either kind of space in it.
    let dt = DateTime::utc_ymd(1990, 12, 7).unwrap().set_locale("ru");
    for fmt in ["DD", "DDD", "DDDD", "ff", "FF"] {
        let printed = dt.to_format(fmt);
        assert_eq!(ff_loc(&printed, fmt, "ru"), want, "{fmt}: {printed:?}");
        let narrow = printed.replace(' ', "\u{202F}");
        assert_eq!(ff_loc(&narrow, fmt, "ru"), want, "{fmt}: {narrow:?}");
    }
    // Still one character for one character, never a line break, and the
    // rest of the literal is exact.
    for text in [
        "7 дек. 1990г.",
        "7 дек. 1990  г.",
        "7 дек. 1990\nг.",
        "7 дек. 1990\rг.",
        "7 дек. 1990 г",
        "7 дек. 1990 x.",
        "7 дек. 1990_г.",
    ] {
        assert_eq!(ff_loc(text, "DD", "ru"), "ERR unparsable", "{text:?}");
    }
    // A comma and a space, as in en-US: the comma is exact, the space is
    // any space.
    assert_eq!(ff("Aug 6,\u{00A0}2014", "DD"), "2014-08-06T00:00:00.000Z");
    assert_eq!(ff("Aug 6,\u{202F}2014", "DD"), "2014-08-06T00:00:00.000Z");
    unparsable("Aug 6 2014", "DD");
    unparsable("Aug 6,2014", "DD");
    assert_eq!(ff("Aug 6,\n2014", "DD"), "ERR unparsable");
    // Literal text the caller wrote is still exact: only macro expansions
    // are read loosely.
    assert_eq!(ff("Aug 6,\u{00A0}2014", "MMM d, yyyy"), "ERR unparsable");
    assert_eq!(ff("6\u{202F}г.", "d 'г.'"), "ERR unparsable");
    assert_eq!(ff("2014 6 г.", "yyyy d 'г.'"), "2014-01-06T00:00:00.000Z");
    // The pattern text says so.
    let parser = TokenParser::new("DD", &LocaleOptions::new().locale("ru")).unwrap();
    assert!(
        parser.pattern().ends_with("([^\\S\\n\\r]г\\.)$"),
        "{}",
        parser.pattern()
    );
}

/// Finding 8: `from_format_explain` reports the offset that the zone of
/// the text does not have, as `from_format` does.
#[test]
fn review_8_explain_reports_an_offset_mismatch() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    let fmt = "yyyy-MM-dd z Z";
    let text = "2020-01-01 Europe/Paris +09:00";
    let strict = DateTimeOptions::new();
    let direct = DateTime::from_format_with(text, fmt, &strict).unwrap_err();
    assert_eq!(direct.reason(), "offset mismatch");
    let e = DateTime::from_format_explain(text, fmt, &strict);
    assert_eq!(
        e.error.as_ref().map(|e| e.reason().to_string()),
        Some("offset mismatch".into())
    );
    assert_eq!(e.error, Some(direct));
    // Everything else is still explained.
    assert_eq!(e.zone.unwrap().to_string(), "Europe/Paris");
    assert_eq!(e.specific_offset, Some(540));
    assert_eq!(e.raw_matches.unwrap().len(), 9);
    // An offset the zone has is no error, in winter and in summer, and on
    // either side of a repeated hour.
    for text in [
        "2020-01-01 Europe/Paris +01:00",
        "2020-07-01 Europe/Paris +02:00",
        "2020-10-25 Europe/Paris +02:00",
    ] {
        let e = DateTime::from_format_explain(text, fmt, &strict);
        assert_eq!(e.error, None, "{text}");
        assert!(DateTime::from_format_with(text, fmt, &strict).is_ok());
    }
    let e = DateTime::from_format_explain("2020-07-01 Europe/Paris +01:00", fmt, &strict);
    assert_eq!(
        e.error.map(|e| e.reason().to_string()),
        Some("offset mismatch".into())
    );
    // The lenient reading has no such check, here as in `from_format`.
    for opts in [
        DateTimeOptions::new().strict_offset(false),
        DateTimeOptions::new().disambiguation(xtime::Disambiguation::LuxonCompat),
    ] {
        let e = DateTime::from_format_explain(text, fmt, &opts);
        assert_eq!(e.error, None);
        assert!(DateTime::from_format_with(text, fmt, &opts).is_ok());
    }
    // A fixed zone is the offset itself.
    let e = DateTime::from_format_explain("2020-01-01 +09:00", "yyyy-MM-dd Z", &strict);
    assert_eq!(e.error, None);
    // Field ranges are still not checked here, with or without an offset.
    let e = DateTime::from_format_explain("2020-13-41 Europe/Paris +09:00", fmt, &strict);
    assert_eq!(e.error, None);
    let e = DateTime::from_format_explain("2020-13-41", "yyyy-MM-dd", &strict);
    assert_eq!(e.error, None);
}

/// Finding 5: a weekday name is accepted in both of its forms. Luxon's
/// `EEE` knows only the stand-alone form (`Fr`) although its own formatter
/// prints the other one (`Fr.`); xtime reads what it prints.
#[test]
fn review_5_both_forms_of_a_weekday_name() {
    let _guard = common::zoned_ctx_utc();
    if !locale_available("de") {
        println!("skipped: locale data not built in");
        return;
    }
    let want = "2020-07-17T00:00:00.000Z";
    // Luxon: unparsable.
    assert_eq!(
        ff_loc("Fr., 17. Juli 2020", "EEE, d. MMMM yyyy", "de"),
        want
    );
    // Luxon: valid.
    assert_eq!(ff_loc("Fr, 17. Juli 2020", "EEE, d. MMMM yyyy", "de"), want);
    let dt = DateTime::utc_ymd(2020, 7, 17).unwrap().set_locale("de");
    let printed = dt.to_format("EEE, d. MMMM yyyy");
    assert_eq!(
        ff_loc(&printed, "EEE, d. MMMM yyyy", "de"),
        want,
        "{printed}"
    );
}

/// Finding 6: a fraction is cut to milliseconds, never rounded. Luxon
/// computes it in floating point, where twenty nines round up to 1000 ms
/// and the value is then refused ("unit out of range").
#[test]
fn review_6_long_fractions_are_cut_not_rounded() {
    let _guard = common::zoned_ctx_utc();
    let nines = "9".repeat(20);
    assert_eq!(
        iso_r(DateTime::from_iso(&format!("2020-01-01T00:00:00.{nines}Z"))),
        "2020-01-01T00:00:00.999Z"
    );
    assert_eq!(
        iso_r(DateTime::from_sql(&format!("2020-01-01 00:00:00.{nines}"))),
        "2020-01-01T00:00:00.999Z"
    );
    assert_eq!(
        iso_r(DateTime::from_iso("2020-01-01T23:59:59.9999999999999999Z")),
        "2020-01-01T23:59:59.999Z"
    );
}

/// Finding 7: two Luxon bugs that xtime does not copy. Luxon reads the
/// full-width digits 8 and 9 wrongly (`１９８２` becomes the year 12), and
/// its `u` and `uu` tokens give 0 ms in a non-Latin numbering system.
#[test]
fn review_7_fullwide_digits_and_fractions_in_other_numbering_systems() {
    let _guard = common::zoned_ctx_utc();
    let fullwide = DateTimeOptions::new().numbering_system(NumberingSystem::Fullwide);
    let dt = DateTime::from_format_with("１９８２", "yyyy", &fullwide).unwrap();
    assert_eq!(dt.year(), 1982);
    let dt = DateTime::from_format_with("２０２８-０９-１９", "yyyy-MM-dd", &fullwide).unwrap();
    assert_eq!((dt.year(), dt.month(), dt.day()), (2028, 9, 19));
    let arab = DateTimeOptions::new().numbering_system(NumberingSystem::Arab);
    let dt = DateTime::from_format_with("٥", "u", &arab).unwrap();
    assert_eq!(dt.millisecond(), 500);
    let dt = DateTime::from_format_with("٢٥", "uu", &arab).unwrap();
    assert_eq!(dt.millisecond(), 250);
}
