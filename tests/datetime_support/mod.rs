// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Helpers shared by the `datetime_*` integration tests: an ISO text
//! writer built on the public getters (the real `to_iso` belongs to the
//! formatting package), custom zones that model real daylight saving
//! rules, and the expectations that hold both for a model zone and for the
//! real IANA zone it models.
#![allow(dead_code)]

use std::sync::Arc;
use xtime::__internal as m;
use xtime::{
    DateObject, DateTime, DateTimeOptions, Disambiguation, DurationObject, ErrorKind, Locale,
    OffsetNameFormat, Settings, SettingsOverride, TimeZone, Unit, Zone, ZoneKind,
};

pub const MAX_TS: i64 = 8_640_000_000_000_000;
pub const HOUR: i64 = 3_600_000;
pub const DAY: i64 = 86_400_000;

/// Luxon's default `toISO()` text, from the public getters.
pub fn iso(dt: &DateTime) -> String {
    let y = dt.year();
    let year = if (0..=9999).contains(&y) {
        format!("{y:04}")
    } else if y < 0 {
        format!("-{:06}", -i64::from(y))
    } else {
        format!("+{y:06}")
    };
    let minutes = dt.offset().abs();
    let offset = if dt.is_offset_fixed() && dt.offset_seconds() == 0 {
        "Z".to_string()
    } else {
        let sign = if dt.offset_seconds() < 0 { '-' } else { '+' };
        format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
    };
    format!(
        "{year}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{offset}",
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        dt.millisecond()
    )
}

/// [`iso`] of a result, or `ERR <reason>`.
pub fn iso_r(r: xtime::Result<DateTime>) -> String {
    match r {
        Ok(dt) => iso(&dt),
        Err(e) => format!("ERR {}", e.reason()),
    }
}

/// An empty duration object.
pub fn dur() -> DurationObject {
    DurationObject::new()
}

/// An empty date object.
pub fn obj() -> DateObject {
    DateObject::new()
}

/// Options with a zone.
pub fn in_zone(zone: &TimeZone) -> DateTimeOptions {
    DateTimeOptions::new().zone(zone.clone())
}

/// `fromObject` in a zone.
pub fn make(zone: &TimeZone, fields: DateObject) -> DateTime {
    DateTime::from_object_with(fields, &in_zone(zone)).expect("valid fields")
}

/// A local date and time (to the minute) in a zone.
pub fn at(zone: &TimeZone, y: i64, mo: i64, d: i64, h: i64, mi: i64) -> DateTime {
    make(zone, DateObject::ymd(y, mo, d).hour(h).minute(mi))
}

/// Epoch milliseconds of a UTC date and time.
pub fn utc_ms(y: i64, mo: u8, d: u8, h: i64, mi: i64) -> i64 {
    m::days_from_civil(y, mo, d) * DAY + h * HOUR + mi * 60_000
}

/// A zone given by a table of transitions.
#[derive(Debug)]
pub struct TableZone {
    pub name: &'static str,
    /// Offset in seconds before the first transition.
    pub initial: i32,
    /// `(instant, offset from then on)`, ascending.
    pub transitions: Vec<(i64, i32)>,
}

impl Zone for TableZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("table")
    }
    fn name(&self) -> String {
        self.name.to_string()
    }
    fn is_universal(&self) -> bool {
        false
    }
    fn offset_seconds(&self, ts: i64) -> i32 {
        self.transitions
            .iter()
            .rev()
            .find(|(at, _)| ts >= *at)
            .map_or(self.initial, |(_, offset)| *offset)
    }
    fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
        None
    }
}

/// United States Eastern time by the rule in force since 2007, applied to
/// every year: daylight time from the second Sunday of March 02:00 EST to
/// the first Sunday of November 02:00 EDT.
#[derive(Debug)]
pub struct UsEastern;

impl UsEastern {
    /// Day of the month of the `n`-th Sunday of a month.
    fn nth_sunday(year: i64, month: u8, n: u8) -> u8 {
        // ISO weekday of the first: 1 = Monday … 7 = Sunday.
        let first = m::day_of_week(year, month, 1);
        1 + (7 - first) % 7 + 7 * (n - 1)
    }

    /// The two transition instants of a year.
    pub fn transitions(year: i64) -> (i64, i64) {
        let spring = utc_ms(year, 3, Self::nth_sunday(year, 3, 2), 7, 0);
        let fall = utc_ms(year, 11, Self::nth_sunday(year, 11, 1), 6, 0);
        (spring, fall)
    }
}

impl Zone for UsEastern {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("us-eastern")
    }
    fn name(&self) -> String {
        "Test/US_Eastern".to_string()
    }
    fn is_universal(&self) -> bool {
        false
    }
    fn offset_seconds(&self, ts: i64) -> i32 {
        let ts = ts.clamp(-MAX_TS, MAX_TS);
        let [year, ..] = m::civil_from_local_ms(ts);
        let (spring, fall) = Self::transitions(year);
        if (spring..fall).contains(&ts) {
            -4 * 3600
        } else {
            -5 * 3600
        }
    }
    fn offset_name(&self, ts: i64, format: OffsetNameFormat, _: &Locale) -> Option<String> {
        let dst = self.offset_seconds(ts) == -4 * 3600;
        Some(
            match (format, dst) {
                (OffsetNameFormat::Short, true) => "EDT",
                (OffsetNameFormat::Short, false) => "EST",
                (_, true) => "Eastern Daylight Time",
                (_, false) => "Eastern Standard Time",
            }
            .to_string(),
        )
    }
}

/// The model of America/New_York.
pub fn us_eastern() -> TimeZone {
    TimeZone::custom(Arc::new(UsEastern))
}

/// A model of Australia/Lord_Howe in 2021: a 30-minute daylight shift
/// (+10:30 standard, +11:00 daylight).
pub fn lord_howe_2021() -> TimeZone {
    TimeZone::custom(Arc::new(TableZone {
        name: "Test/Lord_Howe",
        initial: 11 * 3600,
        transitions: vec![
            // 2021-04-04T02:00+11:00 back to 01:30+10:30.
            (utc_ms(2021, 4, 3, 15, 0), 10 * 3600 + 1800),
            // 2021-10-03T02:00+10:30 forward to 02:30+11:00.
            (utc_ms(2021, 10, 2, 15, 30), 11 * 3600),
        ],
    }))
}

/// A model of Pacific/Apia at the end of 2011: the whole of December 30 is
/// skipped (−10:00 to +14:00).
pub fn apia_2011() -> TimeZone {
    TimeZone::custom(Arc::new(TableZone {
        name: "Test/Apia",
        initial: -10 * 3600,
        transitions: vec![(utc_ms(2011, 12, 30, 10, 0), 14 * 3600)],
    }))
}

/// A model of America/Sao_Paulo in 2017: daylight time starts at midnight,
/// so the day begins at 01:00.
pub fn sao_paulo_2017() -> TimeZone {
    TimeZone::custom(Arc::new(TableZone {
        name: "Test/Sao_Paulo",
        initial: -3 * 3600,
        transitions: vec![(utc_ms(2017, 10, 15, 3, 0), -2 * 3600)],
    }))
}

/// A zone whose offsets are nonsense.
#[derive(Debug)]
pub struct Garbage(pub i32);

impl Zone for Garbage {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("garbage")
    }
    fn name(&self) -> String {
        "Garbage\n\"zone\"".to_string()
    }
    fn is_universal(&self) -> bool {
        false
    }
    fn offset_seconds(&self, ts: i64) -> i32 {
        self.0.wrapping_mul((ts % 7) as i32).wrapping_add(self.0)
    }
    fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
        None
    }
}

/// A scope whose "now" is the given instant (everything else built in,
/// default zone UTC).
pub fn now_is(ts: i64) -> xtime::SettingsGuard {
    Settings::scoped(
        SettingsOverride::builtin()
            .now(ts)
            .zone("utc")
            .expect("UTC always resolves"),
    )
}

/// The rows of the research report's DST catalogue (R§7.2, R§3.6, R§3.7,
/// R§3.8) for America/New_York. They hold for the real zone and for the
/// [`us_eastern`] model alike, for dates from 2007 on.
pub fn new_york_rows(zone: &TimeZone) {
    let ny = zone;
    let day = |n: f64| dur().days(n);
    let hour = |n: f64| dur().hours(n);

    // Row 1: a local time inside the spring-forward gap moves forward.
    let hole = at(ny, 2017, 3, 12, 2, 30);
    assert_eq!(iso(&hole), "2017-03-12T03:30:00.000-04:00");
    assert_eq!(hole.to_millis(), 1_489_303_800_000);
    assert!(hole.was_hole());
    let local = DateTime::local_with(
        DateObject::ymd(2017, 3, 12).hour(2).minute(30),
        &in_zone(ny),
    )
    .unwrap();
    assert_eq!(iso(&local), "2017-03-12T03:30:00.000-04:00");
    assert!(local.was_hole());
    // Row 3: set into the gap.
    let set = at(ny, 2017, 3, 12, 1, 30).set(obj().hour(2)).unwrap();
    assert_eq!(iso(&set), "2017-03-12T03:30:00.000-04:00");
    assert!(set.was_hole());
    // Rows 4 and 5: calendar math into the gap.
    let plus = at(ny, 2017, 3, 11, 2, 30).plus(day(1.0)).unwrap();
    assert_eq!(iso(&plus), "2017-03-12T03:30:00.000-04:00");
    assert!(plus.was_hole());
    let minus = at(ny, 2017, 3, 13, 2, 30).minus(day(1.0)).unwrap();
    assert_eq!(iso(&minus), "2017-03-12T03:30:00.000-04:00");
    // Rows 6 and 7: exact hours across the gap.
    let six = at(ny, 2017, 3, 12, 1, 0).plus(hour(1.0)).unwrap();
    assert_eq!((six.hour(), six.offset()), (3, -240));
    assert_eq!(six.to_millis(), 1_489_302_000_000);
    let seven = at(ny, 2017, 3, 12, 3, 0).minus(hour(1.0)).unwrap();
    assert_eq!((seven.hour(), seven.offset()), (1, -300));
    // Row 8: exact hours across the overlap.
    let midnight = at(ny, 2017, 11, 5, 0, 0);
    assert_eq!(iso(&midnight), "2017-11-05T00:00:00.000-04:00");
    assert_eq!(
        iso_r(midnight.plus(hour(1.0))),
        "2017-11-05T01:00:00.000-04:00"
    );
    assert_eq!(
        iso_r(midnight.plus(hour(2.0))),
        "2017-11-05T01:00:00.000-05:00"
    );
    assert_eq!(
        iso_r(midnight.plus(hour(3.0))),
        "2017-11-05T02:00:00.000-05:00"
    );
    let three = at(ny, 2017, 11, 5, 3, 0);
    let back2 = three.minus(hour(2.0)).unwrap();
    assert_eq!(iso(&back2), "2017-11-05T01:00:00.000-05:00");
    assert_eq!(
        iso_r(back2.minus(hour(1.0))),
        "2017-11-05T01:00:00.000-04:00"
    );

    // Row 9: creation inside the overlap follows the policy.
    let overlap = DateObject::ymd(2017, 11, 5).hour(1).minute(30);
    let with =
        |d: Disambiguation| DateTime::from_object_with(overlap, &in_zone(ny).disambiguation(d));
    assert_eq!(
        iso(&at(ny, 2017, 11, 5, 1, 30)),
        "2017-11-05T01:30:00.000-04:00",
        "default: earlier"
    );
    assert_eq!(
        iso_r(with(Disambiguation::Earlier)),
        "2017-11-05T01:30:00.000-04:00"
    );
    assert_eq!(
        iso_r(with(Disambiguation::Later)),
        "2017-11-05T01:30:00.000-05:00"
    );
    let rejected = with(Disambiguation::Reject).unwrap_err();
    assert_eq!(rejected.kind(), ErrorKind::AmbiguousTime);
    assert_eq!(
        DateTime::from_object_with(
            DateObject::ymd(2017, 3, 12).hour(2).minute(30),
            &in_zone(ny).disambiguation(Disambiguation::Reject)
        )
        .unwrap_err()
        .kind(),
        ErrorKind::NonexistentTime
    );
    {
        // Luxon's rule: the offset of "now" wins. Summer first, then winter.
        let _summer = now_is(1_594_816_496_789);
        let dt = with(Disambiguation::LuxonCompat).unwrap();
        assert_eq!(iso(&dt), "2017-11-05T01:30:00.000-04:00");
        assert_eq!(dt.to_millis(), 1_509_859_800_000);
    }
    {
        let _winter = now_is(1_484_481_600_000);
        let dt = with(Disambiguation::LuxonCompat).unwrap();
        assert_eq!(iso(&dt), "2017-11-05T01:30:00.000-05:00");
        assert_eq!(dt.to_millis(), 1_509_863_400_000);
        // `local` follows the same policy.
        let local = DateTime::local_with(
            overlap,
            &in_zone(ny).disambiguation(Disambiguation::LuxonCompat),
        )
        .unwrap();
        assert_eq!(iso(&local), "2017-11-05T01:30:00.000-05:00");
    }

    // Rows 10 and 11: calendar math into the overlap keeps the offset.
    assert_eq!(
        iso_r(at(ny, 2017, 11, 4, 1, 30).plus(day(1.0))),
        "2017-11-05T01:30:00.000-04:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 11, 6, 1, 30).minus(day(1.0))),
        "2017-11-05T01:30:00.000-05:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 11, 5, 0, 30).set(obj().hour(1))),
        "2017-11-05T01:30:00.000-04:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 11, 5, 3, 30).set(obj().hour(1))),
        "2017-11-05T01:30:00.000-05:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 10, 5, 1, 30).plus(dur().months(1))),
        "2017-11-05T01:30:00.000-04:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 12, 5, 1, 30).minus(dur().months(1))),
        "2017-11-05T01:30:00.000-05:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 1, 31, 2, 30).plus(dur().months(1))),
        "2017-02-28T02:30:00.000-05:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 2, 12, 2, 30).plus(dur().months(1))),
        "2017-03-12T03:30:00.000-04:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 3, 5, 2, 30).plus(dur().weeks(1))),
        "2017-03-12T03:30:00.000-04:00"
    );

    // Rows 12 and 14: possible offsets.
    let both = at(ny, 2017, 11, 5, 1, 30).get_possible_offsets();
    assert_eq!(
        both.iter().map(iso).collect::<Vec<_>>(),
        [
            "2017-11-05T01:30:00.000-04:00",
            "2017-11-05T01:30:00.000-05:00"
        ]
    );
    assert_eq!(
        both.iter().map(DateTime::to_millis).collect::<Vec<_>>(),
        [1_509_859_800_000, 1_509_863_400_000]
    );
    assert_eq!(at(ny, 2017, 6, 5, 1, 30).get_possible_offsets().len(), 1);
    assert_eq!(hole.get_possible_offsets().len(), 1);
    // From the later of the two instants the answer is the same.
    let later = with(Disambiguation::Later).unwrap();
    assert_eq!(later.get_possible_offsets().len(), 2);

    // Row 15: days keep the wall time, hours do not.
    let ten = at(ny, 2017, 3, 11, 10, 0);
    assert_eq!(iso_r(ten.plus(day(1.0))), "2017-03-12T10:00:00.000-04:00");
    assert_eq!(iso_r(ten.plus(hour(24.0))), "2017-03-12T11:00:00.000-04:00");
    assert_eq!(
        iso_r(ten.plus(dur().days(1).hours(0))),
        "2017-03-12T10:00:00.000-04:00"
    );

    // Row 16: diff across the gap.
    let d12 = at(ny, 2017, 3, 12, 0, 0);
    let d13 = at(ny, 2017, 3, 13, 0, 0);
    assert_eq!(d13.diff(&d12, Unit::Hour).unwrap().hours(), 23.0);
    assert_eq!(d13.diff(&d12, Unit::Day).unwrap().days(), 1.0);
    assert_eq!(d13.diff_millis(&d12).milliseconds(), 82_800_000.0);

    // Row 18: daylight saving query.
    assert!(at(ny, 2017, 7, 1, 0, 0).is_in_dst());
    assert!(!at(ny, 2017, 1, 1, 0, 0).is_in_dst());
    assert!(!at(ny, 2017, 7, 1, 0, 0).is_offset_fixed());

    // Row 20: was_hole through the transformations.
    let h = at(ny, 2017, 3, 12, 2, 0);
    assert!(h.was_hole());
    assert!(!h.plus(hour(1.0)).unwrap().was_hole());
    assert!(h.set_locale("en-GB").was_hole());
    assert!(!h.to_utc().was_hole());
    assert!(h.set(obj().hour(2)).unwrap().was_hole());
    assert!(!h.set(obj().hour(5)).unwrap().was_hole());

    // R§3.6: fractional units.
    let jan1 = at(ny, 2017, 1, 1, 0, 0);
    assert_eq!(iso_r(jan1.plus(day(1.5))), "2017-01-02T12:00:00.000-05:00");
    assert_eq!(
        iso_r(jan1.plus(dur().months(1.5))),
        "2017-02-16T00:00:00.000-05:00"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().years(0.5))),
        "2017-07-02T13:00:00.000-04:00"
    );
    assert_eq!(
        iso_r(jan1.plus(dur().weeks(1.5))),
        "2017-01-11T12:00:00.000-05:00"
    );
    assert_eq!(iso_r(jan1.plus(day(-1.5))), "2016-12-30T12:00:00.000-05:00");

    // R§3.7: start and end of every unit.
    let dt = make(
        ny,
        DateObject::ymd(2014, 8, 6).hms(13, 7, 4).millisecond(54),
    );
    let rows = [
        (
            Unit::Year,
            "2014-01-01T00:00:00.000-05:00",
            "2014-12-31T23:59:59.999-05:00",
        ),
        (
            Unit::Quarter,
            "2014-07-01T00:00:00.000-04:00",
            "2014-09-30T23:59:59.999-04:00",
        ),
        (
            Unit::Month,
            "2014-08-01T00:00:00.000-04:00",
            "2014-08-31T23:59:59.999-04:00",
        ),
        (
            Unit::Week,
            "2014-08-04T00:00:00.000-04:00",
            "2014-08-10T23:59:59.999-04:00",
        ),
        (
            Unit::Day,
            "2014-08-06T00:00:00.000-04:00",
            "2014-08-06T23:59:59.999-04:00",
        ),
        (
            Unit::Hour,
            "2014-08-06T13:00:00.000-04:00",
            "2014-08-06T13:59:59.999-04:00",
        ),
        (
            Unit::Minute,
            "2014-08-06T13:07:00.000-04:00",
            "2014-08-06T13:07:59.999-04:00",
        ),
        (
            Unit::Second,
            "2014-08-06T13:07:04.000-04:00",
            "2014-08-06T13:07:04.999-04:00",
        ),
        (
            Unit::Millisecond,
            "2014-08-06T13:07:04.054-04:00",
            "2014-08-06T13:07:04.054-04:00",
        ),
    ];
    for (unit, start, end) in rows {
        assert_eq!(iso_r(dt.start_of(unit)), start, "start of {unit}");
        assert_eq!(iso_r(dt.end_of(unit)), end, "end of {unit}");
    }
    assert_eq!(
        iso_r(at(ny, 2014, 11, 6, 0, 0).end_of(Unit::Quarter)),
        "2014-12-31T23:59:59.999-05:00"
    );
    // Days of 23 and 25 hours.
    let spring = at(ny, 2017, 3, 12, 12, 0);
    assert_eq!(
        iso_r(spring.start_of(Unit::Week)),
        "2017-03-06T00:00:00.000-05:00"
    );
    assert_eq!(
        iso_r(spring.end_of(Unit::Week)),
        "2017-03-12T23:59:59.999-04:00"
    );
    assert_eq!(
        iso_r(spring.start_of(Unit::Day)),
        "2017-03-12T00:00:00.000-05:00"
    );
    assert_eq!(
        iso_r(spring.end_of(Unit::Day)),
        "2017-03-12T23:59:59.999-04:00"
    );
    assert_eq!(
        iso_r(at(ny, 2017, 11, 5, 12, 0).start_of(Unit::Day)),
        "2017-11-05T00:00:00.000-04:00"
    );
    // Inside the overlap the current offset is kept.
    let second_pass = with(Disambiguation::Later).unwrap();
    assert_eq!(
        iso_r(second_pass.start_of(Unit::Hour)),
        "2017-11-05T01:00:00.000-05:00"
    );
    assert_eq!(
        iso_r(second_pass.end_of(Unit::Hour)),
        "2017-11-05T01:59:59.999-05:00"
    );
    let first_pass = with(Disambiguation::Earlier).unwrap();
    assert_eq!(
        iso_r(first_pass.start_of(Unit::Hour)),
        "2017-11-05T01:00:00.000-04:00"
    );
    assert!(!first_pass.has_same(&second_pass, Unit::Hour));
    assert!(first_pass.has_same(&second_pass, Unit::Day));

    // R§3.8: the diff table.
    let a = at(ny, 1982, 5, 25, 9, 45);
    let b = at(ny, 1983, 10, 14, 10, 30);
    assert_eq!(b.diff_millis(&a).milliseconds(), 43_807_500_000.0);
    assert_eq!(b.diff(&a, Unit::Hour).unwrap().hours(), 12_168.75);
    let md = b.diff(&a, Unit::Month | Unit::Day).unwrap();
    assert_eq!((md.months(), md.days()), (16.0, 19.03125));
    let mdh = b.diff(&a, Unit::Month | Unit::Day | Unit::Hour).unwrap();
    assert_eq!((mdh.months(), mdh.days(), mdh.hours()), (16.0, 19.0, 0.75));
    assert_eq!(b.diff(&a, Unit::Year).unwrap().years(), 1.388063524590164);
    assert_eq!(b.diff(&a, Unit::Week).unwrap().weeks(), 72.43303571428571);
    let all = b
        .diff(
            &a,
            [
                Unit::Year,
                Unit::Month,
                Unit::Day,
                Unit::Hour,
                Unit::Minute,
                Unit::Second,
                Unit::Millisecond,
            ],
        )
        .unwrap();
    assert_eq!(
        (
            all.years(),
            all.months(),
            all.days(),
            all.hours(),
            all.minutes(),
            all.seconds(),
            all.milliseconds()
        ),
        (1.0, 4.0, 19.0, 0.0, 45.0, 0.0, 0.0)
    );
    let neg = a.diff(&b, Unit::Month | Unit::Day).unwrap();
    assert_eq!((neg.months(), neg.days()), (-16.0, -19.03125));
    let feb13 = at(ny, 2017, 2, 13, 0, 0);
    let mar13 = at(ny, 2017, 3, 13, 0, 0);
    assert_eq!(mar13.diff(&feb13, Unit::Month).unwrap().months(), 1.0);
    assert_eq!(mar13.diff(&feb13, Unit::Day).unwrap().days(), 28.0);
    assert_eq!(mar13.diff_millis(&feb13).milliseconds(), 2_415_600_000.0);
    let two = mar13
        .diff(&at(ny, 2017, 2, 11, 0, 0), Unit::Month | Unit::Day)
        .unwrap();
    assert_eq!((two.months(), two.days()), (1.0, 2.0));
    let dh = mar13
        .diff(&at(ny, 2017, 3, 11, 12, 0), Unit::Day | Unit::Hour)
        .unwrap();
    assert_eq!((dh.days(), dh.hours()), (1.0, 12.0));

    // R§7.1 rows 7 and 8.
    let e = DateTime::from_object_with(DateObject::ymd(2017, 5, 25).weekday(3), &in_zone(ny))
        .unwrap_err();
    assert_eq!(e.reason(), "mismatched weekday");
    assert_eq!(
        e.explanation().unwrap(),
        "you can't specify both a weekday of 3 and a date of 2017-05-25T00:00:00.000-04:00"
    );
    assert_eq!(
        iso(&make(ny, obj().year(2017).hour(24))),
        "2017-01-02T00:00:00.000-05:00"
    );

    // R§3.13: zone changes.
    let morning = make(ny, DateObject::ymd(2017, 5, 15).hms(9, 10, 23));
    assert_eq!(morning.to_millis(), 1_494_853_823_000);
    assert_eq!(iso(&morning.to_utc()), "2017-05-15T13:10:23.000Z");
    assert_eq!(
        iso_r(morning.to_utc_offset(60)),
        "2017-05-15T14:10:23.000+01:00"
    );
    assert_eq!(
        iso_r(morning.to_utc_keep_local(0)),
        "2017-05-15T09:10:23.000Z"
    );
    let utc_gap = DateTime::utc(2017, 3, 12, 2, 30, 0, 0).unwrap();
    let kept = utc_gap.set_zone_keep_local(ny).unwrap();
    assert_eq!(iso(&kept), "2017-03-12T03:30:00.000-04:00");
    assert!(kept.was_hole());
    // keepLocalTime into the overlap: the guess is the zone's offset at the
    // source instant.
    let utc_overlap = DateTime::utc(2017, 11, 5, 1, 30, 0, 0).unwrap();
    assert_eq!(
        iso_r(utc_overlap.set_zone_keep_local(ny)),
        "2017-11-05T01:30:00.000-04:00"
    );
    let far_west = utc_overlap.to_utc_keep_local(-720).unwrap();
    assert_eq!(
        iso_r(far_west.set_zone_keep_local(ny)),
        "2017-11-05T01:30:00.000-05:00"
    );
    // Same zone: unchanged.
    assert!(morning.set_zone(ny).unwrap().equals(&morning));
    assert!(morning.set_zone_keep_local(ny).unwrap().equals(&morning));

    // Offset names.
    assert_eq!(morning.offset_name_short().as_deref(), Some("EDT"));
    assert_eq!(
        morning.offset_name_long().as_deref(),
        Some("Eastern Daylight Time")
    );
    let winter = at(ny, 2017, 1, 15, 0, 0);
    assert_eq!(winter.offset_name_short().as_deref(), Some("EST"));
    assert_eq!(
        winter.offset_name_long().as_deref(),
        Some("Eastern Standard Time")
    );
    assert_eq!(morning.offset(), -240);
    assert_eq!(morning.offset_seconds(), -14_400);

    // Defaults from "now" are read in the zone (now = 2020-07-15T12:34:56.789Z).
    let _now = now_is(1_594_816_496_789);
    assert_eq!(
        iso(&make(ny, obj().hour(10))),
        "2020-07-15T10:00:00.000-04:00"
    );
    assert_eq!(iso(&make(ny, obj())), "2020-07-15T08:34:56.789-04:00");
    assert_eq!(
        iso(&make(ny, obj().weekday(1))),
        "2020-07-13T00:00:00.000-04:00"
    );
    assert_eq!(
        iso(&make(ny, obj().day(3))),
        "2020-07-03T00:00:00.000-04:00"
    );
}
