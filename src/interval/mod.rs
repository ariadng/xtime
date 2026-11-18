// OWNER: WP6
//! `Interval`: a half-open span `[start, end)` between two instants.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

pub(crate) mod iso;
pub(crate) mod locale_string;
pub(crate) mod split;

pub use split::SplitBy;

use crate::datetime::DateTime;
use crate::duration::{Duration, IntoDuration};
use crate::error::Result;
use crate::options::StartOfOptions;
use crate::unit::{Unit, UnitSet};
use std::hash::{Hash, Hasher};

/// A half-open span of time `[start, end)`. Invariant: the start is not
/// after the end. Immutable.
#[derive(Clone)]
pub struct Interval {
    s: DateTime,
    e: DateTime,
}

impl Interval {
    /// The value infallible stubs return. Remove with the last stub.
    pub(crate) fn placeholder() -> Interval {
        Interval {
            s: DateTime::placeholder(),
            e: DateTime::placeholder(),
        }
    }

    /// Luxon `Interval.fromDateTimes`. An end before the start gives
    /// `EndBeforeStart`; equal endpoints give an empty interval.
    pub fn from_date_times(start: &DateTime, end: &DateTime) -> Result<Interval> {
        crate::util::stub()
    }

    /// Luxon `Interval.after`: from `start` for the length of `d`.
    pub fn after(start: &DateTime, d: impl IntoDuration) -> Result<Interval> {
        crate::util::stub()
    }

    /// Luxon `Interval.before`: the length of `d` up to `end`.
    pub fn before(end: &DateTime, d: impl IntoDuration) -> Result<Interval> {
        crate::util::stub()
    }

    /// Luxon `Interval.merge`: combines overlapping and touching intervals.
    /// The result is sorted; the input is not modified.
    pub fn merge(intervals: &[Interval]) -> Vec<Interval> {
        // STUB
        Vec::new()
    }

    /// Luxon `Interval.xor`: the spans covered by exactly one of the
    /// intervals.
    pub fn xor(intervals: &[Interval]) -> Vec<Interval> {
        // STUB
        Vec::new()
    }

    /// The start (inclusive).
    pub fn start(&self) -> &DateTime {
        &self.s
    }

    /// The end (exclusive).
    pub fn end(&self) -> &DateTime {
        &self.e
    }

    /// Luxon `lastDateTime`: the last instant inside the interval (one
    /// millisecond before the end). Fails for an empty interval.
    pub fn last_date_time(&self) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `length(unit)`: the length in one unit, with fraction.
    pub fn length(&self, unit: Unit) -> Result<f64> {
        crate::util::stub()
    }

    /// The length in milliseconds (extension). Infallible.
    pub fn length_millis(&self) -> i64 {
        // STUB
        0
    }

    /// Luxon `count(unit)`: how many calendar units the interval touches
    /// (a span from 23:00 to 01:00 touches two days).
    pub fn count(&self, unit: Unit) -> Result<i64> {
        self.count_with(unit, StartOfOptions::default())
    }

    /// [`Interval::count`] with options (locale weeks).
    pub fn count_with(&self, unit: Unit, o: StartOfOptions) -> Result<i64> {
        crate::util::stub()
    }

    /// Luxon `hasSame`: `true` when start and end fall in the same unit.
    pub fn has_same(&self, unit: Unit) -> bool {
        // STUB
        false
    }

    /// `true` when start and end are the same instant.
    pub fn is_empty(&self) -> bool {
        // STUB
        false
    }

    /// `true` when the whole interval is after `dt`.
    pub fn is_after(&self, dt: &DateTime) -> bool {
        // STUB
        false
    }

    /// `true` when the whole interval is before `dt`.
    pub fn is_before(&self, dt: &DateTime) -> bool {
        // STUB
        false
    }

    /// `true` when `dt` is inside `[start, end)`.
    pub fn contains(&self, dt: &DateTime) -> bool {
        // STUB
        false
    }

    /// Luxon `set({start, end})`: a copy with one or both endpoints
    /// replaced.
    pub fn set(&self, start: Option<&DateTime>, end: Option<&DateTime>) -> Result<Interval> {
        crate::util::stub()
    }

    /// `true` when the two intervals share any instant.
    pub fn overlaps(&self, o: &Interval) -> bool {
        // STUB
        false
    }

    /// `true` when this interval ends exactly where `o` starts.
    pub fn abuts_start(&self, o: &Interval) -> bool {
        // STUB
        false
    }

    /// `true` when this interval starts exactly where `o` ends.
    pub fn abuts_end(&self, o: &Interval) -> bool {
        // STUB
        false
    }

    /// `true` when this interval covers all of `o`.
    pub fn engulfs(&self, o: &Interval) -> bool {
        // STUB
        false
    }

    /// Luxon `equals`: both endpoints are equal under `DateTime::equals`.
    pub fn equals(&self, o: &Interval) -> bool {
        // STUB
        false
    }

    /// The shared part of two intervals; `None` when they do not overlap
    /// (touching intervals do not overlap).
    pub fn intersection(&self, o: &Interval) -> Option<Interval> {
        // STUB
        None
    }

    /// The smallest interval covering both.
    pub fn union(&self, o: &Interval) -> Interval {
        // STUB
        self.clone()
    }

    /// The parts of this interval not covered by any of `others`.
    pub fn difference(&self, others: &[Interval]) -> Vec<Interval> {
        // STUB
        Vec::new()
    }

    /// Luxon `toDuration`: the length as a `Duration` in the given units.
    pub fn to_duration(&self, units: impl Into<UnitSet>) -> Result<Duration> {
        crate::util::stub()
    }

    /// Luxon `mapEndpoints`: applies `f` to both endpoints.
    pub fn map_endpoints(&self, f: impl FnMut(&DateTime) -> Result<DateTime>) -> Result<Interval> {
        crate::util::stub()
    }
}

impl PartialEq for Interval {
    /// Same start instant and same end instant.
    fn eq(&self, other: &Interval) -> bool {
        self.s == other.s && self.e == other.e
    }
}

impl Eq for Interval {}

impl Hash for Interval {
    /// Both instants, consistent with `==`.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.s.hash(state);
        self.e.hash(state);
    }
}
