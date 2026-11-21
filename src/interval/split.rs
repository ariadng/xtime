// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP6
//! Splitting intervals: `split_at`, `split_by`, `divide_equally`.

use super::Interval;
use crate::datetime::DateTime;
use crate::duration::{Duration, IntoDuration};
use crate::error::{Error, Result};
use crate::unit::{DurationObject, Unit};

/// The lazy pieces of an interval ([`Interval::split_by`],
/// [`Interval::divide_equally`]). Holds one piece at a time and never
/// allocates in proportion to the number of pieces.
///
/// The iteration always ends: a piece of `split_by` must end after it
/// starts, and `divide_equally` yields at most the number of parts asked
/// for.
///
/// ```
/// use xtime::{DateTime, Duration, Interval};
/// let start = DateTime::utc_ymd(2017, 1, 1).unwrap();
/// let day = Interval::after(&start, Duration::from_days(1)).unwrap();
/// let mut hours = day.split_by(Duration::from_hours(1)).unwrap();
/// assert_eq!(hours.next().unwrap().to_iso_time(), "00:00:00.000Z/01:00:00.000Z");
/// assert_eq!(hours.count(), 23);
/// ```
#[derive(Debug, Clone)]
pub struct SplitBy {
    /// The interval being split.
    start: DateTime,
    end: DateTime,
    /// Where the next piece starts.
    cursor: DateTime,
    /// The step; piece `n` ends at `start + n × step`.
    step: Duration,
    /// The multiple of the step that ends the next piece.
    index: f64,
    /// Pieces still allowed (`divide_equally`); `None` is unlimited.
    remaining: Option<u32>,
    /// Nothing more to yield.
    done: bool,
}

impl SplitBy {
    /// An iterator over the pieces of `[start, end)`.
    fn new(interval: &Interval, step: Duration, remaining: Option<u32>) -> SplitBy {
        SplitBy {
            start: interval.start().clone(),
            end: interval.end().clone(),
            cursor: interval.start().clone(),
            step,
            index: 1.0,
            remaining,
            done: false,
        }
    }

    /// An iterator that yields nothing.
    fn empty(interval: &Interval) -> SplitBy {
        let mut it = SplitBy::new(interval, Duration::from_millis(0), None);
        it.done = true;
        it
    }

    /// `start + index × step`, when it can be computed and is not after
    /// the end.
    fn step_end(&self) -> Option<DateTime> {
        let index = self.index;
        let scaled = self.step.map_units(|v, _| v * index).ok()?;
        let added = self.start.plus(scaled).ok()?;
        (added.ts() <= self.end.ts()).then_some(added)
    }
}

impl Iterator for SplitBy {
    type Item = Interval;

    fn next(&mut self) -> Option<Interval> {
        if self.done {
            return None;
        }
        if self.remaining == Some(0) || self.cursor.ts() >= self.end.ts() {
            self.done = true;
            return None;
        }
        // Multiples of the step are taken from the original start, so that
        // month-end clamping does not drift (Luxon). A step that cannot be
        // computed, or passes the end, is clipped to the end.
        let mut next = self.step_end().unwrap_or_else(|| self.end.clone());
        let advanced = match self.remaining {
            // `divide_equally` may yield empty pieces when the parts are
            // shorter than a millisecond (instants are whole milliseconds;
            // Luxon keeps the fraction); the count bounds it.
            Some(_) => next.ts() >= self.cursor.ts(),
            None => next.ts() > self.cursor.ts(),
        };
        if !advanced {
            // The step went backwards or stood still: the rest of the
            // interval is the last piece.
            next = self.end.clone();
        }
        let piece = Interval::from_date_times(&self.cursor, &next).ok();
        if piece.is_none() {
            self.done = true;
            return None;
        }
        self.cursor = next;
        self.index += 1.0;
        if let Some(left) = self.remaining.as_mut() {
            *left = left.saturating_sub(1);
        }
        piece
    }

    /// At least one more piece while the interval is not used up, and at
    /// most one piece per millisecond that is left (or the parts left of
    /// `divide_equally`). The exact number depends on
    /// calendar arithmetic and is not known in advance.
    fn size_hint(&self) -> (usize, Option<usize>) {
        let upper = self.upper_bound();
        let more = !self.done && self.remaining != Some(0) && self.cursor.ts() < self.end.ts();
        (
            usize::from(more && upper > 0),
            Some(if more { upper } else { 0 }),
        )
    }
}

impl SplitBy {
    /// The most pieces that can still come: one per millisecond of what is
    /// left of the interval (a piece of `split_by` is at least one
    /// millisecond long), or the number of parts left of
    /// `divide_equally`.
    fn upper_bound(&self) -> usize {
        if self.done {
            return 0;
        }
        match self.remaining {
            Some(left) => usize::try_from(left).unwrap_or(usize::MAX),
            None => {
                let ms = self.end.ts().saturating_sub(self.cursor.ts()).max(0);
                usize::try_from(ms).unwrap_or(usize::MAX)
            }
        }
    }
}

impl std::iter::FusedIterator for SplitBy {}

impl Interval {
    /// Luxon `splitAt`: cuts the interval at each of the given instants
    /// that lie inside it. Instants outside are ignored; the order of the
    /// input does not matter. As in Luxon, an instant equal to the start,
    /// or given twice, produces an empty piece.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let d = |m, day| DateTime::utc_ymd(2017, m, day).unwrap();
    /// let i = Interval::from_date_times(&d(1, 1), &d(3, 15)).unwrap();
    /// let cuts = [d(2, 1), DateTime::utc_ymd(2016, 1, 1).unwrap(), d(1, 15)];
    /// let pieces: Vec<String> = i.split_at(&cuts).iter().map(Interval::to_iso_date).collect();
    /// assert_eq!(
    ///     pieces,
    ///     ["2017-01-01/2017-01-15", "2017-01-15/2017-02-01", "2017-02-01/2017-03-15"]
    /// );
    /// ```
    pub fn split_at(&self, dts: &[DateTime]) -> Vec<Interval> {
        let mut sorted: Vec<&DateTime> = dts.iter().filter(|d| self.contains(d)).collect();
        sorted.sort_by_key(|d| d.ts());
        let mut results = Vec::with_capacity(sorted.len().saturating_add(1));
        let mut cursor = self.start();
        let mut cuts = sorted.into_iter();
        // One piece per cut plus the last one: bounded by the slice.
        while cursor.ts() < self.end().ts() {
            let next = cuts.next().unwrap_or(self.end());
            if let Ok(piece) = Interval::from_date_times(cursor, next) {
                results.push(piece);
            }
            cursor = next;
        }
        results
    }

    /// Luxon `splitBy`: consecutive pieces of the given length; the last
    /// one may be shorter. The pieces are produced lazily.
    ///
    /// - Piece `n` ends at the start plus `n` times the duration, so
    ///   splitting from January 31 by one month gives pieces that end on
    ///   February 28, March 31, April 30.
    /// - A duration of zero length, or an empty interval, yields nothing
    ///   (Luxon).
    /// - A duration whose first step does not move forward by at least one
    ///   millisecond is `InvalidArgument`: a negative one (Luxon loops
    ///   forever) and also a positive one shorter than a millisecond
    ///   (`{milliseconds: 0.6}`). Luxon keeps fractional milliseconds and
    ///   splits at 0.6, 1.2, 1.8 …; xtime's instants are whole
    ///   milliseconds, so such a step cannot advance.
    /// - Piece boundaries are whole milliseconds: a step with a fraction
    ///   of a millisecond is cut (toward the start) at every boundary,
    ///   where Luxon would carry the fraction.
    /// - If a later multiple of a mixed-sign duration stops moving forward,
    ///   the rest of the interval becomes the last piece.
    ///
    /// ```
    /// use xtime::{DateTime, Duration, DurationObject, Interval};
    /// let start = DateTime::utc_ymd(2017, 1, 31).unwrap();
    /// let end = DateTime::utc_ymd(2017, 5, 1).unwrap();
    /// let i = Interval::from_date_times(&start, &end).unwrap();
    /// let pieces: Vec<String> = i
    ///     .split_by(DurationObject::new().months(1))
    ///     .unwrap()
    ///     .map(|p| p.to_iso_date())
    ///     .collect();
    /// assert_eq!(
    ///     pieces,
    ///     [
    ///         "2017-01-31/2017-02-28",
    ///         "2017-02-28/2017-03-31",
    ///         "2017-03-31/2017-04-30",
    ///         "2017-04-30/2017-05-01"
    ///     ]
    /// );
    /// assert_eq!(i.split_by(Duration::from_days(0)).unwrap().count(), 0);
    /// assert!(i.split_by(Duration::from_days(-1)).is_err());
    /// ```
    pub fn split_by(&self, d: impl IntoDuration) -> Result<SplitBy> {
        let step = d.into_duration()?;
        if self.is_empty() || step.as_unit(Unit::Millisecond) == 0.0 {
            return Ok(SplitBy::empty(self));
        }
        // A first step that cannot be computed lies beyond the supported
        // range, and so beyond the end: one piece.
        if let Ok(first) = self.start().plus(&step) {
            if first.ts() <= self.start().ts() {
                return Err(Error::InvalidArgument(
                    "the duration does not advance the interval".to_string(),
                ));
            }
        }
        Ok(SplitBy::new(self, step, None))
    }

    /// Luxon `divideEqually`: at most `parts` pieces of equal length,
    /// produced lazily.
    ///
    /// - The length of a piece is the length of the interval in
    ///   milliseconds divided by `parts`; piece ends are cut to whole
    ///   milliseconds. This differs from Luxon whenever the division
    ///   leaves a fraction: Luxon's pieces of a 10 ms interval in three
    ///   parts end at 3.33, 6.67 and 10 ms, xtime's at 3, 6 and 10 ms. An
    ///   interval shorter than `parts` milliseconds therefore gives some
    ///   empty pieces here (2 ms in four parts: `0–0`, `0–1`, `1–1`,
    ///   `1–2`), where Luxon gives four pieces of half a millisecond.
    /// - An empty interval yields nothing.
    /// - `parts == 0` is `InvalidArgument`.
    ///
    /// ```
    /// use xtime::{DateTime, Interval};
    /// let start = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let i = Interval::after(&start, 10i64).unwrap();
    /// let ends: Vec<i64> = i
    ///     .divide_equally(3)
    ///     .unwrap()
    ///     .map(|p| p.end().to_millis() - start.to_millis())
    ///     .collect();
    /// assert_eq!(ends, [3, 6, 10]);
    /// assert!(i.divide_equally(0).is_err());
    /// ```
    pub fn divide_equally(&self, parts: u32) -> Result<SplitBy> {
        let length = self.length_millis() as f64;
        let step_ms = length / f64::from(parts);
        if parts == 0 {
            // Luxon: `Duration.fromMillis(Infinity)` (or NaN) throws.
            return Err(Error::invalid_unit_value(step_ms));
        }
        if self.is_empty() {
            return Ok(SplitBy::empty(self));
        }
        let step = Duration::from_object(DurationObject::new().milliseconds(step_ms))?;
        Ok(SplitBy::new(self, step, Some(parts)))
    }
}
