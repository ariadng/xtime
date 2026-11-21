// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Regression tests for the findings of the core review
//! (`docs/review/datetime-core.md`). Each test names its finding and fails
//! on the code as it was before the fix.
//!
//! Luxon values quoted here are those of the project's oracle, Luxon
//! master at commit f427515 (after 3.7.2, unreleased); see
//! `docs/plan/deviations.md`, "Luxon reference version".

#[macro_use]
mod common;
mod datetime_support;

use datetime_support::*;
use std::sync::Arc;
use std::time::{Duration as StdDuration, UNIX_EPOCH};
use xtime::{
    DateObject, DateTime, DateTimeOptions, Disambiguation, ErrorKind, Settings, SettingsGuard,
    SettingsOverride, TimeZone, Unit, Zone, ZoneKind,
};

fn policy(d: Disambiguation) -> SettingsGuard {
    Settings::scoped(SettingsOverride::new().disambiguation(d))
}

const ALL_POLICIES: [Disambiguation; 4] = [
    Disambiguation::Earlier,
    Disambiguation::Later,
    Disambiguation::Reject,
    Disambiguation::LuxonCompat,
];

/// A zone with three offsets in one year, so that a value can have an
/// offset that neither occurrence of a repeated local time has:
/// +03:00 until March, then +01:00, +02:00 from June, and back to +01:00
/// on 1 October at 02:00 (01:00 to 02:00 occurs twice).
fn three_offsets() -> TimeZone {
    TimeZone::custom(Arc::new(TableZone {
        name: "Test/Three",
        initial: 3 * 3600,
        transitions: vec![
            (utc_ms(2020, 3, 1, 0, 0), 3600),
            (utc_ms(2020, 6, 1, 0, 0), 2 * 3600),
            (utc_ms(2020, 10, 1, 0, 0), 3600),
        ],
    }))
}

/// America/Sao_Paulo on 16 April 1950: at 01:00 the clocks went back to
/// 00:00, so the day has two midnights.
fn sao_paulo_1950() -> TimeZone {
    TimeZone::custom(Arc::new(TableZone {
        name: "Test/Sao_Paulo_1950",
        initial: -2 * 3600,
        transitions: vec![(utc_ms(1950, 4, 16, 3, 0), -3 * 3600)],
    }))
}

/// A zone whose clocks jump from 23:30 to 00:30: midnight is skipped, and
/// the gap does not start at midnight.
fn skipped_midnight() -> TimeZone {
    TimeZone::custom(Arc::new(TableZone {
        name: "Test/Skipped_Midnight",
        initial: 0,
        transitions: vec![(utc_ms(1999, 12, 31, 23, 30), 3600)],
    }))
}

// ---------------------------------------------------------------------
// Finding 2: `Disambiguation::Reject` and `Later` in set, plus, minus and
// set_zone_keep_local
// ---------------------------------------------------------------------

/// The reviewer's reproducers, for the model zone and the real one.
fn reject_rows(ny: &TimeZone) {
    let utc = TimeZone::UTC;
    // Into the gap of 2017-03-12 (02:00 to 03:00 does not exist).
    let day_before = at(ny, 2017, 3, 11, 2, 30);
    let noon = at(ny, 2017, 3, 12, 12, 0);
    let utc_gap = at(&utc, 2017, 3, 12, 2, 30);
    // Onto the overlap of 2017-11-05 (01:00 to 02:00 occurs twice).
    let utc_overlap = at(&utc, 2017, 11, 5, 1, 30);
    let fall_noon = at(ny, 2017, 11, 5, 12, 0);
    let summer = at(ny, 2017, 11, 4, 1, 30);
    let into_gap = obj().hour(2).minute(30);
    let into_overlap = obj().hour(1).minute(30);

    // The default is what it always was.
    for d in [Disambiguation::Earlier, Disambiguation::LuxonCompat] {
        let _p = policy(d);
        let moved = "2017-03-12T03:30:00.000-04:00";
        assert_eq!(iso_r(day_before.plus(dur().days(1))), moved, "{d:?}");
        assert!(day_before.plus(dur().days(1)).unwrap().was_hole());
        assert_eq!(iso_r(noon.set(into_gap)), moved, "{d:?}");
        assert_eq!(iso_r(noon.set_checked(into_gap)), moved, "{d:?}");
        assert_eq!(iso_r(utc_gap.set_zone_keep_local(ny)), moved, "{d:?}");
        assert_eq!(
            iso_r(utc_overlap.set_zone_keep_local(ny)),
            "2017-11-05T01:30:00.000-04:00",
            "{d:?}"
        );
    }

    // Reject: a local time that does not exist is refused.
    {
        let _p = policy(Disambiguation::Reject);
        for r in [
            day_before.plus(dur().days(1)),
            at(ny, 2017, 3, 13, 2, 30).minus(dur().days(1)),
            at(ny, 2017, 2, 12, 2, 30).plus(dur().months(1)),
            noon.set(into_gap),
            noon.set_checked(into_gap),
            utc_gap.set_zone_keep_local(ny),
        ] {
            let e = r.unwrap_err();
            assert_eq!(e.kind(), ErrorKind::NonexistentTime, "{e}");
            assert_eq!(e.reason(), "nonexistent time");
            assert!(
                e.explanation()
                    .unwrap()
                    .starts_with("the local time 2017-03-12T02:30:00.000 does not exist"),
                "{e}"
            );
        }
        // Keeping the local time onto a repeated one, from an offset the
        // target does not have there: nothing says which one is meant.
        let e = utc_overlap.set_zone_keep_local(ny).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::AmbiguousTime);
        assert!(
            e.explanation()
                .unwrap()
                .starts_with("the local time 2017-11-05T01:30:00.000 occurs twice"),
            "{e}"
        );
    }
    // Later: the later of the two.
    {
        let _p = policy(Disambiguation::Later);
        assert_eq!(
            iso_r(utc_overlap.set_zone_keep_local(ny)),
            "2017-11-05T01:30:00.000-05:00"
        );
        // A gap still moves forward.
        assert_eq!(
            iso_r(day_before.plus(dur().days(1))),
            "2017-03-12T03:30:00.000-04:00"
        );
    }

    // Under every policy: an offset that is still valid is kept, so nothing
    // is chosen and nothing is refused.
    for d in ALL_POLICIES {
        let _p = policy(d);
        assert_eq!(
            iso_r(fall_noon.set(into_overlap)),
            "2017-11-05T01:30:00.000-05:00",
            "{d:?}"
        );
        assert_eq!(
            iso_r(summer.plus(dur().days(1))),
            "2017-11-05T01:30:00.000-04:00",
            "{d:?}"
        );
        // Exact time across the overlap, both ways.
        let first = summer.plus(dur().days(1)).unwrap();
        let second = first.plus(dur().hours(1)).unwrap();
        assert_eq!(iso(&second), "2017-11-05T01:30:00.000-05:00", "{d:?}");
        assert_eq!(iso_r(second.minus(dur().hours(1))), iso(&first), "{d:?}");
        assert_eq!(iso_r(second.plus(0i64)), iso(&second), "{d:?}");
        assert_eq!(iso_r(second.set(obj())), iso(&second), "{d:?}");
        assert_eq!(
            iso_r(second.set(obj().minute(45))),
            "2017-11-05T01:45:00.000-05:00"
        );
        // A fixed zone keeps the same offset: nothing to choose either.
        let edt = at(&TimeZone::fixed(-240).unwrap(), 2017, 11, 5, 1, 30);
        assert_eq!(
            iso_r(edt.set_zone_keep_local(ny)),
            "2017-11-05T01:30:00.000-04:00",
            "{d:?}"
        );
        let est = at(&TimeZone::fixed(-300).unwrap(), 2017, 11, 5, 1, 30);
        assert_eq!(
            iso_r(est.set_zone_keep_local(ny)),
            "2017-11-05T01:30:00.000-05:00",
            "{d:?}"
        );
        // Ordinary arithmetic is untouched.
        assert_eq!(
            iso_r(noon.plus(dur().months(1).days(1).hours(1))),
            "2017-04-13T13:00:00.000-04:00",
            "{d:?}"
        );
        assert_eq!(
            iso_r(noon.to_utc_keep_local(60)),
            "2017-03-12T12:00:00.000+01:00"
        );
    }
}

#[test]
fn finding_2_reject_and_later_model_zone() {
    let _guard = common::zoned_ctx_utc();
    reject_rows(&us_eastern());
}

#[test]
fn finding_2_reject_and_later_real_zone() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    reject_rows(&TimeZone::iana("America/New_York").unwrap());
}

/// An overlap that the value's own offset is no part of: `set` and `plus`.
#[test]
fn finding_2_overlap_with_an_offset_that_cannot_be_kept() {
    let _guard = common::zoned_ctx_utc();
    let zone = three_offsets();
    let january = at(&zone, 2020, 1, 1, 1, 30);
    assert_eq!(january.offset(), 180);
    let target = obj().month(10).day(1);
    let earlier = "2020-10-01T01:30:00.000+02:00";
    let later = "2020-10-01T01:30:00.000+01:00";
    for d in [Disambiguation::Earlier, Disambiguation::LuxonCompat] {
        let _p = policy(d);
        // Luxon's `fixOffset`: here it lands on the earlier one.
        assert_eq!(iso_r(january.set(target)), earlier, "{d:?}");
        assert_eq!(iso_r(january.plus(dur().months(9))), earlier, "{d:?}");
    }
    {
        let _p = policy(Disambiguation::Later);
        assert_eq!(iso_r(january.set(target)), later);
        assert_eq!(iso_r(january.set_checked(target)), later);
        assert_eq!(iso_r(january.plus(dur().months(9))), later);
        assert_eq!(iso_r(january.minus(dur().months(-9))), later);
    }
    {
        let _p = policy(Disambiguation::Reject);
        for r in [
            january.set(target),
            january.set_checked(target),
            january.plus(dur().months(9)),
            january.minus(dur().months(-9)),
        ] {
            assert_eq!(r.unwrap_err().kind(), ErrorKind::AmbiguousTime);
        }
        // A value whose offset one of the two occurrences has is not
        // ambiguous: July is +02:00, December is +01:00.
        let july = at(&zone, 2020, 7, 1, 1, 30);
        assert_eq!(iso_r(july.set(target)), earlier);
        let december = at(&zone, 2020, 12, 1, 1, 30);
        assert_eq!(iso_r(december.set(target)), later);
        assert_eq!(iso_r(december.minus(dur().months(2))), later);
    }
}

/// `start_of`, `end_of`, `has_same` and `diff` never fail because of the
/// policy: the start of a unit is one definite instant.
#[test]
fn finding_2_start_of_and_end_of_are_never_ambiguous() {
    let _guard = common::zoned_ctx_utc();
    let ny = us_eastern();
    let sp = sao_paulo_2017();
    for d in ALL_POLICIES {
        let _p = policy(d);
        // The day of the gap, the day of the overlap, and a day that
        // starts in a gap.
        for dt in [
            at(&ny, 2017, 3, 12, 12, 0),
            at(&ny, 2017, 11, 5, 12, 0),
            at(&sp, 2017, 10, 15, 12, 0),
            at(&sp, 2017, 10, 14, 12, 0),
        ] {
            for unit in Unit::ALL {
                let start = dt
                    .start_of(unit)
                    .unwrap_or_else(|e| panic!("{d:?} {unit:?}: {e}"));
                let end = dt
                    .end_of(unit)
                    .unwrap_or_else(|e| panic!("{d:?} {unit:?}: {e}"));
                assert!(start <= dt && dt <= end, "{d:?} {unit:?}");
                assert!(dt.has_same(&start, unit) && dt.has_same(&end, unit));
            }
            assert!(
                dt.diff(&at(&ny, 2017, 1, 1, 0, 0), Unit::Month | Unit::Day)
                    .is_ok()
            );
        }
        assert_eq!(
            iso_r(at(&sp, 2017, 10, 15, 12, 0).start_of(Unit::Day)),
            "2017-10-15T01:00:00.000-02:00",
            "{d:?}"
        );
        assert_eq!(
            iso_r(at(&sp, 2017, 10, 14, 12, 0).end_of(Unit::Day)),
            "2017-10-14T23:59:59.999-03:00",
            "{d:?}"
        );
    }
}

// ---------------------------------------------------------------------
// Finding 3 is in tests/datetime_diff.rs (`has_same_and_equals`).
// ---------------------------------------------------------------------

// ---------------------------------------------------------------------
// Finding 4: years 0 to 99 with a time that carries into the next day
// ---------------------------------------------------------------------

/// xtime carries the day; Luxon loses the carry for the years 0 to 99
/// (its `objToLocalTS` re-applies year, month and day after `Date.UTC`).
/// Recorded in `docs/plan/deviations.md` as a deliberate difference.
#[test]
fn finding_4_years_0_to_99_carry_into_the_next_day() {
    let _guard = common::zoned_ctx_utc();
    let utc = DateTimeOptions::new().zone("utc");
    // Luxon: 0050-01-01T00:00:00.000Z.
    let midnight = DateTime::from_object_with(DateObject::ymd(50, 1, 1).hour(24), &utc);
    assert_eq!(iso_r(midnight), "0050-01-02T00:00:00.000Z");
    // The parsers go the same way.
    assert_eq!(
        iso_r(DateTime::from_iso_with("0050-01-01T24:00", &utc)),
        "0050-01-02T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(DateTime::from_iso_with("0099-12-31T24:00:00.000Z", &utc)),
        "0100-01-01T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(DateTime::from_iso_with("0000-12-31T24:00", &utc)),
        "0001-01-01T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(DateTime::from_sql_with("0050-01-01 24:00:00", &utc)),
        "0050-01-02T00:00:00.000Z"
    );
    assert_eq!(
        iso_r(DateTime::from_format_with(
            "0050-01-01 24:00",
            "yyyy-MM-dd HH:mm",
            &utc
        )),
        "0050-01-02T00:00:00.000Z"
    );
    let jan1 = DateTime::utc_ymd(50, 1, 1).unwrap();
    // Luxon: 0050-01-01T01:00 and 0050-01-01T23:59.
    assert_eq!(iso_r(jan1.set(obj().hour(25))), "0050-01-02T01:00:00.000Z");
    assert_eq!(
        iso_r(jan1.set(obj().minute(-1))),
        "0049-12-31T23:59:00.000Z"
    );
    assert_eq!(iso_r(jan1.set(obj().hour(-1))), "0049-12-31T23:00:00.000Z");
    assert_eq!(
        iso_r(jan1.set(obj().millisecond(86_400_000))),
        "0050-01-02T00:00:00.000Z"
    );
    // The same arithmetic as for any other year.
    for year in [0, 1, 50, 99, 100, 1950] {
        let first = DateTime::utc_ymd(year, 1, 1).unwrap();
        let by_set = first.set(obj().hour(25)).unwrap();
        let by_plus = first.plus(dur().hours(25)).unwrap();
        assert_eq!(by_set, by_plus, "year {year}");
        assert_eq!((by_set.year(), by_set.day(), by_set.hour()), (year, 2, 1));
    }
}

// ---------------------------------------------------------------------
// Finding 5: `start_of` is the first instant of the unit
// ---------------------------------------------------------------------

fn repeated_midnight_rows(zone: &TimeZone) {
    let first_midnight = utc_ms(1950, 4, 16, 2, 0);
    let second_midnight = utc_ms(1950, 4, 16, 3, 0);
    let in_zone = |ts: i64| DateTime::from_millis(ts).unwrap().set_zone(zone).unwrap();
    let noon = at(zone, 1950, 4, 16, 12, 0);
    assert_eq!(noon.offset(), -180);
    let first = in_zone(first_midnight);
    let second = in_zone(second_midnight);
    assert_eq!(iso(&first), "1950-04-16T00:00:00.000-02:00");
    assert_eq!(iso(&second), "1950-04-16T00:00:00.000-03:00");

    // The day starts at its first midnight, wherever in the day we are.
    // (Luxon: the second midnight, from noon and from anything after it.)
    for dt in [
        &noon,
        &first,
        &second,
        &in_zone(first_midnight + 30 * 60_000),
    ] {
        let start = dt.start_of(Unit::Day).unwrap();
        assert_eq!(start.to_millis(), first_midnight, "{}", iso(dt));
        assert_eq!(iso(&start), "1950-04-16T00:00:00.000-02:00");
        assert!(!start.was_hole());
        let end = dt.end_of(Unit::Day).unwrap();
        assert_eq!(iso(&end), "1950-04-16T23:59:59.999-03:00");
    }
    // So `has_same` is symmetric there.
    let half_past = in_zone(first_midnight + 30 * 60_000);
    for (a, b) in [(&noon, &first), (&noon, &half_past), (&second, &first)] {
        assert!(a.has_same(b, Unit::Day), "{} / {}", iso(a), iso(b));
        assert!(b.has_same(a, Unit::Day), "{} / {}", iso(b), iso(a));
    }
    // The day before ends one millisecond before the first midnight.
    let evening = at(zone, 1950, 4, 15, 23, 30);
    let end = evening.end_of(Unit::Day).unwrap();
    assert_eq!(iso(&end), "1950-04-15T23:59:59.999-02:00");
    assert_eq!(end.to_millis(), first_midnight - 1);
    assert!(!evening.has_same(&first, Unit::Day));
    assert!(!first.has_same(&evening, Unit::Day));
    // An hour keeps its pass of the repeated hour.
    let second_pass = in_zone(second_midnight + 30 * 60_000);
    assert_eq!(
        iso_r(second_pass.start_of(Unit::Hour)),
        "1950-04-16T00:00:00.000-03:00"
    );
    assert_eq!(
        iso_r(half_past.start_of(Unit::Hour)),
        "1950-04-16T00:00:00.000-02:00"
    );
    assert_eq!(
        iso_r(half_past.end_of(Unit::Hour)),
        "1950-04-16T00:59:59.999-02:00"
    );
    // Larger units are not affected by a midnight in the middle.
    assert_eq!(
        iso_r(noon.start_of(Unit::Month)),
        "1950-04-01T00:00:00.000-02:00"
    );
    assert_eq!(
        iso_r(noon.start_of(Unit::Week)),
        "1950-04-10T00:00:00.000-02:00"
    );

    // `LuxonCompat` asks for Luxon's own `startOf`: the current offset is
    // kept, and from noon that is the second midnight.
    let _p = policy(Disambiguation::LuxonCompat);
    assert_eq!(
        noon.start_of(Unit::Day).unwrap().to_millis(),
        second_midnight
    );
    assert_eq!(
        first.start_of(Unit::Day).unwrap().to_millis(),
        first_midnight
    );
    assert!(!noon.has_same(&first, Unit::Day));
    assert!(first.has_same(&noon, Unit::Day));
}

#[test]
fn finding_5_start_of_day_with_a_repeated_midnight_model() {
    let _guard = common::zoned_ctx_utc();
    repeated_midnight_rows(&sao_paulo_1950());
}

#[test]
fn finding_5_start_of_day_with_a_repeated_midnight_real() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    repeated_midnight_rows(&TimeZone::iana("America/Sao_Paulo").unwrap());
}

/// A skipped midnight: the day starts at the jump, not one gap length
/// after the missing midnight.
#[test]
fn finding_5_start_of_day_with_a_skipped_midnight() {
    let _guard = common::zoned_ctx_utc();
    let zone = skipped_midnight();
    let jump = utc_ms(1999, 12, 31, 23, 30);
    let morning = at(&zone, 2000, 1, 1, 5, 0);
    for unit in [Unit::Day, Unit::Month, Unit::Quarter, Unit::Year] {
        let start = morning.start_of(unit).unwrap();
        assert_eq!(start.to_millis(), jump, "{unit:?}");
        assert_eq!(iso(&start), "2000-01-01T00:30:00.000+01:00", "{unit:?}");
        assert!(start.was_hole());
        assert!(morning.has_same(&start, unit) && start.has_same(&morning, unit));
    }
    // The last day of 1999 ends just before the jump.
    let before = at(&zone, 1999, 12, 31, 12, 0);
    let end = before.end_of(Unit::Day).unwrap();
    assert_eq!(end.to_millis(), jump - 1);
    assert_eq!(iso(&end), "1999-12-31T23:29:59.999Z".replace('Z', "+00:00"));
    assert_eq!(before.end_of(Unit::Year).unwrap().to_millis(), jump - 1);
    assert!(!before.has_same(&morning, Unit::Day));
    // Where the gap starts at midnight, this is Luxon's answer too.
    let sp = sao_paulo_2017();
    let start = at(&sp, 2017, 10, 15, 5, 0).start_of(Unit::Day).unwrap();
    assert_eq!(start.to_millis(), utc_ms(2017, 10, 15, 3, 0));
    // Luxon's own answer, on request: the missing midnight moved forward
    // by the length of the gap.
    let _p = policy(Disambiguation::LuxonCompat);
    assert_eq!(
        iso_r(morning.start_of(Unit::Day)),
        "2000-01-01T01:00:00.000+01:00"
    );
}

/// Property: on any day of a zone with transitions, `start_of(Day)` is the
/// first instant that shows that date, and `end_of(Day)` is the last.
#[test]
fn finding_5_start_and_end_bracket_the_day() {
    let _guard = common::zoned_ctx_utc();
    let mut rng = common::Rng::from_env();
    for zone in [
        us_eastern(),
        sao_paulo_1950(),
        sao_paulo_2017(),
        lord_howe_2021(),
    ] {
        let around = match zone.name().as_str() {
            "Test/US_Eastern" => utc_ms(2017, 11, 5, 6, 0),
            "Test/Sao_Paulo_1950" => utc_ms(1950, 4, 16, 3, 0),
            "Test/Sao_Paulo" => utc_ms(2017, 10, 15, 3, 0),
            _ => utc_ms(2021, 4, 3, 15, 0),
        };
        for _ in 0..300 {
            let ts = around + rng.range_i64(-3 * DAY, 3 * DAY);
            let dt = DateTime::from_millis(ts).unwrap().set_zone(&zone).unwrap();
            let start = dt.start_of(Unit::Day).unwrap();
            let end = dt.end_of(Unit::Day).unwrap();
            let date = |d: &DateTime| (d.year(), d.month(), d.day());
            assert!(start <= dt && dt <= end, "{}", iso(&dt));
            assert_eq!(date(&start), date(&dt), "{}", iso(&dt));
            assert_eq!(date(&end), date(&dt), "{}", iso(&dt));
            // One millisecond outside is another date.
            let before = start.minus(1i64).unwrap();
            let after = end.plus(1i64).unwrap();
            assert_ne!(date(&before), date(&dt), "{}", iso(&dt));
            assert_ne!(date(&after), date(&dt), "{}", iso(&dt));
            assert!(dt.has_same(&start, Unit::Day) && start.has_same(&dt, Unit::Day));
            assert!(dt.has_same(&end, Unit::Day) && end.has_same(&dt, Unit::Day));
            assert!(!dt.has_same(&before, Unit::Day) && !before.has_same(&dt, Unit::Day));
        }
    }
}

// ---------------------------------------------------------------------
// Finding 6: the weekday is checked after the other fields, as in Luxon
// ---------------------------------------------------------------------

#[test]
fn finding_6_weekday_errors_keep_luxons_precedence() {
    let _guard = common::zoned_ctx_utc();
    let explain = |o: DateObject| {
        let e = DateTime::from_object(o).unwrap_err();
        (e.reason().to_string(), e.explanation().unwrap_or_default())
    };
    let out_of_range = |value: i64, unit: &str| {
        (
            "unit out of range".to_string(),
            format!("you specified {value} (of type number) as a {unit}, which is invalid"),
        )
    };
    // A bad week number is reported before a bad weekday (2021 has 52
    // weeks).
    assert_eq!(
        explain(obj().week_year(2021).week_number(53).weekday(8)),
        out_of_range(53, "week")
    );
    // A bad day is reported before a bad weekday.
    assert_eq!(
        explain(DateObject::ymd(3025, 11, 2020).weekday(1000)),
        out_of_range(2020, "day")
    );
    assert_eq!(
        explain(DateObject::ymd(2017, 13, 1).weekday(0)),
        out_of_range(13, "month")
    );
    // A bad time too.
    assert_eq!(
        explain(DateObject::ymd(2017, 5, 15).hour(25).weekday(0)),
        out_of_range(25, "hour")
    );
    // A weekday that no date has, next to a calendar date, is a mismatch
    // like any other wrong weekday (Luxon's answer).
    let (reason, explanation) = explain(obj().year(1951).month(4).weekday(25));
    assert_eq!(reason, "mismatched weekday");
    assert_eq!(
        explanation,
        "you can't specify both a weekday of 25 and a date of 1951-04-01T00:00:00.000Z"
    );
    assert_eq!(
        explain(DateObject::ymd(2017, 5, 15).weekday(-3)).0,
        "mismatched weekday"
    );
    // Weekday 0 is still not "no weekday" (deviation S-6): it is refused,
    // once everything else is in order.
    assert_eq!(
        explain(DateObject::ymd(2017, 5, 15).weekday(0)),
        out_of_range(0, "weekday")
    );
    assert_eq!(
        explain(obj().year(2017).ordinal(100).weekday(0)),
        out_of_range(0, "weekday")
    );
    // In a week date the weekday is part of the date and has a range.
    assert_eq!(
        explain(obj().week_year(2021).week_number(5).weekday(8)),
        out_of_range(8, "weekday")
    );
    assert_eq!(explain(obj().weekday(0)), out_of_range(0, "weekday"));
    // A right weekday still validates; a wrong one in range mismatches.
    assert!(DateTime::from_object(DateObject::ymd(2017, 5, 15).weekday(1)).is_ok());
    assert_eq!(
        explain(DateObject::ymd(2017, 5, 15).weekday(2)).0,
        "mismatched weekday"
    );
}

/// The locale weekday next to a calendar date is compared with the locale
/// weekday of that date (Luxon compares it with the ISO weekday and so
/// always reports a mismatch). Recorded in `docs/plan/deviations.md`.
#[test]
fn finding_6_locale_weekday_next_to_a_date_validates() {
    let _guard = common::zoned_ctx_utc();
    // 2017-05-15 is a Monday: day 2 of a week that starts on Sunday.
    let us = DateTimeOptions::new().zone("utc").locale("en-US");
    let right = DateObject::ymd(2017, 5, 15).local_weekday(2);
    assert_eq!(
        iso_r(DateTime::from_object_with(right, &us)),
        "2017-05-15T00:00:00.000Z"
    );
    let wrong = DateObject::ymd(2017, 5, 15).local_weekday(1);
    let e = DateTime::from_object_with(wrong, &us).unwrap_err();
    assert_eq!(e.reason(), "mismatched weekday");
}

// ---------------------------------------------------------------------
// Finding 7: `set_checked` refuses a weekday next to calendar fields
// ---------------------------------------------------------------------

#[test]
fn finding_7_set_checked_refuses_a_weekday_next_to_calendar_fields() {
    let _guard = common::zoned_ctx_utc();
    let dt = DateTime::utc(2017, 1, 31, 9, 0, 0, 0).unwrap();
    let conflicts = [
        obj().year(2020).weekday(3),
        obj().month(3).weekday(3),
        obj().day(3).weekday(3),
        obj().ordinal(40).weekday(3),
        obj().year(2020).local_weekday(3),
        obj().day(1).local_weekday(1),
    ];
    for fields in conflicts {
        // Luxon's `set`: the weekday wins and the calendar fields are
        // dropped without a word.
        let plain = dt.set(fields).unwrap();
        assert_eq!(plain.year(), 2017, "{fields:?}");
        assert_eq!(
            iso_r(dt.set(obj().year(2020).weekday(3))),
            "2017-02-01T09:00:00.000Z"
        );
        // The checked form says so.
        let e = dt.set_checked(fields).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::ConflictingSpecification, "{fields:?}");
        assert_eq!(
            e.to_string(),
            "Can't mix a weekday with year/month/day or ordinals"
        );
    }
    // Week year and week number were always a conflict, in both forms.
    for fields in [
        obj().year(2020).week_number(3),
        obj().day(2).week_year(2020),
    ] {
        assert_eq!(
            dt.set(fields).unwrap_err().kind(),
            ErrorKind::ConflictingSpecification
        );
        assert_eq!(
            dt.set_checked(fields).unwrap_err().kind(),
            ErrorKind::ConflictingSpecification
        );
    }
    // Week fields alone, and calendar fields alone, are fine.
    assert_eq!(
        iso_r(dt.set_checked(obj().weekday(3))),
        "2017-02-01T09:00:00.000Z"
    );
    assert_eq!(
        iso_r(dt.set_checked(obj().week_number(1).weekday(1).hour(1))),
        "2017-01-02T01:00:00.000Z"
    );
    assert_eq!(
        iso_r(dt.set_checked(obj().year(2020).month(2).day(29))),
        "2020-02-29T09:00:00.000Z"
    );
}

// ---------------------------------------------------------------------
// Finding 8 (nits) and the suspected findings
// ---------------------------------------------------------------------

/// `zone("default")` in options means the default zone when the options
/// are used, not when they were built.
#[test]
fn finding_8_default_zone_in_options_is_resolved_when_used() {
    let _guard = common::zoned_ctx_utc();
    let by_name = DateTimeOptions::new().zone("default");
    let upper = DateTimeOptions::new().zone(String::from("DEFAULT"));
    let none = DateTimeOptions::new();
    let fixed = DateTimeOptions::new().zone("UTC+5");
    let zone_of = |opts: &DateTimeOptions| {
        DateTime::from_object_with(DateObject::ymd(2017, 5, 15), opts)
            .unwrap()
            .zone_name()
    };
    assert_eq!(zone_of(&by_name), "UTC");
    {
        let _scope = Settings::scoped(SettingsOverride::new().zone("UTC+2").unwrap());
        assert_eq!(zone_of(&none), "UTC+2");
        assert_eq!(zone_of(&by_name), "UTC+2");
        assert_eq!(zone_of(&upper), "UTC+2");
        // A real zone stays what it was.
        assert_eq!(zone_of(&fixed), "UTC+5");
        assert_eq!(
            DateTime::from_millis_with(0, &by_name).unwrap().zone_name(),
            "UTC+2"
        );
        assert_eq!(
            DateTime::from_iso_with("2017-05-15T10:00", &by_name)
                .unwrap()
                .zone_name(),
            "UTC+2"
        );
    }
    assert_eq!(zone_of(&by_name), "UTC");
}

/// `"default"` as the default zone of a settings override names the
/// default zone itself and changes nothing (suspected finding).
#[test]
fn suspected_default_zone_in_settings_overrides() {
    let _outer = Settings::scoped(SettingsOverride::builtin().zone("UTC+2").unwrap());
    assert_eq!(Settings::default_zone().name(), "UTC+2");
    {
        // Built-in defaults: the system zone, not the zone of the scope
        // the override happened to be built in.
        let _inner = Settings::scoped(SettingsOverride::builtin().zone("default").unwrap());
        assert_eq!(Settings::default_zone().kind(), ZoneKind::System);
    }
    {
        // No override of the zone: the outer one stays in effect.
        let _inner = Settings::scoped(SettingsOverride::new().zone("Default").unwrap());
        assert_eq!(Settings::default_zone().name(), "UTC+2");
    }
    {
        let base = SettingsOverride::new().zone("UTC+7").unwrap();
        let _inner = Settings::scoped(base.zone("default").unwrap());
        assert_eq!(Settings::default_zone().name(), "UTC+7");
    }
}

/// A `SystemTime` before the epoch is floored to its millisecond, like
/// one after it.
#[test]
fn finding_8_from_system_time_floors_before_the_epoch() {
    let _guard = common::zoned_ctx_utc();
    let ms = |t| DateTime::from_system_time(t).unwrap().to_millis();
    let ns = StdDuration::from_nanos;
    assert_eq!(ms(UNIX_EPOCH), 0);
    assert_eq!(ms(UNIX_EPOCH + ns(1)), 0);
    assert_eq!(ms(UNIX_EPOCH + ns(999_999)), 0);
    assert_eq!(ms(UNIX_EPOCH + ns(1_000_000)), 1);
    assert_eq!(ms(UNIX_EPOCH + ns(1_500_000)), 1);
    // Before: toward minus infinity, not toward zero.
    // (In steps of 100 ns, the resolution of `SystemTime` on Windows.)
    assert_eq!(ms(UNIX_EPOCH - ns(100)), -1);
    assert_eq!(ms(UNIX_EPOCH - ns(999_900)), -1);
    assert_eq!(ms(UNIX_EPOCH - ns(1_000_000)), -1);
    assert_eq!(ms(UNIX_EPOCH - ns(1_000_100)), -2);
    assert_eq!(ms(UNIX_EPOCH - ns(1_500_000)), -2);
    assert_eq!(ms(UNIX_EPOCH - ns(2_000_000)), -2);
    // Consistent with the seconds getter, which floors too.
    let dt = DateTime::from_system_time(UNIX_EPOCH - ns(100)).unwrap();
    assert_eq!(dt.to_unix_integer(), -1);
    // And with the conversion back, for whole milliseconds.
    for millis in [0u64, 1, 999, 1000, 1_500, 86_400_000] {
        let t = UNIX_EPOCH - StdDuration::from_millis(millis);
        let dt = DateTime::from_system_time(t).unwrap();
        assert_eq!(dt.to_millis(), -(millis as i64));
        assert_eq!(dt.to_system_time().unwrap(), t);
    }
}

/// A negative cutoff year is stored as its non-negative remainder
/// (documented; Luxon keeps the sign).
#[test]
fn finding_8_negative_cutoff_year_is_documented() {
    let _guard = Settings::scoped(
        SettingsOverride::builtin()
            .zone("utc")
            .unwrap()
            .two_digit_cutoff_year(-1),
    );
    assert_eq!(Settings::two_digit_cutoff_year(), 99);
    let dt = DateTime::from_format("50", "yy").unwrap();
    assert_eq!(dt.year(), 2050);
    let dt = DateTime::from_format("99", "yy").unwrap();
    assert_eq!(dt.year(), 2099);
    let _inner = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(-101));
    assert_eq!(Settings::two_digit_cutoff_year(), 99);
    let _inner = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(1950));
    assert_eq!(Settings::two_digit_cutoff_year(), 50);
}

/// `min_of` and `max_of` are the slice helpers; they do not take the place
/// of `Ord::min` and `Ord::max`.
#[test]
fn finding_8_min_of_and_max_of() {
    let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    let b = DateTime::utc_ymd(2016, 1, 1).unwrap();
    let c = DateTime::utc_ymd(2018, 1, 1).unwrap();
    let all = [a.clone(), b.clone(), c.clone()];
    assert_eq!(DateTime::min_of(&all), Some(&b));
    assert_eq!(DateTime::max_of(&all), Some(&c));
    assert_eq!(DateTime::min_of(&[]), None);
    assert_eq!(DateTime::max_of(&[]), None);
    // Ties keep the first.
    let tie = [a.clone().set_locale("fr"), a.clone().set_locale("de")];
    assert_eq!(DateTime::min_of(&tie).unwrap().locale(), "fr");
    assert_eq!(DateTime::max_of(&tie).unwrap().locale(), "fr");
    // The older names give the same answers.
    assert_eq!(DateTime::min(&all), DateTime::min_of(&all));
    assert_eq!(DateTime::max(&all), DateTime::max_of(&all));
    // The standard comparisons of two values.
    assert_eq!(Ord::min(a.clone(), b.clone()), b);
    assert_eq!(Ord::max(a.clone(), b.clone()), a);
    assert_eq!(std::cmp::min(&a, &c), &a);
    assert_eq!(a.clone().max(c.clone()), c);
    assert_eq!(all.iter().min(), Some(&b));
}

/// `diff_now` reads "now" like `DateTime::now`: a faulty default zone is
/// replaced by UTC, not turned into an error (suspected finding).
#[test]
fn suspected_diff_now_with_a_faulty_default_zone() {
    let faulty = TimeZone::custom(Arc::new(Garbage(i32::MAX)));
    assert!(faulty.offset_seconds(0).unsigned_abs() > 100 * 3600);
    let _guard = Settings::scoped(SettingsOverride::builtin().now(0).zone(faulty).unwrap());
    assert_eq!(DateTime::now().zone_name(), "UTC");
    let dt = DateTime::utc_ymd(1970, 1, 3).unwrap();
    assert_eq!(dt.diff_now(Unit::Day).unwrap().days(), 2.0);
    assert_eq!(
        dt.diff_now(Unit::Hour | Unit::Minute).unwrap().hours(),
        48.0
    );
}
