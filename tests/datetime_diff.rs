// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `diff`, `diff_now`, `until`, `has_same`, `equals` (R§3.8, R§3.9, R§7.4).
//! Expected values are real Luxon output in UTC.
//!
//! "Luxon" is the project's reference: the `master` branch of
//! `moment/luxon` at commit f427515, which is later than the published
//! 3.7.2 release (it still calls itself 3.7.2) and is not released. See
//! `docs/plan/deviations.md`, "Luxon reference version".
//! The `diff` values here are those of that commit: the npm package
//! `luxon@3.7.2` gives other last digits for some fractional results,
//! because `Duration#shiftTo` was rewritten after the release.

#[macro_use]
mod common;
mod datetime_support;

use common::assert_invalid;
use datetime_support::*;
use xtime::{
    ConversionAccuracy, DateObject, DateTime, DateTimeOptions, DiffOptions, Duration,
    NumberingSystem, StartOfOptions, Unit, UnitSet,
};

fn utc(y: i32, mo: u8, d: u8) -> DateTime {
    DateTime::utc_ymd(y, mo, d).unwrap()
}

/// The values of a duration with `None` for missing units.
fn values(d: &Duration) -> [Option<f64>; 9] {
    Unit::ALL.map(|u| d.has(u).then(|| d.get(u)))
}

fn diff(a: &DateTime, b: &DateTime, units: impl Into<UnitSet>) -> [Option<f64>; 9] {
    values(&a.diff(b, units).unwrap())
}

const N: Option<f64> = None;

fn s(v: f64) -> Option<f64> {
    Some(v)
}

#[test]
fn luxon_table() {
    let _guard = common::zoned_ctx_utc();
    let a = DateTime::utc(1982, 5, 25, 9, 45, 0, 0).unwrap();
    let b = DateTime::utc(1983, 10, 14, 10, 30, 0, 0).unwrap();
    let all = [
        Unit::Year,
        Unit::Month,
        Unit::Day,
        Unit::Hour,
        Unit::Minute,
        Unit::Second,
        Unit::Millisecond,
    ];
    assert_eq!(
        values(&b.diff_millis(&a)),
        [N, N, N, N, N, N, N, N, s(43_807_500_000.0)]
    );
    assert_eq!(
        diff(&b, &a, UnitSet::EMPTY),
        [N, N, N, N, N, N, N, N, s(43_807_500_000.0)]
    );
    assert_eq!(
        diff(&b, &a, Unit::Hour),
        [N, N, N, N, N, s(12_168.75), N, N, N]
    );
    assert_eq!(
        diff(&b, &a, Unit::Year),
        [s(1.388063524590164), N, N, N, N, N, N, N, N]
    );
    assert_eq!(
        diff(&b, &a, Unit::Quarter),
        [N, s(5.543817934782608), N, N, N, N, N, N, N]
    );
    assert_eq!(
        diff(&b, &a, Unit::Week),
        [N, N, N, s(72.43303571428571), N, N, N, N, N]
    );
    assert_eq!(
        diff(&b, &a, Unit::Month | Unit::Day),
        [N, N, s(16.0), N, s(19.03125), N, N, N, N]
    );
    assert_eq!(
        diff(&b, &a, Unit::Month | Unit::Day | Unit::Hour),
        [N, N, s(16.0), N, s(19.0), s(0.75), N, N, N]
    );
    assert_eq!(
        diff(&b, &a, all),
        [
            s(1.0),
            N,
            s(4.0),
            N,
            s(19.0),
            s(0.0),
            s(45.0),
            s(0.0),
            s(0.0)
        ]
    );
    assert_eq!(
        diff(&b, &a, [Unit::Quarter, Unit::Month, Unit::Week, Unit::Day]),
        [N, s(5.0), s(1.0), s(2.0), s(5.03125), N, N, N, N]
    );
    assert_eq!(
        diff(
            &b,
            &a,
            [
                Unit::Year,
                Unit::Quarter,
                Unit::Month,
                Unit::Week,
                Unit::Day,
                Unit::Hour
            ]
        ),
        [s(1.0), s(1.0), s(1.0), s(2.0), s(5.0), s(0.75), N, N, N]
    );
    // Negative results; zero stays positive zero.
    assert_eq!(
        diff(&a, &b, Unit::Month | Unit::Day),
        [N, N, s(-16.0), N, s(-19.03125), N, N, N, N]
    );
    let neg = a.diff(&b, all).unwrap();
    assert_eq!(
        values(&neg),
        [
            s(-1.0),
            N,
            s(-4.0),
            N,
            s(-19.0),
            s(0.0),
            s(-45.0),
            s(0.0),
            s(0.0)
        ]
    );
    assert!(neg.hours().is_sign_positive() && neg.seconds().is_sign_positive());
    // Time units share the exact remainder.
    let c = DateTime::utc(1983, 10, 14, 10, 30, 1, 5).unwrap();
    assert_eq!(
        diff(&c, &a, Unit::Hour | Unit::Minute),
        [N, N, N, N, N, s(12_168.0), s(45.01675), N, N]
    );
    assert_eq!(
        diff(&c, &a, Unit::Hour | Unit::Second),
        [N, N, N, N, N, s(12_168.0), N, s(2701.005), N]
    );
    assert_eq!(
        diff(&c, &a, Unit::Second | Unit::Millisecond),
        [N, N, N, N, N, N, N, s(43_807_501.0), s(5.0)]
    );
}

#[test]
fn month_ends_and_leap_days() {
    let _guard = common::zoned_ctx_utc();
    let months = |a: &DateTime, b: &DateTime| a.diff(b, Unit::Month).unwrap().months();
    assert_eq!(months(&utc(2017, 3, 13), &utc(2017, 2, 13)), 1.0);
    assert_eq!(months(&utc(2017, 2, 28), &utc(2017, 1, 31)), 1.0);
    assert_eq!(
        months(&utc(2017, 3, 31), &utc(2017, 2, 28)),
        1.096774193548387
    );
    assert_eq!(
        months(&utc(2018, 2, 24), &utc(2017, 12, 25)),
        1.967741935483871
    );
    assert_eq!(
        utc(2017, 3, 13)
            .diff(&utc(2017, 2, 13), Unit::Day)
            .unwrap()
            .days(),
        28.0
    );
    assert_eq!(
        diff(
            &utc(2017, 3, 13),
            &utc(2017, 2, 11),
            Unit::Month | Unit::Day
        ),
        [N, N, s(1.0), N, s(2.0), N, N, N, N]
    );
    assert_eq!(
        diff(&utc(2017, 3, 1), &utc(2017, 1, 31), Unit::Month | Unit::Day),
        [N, N, s(1.0), N, s(1.0), N, N, N, N]
    );
    assert_eq!(
        utc(2020, 3, 27)
            .diff(&utc(2018, 3, 28), Unit::Year)
            .unwrap()
            .years(),
        1.9972677595628414
    );
    assert_eq!(
        utc(2021, 2, 28)
            .diff(&utc(2020, 2, 29), Unit::Year)
            .unwrap()
            .years(),
        1.0
    );
    let left = utc(2020, 2, 29);
    let right = utc(2021, 4, 1);
    let d = right
        .diff(&left, Unit::Year | Unit::Month | Unit::Day)
        .unwrap();
    assert_eq!(values(&d), [s(1.0), N, s(1.0), N, s(3.0), N, N, N, N]);
    assert!(left.plus(d).unwrap().equals(&right));
    // R§7.4 row 4.
    assert_eq!(
        diff(
            &utc(2018, 5, 25),
            &utc(2017, 2, 13),
            Unit::Year | Unit::Month | Unit::Day
        ),
        [s(1.0), N, s(3.0), N, s(12.0), N, N, N, N]
    );
    assert_eq!(
        diff(
            &DateTime::utc(2017, 6, 7, 21, 0, 0, 0).unwrap(),
            &DateTime::utc(2017, 6, 1, 22, 0, 0, 0).unwrap(),
            Unit::Week | Unit::Day | Unit::Hour
        ),
        [N, N, N, s(0.0), s(5.0), s(23.0), N, N, N]
    );
    // The doc test of Luxon: months 0, days 1.
    let d = DateTime::utc(2019, 4, 1, 12, 42, 7, 128)
        .unwrap()
        .diff(
            &DateTime::utc(2019, 3, 31, 12, 42, 7, 38).unwrap(),
            Unit::Month | Unit::Day | Unit::Hour,
        )
        .unwrap();
    assert_eq!((d.months(), d.days(), d.hours()), (0.0, 1.0, 0.000025));
    // Identical instants: requested units are present and zero.
    let same = utc(1983, 10, 14);
    assert_eq!(
        diff(&same, &same, Unit::Year | Unit::Day),
        [s(0.0), N, N, N, s(0.0), N, N, N, N]
    );
    assert_eq!(
        diff(&same, &same, UnitSet::EMPTY),
        [N, N, N, N, N, N, N, N, s(0.0)]
    );
    assert_eq!(
        values(&same.diff_millis(&same)),
        [N, N, N, N, N, N, N, N, s(0.0)]
    );
}

#[test]
fn across_zones() {
    let _guard = common::zoned_ctx_utc();
    // The Madrid example of R§3.8 with a fixed +02:00.
    let later = DateTime::from_object_with(
        DateObject::ymd(2022, 5, 10),
        &DateTimeOptions::new().zone("UTC+2"),
    )
    .unwrap();
    let earlier = DateTime::utc(2022, 5, 5, 23, 0, 0, 0).unwrap();
    assert_eq!(
        diff(&later, &earlier, Unit::Day | Unit::Hour | Unit::Minute),
        [N, N, N, N, s(3.0), s(23.0), s(0.0), N, N]
    );
    assert_eq!(
        diff(&later, &earlier, Unit::Day),
        [N, N, N, N, s(3.9583333333333335), N, N, N, N]
    );
    assert_eq!(
        diff(&earlier, &later, Unit::Day),
        [N, N, N, N, s(-3.9583333333333335), N, N, N, N]
    );
    // Far-apart zones: the local dates differ by more than the instants do.
    let east = DateTime::from_object_with(
        DateObject::ymd(2021, 1, 1).hour(1),
        &DateTimeOptions::new().zone("UTC+14"),
    )
    .unwrap();
    let west = DateTime::from_object_with(
        DateObject::ymd(2020, 12, 31).hour(1),
        &DateTimeOptions::new().zone("UTC-12"),
    )
    .unwrap();
    assert!(west > east);
    for units in [
        UnitSet::from(Unit::Year),
        Unit::Year | Unit::Month | Unit::Day | Unit::Hour,
        Unit::Day.into(),
        Unit::Week | Unit::Hour,
    ] {
        let d = west.diff(&east, units).unwrap();
        let back = east.diff(&west, units).unwrap();
        for unit in Unit::ALL {
            assert!(d.get(unit).is_finite());
            assert_eq!(d.get(unit), -back.get(unit) + 0.0, "{unit}");
        }
    }
    // Luxon's results, mixed signs included: the differ compares local dates.
    assert_eq!(
        diff(&west, &east, Unit::Day | Unit::Hour),
        [N, N, N, N, s(-1.0), s(26.0), N, N, N]
    );
    assert_eq!(
        diff(&west, &east, Unit::Year),
        [s(0.00022768670309658567), N, N, N, N, N, N, N, N]
    );
    assert_eq!(
        diff(
            &west,
            &east,
            Unit::Year | Unit::Month | Unit::Day | Unit::Hour
        ),
        [s(-1.0), N, s(11.0), N, s(30.0), s(26.0), N, N, N]
    );
    assert_eq!(
        diff(&west, &east, Unit::Day),
        [N, N, N, N, s(0.08333333333333326), N, N, N, N]
    );
    assert_eq!(
        diff(&west, &east, Unit::Week | Unit::Hour),
        [N, N, N, s(0.0), N, s(2.0), N, N, N]
    );
}

#[test]
fn limits() {
    let _guard = common::zoned_ctx_utc();
    let max = DateTime::from_millis(MAX_TS).unwrap();
    let min = DateTime::from_millis(-MAX_TS).unwrap();
    assert_eq!(
        max.diff_millis(&min).milliseconds(),
        17_280_000_000_000_000.0
    );
    assert_eq!((&min - &max).milliseconds(), -17_280_000_000_000_000.0);
    assert_eq!(
        diff(&max, &min, Unit::Day),
        [N, N, N, N, s(200_000_000.0), N, N, N, N]
    );
    assert_eq!(
        diff(&max, &min, Unit::Week | Unit::Day),
        [N, N, N, s(28_571_428.0), s(4.0), N, N, N, N]
    );
    // A month step past the last instant is treated as an overshoot
    // (Luxon throws here).
    assert_eq!(
        diff(
            &max,
            &min,
            Unit::Year | Unit::Month | Unit::Day | Unit::Hour
        ),
        [s(547_581.0), N, s(4.0), N, s(24.0), s(0.0), N, N, N]
    );
    assert_eq!(
        diff(
            &min,
            &max,
            Unit::Year | Unit::Month | Unit::Day | Unit::Hour
        ),
        [s(-547_581.0), N, s(-4.0), N, s(-24.0), s(0.0), N, N, N]
    );
    // The fraction of a unit that would end past the last instant cannot be
    // measured.
    assert_invalid(max.diff(&min, Unit::Year), "invalid input", None);
    assert_invalid(
        max.diff(&max.minus(1i64).unwrap(), Unit::Day),
        "invalid input",
        None,
    );
    for units in [
        UnitSet::from(Unit::Year),
        Unit::Quarter.into(),
        Unit::Month.into(),
        Unit::Week.into(),
        Unit::Hour.into(),
        UnitSet::ALL_EXCEPT_QUARTERS,
        Unit::Quarter | Unit::Millisecond,
    ] {
        for (a, b) in [(&max, &min), (&min, &max), (&max, &max), (&min, &min)] {
            if let Ok(d) = a.diff(b, units) {
                assert!(Unit::ALL.iter().all(|u| d.get(*u).is_finite()));
            }
        }
    }
}

#[test]
fn options_and_now() {
    let _guard = common::zoned_ctx_utc();
    let a = utc(2017, 2, 13);
    let b = utc(2017, 3, 13)
        .set_locale("en-GB")
        .reconfigure(&xtime::LocaleOptions::new().numbering_system(NumberingSystem::Arab))
        .unwrap();
    let d = b.diff(&a, Unit::Day).unwrap();
    assert_eq!(d.days(), 28.0);
    // The duration takes the locale and numbering system of `self`.
    assert_eq!(d.locale(), "en-GB");
    assert_eq!(d.numbering_system(), Some(NumberingSystem::Arab));
    assert_eq!(d.conversion_accuracy(), ConversionAccuracy::Casual);
    assert_eq!(a.diff(&b, Unit::Day).unwrap().locale(), "en-US");
    // R§7.4 row 8.
    let long = b
        .diff_with(
            &a,
            Unit::Day,
            &DiffOptions::new().conversion_accuracy(ConversionAccuracy::Longterm),
        )
        .unwrap();
    assert_eq!(long.days(), 28.0);
    assert_eq!(long.conversion_accuracy(), ConversionAccuracy::Longterm);
    assert_eq!(long.locale(), "en-GB");

    // "Now" is 2020-07-15T12:34:56.789Z.
    let dt = DateTime::utc(2020, 7, 17, 0, 34, 56, 789).unwrap();
    assert_eq!(
        diff_now(&dt, Unit::Day | Unit::Hour),
        [N, N, N, N, s(1.0), s(12.0), N, N, N]
    );
    assert_eq!(
        diff_now(&utc(2020, 7, 15), UnitSet::EMPTY),
        [N, N, N, N, N, N, N, N, s(-45_296_789.0)]
    );
    assert_eq!(
        diff_now(&utc(2019, 7, 15), Unit::Year | Unit::Day),
        [s(-1.0), N, N, N, s(-0.5242683912037037), N, N, N, N]
    );
}

fn diff_now(dt: &DateTime, units: impl Into<UnitSet>) -> [Option<f64>; 9] {
    values(&dt.diff_now(units).unwrap())
}

#[test]
fn has_same_and_equals() {
    let _guard = common::zoned_ctx_utc();
    let a = DateTime::utc(2017, 5, 15, 23, 0, 0, 0).unwrap();
    // R§3.9: local fields are compared, zones ignored.
    let tokyo = DateTime::from_object_with(
        DateObject::ymd(2017, 5, 15).hour(23),
        &DateTimeOptions::new().zone("UTC+9"),
    )
    .unwrap();
    assert!(a.has_same(&tokyo, Unit::Day));
    assert!(tokyo.has_same(&a, Unit::Day));
    assert!(!a.has_same(&utc(2017, 5, 16), Unit::Day));
    assert!(a.has_same(&utc(2017, 5, 21), Unit::Week));
    assert!(!a.has_same(&utc(2017, 5, 22), Unit::Week));
    assert!(a.has_same(&utc(2017, 4, 1), Unit::Quarter));
    assert!(!a.has_same(&utc(2017, 3, 31), Unit::Quarter));
    assert!(a.has_same(&utc(2017, 1, 1), Unit::Year));
    assert!(!a.has_same(&utc(2016, 12, 31), Unit::Year));
    assert!(a.has_same(&utc(2017, 5, 1), Unit::Month));
    assert!(a.has_same(&a.plus(59 * 60_000i64).unwrap(), Unit::Hour));
    assert!(!a.has_same(&a.plus(60 * 60_000i64).unwrap(), Unit::Hour));
    assert!(a.has_same(&a, Unit::Millisecond));
    assert!(!a.has_same(&a.plus(1i64).unwrap(), Unit::Millisecond));
    // Locale weeks follow the locale of `self`.
    let saturday = utc(2017, 5, 20);
    let sunday = utc(2017, 5, 21);
    let locale_weeks = StartOfOptions {
        use_locale_weeks: true,
    };
    assert!(saturday.has_same(&sunday, Unit::Week));
    assert!(!saturday.has_same_with(&sunday, Unit::Week, locale_weeks));
    assert!(sunday.has_same_with(&utc(2017, 5, 27), Unit::Week, locale_weeks));
    // Review finding 3 (core): a unit whose start or end cannot be
    // represented has no members, at both ends of the time line, in both
    // directions. Luxon answers `false` in each of these cases.
    let max = DateTime::from_millis(MAX_TS).unwrap();
    let before_max = max.minus(30 * DAY).unwrap();
    for unit in Unit::ALL {
        assert!(!max.has_same(&max, unit), "{unit:?}");
        assert!(!max.has_same(&max.minus(1i64).unwrap(), unit), "{unit:?}");
        assert!(!max.minus(1i64).unwrap().has_same(&max, unit), "{unit:?}");
    }
    assert!(!max.has_same(&before_max, Unit::Year));
    assert!(!before_max.has_same(&max, Unit::Year));
    // The day before the last one is whole.
    let day_before = max.minus(DAY).unwrap();
    assert!(day_before.has_same(&day_before.plus(1i64).unwrap(), Unit::Day));
    assert!(!day_before.has_same(&max, Unit::Day));
    // The first instant is 00:00 on -271821-04-20: its second, minute,
    // hour and day start there; its week, month, quarter and year start
    // before the range.
    let min = DateTime::from_millis(-MAX_TS).unwrap();
    let after_min = min.plus(30 * DAY).unwrap();
    assert_eq!(min.year(), after_min.year());
    for unit in [Unit::Year, Unit::Quarter, Unit::Month, Unit::Week] {
        assert!(!min.has_same(&min, unit), "{unit:?}");
        assert!(!min.has_same(&min.plus(1i64).unwrap(), unit), "{unit:?}");
        assert!(!min.plus(1i64).unwrap().has_same(&min, unit), "{unit:?}");
    }
    assert!(!min.has_same(&after_min, Unit::Year));
    assert!(!after_min.has_same(&min, Unit::Year));
    for unit in [Unit::Day, Unit::Hour, Unit::Minute, Unit::Second] {
        assert!(min.has_same(&min, unit), "{unit:?}");
        assert!(min.has_same(&min.plus(1i64).unwrap(), unit), "{unit:?}");
        assert!(min.plus(1i64).unwrap().has_same(&min, unit), "{unit:?}");
    }
    assert!(min.has_same(&min, Unit::Millisecond));
    // The first whole month.
    let june = min.plus(60 * DAY).unwrap();
    assert!(june.has_same(&june.plus(1i64).unwrap(), Unit::Month));

    // equals: instant, zone and locale configuration.
    assert!(a.equals(&a.clone()));
    assert!(!a.equals(&a.to_utc_offset(60).unwrap()));
    assert!(!a.equals(&a.set_locale("en-GB")));
    assert!(!a.equals(&a.plus(1i64).unwrap()));
    assert!(a.equals(&a.to_utc_offset(60).unwrap().to_utc()));
    assert!(a == a.to_utc_offset(60).unwrap());
}

#[test]
fn until_builds_an_interval() {
    let _guard = common::zoned_ctx_utc();
    let a = utc(2017, 2, 13);
    let b = utc(2017, 3, 13);
    let interval = a.until(&b).unwrap();
    assert_eq!(interval.start(), &a);
    assert_eq!(interval.end(), &b);
    assert_eq!(b.until(&a).unwrap_err().reason(), "end before start");
}
