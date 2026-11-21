// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Helpers of the formatting tests.
//!
//! The expected values of the `format_*` tests were produced by running
//! Luxon master f427515 on Node 22 (ICU 78) at development time, with the settings
//! of `common::zoned_ctx()`: now = 2020-07-15T12:34:56.789Z, default zone
//! America/New_York, locale en-US. The tests themselves need neither Node
//! nor the host's zone or locale data.
//!
//! [`eq`] records a mismatch instead of panicking, and [`done`] fails the
//! test with every mismatch it saw, so one run shows all differences.
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.
#![allow(dead_code)]

use std::cell::RefCell;
use std::panic::Location;
use xtime::{
    DateObject, DateTime, DateTimeOptions, DurationObject, FormatPart, PartKind, RelativeOptions,
};

thread_local! {
    static MISMATCHES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Records a mismatch between `actual` and `expected`.
#[track_caller]
pub fn eq(actual: impl AsRef<str>, expected: &str) {
    let actual = actual.as_ref();
    if actual != expected {
        let at = Location::caller();
        MISMATCHES.with(|m| {
            m.borrow_mut().push(format!(
                "line {}: got {actual:?}, expected {expected:?}",
                at.line()
            ));
        });
    }
}

/// Records a mismatch between formatted parts and the expected ones.
#[track_caller]
pub fn parts(actual: &[FormatPart], expected: &[(PartKind, &str)]) {
    let actual: Vec<(PartKind, &str)> = actual.iter().map(|p| (p.kind, p.value.as_str())).collect();
    if actual != expected {
        let at = Location::caller();
        MISMATCHES.with(|m| {
            m.borrow_mut().push(format!(
                "line {}: got {actual:?}, expected {expected:?}",
                at.line()
            ));
        });
    }
}

/// Fails the test when [`eq`] or [`parts`] recorded a mismatch.
#[track_caller]
pub fn done() {
    let found = MISMATCHES.with(|m| std::mem::take(&mut *m.borrow_mut()));
    assert!(
        found.is_empty(),
        "{} mismatch(es):\n{}",
        found.len(),
        found.join("\n")
    );
}

/// A time in the default zone (New York under `common::zoned_ctx()`).
pub fn ny(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> DateTime {
    DateTime::local(y, mo, d, h, mi, s, ms).unwrap()
}

/// A time in UTC.
pub fn utc(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> DateTime {
    DateTime::utc(y, mo, d, h, mi, s, ms).unwrap()
}

/// A wall-clock time in a named zone.
#[allow(clippy::too_many_arguments)]
pub fn in_zone(zone: &str, y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64, ms: i64) -> DateTime {
    DateTime::from_object_with(
        DateObject::ymd(y, mo, d).hms(h, mi, s).millisecond(ms),
        &DateTimeOptions::new().zone(zone),
    )
    .unwrap()
}

/// An instant in a named zone.
pub fn at_millis(ms: i64, zone: &str) -> DateTime {
    DateTime::from_millis_with(ms, &DateTimeOptions::new().zone(zone)).unwrap()
}

/// The base of the relative-time tests: noon of 2020-06-15 in New York.
pub fn base() -> DateTime {
    ny(2020, 6, 15, 12, 0, 0, 0)
}

/// Relative options with [`base`] as the base.
pub fn o() -> RelativeOptions {
    RelativeOptions::new().base(&base())
}

/// `base.plus(dur).toRelative(opts)`.
pub fn rel(dur: DurationObject, opts: &RelativeOptions) -> String {
    base().plus(dur).unwrap().to_relative_with(opts).unwrap()
}

/// `base.plus(dur).toRelativeCalendar(opts)`.
pub fn cal(dur: DurationObject, opts: &RelativeOptions) -> String {
    base()
        .plus(dur)
        .unwrap()
        .to_relative_calendar_with(opts)
        .unwrap()
}

/// An option bag built field by field (`FormatOptions` is non-exhaustive).
pub fn bag(build: impl FnOnce(&mut xtime::FormatOptions)) -> xtime::FormatOptions {
    let mut options = xtime::FormatOptions::default();
    build(&mut options);
    options
}
