// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP2
//! `diff`, `diff_now`, `until`, `has_same`, `equals`, `min`, `max`
//! (R§3.8, R§3.9).

use super::DateTime;
use super::arith::snap_floating_point;
use crate::duration::{ConversionAccuracy, Duration, Matrix};
use crate::error::{Error, Result};
use crate::interval::Interval;
use crate::locale::LocaleConfig;
use crate::math::days_from_civil;
use crate::options::{DiffOptions, Disambiguation, LocaleOptions, StartOfOptions};
use crate::settings::{Ctx, ctx};
use crate::unit::{Unit, UnitSet};

/// The calendar units of `diff`, largest first.
const HIGH_ORDER: [Unit; 5] = [
    Unit::Year,
    Unit::Quarter,
    Unit::Month,
    Unit::Week,
    Unit::Day,
];

/// The time units of `diff` with their length in milliseconds.
const LOW_ORDER: [(Unit, f64); 4] = [
    (Unit::Hour, 3_600_000.0),
    (Unit::Minute, 60_000.0),
    (Unit::Second, 1000.0),
    (Unit::Millisecond, 1.0),
];

/// Luxon's "high water" mark: where one more of the current unit lands.
enum HighWater {
    /// No calendar unit has been processed.
    Unset,
    /// The same value as the cursor (the last step did not overshoot).
    Cursor,
    /// An instant past the cursor.
    At(i64),
    /// Past the last representable instant.
    Beyond,
}

/// Luxon `dayDiff`: the difference of the local calendar dates in days.
fn day_diff(a: &DateTime, b: &DateTime) -> i64 {
    // Both day numbers are below 1.1e8 in magnitude.
    days_from_civil(i64::from(b.c.year), b.c.month, b.c.day).saturating_sub(days_from_civil(
        i64::from(a.c.year),
        a.c.month,
        a.c.day,
    ))
}

/// The Luxon "differ" of a calendar unit, on local fields.
fn differ(unit: Unit, a: &DateTime, b: &DateTime) -> i64 {
    // Years are below 3e5 in magnitude: nothing here can overflow.
    let years = i64::from(b.c.year).saturating_sub(i64::from(a.c.year));
    match unit {
        Unit::Year => years,
        Unit::Quarter => i64::from(b.quarter())
            .saturating_sub(i64::from(a.quarter()))
            .saturating_add(years.saturating_mul(4)),
        Unit::Month => i64::from(b.c.month)
            .saturating_sub(i64::from(a.c.month))
            .saturating_add(years.saturating_mul(12)),
        Unit::Week => day_diff(a, b) / 7,
        _ => day_diff(a, b),
    }
}

/// `earlier.plus(results)` for whole calendar units.
fn plus_results(earlier: &DateTime, results: &[Option<i64>; 9]) -> Result<DateTime> {
    // The counts are small integers (below 1e9): exact as f64.
    earlier.adjust(&results.map(|v| v.unwrap_or(0) as f64))
}

/// Luxon `Duration.fromMillis(ms).shiftTo(...units)` for a non-negative
/// number of milliseconds and a set of time units: whole numbers in every
/// unit, the remainder as a fraction of the smallest one.
///
/// This is `shiftTo` as rewritten in the reference commit (Luxon `master`
/// f427515). The published 3.7.2 release divides in another order and
/// gives other last digits for some fractional results.
fn shift_millis(remaining: f64, units: UnitSet, values: &mut [Option<f64>; 9]) {
    let mut left = remaining;
    let mut last: Option<(Unit, f64)> = None;
    for (unit, length) in LOW_ORDER {
        if !units.contains(unit) {
            continue;
        }
        last = Some((unit, length));
        let own = if unit == Unit::Millisecond {
            let own = snap_floating_point(left);
            left = own % 1.0;
            own
        } else {
            let whole = (left / length).trunc();
            left -= whole * length;
            snap_floating_point(whole)
        };
        if let Some(slot) = values.get_mut(unit.index()) {
            *slot = Some(own.trunc());
        }
    }
    if let Some((unit, length)) = last {
        if left != 0.0 {
            let to_add = if unit == Unit::Millisecond {
                left
            } else {
                left / length
            };
            if let Some(slot) = values.get_mut(unit.index()) {
                *slot = Some(slot.unwrap_or(0.0) + to_add);
            }
        }
    }
}

/// Luxon `diffImpl` (R§3.8) for `earlier <= later`. A custom matrix is
/// used the way Luxon uses the duration options: to spread what is left
/// after the calendar units over the time units.
fn diff_impl(
    earlier: &DateTime,
    later: &DateTime,
    units: UnitSet,
    custom: Option<&std::sync::Arc<crate::duration::ConversionMatrix>>,
) -> Result<[Option<f64>; 9]> {
    let mut results: [Option<i64>; 9] = [None; 9];
    let mut cursor = earlier.clone();
    let mut high_water = HighWater::Unset;
    let mut lowest: Option<Unit> = None;

    for unit in HIGH_ORDER {
        if !units.contains(unit) {
            continue;
        }
        lowest = Some(unit);
        let Some(slot) = results.get_mut(unit.index()) else {
            continue;
        };
        *slot = Some(differ(unit, &cursor, later));
        // Always from the original start, with every result so far.
        let reached = match plus_results(earlier, &results) {
            Ok(dt) => Some(dt),
            // Past the last representable instant: an overshoot.
            Err(Error::InvalidInput) => None,
            Err(e) => return Err(e),
        };
        match reached {
            Some(dt) if dt.ts <= later.ts => {
                cursor = dt;
                high_water = HighWater::Cursor;
            }
            overshoot => {
                high_water = overshoot.map_or(HighWater::Beyond, |dt| HighWater::At(dt.ts));
                // Backtrack by one.
                if let Some(slot) = results.get_mut(unit.index()) {
                    *slot = slot.map(|v| v.saturating_sub(1));
                }
                cursor = plus_results(earlier, &results)?;
                // Still past the end: this happens with values in
                // different zones, because the differ ignores zones.
                if cursor.ts > later.ts {
                    high_water = HighWater::At(cursor.ts);
                    if let Some(slot) = results.get_mut(unit.index()) {
                        *slot = slot.map(|v| v.saturating_sub(1));
                    }
                    cursor = plus_results(earlier, &results)?;
                }
            }
        }
    }

    // Both instants are within ±8.64e15: the difference fits. Rounded to
    // the nearest f64 above 2^53, as the JavaScript subtraction is.
    let remaining = later.ts.saturating_sub(cursor.ts) as f64;
    let mut values = results.map(|v| v.map(|v| v as f64));
    let lower = LOW_ORDER
        .iter()
        .filter(|(unit, _)| units.contains(*unit))
        .fold(UnitSet::EMPTY, |set, (unit, _)| set.with(*unit));

    if !lower.is_empty() {
        if let Some(matrix) = custom {
            // Luxon: `Duration.fromMillis(rest, opts).shiftTo(...lower)`.
            let mut rest = [None; 9];
            if let Some(slot) = rest.get_mut(Unit::Millisecond.index()) {
                *slot = Some(remaining);
            }
            let shifted = Duration::from_values(
                rest,
                LocaleConfig::en_us(),
                ConversionAccuracy::Casual,
                Matrix::Custom(matrix.clone()),
            )
            .shift_to(lower);
            for (slot, part) in values.iter_mut().zip(shifted.values()) {
                if let Some(part) = part {
                    *slot = Some(part + slot.unwrap_or(0.0));
                }
            }
            return Ok(values);
        }
        if crate::settings::release372() {
            // The published release: its own `shiftTo`, then `plus`.
            let shifted = crate::duration::shift::release_shift_millis(remaining, lower);
            for (slot, part) in values.iter_mut().zip(shifted) {
                if let Some(part) = part {
                    *slot = Some(part + slot.unwrap_or(0.0));
                }
            }
            return Ok(values);
        }
        shift_millis(remaining, lower, &mut values);
        return Ok(values);
    }
    let Some(lowest) = lowest else {
        return Ok(values);
    };
    // The remainder becomes a fraction of the lowest unit, relative to the
    // length of that unit at the cursor.
    let high_ts = match high_water {
        HighWater::At(ts) if ts >= later.ts => Some(ts),
        HighWater::Cursor if cursor.ts >= later.ts => None,
        HighWater::Beyond => return Err(Error::InvalidInput),
        HighWater::At(_) | HighWater::Cursor | HighWater::Unset => {
            let mut one: [Option<i64>; 9] = [None; 9];
            if let Some(slot) = one.get_mut(lowest.index()) {
                *slot = Some(1);
            }
            Some(plus_results(&cursor, &one)?.ts)
        }
    };
    if let Some(high_ts) = high_ts {
        let span = high_ts.saturating_sub(cursor.ts) as f64;
        if span != 0.0 {
            if let Some(slot) = values.get_mut(lowest.index()) {
                *slot = Some(slot.unwrap_or(0.0) + remaining / span);
            }
        }
    }
    Ok(values)
}

impl DateTime {
    /// Luxon `DateTime.min`: the earliest of the values; `None` for an
    /// empty slice. Ties keep the first.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc_ymd(2016, 1, 1).unwrap();
    /// assert_eq!(DateTime::min_of(&[a.clone(), b.clone()]), Some(&b));
    /// assert_eq!(DateTime::min_of(&[]), None);
    /// // Two values compare with the standard library, since `DateTime: Ord`.
    /// assert_eq!(std::cmp::min(&a, &b), &b);
    /// ```
    pub fn min_of(dts: &[DateTime]) -> Option<&DateTime> {
        dts.iter()
            .reduce(|best, dt| if dt.ts < best.ts { dt } else { best })
    }

    /// Luxon `DateTime.max`: the latest of the values; `None` for an empty
    /// slice. Ties keep the first.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc_ymd(2016, 1, 1).unwrap();
    /// assert_eq!(DateTime::max_of(&[b.clone(), a.clone()]), Some(&a));
    /// assert_eq!(DateTime::max_of(&[]), None);
    /// assert_eq!(std::cmp::max(&a, &b), &a);
    /// ```
    pub fn max_of(dts: &[DateTime]) -> Option<&DateTime> {
        dts.iter()
            .reduce(|best, dt| if dt.ts > best.ts { dt } else { best })
    }

    /// The older name of [`DateTime::min_of`], kept for existing callers.
    ///
    /// Prefer `min_of`: this inherent function takes the place of
    /// `Ord::min` in path form, so `DateTime::min(a, b)` does not compile
    /// while it exists. `a.min(b)`, `std::cmp::min(a, b)` and
    /// `Ord::min(a, b)` work as usual.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc_ymd(2016, 1, 1).unwrap();
    /// assert_eq!(DateTime::min(&[a.clone(), b.clone()]), Some(&b));
    /// assert_eq!(Ord::min(a.clone(), b.clone()), b);
    /// ```
    pub fn min(dts: &[DateTime]) -> Option<&DateTime> {
        DateTime::min_of(dts)
    }

    /// The older name of [`DateTime::max_of`], kept for existing callers.
    /// See [`DateTime::min`] for why `max_of` is preferred.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    /// let b = DateTime::utc_ymd(2016, 1, 1).unwrap();
    /// assert_eq!(DateTime::max(&[b.clone(), a.clone()]), Some(&a));
    /// assert_eq!(Ord::max(a.clone(), b), a);
    /// ```
    pub fn max(dts: &[DateTime]) -> Option<&DateTime> {
        DateTime::max_of(dts)
    }

    /// Luxon `diff`: `self - other` expressed in the given units.
    ///
    /// Calendar units (years, quarters, months, weeks, days) are counted on
    /// the calendar, largest first; time units share the exact remaining
    /// milliseconds. Without time units, the lowest calendar unit carries
    /// the remainder as a fraction of that unit's actual length. An empty
    /// set means milliseconds.
    ///
    /// Fails with `InvalidInput` only when a step of the calculation leaves
    /// the representable range (values within one unit of its limits).
    ///
    /// ```
    /// use xtime::{DateTime, Unit};
    /// let a = DateTime::utc(1982, 5, 25, 9, 45, 0, 0).unwrap();
    /// let b = DateTime::utc(1983, 10, 14, 10, 30, 0, 0).unwrap();
    /// let d = b.diff(&a, Unit::Month | Unit::Day | Unit::Hour).unwrap();
    /// assert_eq!((d.months(), d.days(), d.hours()), (16.0, 19.0, 0.75));
    /// assert_eq!(b.diff(&a, Unit::Year).unwrap().years(), 1.388063524590164);
    /// assert_eq!(a.diff(&b, Unit::Month | Unit::Day).unwrap().months(), -16.0);
    /// ```
    pub fn diff(&self, other: &DateTime, units: impl Into<UnitSet>) -> Result<Duration> {
        self.diff_with(other, units, &DiffOptions::default())
    }

    /// Luxon `diff` with its default unit: `self - other` in milliseconds.
    /// Infallible.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let a = DateTime::utc_ymd(2017, 3, 12).unwrap();
    /// let b = DateTime::utc_ymd(2017, 3, 13).unwrap();
    /// assert_eq!(b.diff_millis(&a).milliseconds(), 86_400_000.0);
    /// assert_eq!((&a - &b).milliseconds(), -86_400_000.0);
    /// ```
    pub fn diff_millis(&self, other: &DateTime) -> Duration {
        let mut values = [None; 9];
        if let Some(slot) = values.get_mut(Unit::Millisecond.index()) {
            // Both instants are within ±8.64e15: the difference fits.
            *slot = Some(self.ts.saturating_sub(other.ts) as f64);
        }
        // The default options name no locale: this cannot fail.
        self.diff_duration(values, &DiffOptions::default(), &ctx())
            .unwrap_or_else(|_| Duration::from_millis(self.ts.saturating_sub(other.ts)))
    }

    /// The `Duration` of a diff: the locale and numbering system of the
    /// options, else those of this value; the accuracy and matrix of the
    /// options. Fails only when the options name a locale tag that asks
    /// for a calendar that is not built in.
    fn diff_duration(
        &self,
        values: [Option<f64>; 9],
        o: &DiffOptions,
        ctx: &Ctx,
    ) -> Result<Duration> {
        let opts = LocaleOptions {
            locale: Some(
                o.loc
                    .locale
                    .clone()
                    .unwrap_or_else(|| self.loc.locale.tag().to_string()),
            ),
            numbering_system: o.loc.numbering_system.or(self.loc.numbering),
            output_calendar: None,
            week_settings: None,
        };
        let loc = match LocaleConfig::from_options(&opts, ctx) {
            Ok(loc) => loc,
            // A tag given in the options is checked; the tag of the value
            // was accepted when the value was made.
            Err(e) if o.loc.locale.is_some() => return Err(e),
            Err(_) => self.loc.clone(),
        };
        let accuracy = match o.conversion_accuracy {
            Some(ConversionAccuracy::Longterm) => ConversionAccuracy::Longterm,
            _ => ConversionAccuracy::Casual,
        };
        let matrix = match (&o.matrix, accuracy) {
            (Some(custom), _) => Matrix::Custom(custom.clone()),
            (None, ConversionAccuracy::Longterm) => Matrix::Longterm,
            (None, ConversionAccuracy::Casual) => Matrix::Casual,
        };
        Ok(Duration::from_values(values, loc, accuracy, matrix))
    }

    /// [`DateTime::diff`] with options: the locale, numbering system,
    /// conversion accuracy and conversion matrix of the resulting duration
    /// (Luxon passes every duration option of `diff` through). The
    /// accuracy does not change the values; a custom matrix decides how
    /// the part below a day is spread over the time units. Fails, beyond
    /// the cases of [`DateTime::diff`], when the locale tag of the options
    /// asks for a calendar that is not built in.
    ///
    /// ```
    /// use xtime::{ConversionAccuracy, DateTime, DiffOptions, Unit};
    /// let a = DateTime::utc_ymd(2017, 2, 13).unwrap();
    /// let b = DateTime::utc_ymd(2017, 3, 13).unwrap();
    /// let opts = DiffOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    /// let d = b.diff_with(&a, Unit::Day, &opts).unwrap();
    /// assert_eq!(d.days(), 28.0);
    /// assert_eq!(d.conversion_accuracy(), ConversionAccuracy::Longterm);
    /// ```
    pub fn diff_with(
        &self,
        other: &DateTime,
        units: impl Into<UnitSet>,
        o: &DiffOptions,
    ) -> Result<Duration> {
        self.diff_in(other, units.into(), o, &ctx())
    }

    fn diff_in(
        &self,
        other: &DateTime,
        units: UnitSet,
        o: &DiffOptions,
        ctx: &Ctx,
    ) -> Result<Duration> {
        let units = if units.is_empty() {
            UnitSet::from(Unit::Millisecond)
        } else {
            units
        };
        let other_is_later = other.ts > self.ts;
        let (earlier, later) = if other_is_later {
            (self, other)
        } else {
            (other, self)
        };
        let mut values = diff_impl(earlier, later, units, o.matrix.as_ref())?;
        if other_is_later {
            // Luxon `negate`: zero stays (positive) zero.
            for v in values.iter_mut().flatten() {
                *v = if *v == 0.0 { 0.0 } else { -*v };
            }
        }
        if values.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Error::InvalidInput);
        }
        self.diff_duration(values, o, ctx)
    }

    /// Luxon `diffNow`: `self - now` in the given units.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride, Unit};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().now(0).zone("utc").unwrap());
    /// let dt = DateTime::utc_ymd(1970, 1, 3).unwrap();
    /// assert_eq!(dt.diff_now(Unit::Day).unwrap().days(), 2.0);
    /// ```
    ///
    /// "Now" is [`DateTime::now`]: a custom default zone that reports an
    /// out-of-range offset is replaced by UTC there, and here too.
    pub fn diff_now(&self, units: impl Into<UnitSet>) -> Result<Duration> {
        self.diff_now_with(units, &DiffOptions::default())
    }

    /// [`DateTime::diff_now`] with the options of
    /// [`DateTime::diff_with`] (Luxon `diffNow(unit, opts)`).
    ///
    /// ```
    /// use xtime::{DateTime, DiffOptions, Settings, SettingsOverride, Unit};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().now(0).zone("utc").unwrap());
    /// let dt = DateTime::utc_ymd(1970, 1, 3).unwrap();
    /// let d = dt.diff_now_with(Unit::Day, &DiffOptions::new().locale("fr")).unwrap();
    /// assert_eq!((d.days(), d.locale()), (2.0, "fr"));
    /// ```
    pub fn diff_now_with(&self, units: impl Into<UnitSet>, o: &DiffOptions) -> Result<Duration> {
        let ctx = ctx();
        let now = DateTime::now_in(&ctx);
        self.diff_in(&now, units.into(), o, &ctx)
    }

    /// Luxon `until`: the interval from this value to `other`
    /// ([`Interval::from_date_times`]). An `other` before this value is
    /// `EndBeforeStart`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let a = DateTime::utc_ymd(2017, 2, 13).unwrap();
    /// let b = DateTime::utc_ymd(2017, 3, 13).unwrap();
    /// let interval = a.until(&b).unwrap();
    /// assert_eq!(interval.start(), &a);
    /// assert!(b.until(&a).is_err());
    /// ```
    pub fn until(&self, other: &DateTime) -> Result<Interval> {
        Interval::from_date_times(self, other)
    }

    /// Luxon `hasSame`: `true` when both values fall in the same unit of
    /// time (same day, same month, …). The comparison uses this value's
    /// local calendar fields read in the other value's zone, so two values
    /// with the same wall-clock date in different zones are on the same
    /// day. Weeks are ISO weeks (Monday first).
    ///
    /// The unit runs from its [`DateTime::start_of`] to its
    /// [`DateTime::end_of`], both included. As in Luxon, the answer is
    /// `false` when either of them cannot be represented, which only
    /// happens within one unit of the first or last representable instant
    /// (±8.64e15 ms): no value shares the last year with the last instant,
    /// for example, because the end of that year lies beyond it.
    ///
    /// ```
    /// use xtime::{DateTime, Unit};
    /// let a = DateTime::utc(2017, 5, 15, 23, 0, 0, 0).unwrap();
    /// let tokyo = a.set_zone_keep_local("UTC+9").unwrap();
    /// assert!(a.has_same(&tokyo, Unit::Day));
    /// assert!(!a.has_same(&DateTime::utc_ymd(2017, 5, 16).unwrap(), Unit::Day));
    /// assert!(a.has_same(&DateTime::utc_ymd(2017, 5, 21).unwrap(), Unit::Week));
    /// ```
    pub fn has_same(&self, other: &DateTime, unit: Unit) -> bool {
        self.has_same_with(other, unit, StartOfOptions::default())
    }

    /// [`DateTime::has_same`] with options (locale weeks, by this value's
    /// locale).
    ///
    /// ```
    /// use xtime::{DateTime, StartOfOptions, Unit};
    /// let saturday = DateTime::utc_ymd(2017, 5, 20).unwrap().set_locale("en-US");
    /// let sunday = DateTime::utc_ymd(2017, 5, 21).unwrap();
    /// assert!(saturday.has_same(&sunday, Unit::Week));
    /// // US weeks start on Sunday.
    /// let locale_weeks = StartOfOptions { use_locale_weeks: true };
    /// assert!(!saturday.has_same_with(&sunday, Unit::Week, locale_weeks));
    /// ```
    pub fn has_same_with(&self, other: &DateTime, unit: Unit, o: StartOfOptions) -> bool {
        // Nothing is rejected here: the question has an answer whatever
        // the disambiguation setting is. `LuxonCompat` asks for Luxon's
        // own `startOf`.
        let policy = match crate::settings::disambiguation() {
            Disambiguation::LuxonCompat => Disambiguation::LuxonCompat,
            _ => Disambiguation::Earlier,
        };
        let Ok(adjusted) = self.keep_local_in(&other.zone, Disambiguation::Earlier) else {
            return false;
        };
        let Ok(start) = adjusted.start_of_impl(unit, o, policy) else {
            return false;
        };
        // A unit whose end is not representable has no members (Luxon:
        // the comparison with an invalid end is false).
        let Ok(end) = adjusted.end_of_impl(unit, o, policy) else {
            return false;
        };
        start.ts <= other.ts && other.ts <= end.ts
    }

    /// Luxon `equals`: same instant, same zone and same locale
    /// configuration (locale, numbering system, output calendar; week
    /// settings are not compared).
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 5, 15).unwrap();
    /// assert!(dt.equals(&dt.clone()));
    /// assert!(!dt.equals(&dt.to_utc_offset(60).unwrap()));
    /// assert!(!dt.equals(&dt.set_locale("en-GB")));
    /// ```
    pub fn equals(&self, other: &DateTime) -> bool {
        self.ts == other.ts && self.zone == other.zone && self.loc.equals(&other.loc)
    }
}
