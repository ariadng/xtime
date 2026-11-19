// OWNER: WP2
//! `set`, `plus`, `minus`, `start_of`, `end_of`, zone changes and
//! `reconfigure` (R§3.5 to R§3.7, R§3.13).

use super::DateTime;
use super::create::week_fields;
use super::resolve::fix_offset;
use crate::duration::IntoDuration;
use crate::error::{Error, Result};
use crate::limits::MAX_TS;
use crate::locale::{Locale, LocaleConfig};
use crate::math::{
    RawFields, WeekDate, days_in_month, local_ms_from_raw, validate_gregorian, validate_ordinal,
    validate_time, validate_week, week_to_year_ordinal,
};
use crate::options::{LocaleOptions, StartOfOptions};
use crate::settings::ctx;
use crate::unit::{DateObject, Unit};
use crate::util::num::{f64_to_i64_trunc, js_round};
use crate::zone::{TimeZone, ToZone};

/// Milliseconds per unit in Luxon's casual matrix, in `Unit::ALL` order
/// (365-day years, 91-day quarters, 30-day months).
const CASUAL_MS: [f64; 9] = [
    31_536_000_000.0,
    7_862_400_000.0,
    2_592_000_000.0,
    604_800_000.0,
    86_400_000.0,
    3_600_000.0,
    60_000.0,
    1000.0,
    1.0,
];

/// Luxon `snapFloatingPoint`: a value within a few ulps of an integer
/// becomes that integer.
pub(super) fn snap_floating_point(v: f64) -> f64 {
    let r = js_round(v);
    if (v - r).abs() < 4.0 * f64::EPSILON * r.abs().max(1.0) {
        r
    } else {
        v
    }
}

/// `Duration.fromObject(values).as("milliseconds")` with the casual matrix,
/// with Luxon's operations in Luxon's order (`shiftTo("milliseconds")`):
/// every unit is converted and summed from the largest down, the sum is
/// snapped, and its whole and fractional parts are added back together.
fn casual_millis(values: &[f64; 9]) -> f64 {
    let mut own = 0.0;
    for (value, factor) in values.iter().zip(CASUAL_MS) {
        own += factor * value;
    }
    let own = snap_floating_point(own);
    own.trunc() + own % 1.0
}

/// Splits a duration value into its whole part (as an integer) and its
/// fraction. Values beyond ±9.0e15 are `InvalidInput`.
fn split(v: f64) -> Result<(i64, f64)> {
    let whole = f64_to_i64_trunc(v).ok_or(Error::InvalidInput)?;
    Ok((whole, v - v.trunc()))
}

impl DateTime {
    /// Luxon `toUTC()`: the same instant in UTC.
    ///
    /// ```
    /// use xtime::{DateObject, DateTime, DateTimeOptions};
    /// let opts = DateTimeOptions::new().zone("UTC-4");
    /// let dt = DateTime::from_object_with(DateObject::ymd(2017, 5, 15).hms(9, 10, 23), &opts).unwrap();
    /// let utc = dt.to_utc();
    /// assert_eq!((utc.hour(), utc.offset(), utc.zone_name()), (13, 0, "UTC".to_string()));
    /// assert_eq!(utc, dt);
    /// ```
    pub fn to_utc(&self) -> DateTime {
        self.to_zone(&TimeZone::UTC)
    }

    /// Luxon `toUTC(offset)`: the same instant in a fixed-offset zone.
    /// An offset beyond ±99:59 is `InvalidZoneOffset`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 13, 10, 23, 0).unwrap();
    /// let plus_one = dt.to_utc_offset(60).unwrap();
    /// assert_eq!((plus_one.hour(), plus_one.offset()), (14, 60));
    /// assert!(dt.to_utc_offset(i32::MAX).is_err());
    /// ```
    pub fn to_utc_offset(&self, offset_minutes: i32) -> Result<DateTime> {
        Ok(self.to_zone(&TimeZone::fixed(offset_minutes)?))
    }

    /// Luxon `toUTC(offset, {keepLocalTime: true})`: the same wall-clock
    /// time in a fixed-offset zone.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 9, 10, 23, 0).unwrap();
    /// let kept = dt.to_utc_keep_local(-240).unwrap();
    /// assert_eq!((kept.hour(), kept.offset()), (9, -240));
    /// assert_eq!(kept.to_millis() - dt.to_millis(), 4 * 3_600_000);
    /// ```
    pub fn to_utc_keep_local(&self, offset_minutes: i32) -> Result<DateTime> {
        self.keep_local_in(&TimeZone::fixed(offset_minutes)?)
    }

    /// Luxon `toLocal()`: the same instant in the default zone.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("UTC+3").unwrap());
    /// let dt = DateTime::utc(2017, 5, 15, 9, 0, 0, 0).unwrap().to_local();
    /// assert_eq!((dt.hour(), dt.offset()), (12, 180));
    /// ```
    pub fn to_local(&self) -> DateTime {
        self.to_zone(&ctx().default_zone)
    }

    /// The same instant in another zone (extension; the infallible form of
    /// [`DateTime::set_zone`] for an already resolved zone).
    ///
    /// A custom zone that reports an out-of-range offset for this instant
    /// cannot be used; the value is then returned unchanged.
    ///
    /// ```
    /// use xtime::{DateTime, TimeZone};
    /// let dt = DateTime::utc(2017, 5, 15, 9, 0, 0, 0).unwrap();
    /// let tokyo = dt.to_zone(&TimeZone::fixed(540).unwrap());
    /// assert_eq!((tokyo.hour(), tokyo.zone_name()), (18, "UTC+9".to_string()));
    /// ```
    pub fn to_zone(&self, zone: &TimeZone) -> DateTime {
        self.in_zone(zone).unwrap_or_else(|_| self.clone())
    }

    /// The same instant in another zone; the fallible core of `set_zone`.
    fn in_zone(&self, zone: &TimeZone) -> Result<DateTime> {
        if *zone == self.zone {
            return Ok(self.clone());
        }
        DateTime::from_ts(self.ts, zone.clone(), self.loc.clone())
    }

    /// The same wall-clock time in another zone (Luxon `setZone` with
    /// `keepLocalTime`). The offset guess is the target zone's offset at
    /// the current instant.
    pub(super) fn keep_local_in(&self, zone: &TimeZone) -> Result<DateTime> {
        if *zone == self.zone {
            return Ok(self.clone());
        }
        let guess = zone.offset_checked(self.ts)?;
        let (ts, offset, was_hole) = fix_offset(zone, self.local_ms(), guess)?;
        Ok(DateTime::from_parts(
            ts,
            zone.clone(),
            offset,
            self.loc.clone(),
            was_hole,
        ))
    }

    /// Luxon `setZone(zone)`: the same instant in another zone. An unknown
    /// zone is `UnsupportedZone`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 13, 10, 23, 0).unwrap();
    /// let moved = dt.set_zone("UTC+2").unwrap();
    /// assert_eq!((moved.hour(), moved.offset()), (15, 120));
    /// assert_eq!(moved, dt);
    /// assert!(dt.set_zone("America/Blorp").is_err());
    /// ```
    pub fn set_zone(&self, zone: impl ToZone) -> Result<DateTime> {
        self.in_zone(&zone.to_zone()?)
    }

    /// Luxon `setZone(zone, {keepLocalTime: true})`: the same wall-clock
    /// time in another zone. A local time that does not exist there moves
    /// forward ([`DateTime::was_hole`]).
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 15, 9, 10, 23, 0).unwrap();
    /// let kept = dt.set_zone_keep_local("UTC+2").unwrap();
    /// assert_eq!((kept.hour(), kept.offset()), (9, 120));
    /// assert_eq!(dt.to_millis() - kept.to_millis(), 2 * 3_600_000);
    /// ```
    pub fn set_zone_keep_local(&self, zone: impl ToZone) -> Result<DateTime> {
        self.keep_local_in(&zone.to_zone()?)
    }

    /// Luxon `reconfigure`: a copy with another locale, numbering system,
    /// output calendar or week settings. Options that are not set keep
    /// their current value.
    ///
    /// ```
    /// use xtime::{DateTime, LocaleOptions, NumberingSystem};
    /// let dt = DateTime::utc_ymd(2017, 5, 15).unwrap();
    /// let other = dt
    ///     .reconfigure(&LocaleOptions::new().locale("en-GB").numbering_system(NumberingSystem::Beng))
    ///     .unwrap();
    /// assert_eq!(other.locale(), "en-GB");
    /// assert_eq!(other.numbering_system(), Some(NumberingSystem::Beng));
    /// assert!(other == dt && !other.equals(&dt));
    /// ```
    pub fn reconfigure(&self, opts: &LocaleOptions) -> Result<DateTime> {
        let loc = self.loc.merged(opts, &ctx())?;
        Ok(self.with_loc(loc))
    }

    /// Luxon `setLocale`: a copy with another locale. An unknown tag falls
    /// back along its subtags and finally to `en-US` data.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 5, 15).unwrap().set_locale("en-GB");
    /// assert_eq!(dt.locale(), "en-GB");
    /// ```
    pub fn set_locale(&self, tag: &str) -> DateTime {
        let loc = match self.loc.merged(&LocaleOptions::new().locale(tag), &ctx()) {
            Ok(loc) => loc,
            // The tag asks for a calendar that is not built in: take the
            // locale and keep the rest.
            Err(_) => LocaleConfig {
                locale: Locale::resolve(tag),
                specified: true,
                ..self.loc.clone()
            },
        };
        self.with_loc(loc)
    }

    /// Luxon `set`: replaces fields without validating them; out-of-range
    /// values roll over, and the day is clamped to the month when it is not
    /// given. See [`DateTime::set_checked`] for the validating form.
    ///
    /// Week fields (ISO or locale, not both) replace the week date; an
    /// ordinal replaces the day of the year. Mixing week year or week
    /// number with calendar fields, or an ordinal with month or day, is
    /// `ConflictingSpecification`. A result outside the representable range
    /// is `InvalidInput`. Inside a DST overlap the current offset is kept
    /// when it is still valid.
    ///
    /// ```
    /// use xtime::{DateObject, DateTime};
    /// let dt = DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap();
    /// let next = dt.set(DateObject::new().hour(25)).unwrap();
    /// assert_eq!((next.day(), next.hour()), (26, 1));
    /// let jan31 = DateTime::utc_ymd(2017, 1, 31).unwrap();
    /// // The day is clamped when it is not given …
    /// assert_eq!(jan31.set(DateObject::new().month(2)).unwrap().day(), 28);
    /// // … and rolls over when it is.
    /// let rolled = jan31.set(DateObject::new().month(2).day(31)).unwrap();
    /// assert_eq!((rolled.month(), rolled.day()), (3, 3));
    /// let sunday = dt.set(DateObject::new().weekday(7)).unwrap();
    /// assert_eq!(sunday.day(), 28);
    /// ```
    pub fn set(&self, values: DateObject) -> Result<DateTime> {
        self.set_impl(&values, false)
    }

    /// Like [`DateTime::set`], but validates ranges the way
    /// [`DateTime::from_object`] does (extension): the fields that result
    /// from the replacement must form a valid date and time, otherwise the
    /// error is `UnitOutOfRange` with Luxon's wording. The day is still
    /// clamped to the month when it is not given.
    ///
    /// ```
    /// use xtime::{DateObject, DateTime};
    /// let dt = DateTime::utc(2017, 1, 31, 9, 0, 0, 0).unwrap();
    /// assert_eq!(dt.set_checked(DateObject::new().month(2)).unwrap().day(), 28);
    /// let e = dt.set_checked(DateObject::new().hour(25)).unwrap_err();
    /// assert_eq!(
    ///     e.explanation().unwrap(),
    ///     "you specified 25 (of type number) as a hour, which is invalid"
    /// );
    /// assert!(dt.set_checked(DateObject::new().month(2).day(31)).is_err());
    /// ```
    pub fn set_checked(&self, values: DateObject) -> Result<DateTime> {
        self.set_impl(&values, true)
    }

    /// The shared body of `set` and `set_checked` (R§3.5).
    pub(super) fn set_impl(&self, f: &DateObject, checked: bool) -> Result<DateTime> {
        let week = week_fields(f, &self.loc)?;
        let c = &self.c;
        let hour = f.hour.unwrap_or(i64::from(c.hour));
        let minute = f.minute.unwrap_or(i64::from(c.minute));
        let second = f.second.unwrap_or(i64::from(c.second));
        let millisecond = f.millisecond.unwrap_or(i64::from(c.millisecond));
        if checked {
            validate_time(hour, minute, second, millisecond)?;
        }

        let (year, month, day) = if week.any() {
            let current = self.week_date(week.min_days, week.start_of_week);
            let w = WeekDate {
                week_year: week.week_year.unwrap_or(current.week_year),
                week_number: week.week_number.unwrap_or(current.week_number),
                weekday: week.weekday.unwrap_or(current.weekday),
            };
            if checked {
                validate_week(&w, week.min_days, week.start_of_week)?;
            }
            let (year, ord) = week_to_year_ordinal(&w, week.min_days, week.start_of_week)
                .ok_or(Error::InvalidInput)?;
            if ord < 1 {
                // Luxon's ordinal inverse has no answer here either.
                return Err(Error::InvalidInput);
            }
            (year, 1, ord)
        } else if let Some(ord) = f.ordinal {
            let year = f.year.unwrap_or(i64::from(c.year));
            if checked {
                validate_ordinal(year, ord)?;
            }
            if ord < 1 {
                return Err(Error::InvalidInput);
            }
            (year, 1, ord)
        } else {
            let year = f.year.unwrap_or(i64::from(c.year));
            let month = f.month.unwrap_or(i64::from(c.month));
            let day = match f.day {
                Some(day) => day,
                // The day was not set: stay inside the target month.
                None => days_in_month(year, month)
                    .ok_or(Error::InvalidInput)?
                    .min(i64::from(c.day)),
            };
            if checked {
                validate_gregorian(year, month, day)?;
            }
            (year, month, day)
        };

        let local_ms = local_ms_from_raw(&RawFields {
            year,
            month,
            day,
            hour,
            minute,
            second,
            millisecond,
        })
        .ok_or(Error::InvalidInput)?;
        let (ts, offset, was_hole) = fix_offset(&self.zone, local_ms, self.offset)?;
        self.at(ts, offset, was_hole)
    }

    /// Luxon `adjustTime` (R§3.6). `values` are in `Unit::ALL` order.
    pub(super) fn adjust(&self, values: &[f64; 9]) -> Result<DateTime> {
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
        let (years, years_frac) = split(years)?;
        let (quarters, quarters_frac) = split(quarters)?;
        let (months, months_frac) = split(months)?;
        let (weeks, weeks_frac) = split(weeks)?;
        let (days, days_frac) = split(days)?;

        let c = &self.c;
        // Every whole part is within ±9.0e15, so the products and sums
        // below stay under 1e17 in magnitude; they are checked regardless.
        let year = i64::from(c.year)
            .checked_add(years)
            .ok_or(Error::InvalidInput)?;
        let month = quarters
            .checked_mul(3)
            .and_then(|q| q.checked_add(months))
            .and_then(|m| m.checked_add(i64::from(c.month)))
            .ok_or(Error::InvalidInput)?;
        // Clamp to the target month before the days are added.
        let month_length = days_in_month(year, month).ok_or(Error::InvalidInput)?;
        let day = weeks
            .checked_mul(7)
            .and_then(|w| w.checked_add(days))
            .and_then(|d| d.checked_add(month_length.min(i64::from(c.day))))
            .ok_or(Error::InvalidInput)?;
        let local_ms = local_ms_from_raw(&RawFields {
            year,
            month,
            day,
            hour: i64::from(c.hour),
            minute: i64::from(c.minute),
            second: i64::from(c.second),
            millisecond: i64::from(c.millisecond),
        })
        .ok_or(Error::InvalidInput)?;
        let (ts, offset, was_hole) = fix_offset(&self.zone, local_ms, self.offset)?;

        let millis_to_add = casual_millis(&[
            years_frac,
            quarters_frac,
            months_frac,
            weeks_frac,
            days_frac,
            hours,
            minutes,
            seconds,
            milliseconds,
        ]);
        if millis_to_add == 0.0 {
            return self.at(ts, offset, was_hole);
        }
        // |ts| <= 8.64e15 < 2^53, so the conversion is exact. The sum is
        // truncated toward zero, as a JavaScript Date does; a non-finite or
        // huge sum is rejected by the conversion.
        let ts = f64_to_i64_trunc(ts as f64 + millis_to_add).ok_or(Error::InvalidInput)?;
        if !(-MAX_TS..=MAX_TS).contains(&ts) {
            return Err(Error::InvalidInput);
        }
        let offset = self.zone.offset_checked(ts)?;
        self.at(ts, offset, was_hole)
    }

    /// Luxon `plus`: calendar units first (with month-end clamp), then
    /// exact time units.
    ///
    /// Years, quarters and months are applied first and the day is clamped
    /// to the length of the target month; then weeks and days are added on
    /// the calendar (the wall-clock time is kept across DST changes); then
    /// hours, minutes, seconds and milliseconds are added as exact elapsed
    /// time. The fraction of a calendar unit is converted with the casual
    /// matrix (30-day months, 365-day years) and added as elapsed time. A
    /// result outside the representable range is `InvalidInput`.
    ///
    /// ```
    /// use xtime::{DateTime, DurationObject};
    /// let dt = DateTime::utc_ymd(2017, 4, 30).unwrap();
    /// let a = dt.plus(DurationObject::new().months(1).days(1)).unwrap();
    /// assert_eq!((a.month(), a.day()), (5, 31));
    /// let b = DateTime::utc_ymd(2017, 1, 1).unwrap().plus(DurationObject::new().days(1.5)).unwrap();
    /// assert_eq!((b.day(), b.hour()), (2, 12));
    /// // Milliseconds as a plain integer.
    /// assert_eq!(dt.plus(1000i64).unwrap().second(), 1);
    /// ```
    pub fn plus(&self, d: impl IntoDuration) -> Result<DateTime> {
        let d = d.into_duration()?;
        self.adjust(&d.values().map(|v| v.unwrap_or(0.0)))
    }

    /// Luxon `minus`: [`DateTime::plus`] with the negated duration.
    ///
    /// ```
    /// use xtime::{DateTime, DurationObject};
    /// let dt = DateTime::utc_ymd(2017, 3, 31).unwrap();
    /// let a = dt.minus(DurationObject::new().months(1)).unwrap();
    /// assert_eq!((a.month(), a.day()), (2, 28));
    /// assert_eq!(dt.minus(1i64).unwrap().millisecond(), 999);
    /// ```
    pub fn minus(&self, d: impl IntoDuration) -> Result<DateTime> {
        let d = d.into_duration()?;
        self.adjust(&d.values().map(|v| match v {
            Some(v) if v != 0.0 => -v,
            _ => 0.0,
        }))
    }

    /// Luxon `startOf`: the first instant of the enclosing unit. Weeks
    /// start on Monday.
    ///
    /// ```
    /// use xtime::{DateTime, Unit};
    /// let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap();
    /// let week = dt.start_of(Unit::Week).unwrap();
    /// assert_eq!((week.month(), week.day(), week.hour()), (8, 4, 0));
    /// let quarter = dt.start_of(Unit::Quarter).unwrap();
    /// assert_eq!((quarter.month(), quarter.day()), (7, 1));
    /// assert_eq!(dt.start_of(Unit::Second).unwrap().millisecond(), 0);
    /// ```
    pub fn start_of(&self, unit: Unit) -> Result<DateTime> {
        self.start_of_with(unit, StartOfOptions::default())
    }

    /// [`DateTime::start_of`] with options (locale weeks).
    ///
    /// ```
    /// use xtime::{DateTime, StartOfOptions, Unit};
    /// // en-US weeks start on Sunday.
    /// let dt = DateTime::utc_ymd(2021, 1, 2).unwrap().set_locale("en-US");
    /// let start = dt.start_of_with(Unit::Week, StartOfOptions { use_locale_weeks: true }).unwrap();
    /// assert_eq!((start.year(), start.month(), start.day()), (2020, 12, 27));
    /// ```
    pub fn start_of_with(&self, unit: Unit, opts: StartOfOptions) -> Result<DateTime> {
        let mut o = DateObject::new();
        // Luxon's fall-through switch: each unit resets everything below it.
        if unit <= Unit::Year {
            o.month = Some(1);
        }
        if unit <= Unit::Month {
            o.day = Some(1);
        }
        if unit <= Unit::Day {
            o.hour = Some(0);
        }
        if unit <= Unit::Hour {
            o.minute = Some(0);
        }
        if unit <= Unit::Minute {
            o.second = Some(0);
        }
        if unit <= Unit::Second {
            o.millisecond = Some(0);
        }
        match unit {
            Unit::Week => {
                if opts.use_locale_weeks {
                    let start_of_week = self.loc.week_settings().first_day();
                    if self.weekday() < start_of_week {
                        o.week_number = Some(i64::from(self.week_number()).saturating_sub(1));
                    }
                    o.weekday = Some(i64::from(start_of_week));
                } else {
                    o.weekday = Some(1);
                }
            }
            Unit::Quarter => {
                // quarter is 1..=4.
                let quarter0 = i64::from(self.quarter()).saturating_sub(1);
                o.month = Some(quarter0.saturating_mul(3).saturating_add(1));
            }
            _ => {}
        }
        self.set_impl(&o, false)
    }

    /// Luxon `endOf`: the last millisecond of the enclosing unit.
    ///
    /// ```
    /// use xtime::{DateTime, Unit};
    /// let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap();
    /// let end = dt.end_of(Unit::Month).unwrap();
    /// assert_eq!((end.day(), end.hour(), end.minute(), end.millisecond()), (31, 23, 59, 999));
    /// let end = dt.end_of(Unit::Week).unwrap();
    /// assert_eq!((end.month(), end.day()), (8, 10));
    /// ```
    pub fn end_of(&self, unit: Unit) -> Result<DateTime> {
        self.end_of_with(unit, StartOfOptions::default())
    }

    /// [`DateTime::end_of`] with options (locale weeks). As in Luxon this
    /// is `plus` one unit, `start_of`, `minus` one millisecond. Unlike
    /// Luxon, the result is always the end of the period this value is in,
    /// also next to a day that the zone skipped.
    ///
    /// ```
    /// use xtime::{DateTime, StartOfOptions, Unit};
    /// let dt = DateTime::utc_ymd(2014, 8, 6).unwrap().set_locale("en-US");
    /// let end = dt.end_of_with(Unit::Week, StartOfOptions { use_locale_weeks: true }).unwrap();
    /// assert_eq!((end.day(), end.hour()), (9, 23));
    /// ```
    pub fn end_of_with(&self, unit: Unit, opts: StartOfOptions) -> Result<DateTime> {
        let mut one = [0.0; 9];
        if let Some(slot) = one.get_mut(unit.index()) {
            *slot = 1.0;
        }
        let mut minus_one_ms = [0.0; 9];
        if let Some(slot) = minus_one_ms.get_mut(Unit::Millisecond.index()) {
            *slot = -1.0;
        }
        let end = self
            .adjust(&one)?
            .start_of_with(unit, opts)?
            .adjust(&minus_one_ms)?;
        // Where a zone skipped a whole day (Kiritimati had no 31 December
        // 1994), `plus` one unit from late in a period can land in the gap
        // and be moved into the period after the next, which makes Luxon's
        // recipe return the end of the wrong period. The end found must
        // lie in a period that starts at or before this value; if not, the
        // unit is added to the start of the period instead.
        let calendar_unit = matches!(
            unit,
            Unit::Year | Unit::Quarter | Unit::Month | Unit::Week | Unit::Day
        );
        // (At the first instant of the time line the start of the period may
        // not be representable; there is nothing to correct then.)
        let overshot = calendar_unit
            && end
                .start_of_with(unit, opts)
                .is_ok_and(|start| start.ts() > self.ts());
        if overshot {
            return self
                .start_of_with(unit, opts)?
                .adjust(&one)?
                .start_of_with(unit, opts)?
                .adjust(&minus_one_ms);
        }
        Ok(end)
    }
}
