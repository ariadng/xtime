// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Getters, week data, `set`, `plus`/`minus`, `start_of`/`end_of`, zone
//! changes and the std traits, in UTC and fixed zones. Expected values are
//! real Luxon output (R§3.5 to R§3.7, R§3.10, R§7.3).
//!
//! "Luxon" is the project's reference: the `master` branch of
//! `moment/luxon` at commit f427515, which is later than the published
//! 3.7.2 release (it still calls itself 3.7.2) and is not released. See
//! `docs/plan/deviations.md`, "Luxon reference version".

#[macro_use]
mod common;
mod datetime_support;

use common::{Rng, assert_err_kind, assert_invalid, iters};
use datetime_support::*;
use std::collections::HashSet;
use xtime::{
    Calendar, DateField, DateObject, DateTime, DateTimeOptions, Duration, ErrorKind, LocaleOptions,
    NumberingSystem, StartOfOptions, TimeZone, Unit, WeekSettings,
};

const LOCALE_WEEKS: StartOfOptions = StartOfOptions {
    use_locale_weeks: true,
};

fn utc(y: i32, mo: u8, d: u8) -> DateTime {
    DateTime::utc_ymd(y, mo, d).unwrap()
}

fn base() -> DateTime {
    DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap()
}

#[test]
fn getters() {
    let _guard = common::zoned_ctx_utc();
    let dt = base();
    assert_eq!(
        (dt.year(), dt.quarter(), dt.month(), dt.day()),
        (2017, 2, 5, 25)
    );
    assert_eq!(
        (dt.hour(), dt.minute(), dt.second(), dt.millisecond()),
        (9, 10, 11, 12)
    );
    assert_eq!(
        (dt.week_year(), dt.week_number(), dt.weekday(), dt.ordinal()),
        (2017, 21, 4, 145)
    );
    assert_eq!(dt.get(DateField::Year), 2017);
    assert_eq!(dt.get(DateField::Quarter), 2);
    assert_eq!(dt.get(DateField::Month), 5);
    assert_eq!(dt.get(DateField::Day), 25);
    assert_eq!(dt.get(DateField::Hour), 9);
    assert_eq!(dt.get(DateField::Minute), 10);
    assert_eq!(dt.get(DateField::Second), 11);
    assert_eq!(dt.get(DateField::Millisecond), 12);
    assert_eq!(dt.get(DateField::Weekday), 4);
    assert_eq!(dt.get(DateField::WeekNumber), 21);
    assert_eq!(dt.get(DateField::WeekYear), 2017);
    assert_eq!(dt.get(DateField::Ordinal), 145);
    assert_eq!(dt.get(DateField::LocalWeekday), 5);
    assert_eq!(dt.get(DateField::LocalWeekNumber), 21);
    assert_eq!(dt.get(DateField::LocalWeekYear), 2017);
    assert_eq!(
        (dt.month_short(), dt.month_long()),
        ("May".to_string(), "May".to_string())
    );
    assert_eq!(
        (dt.weekday_short(), dt.weekday_long()),
        ("Thu".to_string(), "Thursday".to_string())
    );
    assert_eq!(dt.locale(), "en-US");
    assert_eq!(dt.numbering_system(), None);
    assert_eq!(dt.output_calendar(), None);
    assert_eq!(*dt.zone(), TimeZone::UTC);
    assert_eq!(dt.zone_name(), "UTC");
    assert_eq!((dt.offset(), dt.offset_seconds()), (0, 0));
    assert_eq!(dt.offset_name_short().as_deref(), Some("UTC"));
    assert_eq!(dt.offset_name_long().as_deref(), Some("UTC"));
    assert!(dt.is_offset_fixed() && !dt.is_in_dst() && !dt.was_hole());
    assert_eq!(dt.get_possible_offsets().len(), 1);
    assert!(!dt.is_in_leap_year() && !dt.is_weekend());
    assert_eq!((dt.days_in_month(), dt.days_in_year()), (31, 365));
    assert_eq!(dt.to_millis(), 1_495_703_411_012);
    assert_eq!(dt.to_seconds(), 1_495_703_411.012);
    assert_eq!(dt.to_unix_integer(), 1_495_703_411);
    assert_eq!(
        dt.to_object(),
        DateObject::ymd(2017, 5, 25).hms(9, 10, 11).millisecond(12)
    );
    let r = dt.resolved_locale_options();
    assert_eq!(
        (r.locale.as_str(), r.numbering_system, r.output_calendar),
        ("en-US", NumberingSystem::Latn, Calendar::Gregory)
    );
    // Quarters and month lengths through a leap year.
    let quarters: Vec<u8> = (1..=12).map(|mo| utc(2016, mo, 1).quarter()).collect();
    assert_eq!(quarters, [1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4]);
    let lengths: Vec<u8> = (1..=12)
        .map(|mo| utc(2016, mo, 1).days_in_month())
        .collect();
    assert_eq!(lengths, [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
    assert_eq!(utc(2016, 12, 31).ordinal(), 366);
    assert_eq!(utc(2016, 1, 1).days_in_year(), 366);
    assert!(utc(2000, 1, 1).is_in_leap_year() && !utc(1900, 1, 1).is_in_leap_year());
    assert!(utc(0, 1, 1).is_in_leap_year() && utc(-4, 1, 1).is_in_leap_year());
    // A fixed zone.
    let fixed = dt.to_utc_offset(-570).unwrap();
    assert_eq!(fixed.zone_name(), "UTC-9:30");
    assert_eq!((fixed.offset(), fixed.offset_seconds()), (-570, -34_200));
    assert_eq!(iso(&fixed), "2017-05-24T23:40:11.012-09:30");
    assert!(fixed.is_offset_fixed());
}

#[test]
fn iso_weeks() {
    let _guard = common::zoned_ctx_utc();
    // R§3.10.
    let rows = [
        ((2005, 1, 1), (2004, 53, 6)),
        ((2005, 1, 2), (2004, 53, 7)),
        ((2007, 1, 1), (2007, 1, 1)),
        ((2007, 12, 31), (2008, 1, 1)),
        ((2008, 12, 29), (2009, 1, 1)),
        ((2009, 12, 31), (2009, 53, 4)),
        ((2010, 1, 3), (2009, 53, 7)),
        ((2010, 1, 4), (2010, 1, 1)),
        ((2014, 12, 31), (2015, 1, 3)),
        ((2020, 12, 31), (2020, 53, 4)),
        ((2021, 1, 3), (2020, 53, 7)),
    ];
    for ((y, mo, d), expected) in rows {
        let dt = utc(y, mo, d);
        assert_eq!(
            (dt.week_year(), dt.week_number(), dt.weekday()),
            expected,
            "{y}-{mo}-{d}"
        );
        // And back.
        let back = DateTime::from_object(
            DateObject::new()
                .week_year(i64::from(expected.0))
                .week_number(i64::from(expected.1))
                .weekday(i64::from(expected.2)),
        )
        .unwrap();
        assert_eq!(back, dt);
    }
    for (year, weeks) in [(2004, 53), (2013, 52), (2009, 53), (2015, 53), (2020, 53)] {
        assert_eq!(utc(year, 6, 1).weeks_in_week_year(), weeks, "{year}");
    }
    assert!(utc(2005, 1, 1).is_weekend());
}

#[test]
fn locale_weeks() {
    let _guard = common::zoned_ctx_utc();
    let lw = |dt: &DateTime| {
        (
            dt.local_week_year(),
            dt.local_week_number(),
            dt.local_weekday(),
        )
    };
    // en-US: Sunday first, one minimal day.
    assert_eq!(lw(&utc(2022, 1, 1)), (2022, 1, 7));
    assert_eq!(lw(&utc(2005, 1, 2)), (2005, 2, 1));
    assert_eq!(lw(&utc(2007, 12, 30)), (2008, 1, 1));
    assert_eq!(lw(&utc(2005, 1, 1)), (2005, 1, 7));
    assert_eq!(utc(2020, 6, 1).weeks_in_local_week_year(), 52);
    assert_eq!(utc(2005, 1, 1).weeks_in_local_week_year(), 53);
    // ISO rules as explicit week settings (what de-DE uses).
    let iso_weeks = LocaleOptions::new().week_settings(WeekSettings::ISO);
    let de = utc(2014, 12, 31).reconfigure(&iso_weeks).unwrap();
    assert_eq!(lw(&de), (2015, 1, 3));
    assert_eq!(
        utc(2020, 6, 1)
            .reconfigure(&iso_weeks)
            .unwrap()
            .weeks_in_local_week_year(),
        53
    );
    // Weekend days follow the settings.
    let friday_saturday =
        LocaleOptions::new().week_settings(WeekSettings::new(6, 1, &[5, 6]).unwrap());
    let friday = utc(2017, 5, 26);
    assert!(!friday.is_weekend());
    assert!(friday.reconfigure(&friday_saturday).unwrap().is_weekend());
    assert!(
        !utc(2017, 5, 28)
            .reconfigure(&friday_saturday)
            .unwrap()
            .is_weekend()
    );

    // R§3.7: start and end of locale weeks.
    let start = |dt: &DateTime| iso_r(dt.start_of_with(Unit::Week, LOCALE_WEEKS));
    assert_eq!(start(&utc(2014, 8, 6)), "2014-08-03T00:00:00.000Z");
    assert_eq!(start(&utc(2014, 8, 3)), "2014-08-03T00:00:00.000Z");
    assert_eq!(start(&utc(2021, 1, 2)), "2020-12-27T00:00:00.000Z");
    assert_eq!(
        iso_r(utc(2014, 8, 6).end_of_with(Unit::Week, LOCALE_WEEKS)),
        "2014-08-09T23:59:59.999Z"
    );
    // Saturday first (as ar-EG).
    assert_eq!(
        start(&utc(2014, 8, 6).reconfigure(&friday_saturday).unwrap()),
        "2014-08-02T00:00:00.000Z"
    );
    // Wednesday first, on a Wednesday.
    let wednesday = LocaleOptions::new().week_settings(WeekSettings::new(3, 4, &[6, 7]).unwrap());
    assert_eq!(
        start(&utc(2014, 8, 6).reconfigure(&wednesday).unwrap()),
        "2014-08-06T00:00:00.000Z"
    );
    // Without the option weeks are ISO weeks, whatever the locale.
    assert_eq!(
        iso_r(utc(2014, 8, 3).start_of(Unit::Week)),
        "2014-07-28T00:00:00.000Z"
    );
}

#[test]
fn set_rolls_over() {
    let _guard = common::zoned_ctx_utc();
    let d = base();
    let set = |o: DateObject| iso_r(d.set(o));
    // R§3.5.
    assert_eq!(set(obj().hour(25)), "2017-05-26T01:10:11.012Z");
    assert_eq!(set(obj().hour(24)), "2017-05-26T00:10:11.012Z");
    assert_eq!(set(obj().month(13)), "2018-01-25T09:10:11.012Z");
    assert_eq!(set(obj().day(0)), "2017-04-30T09:10:11.012Z");
    assert_eq!(set(obj().minute(75)), "2017-05-25T10:15:11.012Z");
    assert_eq!(set(obj().millisecond(-1)), "2017-05-25T09:10:10.999Z");
    assert_eq!(set(obj().weekday(7)), "2017-05-28T09:10:11.012Z");
    assert_eq!(set(obj().week_number(1)), "2017-01-05T09:10:11.012Z");
    assert_eq!(set(obj().week_year(2016)), "2016-05-26T09:10:11.012Z");
    assert_eq!(set(obj().local_weekday(1)), "2017-05-21T09:10:11.012Z");
    assert_eq!(set(obj().ordinal(1)), "2017-01-01T09:10:11.012Z");
    assert_eq!(
        set(obj().local_week_number(1).local_week_year(2022)),
        "2021-12-30T09:10:11.012Z"
    );
    assert_eq!(set(obj().ordinal(400)), "2018-02-04T09:10:11.012Z");
    assert_eq!(set(obj().week_number(0)), "2016-12-29T09:10:11.012Z");
    assert_eq!(set(obj().week_number(60)), "2018-02-22T09:10:11.012Z");
    assert_eq!(set(obj().week_number(200)), "2020-10-29T09:10:11.012Z");
    assert_eq!(set(obj().weekday(0)), "2017-05-21T09:10:11.012Z");
    assert_eq!(set(obj().weekday(9)), "2017-05-30T09:10:11.012Z");
    assert_eq!(set(obj().weekday(-30)), "2017-04-21T09:10:11.012Z");
    assert_eq!(set(obj().week_year(0)), "0000-05-25T09:10:11.012Z");
    // Calendar fields next to a weekday are ignored, as in Luxon.
    assert_eq!(set(obj().weekday(3).year(2020)), "2017-05-24T09:10:11.012Z");
    assert_eq!(set(obj().ordinal(5).year(2020)), "2020-01-05T09:10:11.012Z");
    assert_eq!(set(obj()), "2017-05-25T09:10:11.012Z");
    // Where Luxon's ordinal inverse has no answer the result is invalid.
    assert_invalid(d.set(obj().ordinal(0)), "invalid input", None);
    assert_invalid(d.set(obj().ordinal(-5)), "invalid input", None);
    assert_invalid(d.set(obj().week_number(-100)), "invalid input", None);
    assert_invalid(d.set(obj().year(300_000)), "invalid input", None);
    assert_invalid(d.set(obj().hour(i64::MAX)), "invalid input", None);
    assert_invalid(d.set(obj().month(i64::MIN)), "invalid input", None);

    // The day is clamped only when it is not given (R§7.3 rows 20 to 22).
    let jan31 = utc(2017, 1, 31);
    assert_eq!(iso_r(jan31.set(obj().month(2))), "2017-02-28T00:00:00.000Z");
    assert_eq!(
        iso_r(jan31.set(obj().month(2).day(31))),
        "2017-03-03T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(utc(2016, 2, 29).set(obj().year(2017))),
        "2017-02-28T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(utc(2016, 2, 29).set(obj().year(2020))),
        "2020-02-29T00:00:00.000Z"
    );
    // Zone and locale are kept.
    let tokyo = d
        .to_utc_offset(540)
        .unwrap()
        .set_locale("en-GB")
        .set(obj().hour(0))
        .unwrap();
    assert_eq!(iso(&tokyo), "2017-05-25T00:10:11.012+09:00");
    assert_eq!(tokyo.locale(), "en-GB");
}

#[test]
fn set_checked_validates() {
    let _guard = common::zoned_ctx_utc();
    let d = base();
    assert_eq!(
        iso_r(d.set_checked(obj().hour(23).minute(59))),
        "2017-05-25T23:59:11.012Z"
    );
    assert_eq!(
        iso_r(utc(2017, 1, 31).set_checked(obj().month(2))),
        "2017-02-28T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(d.set_checked(obj().weekday(7))),
        "2017-05-28T09:10:11.012Z"
    );
    assert_eq!(
        iso_r(d.set_checked(obj().ordinal(365))),
        "2017-12-31T09:10:11.012Z"
    );
    for (o, unit) in [
        (obj().hour(25), "hour"),
        (obj().hour(24), "hour"),
        (obj().minute(60), "minute"),
        (obj().second(-1), "second"),
        (obj().millisecond(1000), "millisecond"),
        (obj().month(13), "month"),
        (obj().month(0), "month"),
        (obj().day(0), "day"),
        (obj().month(2).day(30), "day"),
        (obj().ordinal(366), "ordinal"),
        (obj().ordinal(0), "ordinal"),
        (obj().week_number(53), "week"),
        (obj().week_number(0), "week"),
        (obj().weekday(8), "weekday"),
        (obj().local_weekday(0), "weekday"),
    ] {
        let e = assert_err_kind(d.set_checked(o), ErrorKind::UnitOutOfRange);
        assert!(
            e.explanation().unwrap().contains(&format!(" as a {unit},")),
            "{o:?}: {e}"
        );
    }
}

#[test]
fn plus_and_minus() {
    let _guard = common::zoned_ctx_utc();
    let date = |r: xtime::Result<DateTime>| iso_r(r).chars().take(10).collect::<String>();
    // R§3.6 and R§7.3.
    assert_eq!(date(utc(2017, 2, 13).plus(dur().months(1))), "2017-03-13");
    assert_eq!(date(utc(2017, 2, 13).plus(dur().days(30))), "2017-03-15");
    assert_eq!(date(utc(2017, 1, 31).plus(dur().months(1))), "2017-02-28");
    assert_eq!(date(utc(2016, 1, 31).plus(dur().months(1))), "2016-02-29");
    assert_eq!(date(utc(2017, 1, 31).plus(dur().months(13))), "2018-02-28");
    assert_eq!(date(utc(2017, 3, 31).minus(dur().months(1))), "2017-02-28");
    assert_eq!(date(utc(2017, 1, 31).minus(dur().months(14))), "2015-11-30");
    assert_eq!(date(utc(2016, 2, 29).plus(dur().years(1))), "2017-02-28");
    assert_eq!(date(utc(2016, 2, 29).plus(dur().years(4))), "2020-02-29");
    assert_eq!(date(utc(2016, 2, 29).minus(dur().years(116))), "1900-02-28");
    assert_eq!(
        date(utc(2017, 4, 30).plus(dur().months(1).days(1))),
        "2017-05-31"
    );
    assert_eq!(
        date(
            utc(2017, 4, 30)
                .plus(dur().days(1))
                .unwrap()
                .plus(dur().months(1))
        ),
        "2017-06-01"
    );
    assert_eq!(
        date(utc(2017, 1, 31).plus(dur().months(1).days(1))),
        "2017-03-01"
    );
    assert_eq!(
        date(utc(2017, 5, 15).plus(dur().months(2).days(6))),
        "2017-07-21"
    );
    assert_eq!(
        date(utc(2017, 1, 31).plus(dur().months(1).days(-1))),
        "2017-02-27"
    );
    assert_eq!(date(utc(2017, 5, 31).plus(dur().quarters(1))), "2017-08-31");
    assert_eq!(
        date(utc(2017, 11, 30).plus(dur().quarters(1))),
        "2018-02-28"
    );
    assert_eq!(date(utc(100, 1, 1).minus(dur().days(1))), "0099-12-31");
    assert_eq!(date(utc(99, 12, 31).plus(dur().days(1))), "0100-01-01");
    assert_eq!(date(utc(99, 2, 28).plus(dur().days(1))), "0099-03-01");
    assert_eq!(date(utc(100, 2, 28).plus(dur().days(1))), "0100-03-01");
    assert_eq!(date(utc(0, 2, 29).plus(dur().years(1))), "0001-02-28");
    assert_eq!(date(utc(0, 1, 1).minus(dur().days(1))), "-000001-12");
    assert_eq!(
        iso_r(utc(-1, 3, 1).minus(dur().days(1))),
        "-000001-02-28T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(utc(2017, 1, 1).plus(dur().hours(25).days(-1))),
        "2017-01-01T01:00:00.000Z"
    );
    // ISO week date arithmetic (R§7.3 row 19): 2017-W23-3 + 1 week 2 days.
    let w = DateTime::from_object(obj().week_year(2017).week_number(23).weekday(3))
        .unwrap()
        .plus(dur().weeks(1).days(2))
        .unwrap();
    assert_eq!((w.week_year(), w.week_number(), w.weekday()), (2017, 24, 5));

    // Fractions go through the casual matrix.
    let jan1 = utc(2017, 1, 1);
    assert_eq!(
        iso_r(jan1.plus(dur().days(1.5))),
        "2017-01-02T12:00:00.000Z"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().months(1.5))),
        "2017-02-16T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().years(0.5))),
        "2017-07-02T12:00:00.000Z"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().weeks(1.5))),
        "2017-01-11T12:00:00.000Z"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().days(-1.5))),
        "2016-12-30T12:00:00.000Z"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().quarters(1.5))),
        "2017-05-16T12:00:00.000Z"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().hours(1.5).minutes(0.25).seconds(0.0015))),
        "2017-01-01T01:30:15.001Z"
    );
    // Sub-millisecond sums are truncated toward zero.
    let epoch = DateTime::from_millis(0).unwrap();
    assert_eq!(epoch.plus(dur().milliseconds(0.5)).unwrap().to_millis(), 0);
    assert_eq!(
        epoch.plus(dur().milliseconds(-1.5)).unwrap().to_millis(),
        -1
    );
    // Plain milliseconds and the other duration sources.
    assert_eq!(epoch.plus(1000i64).unwrap().to_millis(), 1000);
    assert_eq!(epoch.minus(1000i64).unwrap().to_millis(), -1000);
    assert_eq!(
        epoch
            .plus(std::time::Duration::from_secs(2))
            .unwrap()
            .to_millis(),
        2000
    );
    assert_eq!(
        epoch.plus(Duration::from_hours(1)).unwrap().to_millis(),
        3_600_000
    );
    let minus_day = Duration::from_days(-1);
    assert_eq!(epoch.plus(&minus_day).unwrap().to_millis(), -86_400_000);
    assert_eq!(epoch.plus(dur()).unwrap(), epoch);
    assert_eq!(epoch.minus(dur().days(0)).unwrap(), epoch);

    // Operators.
    assert_eq!(
        (epoch.clone() + Duration::from_days(1))
            .unwrap()
            .to_millis(),
        86_400_000
    );
    assert_eq!(
        (&epoch + &Duration::from_days(1)).unwrap().to_millis(),
        86_400_000
    );
    assert_eq!(
        (epoch.clone() - Duration::from_days(1))
            .unwrap()
            .to_millis(),
        -86_400_000
    );
    assert_eq!(
        (&epoch - &Duration::from_months(1)).unwrap().to_millis(),
        -31 * 86_400_000
    );
    assert_eq!((&jan1 - &epoch).milliseconds(), 1_483_228_800_000.0);
    assert_eq!(
        (epoch.clone() - jan1.clone()).milliseconds(),
        -1_483_228_800_000.0
    );
}

#[test]
fn plus_at_the_limits() {
    let _guard = common::zoned_ctx_utc();
    let max = DateTime::from_millis(MAX_TS).unwrap();
    let min = DateTime::from_millis(-MAX_TS).unwrap();
    assert_eq!(
        iso_r(max.minus(dur().months(1))),
        "+275760-08-13T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(min.plus(dur().years(547_581))),
        "+275760-04-20T00:00:00.000Z"
    );
    assert_eq!(
        min.plus(dur().milliseconds(1.728e16)).unwrap().to_millis(),
        MAX_TS
    );
    assert_eq!(
        max.minus(dur().days(200_000_000)).unwrap().to_millis(),
        -MAX_TS
    );
    for d in [
        dur().milliseconds(1),
        dur().days(1),
        dur().years(1),
        dur().years(1e15),
        dur().years(9.1e15),
        dur().months(-9.1e15),
        dur().quarters(1e300),
        dur().weeks(-1e300),
        dur().days(1e308),
        dur().hours(1e300),
        dur().hours(1e308).minutes(1e308),
        dur().seconds(-1e308),
        dur().milliseconds(f64::MAX),
        dur().milliseconds(f64::MAX).hours(-f64::MAX),
        dur().years(0.5).days(1e17),
    ] {
        assert_invalid(max.plus(d), "invalid input", None);
        assert_invalid(min.minus(d), "invalid input", None);
    }
    // Non-finite values never reach the arithmetic.
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_err_kind(max.plus(dur().days(bad)), ErrorKind::InvalidArgument);
        assert_err_kind(max.minus(dur().hours(bad)), ErrorKind::InvalidArgument);
    }
    // Tiny values are no-ops.
    assert_eq!(max.plus(dur().hours(f64::MIN_POSITIVE)).unwrap(), max);
    assert_eq!(max.plus(dur().days(-0.0)).unwrap(), max);
    // Units at the limits.
    for unit in Unit::ALL {
        let _ = max.start_of(unit).unwrap();
        let _ = min.end_of(unit).unwrap();
        // The first instant is the start of nothing larger than a day.
        let _ = min.start_of(unit);
        let _ = max.end_of(unit);
    }
    assert_eq!(max.start_of(Unit::Day).unwrap(), max);
    assert_invalid(max.end_of(Unit::Day), "invalid input", None);
    assert_invalid(min.start_of(Unit::Year), "invalid input", None);
    assert_eq!(
        iso_r(max.start_of(Unit::Year)),
        "+275760-01-01T00:00:00.000Z"
    );
}

#[test]
fn start_and_end() {
    let _guard = common::zoned_ctx_utc();
    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap();
    let rows = [
        (
            Unit::Year,
            "2014-01-01T00:00:00.000Z",
            "2014-12-31T23:59:59.999Z",
        ),
        (
            Unit::Quarter,
            "2014-07-01T00:00:00.000Z",
            "2014-09-30T23:59:59.999Z",
        ),
        (
            Unit::Month,
            "2014-08-01T00:00:00.000Z",
            "2014-08-31T23:59:59.999Z",
        ),
        (
            Unit::Week,
            "2014-08-04T00:00:00.000Z",
            "2014-08-10T23:59:59.999Z",
        ),
        (
            Unit::Day,
            "2014-08-06T00:00:00.000Z",
            "2014-08-06T23:59:59.999Z",
        ),
        (
            Unit::Hour,
            "2014-08-06T13:00:00.000Z",
            "2014-08-06T13:59:59.999Z",
        ),
        (
            Unit::Minute,
            "2014-08-06T13:07:00.000Z",
            "2014-08-06T13:07:59.999Z",
        ),
        (
            Unit::Second,
            "2014-08-06T13:07:04.000Z",
            "2014-08-06T13:07:04.999Z",
        ),
        (
            Unit::Millisecond,
            "2014-08-06T13:07:04.054Z",
            "2014-08-06T13:07:04.054Z",
        ),
    ];
    for (unit, start, end) in rows {
        assert_eq!(iso_r(dt.start_of(unit)), start, "start of {unit}");
        assert_eq!(iso_r(dt.end_of(unit)), end, "end of {unit}");
    }
    let nov = DateTime::utc(2014, 11, 6, 3, 0, 0, 0).unwrap();
    assert_eq!(
        iso_r(nov.start_of(Unit::Quarter)),
        "2014-10-01T00:00:00.000Z"
    );
    assert_eq!(iso_r(nov.end_of(Unit::Quarter)), "2014-12-31T23:59:59.999Z");
    assert_eq!(
        iso_r(utc(2014, 1, 31).end_of(Unit::Month)),
        "2014-01-31T23:59:59.999Z"
    );
    assert_eq!(
        iso_r(utc(2016, 2, 29).end_of(Unit::Year)),
        "2016-12-31T23:59:59.999Z"
    );
    assert_eq!(
        iso_r(utc(2016, 2, 10).end_of(Unit::Month)),
        "2016-02-29T23:59:59.999Z"
    );
    // Weeks across a year boundary.
    assert_eq!(
        iso_r(utc(2021, 1, 1).start_of(Unit::Week)),
        "2020-12-28T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(utc(2020, 12, 31).end_of(Unit::Week)),
        "2021-01-03T23:59:59.999Z"
    );
    // In a fixed zone.
    let fixed = dt.to_utc_offset(330).unwrap();
    assert_eq!(
        iso_r(fixed.start_of(Unit::Day)),
        "2014-08-06T00:00:00.000+05:30"
    );
}

#[test]
fn zone_and_locale_changes() {
    let _guard = common::zoned_ctx_utc();
    let dt = DateTime::utc(2017, 5, 15, 13, 10, 23, 0).unwrap();
    assert_eq!(iso_r(dt.to_utc_offset(60)), "2017-05-15T14:10:23.000+01:00");
    assert_eq!(
        iso_r(dt.to_utc_keep_local(-240)),
        "2017-05-15T13:10:23.000-04:00"
    );
    assert_eq!(iso_r(dt.set_zone("UTC+2")), "2017-05-15T15:10:23.000+02:00");
    assert_eq!(iso_r(dt.set_zone(-300)), "2017-05-15T08:10:23.000-05:00");
    assert_eq!(
        iso_r(dt.set_zone_keep_local("UTC+2")),
        "2017-05-15T13:10:23.000+02:00"
    );
    assert_eq!(iso_r(dt.set_zone("utc")), "2017-05-15T13:10:23.000Z");
    let nine = dt.to_zone(&TimeZone::fixed(540).unwrap());
    assert_eq!(iso(&nine), "2017-05-15T22:10:23.000+09:00");
    assert_eq!(iso(&nine.to_utc()), "2017-05-15T13:10:23.000Z");
    assert_eq!(iso(&nine.to_local()), "2017-05-15T13:10:23.000Z");
    assert!(nine == dt && !nine.equals(&dt));
    assert!(nine.to_utc().equals(&dt));
    // "default" and "system" specifiers.
    assert!(dt.set_zone("default").unwrap().equals(&dt));
    assert_err_kind(dt.to_utc_offset(6000), ErrorKind::InvalidZoneOffset);
    assert_err_kind(dt.to_utc_keep_local(-6000), ErrorKind::InvalidZoneOffset);
    assert!(dt.set_zone("Not/AZone").is_err());
    assert!(dt.set_zone_keep_local("").is_err());
    // The default zone of the scope.
    {
        let _scope = xtime::Settings::scoped(xtime::SettingsOverride::new().zone("UTC-7").unwrap());
        assert_eq!(iso(&dt.to_local()), "2017-05-15T06:10:23.000-07:00");
    }

    // Locale configuration.
    let gb = dt.set_locale("en-GB");
    assert_eq!(gb.locale(), "en-GB");
    assert!(gb == dt && !gb.equals(&dt));
    let conf = dt
        .reconfigure(
            &LocaleOptions::new()
                .numbering_system(NumberingSystem::Beng)
                .output_calendar(Calendar::Buddhist),
        )
        .unwrap();
    assert_eq!(conf.numbering_system(), Some(NumberingSystem::Beng));
    assert_eq!(conf.output_calendar(), Some(Calendar::Buddhist));
    assert_eq!(conf.locale(), "en-US");
    assert!(!conf.equals(&dt));
    let r = conf.resolved_locale_options();
    assert_eq!(
        (r.numbering_system, r.output_calendar),
        (NumberingSystem::Beng, Calendar::Buddhist)
    );
    // Options that are not given keep their value.
    let again = conf
        .reconfigure(&LocaleOptions::new().locale("en-GB"))
        .unwrap();
    assert_eq!(again.numbering_system(), Some(NumberingSystem::Beng));
    assert_eq!(again.locale(), "en-GB");
    assert!(dt.reconfigure(&LocaleOptions::new()).unwrap().equals(&dt));
    // Week settings are not part of `equals` (Luxon quirk 22).
    let weeks = dt
        .reconfigure(&LocaleOptions::new().week_settings(WeekSettings::ISO))
        .unwrap();
    assert!(weeks.equals(&dt));
    // Hostile tags do not panic and fall back.
    for tag in [
        "",
        "💥",
        "x".repeat(5000).as_str(),
        "en-US-u-ca-hebrew",
        "\0",
    ] {
        let other = dt.set_locale(tag);
        assert_eq!(other.to_millis(), dt.to_millis());
        assert_eq!(other.month_long(), "May");
    }
    // The options of creation end up on the value.
    let made = DateTime::from_millis_with(
        0,
        &DateTimeOptions::new()
            .zone("UTC+1")
            .locale("en-GB")
            .output_calendar(Calendar::Roc),
    )
    .unwrap();
    assert_eq!(
        (made.locale(), made.output_calendar(), made.offset()),
        ("en-GB", Some(Calendar::Roc), 60)
    );
}

#[test]
fn std_traits() {
    let _guard = common::zoned_ctx_utc();
    let a = utc(2017, 1, 1);
    let b = utc(2018, 1, 1);
    let a_tokyo = a.to_utc_offset(540).unwrap();
    assert!(a < b && b > a && a <= a_tokyo && a == a_tokyo);
    assert_eq!(a.cmp(&b), std::cmp::Ordering::Less);
    assert_eq!(a.clone().max(b.clone()), b);
    let set: HashSet<DateTime> = [a.clone(), a_tokyo.clone(), b.clone()]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 2);
    let mut sorted = [b.clone(), a_tokyo.clone(), a.clone()];
    sorted.sort();
    assert_eq!(sorted.first().unwrap().to_millis(), a.to_millis());
    assert_eq!(sorted.last().unwrap(), &b);
    assert_eq!(DateTime::min(&[b.clone(), a.clone()]), Some(&a));
    assert_eq!(DateTime::max(&[a.clone(), b.clone()]), Some(&b));
    assert_eq!(DateTime::min(&[]), None);
    assert_eq!(DateTime::max(&[]), None);
    // Ties keep the first.
    let tie = [a_tokyo.clone(), a.clone()];
    let first = DateTime::min(&tie).unwrap();
    assert_eq!(first.offset(), 540);
    let tie = [a.clone(), a_tokyo.clone()];
    let first = DateTime::max(&tie).unwrap();
    assert_eq!(first.offset(), 0);
}

/// Random instants, zones and operations: nothing panics, results stay in
/// range, and the documented invariants hold.
#[test]
fn properties() {
    let _guard = common::zoned_ctx_utc();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let n = iters() / 4;
    for i in 0..n {
        let ctx = format!("seed {seed}, iteration {i}");
        let ts = if rng.below(8) == 0 {
            // Near a limit.
            let near = rng.range_i64(0, 400 * DAY);
            if rng.coin() {
                MAX_TS - near
            } else {
                near - MAX_TS
            }
        } else {
            rng.range_i64(-MAX_TS, MAX_TS)
        };
        let offset = i32::try_from(rng.range_i64(-5999, 5999)).unwrap();
        let zone = TimeZone::fixed(offset).unwrap();
        let dt = DateTime::from_millis_with(ts, &in_zone(&zone)).unwrap();
        assert_eq!(dt.to_millis(), ts, "{ctx}");
        assert_eq!(dt.offset(), offset, "{ctx}");

        // Fields round-trip through from_object.
        let back = DateTime::from_object_with(dt.to_object(), &in_zone(&zone)).unwrap();
        assert_eq!(back.to_millis(), ts, "{ctx}");
        // Ordinal and week forms agree with the calendar form.
        let time = obj()
            .hour(i64::from(dt.hour()))
            .minute(i64::from(dt.minute()))
            .second(i64::from(dt.second()))
            .millisecond(i64::from(dt.millisecond()));
        let by_ordinal = DateTime::from_object_with(
            time.year(i64::from(dt.year()))
                .ordinal(i64::from(dt.ordinal())),
            &in_zone(&zone),
        )
        .unwrap();
        assert_eq!(by_ordinal.to_millis(), ts, "{ctx}");
        if dt.week_year() != 0 {
            let by_week = DateTime::from_object_with(
                time.week_year(i64::from(dt.week_year()))
                    .week_number(i64::from(dt.week_number()))
                    .weekday(i64::from(dt.weekday())),
                &in_zone(&zone),
            );
            // The week year can lie one year past the range at the limits.
            if let Ok(by_week) = by_week {
                assert_eq!(by_week.to_millis(), ts, "{ctx}");
            }
        }
        assert!((1..=7).contains(&dt.weekday()), "{ctx}");
        assert!((1..=53).contains(&dt.week_number()), "{ctx}");
        assert!((1..=7).contains(&dt.local_weekday()), "{ctx}");
        assert!((1..=54).contains(&dt.local_week_number()), "{ctx}");
        assert!(dt.week_number() <= dt.weeks_in_week_year(), "{ctx}");
        assert_eq!(dt.set(obj()).unwrap().to_millis(), ts, "{ctx}");
        assert_eq!(
            dt.set_checked(dt.to_object()).unwrap().to_millis(),
            ts,
            "{ctx}"
        );

        // start_of <= value <= end_of, and both are idempotent.
        let unit = *rng.pick(&Unit::ALL);
        if let Ok(start) = dt.start_of(unit) {
            assert!(start <= dt, "{ctx}: start of {unit}");
            assert_eq!(start.start_of(unit).unwrap(), start, "{ctx}: {unit}");
            if let Ok(end) = dt.end_of(unit) {
                assert!(end >= dt, "{ctx}: end of {unit}");
                assert!(
                    dt.has_same(&start, unit) && dt.has_same(&end, unit),
                    "{ctx}: {unit}"
                );
                let next = end.plus(1i64);
                if let Ok(next) = next {
                    assert!(!dt.has_same(&next, unit), "{ctx}: {unit}");
                    assert_eq!(next.start_of(unit).unwrap(), next, "{ctx}: {unit}");
                }
            }
        }

        // Exact time math is reversible; calendar math stays in range.
        let ms = rng.range_i64(-1_000_000_000_000, 1_000_000_000_000);
        if let Ok(moved) = dt.plus(ms) {
            assert_eq!(moved.to_millis(), ts + ms, "{ctx}");
            assert_eq!(moved.minus(ms).unwrap().to_millis(), ts, "{ctx}");
            assert_eq!(moved.diff_millis(&dt).milliseconds(), ms as f64, "{ctx}");
        }
        let d = dur()
            .years(rng.range_i64(-3, 3) as f64)
            .months(rng.range_i64(-30, 30) as f64)
            .weeks(rng.range_i64(-5, 5) as f64)
            .days(rng.range_i64(-400, 400) as f64 / 2.0)
            .hours(rng.range_i64(-100, 100) as f64);
        if let Ok(moved) = dt.plus(d) {
            assert!(moved.to_millis().abs() <= MAX_TS, "{ctx}");
            // diff is the inverse of plus for whole calendar units.
            let units = Unit::Year | Unit::Month | Unit::Day | Unit::Hour | Unit::Millisecond;
            if let Ok(delta) = moved.diff(&dt, units) {
                let (earlier, later) = if moved >= dt {
                    (&dt, &moved)
                } else {
                    (&moved, &dt)
                };
                let sign = if moved >= dt { 1.0 } else { -1.0 };
                let again = earlier
                    .plus(
                        dur()
                            .years(sign * delta.years())
                            .months(sign * delta.months())
                            .days(sign * delta.days())
                            .hours(sign * delta.hours())
                            .milliseconds(sign * delta.milliseconds()),
                    )
                    .unwrap();
                assert_eq!(again.to_millis(), later.to_millis(), "{ctx}: {delta:?}");
            }
        }
        // Wild values: an error or a value in range, never a panic.
        let wild = dur()
            .years(rng.any_i64() as f64)
            .months((rng.unit_f64() - 0.5) * 1e18)
            .days((rng.unit_f64() - 0.5) * 1e10)
            .milliseconds((rng.unit_f64() - 0.5) * 4e16);
        if let Ok(moved) = dt.plus(wild) {
            assert!(moved.to_millis().abs() <= MAX_TS, "{ctx}");
        }
        let o = obj()
            .year(rng.range_i64(-300_000, 300_000))
            .month(rng.range_i64(-50, 50))
            .day(rng.range_i64(-5000, 5000))
            .hour(rng.any_i64() >> rng.below(64));
        if let Ok(moved) = dt.set(o) {
            assert!(moved.to_millis().abs() <= MAX_TS, "{ctx}");
        }
        let other = DateTime::from_millis(rng.range_i64(-MAX_TS, MAX_TS)).unwrap();
        for units in [
            Unit::Year | Unit::Month | Unit::Day | Unit::Hour,
            Unit::Quarter | Unit::Week,
            Unit::Day.into(),
            Unit::Month.into(),
        ] {
            if let Ok(delta) = dt.diff(&other, units) {
                let total = [
                    delta.years(),
                    delta.quarters(),
                    delta.months(),
                    delta.weeks(),
                    delta.days(),
                    delta.hours(),
                ];
                assert!(total.iter().all(|v| v.is_finite()), "{ctx}");
            }
        }
    }
}
