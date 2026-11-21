// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP2
//! Getters, week data, DST queries, possible offsets, and the plain
//! conversions (`to_millis`, `to_object`, …).

use super::DateTime;
use crate::error::{Error, Result};
use crate::locale::numbering::NumberingSystem;
use crate::locale::{Calendar, S};
use crate::math::{days_in_month, days_in_year, is_leap_year, ordinal, weeks_in_week_year};
use crate::options::{MonthWidth, OffsetNameFormat, ResolvedLocaleOptions};
use crate::unit::{DateField, DateObject};
use crate::zone::{LocalResolution, TimeZone, Zone};
use std::time::{Duration as StdDuration, SystemTime, UNIX_EPOCH};

/// Entry `number - 1` of a name table, or an empty string.
fn name_at<const N: usize>(names: &[S; N], number: u8) -> String {
    names
        .get(usize::from(number).wrapping_sub(1))
        .map(|name| name.to_string())
        .unwrap_or_default()
}

/// Luxon `Info.months(length, { locObj })[month - 1]`: the entry of the
/// month list of the value's locale, numbering system and output calendar
/// at the Gregorian month number.
fn month_name(loc: &crate::locale::LocaleConfig, length: MonthWidth, month: u8) -> String {
    crate::info::months_for(loc, length, false)
        .into_iter()
        .nth(usize::from(month).wrapping_sub(1))
        .unwrap_or_default()
}

impl DateTime {
    /// Luxon `DateTime#get`: the value of any field.
    ///
    /// ```
    /// use xtime::{DateField, DateTime};
    /// let dt = DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap();
    /// assert_eq!(dt.get(DateField::Year), 2017);
    /// assert_eq!(dt.get(DateField::Quarter), 2);
    /// assert_eq!(dt.get(DateField::Weekday), 4);
    /// assert_eq!(dt.get(DateField::WeekNumber), 21);
    /// assert_eq!(dt.get(DateField::Ordinal), 145);
    /// assert_eq!(dt.get(DateField::Millisecond), 12);
    /// ```
    pub fn get(&self, field: DateField) -> i64 {
        match field {
            DateField::Year => i64::from(self.year()),
            DateField::Quarter => i64::from(self.quarter()),
            DateField::Month => i64::from(self.month()),
            DateField::Day => i64::from(self.day()),
            DateField::Hour => i64::from(self.hour()),
            DateField::Minute => i64::from(self.minute()),
            DateField::Second => i64::from(self.second()),
            DateField::Millisecond => i64::from(self.millisecond()),
            DateField::Weekday => i64::from(self.weekday()),
            DateField::WeekNumber => i64::from(self.week_number()),
            DateField::WeekYear => i64::from(self.week_year()),
            DateField::Ordinal => i64::from(self.ordinal()),
            DateField::LocalWeekday => i64::from(self.local_weekday()),
            DateField::LocalWeekNumber => i64::from(self.local_week_number()),
            DateField::LocalWeekYear => i64::from(self.local_week_year()),
        }
    }

    /// The calendar year.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(-44, 3, 15).unwrap().year(), -44);
    /// ```
    pub fn year(&self) -> i32 {
        self.c.year
    }

    /// The quarter, 1–4.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 5, 25).unwrap().quarter(), 2);
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 12, 31).unwrap().quarter(), 4);
    /// ```
    pub fn quarter(&self) -> u8 {
        // month is 1..=12, so the result is 1..=4.
        self.c.month.saturating_add(2) / 3
    }

    /// The month, 1–12.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 5, 25).unwrap().month(), 5);
    /// ```
    pub fn month(&self) -> u8 {
        self.c.month
    }

    /// The day of the month, 1–31.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 5, 25).unwrap().day(), 25);
    /// ```
    pub fn day(&self) -> u8 {
        self.c.day
    }

    /// The hour, 0–23.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap().hour(), 9);
    /// ```
    pub fn hour(&self) -> u8 {
        self.c.hour
    }

    /// The minute, 0–59.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap().minute(), 10);
    /// ```
    pub fn minute(&self) -> u8 {
        self.c.minute
    }

    /// The second, 0–59.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap().second(), 11);
    /// ```
    pub fn second(&self) -> u8 {
        self.c.second
    }

    /// The millisecond, 0–999.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap().millisecond(), 12);
    /// ```
    pub fn millisecond(&self) -> u16 {
        self.c.millisecond
    }

    /// The ISO week-numbering year.
    ///
    /// ```
    /// // 2005-01-01 is in week 53 of 2004.
    /// assert_eq!(xtime::DateTime::utc_ymd(2005, 1, 1).unwrap().week_year(), 2004);
    /// ```
    pub fn week_year(&self) -> i32 {
        i32::try_from(self.week_date(4, 1).week_year).unwrap_or(self.c.year)
    }

    /// The ISO week number, 1–53.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2005, 1, 1).unwrap().week_number(), 53);
    /// assert_eq!(xtime::DateTime::utc_ymd(2008, 12, 29).unwrap().week_number(), 1);
    /// ```
    pub fn week_number(&self) -> u8 {
        u8::try_from(self.week_date(4, 1).week_number).unwrap_or(1)
    }

    /// The ISO weekday, 1 = Monday … 7 = Sunday.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 5, 25).unwrap().weekday(), 4);
    /// ```
    pub fn weekday(&self) -> u8 {
        u8::try_from(self.week_date(4, 1).weekday).unwrap_or(1)
    }

    /// The day of the year, 1–366.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2016, 12, 31).unwrap().ordinal(), 366);
    /// ```
    pub fn ordinal(&self) -> u16 {
        ordinal(i64::from(self.c.year), self.c.month, self.c.day)
    }

    /// `true` on a weekend day of the locale.
    ///
    /// ```
    /// assert!(xtime::DateTime::utc_ymd(2005, 1, 1).unwrap().is_weekend());
    /// assert!(!xtime::DateTime::utc_ymd(2017, 5, 25).unwrap().is_weekend());
    /// ```
    pub fn is_weekend(&self) -> bool {
        self.loc.week_settings().is_weekend(self.weekday())
    }

    /// The week date under the value's locale week rules.
    fn local_week_date(&self) -> crate::math::WeekDate {
        let week = self.loc.week_settings();
        self.week_date(week.minimal_days(), week.first_day())
    }

    /// The weekday counted from the locale's first day of the week, 1–7.
    ///
    /// ```
    /// use xtime::{DateTime, LocaleOptions};
    /// // 2022-01-01 is a Saturday: the seventh day of a week starting on Sunday.
    /// let dt = DateTime::utc_with(xtime::DateObject::ymd(2022, 1, 1), &LocaleOptions::new().locale("en-US")).unwrap();
    /// assert_eq!(dt.local_weekday(), 7);
    /// assert_eq!(dt.weekday(), 6);
    /// ```
    pub fn local_weekday(&self) -> u8 {
        u8::try_from(self.local_week_date().weekday).unwrap_or(1)
    }

    /// The week number under the locale's week rules.
    ///
    /// ```
    /// use xtime::{DateTime, LocaleOptions};
    /// let dt = DateTime::utc_with(xtime::DateObject::ymd(2022, 1, 1), &LocaleOptions::new().locale("en-US")).unwrap();
    /// assert_eq!(dt.local_week_number(), 1);
    /// assert_eq!(dt.week_number(), 52);
    /// ```
    pub fn local_week_number(&self) -> u8 {
        u8::try_from(self.local_week_date().week_number).unwrap_or(1)
    }

    /// The week-numbering year under the locale's week rules.
    ///
    /// ```
    /// use xtime::{DateTime, LocaleOptions};
    /// let dt = DateTime::utc_with(xtime::DateObject::ymd(2022, 1, 1), &LocaleOptions::new().locale("en-US")).unwrap();
    /// assert_eq!(dt.local_week_year(), 2022);
    /// assert_eq!(dt.week_year(), 2021);
    /// ```
    pub fn local_week_year(&self) -> i32 {
        i32::try_from(self.local_week_date().week_year).unwrap_or(self.c.year)
    }

    /// The abbreviated month name in the value's locale, such as `Aug`.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 8, 1).unwrap().month_short(), "Aug");
    /// ```
    pub fn month_short(&self) -> String {
        month_name(&self.loc, MonthWidth::Short, self.c.month)
    }

    /// The full month name in the value's locale, such as `August`.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 8, 1).unwrap().month_long(), "August");
    /// ```
    pub fn month_long(&self) -> String {
        month_name(&self.loc, MonthWidth::Long, self.c.month)
    }

    /// The abbreviated weekday name in the value's locale, such as `Wed`.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 8, 2).unwrap().weekday_short(), "Wed");
    /// ```
    pub fn weekday_short(&self) -> String {
        name_at(&self.loc.weekdays().standalone.short, self.weekday())
    }

    /// The full weekday name in the value's locale, such as `Wednesday`.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2017, 8, 2).unwrap().weekday_long(), "Wednesday");
    /// ```
    pub fn weekday_long(&self) -> String {
        name_at(&self.loc.weekdays().standalone.long, self.weekday())
    }

    /// The locale tag.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap().set_locale("en-GB");
    /// assert_eq!(dt.locale(), "en-GB");
    /// ```
    pub fn locale(&self) -> &str {
        self.loc.locale.tag()
    }

    /// The explicitly configured numbering system, if any.
    ///
    /// ```
    /// use xtime::{DateTime, LocaleOptions, NumberingSystem};
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap();
    /// assert_eq!(dt.numbering_system(), None);
    /// let arab = dt.reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Arab)).unwrap();
    /// assert_eq!(arab.numbering_system(), Some(NumberingSystem::Arab));
    /// ```
    pub fn numbering_system(&self) -> Option<NumberingSystem> {
        self.loc.numbering
    }

    /// The explicitly configured output calendar, if any.
    ///
    /// ```
    /// use xtime::{Calendar, DateTime, LocaleOptions};
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap();
    /// assert_eq!(dt.output_calendar(), None);
    /// let b = dt.reconfigure(&LocaleOptions::new().output_calendar(Calendar::Buddhist)).unwrap();
    /// assert_eq!(b.output_calendar(), Some(Calendar::Buddhist));
    /// ```
    pub fn output_calendar(&self) -> Option<Calendar> {
        self.loc.calendar
    }

    /// The zone.
    ///
    /// ```
    /// use xtime::{DateTime, TimeZone};
    /// assert_eq!(*DateTime::utc_ymd(2017, 8, 2).unwrap().zone(), TimeZone::UTC);
    /// ```
    pub fn zone(&self) -> &TimeZone {
        &self.zone
    }

    /// The name of the zone.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap();
    /// assert_eq!(dt.zone_name(), "UTC");
    /// assert_eq!(dt.to_utc_offset(-300).unwrap().zone_name(), "UTC-5");
    /// ```
    pub fn zone_name(&self) -> String {
        self.zone.name()
    }

    /// The UTC offset in minutes, truncated toward zero (as Luxon's ISO
    /// output prints it). See [`DateTime::offset_seconds`] for the exact
    /// value.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap().to_utc_offset(330).unwrap();
    /// assert_eq!(dt.offset(), 330);
    /// ```
    pub fn offset(&self) -> i32 {
        self.offset / 60
    }

    /// The exact UTC offset in seconds (extension).
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap().to_utc_offset(-90).unwrap();
    /// assert_eq!(dt.offset_seconds(), -5400);
    /// ```
    pub fn offset_seconds(&self) -> i32 {
        self.offset
    }

    /// The short name of the offset, such as `EDT`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap();
    /// assert_eq!(dt.offset_name_short().as_deref(), Some("UTC"));
    /// ```
    pub fn offset_name_short(&self) -> Option<String> {
        self.zone
            .offset_name(self.ts, OffsetNameFormat::Short, &self.loc.locale)
    }

    /// The long name of the offset, such as `Eastern Daylight Time`.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc_ymd(2017, 8, 2).unwrap();
    /// assert_eq!(dt.offset_name_long().as_deref(), Some("UTC"));
    /// ```
    pub fn offset_name_long(&self) -> Option<String> {
        self.zone
            .offset_name(self.ts, OffsetNameFormat::Long, &self.loc.locale)
    }

    /// `true` when the zone's offset never changes.
    ///
    /// ```
    /// assert!(xtime::DateTime::utc_ymd(2017, 8, 2).unwrap().is_offset_fixed());
    /// ```
    pub fn is_offset_fixed(&self) -> bool {
        self.zone.is_universal()
    }

    /// `true` when daylight saving time is in effect: the offset is larger
    /// than on January 1 or in May of the same year (Luxon's rule, which
    /// covers both hemispheres). Always `false` in a fixed-offset zone.
    ///
    /// ```
    /// assert!(!xtime::DateTime::utc_ymd(2017, 7, 1).unwrap().is_in_dst());
    /// ```
    pub fn is_in_dst(&self) -> bool {
        if self.is_offset_fixed() {
            return false;
        }
        let offset_after = |values: DateObject| self.set(values).map(|dt| dt.offset);
        let january = offset_after(DateObject::new().month(1).day(1));
        let may = offset_after(DateObject::new().month(5));
        january.is_ok_and(|o| self.offset > o) || may.is_ok_and(|o| self.offset > o)
    }

    /// `true` when the value was created from a local time that does not
    /// exist (a DST gap) and was moved forward.
    ///
    /// ```
    /// assert!(!xtime::DateTime::utc_ymd(2017, 3, 12).unwrap().was_hole());
    /// ```
    pub fn was_hole(&self) -> bool {
        self.was_hole
    }

    /// Luxon `getPossibleOffsets`: the one or two instants that share this
    /// local time (two inside a DST overlap), earlier first.
    ///
    /// ```
    /// let dt = xtime::DateTime::utc_ymd(2017, 11, 5).unwrap();
    /// assert_eq!(dt.get_possible_offsets().len(), 1);
    /// ```
    pub fn get_possible_offsets(&self) -> Vec<DateTime> {
        if self.is_offset_fixed() {
            return vec![self.clone()];
        }
        match self.zone.resolve_local_checked(self.local_ms()) {
            Ok(LocalResolution::Ambiguous { earlier, later }) => {
                match (
                    self.at(earlier.0, earlier.1, false),
                    self.at(later.0, later.1, false),
                ) {
                    (Ok(first), Ok(second)) => vec![first, second],
                    _ => vec![self.clone()],
                }
            }
            _ => vec![self.clone()],
        }
    }

    /// `true` in a leap year.
    ///
    /// ```
    /// use xtime::DateTime;
    /// assert!(DateTime::utc_ymd(2016, 1, 1).unwrap().is_in_leap_year());
    /// assert!(DateTime::utc_ymd(2000, 1, 1).unwrap().is_in_leap_year());
    /// assert!(!DateTime::utc_ymd(1900, 1, 1).unwrap().is_in_leap_year());
    /// assert!(DateTime::utc_ymd(0, 1, 1).unwrap().is_in_leap_year());
    /// ```
    pub fn is_in_leap_year(&self) -> bool {
        is_leap_year(i64::from(self.c.year))
    }

    /// Days in this value's month, 28–31.
    ///
    /// ```
    /// use xtime::DateTime;
    /// assert_eq!(DateTime::utc_ymd(2016, 2, 1).unwrap().days_in_month(), 29);
    /// assert_eq!(DateTime::utc_ymd(2017, 2, 1).unwrap().days_in_month(), 28);
    /// ```
    pub fn days_in_month(&self) -> u8 {
        days_in_month(i64::from(self.c.year), i64::from(self.c.month))
            .and_then(|days| u8::try_from(days).ok())
            .unwrap_or(31)
    }

    /// Days in this value's year, 365 or 366.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(2016, 2, 1).unwrap().days_in_year(), 366);
    /// ```
    pub fn days_in_year(&self) -> u16 {
        u16::try_from(days_in_year(i64::from(self.c.year))).unwrap_or(365)
    }

    /// Weeks in this value's ISO week year, 52 or 53.
    ///
    /// ```
    /// use xtime::DateTime;
    /// assert_eq!(DateTime::utc_ymd(2004, 6, 1).unwrap().weeks_in_week_year(), 53);
    /// assert_eq!(DateTime::utc_ymd(2013, 6, 1).unwrap().weeks_in_week_year(), 52);
    /// ```
    pub fn weeks_in_week_year(&self) -> u8 {
        weeks_in_week_year(self.week_date(4, 1).week_year, 4, 1)
    }

    /// Weeks in this value's locale week year.
    ///
    /// ```
    /// use xtime::{DateObject, DateTime, LocaleOptions};
    /// let dt = DateTime::utc_with(DateObject::ymd(2020, 6, 1), &LocaleOptions::new().locale("en-US")).unwrap();
    /// assert_eq!(dt.weeks_in_local_week_year(), 52);
    /// assert_eq!(dt.weeks_in_week_year(), 53);
    /// ```
    pub fn weeks_in_local_week_year(&self) -> u8 {
        let week = self.loc.week_settings();
        weeks_in_week_year(
            self.local_week_date().week_year,
            week.minimal_days(),
            week.first_day(),
        )
    }

    /// The locale, numbering system and calendar that formatting uses: the
    /// tag of the locale data that serves this value, and the numbering
    /// system and calendar in effect.
    ///
    /// ```
    /// use xtime::{Calendar, DateTime, NumberingSystem};
    /// let r = DateTime::utc_ymd(2017, 8, 2).unwrap().resolved_locale_options();
    /// assert_eq!(r.locale, "en-US");
    /// assert_eq!(r.numbering_system, NumberingSystem::Latn);
    /// assert_eq!(r.output_calendar, Calendar::Gregory);
    /// ```
    pub fn resolved_locale_options(&self) -> ResolvedLocaleOptions {
        ResolvedLocaleOptions {
            locale: self.loc.data().tag.to_string(),
            numbering_system: self.loc.numbering_system(),
            output_calendar: self.loc.calendar.unwrap_or(Calendar::Gregory),
        }
    }

    /// Epoch milliseconds.
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(5, 6, 15).unwrap().to_millis(), -61_995_110_400_000);
    /// ```
    pub fn to_millis(&self) -> i64 {
        self.ts
    }

    /// Epoch seconds, with the milliseconds as a fraction.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let dt = DateTime::from_millis_with(-1500, &DateTimeOptions::new().zone("utc")).unwrap();
    /// assert_eq!(dt.to_seconds(), -1.5);
    /// ```
    pub fn to_seconds(&self) -> f64 {
        // |ts| <= 8.64e15 < 2^53: the conversion is exact.
        self.ts as f64 / 1000.0
    }

    /// Epoch seconds, rounded down.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let dt = DateTime::from_millis_with(-1500, &DateTimeOptions::new().zone("utc")).unwrap();
    /// assert_eq!(dt.to_unix_integer(), -2);
    /// ```
    pub fn to_unix_integer(&self) -> i64 {
        self.ts.div_euclid(1000)
    }

    /// Luxon `toObject`: year, month, day, hour, minute, second and
    /// millisecond.
    ///
    /// ```
    /// use xtime::{DateObject, DateTime};
    /// let dt = DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap();
    /// assert_eq!(dt.to_object(), DateObject::ymd(2017, 5, 25).hms(9, 10, 11).millisecond(12));
    /// ```
    pub fn to_object(&self) -> DateObject {
        DateObject::ymd(
            i64::from(self.c.year),
            i64::from(self.c.month),
            i64::from(self.c.day),
        )
        .hms(
            i64::from(self.c.hour),
            i64::from(self.c.minute),
            i64::from(self.c.second),
        )
        .millisecond(i64::from(self.c.millisecond))
    }

    /// Luxon `toJSDate`, for `std::time::SystemTime`. Fails with
    /// `InvalidInput` when the platform's `SystemTime` cannot represent the
    /// instant.
    ///
    /// On Windows a `SystemTime` runs from 1601-01-01T00:00:00Z to
    /// 30828-09-14T02:48:05.477Z, which is less than the range of a
    /// `DateTime`; an instant outside it is `InvalidInput` there. On Unix
    /// with a 64-bit `time_t` every `DateTime` fits.
    ///
    /// ```
    /// use std::time::{Duration, UNIX_EPOCH};
    /// let dt = xtime::DateTime::utc_ymd(1970, 1, 2).unwrap();
    /// assert_eq!(dt.to_system_time().unwrap(), UNIX_EPOCH + Duration::from_secs(86_400));
    /// ```
    pub fn to_system_time(&self) -> Result<SystemTime> {
        let distance = StdDuration::from_millis(self.ts.unsigned_abs());
        let time = if self.ts >= 0 {
            UNIX_EPOCH.checked_add(distance)
        } else {
            UNIX_EPOCH.checked_sub(distance)
        };
        time.ok_or(Error::InvalidInput)
    }
}
