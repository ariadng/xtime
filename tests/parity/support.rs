// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Helpers shared by the parity cases.
//!
//! Every case runs inside `common::zoned_ctx()`: the clock is pinned to
//! 2020-07-15T12:34:56.789Z, the default zone is `America/New_York` and the
//! locale is `en-US`, which is the setup the research report used to record
//! Luxon's output.
#![allow(dead_code)]

use std::cell::Cell;
use xtime::{
    DateObject, DateTime, DateTimeOptions, DurationObject, Error, Interval, LocaleOptions,
};

/// The Luxon build a case speaks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The default: Luxon master `f427515`.
    Master,
    /// The published 3.7.2 release: the driver runs the case inside a
    /// scope with `LuxonReference::Release372`.
    Release372,
}

/// An inventory ID, the mode the case runs in, and the case.
pub type Case = (&'static str, Mode, fn());

thread_local! {
    static SKIPPED: Cell<bool> = const { Cell::new(false) };
}

/// Forgets a skip recorded by an earlier case.
pub fn clear_skipped() {
    SKIPPED.with(|s| s.set(false));
}

/// `true` when the case that just ran asked to be skipped.
pub fn was_skipped() -> bool {
    SKIPPED.with(Cell::get)
}

/// `true` when IANA zones resolve. Otherwise records that the running case
/// is skipped.
pub fn tz() -> bool {
    let available = crate::common::zones_available();
    if !available {
        SKIPPED.with(|s| s.set(true));
    }
    available
}

/// `true` when the optional locales (de, es, fr, id, it, ja, nl, pt-BR, ru) are
/// built in. Otherwise records that the running case is skipped.
pub fn locales() -> bool {
    let available = xtime::Locale::is_available("fr");
    if !available {
        SKIPPED.with(|s| s.set(true));
    }
    available
}

/// Returns from a case when the optional locales are not built in. Put it
/// after the `en-US` assertions, so that those always run.
macro_rules! need_locales {
    () => {
        if !$crate::support::locales() {
            return;
        }
    };
}

/// Returns from a case that needs IANA zone data when there is none.
macro_rules! need_tz {
    () => {
        if !$crate::support::tz() {
            return;
        }
    };
}

/// Declares the cases of a module: `"L001" => name { body }` becomes a
/// function, and all of them are collected in `CASES`.
macro_rules! cases {
    ($( $id:literal => $name:ident $body:block )*) => {
        $( fn $name() $body )*

        /// Every case of this module with the inventory ID it covers.
        pub const CASES: &[$crate::support::Case] =
            &[ $( ($id, $crate::support::Mode::Master, $name as fn()) ),* ];
    };
}

/// Like `cases!`, for cases the driver runs under
/// `LuxonReference::Release372`.
macro_rules! release_cases {
    ($( $id:literal => $name:ident $body:block )*) => {
        $( fn $name() $body )*

        /// Every case of this module with the inventory ID it covers.
        pub const CASES: &[$crate::support::Case] =
            &[ $( ($id, $crate::support::Mode::Release372, $name as fn()) ),* ];
    };
}

/// Options that pin the zone to UTC.
pub fn uo() -> DateTimeOptions {
    DateTimeOptions::new().zone("utc")
}

/// Options that pin the zone to `America/New_York`.
pub fn nyo() -> DateTimeOptions {
    DateTimeOptions::new().zone("America/New_York")
}

/// Locale options for one tag.
pub fn loc(tag: &str) -> LocaleOptions {
    LocaleOptions::new().locale(tag)
}

/// The research report's sample value: 2014-08-06T13:07:04.054 in New York
/// (a Wednesday, EDT). Needs zone data.
pub fn dt() -> DateTime {
    DateTime::from_iso_with("2014-08-06T13:07:04.054", &nyo()).unwrap()
}

/// The same wall time in UTC, for cases that need no zone data.
pub fn dtu() -> DateTime {
    DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap()
}

/// A UTC date at midnight.
pub fn ud(y: i32, m: u8, d: u8) -> DateTime {
    DateTime::utc_ymd(y, m, d).unwrap()
}

/// `DateTime.fromISO(text, {zone: "utc"})`.
pub fn iso(text: &str) -> DateTime {
    DateTime::from_iso_with(text, &uo()).unwrap()
}

/// `DateTime.fromISO(text, {zone: "America/New_York"})`.
pub fn ny(text: &str) -> DateTime {
    DateTime::from_iso_with(text, &nyo()).unwrap()
}

/// `DateTime.fromFormat(text, fmt, {zone: "utc"})`.
pub fn ff(text: &str, fmt: &str) -> DateTime {
    DateTime::from_format_with(text, fmt, &uo()).unwrap()
}

/// `Interval.fromDateTimes(fromISO(a, utc), fromISO(b, utc))`.
pub fn iv(a: &str, b: &str) -> Interval {
    Interval::from_date_times(&iso(a), &iso(b)).unwrap()
}

/// The ISO strings of a list of intervals.
pub fn isos(list: &[Interval]) -> Vec<String> {
    list.iter().map(Interval::to_iso).collect()
}

/// A new `DateObject`.
pub fn dobj() -> DateObject {
    DateObject::new()
}

/// A new `DurationObject`.
pub fn dur() -> DurationObject {
    DurationObject::new()
}

/// Asserts Luxon's `invalidReason` and `invalidExplanation`.
#[track_caller]
pub fn invalid<T: std::fmt::Debug>(
    result: Result<T, Error>,
    reason: &str,
    explanation: Option<&str>,
) {
    crate::common::assert_invalid(result, reason, explanation);
}

/// Asserts Luxon's `invalidReason` only.
#[track_caller]
pub fn reason<T: std::fmt::Debug>(result: Result<T, Error>, reason: &str) -> Error {
    match result {
        Ok(value) => panic!("expected the error {reason:?}, got Ok({value:?})"),
        Err(e) => {
            assert_eq!(e.reason(), reason, "reason of {e:?}");
            e
        }
    }
}
