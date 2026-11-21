// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP6
//! `Interval`: a half-open span `[start, end)` between two instants.

pub(crate) mod iso;
pub(crate) mod locale_string;
pub(crate) mod split;

pub use split::SplitBy;

use crate::datetime::DateTime;
use crate::duration::{Duration, IntoDuration};
use crate::error::{Error, Result};
use crate::options::{LocaleOptions, StartOfOptions};
use crate::unit::{Unit, UnitSet};
use std::hash::{Hash, Hasher};

/// A half-open span of time `[start, end)`. Invariant: the start is not
/// after the end. Immutable.
///
/// `==` and hashing compare the two instants; Luxon's stricter check (zone
/// and locale of both endpoints) is [`Interval::equals`].
///
/// ```
/// use xtime::{DateTime, Duration, Interval, Unit};
/// let start = DateTime::utc_ymd(2017, 1, 1).unwrap();
/// let week = Interval::after(&start, Duration::from_weeks(1)).unwrap();
/// assert_eq!(week.to_iso_date(), "2017-01-01/2017-01-08");
/// assert_eq!(week.length(Unit::Day).unwrap(), 7.0);
/// assert!(week.contains(&DateTime::utc_ymd(2017, 1, 7).unwrap()));
/// assert!(!week.contains(week.end()));
/// assert_eq!(week.split_by(Duration::from_days(1)).unwrap().count(), 7);
/// ```
#[derive(Clone)]
pub struct Interval {
    s: DateTime,
    e: DateTime,
}

impl Interval {
    /// Luxon `Interval.fromDateTimes`. An end before the start gives
    /// `EndBeforeStart`; equal endpoints give an empty interval. The
    /// endpoints keep their own zones and locales.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc_ymd(2017, 1, 10).unwrap();
    /// let i = Interval::from_date_times(&a, &b).unwrap();
    /// assert_eq!(i.to_iso_date(), "2017-01-01/2017-01-10");
    /// assert!(Interval::from_date_times(&a, &a).unwrap().is_empty());
    /// let err = Interval::from_date_times(&b, &a).unwrap_err();
    /// assert_eq!(err.reason(), "end before start");
    /// ```
    pub fn from_date_times(start: &DateTime, end: &DateTime) -> Result<Interval> {
        if end.ts() < start.ts() {
            return Err(Error::EndBeforeStart {
                start: start.to_iso(),
                end: end.to_iso(),
            });
        }
        Ok(Interval {
            s: start.clone(),
            e: end.clone(),
        })
    }

    /// Luxon `Interval.after`: from `start` for the length of `d`.
    ///
    /// ```
    /// use xtime::{DateTime, DurationObject, Interval};
    /// let start = DateTime::utc_ymd(2017, 1, 31).unwrap();
    /// let i = Interval::after(&start, DurationObject::new().months(1)).unwrap();
    /// assert_eq!(i.to_iso_date(), "2017-01-31/2017-02-28");
    /// assert!(Interval::after(&start, -1i64).is_err());
    /// ```
    pub fn after(start: &DateTime, d: impl IntoDuration) -> Result<Interval> {
        let end = start.plus(d)?;
        Interval::from_date_times(start, &end)
    }

    /// Luxon `Interval.before`: the length of `d` up to `end`.
    ///
    /// ```
    /// use xtime::{DateTime, DurationObject, Interval};
    /// let end = DateTime::utc_ymd(2017, 3, 31).unwrap();
    /// let i = Interval::before(&end, DurationObject::new().months(1)).unwrap();
    /// assert_eq!(i.to_iso_date(), "2017-02-28/2017-03-31");
    /// ```
    pub fn before(end: &DateTime, d: impl IntoDuration) -> Result<Interval> {
        let start = end.minus(d)?;
        Interval::from_date_times(&start, end)
    }

    /// Luxon `Interval.merge`: combines overlapping and touching intervals.
    /// The result is sorted by start; the input is not modified.
    ///
    /// ```
    /// use xtime::Interval;
    /// let list = [
    ///     Interval::from_iso("2017-02-01/2017-02-02").unwrap(),
    ///     Interval::from_iso("2017-01-05/2017-01-15").unwrap(),
    ///     Interval::from_iso("2017-01-01/2017-01-10").unwrap(),
    /// ];
    /// let merged: Vec<String> = Interval::merge(&list).iter().map(Interval::to_iso_date).collect();
    /// assert_eq!(merged, ["2017-01-01/2017-01-15", "2017-02-01/2017-02-02"]);
    /// ```
    pub fn merge(intervals: &[Interval]) -> Vec<Interval> {
        let mut sorted: Vec<&Interval> = intervals.iter().collect();
        // Stable, like JavaScript's sort.
        sorted.sort_by_key(|i| i.s.ts());
        let mut found: Vec<Interval> = Vec::with_capacity(sorted.len());
        let mut current: Option<Interval> = None;
        for item in sorted {
            current = Some(match current {
                None => item.clone(),
                Some(cur) if cur.overlaps(item) || cur.abuts_start(item) => cur.union(item),
                Some(cur) => {
                    found.push(cur);
                    item.clone()
                }
            });
        }
        found.extend(current);
        found
    }

    /// Luxon `Interval.xor`: the spans covered by exactly one of the
    /// intervals, merged and sorted.
    ///
    /// ```
    /// use xtime::Interval;
    /// let list = [
    ///     Interval::from_iso("2017-01-01/2017-01-10").unwrap(),
    ///     Interval::from_iso("2017-01-05/2017-01-15").unwrap(),
    /// ];
    /// let xor: Vec<String> = Interval::xor(&list).iter().map(Interval::to_iso_date).collect();
    /// assert_eq!(xor, ["2017-01-01/2017-01-05", "2017-01-10/2017-01-15"]);
    /// ```
    pub fn xor(intervals: &[Interval]) -> Vec<Interval> {
        // (time, is a start), in input order; the sort is stable.
        let mut ends: Vec<(&DateTime, bool)> =
            Vec::with_capacity(intervals.len().saturating_mul(2));
        for i in intervals {
            ends.push((&i.s, true));
            ends.push((&i.e, false));
        }
        ends.sort_by_key(|(time, _)| time.ts());
        let mut results: Vec<Interval> = Vec::new();
        let mut start: Option<&DateTime> = None;
        // One step per endpoint: the count stays within the slice length.
        let mut count: i64 = 0;
        for (time, is_start) in ends {
            count = count.saturating_add(if is_start { 1 } else { -1 });
            if count == 1 {
                start = Some(time);
            } else {
                if let Some(from) = start {
                    if from.ts() < time.ts() {
                        results.push(Interval {
                            s: from.clone(),
                            e: time.clone(),
                        });
                    }
                }
                start = None;
            }
        }
        Interval::merge(&results)
    }

    /// The start (inclusive).
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01T00:00Z/2017-01-10T00:00Z", &utc).unwrap();
    /// assert_eq!(i.start().day(), 1);
    /// ```
    pub fn start(&self) -> &DateTime {
        &self.s
    }

    /// The end (exclusive).
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01T00:00Z/2017-01-10T00:00Z", &utc).unwrap();
    /// assert_eq!(i.end().day(), 10);
    /// ```
    pub fn end(&self) -> &DateTime {
        &self.e
    }

    /// Luxon `lastDateTime`: one millisecond before the end, the last
    /// instant inside a non-empty interval. As in Luxon, an empty interval
    /// also gives the end minus one millisecond, which is before its start.
    /// Fails only at the lower limit of the supported range.
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01/2017-01-10", &utc).unwrap();
    /// assert_eq!(i.last_date_time().unwrap().to_iso(), "2017-01-09T23:59:59.999Z");
    /// ```
    pub fn last_date_time(&self) -> Result<DateTime> {
        self.e.minus(1i64)
    }

    /// Luxon `length(unit)`: the length in one unit, with fraction. Months
    /// and years are calendar-aware, as in [`DateTime::diff`].
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval, Unit};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01T00:00Z/2017-03-15T12:00Z", &utc).unwrap();
    /// assert_eq!(i.length(Unit::Day).unwrap(), 73.5);
    /// assert_eq!(i.length(Unit::Month).unwrap(), 2.467741935483871);
    /// ```
    pub fn length(&self, unit: Unit) -> Result<f64> {
        Ok(self.to_duration(unit)?.get(unit))
    }

    /// The length in milliseconds (extension). Infallible.
    ///
    /// ```
    /// use xtime::Interval;
    /// let i = Interval::from_iso("2017-01-01T00:00Z/2017-01-01T00:00:01Z").unwrap();
    /// assert_eq!(i.length_millis(), 1000);
    /// ```
    pub fn length_millis(&self) -> i64 {
        // Both instants are within ±8.64e15, so the difference fits.
        self.e.ts().saturating_sub(self.s.ts())
    }

    /// Luxon `count(unit)`: how many calendar units the interval touches
    /// (a span from 23:00 to 01:00 touches two days). An empty interval
    /// that starts on a unit boundary touches none.
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval, Unit};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01T23:00Z/2017-01-02T01:00Z", &utc).unwrap();
    /// assert_eq!(i.count(Unit::Day).unwrap(), 2);
    /// assert_eq!(i.count(Unit::Hour).unwrap(), 2);
    /// assert_eq!(i.count(Unit::Year).unwrap(), 1);
    /// ```
    pub fn count(&self, unit: Unit) -> Result<i64> {
        self.count_with(unit, StartOfOptions::default())
    }

    /// [`Interval::count`] with options: `use_locale_weeks` counts weeks
    /// that begin on the first weekday of the start's locale.
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval, StartOfOptions, Unit};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// // Sunday 2014-08-03 to Sunday 2014-08-17, in en-US.
    /// let i = Interval::from_iso_with("2014-08-03T00:00Z/2014-08-17T00:00Z", &utc).unwrap();
    /// let i = i.map_endpoints(|dt| Ok(dt.set_locale("en-US"))).unwrap();
    /// assert_eq!(i.count(Unit::Week).unwrap(), 3);
    /// let locale_weeks = StartOfOptions { use_locale_weeks: true };
    /// assert_eq!(i.count_with(Unit::Week, locale_weeks).unwrap(), 2);
    /// ```
    pub fn count_with(&self, unit: Unit, o: StartOfOptions) -> Result<i64> {
        let start = self.s.start_of_with(unit, o)?;
        let end = if o.use_locale_weeks {
            self.e
                .reconfigure(&LocaleOptions::new().locale(start.locale()))?
        } else {
            self.e.clone()
        };
        let end = end.start_of_with(unit, o)?;
        let whole = end.diff(&start, unit)?.get(unit).floor();
        // The whole supported range is 1.728e16 milliseconds, more than the
        // float conversion accepts at once: convert the two halves.
        let half = (whole / 2.0).trunc();
        let rest = whole - 2.0 * half;
        let to_int = crate::util::num::f64_to_i64_trunc;
        let whole = match (to_int(half), to_int(rest)) {
            // |half| <= 9.0e15 and |rest| <= 1: no overflow.
            (Some(half), Some(rest)) => half.saturating_mul(2).saturating_add(rest),
            _ => return Err(Error::InvalidInput),
        };
        Ok(whole.saturating_add(i64::from(end.ts() != self.e.ts())))
    }

    /// Luxon `hasSame`: `true` when the start and the last instant of the
    /// interval fall in the same unit. An empty interval compares its two
    /// endpoints.
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval, Unit};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01T00:00Z/2017-01-02T00:00Z", &utc).unwrap();
    /// assert!(i.has_same(Unit::Day));
    /// let longer = Interval::from_iso_with("2017-01-01T00:00Z/2017-01-02T00:00:00.001Z", &utc).unwrap();
    /// assert!(!longer.has_same(Unit::Day));
    /// ```
    pub fn has_same(&self, unit: Unit) -> bool {
        if self.is_empty() {
            // The published 3.7.2 release answers `true` for every empty
            // interval; master compares the two ends.
            return crate::settings::release372() || self.s.has_same(&self.e, unit);
        }
        match self.e.minus(1i64) {
            Ok(last) => last.has_same(&self.s, unit),
            Err(_) => false,
        }
    }

    /// `true` when start and end are the same instant.
    ///
    /// ```
    /// use xtime::Interval;
    /// assert!(Interval::from_iso("2017-01-01/2017-01-01").unwrap().is_empty());
    /// assert!(!Interval::from_iso("2017-01-01/2017-01-02").unwrap().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.s.ts() == self.e.ts()
    }

    /// `true` when the whole interval is after `dt` (the start is later
    /// than `dt`).
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let i = Interval::from_iso("2017-01-02T00:00Z/2017-01-03T00:00Z").unwrap();
    /// assert!(i.is_after(&DateTime::utc_ymd(2017, 1, 1).unwrap()));
    /// assert!(!i.is_after(i.start()));
    /// ```
    pub fn is_after(&self, dt: &DateTime) -> bool {
        self.s.ts() > dt.ts()
    }

    /// `true` when the whole interval is before `dt` (the end is at or
    /// before `dt`).
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let i = Interval::from_iso("2017-01-02T00:00Z/2017-01-03T00:00Z").unwrap();
    /// assert!(i.is_before(i.end()));
    /// assert!(!i.is_before(&DateTime::utc_ymd(2017, 1, 2).unwrap()));
    /// ```
    pub fn is_before(&self, dt: &DateTime) -> bool {
        self.e.ts() <= dt.ts()
    }

    /// `true` when `dt` is inside `[start, end)`.
    ///
    /// ```
    /// use xtime::Interval;
    /// let i = Interval::from_iso("2017-01-02T00:00Z/2017-01-03T00:00Z").unwrap();
    /// assert!(i.contains(i.start()));
    /// assert!(!i.contains(i.end()));
    /// ```
    pub fn contains(&self, dt: &DateTime) -> bool {
        self.s.ts() <= dt.ts() && self.e.ts() > dt.ts()
    }

    /// Luxon `set({start, end})`: a copy with one or both endpoints
    /// replaced. Fails with `EndBeforeStart` like
    /// [`Interval::from_date_times`].
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let i = Interval::from_iso("2017-01-02T00:00Z/2017-01-03T00:00Z").unwrap();
    /// let later = DateTime::utc_ymd(2017, 1, 5).unwrap();
    /// assert!(i.set(None, Some(&later)).unwrap().end() == &later);
    /// assert!(i.set(Some(&later), None).is_err());
    /// ```
    pub fn set(&self, start: Option<&DateTime>, end: Option<&DateTime>) -> Result<Interval> {
        Interval::from_date_times(start.unwrap_or(&self.s), end.unwrap_or(&self.e))
    }

    /// `true` when the two intervals share any instant. Touching
    /// intervals do not overlap.
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01/2017-01-10").unwrap();
    /// assert!(a.overlaps(&Interval::from_iso("2017-01-05/2017-01-15").unwrap()));
    /// assert!(!a.overlaps(&Interval::from_iso("2017-01-10/2017-01-12").unwrap()));
    /// ```
    pub fn overlaps(&self, o: &Interval) -> bool {
        self.e.ts() > o.s.ts() && self.s.ts() < o.e.ts()
    }

    /// `true` when this interval ends exactly where `o` starts.
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01/2017-01-10").unwrap();
    /// let b = Interval::from_iso("2017-01-10/2017-01-12").unwrap();
    /// assert!(a.abuts_start(&b) && !b.abuts_start(&a));
    /// ```
    pub fn abuts_start(&self, o: &Interval) -> bool {
        self.e.ts() == o.s.ts()
    }

    /// `true` when this interval starts exactly where `o` ends.
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01/2017-01-10").unwrap();
    /// let b = Interval::from_iso("2017-01-10/2017-01-12").unwrap();
    /// assert!(b.abuts_end(&a) && !a.abuts_end(&b));
    /// ```
    pub fn abuts_end(&self, o: &Interval) -> bool {
        o.e.ts() == self.s.ts()
    }

    /// `true` when this interval covers all of `o`.
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01/2017-01-10").unwrap();
    /// assert!(a.engulfs(&Interval::from_iso("2017-01-03/2017-01-04").unwrap()));
    /// assert!(!a.engulfs(&Interval::from_iso("2017-01-05/2017-01-15").unwrap()));
    /// ```
    pub fn engulfs(&self, o: &Interval) -> bool {
        self.s.ts() <= o.s.ts() && self.e.ts() >= o.e.ts()
    }

    /// Luxon `equals`: both endpoints are equal under
    /// [`DateTime::equals`] (same instant, zone and locale).
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01T00:00Z/2017-01-10T00:00Z").unwrap();
    /// let shifted = a.map_endpoints(|dt| dt.to_utc_offset(60)).unwrap();
    /// assert!(a == shifted && !a.equals(&shifted));
    /// assert!(a.equals(&a.clone()));
    /// ```
    pub fn equals(&self, o: &Interval) -> bool {
        self.s.equals(&o.s) && self.e.equals(&o.e)
    }

    /// The shared part of two intervals; `None` when they do not overlap
    /// (touching intervals do not overlap).
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01/2017-01-10").unwrap();
    /// let b = Interval::from_iso("2017-01-05/2017-01-15").unwrap();
    /// assert_eq!(a.intersection(&b).unwrap().to_iso_date(), "2017-01-05/2017-01-10");
    /// let touching = Interval::from_iso("2017-01-10/2017-01-12").unwrap();
    /// assert!(a.intersection(&touching).is_none());
    /// ```
    pub fn intersection(&self, o: &Interval) -> Option<Interval> {
        let s = if self.s.ts() > o.s.ts() {
            &self.s
        } else {
            &o.s
        };
        let e = if self.e.ts() < o.e.ts() {
            &self.e
        } else {
            &o.e
        };
        if s.ts() >= e.ts() {
            return None;
        }
        Some(Interval {
            s: s.clone(),
            e: e.clone(),
        })
    }

    /// The smallest interval covering both, including any gap between
    /// them.
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01/2017-01-10").unwrap();
    /// let b = Interval::from_iso("2017-02-01/2017-02-02").unwrap();
    /// assert_eq!(a.union(&b).to_iso_date(), "2017-01-01/2017-02-02");
    /// ```
    pub fn union(&self, o: &Interval) -> Interval {
        let s = if self.s.ts() < o.s.ts() {
            &self.s
        } else {
            &o.s
        };
        let e = if self.e.ts() > o.e.ts() {
            &self.e
        } else {
            &o.e
        };
        Interval {
            s: s.clone(),
            e: e.clone(),
        }
    }

    /// The parts of this interval not covered by any of `others`.
    ///
    /// ```
    /// use xtime::Interval;
    /// let a = Interval::from_iso("2017-01-01/2017-01-10").unwrap();
    /// let hole = Interval::from_iso("2017-01-03/2017-01-04").unwrap();
    /// let rest: Vec<String> = a.difference(&[hole]).iter().map(Interval::to_iso_date).collect();
    /// assert_eq!(rest, ["2017-01-01/2017-01-03", "2017-01-04/2017-01-10"]);
    /// ```
    pub fn difference(&self, others: &[Interval]) -> Vec<Interval> {
        let mut all: Vec<Interval> = Vec::with_capacity(others.len().saturating_add(1));
        all.push(self.clone());
        all.extend(others.iter().cloned());
        Interval::xor(&all)
            .iter()
            .filter_map(|i| self.intersection(i))
            .collect()
    }

    /// Luxon `toDuration`: the length as a `Duration` in the given units
    /// ([`DateTime::diff`] of the end and the start).
    ///
    /// ```
    /// use xtime::{DateTimeOptions, Interval, Unit};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01T00:00Z/2017-03-15T12:00Z", &utc).unwrap();
    /// let d = i.to_duration(Unit::Month | Unit::Day | Unit::Hour).unwrap();
    /// assert_eq!((d.months(), d.days(), d.hours()), (2.0, 14.0, 12.0));
    /// ```
    pub fn to_duration(&self, units: impl Into<UnitSet>) -> Result<Duration> {
        self.e.diff(&self.s, units)
    }

    /// [`Interval::to_duration`] with the options of
    /// [`DateTime::diff_with`] (Luxon `toDuration(unit, opts)`): the
    /// locale, numbering system, conversion accuracy and conversion matrix
    /// of the resulting duration. Without a locale the duration has the
    /// locale of the end of the interval.
    ///
    /// ```
    /// use xtime::{DateTimeOptions, DiffOptions, Interval, NumberingSystem, Unit};
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let i = Interval::from_iso_with("2017-01-01T00:00Z/2017-01-01T05:30Z", &utc).unwrap();
    /// let opts = DiffOptions::new().locale("de").numbering_system(NumberingSystem::Arab);
    /// let d = i.to_duration_with(Unit::Hour, &opts).unwrap();
    /// assert_eq!(d.hours(), 5.5);
    /// assert_eq!((d.locale(), d.numbering_system()), ("de", Some(NumberingSystem::Arab)));
    /// ```
    pub fn to_duration_with(
        &self,
        units: impl Into<UnitSet>,
        o: &crate::options::DiffOptions,
    ) -> Result<Duration> {
        self.e.diff_with(&self.s, units, o)
    }

    /// Luxon `mapEndpoints`: applies `f` to both endpoints and builds the
    /// interval of the results.
    ///
    /// ```
    /// use xtime::{Duration, Interval};
    /// let i = Interval::from_iso("2017-01-01T00:00Z/2017-01-10T00:00Z").unwrap();
    /// let moved = i.map_endpoints(|dt| dt.plus(Duration::from_hours(2))).unwrap();
    /// assert_eq!(moved.length_millis(), i.length_millis());
    /// assert_eq!(moved.start().to_millis() - i.start().to_millis(), 7_200_000);
    /// ```
    pub fn map_endpoints(
        &self,
        mut f: impl FnMut(&DateTime) -> Result<DateTime>,
    ) -> Result<Interval> {
        let s = f(&self.s)?;
        let e = f(&self.e)?;
        Interval::from_date_times(&s, &e)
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
