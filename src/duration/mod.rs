// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP3
//! `Duration`: an unanchored bag of unit quantities.
//!
//! This file holds the value itself: the struct, the constructors from
//! numbers and objects, the getters, unit-wise arithmetic, `IntoDuration`
//! and the std traits. Unit conversion is in `shift`, the conversion tables
//! in `matrix`, text in `iso`, `format` and `human`.

pub(crate) mod format;
pub(crate) mod human;
pub(crate) mod iso;
pub(crate) mod matrix;
pub(crate) mod shift;

pub use format::{DurationFormatOptions, SignMode};
pub use human::{HumanOptions, ListStyle, ListType, SignDisplay, UnitDisplay};
pub use matrix::ConversionMatrix;

use crate::error::{Error, Result};
use crate::locale::LocaleConfig;
use crate::locale::numbering::NumberingSystem;
use crate::options::LocaleOptions;
use crate::settings::ctx;
use crate::unit::{DurationObject, Unit};
use crate::util::num::{f64_to_i64_trunc, js_number_to_string};
use std::fmt;
use std::sync::Arc;

/// Which conversion table a duration uses between units.
///
/// ```
/// assert_eq!(xtime::ConversionAccuracy::default(), xtime::ConversionAccuracy::Casual);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConversionAccuracy {
    /// 365-day years, 30-day months. Luxon's default.
    #[default]
    Casual,
    /// Average Gregorian years (365.2425 days) and months.
    Longterm,
}

/// The conversion table of a duration.
#[derive(Debug, Clone)]
pub(crate) enum Matrix {
    /// [`ConversionMatrix::CASUAL`]
    Casual,
    /// [`ConversionMatrix::LONGTERM`]
    Longterm,
    /// A caller-supplied table.
    Custom(Arc<ConversionMatrix>),
}

/// Options for creating a `Duration` (Luxon's `opts` of
/// `Duration.fromObject`) and for `Duration::reconfigure`.
///
/// ```
/// use xtime::{ConversionAccuracy, Duration, DurationObject, DurationOptions};
/// let opts = DurationOptions::new().locale("en-GB").conversion_accuracy(ConversionAccuracy::Longterm);
/// let d = Duration::from_object_with(DurationObject::new().years(1), &opts).unwrap();
/// assert_eq!(d.locale(), "en-GB");
/// assert_eq!(d.conversion_accuracy(), ConversionAccuracy::Longterm);
/// ```
#[derive(Debug, Clone, Default)]
pub struct DurationOptions {
    pub(crate) loc: LocaleOptions,
    pub(crate) conversion_accuracy: Option<ConversionAccuracy>,
    pub(crate) matrix: Option<Arc<ConversionMatrix>>,
}

impl DurationOptions {
    /// Options with nothing set.
    ///
    /// ```
    /// let _ = xtime::DurationOptions::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the locale tag.
    ///
    /// ```
    /// let _ = xtime::DurationOptions::new().locale("fr");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.loc = self.loc.locale(tag);
        self
    }

    /// Sets the numbering system.
    ///
    /// ```
    /// let _ = xtime::DurationOptions::new().numbering_system(xtime::NumberingSystem::Arab);
    /// ```
    #[must_use]
    pub fn numbering_system(mut self, ns: NumberingSystem) -> Self {
        self.loc = self.loc.numbering_system(ns);
        self
    }

    /// Chooses the casual or the longterm conversion table.
    ///
    /// ```
    /// let _ = xtime::DurationOptions::new().conversion_accuracy(xtime::ConversionAccuracy::Longterm);
    /// ```
    #[must_use]
    pub fn conversion_accuracy(mut self, accuracy: ConversionAccuracy) -> Self {
        self.conversion_accuracy = Some(accuracy);
        self
    }

    /// Supplies a custom conversion table; it takes precedence over the
    /// accuracy.
    ///
    /// ```
    /// let _ = xtime::DurationOptions::new().matrix(xtime::ConversionMatrix::CASUAL);
    /// ```
    #[must_use]
    pub fn matrix(mut self, matrix: ConversionMatrix) -> Self {
        self.matrix = Some(Arc::new(matrix));
        self
    }
}

/// An amount of time expressed in units (years … milliseconds), not tied to
/// any calendar position. Immutable; every operation returns a new value.
///
/// ```
/// use xtime::{Duration, DurationObject, Unit};
/// let d = Duration::from_object(DurationObject::new().hours(1).minutes(30)).unwrap();
/// assert_eq!(d.hours(), 1.0);
/// assert_eq!(d.get(Unit::Minute), 30.0);
/// assert!(d.has(Unit::Hour) && !d.has(Unit::Day));
/// ```
#[derive(Clone)]
pub struct Duration {
    /// Indexed by `Unit::index()`. `None` means the unit was not given.
    /// Invariant: every value is finite.
    values: [Option<f64>; 9],
    loc: LocaleConfig,
    accuracy: ConversionAccuracy,
    matrix: Matrix,
}

/// Anything that can be used where a duration is expected: [`Duration`],
/// `&Duration`, [`DurationObject`], `i64` milliseconds, or
/// `std::time::Duration`.
///
/// ```
/// use xtime::{DurationObject, IntoDuration};
/// assert_eq!(1500i64.into_duration().unwrap().milliseconds(), 1500.0);
/// assert_eq!(DurationObject::new().days(2).into_duration().unwrap().days(), 2.0);
/// assert!(DurationObject::new().days(f64::NAN).into_duration().is_err());
/// ```
pub trait IntoDuration {
    /// Converts the value. Fails only for a [`DurationObject`] holding a
    /// NaN or infinite value.
    fn into_duration(self) -> Result<Duration>;
}

impl IntoDuration for Duration {
    fn into_duration(self) -> Result<Duration> {
        Ok(self)
    }
}

impl IntoDuration for &Duration {
    fn into_duration(self) -> Result<Duration> {
        Ok(self.clone())
    }
}

impl IntoDuration for DurationObject {
    fn into_duration(self) -> Result<Duration> {
        Duration::from_object(self)
    }
}

impl IntoDuration for i64 {
    /// Milliseconds.
    fn into_duration(self) -> Result<Duration> {
        Ok(Duration::from_millis(self))
    }
}

impl IntoDuration for std::time::Duration {
    fn into_duration(self) -> Result<Duration> {
        Ok(Duration::from(self))
    }
}

macro_rules! single_unit_constructors {
    ($($(#[$doc:meta])* $name:ident => $unit:expr),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $name(v: i64) -> Duration {
                Duration::single($unit, v)
            }
        )*
    };
}

macro_rules! unit_getters {
    ($($(#[$doc:meta])* $name:ident => $unit:expr),* $(,)?) => {
        $(
            $(#[$doc])*
            pub fn $name(&self) -> f64 {
                self.get($unit)
            }
        )*
    };
}

impl Duration {
    /// The raw constructor. Callers uphold the invariant that every value
    /// is finite.
    pub(crate) fn from_values(
        values: [Option<f64>; 9],
        loc: LocaleConfig,
        accuracy: ConversionAccuracy,
        matrix: Matrix,
    ) -> Duration {
        Duration {
            values,
            loc,
            accuracy,
            matrix,
        }
    }

    /// The nine values in `Unit::ALL` order.
    pub(crate) fn values(&self) -> &[Option<f64>; 9] {
        &self.values
    }

    /// The locale configuration.
    pub(crate) fn loc(&self) -> &LocaleConfig {
        &self.loc
    }

    /// The conversion table handle (for the packages that build durations
    /// from other durations, such as `DateTime::diff`).
    #[allow(dead_code)] // no caller inside the duration module itself
    pub(crate) fn matrix_handle(&self) -> &Matrix {
        &self.matrix
    }

    fn single(unit: Unit, v: i64) -> Duration {
        let mut values = [None; 9];
        if let Some(slot) = values.get_mut(unit.index()) {
            // An i64 above 2^53 is rounded to the nearest f64, as in JavaScript.
            *slot = Some(v as f64);
        }
        Duration::from_values(
            values,
            LocaleConfig::from_ctx(&ctx()),
            ConversionAccuracy::Casual,
            Matrix::Casual,
        )
    }

    /// Luxon `Duration.fromMillis`: a duration of that many milliseconds.
    ///
    /// ```
    /// use xtime::Duration;
    /// assert_eq!(Duration::from_millis(1500).milliseconds(), 1500.0);
    /// ```
    pub fn from_millis(ms: i64) -> Duration {
        Duration::single(Unit::Millisecond, ms)
    }

    /// Luxon `Duration.fromObject`. Fails with `InvalidArgument` when a
    /// value is NaN or infinite. An empty object gives an empty duration.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().days(1.5)).unwrap();
    /// assert_eq!(d.days(), 1.5);
    /// assert!(Duration::from_object(DurationObject::new().days(f64::INFINITY)).is_err());
    /// ```
    pub fn from_object(obj: DurationObject) -> Result<Duration> {
        Duration::from_object_with(obj, &DurationOptions::default())
    }

    /// [`Duration::from_object`] with locale, numbering system, conversion
    /// accuracy or a custom matrix.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, DurationOptions, NumberingSystem};
    /// let opts = DurationOptions::new().numbering_system(NumberingSystem::Arab);
    /// let d = Duration::from_object_with(DurationObject::new().hours(2), &opts).unwrap();
    /// assert_eq!(d.numbering_system(), Some(NumberingSystem::Arab));
    /// ```
    pub fn from_object_with(obj: DurationObject, o: &DurationOptions) -> Result<Duration> {
        let values = obj.to_array();
        if let Some(bad) = values.iter().flatten().find(|v| !v.is_finite()) {
            return Err(Error::invalid_unit_value(*bad));
        }
        let loc = LocaleConfig::from_options(&o.loc, &ctx())?;
        let accuracy = o.conversion_accuracy.unwrap_or_default();
        let matrix = match (&o.matrix, accuracy) {
            (Some(custom), _) => Matrix::Custom(custom.clone()),
            (None, ConversionAccuracy::Casual) => Matrix::Casual,
            (None, ConversionAccuracy::Longterm) => Matrix::Longterm,
        };
        Ok(Duration::from_values(values, loc, accuracy, matrix))
    }

    single_unit_constructors! {
        /// A duration of `v` years (extension). Fractions go through
        /// [`Duration::from_object`].
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_years(2).years(), 2.0);
        /// ```
        from_years => Unit::Year,
        /// A duration of `v` quarters (extension).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_quarters(2).quarters(), 2.0);
        /// ```
        from_quarters => Unit::Quarter,
        /// A duration of `v` months (extension).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_months(-1).months(), -1.0);
        /// ```
        from_months => Unit::Month,
        /// A duration of `v` weeks (extension).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_weeks(1).weeks(), 1.0);
        /// ```
        from_weeks => Unit::Week,
        /// A duration of `v` days (extension).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_days(3).days(), 3.0);
        /// ```
        from_days => Unit::Day,
        /// A duration of `v` hours (extension).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_hours(36).hours(), 36.0);
        /// ```
        from_hours => Unit::Hour,
        /// A duration of `v` minutes (extension).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_minutes(90).minutes(), 90.0);
        /// ```
        from_minutes => Unit::Minute,
        /// A duration of `v` seconds (extension).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_seconds(5).seconds(), 5.0);
        /// ```
        from_seconds => Unit::Second,
        /// A duration of `v` milliseconds (extension; same as
        /// [`Duration::from_millis`]).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_milliseconds(5).milliseconds(), 5.0);
        /// ```
        from_milliseconds => Unit::Millisecond,
    }

    /// The locale tag.
    ///
    /// ```
    /// assert_eq!(xtime::Duration::from_days(1).locale(), "en-US");
    /// ```
    pub fn locale(&self) -> &str {
        self.loc.locale.tag()
    }

    /// The explicitly configured numbering system, if any.
    ///
    /// ```
    /// assert_eq!(xtime::Duration::from_days(1).numbering_system(), None);
    /// ```
    pub fn numbering_system(&self) -> Option<NumberingSystem> {
        self.loc.numbering
    }

    /// The conversion accuracy.
    ///
    /// ```
    /// use xtime::{ConversionAccuracy, Duration};
    /// assert_eq!(Duration::from_days(1).conversion_accuracy(), ConversionAccuracy::Casual);
    /// ```
    pub fn conversion_accuracy(&self) -> ConversionAccuracy {
        self.accuracy
    }

    /// The conversion table in use.
    ///
    /// ```
    /// use xtime::{ConversionMatrix, Duration, Unit};
    /// assert_eq!(Duration::from_days(1).matrix().ratio(Unit::Day, Unit::Hour), Some(24.0));
    /// assert_eq!(Duration::from_days(1).matrix(), &ConversionMatrix::CASUAL);
    /// ```
    pub fn matrix(&self) -> &ConversionMatrix {
        match &self.matrix {
            Matrix::Casual => &ConversionMatrix::CASUAL,
            Matrix::Longterm => &ConversionMatrix::LONGTERM,
            Matrix::Custom(m) => m,
        }
    }

    unit_getters! {
        /// The years (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_years(3).years(), 3.0);
        /// ```
        years => Unit::Year,
        /// The quarters (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_years(3).quarters(), 0.0);
        /// ```
        quarters => Unit::Quarter,
        /// The months (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_months(3).months(), 3.0);
        /// ```
        months => Unit::Month,
        /// The weeks (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_weeks(3).weeks(), 3.0);
        /// ```
        weeks => Unit::Week,
        /// The days (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_days(3).days(), 3.0);
        /// ```
        days => Unit::Day,
        /// The hours (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_hours(3).hours(), 3.0);
        /// ```
        hours => Unit::Hour,
        /// The minutes (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_minutes(3).minutes(), 3.0);
        /// ```
        minutes => Unit::Minute,
        /// The seconds (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_seconds(3).seconds(), 3.0);
        /// ```
        seconds => Unit::Second,
        /// The milliseconds (0 when not set).
        ///
        /// ```
        /// assert_eq!(xtime::Duration::from_millis(3).milliseconds(), 3.0);
        /// ```
        milliseconds => Unit::Millisecond,
    }

    /// The value of one unit; 0 when the unit is not set. A stored negative
    /// zero reads as 0, like Luxon's getters.
    ///
    /// ```
    /// use xtime::{Duration, Unit};
    /// assert_eq!(Duration::from_hours(2).get(Unit::Hour), 2.0);
    /// assert_eq!(Duration::from_hours(2).get(Unit::Minute), 0.0);
    /// ```
    pub fn get(&self, unit: Unit) -> f64 {
        // Adding +0.0 turns -0.0 into +0.0 and changes nothing else
        // (Luxon: `values[unit] || 0`).
        self.raw(unit).unwrap_or(0.0) + 0.0
    }

    /// The stored value of one unit, `None` when the unit is not set.
    pub(crate) fn raw(&self, unit: Unit) -> Option<f64> {
        self.values.get(unit.index()).copied().flatten()
    }

    /// `true` when the unit is set, even to zero (extension; Luxon's "key
    /// present in the values object").
    ///
    /// ```
    /// use xtime::{Duration, Unit};
    /// assert!(Duration::from_hours(0).has(Unit::Hour));
    /// assert!(!Duration::from_hours(0).has(Unit::Minute));
    /// ```
    pub fn has(&self, unit: Unit) -> bool {
        self.raw(unit).is_some()
    }

    /// A copy with other values and the same locale, accuracy and matrix
    /// (Luxon `clone(dur, {values}, true)`). Callers pass finite values.
    pub(crate) fn with_values(&self, values: [Option<f64>; 9]) -> Duration {
        Duration {
            values,
            loc: self.loc.clone(),
            accuracy: self.accuracy,
            matrix: self.matrix.clone(),
        }
    }

    /// [`Duration::with_values`] after checking that every value is finite.
    fn with_checked_values(&self, values: [Option<f64>; 9]) -> Result<Duration> {
        match values.iter().flatten().find(|v| !v.is_finite()) {
            Some(bad) => Err(Error::invalid_unit_value(*bad)),
            None => Ok(self.with_values(values)),
        }
    }

    /// Luxon `Duration#set`: a copy with the given units replaced; other
    /// units are kept. Fails with `InvalidArgument` when a new value is NaN
    /// or infinite.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().hours(1).minutes(30)).unwrap();
    /// let e = d.set(DurationObject::new().minutes(5).seconds(2)).unwrap();
    /// assert_eq!(e.to_object(), DurationObject::new().hours(1).minutes(5).seconds(2));
    /// assert!(d.set(DurationObject::new().hours(f64::NAN)).is_err());
    /// ```
    pub fn set(&self, values: DurationObject) -> Result<Duration> {
        let mut mixed = self.values;
        for (slot, new) in mixed.iter_mut().zip(values.to_array()) {
            if new.is_some() {
                *slot = new;
            }
        }
        self.with_checked_values(mixed)
    }

    /// Luxon `Duration#reconfigure`: a copy with another locale, numbering
    /// system, conversion accuracy or matrix. Options that are not set keep
    /// their current value.
    ///
    /// Unlike Luxon, changing the accuracy also switches the conversion
    /// table (quirk 6); a custom matrix is kept only when the options name
    /// neither an accuracy nor a matrix.
    ///
    /// This method cannot fail, so it applies every option it can: a
    /// locale tag that asks (through `-u-ca-`) for a calendar xtime does
    /// not have is used without that keyword (a duration prints no
    /// calendar field), and the numbering system, accuracy and matrix of
    /// the same call still apply. [`Duration::from_object_with`] reports
    /// such a tag as `UnsupportedCalendar` instead.
    ///
    /// ```
    /// use xtime::{ConversionAccuracy, Duration, DurationOptions, Unit};
    /// let year = Duration::from_years(1);
    /// assert_eq!(year.as_unit(Unit::Day), 365.0);
    /// let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm).locale("en-GB");
    /// let long = year.reconfigure(&o);
    /// assert_eq!(long.as_unit(Unit::Day), 365.2425);
    /// assert_eq!(long.locale(), "en-GB");
    /// use xtime::NumberingSystem;
    /// let o = DurationOptions::new().locale("fr-u-ca-hebrew").numbering_system(NumberingSystem::Arab);
    /// let d = year.reconfigure(&o);
    /// assert_eq!((d.locale(), d.numbering_system()), ("fr", Some(NumberingSystem::Arab)));
    /// ```
    pub fn reconfigure(&self, o: &DurationOptions) -> Duration {
        let ctx = ctx();
        let loc = self.loc.merged(&o.loc, &ctx).unwrap_or_else(|_| {
            // Only an unsupported calendar keyword in the new tag can
            // fail: drop that keyword and keep everything else.
            let mut valid = o.loc.clone();
            valid.locale = valid
                .locale
                .map(|tag| crate::locale::without_unsupported_calendar(&tag));
            self.loc
                .merged(&valid, &ctx)
                .unwrap_or_else(|_| self.loc.clone())
        });
        let accuracy = o.conversion_accuracy.unwrap_or(self.accuracy);
        let matrix = match (&o.matrix, o.conversion_accuracy) {
            (Some(custom), _) => Matrix::Custom(custom.clone()),
            (None, Some(ConversionAccuracy::Casual)) => Matrix::Casual,
            (None, Some(ConversionAccuracy::Longterm)) => Matrix::Longterm,
            (None, None) => self.matrix.clone(),
        };
        Duration {
            values: self.values,
            loc,
            accuracy,
            matrix,
        }
    }

    /// Luxon `Duration#plus`: unit-wise sum; no normalization. The result
    /// has every unit that either side has, and keeps the locale and the
    /// conversion table of `self`. Fails when the argument is invalid or a
    /// sum overflows to infinity.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_hours(1).plus(1000).unwrap();
    /// assert_eq!(d.to_object(), DurationObject::new().hours(1).milliseconds(1000));
    /// let tenth = Duration::from_object(DurationObject::new().hours(0.1)).unwrap();
    /// assert_eq!(tenth.plus(DurationObject::new().hours(0.2)).unwrap().hours(), 0.30000000000000004);
    /// ```
    pub fn plus(&self, d: impl IntoDuration) -> Result<Duration> {
        let other = d.into_duration()?;
        self.combine(&other, false)
    }

    /// Luxon `Duration#minus`: unit-wise difference; no normalization.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().hours(1).minutes(5)).unwrap();
    /// let e = d.minus(DurationObject::new().hours(2)).unwrap();
    /// assert_eq!(e.to_object(), DurationObject::new().hours(-1).minutes(5));
    /// ```
    pub fn minus(&self, d: impl IntoDuration) -> Result<Duration> {
        let other = d.into_duration()?;
        self.combine(&other, true)
    }

    /// `self + other` (or `self - other`), unit by unit, over the union of
    /// the units.
    fn combine(&self, other: &Duration, subtract: bool) -> Result<Duration> {
        let mut result = [None; 9];
        for (unit, slot) in Unit::ALL.into_iter().zip(result.iter_mut()) {
            if self.has(unit) || other.has(unit) {
                // Luxon: `dur.get(k) + this.get(k)`, with `dur` negated
                // first for `minus` (a zero stays +0).
                let theirs = other.get(unit);
                let theirs = if subtract && theirs != 0.0 {
                    -theirs
                } else {
                    theirs
                };
                *slot = Some(theirs + self.get(unit));
            }
        }
        self.with_checked_values(result)
    }

    /// Luxon `Duration#negate`: every value negated (never producing −0).
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().hours(0).minutes(5)).unwrap();
    /// let n = d.negate();
    /// assert_eq!(n.to_object(), DurationObject::new().hours(0).minutes(-5));
    /// assert!(n.to_object().hours.unwrap().is_sign_positive());
    /// ```
    pub fn negate(&self) -> Duration {
        let mut values = self.values;
        for v in values.iter_mut().flatten() {
            *v = if *v == 0.0 { 0.0 } else { -*v };
        }
        self.with_values(values)
    }

    /// Luxon `Duration#mapUnits`: applies `f` to every set unit, largest
    /// first. Fails when `f` returns NaN or an infinity.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, Unit};
    /// let d = Duration::from_object(DurationObject::new().hours(1).minutes(30)).unwrap();
    /// let doubled = d.map_units(|v, _| v * 2.0).unwrap();
    /// assert_eq!(doubled.to_object(), DurationObject::new().hours(2).minutes(60));
    /// let hours_only = d.map_units(|v, u| if u == Unit::Hour { v * 2.0 } else { v }).unwrap();
    /// assert_eq!(hours_only.to_object(), DurationObject::new().hours(2).minutes(30));
    /// assert!(d.map_units(|v, _| v / 0.0).is_err());
    /// ```
    pub fn map_units(&self, mut f: impl FnMut(f64, Unit) -> f64) -> Result<Duration> {
        let mut values = self.values;
        for (unit, slot) in Unit::ALL.into_iter().zip(values.iter_mut()) {
            if let Some(v) = slot {
                *v = f(*v, unit);
            }
        }
        self.with_checked_values(values)
    }

    /// Luxon `Duration#toObject`: the set units.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let obj = DurationObject::new().hours(1).seconds(2.5);
    /// assert_eq!(Duration::from_object(obj).unwrap().to_object(), obj);
    /// ```
    pub fn to_object(&self) -> DurationObject {
        DurationObject::from_array(&self.values)
    }

    /// Luxon `Duration#equals`: equal values unit by unit (a missing unit
    /// equals zero) and equal locale configuration (tag, numbering system,
    /// output calendar). Conversion accuracy is not compared (quirk 22).
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, DurationOptions};
    /// let a = Duration::from_hours(1);
    /// let b = Duration::from_object(DurationObject::new().hours(1).minutes(0)).unwrap();
    /// assert!(a.equals(&b));
    /// assert!(!a.equals(&Duration::from_minutes(60)));
    /// assert!(!a.equals(&a.reconfigure(&DurationOptions::new().locale("en-GB"))));
    /// ```
    pub fn equals(&self, other: &Duration) -> bool {
        self.loc.equals(&other.loc) && self == other
    }
}

impl PartialEq for Duration {
    /// Unit by unit, a missing unit equals zero. Locale and conversion
    /// accuracy are not compared; see [`Duration::equals`] for Luxon's
    /// stricter check.
    fn eq(&self, other: &Duration) -> bool {
        Unit::ALL.into_iter().all(|u| self.get(u) == other.get(u))
    }
}

impl fmt::Debug for Duration {
    /// Luxon's inspect text: `Duration { values: {"hours":1,"minutes":30} }`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Duration { values: {")?;
        let mut first = true;
        for unit in Unit::ALL {
            if let Some(v) = self.values.get(unit.index()).copied().flatten() {
                if !first {
                    f.write_str(",")?;
                }
                first = false;
                write!(f, "\"{}\":{}", unit.plural(), js_number_to_string(v))?;
            }
        }
        f.write_str("} }")
    }
}

/// `a + b` is [`Duration::plus`] and returns a `Result`, because a sum can
/// overflow to infinity. A chain therefore needs `?` between the steps
/// (`((a + b)? + c)?`); for sums of several durations call
/// [`Duration::plus`] and use `?`, or fold with `try_fold`.
///
/// ```
/// use xtime::Duration;
/// let sum = (Duration::from_hours(1) + Duration::from_minutes(30)).unwrap();
/// assert_eq!((sum.hours(), sum.minutes()), (1.0, 30.0));
/// let parts = [Duration::from_hours(1), Duration::from_hours(2), Duration::from_hours(3)];
/// let total = parts
///     .iter()
///     .try_fold(Duration::from_hours(0), |acc, d| acc.plus(d))
///     .unwrap();
/// assert_eq!(total.hours(), 6.0);
/// ```
impl std::ops::Add for Duration {
    type Output = Result<Duration>;
    /// [`Duration::plus`].
    fn add(self, rhs: Duration) -> Result<Duration> {
        self.plus(rhs)
    }
}

/// `a - b` is [`Duration::minus`] and returns a `Result`, like `a + b`.
///
/// ```
/// use xtime::Duration;
/// let d = (Duration::from_hours(3) - Duration::from_hours(1)).unwrap();
/// assert_eq!(d.hours(), 2.0);
/// ```
impl std::ops::Sub for Duration {
    type Output = Result<Duration>;
    /// [`Duration::minus`].
    fn sub(self, rhs: Duration) -> Result<Duration> {
        self.minus(rhs)
    }
}

impl std::ops::Neg for Duration {
    type Output = Duration;
    /// [`Duration::negate`].
    fn neg(self) -> Duration {
        self.negate()
    }
}

impl From<std::time::Duration> for Duration {
    /// Whole seconds and the millisecond part: `{seconds, milliseconds}`.
    /// Sub-millisecond precision is dropped.
    ///
    /// ```
    /// let d = xtime::Duration::from(std::time::Duration::from_millis(2500));
    /// assert_eq!((d.seconds(), d.milliseconds()), (2.0, 500.0));
    /// ```
    fn from(d: std::time::Duration) -> Duration {
        let mut values = [None; 9];
        if let Some(slot) = values.get_mut(Unit::Second.index()) {
            // A u64 above 2^53 is rounded to the nearest f64.
            *slot = Some(d.as_secs() as f64);
        }
        if let Some(slot) = values.get_mut(Unit::Millisecond.index()) {
            *slot = Some(f64::from(d.subsec_millis()));
        }
        Duration::from_values(
            values,
            LocaleConfig::from_ctx(&ctx()),
            ConversionAccuracy::Casual,
            Matrix::Casual,
        )
    }
}

impl TryFrom<&Duration> for std::time::Duration {
    type Error = Error;

    /// Through [`Duration::to_millis`]. Fails for a negative duration or
    /// one too long for `std::time::Duration`.
    ///
    /// ```
    /// use xtime::Duration;
    /// let std_d = std::time::Duration::try_from(&Duration::from_minutes(2)).unwrap();
    /// assert_eq!(std_d, std::time::Duration::from_secs(120));
    /// assert!(std::time::Duration::try_from(&Duration::from_minutes(-2)).is_err());
    /// // Whole milliseconds convert exactly.
    /// let std_d = std::time::Duration::try_from(&Duration::from_millis(21_418_012_558)).unwrap();
    /// assert_eq!(std_d, std::time::Duration::from_millis(21_418_012_558));
    /// ```
    fn try_from(d: &Duration) -> Result<std::time::Duration> {
        let millis = d.to_millis();
        // Whole milliseconds are converted as integers: dividing by 1000 in
        // floating point first would lose the last digits (12.558 s would
        // become 12.557999998 s).
        if millis >= 0.0 {
            if let Some(whole) = f64_to_i64_trunc(millis).and_then(|ms| u64::try_from(ms).ok()) {
                // 0 <= fraction < 1, so the nanoseconds are in 0..=1_000_000.
                let fraction = millis - millis.trunc();
                let nanos = f64_to_i64_trunc((fraction * 1_000_000.0).round())
                    .and_then(|n| u64::try_from(n).ok())
                    .unwrap_or(0);
                return Ok(std::time::Duration::from_millis(whole)
                    .saturating_add(std::time::Duration::from_nanos(nanos)));
            }
        }
        std::time::Duration::try_from_secs_f64(millis / 1000.0).map_err(|_| {
            Error::InvalidArgument(
                "the duration is negative or too long for std::time::Duration".to_string(),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Settings, SettingsOverride};

    #[test]
    fn shell_constructors_and_getters() {
        let d = Duration::from_object(
            DurationObject::new()
                .years(1)
                .quarters(2)
                .months(3)
                .weeks(4)
                .days(5)
                .hours(6)
                .minutes(7)
                .seconds(8)
                .milliseconds(9),
        )
        .unwrap();
        assert_eq!(
            (
                d.years(),
                d.quarters(),
                d.months(),
                d.weeks(),
                d.days(),
                d.hours(),
                d.minutes(),
                d.seconds(),
                d.milliseconds()
            ),
            (1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0)
        );
        for (i, u) in Unit::ALL.into_iter().enumerate() {
            assert_eq!(d.get(u), (i + 1) as f64);
            assert!(d.has(u));
            assert_eq!(d.values()[i], Some((i + 1) as f64));
        }
        let empty = Duration::from_object(DurationObject::new()).unwrap();
        assert!(
            Unit::ALL
                .into_iter()
                .all(|u| !empty.has(u) && empty.get(u) == 0.0)
        );
        assert_eq!(empty.to_object(), DurationObject::new());
        assert_eq!(
            Duration::from_millis(i64::MAX).milliseconds(),
            9.223372036854776e18
        );
        assert_eq!(Duration::from_days(-2).days(), -2.0);
        assert_eq!(Duration::from_millis(5), Duration::from_milliseconds(5));
    }

    #[test]
    fn non_finite_values_are_rejected() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let e = Duration::from_object(DurationObject::new().hours(1).seconds(bad)).unwrap_err();
            assert_eq!(e.kind(), crate::ErrorKind::InvalidArgument);
            assert!(e.reason().starts_with("Invalid unit value"));
        }
        assert!(
            Duration::from_object(DurationObject::new().years(1e308).milliseconds(5e-324)).is_ok()
        );
    }

    #[test]
    fn options_and_locale() {
        let d = Duration::from_days(1);
        assert_eq!(d.locale(), "en-US");
        assert_eq!(d.numbering_system(), None);
        assert_eq!(d.conversion_accuracy(), ConversionAccuracy::Casual);
        assert_eq!(d.matrix(), &ConversionMatrix::CASUAL);
        assert!(matches!(d.matrix_handle(), Matrix::Casual));

        let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
        let d = Duration::from_object_with(DurationObject::new().years(1), &o).unwrap();
        assert_eq!(d.matrix(), &ConversionMatrix::LONGTERM);
        let o = o.matrix(ConversionMatrix::CASUAL);
        let d = Duration::from_object_with(DurationObject::new().years(1), &o).unwrap();
        assert_eq!(d.conversion_accuracy(), ConversionAccuracy::Longterm);
        assert_eq!(d.matrix(), &ConversionMatrix::CASUAL);
        assert!(matches!(d.matrix_handle(), Matrix::Custom(_)));

        let _g = Settings::scoped(SettingsOverride::new().locale("en-GB"));
        assert_eq!(Duration::from_days(1).locale(), "en-GB");
        assert!(Duration::from_days(1).loc().specified);
    }

    #[test]
    fn equality_and_debug() {
        let a = Duration::from_object(DurationObject::new().hours(1)).unwrap();
        let b = Duration::from_object(DurationObject::new().hours(1).minutes(0)).unwrap();
        let c = Duration::from_object(DurationObject::new().minutes(60)).unwrap();
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(format!("{a:?}"), "Duration { values: {\"hours\":1} }");
        assert_eq!(
            format!("{b:?}"),
            "Duration { values: {\"hours\":1,\"minutes\":0} }"
        );
        let d =
            Duration::from_object(DurationObject::new().seconds(1.5).milliseconds(-250)).unwrap();
        assert_eq!(
            format!("{d:?}"),
            "Duration { values: {\"seconds\":1.5,\"milliseconds\":-250} }"
        );
        let empty = Duration::from_object(DurationObject::new()).unwrap();
        assert_eq!(format!("{empty:?}"), "Duration { values: {} }");
    }

    #[test]
    fn into_duration_impls() {
        let d = Duration::from_hours(2);
        assert_eq!((&d).into_duration().unwrap(), d);
        assert_eq!(d.clone().into_duration().unwrap(), d);
        assert_eq!(7i64.into_duration().unwrap().milliseconds(), 7.0);
        let std_d = std::time::Duration::new(3, 250_999_999);
        let x = std_d.into_duration().unwrap();
        assert_eq!((x.seconds(), x.milliseconds()), (3.0, 250.0));
        assert!(x.has(Unit::Second) && x.has(Unit::Millisecond) && !x.has(Unit::Minute));
        let max = Duration::from(std::time::Duration::MAX);
        assert!(max.seconds().is_finite());
        fn takes(d: impl IntoDuration) -> Result<Duration> {
            d.into_duration()
        }
        assert!(takes(DurationObject::new().weeks(1)).is_ok());
        assert!(takes(DurationObject::new().weeks(f64::NAN)).is_err());
    }
}
