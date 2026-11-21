// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Creation: the rules of R§3.4, the validity catalogue of R§7.1 and the
//! limits of the representable range. Expected values are real Luxon
//! output with "now" pinned to 2020-07-15T12:34:56.789Z in UTC.
//!
//! "Luxon" is the project's reference: the `master` branch of
//! `moment/luxon` at commit f427515, which is later than the published
//! 3.7.2 release (it still calls itself 3.7.2) and is not released. See
//! `docs/plan/deviations.md`, "Luxon reference version".

#[macro_use]
mod common;
mod datetime_support;

use common::{assert_err_kind, assert_invalid};
use datetime_support::*;
use std::time::{Duration as StdDuration, SystemTime, UNIX_EPOCH};
use xtime::{
    DateObject, DateTime, DateTimeOptions, ErrorKind, LeapSecondPolicy, LocaleOptions,
    NumberingSystem, WeekSettings,
};

fn fo(o: DateObject) -> String {
    iso_r(DateTime::from_object(o))
}

#[test]
fn defaults_come_from_now() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(fo(obj()), "2020-07-15T12:34:56.789Z");
    assert_eq!(fo(obj().hour(10)), "2020-07-15T10:00:00.000Z");
    assert_eq!(fo(obj().day(3)), "2020-07-03T00:00:00.000Z");
    assert_eq!(fo(obj().month(2)), "2020-02-01T00:00:00.000Z");
    assert_eq!(
        fo(obj().minute(5).millisecond(1)),
        "2020-07-15T12:05:00.001Z"
    );
    assert_eq!(fo(obj().weekday(1)), "2020-07-13T00:00:00.000Z");
    assert_eq!(fo(obj().week_number(5)), "2020-01-27T00:00:00.000Z");
    assert_eq!(fo(obj().ordinal(5)), "2020-01-05T00:00:00.000Z");
    // R§7.1 row 27: the ordinal is ignored next to a lone weekday.
    assert_eq!(fo(obj().ordinal(5).weekday(3)), "2020-07-15T00:00:00.000Z");
    assert_eq!(fo(obj().year(2017)), "2017-01-01T00:00:00.000Z");
    assert_eq!(fo(obj().year(2017).hour(24)), "2017-01-02T00:00:00.000Z");
    assert_eq!(iso(&DateTime::now()), "2020-07-15T12:34:56.789Z");
    assert_eq!(iso(&DateTime::utc_now()), "2020-07-15T12:34:56.789Z");
}

#[test]
fn week_and_ordinal_forms() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(
        fo(obj().week_year(2016).week_number(2).weekday(3)),
        "2016-01-13T00:00:00.000Z"
    );
    assert_eq!(
        fo(obj().week_year(2009).week_number(53).weekday(7)),
        "2010-01-03T00:00:00.000Z"
    );
    assert_eq!(
        fo(obj().week_year(2020).week_number(53).weekday(4)),
        "2020-12-31T00:00:00.000Z"
    );
    assert_eq!(
        fo(obj().week_year(2009).week_number(1).weekday(1)),
        "2008-12-29T00:00:00.000Z"
    );
    assert_eq!(
        fo(obj().year(2016).ordinal(200)),
        "2016-07-18T00:00:00.000Z"
    );
    assert_eq!(
        fo(obj().year(2000).ordinal(366)),
        "2000-12-31T00:00:00.000Z"
    );
    assert_eq!(
        fo(obj().year(2005).ordinal(234)),
        "2005-08-22T00:00:00.000Z"
    );
    assert_eq!(
        fo(obj().year(2017).ordinal(5).weekday(4)),
        "2017-01-05T00:00:00.000Z"
    );
    assert_invalid(
        DateTime::from_object(obj().year(2017).ordinal(5).weekday(3)),
        "mismatched weekday",
        Some("you can't specify both a weekday of 3 and a date of 2017-01-05T00:00:00.000Z"),
    );
    assert_invalid(
        DateTime::from_object(obj().week_year(2017).week_number(53)),
        "unit out of range",
        Some("you specified 53 (of type number) as a week, which is invalid"),
    );
    assert_invalid(
        DateTime::from_object(obj().weekday(8)),
        "unit out of range",
        Some("you specified 8 (of type number) as a weekday, which is invalid"),
    );
    assert_invalid(
        DateTime::from_object(obj().year(2017).ordinal(366)),
        "unit out of range",
        Some("you specified 366 (of type number) as a ordinal, which is invalid"),
    );
    // Luxon tests truthiness, so zero week fields count as absent there.
    // In xtime a field that is given counts: weekday 0 and week number 0
    // are out of range, and week year 0 is the week year 0.
    assert_invalid(
        DateTime::from_object(obj().weekday(0)),
        "unit out of range",
        Some("you specified 0 (of type number) as a weekday, which is invalid"),
    );
    assert_invalid(
        DateTime::from_object(obj().week_number(0)),
        "unit out of range",
        Some("you specified 0 (of type number) as a week, which is invalid"),
    );
    assert_invalid(
        DateTime::from_object(DateObject::ymd(2017, 5, 25).weekday(0)),
        "unit out of range",
        Some("you specified 0 (of type number) as a weekday, which is invalid"),
    );
    assert_eq!(fo(obj().week_year(0)), "0000-01-03T00:00:00.000Z");
    assert_invalid(
        DateTime::from_object(obj().week_number(0).weekday(3)),
        "unit out of range",
        Some("you specified 0 (of type number) as a week, which is invalid"),
    );
}

#[test]
fn locale_week_forms() {
    let _guard = common::zoned_ctx_utc();
    let us = DateTimeOptions::new().locale("en-US");
    let with = |o: DateObject| iso_r(DateTime::from_object_with(o, &us));
    assert_eq!(
        with(
            obj()
                .local_week_year(2022)
                .local_week_number(1)
                .local_weekday(1)
        ),
        "2021-12-26T00:00:00.000Z"
    );
    assert_eq!(with(obj().local_weekday(1)), "2020-07-12T00:00:00.000Z");
    // Explicit week settings win over the locale: Saturday first.
    let saturday = DateTimeOptions::new().week_settings(WeekSettings::new(6, 1, &[5, 6]).unwrap());
    assert_eq!(
        iso_r(DateTime::from_object_with(
            obj().local_weekday(1),
            &saturday
        )),
        "2020-07-11T00:00:00.000Z"
    );
    // A locale weekday next to a date validates against the locale weekday
    // (Luxon always reports a mismatch here; xtime compares like with like).
    assert_eq!(
        with(DateObject::ymd(2017, 5, 25).local_weekday(5)),
        "2017-05-25T00:00:00.000Z"
    );
    assert_invalid(
        DateTime::from_object_with(DateObject::ymd(2017, 5, 25).local_weekday(4), &us),
        "mismatched weekday",
        Some("you can't specify both a weekday of 4 and a date of 2017-05-25T00:00:00.000Z"),
    );
}

#[test]
fn conflicting_specifications() {
    let _guard = common::zoned_ctx_utc();
    let cases = [
        (
            obj().year(2017).week_number(3),
            "Can't mix weekYear/weekNumber units with year/month/day or ordinals",
        ),
        (
            obj().ordinal(3).week_year(2017),
            "Can't mix weekYear/weekNumber units with year/month/day or ordinals",
        ),
        (
            obj().month(2).ordinal(3),
            "Can't mix ordinal dates with month/day",
        ),
        (
            obj().day(2).ordinal(3),
            "Can't mix ordinal dates with month/day",
        ),
        (
            obj().local_weekday(2).week_number(3),
            "Cannot mix locale-based week fields with ISO-based week fields",
        ),
        (
            obj().local_week_year(2020).weekday(3),
            "Cannot mix locale-based week fields with ISO-based week fields",
        ),
    ];
    let base = DateTime::utc_ymd(2017, 5, 25).unwrap();
    for (o, message) in cases {
        let e = assert_err_kind(
            DateTime::from_object(o),
            ErrorKind::ConflictingSpecification,
        );
        assert_eq!(e.reason(), message);
        assert_eq!(e.explanation(), None);
        let e = assert_err_kind(base.set(o), ErrorKind::ConflictingSpecification);
        assert_eq!(e.reason(), message);
    }
}

#[test]
fn validity_catalogue() {
    let _guard = common::zoned_ctx_utc();
    // R§7.1 rows 1 to 4.
    assert_invalid(
        DateTime::from_object(obj().month(6).day(400)),
        "unit out of range",
        Some("you specified 400 (of type number) as a day, which is invalid"),
    );
    assert_invalid(
        DateTime::local(2017, 2, 30, 0, 0, 0, 0),
        "unit out of range",
        Some("you specified 30 (of type number) as a day, which is invalid"),
    );
    assert_invalid(
        DateTime::utc(2017, 13, 1, 0, 0, 0, 0),
        "unit out of range",
        Some("you specified 13 (of type number) as a month, which is invalid"),
    );
    assert_invalid(
        DateTime::utc(2016, 12, 31, 23, 59, 60, 0),
        "unit out of range",
        Some("you specified 60 (of type number) as a second, which is invalid"),
    );
    // Row 5 (the exact reason is checked with real zone data in datetime_dst).
    assert!(
        DateTime::local_with(
            DateObject::ymd(2017, 1, 1),
            &DateTimeOptions::new().zone("bogus")
        )
        .is_err()
    );
    assert!(DateTime::from_object_with(obj(), &DateTimeOptions::new().zone("bogus")).is_err());
    assert!(DateTime::from_millis_with(0, &DateTimeOptions::new().zone("bogus")).is_err());
    // Time fields.
    assert_invalid(
        DateTime::from_object(obj().year(2017).hour(24).minute(1)),
        "unit out of range",
        Some("you specified 24 (of type number) as a hour, which is invalid"),
    );
    assert_invalid(
        DateTime::from_object(obj().year(2017).second(60)),
        "unit out of range",
        Some("you specified 60 (of type number) as a second, which is invalid"),
    );
    assert_invalid(
        DateTime::from_object(obj().year(2017).millisecond(1000)),
        "unit out of range",
        Some("you specified 1000 (of type number) as a millisecond, which is invalid"),
    );
    assert_invalid(
        DateTime::from_object(obj().year(2017).minute(-1)),
        "unit out of range",
        Some("you specified -1 (of type number) as a minute, which is invalid"),
    );
    // The leap-second extension.
    let clamp = DateTimeOptions::new().leap_seconds(LeapSecondPolicy::Clamp);
    assert_eq!(
        iso_r(DateTime::from_object_with(
            DateObject::ymd(2016, 12, 31).hms(23, 59, 60),
            &clamp
        )),
        "2016-12-31T23:59:59.000Z"
    );
    assert!(DateTime::from_object_with(obj().year(2016).second(61), &clamp).is_err());
    // Leap days.
    assert_eq!(fo(DateObject::ymd(2016, 2, 29)), "2016-02-29T00:00:00.000Z");
    assert_eq!(fo(DateObject::ymd(2000, 2, 29)), "2000-02-29T00:00:00.000Z");
    assert!(DateTime::utc_ymd(1900, 2, 29).is_err());
    assert!(DateTime::utc_ymd(2017, 2, 29).is_err());
    assert!(DateTime::utc_ymd(2017, 0, 1).is_err());
    assert!(DateTime::utc_ymd(2017, 1, 0).is_err());
    // Row 26: missing lower units take their minimum.
    assert_eq!(
        iso_r(DateTime::utc_with(
            obj().year(2017).day(5),
            &LocaleOptions::new()
        )),
        "2017-01-05T00:00:00.000Z"
    );
}

#[test]
fn local_and_utc() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(
        iso_r(DateTime::local(2017, 5, 25, 9, 10, 11, 12)),
        "2017-05-25T09:10:11.012Z"
    );
    assert_eq!(
        iso_r(DateTime::local_ymd(2017, 5, 25)),
        "2017-05-25T00:00:00.000Z"
    );
    let opts = DateTimeOptions::new()
        .zone("UTC-5")
        .locale("en-GB")
        .numbering_system(NumberingSystem::Arab);
    let dt = DateTime::local_with(DateObject::ymd(2017, 5, 25).hour(9), &opts).unwrap();
    assert_eq!(iso(&dt), "2017-05-25T09:00:00.000-05:00");
    assert_eq!(dt.zone_name(), "UTC-5");
    assert_eq!(dt.locale(), "en-GB");
    assert_eq!(dt.numbering_system(), Some(NumberingSystem::Arab));
    assert!(!dt.was_hole());
    // No fields: now.
    let now = DateTime::local_with(obj(), &opts).unwrap();
    assert_eq!(iso(&now), "2020-07-15T07:34:56.789-05:00");
    assert_eq!(
        iso_r(DateTime::utc_with(obj(), &LocaleOptions::new())),
        "2020-07-15T12:34:56.789Z"
    );
    // A missing year, and week or ordinal fields, are rejected.
    assert_err_kind(
        DateTime::local_with(obj().month(5), &opts),
        ErrorKind::InvalidArgument,
    );
    assert_err_kind(
        DateTime::local_with(obj().year(2017).ordinal(5), &opts),
        ErrorKind::InvalidArgument,
    );
    assert_err_kind(
        DateTime::utc_with(obj().year(2017).weekday(5), &LocaleOptions::new()),
        ErrorKind::InvalidArgument,
    );
    // Options carry over from from_object too.
    let dt = DateTime::from_object_with(DateObject::ymd(2017, 5, 25), &opts).unwrap();
    assert_eq!((dt.offset(), dt.locale()), (-300, "en-GB"));
}

#[test]
fn range_limits() {
    let _guard = common::zoned_ctx_utc();
    // R§7.1 rows 13 to 16.
    let max = DateTime::from_millis(MAX_TS).unwrap();
    let min = DateTime::from_millis(-MAX_TS).unwrap();
    assert_eq!(iso(&max), "+275760-09-13T00:00:00.000Z");
    assert_eq!(iso(&min), "-271821-04-20T00:00:00.000Z");
    assert_invalid(
        DateTime::from_millis(MAX_TS + 1),
        "Timestamp out of range",
        None,
    );
    assert_invalid(
        DateTime::from_millis(-MAX_TS - 1),
        "Timestamp out of range",
        None,
    );
    assert_err_kind(
        DateTime::from_millis(i64::MAX),
        ErrorKind::TimestampOutOfRange,
    );
    assert_err_kind(
        DateTime::from_millis(i64::MIN),
        ErrorKind::TimestampOutOfRange,
    );
    assert_invalid(max.plus(dur().days(1)), "invalid input", None);
    assert_invalid(max.plus(1i64), "invalid input", None);
    assert_invalid(min.minus(1i64), "invalid input", None);
    assert_invalid(DateTime::utc_ymd(275_760, 9, 14), "invalid input", None);
    assert_eq!(
        iso_r(DateTime::utc_ymd(275_760, 9, 13)),
        "+275760-09-13T00:00:00.000Z"
    );
    assert_invalid(
        DateTime::utc(275_760, 9, 13, 0, 0, 0, 1),
        "invalid input",
        None,
    );
    assert_eq!(
        iso_r(DateTime::utc_ymd(-271_821, 4, 20)),
        "-271821-04-20T00:00:00.000Z"
    );
    assert_invalid(DateTime::utc_ymd(-271_821, 4, 19), "invalid input", None);
    assert_invalid(
        DateTime::from_object(obj().year(300_000)),
        "invalid input",
        None,
    );
    assert_invalid(DateTime::utc_ymd(i32::MAX, 1, 1), "invalid input", None);
    assert_invalid(DateTime::utc_ymd(i32::MIN, 1, 1), "invalid input", None);
    // Years 0 and below, and years 0 to 99 (no 1900 remapping).
    assert_eq!(
        iso_r(DateTime::utc_ymd(0, 1, 1)),
        "0000-01-01T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(DateTime::utc_ymd(-1, 12, 31)),
        "-000001-12-31T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(DateTime::utc_ymd(0, 2, 29)),
        "0000-02-29T00:00:00.000Z"
    );
    assert_eq!(
        DateTime::utc_ymd(5, 6, 15).unwrap().to_millis(),
        -61_995_110_400_000
    );
    // A zone east of UTC shows local fields beyond the last instant (Luxon
    // calls this invalid; xtime keeps the value).
    let east = DateTime::from_millis_with(MAX_TS, &DateTimeOptions::new().zone("UTC+1")).unwrap();
    assert_eq!(iso(&east), "+275760-09-13T01:00:00.000+01:00");
    let west = DateTime::from_millis_with(-MAX_TS, &DateTimeOptions::new().zone("UTC-1")).unwrap();
    assert_eq!(iso(&west), "-271821-04-19T23:00:00.000-01:00");
    // … and the local time one step further does not resolve.
    assert_invalid(east.set(obj().millisecond(1)), "invalid input", None);
    assert_eq!(east.set(obj().minute(0)).unwrap(), east);
}

#[test]
fn extreme_field_values() {
    let _guard = common::zoned_ctx_utc();
    let extremes = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    let setters: [fn(DateObject, i64) -> DateObject; 14] = [
        DateObject::year,
        DateObject::month,
        DateObject::day,
        DateObject::ordinal,
        DateObject::week_year,
        DateObject::week_number,
        DateObject::weekday,
        DateObject::local_week_year,
        DateObject::local_week_number,
        DateObject::local_weekday,
        DateObject::hour,
        DateObject::minute,
        DateObject::second,
        DateObject::millisecond,
    ];
    let base = DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap();
    for first in setters {
        for second in setters {
            for a in extremes {
                for b in [i64::MIN, 0, i64::MAX] {
                    let o = second(first(obj(), a), b);
                    for r in [
                        DateTime::from_object(o),
                        DateTime::utc_with(o, &LocaleOptions::new()),
                        base.set(o),
                        base.set_checked(o),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        assert!(r.to_millis().abs() <= MAX_TS, "{o:?}");
                    }
                }
            }
        }
    }
    assert_invalid(
        DateTime::from_object(obj().year(i64::MAX)),
        "invalid input",
        None,
    );
    assert_err_kind(
        DateTime::from_object(obj().day(i64::MIN)),
        ErrorKind::UnitOutOfRange,
    );
    assert_invalid(
        DateTime::from_object(obj().week_year(i64::MAX).week_number(1)),
        "invalid input",
        None,
    );
}

#[test]
fn seconds_and_system_time() {
    let _guard = common::zoned_ctx_utc();
    // R§7.1 row 18.
    assert_eq!(
        iso_r(DateTime::from_seconds(1.5)),
        "1970-01-01T00:00:01.500Z"
    );
    assert_eq!(DateTime::from_seconds(-0.0015).unwrap().to_millis(), -1);
    assert_eq!(DateTime::from_seconds(0.0019999).unwrap().to_millis(), 1);
    assert_eq!(DateTime::from_seconds(-0.0).unwrap().to_millis(), 0);
    assert_eq!(
        DateTime::from_seconds(f64::MIN_POSITIVE)
            .unwrap()
            .to_millis(),
        0
    );
    assert_eq!(DateTime::from_seconds(8.64e12).unwrap().to_millis(), MAX_TS);
    for bad in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1e308,
        -1e308,
        8.64e12 + 1.0,
        1e20,
    ] {
        assert_invalid(DateTime::from_seconds(bad), "invalid input", None);
    }
    let dt = DateTime::from_millis(-1500).unwrap();
    assert_eq!(dt.to_seconds(), -1.5);
    assert_eq!(dt.to_unix_integer(), -2);
    assert_eq!(dt.to_millis(), -1500);

    for ms in [0u64, 1, 1500, 1_594_816_496_789] {
        let after = UNIX_EPOCH + StdDuration::from_millis(ms);
        let dt = DateTime::from_system_time(after).unwrap();
        assert_eq!(dt.to_millis(), i64::try_from(ms).unwrap());
        assert_eq!(dt.to_system_time().unwrap(), after);
        assert_eq!(SystemTime::try_from(&dt).unwrap(), after);
        assert_eq!(DateTime::try_from(after).unwrap(), dt);
        let before = UNIX_EPOCH - StdDuration::from_millis(ms);
        let dt = DateTime::from_system_time(before).unwrap();
        assert_eq!(dt.to_millis(), -i64::try_from(ms).unwrap());
        assert_eq!(dt.to_system_time().unwrap(), before);
    }
    // Sub-millisecond parts are dropped.
    let t = UNIX_EPOCH + StdDuration::from_nanos(1_999_999);
    assert_eq!(DateTime::from_system_time(t).unwrap().to_millis(), 1);
    // Beyond the range.
    if let Some(far) = UNIX_EPOCH.checked_add(StdDuration::from_secs(9_000_000_000_000)) {
        assert_invalid(DateTime::from_system_time(far), "invalid input", None);
    }
    // The limits may or may not fit the platform's SystemTime; no panic.
    let _ = DateTime::from_millis(MAX_TS).unwrap().to_system_time();
    let _ = DateTime::from_millis(-MAX_TS).unwrap().to_system_time();
}
