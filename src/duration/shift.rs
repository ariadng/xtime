// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP3
//! Unit conversion: `shift_to`, `normalize`, `rescale`, `as_unit`,
//! `to_millis` (R§4.3 to R§4.5).
//!
//! `shift_values` is the `Duration#shiftTo` of Luxon **master at commit
//! `f427515`** ("Rewrite Duration#shiftTo and normalize…"), pass for pass
//! and operation for operation. That commit is later than the published
//! 3.7.2 release (it still reports `VERSION = "3.7.2"`), and the release
//! has an older algorithm: `shift_to`, `shift_to_all`, `normalize`,
//! `rescale`, and through them `as_unit`, `to_format`, `diff` and
//! `Interval::to_duration`, can return other numbers than
//! `npm i luxon@3.7.2` does. `docs/plan/deviations.md` lists the
//! differences. `shift_values_release` and `normalize_values_release`
//! are the release's algorithms, ported from the tag (`4262a38`,
//! `src/duration.js`); they run when the setting
//! `LuxonReference::Release372` is in effect.
//!
//! The results are bit-identical to that commit for units given in the
//! canonical order (years first). Luxon sums its working object in the
//! order the caller wrote the keys; a `Duration` here has no key order
//! and always starts from the canonical one (and, like a JavaScript
//! object, appends a unit the first time it is written). For a duration
//! Luxon was given in another order (`{days, weeks}`) the last digit of a
//! fractional result can differ.

use super::{ConversionMatrix, Duration};
use crate::unit::{Unit, UnitSet};

/// Luxon `durationToMillis`.
fn millis_with(matrix: &ConversionMatrix, values: &[Option<f64>; 9]) -> f64 {
    let mut sum = values
        .get(Unit::Millisecond.index())
        .copied()
        .flatten()
        .unwrap_or(0.0);
    // seconds, minutes, … years: Luxon's `reverseUnits.slice(1)`.
    for unit in Unit::ALL.into_iter().rev().skip(1) {
        if let Some(v) = values.get(unit.index()).copied().flatten() {
            if v != 0.0 {
                sum += v * matrix.conv(unit, Unit::Millisecond);
            }
        }
    }
    sum
}

/// `to_millis` of raw values with the casual matrix (used by
/// `DateTime::plus` for the time part).
#[allow(dead_code)] // called from the datetime module only
pub(crate) fn casual_millis(values: &[Option<f64>; 9]) -> f64 {
    millis_with(&ConversionMatrix::CASUAL, values)
}

/// Luxon `snapFloatingPoint`: the nearest integer when the value is within
/// a few ulps of it.
fn snap_floating_point(val: f64) -> f64 {
    let r = crate::util::num::js_round(val);
    if (val - r).abs() < 4.0 * f64::EPSILON * r.abs().max(1.0) {
        r
    } else {
        val
    }
}

/// JavaScript `Math.sign` reduced to what pass 2 needs: −1, 0 or 1 (NaN
/// counts as 0).
fn sign(v: f64) -> i8 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

/// Keeps the "every value is finite" invariant when a conversion overflows
/// (Luxon would store `Infinity` or `NaN`).
fn finite(v: f64) -> f64 {
    if v.is_nan() {
        0.0
    } else if v == f64::INFINITY {
        f64::MAX
    } else if v == f64::NEG_INFINITY {
        f64::MIN
    } else {
        v
    }
}

fn slot(built: &[Option<f64>; 9], unit: Unit) -> Option<f64> {
    built.get(unit.index()).copied().flatten()
}

fn add_to(built: &mut [Option<f64>; 9], unit: Unit, delta: f64) {
    if let Some(Some(v)) = built.get_mut(unit.index()) {
        *v += delta;
    }
}

fn put(built: &mut [Option<f64>; 9], unit: Unit, value: f64) {
    if let Some(s) = built.get_mut(unit.index()) {
        *s = Some(value);
    }
}

/// Luxon `Duration#shiftTo` on raw values. `units` must not be empty.
fn shift_values(
    values: &[Option<f64>; 9],
    units: UnitSet,
    matrix: &ConversionMatrix,
) -> [Option<f64>; 9] {
    // `accumulated`: the working copy, in JavaScript key order.
    let mut accumulated: Vec<(Unit, f64)> = Vec::with_capacity(Unit::ALL.len());
    for unit in Unit::ALL {
        if let Some(v) = values.get(unit.index()).copied().flatten() {
            accumulated.push((unit, v));
        }
    }
    let mut built: [Option<f64>; 9] = [None; 9];

    // Pass 1: build the target units, largest first. Each takes what it can
    // from everything still in `accumulated`; the running total in the
    // smallest unit so far gives the overall sign.
    let mut last_unit: Option<Unit> = None;
    let mut last_unit_total = 0.0_f64;
    for k in Unit::ALL {
        if !units.contains(k) {
            continue;
        }
        if let Some(last) = last_unit {
            last_unit_total *= matrix.conv(last, k);
        }
        last_unit = Some(k);

        let mut own = 0.0_f64;
        for (ak, av) in &mut accumulated {
            if *ak == k {
                own += *av;
            } else if k.index() > ak.index() {
                // A larger unit: whatever is left of it did not fit into
                // a higher target unit, so it is converted down.
                own += matrix.conv(*ak, k) * *av;
                *av = 0.0;
            } else {
                // A smaller unit: take its whole multiples.
                let conv = matrix.conv(k, *ak);
                let to_convert = (*av / conv).trunc();
                *av -= to_convert * conv;
                own += to_convert;
            }
        }

        own = snap_floating_point(own);
        // The fraction waits in `accumulated` for a smaller unit.
        // (An overflowed total has no fraction; Luxon would carry NaN.)
        let fraction = if own.is_finite() { own % 1.0 } else { 0.0 };
        match accumulated.iter_mut().find(|(ak, _)| *ak == k) {
            Some((_, av)) => *av = fraction,
            None => accumulated.push((k, fraction)),
        }
        put(&mut built, k, own.trunc());
        last_unit_total += own.trunc();
    }
    let Some(last_unit) = last_unit else {
        return *values;
    };

    // Leftovers go into the last unit (not snapped, as in Luxon).
    for (key, value) in &accumulated {
        if *value != 0.0 {
            let to_add = if *key == last_unit {
                *value
            } else {
                *value / matrix.conv(last_unit, *key)
            };
            add_to(&mut built, last_unit, to_add);
            last_unit_total += to_add;
        }
    }

    // Pass 2: make every unit agree with the overall sign by borrowing
    // from the next larger target unit.
    let overall_sign = sign(last_unit_total);
    if overall_sign != 0 {
        for (i, unit) in Unit::ALL.into_iter().rev().enumerate() {
            let Some(unit_value) = slot(&built, unit) else {
                continue;
            };
            let unit_sign = sign(unit_value);
            if unit_sign == 0 || unit_sign == overall_sign {
                continue;
            }
            let higher = Unit::ALL
                .into_iter()
                .rev()
                .skip(i.saturating_add(1))
                .find(|h| slot(&built, *h).is_some());
            if let Some(higher) = higher {
                let conv = matrix.conv(higher, unit);
                // Integer division by `conv`, rounded away from zero.
                let to_borrow = ((unit_value + (conv - 1.0) * f64::from(unit_sign)) / conv).trunc();
                add_to(&mut built, higher, to_borrow);
                add_to(&mut built, unit, -(to_borrow * conv));
            }
        }
    }

    // Pass 3: push fractions created by pass 2 down again. The last unit
    // keeps its fraction.
    for (i, unit) in Unit::ALL.into_iter().enumerate() {
        if unit == last_unit {
            continue;
        }
        let Some(unit_value) = slot(&built, unit) else {
            continue;
        };
        if unit_value.is_finite() && unit_value.fract() == 0.0 {
            continue;
        }
        let smaller = Unit::ALL
            .into_iter()
            .skip(i.saturating_add(1))
            .find(|s| slot(&built, *s).is_some());
        if let Some(smaller) = smaller {
            let conv = matrix.conv(unit, smaller);
            let unit_frac = unit_value % 1.0;
            put(&mut built, unit, unit_value.trunc());
            add_to(&mut built, smaller, unit_frac * conv);
        }
    }

    // Pass 4: carry overflow of the smaller units up, smallest target
    // first.
    for unit in Unit::ALL.into_iter().rev() {
        if !units.contains(unit) {
            continue;
        }
        for ak in Unit::ALL {
            if ak.index() <= unit.index() {
                continue;
            }
            let Some(av) = slot(&built, ak) else {
                continue;
            };
            let conv = matrix.conv(unit, ak);
            let to_convert = (av / conv).trunc();
            add_to(&mut built, unit, to_convert);
            add_to(&mut built, ak, -(to_convert * conv));
        }
    }

    for v in built.iter_mut().flatten() {
        *v = finite(*v);
    }
    built
}

/// `normalizeValues` of the published Luxon 3.7.2 release (tag commit
/// `4262a38`, `src/duration.js`), operation for operation: with the sign
/// of the whole as a factor, every unit rolls whole multiples up into the
/// next larger unit that is set (rounded with `floor`), then every
/// fraction is pushed down into the next smaller unit that is set.
fn normalize_values_release(matrix: &ConversionMatrix, vals: &mut [Option<f64>; 9]) {
    let factor = if millis_with(matrix, vals) < 0.0 {
        -1.0
    } else {
        1.0
    };
    // `orderedUnits.reduceRight`: smallest unit first.
    let mut previous: Option<Unit> = None;
    for current in Unit::ALL.into_iter().rev() {
        if slot(vals, current).is_none() {
            continue;
        }
        if let Some(prev) = previous {
            let previous_val = slot(vals, prev).unwrap_or(0.0) * factor;
            let conv = matrix.conv(current, prev);
            let roll_up = (previous_val / conv).floor();
            add_to(vals, current, roll_up * factor);
            add_to(vals, prev, -(roll_up * conv * factor));
        }
        previous = Some(current);
    }
    // `orderedUnits.reduce`: largest unit first.
    let mut previous: Option<Unit> = None;
    for current in Unit::ALL {
        if slot(vals, current).is_none() {
            continue;
        }
        if let Some(prev) = previous {
            let fraction = slot(vals, prev).unwrap_or(0.0) % 1.0;
            add_to(vals, prev, -fraction);
            add_to(vals, current, fraction * matrix.conv(prev, current));
        }
        previous = Some(current);
    }
}

/// `Duration#shiftTo` of the published Luxon 3.7.2 release (tag commit
/// `4262a38`), operation for operation: everything is boiled down into
/// the target units, largest first, and the result goes through
/// `normalizeValues`. Nothing is snapped. `units` must not be empty.
fn shift_values_release(
    values: &[Option<f64>; 9],
    units: UnitSet,
    matrix: &ConversionMatrix,
) -> [Option<f64>; 9] {
    let mut built: [Option<f64>; 9] = [None; 9];
    let mut accumulated: [Option<f64>; 9] = [None; 9];
    let mut last_unit: Option<Unit> = None;
    for k in Unit::ALL {
        let own_value = slot(values, k);
        if units.contains(k) {
            last_unit = Some(k);
            let mut own = 0.0_f64;
            // Everything not boiled down yet is boiled down to this unit.
            // Only larger units are in `accumulated` at this point.
            for ak in Unit::ALL {
                if let Some(av) = slot(&accumulated, ak) {
                    own += matrix.conv(ak, k) * av;
                    put(&mut accumulated, ak, 0.0);
                }
            }
            if let Some(v) = own_value {
                own += v;
            }
            let whole = own.trunc();
            put(&mut built, k, whole);
            put(
                &mut accumulated,
                k,
                (own * 1000.0 - whole * 1000.0) / 1000.0,
            );
        } else if let Some(v) = own_value {
            put(&mut accumulated, k, v);
        }
    }
    let Some(last_unit) = last_unit else {
        return *values;
    };
    // Anything left over becomes the decimal of the last unit.
    for key in Unit::ALL {
        if let Some(value) = slot(&accumulated, key) {
            if value != 0.0 {
                let to_add = if key == last_unit {
                    value
                } else {
                    value / matrix.conv(last_unit, key)
                };
                add_to(&mut built, last_unit, to_add);
            }
        }
    }
    normalize_values_release(matrix, &mut built);
    for v in built.iter_mut().flatten() {
        *v = finite(*v);
    }
    built
}

/// `Duration.fromObject(values).as("milliseconds")` with the casual
/// matrix as the published 3.7.2 release computes it (no snapping). Used
/// by `DateTime::plus` for the fractional part under
/// `LuxonReference::Release372`.
pub(crate) fn release_casual_millis(values: &[Option<f64>; 9]) -> f64 {
    let shifted = shift_values_release(
        values,
        UnitSet::EMPTY.with(Unit::Millisecond),
        &ConversionMatrix::CASUAL,
    );
    slot(&shifted, Unit::Millisecond).unwrap_or(0.0)
}

/// `Duration.fromMillis(ms).shiftTo(...units)` of the published 3.7.2
/// release with the casual matrix. Used by `DateTime::diff` for the time
/// units under `LuxonReference::Release372`.
pub(crate) fn release_shift_millis(ms: f64, units: UnitSet) -> [Option<f64>; 9] {
    let mut values: [Option<f64>; 9] = [None; 9];
    put(&mut values, Unit::Millisecond, ms);
    if units.is_empty() {
        return values;
    }
    shift_values_release(&values, units, &ConversionMatrix::CASUAL)
}

impl Duration {
    /// The units that are set.
    fn unit_set(&self) -> UnitSet {
        Unit::ALL
            .into_iter()
            .filter(|u| self.has(*u))
            .fold(UnitSet::EMPTY, UnitSet::with)
    }

    /// Luxon `Duration#as`: the whole duration expressed in one unit.
    ///
    /// A result within a few ulps of a whole number is that whole number
    /// (Luxon master). Under
    /// [`LuxonReference::Release372`](crate::LuxonReference) nothing is
    /// snapped, as in the published release.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, Unit};
    /// assert_eq!(Duration::from_hours(60).as_unit(Unit::Day), 2.5);
    /// assert_eq!(Duration::from_years(1).as_unit(Unit::Day), 365.0);
    /// let d = Duration::from_object(DurationObject::new().months(4).weeks(2).days(6)).unwrap();
    /// assert_eq!(d.as_unit(Unit::Day), 140.0);
    /// ```
    pub fn as_unit(&self, unit: Unit) -> f64 {
        self.shift_to(unit).get(unit)
    }

    /// Luxon `Duration#shiftTo`: the same duration expressed in exactly the
    /// given units. Larger units take whole amounts and the smallest unit
    /// keeps the fraction.
    ///
    /// - The units normally get the sign of the whole. The exception, as
    ///   in Luxon: a remainder of the opposite sign that is smaller than
    ///   one unit stays as it is, because there is nothing whole to
    ///   borrow. `{minutes: 1, seconds: -0.5}` shifted to minutes and
    ///   seconds is unchanged.
    /// - An empty set means "the units the duration already has", like
    ///   `shiftTo()` without arguments.
    /// - A result too large for a float is stored as the largest finite
    ///   number.
    /// - The algorithm is that of Luxon master at commit `f427515`, which
    ///   is later than the published 3.7.2 release; the release returns
    ///   other values for some inputs (`{weeks: 66}` shifted to years and
    ///   seconds has 8 467 200 seconds here and 8 380 800 there). Under
    ///   [`LuxonReference::Release372`](crate::LuxonReference) the
    ///   release's algorithm runs instead, and an empty set returns the
    ///   duration unchanged.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, Unit};
    /// let d = Duration::from_object(DurationObject::new().hours(1).seconds(30)).unwrap();
    /// let s = d.shift_to(Unit::Minute | Unit::Millisecond);
    /// assert_eq!(s.to_object(), DurationObject::new().minutes(60).milliseconds(30000));
    /// let s = Duration::from_minutes(-125).shift_to(Unit::Hour | Unit::Minute);
    /// assert_eq!(s.to_object(), DurationObject::new().hours(-2).minutes(-5));
    /// let mixed = Duration::from_object(DurationObject::new().minutes(1).seconds(-0.5)).unwrap();
    /// let s = mixed.shift_to(Unit::Minute | Unit::Second);
    /// assert_eq!((s.minutes(), s.seconds()), (1.0, -0.5));
    /// ```
    pub fn shift_to(&self, units: impl Into<UnitSet>) -> Duration {
        let mut units: UnitSet = units.into();
        if crate::settings::release372() {
            // The published release: `shiftTo()` returns the duration.
            if units.is_empty() {
                return self.clone();
            }
            return self.with_values(shift_values_release(self.values(), units, self.matrix()));
        }
        if units.is_empty() {
            units = self.unit_set();
        }
        if units.is_empty() {
            return self.clone();
        }
        self.with_values(shift_values(self.values(), units, self.matrix()))
    }

    /// Luxon `Duration#shiftToAll`: shifted to every unit except quarters.
    ///
    /// ```
    /// use xtime::{Duration, Unit};
    /// let d = Duration::from_millis(90_000).shift_to_all();
    /// assert_eq!((d.minutes(), d.seconds()), (1.0, 30.0));
    /// assert!(d.has(Unit::Year) && !d.has(Unit::Quarter));
    /// ```
    pub fn shift_to_all(&self) -> Duration {
        self.shift_to(UnitSet::ALL_EXCEPT_QUARTERS)
    }

    /// Luxon `Duration#normalize`: the same units with values carried
    /// (`{hours: 2, minutes: 90}` becomes `{hours: 3, minutes: 30}`).
    ///
    /// This is [`Duration::shift_to`] with the duration's own units, as on
    /// Luxon master (`f427515`), so the same exception applies: an
    /// opposite-sign remainder smaller than one unit is kept
    /// (`{minutes: 1, seconds: -0.5}` stays; the published 3.7.2 release
    /// returns `{minutes: 0, seconds: 59.5}`, and so does this function
    /// under [`LuxonReference::Release372`](crate::LuxonReference)).
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().hours(2).minutes(90)).unwrap();
    /// assert_eq!(d.normalize().to_object(), DurationObject::new().hours(3).minutes(30));
    /// let d = Duration::from_object(DurationObject::new().hours(12).minutes(-45)).unwrap();
    /// assert_eq!(d.normalize().to_object(), DurationObject::new().hours(11).minutes(15));
    /// ```
    pub fn normalize(&self) -> Duration {
        if crate::settings::release372() {
            let mut values = *self.values();
            normalize_values_release(self.matrix(), &mut values);
            for v in values.iter_mut().flatten() {
                *v = finite(*v);
            }
            return self.with_values(values);
        }
        self.shift_to(UnitSet::EMPTY)
    }

    /// Luxon `Duration#rescale`: shifted to all units, then the zero units
    /// removed (the definition of Luxon master, `f427515`; the published
    /// 3.7.2 release normalizes first and can give another split, which
    /// [`LuxonReference::Release372`](crate::LuxonReference) selects).
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_millis(90_000).rescale();
    /// assert_eq!(d.to_object(), DurationObject::new().minutes(1).seconds(30));
    /// ```
    pub fn rescale(&self) -> Duration {
        if crate::settings::release372() {
            return self.normalize().shift_to_all().remove_zeros();
        }
        self.shift_to_all().remove_zeros()
    }

    /// Luxon `Duration#removeZeros`: a copy without the units that are zero.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().years(2).days(0)).unwrap();
    /// assert_eq!(d.remove_zeros().to_object(), DurationObject::new().years(2));
    /// ```
    pub fn remove_zeros(&self) -> Duration {
        let mut values = *self.values();
        for slot in &mut values {
            if *slot == Some(0.0) {
                *slot = None;
            }
        }
        self.with_values(values)
    }

    /// Luxon `Duration#toMillis`: the total in milliseconds under the
    /// duration's conversion matrix.
    ///
    /// The sum is plain floating point, as in Luxon: for values beyond
    /// about 1e298 it can be infinite, or NaN when huge values of opposite
    /// sign meet.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// assert_eq!(Duration::from_months(1).to_millis(), 2_592_000_000.0);
    /// let d = Duration::from_object(DurationObject::new().hours(1.5).minutes(-30)).unwrap();
    /// assert_eq!(d.to_millis(), 3_600_000.0);
    /// ```
    pub fn to_millis(&self) -> f64 {
        millis_with(self.matrix(), self.values())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit::DurationObject;

    #[test]
    fn snap_and_sign() {
        assert_eq!(snap_floating_point(17.999999999999996), 18.0);
        assert_eq!(snap_floating_point(2.400000000000002), 2.400000000000002);
        assert_eq!(snap_floating_point(-0.5), -0.5);
        assert_eq!(snap_floating_point(1e-17), 0.0);
        assert_eq!(sign(f64::NAN), 0);
        assert_eq!(sign(-0.0), 0);
        assert_eq!((sign(-3.0), sign(2.0)), (-1, 1));
        assert_eq!(finite(f64::INFINITY), f64::MAX);
        assert_eq!(finite(f64::NEG_INFINITY), f64::MIN);
        assert_eq!(finite(f64::NAN), 0.0);
    }

    #[test]
    fn casual_millis_ignores_the_duration_matrix() {
        let values = DurationObject::new().years(1).milliseconds(1).to_array();
        assert_eq!(casual_millis(&values), 31_536_000_001.0);
        assert_eq!(casual_millis(&[None; 9]), 0.0);
        let values = DurationObject::new().days(1.5).hours(-12).to_array();
        assert_eq!(casual_millis(&values), 86_400_000.0);
    }

    #[test]
    fn overflow_stays_finite() {
        let d = Duration::from_object(DurationObject::new().years(1e300)).unwrap();
        let s = d.shift_to(Unit::Millisecond);
        assert_eq!(s.milliseconds(), f64::MAX);
        assert!(d.as_unit(Unit::Second).is_finite());
        assert_eq!(d.to_millis(), f64::INFINITY);
        let d = Duration::from_object(DurationObject::new().years(-1e300).days(1e305)).unwrap();
        for unit in Unit::ALL {
            assert!(d.as_unit(unit).is_finite());
            assert!(
                d.shift_to_all()
                    .values()
                    .iter()
                    .flatten()
                    .all(|v| v.is_finite())
            );
        }
    }
}
