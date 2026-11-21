// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `DateTime::from_iso`: every ISO row of the research report (R§5.5,
//! R§5.6, R§7.5) with exact results and failure reasons, plus the xtime
//! extensions (`[+05:30]`, strict offsets, leap-second policy).

#[macro_use]
mod common;
#[macro_use]
mod parse_support;

use common::assert_invalid;
use parse_support::{iso, iso_r, keep};
use xtime::{DateTime, DateTimeOptions, Disambiguation, ErrorKind, LeapSecondPolicy, TimeZone};

fn parse(text: &str) -> String {
    iso_r(DateTime::from_iso(text))
}

fn unparsable(text: &str) {
    assert_invalid(
        DateTime::from_iso(text),
        "unparsable",
        Some(&format!("the input \"{text}\" can't be parsed as ISO 8601")),
    );
}

fn out_of_range(text: &str, value: i64, unit: &str) {
    assert_invalid(
        DateTime::from_iso(text),
        "unit out of range",
        Some(&format!(
            "you specified {value} (of type number) as a {unit}, which is invalid"
        )),
    );
}

#[test]
fn calendar_dates() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(parse("2016"), "2016-01-01T00:00:00.000Z");
    assert_eq!(parse("2016-05"), "2016-05-01T00:00:00.000Z");
    assert_eq!(parse("201605"), "2016-05-01T00:00:00.000Z");
    assert_eq!(parse("20160525"), "2016-05-25T00:00:00.000Z");
    assert_eq!(parse("2016-05-25"), "2016-05-25T00:00:00.000Z");
    // The separators are independently optional.
    assert_eq!(parse("2016-0525"), "2016-05-25T00:00:00.000Z");
    assert_eq!(parse("201605-25"), "2016-05-25T00:00:00.000Z");
}

#[test]
fn extended_years() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(parse("+002016-05-25"), "2016-05-25T00:00:00.000Z");
    assert_eq!(parse("-000001-01-01"), "-000001-01-01T00:00:00.000Z");
    assert_eq!(parse("+010000-01-01"), "+010000-01-01T00:00:00.000Z");
    assert_eq!(parse("-000000-06-01"), "0000-06-01T00:00:00.000Z");
    assert_eq!(parse("0000-01-01"), "0000-01-01T00:00:00.000Z");
    assert_eq!(parse("0099-12-31"), "0099-12-31T00:00:00.000Z");
    // The sign needs six digits; four digits take no sign.
    unparsable("+2016-05-25");
    unparsable("-2016-05-25");
    unparsable("+0002016-05-25");
    // Week and ordinal dates have no extended years.
    unparsable("+002016-W21-3");
    unparsable("+002016-200");
}

#[test]
fn the_limits_of_the_range() {
    let _guard = common::zoned_ctx_utc();
    let max = DateTime::from_iso("+275760-09-13T00:00:00.000Z").unwrap();
    assert_eq!(max.to_millis(), 8_640_000_000_000_000);
    let min = DateTime::from_iso("-271821-04-20T00:00:00.000Z").unwrap();
    assert_eq!(min.to_millis(), -8_640_000_000_000_000);
    assert_invalid(
        DateTime::from_iso("+275760-09-13T00:00:00.001Z"),
        "invalid input",
        None,
    );
    assert_invalid(
        DateTime::from_iso("-271821-04-19T23:59:59.999Z"),
        "invalid input",
        None,
    );
    // Luxon accepts this one and returns an instant past the maximum;
    // xtime keeps every value inside the range.
    assert_invalid(
        DateTime::from_iso("+275760-09-12T23:00:00-01:01"),
        "invalid input",
        None,
    );
    assert_eq!(
        DateTime::from_iso("+275760-09-12T23:00:00-01:00")
            .unwrap()
            .to_millis(),
        8_640_000_000_000_000
    );
}

#[test]
fn week_dates() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(parse("2016-W21-3"), "2016-05-25T00:00:00.000Z");
    assert_eq!(parse("2016W213"), "2016-05-25T00:00:00.000Z");
    assert_eq!(parse("2016-W21"), "2016-05-23T00:00:00.000Z");
    assert_eq!(parse("2016W21"), "2016-05-23T00:00:00.000Z");
    assert_eq!(parse("2015-W53-7"), "2016-01-03T00:00:00.000Z");
    assert_eq!(parse("2009-W01-1"), "2008-12-29T00:00:00.000Z");
    assert_eq!(parse("2016-W21-3T09:24"), "2016-05-25T09:24:00.000Z");
    out_of_range("2016-W53-1", 53, "week");
    out_of_range("2016-W00-1", 0, "week");
    out_of_range("2016-W01-8", 8, "weekday");
    // `W` must be upper case.
    unparsable("2016-w21-3");
}

#[test]
fn ordinal_dates() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(parse("2016-200"), "2016-07-18T00:00:00.000Z");
    assert_eq!(parse("2016200"), "2016-07-18T00:00:00.000Z");
    assert_eq!(parse("2000-366"), "2000-12-31T00:00:00.000Z");
    assert_eq!(parse("2016-200T09:24:15.5+02"), "2016-07-18T07:24:15.500Z");
    out_of_range("1999-366", 366, "ordinal");
    out_of_range("2016-000", 0, "ordinal");
}

#[test]
fn times_after_a_date() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(parse("2016-05-25T09"), "2016-05-25T09:00:00.000Z");
    assert_eq!(parse("2016-05-25T09:24"), "2016-05-25T09:24:00.000Z");
    assert_eq!(parse("2016-05-25T0924"), "2016-05-25T09:24:00.000Z");
    assert_eq!(parse("2016-05-25T09:24:15"), "2016-05-25T09:24:15.000Z");
    assert_eq!(parse("2016-05-25T092415"), "2016-05-25T09:24:15.000Z");
    assert_eq!(parse("2016-05-25T092415.123"), "2016-05-25T09:24:15.123Z");
    assert_eq!(parse("2016-05-25T09:2415"), "2016-05-25T09:24:15.000Z");
    assert_eq!(parse("20160525T0924Z"), "2016-05-25T09:24:00.000Z");
    // Lower-case `t` and `z` are accepted.
    assert_eq!(parse("2016-05-25t09:24z"), "2016-05-25T09:24:00.000Z");
    // A space is not a separator; a time needs two-digit hours.
    unparsable("2016-05-25 09:24");
    unparsable("2016-05-25T9:24");
    unparsable("2016-05-25T");
    unparsable("2016-5-25");
}

#[test]
fn fractions_are_truncated_to_milliseconds() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(
        parse("2016-05-25T09:24:15,123456"),
        "2016-05-25T09:24:15.123Z"
    );
    assert_eq!(
        parse("2016-05-25T09:24:15.1234567890123"),
        "2016-05-25T09:24:15.123Z"
    );
    assert_eq!(parse("2016-05-25T09:24:15.1"), "2016-05-25T09:24:15.100Z");
    assert_eq!(parse("2016-05-25T09:24:15.01"), "2016-05-25T09:24:15.010Z");
    assert_eq!(
        parse("2016-05-25T09:24:15.9999"),
        "2016-05-25T09:24:15.999Z"
    );
    // Thirty digits at most; a fraction needs seconds.
    let thirty = format!("2016-05-25T09:24:15.{}", "9".repeat(30));
    assert_eq!(parse(&thirty), "2016-05-25T09:24:15.999Z");
    assert_eq!(
        parse(&format!("2016-05-25T09:24:15.{}", "9".repeat(31))),
        "ERR unparsable"
    );
    unparsable("2016-05-25T09:24.5");
    unparsable("2016-05-25T09:24:15.");
}

#[test]
fn time_only_uses_today() {
    let _guard = common::zoned_ctx_utc();
    // Now is 2020-07-15T12:34:56.789Z.
    assert_eq!(parse("09:24"), "2020-07-15T09:24:00.000Z");
    assert_eq!(parse("09"), "2020-07-15T09:00:00.000Z");
    assert_eq!(parse("09:24:15.5"), "2020-07-15T09:24:15.500Z");
    assert_eq!(parse("09:24+02:00"), "2020-07-15T07:24:00.000Z");
    // Four digits are a year, six a year and a month: the date forms win.
    assert_eq!(parse("0924"), "0924-01-01T00:00:00.000Z");
    out_of_range("092415", 15, "month");
    // A leading T without a date is not ISO for Luxon.
    unparsable("T09:24");
    // "Today" is the day in the zone the text is read in.
    let opts = DateTimeOptions::new().zone("UTC+14");
    let dt = DateTime::from_iso_with("09:24", &opts).unwrap();
    assert_eq!(iso(&dt), "2020-07-16T09:24:00.000+14:00");
}

#[test]
fn hour_24_is_the_next_midnight() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(parse("2016-05-25T24:00"), "2016-05-26T00:00:00.000Z");
    assert_eq!(parse("2016-05-25T24:00:00"), "2016-05-26T00:00:00.000Z");
    assert_eq!(parse("2016-05-25T24"), "2016-05-26T00:00:00.000Z");
    assert_eq!(parse("2016-12-31T24:00:00.000"), "2017-01-01T00:00:00.000Z");
    assert_eq!(parse("24:00"), "2020-07-16T00:00:00.000Z");
    out_of_range("2016-05-25T24:00:01", 24, "hour");
    out_of_range("2016-05-25T24:01", 24, "hour");
    out_of_range("2016-05-25T24:00:00.001", 24, "hour");
    out_of_range("2016-05-25T25:00", 25, "hour");
    // Luxon loses the rollover in the years 0–99; xtime does not.
    assert_eq!(parse("0099-12-31T24:00"), "0100-01-01T00:00:00.000Z");
}

#[test]
fn leap_seconds_follow_the_policy() {
    let _guard = common::zoned_ctx_utc();
    out_of_range("2016-12-31T23:59:60", 60, "second");
    out_of_range("2016-12-31T23:59:60Z", 60, "second");
    out_of_range("2016-12-31T23:59:61Z", 61, "second");
    let clamp = DateTimeOptions::new().leap_seconds(LeapSecondPolicy::Clamp);
    assert_eq!(
        iso_r(DateTime::from_iso_with("2016-12-31T23:59:60Z", &clamp)),
        "2016-12-31T23:59:59.000Z"
    );
    assert_eq!(
        iso_r(DateTime::from_iso_with("2016-12-31T23:59:60.750Z", &clamp)),
        "2016-12-31T23:59:59.750Z"
    );
    // Only :60 is a leap second.
    assert_eq!(
        iso_r(DateTime::from_iso_with("2016-12-31T23:59:61Z", &clamp)),
        "ERR unit out of range"
    );
}

#[test]
fn field_ranges() {
    let _guard = common::zoned_ctx_utc();
    out_of_range("2016-02-30", 30, "day");
    out_of_range("2016-13-01", 13, "month");
    out_of_range("2016-00-10", 0, "month");
    out_of_range("2016-01-00", 0, "day");
    out_of_range("2016-05-25T09:60", 60, "minute");
    assert_eq!(parse("2016-02-29"), "2016-02-29T00:00:00.000Z");
    out_of_range("2015-02-29", 29, "day");
}

#[test]
fn offsets() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(
        parse("2016-05-25T09:24:15+0530"),
        "2016-05-25T03:54:15.000Z"
    );
    assert_eq!(
        parse("2016-05-25T09:24:15+05:30"),
        "2016-05-25T03:54:15.000Z"
    );
    assert_eq!(parse("2016-05-25T09:24:15-05"), "2016-05-25T14:24:15.000Z");
    assert_eq!(parse("2016-05-25T09:24:15Z"), "2016-05-25T09:24:15.000Z");
    assert_eq!(parse("2016-05-25T09Z"), "2016-05-25T09:00:00.000Z");
    assert_eq!(
        parse("2016-05-25T09:24:15-00:00"),
        "2016-05-25T09:24:15.000Z"
    );
    // The minutes take the sign of the hours, also for -00.
    assert_eq!(
        parse("2016-05-25T09:24:15-00:30"),
        "2016-05-25T09:54:15.000Z"
    );
    unparsable("2016-05-25T09:24:15+5");
    unparsable("2016-05-25T09:24:15+05:3");
    unparsable("2016-05-25T09:24:15 Z");
    unparsable("2016-05-25T09:24:15ZZ");
    unparsable("2016-05-25+05:30");

    let dt = DateTime::from_iso_with("2016-05-25T09:24:15+05:30", &keep()).unwrap();
    assert_eq!(iso(&dt), "2016-05-25T09:24:15.000+05:30");
    assert_eq!(dt.zone_name(), "UTC+5:30");
    let dt = DateTime::from_iso_with("2016-05-25T09:24:15Z", &keep()).unwrap();
    assert_eq!(dt.zone_name(), "UTC");
    assert!(dt.zone().as_fixed().is_some());

    // Minutes above 59 are not an offset (Luxon reads +05:99 as +06:39).
    for bad in ["+99:60", "+05:99", "-0560", "+00:60", "+05:60[+05:60]"] {
        let err = DateTime::from_iso(&format!("2016-05-25T09:24:15{bad}")).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Unparsable, "{bad}");
    }
    assert!(DateTime::from_iso("2016-05-25T09:24:15+99:59").is_ok());
}

#[test]
fn bracketed_zones() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    assert_eq!(
        parse("2016-05-25T09:24:15[Europe/Paris]"),
        "2016-05-25T07:24:15.000Z"
    );
    // An offset beside the zone must be one the zone has at that time.
    assert_eq!(
        parse("2016-05-25T09:24:15+02:00[Europe/Paris]"),
        "2016-05-25T07:24:15.000Z"
    );
    let wrong = "2016-05-25T09:24:15+05:30[Europe/Paris]";
    assert_eq!(parse(wrong), "ERR offset mismatch");
    // Luxon's reading (quirk 23: the zone wins, the offset is ignored) is
    // available with `strict_offset(false)`, and follows from
    // `Disambiguation::LuxonCompat`.
    for lenient in [
        keep().strict_offset(false),
        keep().disambiguation(xtime::Disambiguation::LuxonCompat),
    ] {
        let dt = DateTime::from_iso_with(wrong, &lenient).unwrap();
        assert_eq!(iso(&dt), "2016-05-25T09:24:15.000+02:00");
    }
    let both = keep()
        .disambiguation(xtime::Disambiguation::LuxonCompat)
        .strict_offset(true);
    assert!(DateTime::from_iso_with(wrong, &both).is_err());
    let dt = DateTime::from_iso_with("2016-05-25T09:24:15[europe/paris]", &keep()).unwrap();
    assert_eq!(dt.zone_name(), "Europe/Paris");
    let dt = DateTime::from_iso_with("09:24[Etc/GMT+5]", &keep()).unwrap();
    assert_eq!(iso(&dt), "2020-07-15T09:24:00.000-05:00");
    let dt = DateTime::from_iso_with(
        "2016-05-25T09:24:15[America/Argentina/Buenos_Aires]",
        &keep(),
    )
    .unwrap();
    assert_eq!(dt.offset(), -180);
    // Names are looked up without regard to case and reported canonically.
    let dt = DateTime::from_iso_with("2016-05-25T09:24:15[europe/paris]", &keep()).unwrap();
    assert_eq!(dt.zone_name(), "Europe/Paris");

    assert_invalid(
        DateTime::from_iso("2016-05-25T09:24:15[Fantasia/Castle]"),
        "unsupported zone",
        Some("the zone \"Fantasia/Castle\" is not supported"),
    );
    // Luxon's grammar lets a colon through; the zone database does not.
    assert_invalid(
        DateTime::from_iso("2016-05-25T09:24:15[America:/New_York]"),
        "unsupported zone",
        Some("the zone \"America:/New_York\" is not supported"),
    );
    unparsable("2016-05-25T09:24:15[]");
    unparsable("2016-05-25T09:24:15[Europe/Paris");
    unparsable("2016-05-25T09:24:15[Europe/Paris]x");
    unparsable("2016-05-25T09:24:15[a/b/c/d]");
    unparsable("2016-05-25T09:24:15[../../etc/passwd]");
    unparsable("2016-05-25T09:24:15[/etc/passwd]");
    unparsable("2016-05-25[Europe/Paris]");
}

#[test]
fn bracketed_utc_needs_no_database() {
    let _guard = common::zoned_ctx_utc();
    let dt = DateTime::from_iso_with("2016-05-25T09:24:15[UTC]", &keep()).unwrap();
    assert_eq!(dt.to_millis(), 1_464_168_255_000);
    assert_eq!(dt.zone_name(), "UTC");
}

#[test]
fn bracketed_offsets_are_an_extension() {
    let _guard = common::zoned_ctx_utc();
    // RFC 9557 form, as `to_iso` writes it for fixed zones that have no
    // IANA name. Luxon rejects these.
    let dt = DateTime::from_iso_with("2016-05-25T09:24:15+05:30[+05:30]", &keep()).unwrap();
    assert_eq!(iso(&dt), "2016-05-25T09:24:15.000+05:30");
    assert_eq!(dt.zone_name(), "UTC+5:30");
    let dt = DateTime::from_iso_with("2016-05-25T09:24:15[-03:00]", &keep()).unwrap();
    assert_eq!(iso(&dt), "2016-05-25T09:24:15.000-03:00");
    unparsable("2016-05-25T09:24:15[+0530]");
    unparsable("2016-05-25T09:24:15[+05]");
    unparsable("2016-05-25T09:24:15[+05:30");
}

#[test]
fn offset_and_zone_follow_rfc_9557_by_default() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    // C2 of the security review: the three reproducers.
    // 1. A valid string whose offset picks the second 01:30 of the night.
    let second = DateTime::from_iso_with("2016-11-06T01:30:00-05:00[America/New_York]", &keep());
    assert_eq!(iso(&second.unwrap()), "2016-11-06T01:30:00.000-05:00");
    let first = DateTime::from_iso_with("2016-11-06T01:30:00-04:00[America/New_York]", &keep());
    assert_eq!(iso(&first.unwrap()), "2016-11-06T01:30:00.000-04:00");
    // 2. `Z` is the UTC instant, expressed in the zone.
    let zulu = DateTime::from_iso_with("2016-11-06T01:30:00Z[America/New_York]", &keep()).unwrap();
    assert_eq!(iso(&zulu), "2016-11-05T21:30:00.000-04:00");
    assert_eq!(zulu.zone_name(), "America/New_York");
    assert_eq!(
        zulu.to_millis(),
        DateTime::from_iso("2016-11-06T01:30:00Z")
            .unwrap()
            .to_millis()
    );
    assert_eq!(
        parse("2016-11-06T01:30:00z[America/New_York]"),
        "2016-11-06T01:30:00.000Z"
    );
    // 3. Contradicting information is refused, not silently resolved.
    for bad in [
        "2016-05-25T09:24+05:00[Europe/Paris]",
        "2016-11-06T01:30:00-06:00[America/New_York]",
        "2016-05-25T09:24:15+00:00[Europe/Paris]",
        "2016-05-25T09:24:15+02:00[+03:00]",
        // A wall time the zone skips has no offset that fits.
        "2016-03-13T02:30:00-05:00[America/New_York]",
        "2016-03-13T02:30:00-04:00[America/New_York]",
    ] {
        let err = DateTime::from_iso_with(bad, &keep()).unwrap_err();
        assert_eq!(err.reason(), "offset mismatch", "{bad}");
        assert!(DateTime::from_iso(bad).is_err(), "{bad}");
    }
    assert_eq!(
        parse("2016-05-25T09:24:15+03:00[+03:00]"),
        "2016-05-25T06:24:15.000Z"
    );
    // The lenient reading of the same strings is Luxon's.
    let lenient = keep().strict_offset(false);
    let dt = DateTime::from_iso_with("2016-11-06T01:30:00Z[America/New_York]", &lenient).unwrap();
    assert_eq!(iso(&dt), "2016-11-06T01:30:00.000-04:00");
    let dt = DateTime::from_iso_with("2016-05-25T09:24+05:00[Europe/Paris]", &lenient).unwrap();
    assert_eq!(iso(&dt), "2016-05-25T09:24:00.000+02:00");
}

#[test]
fn strict_offset_checks_the_offset_against_the_zone() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    let strict = keep().strict_offset(true);
    let ok = DateTime::from_iso_with("2016-05-25T09:24:15+02:00[Europe/Paris]", &strict).unwrap();
    assert_eq!(iso(&ok), "2016-05-25T09:24:15.000+02:00");
    let err =
        DateTime::from_iso_with("2016-05-25T09:24:15+05:30[Europe/Paris]", &strict).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Custom);
    assert_eq!(err.reason(), "offset mismatch");
    assert_eq!(
        err.explanation().as_deref(),
        Some("the offset of the input does not match the zone \"Europe/Paris\" at that time")
    );
    // In an overlap the offset picks the instant.
    let first =
        DateTime::from_iso_with("2016-11-06T01:30:00-04:00[America/New_York]", &strict).unwrap();
    let second =
        DateTime::from_iso_with("2016-11-06T01:30:00-05:00[America/New_York]", &strict).unwrap();
    assert_eq!(second.to_millis() - first.to_millis(), 3_600_000);
    assert_eq!((first.offset(), second.offset()), (-240, -300));
    // Without an offset, or without a bracket, there is nothing to check.
    assert!(DateTime::from_iso_with("2016-05-25T09:24:15[Europe/Paris]", &strict).is_ok());
    assert!(DateTime::from_iso_with("2016-05-25T09:24:15+05:30", &strict).is_ok());
    // A bracketed offset is checked the same way.
    assert!(DateTime::from_iso_with("2016-05-25T09:24:15+05:30[+05:30]", &strict).is_ok());
    assert!(DateTime::from_iso_with("2016-05-25T09:24:15+05:00[+05:30]", &strict).is_err());
}

#[test]
fn zone_handling_of_the_luxon_docs() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    // The default zone is America/New_York.
    let dt = DateTime::from_iso("2017-05-15T09:10:23-09:00").unwrap();
    assert_eq!(iso(&dt), "2017-05-15T14:10:23.000-04:00");
    assert_eq!(dt.zone_name(), "America/New_York");
    let paris = DateTimeOptions::new().zone("Europe/Paris");
    let dt = DateTime::from_iso_with("2017-05-15T09:10:23-09:00", &paris).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T20:10:23.000+02:00");
    let dt = DateTime::from_iso_with("2017-05-15T09:10:23-09:00", &keep()).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:10:23.000-09:00");
    assert_eq!(dt.zone_name(), "UTC-9");
    // Without an offset the text is wall time in the target zone.
    let dt = DateTime::from_iso("2017-05-15T09:10:23").unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:10:23.000-04:00");
    let dt = DateTime::from_iso_with("2017-05-15T09:10:23", &paris).unwrap();
    assert_eq!(iso(&dt), "2017-05-15T09:10:23.000+02:00");
    // `set_zone` without a zone in the text keeps the target zone.
    let dt = DateTime::from_iso_with("2017-05-15T09:10:23", &keep()).unwrap();
    assert_eq!(dt.zone_name(), "America/New_York");
    // A date alone is midnight in the target zone.
    let dt = DateTime::from_iso("2017-05-15").unwrap();
    assert_eq!(iso(&dt), "2017-05-15T00:00:00.000-04:00");
}

#[test]
fn gaps_and_overlaps() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    // Spring forward: 02:30 does not exist and moves forward.
    let dt = DateTime::from_iso("2017-03-12T02:30:00").unwrap();
    assert_eq!(iso(&dt), "2017-03-12T03:30:00.000-04:00");
    assert!(dt.was_hole());
    // Fall back: 01:30 occurs twice; the earlier instant by default.
    let dt = DateTime::from_iso("2017-11-05T01:30:00").unwrap();
    assert_eq!(iso(&dt), "2017-11-05T01:30:00.000-04:00");
    let later = DateTimeOptions::new().disambiguation(Disambiguation::Later);
    let dt = DateTime::from_iso_with("2017-11-05T01:30:00", &later).unwrap();
    assert_eq!(iso(&dt), "2017-11-05T01:30:00.000-05:00");
    let reject = DateTimeOptions::new().disambiguation(Disambiguation::Reject);
    assert_eq!(
        DateTime::from_iso_with("2017-11-05T01:30:00", &reject)
            .unwrap_err()
            .kind(),
        ErrorKind::AmbiguousTime
    );
    assert_eq!(
        DateTime::from_iso_with("2017-03-12T02:30:00", &reject)
            .unwrap_err()
            .kind(),
        ErrorKind::NonexistentTime
    );
    // An explicit offset is never ambiguous.
    let dt = DateTime::from_iso("2017-11-05T01:30:00-05:00").unwrap();
    assert_eq!(iso(&dt), "2017-11-05T01:30:00.000-05:00");
}

#[test]
fn options_are_applied() {
    let _guard = common::zoned_ctx_utc();
    let opts = DateTimeOptions::new().zone("UTC+3").locale("fr");
    let dt = DateTime::from_iso_with("2016-05-25T09:24:15Z", &opts).unwrap();
    assert_eq!(iso(&dt), "2016-05-25T12:24:15.000+03:00");
    assert_eq!(dt.locale(), "fr");
    // A zone that cannot be resolved is reported by the call.
    let bad = DateTimeOptions::new().zone("Fantasia/Castle");
    assert_eq!(
        DateTime::from_iso_with("2016-05-25T09:24:15Z", &bad)
            .unwrap_err()
            .kind(),
        ErrorKind::UnsupportedZone
    );
    assert_eq!(
        DateTime::from_iso_with("2016-05-25T09:24:15", &bad)
            .unwrap_err()
            .kind(),
        ErrorKind::UnsupportedZone
    );
    let zone = TimeZone::fixed(-150).unwrap();
    let dt = DateTime::from_iso_with("2016-05-25", &DateTimeOptions::new().zone(zone)).unwrap();
    assert_eq!(iso(&dt), "2016-05-25T00:00:00.000-02:30");
}

#[test]
fn garbage_is_unparsable() {
    let _guard = common::zoned_ctx_utc();
    for text in [
        "",
        " ",
        "x",
        "2016-05-25x",
        " 2016-05-25",
        "2016-05-25 ",
        "2016-05-25T09:24:15\n",
        "１９８２",
        "٢٠١٦-٠٥-٢٥",
        "2016-05-25T09:24:15+05:30[Europe/Paris][x]",
        "2016/05/25",
        "25-05-2016",
        "W21",
        "--05-25",
    ] {
        assert_eq!(parse(text), "ERR unparsable", "{text:?}");
    }
}

#[test]
fn errors_echo_the_input_safely() {
    let _guard = common::zoned_ctx_utc();
    // Control characters are escaped, long input is cut at 120 characters.
    let err = DateTime::from_iso("2016\n\u{1b}[31m").unwrap_err();
    let text = err.explanation().unwrap();
    assert!(!text.contains('\n') && !text.contains('\u{1b}'), "{text:?}");
    let long = "9".repeat(500);
    let err = DateTime::from_iso(&long).unwrap_err();
    assert_eq!(err.reason(), "unparsable");
    assert!(err.explanation().unwrap().chars().count() < 200);
}

#[test]
fn the_length_cap_comes_first() {
    let _guard = common::zoned_ctx_utc();
    let at_cap = format!("2016-05-25T09:24:15.{}", "1".repeat(1024 - 20));
    assert_eq!(at_cap.len(), 1024);
    assert_eq!(parse(&at_cap), "ERR unparsable");
    let over = format!("{at_cap}1");
    let err = DateTime::from_iso(&over).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InputTooLong);
    assert_eq!(err.reason(), "input too long");
    assert_eq!(
        err.explanation().as_deref(),
        Some("the input is 1025 bytes long, the limit is 1024 bytes")
    );
    let huge = "2".repeat(5_000_000);
    assert_eq!(
        DateTime::from_iso(&huge).unwrap_err().kind(),
        ErrorKind::InputTooLong
    );
}

#[test]
fn from_str_is_from_iso() {
    let _guard = common::zoned_ctx_utc();
    let dt: DateTime = "2016-05-25T09:24:15.123+05:30".parse().unwrap();
    assert_eq!(iso(&dt), "2016-05-25T03:54:15.123Z");
    let err = "nope".parse::<DateTime>().unwrap_err();
    assert_eq!(
        err.explanation().as_deref(),
        Some("the input \"nope\" can't be parsed as ISO 8601")
    );
}
