// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Units, unit sets and the loose field objects used to build and take
//! apart dates and durations.

use crate::error::{Error, Result};
use crate::util::num::f64_to_i64_trunc;
use std::fmt;
use std::str::FromStr;

/// A duration unit, from largest to smallest.
///
/// ```
/// use xtime::Unit;
/// assert_eq!(Unit::Month.singular(), "month");
/// assert_eq!("Hours".parse::<Unit>().unwrap(), Unit::Hour);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Unit {
    /// Years.
    Year,
    /// Quarters (three months).
    Quarter,
    /// Months.
    Month,
    /// Weeks.
    Week,
    /// Days.
    Day,
    /// Hours.
    Hour,
    /// Minutes.
    Minute,
    /// Seconds.
    Second,
    /// Milliseconds.
    Millisecond,
}

impl Unit {
    /// Every unit, largest first (Luxon's `orderedUnits`).
    pub const ALL: [Unit; 9] = [
        Unit::Year,
        Unit::Quarter,
        Unit::Month,
        Unit::Week,
        Unit::Day,
        Unit::Hour,
        Unit::Minute,
        Unit::Second,
        Unit::Millisecond,
    ];

    /// The singular English name, as Luxon spells it.
    ///
    /// ```
    /// assert_eq!(xtime::Unit::Year.singular(), "year");
    /// ```
    pub fn singular(self) -> &'static str {
        match self {
            Unit::Year => "year",
            Unit::Quarter => "quarter",
            Unit::Month => "month",
            Unit::Week => "week",
            Unit::Day => "day",
            Unit::Hour => "hour",
            Unit::Minute => "minute",
            Unit::Second => "second",
            Unit::Millisecond => "millisecond",
        }
    }

    /// The plural English name, as Luxon spells it.
    ///
    /// ```
    /// assert_eq!(xtime::Unit::Year.plural(), "years");
    /// ```
    pub fn plural(self) -> &'static str {
        match self {
            Unit::Year => "years",
            Unit::Quarter => "quarters",
            Unit::Month => "months",
            Unit::Week => "weeks",
            Unit::Day => "days",
            Unit::Hour => "hours",
            Unit::Minute => "minutes",
            Unit::Second => "seconds",
            Unit::Millisecond => "milliseconds",
        }
    }

    /// Position in [`Unit::ALL`] (0 = years … 8 = milliseconds).
    pub(crate) const fn index(self) -> usize {
        match self {
            Unit::Year => 0,
            Unit::Quarter => 1,
            Unit::Month => 2,
            Unit::Week => 3,
            Unit::Day => 4,
            Unit::Hour => 5,
            Unit::Minute => 6,
            Unit::Second => 7,
            Unit::Millisecond => 8,
        }
    }

    /// The single bit of this unit inside a [`UnitSet`].
    const fn bit(self) -> u16 {
        match self {
            Unit::Year => 1,
            Unit::Quarter => 1 << 1,
            Unit::Month => 1 << 2,
            Unit::Week => 1 << 3,
            Unit::Day => 1 << 4,
            Unit::Hour => 1 << 5,
            Unit::Minute => 1 << 6,
            Unit::Second => 1 << 7,
            Unit::Millisecond => 1 << 8,
        }
    }
}

impl FromStr for Unit {
    type Err = Error;

    /// Luxon `Duration.normalizeUnit`: singular or plural, any ASCII case.
    /// Anything else is [`Error::InvalidUnit`].
    fn from_str(s: &str) -> Result<Unit> {
        for unit in Unit::ALL {
            if s.eq_ignore_ascii_case(unit.singular()) || s.eq_ignore_ascii_case(unit.plural()) {
                return Ok(unit);
            }
        }
        Err(Error::invalid_unit(s))
    }
}

impl fmt::Display for Unit {
    /// Writes the plural name.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.plural())
    }
}

impl std::ops::BitOr for Unit {
    type Output = UnitSet;
    fn bitor(self, rhs: Unit) -> UnitSet {
        UnitSet(self.bit() | rhs.bit())
    }
}

/// A set of [`Unit`]s.
///
/// ```
/// use xtime::{Unit, UnitSet};
/// let set = Unit::Month | Unit::Day;
/// assert!(set.contains(Unit::Day));
/// assert_eq!(set.iter().collect::<Vec<_>>(), vec![Unit::Month, Unit::Day]);
/// assert_eq!(UnitSet::from(Unit::Hour), UnitSet::EMPTY.with(Unit::Hour));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct UnitSet(u16);

impl UnitSet {
    /// The empty set.
    pub const EMPTY: UnitSet = UnitSet(0);
    /// Every unit except quarters (the units of Luxon's `shiftToAll`).
    pub const ALL_EXCEPT_QUARTERS: UnitSet = UnitSet(0b1_1111_1101);

    /// `true` when `u` is in the set.
    ///
    /// ```
    /// use xtime::{Unit, UnitSet};
    /// assert!(!UnitSet::ALL_EXCEPT_QUARTERS.contains(Unit::Quarter));
    /// ```
    pub fn contains(self, u: Unit) -> bool {
        self.0 & u.bit() != 0
    }

    /// The set with `u` added.
    ///
    /// ```
    /// use xtime::{Unit, UnitSet};
    /// assert!(UnitSet::EMPTY.with(Unit::Day).contains(Unit::Day));
    /// ```
    #[must_use]
    pub fn with(self, u: Unit) -> UnitSet {
        UnitSet(self.0 | u.bit())
    }

    /// The units of the set, largest first.
    ///
    /// ```
    /// use xtime::{Unit, UnitSet};
    /// assert_eq!(UnitSet::ALL_EXCEPT_QUARTERS.iter().count(), 8);
    /// ```
    pub fn iter(self) -> impl Iterator<Item = Unit> {
        Unit::ALL.into_iter().filter(move |u| self.contains(*u))
    }

    /// `true` when the set has no unit.
    ///
    /// ```
    /// assert!(xtime::UnitSet::EMPTY.is_empty());
    /// ```
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl From<Unit> for UnitSet {
    fn from(u: Unit) -> UnitSet {
        UnitSet(u.bit())
    }
}

impl From<&[Unit]> for UnitSet {
    fn from(units: &[Unit]) -> UnitSet {
        units.iter().fold(UnitSet::EMPTY, |set, u| set.with(*u))
    }
}

impl<const N: usize> From<[Unit; N]> for UnitSet {
    fn from(units: [Unit; N]) -> UnitSet {
        UnitSet::from(units.as_slice())
    }
}

impl std::ops::BitOr<Unit> for UnitSet {
    type Output = UnitSet;
    fn bitor(self, rhs: Unit) -> UnitSet {
        self.with(rhs)
    }
}

impl std::ops::BitOr for UnitSet {
    type Output = UnitSet;
    fn bitor(self, rhs: UnitSet) -> UnitSet {
        UnitSet(self.0 | rhs.0)
    }
}

/// A calendar or clock field of a `DateTime`.
///
/// ```
/// use xtime::DateField;
/// assert_eq!("weekNumber".parse::<DateField>().unwrap(), DateField::WeekNumber);
/// assert_eq!("Days".parse::<DateField>().unwrap(), DateField::Day);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DateField {
    /// Calendar year.
    Year,
    /// Quarter of the year, 1–4.
    Quarter,
    /// Month, 1–12.
    Month,
    /// Day of the month.
    Day,
    /// Hour, 0–23.
    Hour,
    /// Minute.
    Minute,
    /// Second.
    Second,
    /// Millisecond.
    Millisecond,
    /// ISO weekday, 1 = Monday … 7 = Sunday.
    Weekday,
    /// ISO week number.
    WeekNumber,
    /// ISO week-numbering year.
    WeekYear,
    /// Day of the year.
    Ordinal,
    /// Weekday counted from the locale's first day of the week.
    LocalWeekday,
    /// Week number under the locale's week rules.
    LocalWeekNumber,
    /// Week-numbering year under the locale's week rules.
    LocalWeekYear,
}

impl DateField {
    /// Luxon's camelCase name of the field.
    pub(crate) fn luxon_name(self) -> &'static str {
        match self {
            DateField::Year => "year",
            DateField::Quarter => "quarter",
            DateField::Month => "month",
            DateField::Day => "day",
            DateField::Hour => "hour",
            DateField::Minute => "minute",
            DateField::Second => "second",
            DateField::Millisecond => "millisecond",
            DateField::Weekday => "weekday",
            DateField::WeekNumber => "weekNumber",
            DateField::WeekYear => "weekYear",
            DateField::Ordinal => "ordinal",
            DateField::LocalWeekday => "localWeekday",
            DateField::LocalWeekNumber => "localWeekNumber",
            DateField::LocalWeekYear => "localWeekYear",
        }
    }

    /// The unit name Luxon uses in "unit out of range" explanations.
    pub(crate) fn range_name(self) -> &'static str {
        match self {
            DateField::WeekNumber | DateField::LocalWeekNumber => "week",
            DateField::WeekYear | DateField::LocalWeekYear => "weekYear",
            DateField::LocalWeekday => "weekday",
            other => other.luxon_name(),
        }
    }
}

impl FromStr for DateField {
    type Err = Error;

    /// Luxon `DateTime.normalizeUnit`, including the local-week names: any
    /// ASCII case, singular or plural. Anything else is
    /// [`Error::InvalidUnit`].
    fn from_str(s: &str) -> Result<DateField> {
        const NAMES: [(&str, DateField); 30] = [
            ("year", DateField::Year),
            ("years", DateField::Year),
            ("quarter", DateField::Quarter),
            ("quarters", DateField::Quarter),
            ("month", DateField::Month),
            ("months", DateField::Month),
            ("day", DateField::Day),
            ("days", DateField::Day),
            ("hour", DateField::Hour),
            ("hours", DateField::Hour),
            ("minute", DateField::Minute),
            ("minutes", DateField::Minute),
            ("second", DateField::Second),
            ("seconds", DateField::Second),
            ("millisecond", DateField::Millisecond),
            ("milliseconds", DateField::Millisecond),
            ("weekday", DateField::Weekday),
            ("weekdays", DateField::Weekday),
            ("weeknumber", DateField::WeekNumber),
            ("weeksnumber", DateField::WeekNumber),
            ("weeknumbers", DateField::WeekNumber),
            ("weekyear", DateField::WeekYear),
            ("weekyears", DateField::WeekYear),
            ("ordinal", DateField::Ordinal),
            ("localweekday", DateField::LocalWeekday),
            ("localweekdays", DateField::LocalWeekday),
            ("localweeknumber", DateField::LocalWeekNumber),
            ("localweeknumbers", DateField::LocalWeekNumber),
            ("localweekyear", DateField::LocalWeekYear),
            ("localweekyears", DateField::LocalWeekYear),
        ];
        for (name, field) in NAMES {
            if s.eq_ignore_ascii_case(name) {
                return Ok(field);
            }
        }
        Err(Error::invalid_unit(s))
    }
}

/// Luxon's object argument for `fromObject` and `set`, and the result of
/// `toObject`.
///
/// Values are loose (`i64`, any sign) so that Luxon's rollover in `set` can
/// be expressed; creation functions validate them.
///
/// ```
/// use xtime::DateObject;
/// let obj = DateObject::ymd(2017, 5, 15).hms(9, 10, 23);
/// assert_eq!(obj.year, Some(2017));
/// assert_eq!(obj.second, Some(23));
/// assert!(DateObject::new().is_empty());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct DateObject {
    /// Calendar year.
    pub year: Option<i64>,
    /// Month, 1–12.
    pub month: Option<i64>,
    /// Day of the month.
    pub day: Option<i64>,
    /// Day of the year.
    pub ordinal: Option<i64>,
    /// ISO week-numbering year.
    pub week_year: Option<i64>,
    /// ISO week number.
    pub week_number: Option<i64>,
    /// ISO weekday, 1 = Monday … 7 = Sunday.
    pub weekday: Option<i64>,
    /// Week-numbering year under the locale's week rules.
    pub local_week_year: Option<i64>,
    /// Week number under the locale's week rules.
    pub local_week_number: Option<i64>,
    /// Weekday counted from the locale's first day of the week.
    pub local_weekday: Option<i64>,
    /// Hour.
    pub hour: Option<i64>,
    /// Minute.
    pub minute: Option<i64>,
    /// Second.
    pub second: Option<i64>,
    /// Millisecond.
    pub millisecond: Option<i64>,
}

macro_rules! date_object_builders {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {
        $(
            $(#[$doc])*
            #[must_use]
            pub const fn $name(mut self, v: i64) -> Self {
                self.$name = Some(v);
                self
            }
        )*
    };
}

impl DateObject {
    /// An object with no field set.
    ///
    /// ```
    /// assert!(xtime::DateObject::new().is_empty());
    /// ```
    pub const fn new() -> Self {
        DateObject {
            year: None,
            month: None,
            day: None,
            ordinal: None,
            week_year: None,
            week_number: None,
            weekday: None,
            local_week_year: None,
            local_week_number: None,
            local_weekday: None,
            hour: None,
            minute: None,
            second: None,
            millisecond: None,
        }
    }

    date_object_builders! {
        /// Sets the year.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().year(2020).year, Some(2020));
        /// ```
        year,
        /// Sets the month.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().month(2).month, Some(2));
        /// ```
        month,
        /// Sets the day of the month.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().day(29).day, Some(29));
        /// ```
        day,
        /// Sets the day of the year.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().ordinal(200).ordinal, Some(200));
        /// ```
        ordinal,
        /// Sets the ISO week-numbering year.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().week_year(2016).week_year, Some(2016));
        /// ```
        week_year,
        /// Sets the ISO week number.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().week_number(2).week_number, Some(2));
        /// ```
        week_number,
        /// Sets the ISO weekday (1 = Monday).
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().weekday(3).weekday, Some(3));
        /// ```
        weekday,
        /// Sets the locale week-numbering year.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().local_week_year(2022).local_week_year, Some(2022));
        /// ```
        local_week_year,
        /// Sets the locale week number.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().local_week_number(1).local_week_number, Some(1));
        /// ```
        local_week_number,
        /// Sets the locale weekday (1 = the locale's first day of the week).
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().local_weekday(1).local_weekday, Some(1));
        /// ```
        local_weekday,
        /// Sets the hour.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().hour(25).hour, Some(25));
        /// ```
        hour,
        /// Sets the minute.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().minute(59).minute, Some(59));
        /// ```
        minute,
        /// Sets the second.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().second(7).second, Some(7));
        /// ```
        second,
        /// Sets the millisecond.
        ///
        /// ```
        /// assert_eq!(xtime::DateObject::new().millisecond(-1).millisecond, Some(-1));
        /// ```
        millisecond,
    }

    /// Year, month and day in one call (extension).
    ///
    /// ```
    /// let obj = xtime::DateObject::ymd(2017, 5, 15);
    /// assert_eq!((obj.year, obj.month, obj.day), (Some(2017), Some(5), Some(15)));
    /// ```
    pub const fn ymd(y: i64, m: i64, d: i64) -> Self {
        DateObject::new().year(y).month(m).day(d)
    }

    /// Hour, minute and second in one call (extension).
    ///
    /// ```
    /// let obj = xtime::DateObject::new().hms(9, 10, 23);
    /// assert_eq!((obj.hour, obj.minute, obj.second), (Some(9), Some(10), Some(23)));
    /// ```
    #[must_use]
    pub const fn hms(self, h: i64, mi: i64, s: i64) -> Self {
        self.hour(h).minute(mi).second(s)
    }

    /// Builds an object from name/value pairs with Luxon's key
    /// normalization (`"Days"`, `"weekNumber"`, …).
    ///
    /// Unknown names and `quarter` give [`Error::InvalidUnit`]; NaN and
    /// infinities give [`Error::InvalidArgument`]; other non-integer values
    /// give [`Error::UnitOutOfRange`], as Luxon reports them.
    ///
    /// ```
    /// use xtime::DateObject;
    /// let obj = DateObject::from_pairs(&[("year", 2017.0), ("Months", 5.0)]).unwrap();
    /// assert_eq!(obj, DateObject::new().year(2017).month(5));
    /// assert!(DateObject::from_pairs(&[("day", 1.5)]).is_err());
    /// assert!(DateObject::from_pairs(&[("blorp", 7.0)]).is_err());
    /// ```
    pub fn from_pairs(pairs: &[(&str, f64)]) -> Result<Self> {
        let mut obj = DateObject::new();
        for (name, value) in pairs {
            let field: DateField = name.parse()?;
            if !value.is_finite() {
                return Err(Error::invalid_unit_value(*value));
            }
            let int = match f64_to_i64_trunc(*value) {
                // Exact comparison: an integer-valued f64 in range survives
                // the round trip unchanged.
                Some(i) if (i as f64) == *value => i,
                _ => {
                    return Err(Error::UnitOutOfRange {
                        unit: field.range_name(),
                        value: *value,
                    });
                }
            };
            let slot = match field {
                DateField::Year => &mut obj.year,
                DateField::Month => &mut obj.month,
                DateField::Day => &mut obj.day,
                DateField::Ordinal => &mut obj.ordinal,
                DateField::WeekYear => &mut obj.week_year,
                DateField::WeekNumber => &mut obj.week_number,
                DateField::Weekday => &mut obj.weekday,
                DateField::LocalWeekYear => &mut obj.local_week_year,
                DateField::LocalWeekNumber => &mut obj.local_week_number,
                DateField::LocalWeekday => &mut obj.local_weekday,
                DateField::Hour => &mut obj.hour,
                DateField::Minute => &mut obj.minute,
                DateField::Second => &mut obj.second,
                DateField::Millisecond => &mut obj.millisecond,
                DateField::Quarter => return Err(Error::invalid_unit(name)),
            };
            *slot = Some(int);
        }
        Ok(obj)
    }

    /// The value of one field. `Quarter` is never stored and gives `None`.
    ///
    /// ```
    /// use xtime::{DateField, DateObject};
    /// assert_eq!(DateObject::ymd(2017, 5, 15).get(DateField::Month), Some(5));
    /// assert_eq!(DateObject::ymd(2017, 5, 15).get(DateField::Hour), None);
    /// ```
    pub fn get(&self, field: DateField) -> Option<i64> {
        match field {
            DateField::Year => self.year,
            DateField::Quarter => None,
            DateField::Month => self.month,
            DateField::Day => self.day,
            DateField::Hour => self.hour,
            DateField::Minute => self.minute,
            DateField::Second => self.second,
            DateField::Millisecond => self.millisecond,
            DateField::Weekday => self.weekday,
            DateField::WeekNumber => self.week_number,
            DateField::WeekYear => self.week_year,
            DateField::Ordinal => self.ordinal,
            DateField::LocalWeekday => self.local_weekday,
            DateField::LocalWeekNumber => self.local_week_number,
            DateField::LocalWeekYear => self.local_week_year,
        }
    }

    /// `true` when no field is set.
    ///
    /// ```
    /// assert!(!xtime::DateObject::new().hour(1).is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        *self == DateObject::new()
    }
}

/// Luxon's object argument for `Duration.fromObject` and the result of
/// `Duration#toObject`.
///
/// ```
/// use xtime::{DurationObject, Unit};
/// let obj = DurationObject::new().hours(1).minutes(30.5);
/// assert_eq!(obj.get(Unit::Minute), Some(30.5));
/// assert_eq!(obj.get(Unit::Day), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DurationObject {
    /// Years.
    pub years: Option<f64>,
    /// Quarters.
    pub quarters: Option<f64>,
    /// Months.
    pub months: Option<f64>,
    /// Weeks.
    pub weeks: Option<f64>,
    /// Days.
    pub days: Option<f64>,
    /// Hours.
    pub hours: Option<f64>,
    /// Minutes.
    pub minutes: Option<f64>,
    /// Seconds.
    pub seconds: Option<f64>,
    /// Milliseconds.
    pub milliseconds: Option<f64>,
}

macro_rules! duration_object_builders {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {
        $(
            $(#[$doc])*
            #[must_use]
            pub fn $name(mut self, v: impl Into<f64>) -> Self {
                self.$name = Some(v.into());
                self
            }
        )*
    };
}

impl DurationObject {
    /// An object with no unit set.
    ///
    /// ```
    /// assert_eq!(xtime::DurationObject::new(), xtime::DurationObject::default());
    /// ```
    pub const fn new() -> Self {
        DurationObject {
            years: None,
            quarters: None,
            months: None,
            weeks: None,
            days: None,
            hours: None,
            minutes: None,
            seconds: None,
            milliseconds: None,
        }
    }

    duration_object_builders! {
        /// Sets the years.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().years(2).years, Some(2.0));
        /// ```
        years,
        /// Sets the quarters.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().quarters(1).quarters, Some(1.0));
        /// ```
        quarters,
        /// Sets the months.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().months(1.5).months, Some(1.5));
        /// ```
        months,
        /// Sets the weeks.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().weeks(2).weeks, Some(2.0));
        /// ```
        weeks,
        /// Sets the days.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().days(-3).days, Some(-3.0));
        /// ```
        days,
        /// Sets the hours.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().hours(1).hours, Some(1.0));
        /// ```
        hours,
        /// Sets the minutes.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().minutes(90).minutes, Some(90.0));
        /// ```
        minutes,
        /// Sets the seconds.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().seconds(0.5).seconds, Some(0.5));
        /// ```
        seconds,
        /// Sets the milliseconds.
        ///
        /// ```
        /// assert_eq!(xtime::DurationObject::new().milliseconds(250).milliseconds, Some(250.0));
        /// ```
        milliseconds,
    }

    /// Builds an object from name/value pairs with Luxon's unit
    /// normalization (singular or plural, any case).
    ///
    /// Unknown names give [`Error::InvalidUnit`]; NaN and infinities give
    /// [`Error::InvalidArgument`].
    ///
    /// ```
    /// use xtime::DurationObject;
    /// let obj = DurationObject::from_pairs(&[("hour", 1.0), ("Minutes", 2.5)]).unwrap();
    /// assert_eq!(obj, DurationObject::new().hours(1).minutes(2.5));
    /// assert!(DurationObject::from_pairs(&[("hours", f64::NAN)]).is_err());
    /// ```
    pub fn from_pairs(pairs: &[(&str, f64)]) -> Result<Self> {
        let mut obj = DurationObject::new();
        for (name, value) in pairs {
            let unit: Unit = name.parse()?;
            if !value.is_finite() {
                return Err(Error::invalid_unit_value(*value));
            }
            *obj.slot_mut(unit) = Some(*value);
        }
        Ok(obj)
    }

    /// The value of one unit, `None` when it is not set.
    ///
    /// ```
    /// use xtime::{DurationObject, Unit};
    /// assert_eq!(DurationObject::new().days(2).get(Unit::Day), Some(2.0));
    /// ```
    pub fn get(&self, unit: Unit) -> Option<f64> {
        match unit {
            Unit::Year => self.years,
            Unit::Quarter => self.quarters,
            Unit::Month => self.months,
            Unit::Week => self.weeks,
            Unit::Day => self.days,
            Unit::Hour => self.hours,
            Unit::Minute => self.minutes,
            Unit::Second => self.seconds,
            Unit::Millisecond => self.milliseconds,
        }
    }

    fn slot_mut(&mut self, unit: Unit) -> &mut Option<f64> {
        match unit {
            Unit::Year => &mut self.years,
            Unit::Quarter => &mut self.quarters,
            Unit::Month => &mut self.months,
            Unit::Week => &mut self.weeks,
            Unit::Day => &mut self.days,
            Unit::Hour => &mut self.hours,
            Unit::Minute => &mut self.minutes,
            Unit::Second => &mut self.seconds,
            Unit::Millisecond => &mut self.milliseconds,
        }
    }

    /// The nine values in [`Unit::ALL`] order.
    pub(crate) fn to_array(self) -> [Option<f64>; 9] {
        [
            self.years,
            self.quarters,
            self.months,
            self.weeks,
            self.days,
            self.hours,
            self.minutes,
            self.seconds,
            self.milliseconds,
        ]
    }

    /// Inverse of [`DurationObject::to_array`].
    pub(crate) fn from_array(values: &[Option<f64>; 9]) -> DurationObject {
        let [
            years,
            quarters,
            months,
            weeks,
            days,
            hours,
            minutes,
            seconds,
            milliseconds,
        ] = *values;
        DurationObject {
            years,
            quarters,
            months,
            weeks,
            days,
            hours,
            minutes,
            seconds,
            milliseconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_names_and_parsing() {
        for u in Unit::ALL {
            assert_eq!(u.singular().parse::<Unit>().unwrap(), u);
            assert_eq!(u.plural().to_uppercase().parse::<Unit>().unwrap(), u);
            assert_eq!(u.to_string(), u.plural());
            assert_eq!(Unit::ALL[u.index()], u);
        }
        assert_eq!("".parse::<Unit>(), Err(Error::InvalidUnit(String::new())));
        assert_eq!(
            "weekNumber".parse::<Unit>().unwrap_err().reason(),
            "Invalid unit weekNumber"
        );
        assert!(Unit::Year < Unit::Millisecond);
    }

    #[test]
    fn unit_sets() {
        let s = Unit::Year | Unit::Day | Unit::Hour;
        assert!(s.contains(Unit::Year) && s.contains(Unit::Day) && s.contains(Unit::Hour));
        assert!(!s.contains(Unit::Month));
        assert_eq!(
            s.iter().collect::<Vec<_>>(),
            vec![Unit::Year, Unit::Day, Unit::Hour]
        );
        assert_eq!(UnitSet::from([Unit::Hour, Unit::Year, Unit::Day]), s);
        assert_eq!(
            UnitSet::from(&[Unit::Hour][..]) | UnitSet::from(Unit::Year) | Unit::Day,
            s
        );
        assert!(UnitSet::default().is_empty());
        assert_eq!(
            UnitSet::ALL_EXCEPT_QUARTERS.iter().collect::<Vec<_>>(),
            vec![
                Unit::Year,
                Unit::Month,
                Unit::Week,
                Unit::Day,
                Unit::Hour,
                Unit::Minute,
                Unit::Second,
                Unit::Millisecond
            ]
        );
        assert_eq!(UnitSet::from(Unit::ALL).iter().count(), 9);
    }

    #[test]
    fn date_field_names() {
        // R§2.1
        let cases = [
            ("year", DateField::Year),
            ("YEARS", DateField::Year),
            ("quarters", DateField::Quarter),
            ("Day", DateField::Day),
            ("milliseconds", DateField::Millisecond),
            ("weekday", DateField::Weekday),
            ("weekNumber", DateField::WeekNumber),
            ("weeksNumber", DateField::WeekNumber),
            ("weekNumbers", DateField::WeekNumber),
            ("weekYears", DateField::WeekYear),
            ("ordinal", DateField::Ordinal),
            ("localWeekday", DateField::LocalWeekday),
            ("localWeekNumbers", DateField::LocalWeekNumber),
            ("localWeekYears", DateField::LocalWeekYear),
        ];
        for (name, field) in cases {
            assert_eq!(name.parse::<DateField>().unwrap(), field, "{name}");
        }
        for bad in ["", "ordinals", "week", "weeks", "blorp", "yearss"] {
            assert_eq!(
                bad.parse::<DateField>().unwrap_err().kind(),
                crate::ErrorKind::InvalidUnit
            );
        }
        assert_eq!(DateField::WeekNumber.range_name(), "week");
        assert_eq!(DateField::LocalWeekYear.range_name(), "weekYear");
        assert_eq!(DateField::Day.range_name(), "day");
    }

    #[test]
    fn date_object() {
        let o = DateObject::ymd(2017, 5, 15).hms(9, 10, 23).millisecond(4);
        assert_eq!(o.get(DateField::Year), Some(2017));
        assert_eq!(o.get(DateField::Millisecond), Some(4));
        assert_eq!(o.get(DateField::Quarter), None);
        assert!(!o.is_empty());
        let p = DateObject::from_pairs(&[
            ("weekYear", 2016.0),
            ("weekNumber", 2.0),
            ("weekdays", 3.0),
            ("localWeekday", 1.0),
            ("ordinal", 5.0),
            ("hour", -1.0),
        ])
        .unwrap();
        assert_eq!(p.week_year, Some(2016));
        assert_eq!(p.week_number, Some(2));
        assert_eq!(p.weekday, Some(3));
        assert_eq!(p.local_weekday, Some(1));
        assert_eq!(p.ordinal, Some(5));
        assert_eq!(p.hour, Some(-1));
    }

    #[test]
    fn date_object_from_pairs_errors() {
        let e = DateObject::from_pairs(&[("day", 1.5)]).unwrap_err();
        assert_eq!(
            e.explanation().unwrap(),
            "you specified 1.5 (of type number) as a day, which is invalid"
        );
        let e = DateObject::from_pairs(&[("blorp", 7.0)]).unwrap_err();
        assert_eq!(e.reason(), "Invalid unit blorp");
        let e = DateObject::from_pairs(&[("quarter", 1.0)]).unwrap_err();
        assert_eq!(e.reason(), "Invalid unit quarter");
        let e = DateObject::from_pairs(&[("hours", f64::INFINITY)]).unwrap_err();
        assert_eq!(e.reason(), "Invalid unit value Infinity");
        assert!(DateObject::from_pairs(&[("year", 1e300)]).is_err());
        assert!(DateObject::from_pairs(&[("year", -9.1e15)]).is_err());
        assert_eq!(DateObject::from_pairs(&[]).unwrap(), DateObject::new());
    }

    #[test]
    fn duration_object() {
        let o = DurationObject::new()
            .years(1)
            .quarters(2)
            .months(3)
            .weeks(4)
            .days(5);
        let o = o.hours(6).minutes(7).seconds(8).milliseconds(9.5);
        let arr = o.to_array();
        assert_eq!(arr[0], Some(1.0));
        assert_eq!(arr[8], Some(9.5));
        assert_eq!(DurationObject::from_array(&arr), o);
        for u in Unit::ALL {
            assert_eq!(o.get(u), arr[u.index()]);
        }
        let e = DurationObject::from_pairs(&[("weekday", 1.0)]).unwrap_err();
        assert_eq!(e.reason(), "Invalid unit weekday");
        let e = DurationObject::from_pairs(&[("days", f64::NEG_INFINITY)]).unwrap_err();
        assert_eq!(e.reason(), "Invalid unit value -Infinity");
    }
}
