// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `from_rfc2822`, `from_http` and `from_sql`: every row of the research
//! report (R§5.7–5.9, R§7.5) with exact results and failure reasons.

#[macro_use]
mod common;
#[macro_use]
mod parse_support;

use common::assert_invalid;
use parse_support::{iso, iso_r, keep};
use xtime::{DateTime, DateTimeOptions, ErrorKind, Settings, SettingsOverride};

fn rfc(text: &str) -> String {
    iso_r(DateTime::from_rfc2822(text))
}

fn http(text: &str) -> String {
    iso_r(DateTime::from_http(text))
}

fn sql(text: &str) -> String {
    iso_r(DateTime::from_sql(text))
}

// ---- RFC 2822 ---------------------------------------------------------------

#[test]
fn rfc2822_forms() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(
        rfc("Fri, 25 Nov 2016 13:23:12 +0600"),
        "2016-11-25T07:23:12.000Z"
    );
    assert_eq!(rfc("25 Nov 2016 13:23:12 GMT"), "2016-11-25T13:23:12.000Z");
    assert_eq!(rfc("25 Nov 2016 13:23 Z"), "2016-11-25T13:23:00.000Z");
    assert_eq!(rfc("25 Nov 2016 13:23 z"), "2016-11-25T13:23:00.000Z");
    assert_eq!(
        rfc("Tue, 01 Nov 2016 13:23:12 EDT"),
        "2016-11-01T17:23:12.000Z"
    );
    assert_eq!(rfc("1 Nov 2016 13:23:12 -0000"), "2016-11-01T13:23:12.000Z");
    assert_eq!(rfc("1 Nov 2016 13:23:12 -0030"), "2016-11-01T13:53:12.000Z");
    assert_eq!(
        rfc("01 Nov 2016 24:00:00 +0000"),
        "2016-11-02T00:00:00.000Z"
    );
    // Hour 24 is the next day, so the weekday of the written day is wrong.
    assert_invalid(
        DateTime::from_rfc2822("Tue, 01 Nov 2016 24:00:00 +0000"),
        "mismatched weekday",
        Some("you can't specify both a weekday of 2 and a date of 2016-11-02T00:00:00.000Z"),
    );
}

#[test]
fn rfc2822_obsolete_zones() {
    let _guard = common::zoned_ctx_utc();
    let cases = [
        ("GMT", 0),
        ("UT", 0),
        ("EDT", -240),
        ("EST", -300),
        ("CDT", -300),
        ("CST", -360),
        ("MDT", -360),
        ("MST", -420),
        ("PDT", -420),
        ("PST", -480),
    ];
    for (name, offset) in cases {
        let text = format!("01 Nov 2016 12:00:00 {name}");
        let dt = DateTime::from_rfc2822_with(&text, &keep()).unwrap();
        assert_eq!(dt.offset(), offset, "{name}");
        assert_eq!(dt.hour(), 12, "{name}");
        // The zone is a fixed offset, not the region the name suggests.
        assert!(dt.is_offset_fixed(), "{name}");
    }
    // Other military letters and lower case are not supported.
    for bad in ["A", "N", "UTC", "gmt", "est", "BST", "+06:00", "+06", ""] {
        let text = format!("01 Nov 2016 12:00:00 {bad}");
        assert_eq!(rfc(&text), "ERR unparsable", "{bad:?}");
    }
}

#[test]
fn rfc2822_two_digit_years() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(rfc("1 Nov 16 13:23:12 PST"), "2016-11-01T21:23:12.000Z");
    assert_eq!(rfc("1 Nov 60 13:23:12 Z"), "2060-11-01T13:23:12.000Z");
    assert_eq!(rfc("1 Nov 61 13:23:12 Z"), "1961-11-01T13:23:12.000Z");
    // Three and four digits are taken literally.
    assert_eq!(rfc("1 Nov 016 13:23:12 Z"), "0016-11-01T13:23:12.000Z");
    assert_eq!(rfc("1 Nov 0016 13:23:12 Z"), "0016-11-01T13:23:12.000Z");
    assert_eq!(rfc("1 Nov 999 13:23:12 Z"), "0999-11-01T13:23:12.000Z");
    assert_eq!(rfc("1 Nov 6 13:23:12 Z"), "ERR unparsable");
    assert_eq!(rfc("1 Nov 20161 13:23:12 Z"), "ERR unparsable");
    let _scope = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(2030));
    assert_eq!(rfc("1 Nov 30 13:23:12 Z"), "2030-11-01T13:23:12.000Z");
    assert_eq!(rfc("1 Nov 31 13:23:12 Z"), "1931-11-01T13:23:12.000Z");
}

#[test]
fn rfc2822_comments_and_folding() {
    let _guard = common::zoned_ctx_utc();
    let want = "2016-11-01T06:53:12.000Z";
    assert_eq!(rfc("Tue, 01 Nov 2016 13:23:12 +0630 (comment)"), want);
    assert_eq!(rfc("Tue,  01 Nov 2016 13:23:12 +0630"), want);
    assert_eq!(rfc("(c) Tue, 01 Nov 2016 13:23:12 +0630 (d)"), want);
    assert_eq!(rfc("Tue,\t01 Nov 2016\n 13:23:12 +0630"), want);
    assert_eq!(rfc("  Tue, 01 Nov 2016 13:23:12 +0630\n"), want);
    assert_eq!(rfc("Tue, 01 (a) Nov (b) 2016 13:23:12 +0630"), want);
    assert_eq!(rfc("Tue,(x)01 Nov 2016 13:23:12 +0630"), want);
    assert_eq!(rfc("Tue,\u{00A0}01\u{2003}Nov 2016 13:23:12 +0630"), want);
    // Comments do not nest: only the innermost pair is removed.
    assert_eq!(
        rfc("Tue, 01 Nov 2016 13:23:12 +0630 (a (nested) b)"),
        "ERR unparsable"
    );
    assert_eq!(rfc("Tue, 01 Nov 2016 13:23:12 +0630 ("), "ERR unparsable");
    // A comment cannot split a token.
    assert_eq!(rfc("Tue, 01 No(x)v 2016 13:23:12 +0630"), "ERR unparsable");
}

#[test]
fn rfc2822_weekday_must_match() {
    let _guard = common::zoned_ctx_utc();
    assert_invalid(
        DateTime::from_rfc2822("Wed, 01 Nov 2016 13:23:12 +0600"),
        "mismatched weekday",
        Some("you can't specify both a weekday of 3 and a date of 2016-11-01T13:23:12.000+06:00"),
    );
    for (i, wd) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        .iter()
        .enumerate()
    {
        // 2016-11-07 is a Monday.
        let text = format!("{wd}, {:02} Nov 2016 13:23:12 +0000", 7 + i);
        assert!(DateTime::from_rfc2822(&text).is_ok(), "{text}");
    }
}

#[test]
fn rfc2822_failures() {
    let _guard = common::zoned_ctx_utc();
    assert_invalid(
        DateTime::from_rfc2822("nope"),
        "unparsable",
        Some("the input \"nope\" can't be parsed as RFC 2822"),
    );
    assert_invalid(
        DateTime::from_rfc2822("Tue, 31 Nov 2016 13:23:12 +0000"),
        "unit out of range",
        Some("you specified 31 (of type number) as a day, which is invalid"),
    );
    assert_invalid(
        DateTime::from_rfc2822("01 Nov 2016 13:23:60 +0000"),
        "unit out of range",
        Some("you specified 60 (of type number) as a second, which is invalid"),
    );
    for bad in [
        "",
        "tue, 01 Nov 2016 13:23:12 +0000",
        "Tue 01 Nov 2016 13:23:12 +0000",
        "Tuesday, 01 Nov 2016 13:23:12 +0000",
        "Tue, 01 nov 2016 13:23:12 +0000",
        "Tue, 01 November 2016 13:23:12 +0000",
        "Tue, 001 Nov 2016 13:23:12 +0000",
        "Tue, 01 Nov 2016 1:23:12 +0000",
        "Tue, 01 Nov 2016 13:23:12",
        "Tue, 01 Nov 2016 13:23:12 +000",
        "Tue, 01 Nov 2016 13:23:12 +00000",
        "Tue, 01 Nov 2016 13:23:12.5 +0000",
        "Tue, 01 Nov 2016T13:23:12 +0000",
        "2016-11-01T13:23:12Z",
    ] {
        assert_eq!(rfc(bad), "ERR unparsable", "{bad:?}");
    }
    // Minutes above 59 are not an offset (Luxon reads +0599 as +06:39).
    for bad in ["+9960", "+0560", "-0199"] {
        let text = format!("01 Nov 2016 13:23:12 {bad}");
        assert_eq!(
            DateTime::from_rfc2822(&text).unwrap_err().kind(),
            ErrorKind::Unparsable,
            "{bad}"
        );
    }
    assert!(DateTime::from_rfc2822("01 Nov 2016 13:23:12 +9959").is_ok());
    let long = format!("01 Nov 2016 13:23:12 +0000 ({})", "c".repeat(1024));
    assert_eq!(
        DateTime::from_rfc2822(&long).unwrap_err().kind(),
        ErrorKind::InputTooLong
    );
}

#[test]
fn rfc2822_zone_options() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    // Converted to the default zone (America/New_York) unless asked.
    let dt = DateTime::from_rfc2822("Fri, 25 Nov 2016 13:23:12 +0600").unwrap();
    assert_eq!(iso(&dt), "2016-11-25T02:23:12.000-05:00");
    let dt = DateTime::from_rfc2822_with("Fri, 25 Nov 2016 13:23:12 +0600", &keep()).unwrap();
    assert_eq!(iso(&dt), "2016-11-25T13:23:12.000+06:00");
    assert_eq!(dt.zone_name(), "UTC+6");
    let paris = DateTimeOptions::new().zone("Europe/Paris");
    let dt = DateTime::from_rfc2822_with("Fri, 25 Nov 2016 13:23:12 +0600", &paris).unwrap();
    assert_eq!(iso(&dt), "2016-11-25T08:23:12.000+01:00");
}

// ---- HTTP -------------------------------------------------------------------

#[test]
fn http_three_forms() {
    let _guard = common::zoned_ctx_utc();
    let want = "1994-11-06T08:49:37.000Z";
    assert_eq!(http("Sun, 06 Nov 1994 08:49:37 GMT"), want);
    assert_eq!(http("Sunday, 06-Nov-94 08:49:37 GMT"), want);
    assert_eq!(http("Sun Nov  6 08:49:37 1994"), want);
    assert_eq!(http("Sun Nov 06 08:49:37 1994"), want);
    // Two-digit years of RFC 850 go through the cutoff year.
    assert_eq!(
        http("Saturday, 06-Nov-60 08:49:37 GMT"),
        "2060-11-06T08:49:37.000Z"
    );
    assert_eq!(
        http("Monday, 06-Nov-61 08:49:37 GMT"),
        "1961-11-06T08:49:37.000Z"
    );
    // Hour 24 is the next day, so the weekday of the written day is wrong.
    assert_invalid(
        DateTime::from_http("Sun, 06 Nov 1994 24:00:00 GMT"),
        "mismatched weekday",
        Some("you can't specify both a weekday of 7 and a date of 1994-11-07T00:00:00.000Z"),
    );
    assert_eq!(
        http("Mon, 06 Nov 1994 24:00:00 GMT"),
        "1994-11-07T00:00:00.000Z"
    );
}

#[test]
fn http_is_always_utc() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let dt = DateTime::from_http("Sun, 06 Nov 1994 08:49:37 GMT").unwrap();
    assert_eq!(iso(&dt), "1994-11-06T03:49:37.000-05:00");
    let dt = DateTime::from_http_with("Sun, 06 Nov 1994 08:49:37 GMT", &keep()).unwrap();
    assert_eq!(iso(&dt), "1994-11-06T08:49:37.000Z");
    assert_eq!(dt.zone_name(), "UTC");
    let paris = DateTimeOptions::new().zone("Europe/Paris");
    let dt = DateTime::from_http_with("Sun Nov  6 08:49:37 1994", &paris).unwrap();
    assert_eq!(iso(&dt), "1994-11-06T09:49:37.000+01:00");
}

#[test]
fn http_failures() {
    let _guard = common::zoned_ctx_utc();
    assert_invalid(
        DateTime::from_http("Sun Nov 16 08:49:37 1994"),
        "mismatched weekday",
        Some("you can't specify both a weekday of 7 and a date of 1994-11-16T08:49:37.000Z"),
    );
    assert_invalid(
        DateTime::from_http("Mon, 06 Nov 1994 08:49:37 GMT"),
        "mismatched weekday",
        Some("you can't specify both a weekday of 1 and a date of 1994-11-06T08:49:37.000Z"),
    );
    assert_invalid(
        DateTime::from_http("nope"),
        "unparsable",
        Some("the input \"nope\" can't be parsed as HTTP"),
    );
    assert_invalid(
        DateTime::from_http("Sun, 06 Nov 1994 08:60:37 GMT"),
        "unit out of range",
        Some("you specified 60 (of type number) as a minute, which is invalid"),
    );
    for bad in [
        "",
        "Sun, 06 Nov 1994 08:49:37 UTC",
        "Sun, 06 Nov 1994 08:49:37 +0000",
        "Sun, 6 Nov 1994 08:49:37 GMT",
        "Sun, 06 Nov 94 08:49:37 GMT",
        "Sun, 06 Nov 1994 08:49 GMT",
        "Sunday, 06-Nov-1994 08:49:37 GMT",
        "Sun, 06-Nov-94 08:49:37 GMT",
        "Sunday, 06 Nov 1994 08:49:37 GMT",
        "Sun Nov 6 08:49:37 1994",
        "Sun Nov  6 08:49:37 94",
        "Sun Nov  6 08:49:37 1994 GMT",
        " Sun, 06 Nov 1994 08:49:37 GMT",
        "Sun, 06 Nov 1994 08:49:37 GMT\n",
        "sun, 06 nov 1994 08:49:37 gmt",
        "Sun,  06 Nov 1994 08:49:37 GMT",
    ] {
        assert_eq!(http(bad), "ERR unparsable", "{bad:?}");
    }
    let long = format!("Sun, 06 Nov 1994 08:49:37 GMT{}", " ".repeat(1024));
    assert_eq!(
        DateTime::from_http(&long).unwrap_err().kind(),
        ErrorKind::InputTooLong
    );
}

// ---- SQL --------------------------------------------------------------------

#[test]
fn sql_forms() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(sql("2017-05-15"), "2017-05-15T00:00:00.000Z");
    assert_eq!(sql("2017-05-15 09:12:34"), "2017-05-15T09:12:34.000Z");
    assert_eq!(sql("2017-05-15 09:12:34.342"), "2017-05-15T09:12:34.342Z");
    assert_eq!(
        sql("2017-05-15 09:12:34.342+06:00"),
        "2017-05-15T03:12:34.342Z"
    );
    assert_eq!(
        sql("2017-05-15 09:12:34.342 +06:00"),
        "2017-05-15T03:12:34.342Z"
    );
    assert_eq!(sql("2017-05-15 09:12:34.342Z"), "2017-05-15T09:12:34.342Z");
    assert_eq!(sql("2017-05-15 09:12:34 -05"), "2017-05-15T14:12:34.000Z");
    assert_eq!(sql("2017-05-15 09:12"), "2017-05-15T09:12:00.000Z");
    assert_eq!(sql("2017-05-15 0912"), "2017-05-15T09:12:00.000Z");
    assert_eq!(sql("2017-05-15 24:00:00"), "2017-05-16T00:00:00.000Z");
    // A time alone is today (now is 2020-07-15).
    assert_eq!(sql("09:12:34.342"), "2020-07-15T09:12:34.342Z");
    assert_eq!(sql("09:12"), "2020-07-15T09:12:00.000Z");
    assert_eq!(sql("09:12:34,5"), "2020-07-15T09:12:34.500Z");
    // Read as the time 20:17 with the offset -05, exactly as Luxon does.
    assert_eq!(sql("2017-05"), "2020-07-16T01:17:00.000Z");
    // Luxon's expression allows one trailing space after the time.
    assert_eq!(sql("2017-05-15 09:12:34 "), "2017-05-15T09:12:34.000Z");
}

#[test]
fn sql_zone_names() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    assert_eq!(
        sql("2017-05-15 09:12:34.342 America/Los_Angeles"),
        "2017-05-15T16:12:34.342Z"
    );
    let dt =
        DateTime::from_sql_with("2017-05-15 09:12:34.342 America/Los_Angeles", &keep()).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:12:34.342-07:00");
    assert_eq!(dt.zone_name(), "America/Los_Angeles");
    assert_eq!(sql("2017-05-15 09:12:34 UTC"), "2017-05-15T09:12:34.000Z");
    assert_eq!(sql("09:12 Europe/Paris"), "2020-07-15T07:12:00.000Z");
    assert_invalid(
        DateTime::from_sql("2017-05-15 09:12:34 Fantasia/Castle"),
        "unsupported zone",
        Some("the zone \"Fantasia/Castle\" is not supported"),
    );
    // "Z" is an offset, a longer word is a zone name.
    assert_invalid(
        DateTime::from_sql("2017-05-15 09:12:34 Zzz"),
        "unsupported zone",
        Some("the zone \"Zzz\" is not supported"),
    );
}

#[test]
fn sql_utc_needs_no_database() {
    let _guard = common::zoned_ctx_utc();
    let dt = DateTime::from_sql_with("2017-05-15 09:12:34 UTC", &keep()).unwrap();
    assert_eq!(dt.to_millis(), 1_494_839_554_000);
    assert_eq!(dt.zone_name(), "UTC");
}

#[test]
fn sql_failures() {
    let _guard = common::zoned_ctx_utc();
    assert_invalid(
        DateTime::from_sql("2017-05-15T09:12:34"),
        "unparsable",
        Some("the input \"2017-05-15T09:12:34\" can't be parsed as SQL"),
    );
    assert_invalid(
        DateTime::from_sql("2017-02-30 00:00:00"),
        "unit out of range",
        Some("you specified 30 (of type number) as a day, which is invalid"),
    );
    for bad in [
        "",
        "2017-5-15",
        "20170515",
        "2017-05-15  09:12:34",
        "2017-05-15 ",
        "2017-05-15 9:12",
        "2017-05-15 09:12:34  +06:00",
        "2017-05-15 09:12:34 +06:00 ",
        "2017-05-15 09:12:34 UTC ",
        "2017-05-15 09:12:34 5",
        "+002017-05-15",
        "2017-W20-1",
    ] {
        assert_eq!(sql(bad), "ERR unparsable", "{bad:?}");
    }
    let long = format!("2017-05-15 09:12:34 {}", "a".repeat(1024));
    assert_eq!(
        DateTime::from_sql(&long).unwrap_err().kind(),
        ErrorKind::InputTooLong
    );
}

#[test]
fn sql_zone_options() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    // Zone-less text is wall time in the default zone.
    let dt = DateTime::from_sql("2017-05-15 09:12:34").unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:12:34.000-04:00");
    let dt = DateTime::from_sql("2017-05-15 09:12:34 +06:00").unwrap();
    assert_eq!(iso(&dt), "2017-05-14T23:12:34.000-04:00");
    let dt = DateTime::from_sql_with("2017-05-15 09:12:34 +06:00", &keep()).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:12:34.000+06:00");
    let utc = DateTimeOptions::new().zone("utc");
    let dt = DateTime::from_sql_with("2017-05-15 09:12:34", &utc).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:12:34.000Z");
}
