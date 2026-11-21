// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `Interval`: constructors, measures, predicates, set operations and
//! splitting. Expected values are what real Luxon master f427515 returns (R 4B,
//! R 7.8 and runs of the same expressions).
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

#[macro_use]
mod common;

use common::{Rng, assert_invalid};
use std::collections::HashSet;
use xtime::{
    DateTime, Duration, DurationObject, ErrorKind, Interval, StartOfOptions, Unit, UnitSet,
};

fn utc(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> DateTime {
    DateTime::utc(y, mo, d, h, mi, s, ms).unwrap()
}

fn ymd(y: i32, mo: u8, d: u8) -> DateTime {
    DateTime::utc_ymd(y, mo, d).unwrap()
}

/// A day of January 2017.
fn jan(day: u8) -> DateTime {
    ymd(2017, 1, day)
}

fn iv(a: &DateTime, b: &DateTime) -> Interval {
    Interval::from_date_times(a, b).unwrap()
}

/// `[2017-01-01, 2017-03-15T12:00)`, the interval of R 4B.
fn big() -> Interval {
    iv(&ymd(2017, 1, 1), &utc(2017, 3, 15, 12, 0, 0, 0))
}

fn isos(list: impl IntoIterator<Item = Interval>) -> Vec<String> {
    list.into_iter().map(|i| i.to_iso()).collect()
}

fn dates(list: &[Interval]) -> Vec<String> {
    list.iter().map(Interval::to_iso_date).collect()
}

const UNITS: [Unit; 9] = [
    Unit::Year,
    Unit::Quarter,
    Unit::Month,
    Unit::Week,
    Unit::Day,
    Unit::Hour,
    Unit::Minute,
    Unit::Second,
    Unit::Millisecond,
];

const END_BEFORE_START: &str = "The end of an interval must be after its start, but you had ";

#[test]
fn constructors() {
    let _guard = common::zoned_ctx_utc();
    let i = iv(&jan(1), &jan(10));
    assert_eq!(i.start(), &jan(1));
    assert_eq!(i.end(), &jan(10));

    // Empty intervals are valid; a reversed one is not.
    assert!(iv(&jan(1), &jan(1)).is_empty());
    assert_invalid(
        Interval::from_date_times(&jan(10), &jan(1)),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2017-01-10T00:00:00.000Z and end=2017-01-01T00:00:00.000Z"
        )),
    );
    let e = Interval::from_date_times(&jan(10), &jan(1)).unwrap_err();
    assert_eq!(e.kind(), ErrorKind::EndBeforeStart);

    // after / before clamp to the end of the month like `plus` and `minus`.
    let after = Interval::after(&ymd(2017, 1, 31), DurationObject::new().months(1)).unwrap();
    assert_eq!(after.to_iso_date(), "2017-01-31/2017-02-28");
    let before = Interval::before(&ymd(2017, 3, 31), DurationObject::new().months(1)).unwrap();
    assert_eq!(before.to_iso_date(), "2017-02-28/2017-03-31");
    // R 7.8 row 5: a number is milliseconds.
    assert_eq!(
        Interval::after(&jan(1), 1000i64).unwrap().to_iso(),
        "2017-01-01T00:00:00.000Z/2017-01-01T00:00:01.000Z"
    );
    assert!(
        Interval::after(&jan(1), Duration::from_days(0))
            .unwrap()
            .is_empty()
    );
    assert_invalid(
        Interval::after(&jan(1), -1000i64),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2017-01-01T00:00:00.000Z and end=2016-12-31T23:59:59.000Z"
        )),
    );
    assert_invalid(
        Interval::before(&jan(1), Duration::from_days(-1)),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2017-01-02T00:00:00.000Z and end=2017-01-01T00:00:00.000Z"
        )),
    );
    // A duration that cannot be a duration.
    assert!(Interval::after(&jan(1), DurationObject::new().days(f64::NAN)).is_err());
    assert!(Interval::before(&jan(1), DurationObject::new().days(f64::INFINITY)).is_err());
    // Beyond the supported range.
    assert!(Interval::after(&jan(1), DurationObject::new().years(1e9)).is_err());

    // DateTime::until.
    let until = ymd(2017, 2, 13).until(&ymd(2017, 3, 13)).unwrap();
    assert_eq!(
        until.to_iso(),
        "2017-02-13T00:00:00.000Z/2017-03-13T00:00:00.000Z"
    );
    assert_invalid(
        ymd(2017, 3, 13).until(&ymd(2017, 2, 13)),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2017-03-13T00:00:00.000Z and end=2017-02-13T00:00:00.000Z"
        )),
    );
}

#[test]
fn endpoints_keep_their_zones() {
    zones_or_skip!();
    let _guard = common::zoned_ctx_utc();
    let ny = jan(1).set_zone("America/New_York").unwrap();
    assert_invalid(
        Interval::from_date_times(&ny, &utc(2016, 12, 31, 23, 0, 0, 0)),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2016-12-31T19:00:00.000-05:00 and end=2016-12-31T23:00:00.000Z"
        )),
    );
    // 23:00 UTC to 23:00 New York on the same calendar date.
    let late = utc(2017, 1, 1, 23, 0, 0, 0);
    let mixed = iv(
        &late,
        &late.set_zone_keep_local("America/New_York").unwrap(),
    );
    assert_eq!(
        mixed.to_iso(),
        "2017-01-01T23:00:00.000Z/2017-01-01T23:00:00.000-05:00"
    );
    assert_eq!(
        mixed.to_string(),
        "[2017-01-01T23:00:00.000Z – 2017-01-01T23:00:00.000-05:00)"
    );
    assert_eq!(mixed.to_iso_date(), "2017-01-01/2017-01-01");
    assert_eq!(mixed.to_iso_time(), "23:00:00.000Z/23:00:00.000-05:00");
    assert!(mixed.has_same(Unit::Day));
    assert_eq!(mixed.count(Unit::Day).unwrap(), 1);
    assert_eq!(mixed.length(Unit::Hour).unwrap(), 5.0);

    // An empty interval compares its endpoints directly.
    let two = utc(2017, 1, 2, 2, 0, 0, 0);
    let empty = iv(&two, &two.set_zone("America/New_York").unwrap());
    assert!(empty.is_empty());
    assert!(!empty.has_same(Unit::Day));
    assert!(!empty.has_same(Unit::Hour));
    assert!(empty.has_same(Unit::Year));
}

#[test]
fn length_count_has_same() {
    let _guard = common::zoned_ctx_utc();
    // name, interval, length per unit, count per unit, has_same per unit,
    // last_date_time.
    type Row = (
        &'static str,
        Interval,
        [f64; 9],
        [i64; 9],
        [bool; 9],
        &'static str,
    );
    let rows: Vec<Row> = vec![
        (
            "big",
            big(),
            [
                0.20136986301369864,
                0.8166666666666667,
                2.467741935483871,
                10.5,
                73.5,
                1764.0,
                105840.0,
                6350400.0,
                6350400000.0,
            ],
            [1, 1, 3, 12, 74, 1764, 105840, 6350400, 6350400000],
            [true, true, false, false, false, false, false, false, false],
            "2017-03-15T11:59:59.999Z",
        ),
        (
            "day",
            iv(&jan(1), &jan(2)),
            [
                0.0027397260273972603,
                0.011111111111111112,
                0.03225806451612903,
                0.14285714285714285,
                1.0,
                24.0,
                1440.0,
                86400.0,
                86400000.0,
            ],
            [1, 1, 1, 1, 1, 24, 1440, 86400, 86400000],
            [true, true, true, true, true, false, false, false, false],
            "2017-01-01T23:59:59.999Z",
        ),
        (
            // 2017-01-01 is a Sunday: the week of the start began earlier.
            "empty",
            iv(&jan(1), &jan(1)),
            [0.0; 9],
            [0, 0, 0, 1, 0, 0, 0, 0, 0],
            [true; 9],
            "2016-12-31T23:59:59.999Z",
        ),
        (
            "empty at noon",
            iv(&utc(2017, 1, 1, 12, 0, 0, 0), &utc(2017, 1, 1, 12, 0, 0, 0)),
            [0.0; 9],
            [1, 1, 1, 1, 1, 0, 0, 0, 0],
            [true; 9],
            "2017-01-01T11:59:59.999Z",
        ),
        (
            "night",
            iv(&utc(2017, 1, 1, 23, 0, 0, 0), &utc(2017, 1, 2, 1, 0, 0, 0)),
            [
                0.00022831050228310502,
                0.000925925925925926,
                0.002688172043010753,
                0.011904761904761904,
                0.08333333333333333,
                2.0,
                120.0,
                7200.0,
                7200000.0,
            ],
            [1, 1, 1, 2, 2, 2, 120, 7200, 7200000],
            [true, true, true, false, false, false, false, false, false],
            "2017-01-02T00:59:59.999Z",
        ),
        (
            "around new year",
            iv(
                &utc(2016, 12, 31, 23, 59, 59, 999),
                &utc(2017, 1, 1, 0, 0, 0, 1),
            ),
            [
                6.341958396752917e-11,
                2.57201646090535e-10,
                7.467144563918757e-10,
                3.306878306878307e-9,
                2.3148148148148148e-8,
                5.555555555555555e-7,
                0.000033333333333333335,
                0.002,
                2.0,
            ],
            [2, 2, 2, 1, 2, 2, 2, 2, 2],
            [false, false, false, true, false, false, false, false, false],
            "2017-01-01T00:00:00.000Z",
        ),
        (
            "one millisecond",
            iv(&jan(1), &utc(2017, 1, 1, 0, 0, 0, 1)),
            [
                3.1709791983764586e-11,
                1.286008230452675e-10,
                3.7335722819593786e-10,
                1.6534391534391535e-9,
                1.1574074074074074e-8,
                2.7777777777777776e-7,
                0.000016666666666666667,
                0.001,
                1.0,
            ],
            [1; 9],
            [true; 9],
            "2017-01-01T00:00:00.000Z",
        ),
        (
            "leap day",
            iv(
                &utc(2016, 2, 28, 12, 0, 0, 0),
                &utc(2016, 3, 1, 12, 0, 0, 0),
            ),
            [
                0.00546448087431694,
                0.022222222222222223,
                0.06896551724137931,
                0.2857142857142857,
                2.0,
                48.0,
                2880.0,
                172800.0,
                172800000.0,
            ],
            [1, 1, 2, 2, 3, 48, 2880, 172800, 172800000],
            [true, true, false, false, false, false, false, false, false],
            "2016-03-01T11:59:59.999Z",
        ),
        (
            "two decades",
            iv(
                &utc(1999, 12, 31, 18, 0, 0, 0),
                &utc(2021, 6, 15, 6, 30, 0, 0),
            ),
            [
                21.453481735159816,
                85.82989926739927,
                257.4840277777778,
                1119.5029761904761,
                7836.520833333333,
                188076.5,
                11284590.0,
                677075400.0,
                677075400000.0,
            ],
            [
                23,
                87,
                259,
                1121,
                7838,
                188077,
                11284590,
                677075400,
                677075400000,
            ],
            [false; 9],
            "2021-06-15T06:29:59.999Z",
        ),
        (
            "two weeks from a Sunday",
            iv(&ymd(2014, 8, 3), &ymd(2014, 8, 17)),
            [
                0.038356164383561646,
                0.15217391304347827,
                0.45161290322580644,
                2.0,
                14.0,
                336.0,
                20160.0,
                1209600.0,
                1209600000.0,
            ],
            [1, 1, 1, 3, 14, 336, 20160, 1209600, 1209600000],
            [true, true, true, false, false, false, false, false, false],
            "2014-08-16T23:59:59.999Z",
        ),
    ];
    for (name, interval, lengths, counts, same, last) in &rows {
        for (k, unit) in UNITS.iter().enumerate() {
            assert_eq!(
                interval.length(*unit).unwrap(),
                lengths[k],
                "{name}: length in {unit}"
            );
            assert_eq!(
                interval.count(*unit).unwrap(),
                counts[k],
                "{name}: count of {unit}"
            );
            assert_eq!(interval.has_same(*unit), same[k], "{name}: has_same {unit}");
        }
        assert_eq!(interval.last_date_time().unwrap().to_iso(), *last, "{name}");
        // lengths[8] is a whole number of milliseconds.
        assert_eq!(interval.length_millis() as f64, lengths[8], "{name}");
    }

    // R 4B examples in words.
    assert_eq!(iv(&jan(1), &jan(2)).count(Unit::Day).unwrap(), 1);
    assert_eq!(iv(&jan(1), &jan(1)).count(Unit::Day).unwrap(), 0);
}

#[test]
fn count_with_locale_weeks() {
    let _guard = common::zoned_ctx_utc();
    let locale_weeks = StartOfOptions {
        use_locale_weeks: true,
    };
    // R 7.8 row 8: Sunday to Sunday in en-US is two locale weeks, three
    // ISO weeks.
    let week = iv(&ymd(2014, 8, 3), &ymd(2014, 8, 17));
    assert_eq!(week.count_with(Unit::Week, locale_weeks).unwrap(), 2);
    assert_eq!(week.count(Unit::Week).unwrap(), 3);
    assert_eq!(big().count_with(Unit::Week, locale_weeks).unwrap(), 11);
    // The locale of the start decides for both endpoints.
    let gb_start = iv(
        &ymd(2014, 8, 3).set_locale("en-GB"),
        &ymd(2014, 8, 17).set_locale("en-US"),
    );
    assert_eq!(gb_start.count_with(Unit::Week, locale_weeks).unwrap(), 3);
    let us_start = iv(
        &ymd(2014, 8, 3).set_locale("en-US"),
        &ymd(2014, 8, 17).set_locale("en-GB"),
    );
    assert_eq!(us_start.count_with(Unit::Week, locale_weeks).unwrap(), 2);
    // Other units ignore the option.
    assert_eq!(week.count_with(Unit::Day, locale_weeks).unwrap(), 14);
}

#[test]
fn across_a_dst_change() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    let noon = |day: u8| DateTime::local(2017, 3, day, 12, 0, 0, 0).unwrap();
    let dst = iv(&noon(11), &noon(13));
    assert_eq!(
        dst.to_iso(),
        "2017-03-11T12:00:00.000-05:00/2017-03-13T12:00:00.000-04:00"
    );
    let lengths = [
        0.005365909350382464,
        0.021295876755777075,
        0.063257065948856,
        0.281437125748503,
        2.0,
        47.0,
        2820.0,
        169200.0,
        169200000.0,
    ];
    let counts = [1, 1, 1, 2, 3, 47, 2820, 169200, 169200000];
    for (k, unit) in UNITS.iter().enumerate() {
        assert_eq!(dst.length(*unit).unwrap(), lengths[k], "length in {unit}");
        assert_eq!(dst.count(*unit).unwrap(), counts[k], "count of {unit}");
    }
    // Days keep the wall time; 24 hours do not.
    assert_eq!(
        isos(dst.split_by(Duration::from_days(1)).unwrap()),
        [
            "2017-03-11T12:00:00.000-05:00/2017-03-12T12:00:00.000-04:00",
            "2017-03-12T12:00:00.000-04:00/2017-03-13T12:00:00.000-04:00"
        ]
    );
    assert_eq!(
        isos(dst.split_by(Duration::from_hours(24)).unwrap()),
        [
            "2017-03-11T12:00:00.000-05:00/2017-03-12T13:00:00.000-04:00",
            "2017-03-12T13:00:00.000-04:00/2017-03-13T12:00:00.000-04:00"
        ]
    );
    assert_eq!(
        isos(dst.divide_equally(2).unwrap()),
        [
            "2017-03-11T12:00:00.000-05:00/2017-03-12T12:30:00.000-04:00",
            "2017-03-12T12:30:00.000-04:00/2017-03-13T12:00:00.000-04:00"
        ]
    );
}

#[test]
fn predicates() {
    let _guard = common::zoned_ctx_utc();
    let a = iv(&jan(1), &jan(10));
    let b = iv(&jan(5), &jan(15));
    let c = iv(&jan(10), &jan(12));
    let f = iv(&jan(3), &jan(4));

    assert!(a.is_after(&ymd(2016, 12, 31)));
    assert!(!a.is_after(&jan(1)));
    assert!(!a.is_after(&jan(2)));
    assert!(a.is_before(&jan(10)));
    assert!(!a.is_before(&jan(9)));
    assert!(a.is_before(&jan(11)));
    // Half-open.
    assert!(a.contains(&jan(1)));
    assert!(!a.contains(&jan(10)));
    assert!(a.contains(&jan(5)));
    assert!(a.contains(&utc(2017, 1, 9, 23, 59, 59, 999)));
    // An empty interval contains nothing.
    assert!(!iv(&jan(1), &jan(1)).contains(&jan(1)));

    assert!(a.overlaps(&b) && b.overlaps(&a));
    assert!(!a.abuts_start(&b) && !a.abuts_end(&b) && !a.engulfs(&b));
    // Touching intervals.
    assert!(!a.overlaps(&c) && !c.overlaps(&a));
    assert!(a.abuts_start(&c) && !a.abuts_end(&c));
    assert!(c.abuts_end(&a) && !c.abuts_start(&a));
    assert!(!a.engulfs(&c));
    // Nested.
    assert!(a.overlaps(&f) && a.engulfs(&f) && !f.engulfs(&a) && a.engulfs(&a));

    // equals is Luxon's strict check; == compares the instants.
    assert!(a.equals(&iv(&jan(1), &jan(10))));
    assert!(!a.equals(&b));
    let other_locale = iv(&jan(1), &jan(10).set_locale("fr"));
    assert!(!a.equals(&other_locale));
    assert!(a == other_locale);
    assert!(a.equals(&a.map_endpoints(|dt| Ok(dt.to_utc())).unwrap()));
    assert!(a != b);

    let hash = |i: &Interval| {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        i.hash(&mut h);
        h.finish()
    };
    assert_eq!(hash(&a), hash(&other_locale));
    let set: HashSet<Interval> = [a.clone(), other_locale, b.clone()].into_iter().collect();
    assert_eq!(set.len(), 2);
}

#[test]
fn equals_sees_the_zone() {
    zones_or_skip!();
    let _guard = common::zoned_ctx_utc();
    let a = iv(&jan(1), &jan(10));
    let other_zone = iv(&jan(1).set_zone("America/New_York").unwrap(), &jan(10));
    assert!(!a.equals(&other_zone));
    assert!(a == other_zone);
}

#[test]
fn set_and_map_endpoints() {
    let _guard = common::zoned_ctx_utc();
    let a = iv(&jan(1), &jan(10));
    assert_eq!(
        a.set(Some(&jan(5)), None).unwrap().to_iso_date(),
        "2017-01-05/2017-01-10"
    );
    assert_eq!(
        a.set(None, Some(&jan(20))).unwrap().to_iso_date(),
        "2017-01-01/2017-01-20"
    );
    assert_eq!(
        a.set(Some(&jan(2)), Some(&jan(3))).unwrap().to_iso_date(),
        "2017-01-02/2017-01-03"
    );
    assert!(a.set(None, None).unwrap().equals(&a));
    assert_invalid(
        a.set(Some(&jan(11)), None),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2017-01-11T00:00:00.000Z and end=2017-01-10T00:00:00.000Z"
        )),
    );
    assert_invalid(
        a.set(None, Some(&ymd(2016, 1, 1))),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2017-01-01T00:00:00.000Z and end=2016-01-01T00:00:00.000Z"
        )),
    );

    let big = big();
    assert_eq!(
        big.map_endpoints(|dt| dt.plus(Duration::from_hours(2)))
            .unwrap()
            .to_iso(),
        "2017-01-01T02:00:00.000Z/2017-03-15T14:00:00.000Z"
    );
    assert_eq!(
        big.map_endpoints(|dt| dt.start_of(Unit::Month))
            .unwrap()
            .to_iso(),
        "2017-01-01T00:00:00.000Z/2017-03-01T00:00:00.000Z"
    );
    // The mapped endpoints may end up reversed; the callback may fail.
    let start = big.start().clone();
    assert_invalid(
        big.map_endpoints(|dt| {
            if dt == &start {
                dt.plus(DurationObject::new().years(1))
            } else {
                Ok(dt.clone())
            }
        }),
        "end before start",
        Some(&format!(
            "{END_BEFORE_START}start=2018-01-01T00:00:00.000Z and end=2017-03-15T12:00:00.000Z"
        )),
    );
    assert!(big.map_endpoints(|_| DateTime::from_iso("nope")).is_err());
}

#[test]
fn to_duration() {
    let _guard = common::zoned_ctx_utc();
    let big = big();
    let d = big.to_duration(Unit::Millisecond).unwrap();
    assert_eq!(d.milliseconds(), 6350400000.0);
    assert_eq!(big.to_duration(Unit::Day).unwrap().days(), 73.5);
    let d = big
        .to_duration(Unit::Month | Unit::Day | Unit::Hour)
        .unwrap();
    assert_eq!((d.months(), d.days(), d.hours()), (2.0, 14.0, 12.0));
    assert!(!d.has(Unit::Year));
    let units: UnitSet = Unit::Year | Unit::Month | Unit::Day | Unit::Hour | Unit::Minute;
    let d = big.to_duration(units).unwrap();
    assert_eq!(
        (d.years(), d.months(), d.days(), d.hours(), d.minutes()),
        (0.0, 2.0, 14.0, 12.0, 0.0)
    );
    assert!(d.has(Unit::Year));
    let long = iv(
        &utc(1999, 12, 31, 18, 0, 0, 0),
        &utc(2021, 6, 15, 6, 30, 0, 0),
    );
    let d = long.to_duration(units).unwrap();
    assert_eq!(
        (d.years(), d.months(), d.days(), d.hours(), d.minutes()),
        (21.0, 5.0, 14.0, 12.0, 30.0)
    );
    let d = iv(&jan(1), &jan(1)).to_duration(Unit::Hour).unwrap();
    assert_eq!(d.hours(), 0.0);
}

#[test]
fn intersection_union() {
    let _guard = common::zoned_ctx_utc();
    let a = iv(&jan(1), &jan(10));
    let b = iv(&jan(5), &jan(15));
    let c = iv(&jan(10), &jan(12));
    let e = iv(&ymd(2017, 2, 1), &ymd(2017, 2, 2));
    let f = iv(&jan(3), &jan(4));

    assert_eq!(
        a.intersection(&b).unwrap().to_iso_date(),
        "2017-01-05/2017-01-10"
    );
    assert_eq!(
        a.intersection(&f).unwrap().to_iso_date(),
        "2017-01-03/2017-01-04"
    );
    // R 7.8 row 2: abutting intervals do not intersect.
    assert!(a.intersection(&c).is_none());
    assert!(c.intersection(&a).is_none());
    assert!(a.intersection(&e).is_none());
    // An empty interval intersects nothing, not even itself.
    let empty = iv(&jan(3), &jan(3));
    assert!(a.intersection(&empty).is_none());
    assert!(empty.intersection(&empty).is_none());

    assert_eq!(a.union(&b).to_iso_date(), "2017-01-01/2017-01-15");
    assert_eq!(a.union(&c).to_iso_date(), "2017-01-01/2017-01-12");
    assert_eq!(a.union(&f).to_iso_date(), "2017-01-01/2017-01-10");
    // R 7.8 row 3: the gap is filled.
    assert_eq!(a.union(&e).to_iso_date(), "2017-01-01/2017-02-02");
    assert_eq!(e.union(&a).to_iso_date(), "2017-01-01/2017-02-02");
}

#[test]
fn merge_xor_difference() {
    let _guard = common::zoned_ctx_utc();
    let a = iv(&jan(1), &jan(10));
    let b = iv(&jan(5), &jan(15));
    let c = iv(&jan(10), &jan(12));
    let c3 = iv(&jan(3), &jan(12));
    let e = iv(&ymd(2017, 2, 1), &ymd(2017, 2, 2));
    let f = iv(&jan(3), &jan(4));
    let at = |day: u8| iv(&jan(day), &jan(day));

    // R 7.8 row 4.
    let input = [e.clone(), b.clone(), a.clone(), c.clone()];
    assert_eq!(
        dates(&Interval::merge(&input)),
        ["2017-01-01/2017-01-15", "2017-02-01/2017-02-02"]
    );
    // Quirk 12, fixed: the caller's slice is not reordered.
    assert_eq!(
        dates(&input),
        dates(&[e.clone(), b.clone(), a.clone(), c.clone()])
    );
    assert!(Interval::merge(&[]).is_empty());
    assert_eq!(
        dates(&Interval::merge(std::slice::from_ref(&a))),
        ["2017-01-01/2017-01-10"]
    );
    assert_eq!(
        dates(&Interval::merge(&[f.clone(), a.clone(), f.clone()])),
        ["2017-01-01/2017-01-10"]
    );
    // Empty intervals: one at the start of `a` sorts after it and stays,
    // as in Luxon; one at its end is absorbed only when it comes next.
    assert_eq!(
        dates(&Interval::merge(&[a.clone(), at(1), at(10), at(20)])),
        [
            "2017-01-01/2017-01-10",
            "2017-01-01/2017-01-01",
            "2017-01-10/2017-01-10",
            "2017-01-20/2017-01-20"
        ]
    );

    assert_eq!(
        dates(&Interval::xor(&[a.clone(), b.clone()])),
        ["2017-01-01/2017-01-05", "2017-01-10/2017-01-15"]
    );
    assert_eq!(
        dates(&Interval::xor(&[a.clone(), b.clone(), c3])),
        ["2017-01-01/2017-01-03", "2017-01-12/2017-01-15"]
    );
    assert_eq!(
        dates(&Interval::xor(std::slice::from_ref(&a))),
        ["2017-01-01/2017-01-10"]
    );
    assert!(Interval::xor(&[]).is_empty());
    assert!(Interval::xor(&[a.clone(), a.clone()]).is_empty());
    assert_eq!(
        dates(&Interval::xor(&[a.clone(), c.clone()])),
        ["2017-01-01/2017-01-12"]
    );
    assert_eq!(
        dates(&Interval::xor(&[c.clone(), a.clone()])),
        ["2017-01-01/2017-01-12"]
    );
    assert_eq!(
        dates(&Interval::xor(&[a.clone(), f.clone(), e.clone()])),
        [
            "2017-01-01/2017-01-03",
            "2017-01-04/2017-01-10",
            "2017-02-01/2017-02-02"
        ]
    );
    assert_eq!(
        dates(&Interval::xor(&[a.clone(), at(3)])),
        ["2017-01-01/2017-01-10"]
    );

    assert_eq!(
        dates(&a.difference(std::slice::from_ref(&b))),
        ["2017-01-01/2017-01-05"]
    );
    assert_eq!(
        dates(&a.difference(std::slice::from_ref(&f))),
        ["2017-01-01/2017-01-03", "2017-01-04/2017-01-10"]
    );
    assert_eq!(dates(&a.difference(&[])), ["2017-01-01/2017-01-10"]);
    assert!(a.difference(std::slice::from_ref(&a)).is_empty());
    assert_eq!(
        dates(&a.difference(&[b.clone(), f.clone()])),
        ["2017-01-01/2017-01-03", "2017-01-04/2017-01-05"]
    );
    assert_eq!(dates(&a.difference(&[e])), ["2017-01-01/2017-01-10"]);
    assert_eq!(dates(&a.difference(&[c])), ["2017-01-01/2017-01-10"]);
    assert!(f.difference(std::slice::from_ref(&a)).is_empty());
    assert_eq!(
        dates(&a.difference(&[iv(&jan(1), &jan(2)), iv(&jan(9), &jan(20))])),
        ["2017-01-02/2017-01-09"]
    );
}

/// The set operations against a brute-force model: intervals on a small
/// integer timeline (milliseconds from an origin), coverage counted per
/// unit cell.
#[test]
fn set_operations_match_a_model() {
    let _guard = common::zoned_ctx_utc();
    const SPAN: i64 = 24;
    let origin = ymd(2020, 1, 1);
    let at = |t: i64| origin.plus(t).unwrap();
    let pos = |dt: &DateTime| dt.to_millis() - origin.to_millis();
    // The cells `[t, t + 1)` an interval list covers, with multiplicity.
    let coverage = |list: &[Interval]| -> Vec<u32> {
        let mut cells = vec![0u32; SPAN as usize];
        for i in list {
            for t in pos(i.start())..pos(i.end()) {
                cells[t as usize] += 1;
            }
        }
        cells
    };
    let covered =
        |list: &[Interval]| -> Vec<bool> { coverage(list).into_iter().map(|n| n > 0).collect() };

    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let iterations = (common::iters() / 4).max(500);
    for iteration in 0..iterations {
        let ctx = format!("seed {seed:#x}, iteration {iteration}");
        let n = rng.below(6);
        let mut list: Vec<Interval> = Vec::with_capacity(n);
        for _ in 0..n {
            let s = rng.range_i64(0, SPAN);
            // Empty intervals take part too.
            let e = rng.range_i64(s, SPAN);
            list.push(iv(&at(s), &at(e)));
        }
        let cells = coverage(&list);

        // merge: sorted by start, covers exactly the union; without empty
        // inputs the pieces are also disjoint and do not touch.
        let merged = Interval::merge(&list);
        assert_eq!(
            covered(&merged),
            cells.iter().map(|n| *n > 0).collect::<Vec<_>>(),
            "merge, {ctx}: {list:?} -> {merged:?}"
        );
        assert!(
            merged.windows(2).all(|w| w[0].start() <= w[1].start()),
            "merge order, {ctx}: {merged:?}"
        );
        if list.iter().all(|i| !i.is_empty()) {
            assert!(
                merged.windows(2).all(|w| w[0].end() < w[1].start()),
                "merge is minimal, {ctx}: {list:?} -> {merged:?}"
            );
            assert!(merged.iter().all(|i| !i.is_empty()), "{ctx}");
        }

        // xor: the cells covered exactly once, as disjoint sorted pieces.
        let xor = Interval::xor(&list);
        assert_eq!(
            coverage(&xor),
            cells.iter().map(|n| u32::from(*n == 1)).collect::<Vec<_>>(),
            "xor, {ctx}: {list:?} -> {xor:?}"
        );
        assert!(
            xor.windows(2).all(|w| w[0].end() < w[1].start()),
            "xor is minimal, {ctx}: {xor:?}"
        );
        assert!(xor.iter().all(|i| !i.is_empty()), "{ctx}");

        if let Some((first, others)) = list.split_first() {
            // difference: the cells of the first that no other covers.
            let diff = first.difference(others);
            let others_cells = coverage(others);
            let own = coverage(std::slice::from_ref(first));
            let expected: Vec<u32> = own
                .iter()
                .zip(&others_cells)
                .map(|(mine, theirs)| u32::from(*mine > 0 && *theirs == 0))
                .collect();
            assert_eq!(coverage(&diff), expected, "difference, {ctx}: {list:?}");
            assert!(
                diff.iter().all(|i| !i.is_empty() && first.engulfs(i)),
                "{ctx}"
            );

            if let Some(second) = others.first() {
                // intersection and union of a pair.
                let both: Vec<u32> = own
                    .iter()
                    .zip(coverage(std::slice::from_ref(second)))
                    .map(|(a, b)| u32::from(*a > 0 && b > 0))
                    .collect();
                let got = first.intersection(second);
                assert_eq!(
                    coverage(got.as_slice()),
                    both,
                    "intersection, {ctx}: {first:?} {second:?}"
                );
                // (`overlaps` is also true for an empty interval strictly
                // inside the other, which has nothing to share.)
                if !first.is_empty() && !second.is_empty() {
                    assert_eq!(got.is_some(), first.overlaps(second), "{ctx}");
                }
                assert_eq!(first.overlaps(second), second.overlaps(first), "{ctx}");

                let union = first.union(second);
                let lo = pos(first.start()).min(pos(second.start()));
                let hi = pos(first.end()).max(pos(second.end()));
                assert_eq!((pos(union.start()), pos(union.end())), (lo, hi), "{ctx}");
                assert!(union.engulfs(first) && union.engulfs(second), "{ctx}");
                assert_eq!(
                    first.abuts_start(second),
                    pos(first.end()) == pos(second.start()),
                    "{ctx}"
                );
                assert_eq!(first.abuts_start(second), second.abuts_end(first), "{ctx}");
            }

            // split_at: the pieces tile the interval, in order, cut at the
            // inner points.
            let cuts: Vec<DateTime> = (0..rng.below(5))
                .map(|_| at(rng.range_i64(0, SPAN)))
                .collect();
            let pieces = first.split_at(&cuts);
            if first.is_empty() {
                assert!(pieces.is_empty(), "{ctx}");
            } else {
                assert_eq!(pieces.first().unwrap().start(), first.start(), "{ctx}");
                assert_eq!(pieces.last().unwrap().end(), first.end(), "{ctx}");
                assert!(
                    pieces.windows(2).all(|w| w[0].end() == w[1].start()),
                    "{ctx}"
                );
                let inner = cuts.iter().filter(|c| first.contains(c)).count();
                assert_eq!(pieces.len(), inner + 1, "{ctx}: {first:?} at {cuts:?}");
            }
        }
    }
}

#[test]
fn split_at() {
    let _guard = common::zoned_ctx_utc();
    let big = big();
    // R 4B: an instant outside is ignored, the order does not matter.
    assert_eq!(
        isos(big.split_at(&[ymd(2017, 2, 1), ymd(2016, 1, 1), ymd(2017, 1, 15)])),
        [
            "2017-01-01T00:00:00.000Z/2017-01-15T00:00:00.000Z",
            "2017-01-15T00:00:00.000Z/2017-02-01T00:00:00.000Z",
            "2017-02-01T00:00:00.000Z/2017-03-15T12:00:00.000Z"
        ]
    );
    assert_eq!(
        isos(big.split_at(&[])),
        ["2017-01-01T00:00:00.000Z/2017-03-15T12:00:00.000Z"]
    );
    // The start is inside the interval: an empty first piece, as in Luxon.
    assert_eq!(
        isos(big.split_at(&[ymd(2017, 1, 1)])),
        [
            "2017-01-01T00:00:00.000Z/2017-01-01T00:00:00.000Z",
            "2017-01-01T00:00:00.000Z/2017-03-15T12:00:00.000Z"
        ]
    );
    // The end is not.
    assert_eq!(
        isos(big.split_at(&[utc(2017, 3, 15, 12, 0, 0, 0)])),
        ["2017-01-01T00:00:00.000Z/2017-03-15T12:00:00.000Z"]
    );
    assert_eq!(
        isos(big.split_at(&[ymd(2017, 2, 1), ymd(2017, 2, 1)])),
        [
            "2017-01-01T00:00:00.000Z/2017-02-01T00:00:00.000Z",
            "2017-02-01T00:00:00.000Z/2017-02-01T00:00:00.000Z",
            "2017-02-01T00:00:00.000Z/2017-03-15T12:00:00.000Z"
        ]
    );
    assert!(iv(&jan(1), &jan(1)).split_at(&[jan(1)]).is_empty());
}

#[test]
fn split_by() {
    let _guard = common::zoned_ctx_utc();
    let split = |i: &Interval, d: DurationObject| isos(i.split_by(d).unwrap());
    // R 4B: multiples are taken from the original start.
    assert_eq!(
        split(
            &iv(&ymd(2017, 1, 31), &ymd(2017, 5, 1)),
            DurationObject::new().months(1)
        ),
        [
            "2017-01-31T00:00:00.000Z/2017-02-28T00:00:00.000Z",
            "2017-02-28T00:00:00.000Z/2017-03-31T00:00:00.000Z",
            "2017-03-31T00:00:00.000Z/2017-04-30T00:00:00.000Z",
            "2017-04-30T00:00:00.000Z/2017-05-01T00:00:00.000Z"
        ]
    );
    assert_eq!(
        split(
            &iv(&ymd(2016, 2, 29), &ymd(2020, 3, 1)),
            DurationObject::new().years(1)
        ),
        [
            "2016-02-29T00:00:00.000Z/2017-02-28T00:00:00.000Z",
            "2017-02-28T00:00:00.000Z/2018-02-28T00:00:00.000Z",
            "2018-02-28T00:00:00.000Z/2019-02-28T00:00:00.000Z",
            "2019-02-28T00:00:00.000Z/2020-02-29T00:00:00.000Z",
            "2020-02-29T00:00:00.000Z/2020-03-01T00:00:00.000Z"
        ]
    );
    assert_eq!(
        split(&big(), DurationObject::new().weeks(3)),
        [
            "2017-01-01T00:00:00.000Z/2017-01-22T00:00:00.000Z",
            "2017-01-22T00:00:00.000Z/2017-02-12T00:00:00.000Z",
            "2017-02-12T00:00:00.000Z/2017-03-05T00:00:00.000Z",
            "2017-03-05T00:00:00.000Z/2017-03-15T12:00:00.000Z"
        ]
    );
    assert_eq!(
        split(&big(), DurationObject::new().months(1).days(1)),
        [
            "2017-01-01T00:00:00.000Z/2017-02-02T00:00:00.000Z",
            "2017-02-02T00:00:00.000Z/2017-03-03T00:00:00.000Z",
            "2017-03-03T00:00:00.000Z/2017-03-15T12:00:00.000Z"
        ]
    );
    let day = iv(&jan(1), &jan(2));
    assert_eq!(
        split(&day, DurationObject::new().hours(7).minutes(30)),
        [
            "2017-01-01T00:00:00.000Z/2017-01-01T07:30:00.000Z",
            "2017-01-01T07:30:00.000Z/2017-01-01T15:00:00.000Z",
            "2017-01-01T15:00:00.000Z/2017-01-01T22:30:00.000Z",
            "2017-01-01T22:30:00.000Z/2017-01-02T00:00:00.000Z"
        ]
    );
    let whole = ["2017-01-01T00:00:00.000Z/2017-01-02T00:00:00.000Z"];
    assert_eq!(split(&day, DurationObject::new().days(2)), whole);
    assert_eq!(split(&day, DurationObject::new().days(1)), whole);

    // Milliseconds, whole and fractional (the sum is cut to whole
    // milliseconds).
    let ten = iv(&jan(1), &utc(2017, 1, 1, 0, 0, 0, 10));
    let ends = |it: xtime::SplitBy| -> Vec<i64> {
        it.map(|p| p.end().to_millis() - jan(1).to_millis())
            .collect()
    };
    assert_eq!(ends(ten.split_by(3i64).unwrap()), [3, 6, 9, 10]);
    assert_eq!(
        ends(
            ten.split_by(DurationObject::new().milliseconds(2.5))
                .unwrap()
        ),
        [2, 5, 7, 10]
    );

    // R 7.8 row 6 and friends: nothing to yield.
    assert_eq!(day.split_by(Duration::from_days(0)).unwrap().count(), 0);
    assert_eq!(
        day.split_by(DurationObject::new().hours(1).minutes(-60))
            .unwrap()
            .count(),
        0
    );
    assert_eq!(
        iv(&jan(1), &jan(1))
            .split_by(Duration::from_days(1))
            .unwrap()
            .count(),
        0
    );
    // An empty interval yields nothing even for a backwards duration.
    assert_eq!(
        iv(&jan(1), &jan(1))
            .split_by(Duration::from_days(-1))
            .unwrap()
            .count(),
        0
    );
    assert!(day.split_by(DurationObject::new().days(f64::NAN)).is_err());
}

/// Luxon loops forever on these; xtime refuses or ends.
#[test]
fn split_by_always_ends() {
    let _guard = common::zoned_ctx_utc();
    let day = iv(&jan(1), &jan(2));
    // Backwards from the first step.
    for d in [
        DurationObject::new().days(-1),
        DurationObject::new().milliseconds(-1),
        DurationObject::new().months(-1).days(1),
        // Forward as a plain sum of milliseconds, backwards on the calendar.
        DurationObject::new().months(1).days(-31),
        // Less than a millisecond: the first step does not move.
        DurationObject::new().milliseconds(0.25),
    ] {
        let e = common::assert_err_kind(
            day.split_by(d).map(|it| it.count()),
            ErrorKind::InvalidArgument,
        );
        assert_eq!(e.reason(), "the duration does not advance the interval");
    }

    // A mixed-sign duration whose later multiples go backwards: the first
    // step reaches January 3, the second falls back to January 2. The rest
    // of the interval is the last piece.
    let quarter = iv(&ymd(2017, 1, 1), &ymd(2017, 4, 1));
    let pieces: Vec<Interval> = quarter
        .split_by(DurationObject::new().months(1).days(-29))
        .unwrap()
        .collect();
    assert_eq!(
        isos(pieces.clone()),
        [
            "2017-01-01T00:00:00.000Z/2017-01-03T00:00:00.000Z",
            "2017-01-03T00:00:00.000Z/2017-04-01T00:00:00.000Z"
        ]
    );

    // Whatever the duration, the pieces tile the interval and each one
    // moves forward.
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for iteration in 0..2000 {
        let start = ymd(2016, 1, 1)
            .plus(rng.range_i64(0, 400 * 86_400_000))
            .unwrap();
        let interval = Interval::after(&start, rng.range_i64(0, 90 * 86_400_000)).unwrap();
        let d = DurationObject::new()
            .months(rng.range_i64(-2, 3) as f64)
            .days(rng.range_i64(-40, 41) as f64)
            .hours(rng.range_i64(-30, 31) as f64 / 2.0);
        let Ok(it) = interval.split_by(d) else {
            continue;
        };
        let mut cursor = interval.start().clone();
        let mut n = 0usize;
        for piece in it {
            n += 1;
            assert!(
                n <= 200_000,
                "seed {seed:#x}, iteration {iteration}: endless"
            );
            assert_eq!(
                piece.start(),
                &cursor,
                "seed {seed:#x}, iteration {iteration}"
            );
            assert!(
                piece.end() > piece.start(),
                "seed {seed:#x}, iteration {iteration}: {piece:?} of {interval:?} by {d:?}"
            );
            cursor = piece.end().clone();
        }
        // Nothing is yielded for an empty interval or a zero-length step.
        if n > 0 {
            assert_eq!(
                &cursor,
                interval.end(),
                "seed {seed:#x}, iteration {iteration}"
            );
        }
    }
}

#[test]
fn split_is_lazy_and_safe_at_the_limits() {
    let _guard = common::zoned_ctx_utc();
    // The whole supported range in one-millisecond pieces: 1.7e16 of them.
    // Taking a few costs nothing.
    let min = DateTime::from_millis(-8_640_000_000_000_000).unwrap();
    let max = DateTime::from_millis(8_640_000_000_000_000).unwrap();
    let all = iv(&min, &max);
    let mut it = all.split_by(1i64).unwrap();
    let first = it.next().unwrap();
    assert_eq!(first.length_millis(), 1);
    assert_eq!(
        it.nth(1000).unwrap().end().to_millis(),
        -8_640_000_000_000_000 + 1002
    );
    let cloned = it.clone();
    assert_eq!(cloned.take(3).count(), 3);

    assert_eq!(all.length_millis(), 17_280_000_000_000_000);
    assert_eq!(
        all.count(Unit::Millisecond).unwrap(),
        17_280_000_000_000_000
    );
    assert_eq!(all.length(Unit::Millisecond).unwrap(), 1.728e16);
    // The start of the first year is before the supported range (Luxon
    // answers NaN).
    assert!(all.count(Unit::Year).is_err());
    let halves: Vec<Interval> = all.divide_equally(2).unwrap().collect();
    assert_eq!(halves.len(), 2);
    assert_eq!(halves[0].end().to_millis(), 0);
    assert_eq!(halves[1].end(), &max);
    // u32::MAX parts: lazy as well.
    let mut parts = all.divide_equally(u32::MAX).unwrap();
    assert!(parts.next().unwrap().length_millis() > 0);
    assert!(parts.nth(10).is_some());

    // A step that passes the end of the supported range is clipped.
    let late = iv(&max.minus(1500i64).unwrap(), &max);
    let ends: Vec<i64> = late
        .split_by(1000i64)
        .unwrap()
        .map(|p| p.end().to_millis() - late.start().to_millis())
        .collect();
    assert_eq!(ends, [1000, 1500]);
    let pieces: Vec<Interval> = late
        .split_by(DurationObject::new().years(1))
        .unwrap()
        .collect();
    assert_eq!(pieces.len(), 1);
    assert!(pieces[0].equals(&late));
    // The measures do not fail there either.
    assert_eq!(late.count(Unit::Second).unwrap(), 2);
    // The last year ends beyond the supported range, so nothing shares it
    // (`DateTime::has_same`, as in Luxon).
    assert!(!late.has_same(Unit::Year));
    assert!(iv(&min, &min).last_date_time().is_err());
    assert!(iv(&min, &min).has_same(Unit::Millisecond));
    let first_ms = iv(&min, &min.plus(1i64).unwrap());
    assert!(first_ms.has_same(Unit::Day));
    // The year of the minimum starts before the supported range.
    assert!(!first_ms.has_same(Unit::Year));

    // A fused iterator stays finished.
    let mut done = iv(&jan(1), &jan(2))
        .split_by(Duration::from_days(1))
        .unwrap();
    assert!(done.next().is_some());
    assert!(done.next().is_none());
    assert!(done.next().is_none());
}

#[test]
fn divide_equally() {
    let _guard = common::zoned_ctx_utc();
    let ten = iv(&jan(1), &utc(2017, 1, 1, 0, 0, 0, 10));
    let ends = |i: &Interval, parts: u32| -> Vec<i64> {
        i.divide_equally(parts)
            .unwrap()
            .map(|p| p.end().to_millis() - i.start().to_millis())
            .collect()
    };
    // Luxon: length / n milliseconds per step, sums cut to whole
    // milliseconds, at most n pieces.
    assert_eq!(ends(&ten, 1), [10]);
    assert_eq!(ends(&ten, 2), [5, 10]);
    assert_eq!(ends(&ten, 3), [3, 6, 10]);
    assert_eq!(ends(&ten, 4), [2, 5, 7, 10]);
    assert_eq!(ends(&ten, 5), [2, 4, 6, 8, 10]);
    assert_eq!(ends(&ten, 7), [1, 2, 4, 5, 7, 8, 10]);
    assert_eq!(ends(&ten, 10), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    // More parts than milliseconds: some pieces are empty, as in Luxon.
    assert_eq!(ends(&ten, 12), [0, 1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 10]);
    assert_eq!(
        ends(&ten, 20),
        [0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10]
    );
    assert_eq!(
        ends(&iv(&jan(1), &utc(2017, 1, 1, 0, 0, 0, 1)), 3),
        [0, 0, 1]
    );
    assert_eq!(
        ends(&iv(&jan(1), &utc(2017, 1, 1, 0, 0, 0, 2)), 5),
        [0, 0, 1, 1, 2]
    );
    // Consecutive pieces touch.
    let pieces: Vec<Interval> = ten.divide_equally(12).unwrap().collect();
    assert!(pieces.windows(2).all(|w| w[0].end() == w[1].start()));

    assert_eq!(
        isos(big().divide_equally(4).unwrap()),
        [
            "2017-01-01T00:00:00.000Z/2017-01-19T09:00:00.000Z",
            "2017-01-19T09:00:00.000Z/2017-02-06T18:00:00.000Z",
            "2017-02-06T18:00:00.000Z/2017-02-25T03:00:00.000Z",
            "2017-02-25T03:00:00.000Z/2017-03-15T12:00:00.000Z"
        ]
    );
    let empty = iv(&jan(1), &jan(1));
    assert_eq!(empty.divide_equally(3).unwrap().count(), 0);
    // Luxon throws InvalidArgumentError with these messages.
    let e = common::assert_err_kind(
        ten.divide_equally(0).map(|it| it.count()),
        ErrorKind::InvalidArgument,
    );
    assert_eq!(e.reason(), "Invalid unit value Infinity");
    let e = common::assert_err_kind(
        empty.divide_equally(0).map(|it| it.count()),
        ErrorKind::InvalidArgument,
    );
    assert_eq!(e.reason(), "Invalid unit value NaN");
}

// ---------------------------------------------------------------------
// Review findings (docs/review/duration-interval-info.md)

/// Finding 8: `SplitBy` reports a size hint.
#[test]
fn split_by_size_hint() {
    let day = iv(&jan(1), &jan(2));
    let mut hours = day.split_by(Duration::from_hours(1)).unwrap();
    // At least one piece; at most one per millisecond of the interval.
    assert_eq!(hours.size_hint(), (1, Some(86_400_000)));
    hours.next();
    assert_eq!(hours.size_hint(), (1, Some(82_800_000)));
    assert_eq!(hours.by_ref().count(), 23);
    assert_eq!(hours.size_hint(), (0, Some(0)));

    let mut parts = day.divide_equally(4).unwrap();
    assert_eq!(parts.size_hint(), (1, Some(4)));
    parts.next();
    assert_eq!(parts.size_hint(), (1, Some(3)));
    assert_eq!(parts.by_ref().count(), 3);
    assert_eq!(parts.size_hint(), (0, Some(0)));

    let empty = iv(&jan(1), &jan(1));
    assert_eq!(
        empty.split_by(Duration::from_hours(1)).unwrap().size_hint(),
        (0, Some(0))
    );
    assert_eq!(
        day.split_by(Duration::from_hours(0)).unwrap().size_hint(),
        (0, Some(0))
    );
    // The hint is honest for a split that would have 1.7e13 pieces.
    let long = iv(&ymd(1500, 1, 1), &ymd(2040, 1, 1));
    let (low, high) = long.split_by(1i64).unwrap().size_hint();
    assert_eq!(low, 1);
    assert!(high.unwrap() > 10_000_000_000_000);
}

/// Finding 5: piece boundaries are whole milliseconds. Luxon keeps the
/// fraction (`0:0.5, 0.5:1, 1:1.5, 1.5:2` for the first case, four pieces
/// for the second, ends at 3.33 and 6.67 for the third).
#[test]
fn fractional_millisecond_pieces_are_cut() {
    let start = jan(1);
    let two = Interval::after(&start, 2i64).unwrap();
    let ends: Vec<(i64, i64)> = two
        .divide_equally(4)
        .unwrap()
        .map(|p| {
            (
                p.start().to_millis() - start.to_millis(),
                p.end().to_millis() - start.to_millis(),
            )
        })
        .collect();
    assert_eq!(ends, [(0, 0), (0, 1), (1, 1), (1, 2)]);
    let e = two
        .split_by(DurationObject::new().milliseconds(0.6))
        .map(|it| it.count())
        .unwrap_err();
    assert_eq!(e.kind(), ErrorKind::InvalidArgument);
    assert_eq!(e.reason(), "the duration does not advance the interval");
    let ten = Interval::after(&start, 10i64).unwrap();
    let ends: Vec<i64> = ten
        .divide_equally(3)
        .unwrap()
        .map(|p| p.end().to_millis() - start.to_millis())
        .collect();
    assert_eq!(ends, [3, 6, 10]);
    // A step with a fraction above one millisecond is cut at each boundary.
    let ends: Vec<i64> = ten
        .split_by(DurationObject::new().milliseconds(2.5))
        .unwrap()
        .map(|p| p.end().to_millis() - start.to_millis())
        .collect();
    assert_eq!(ends, [2, 5, 7, 10]);
}

/// Finding 1: values of Luxon master (f427515); the published 3.7.2
/// release answers `true` for an empty interval whatever its endpoints.
#[test]
fn has_same_on_an_empty_interval_compares_the_endpoints() {
    let a = DateTime::from_iso_with(
        "2023-01-01T10:15:00.000+00:00",
        &xtime::DateTimeOptions::new().zone("UTC+2"),
    )
    .unwrap();
    let b = a.set_zone("UTC+1").unwrap();
    let empty = iv(&a, &b);
    assert!(empty.is_empty());
    assert!(!empty.has_same(Unit::Hour));
    assert!(empty.has_same(Unit::Day));
}
