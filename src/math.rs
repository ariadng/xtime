// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Pure calendar arithmetic on integers (proleptic Gregorian calendar).
//!
//! No allocation, no state, no panics. Every function is total: arguments
//! outside the documented domain are clamped into it, so no input can
//! overflow. Callers still check ranges, because a clamped answer is not a
//! meaningful date.
//!
//! Range notes used in the proofs below: years are within
//! ±[`MAX_MATH_YEAR`] (400 000) wherever a day number is computed, so day
//! numbers stay below 1.5e8 in magnitude and millisecond values below
//! 1.3e16, far inside `i64`.

use crate::error::Error;
use crate::limits::{MAX_LOCAL_MS, MAX_MATH_YEAR};

/// Local calendar and clock fields of a valid date-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Civil {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub millisecond: u16,
}

/// Unvalidated, possibly out-of-range fields (Luxon `set`, `plus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RawFields {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub millisecond: i64,
}

impl From<&Civil> for RawFields {
    fn from(c: &Civil) -> RawFields {
        RawFields {
            year: i64::from(c.year),
            month: i64::from(c.month),
            day: i64::from(c.day),
            hour: i64::from(c.hour),
            minute: i64::from(c.minute),
            second: i64::from(c.second),
            millisecond: i64::from(c.millisecond),
        }
    }
}

/// A week date: week-numbering year, week number and weekday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WeekDate {
    pub week_year: i64,
    pub week_number: i64,
    pub weekday: i64,
}

/// Milliseconds in a day.
pub(crate) const MS_PER_DAY: i64 = 86_400_000;
/// Largest absolute day number accepted by [`civil_from_days`].
pub(crate) const MAX_DAYS: i64 = 147_000_000;

const DAYS_IN_400_YEARS: i64 = 146_097;
const DAYS_TO_EPOCH: i64 = 719_468;
const ORDINAL_LADDER: [u16; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
const ORDINAL_LADDER_LEAP: [u16; 12] = [0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335];
const MONTH_LENGTHS: [i64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// Floored division. `b` must be positive; returns 0 otherwise.
pub(crate) fn floor_div(a: i64, b: i64) -> i64 {
    if b <= 0 {
        return 0;
    }
    a.div_euclid(b)
}

/// Floored modulo, result in `0..b`. `b` must be positive; returns 0 otherwise.
pub(crate) fn floor_mod(a: i64, b: i64) -> i64 {
    if b <= 0 {
        return 0;
    }
    a.rem_euclid(b)
}

fn to_u8(v: i64) -> u8 {
    u8::try_from(v).unwrap_or(0)
}

fn to_u16(v: i64) -> u16 {
    u16::try_from(v).unwrap_or(0)
}

/// Proleptic Gregorian leap-year rule. Year 0 is a leap year.
pub(crate) fn is_leap_year(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// 365 or 366.
pub(crate) fn days_in_year(year: i64) -> i64 {
    if is_leap_year(year) { 366 } else { 365 }
}

/// Luxon `daysInMonth`: tolerates any month by rolling it into the year.
/// `None` if the rolled year leaves ±1e9.
pub(crate) fn days_in_month(year: i64, month: i64) -> Option<i64> {
    let month0 = month.checked_sub(1)?;
    let mod_month0 = floor_mod(month0, 12);
    let mod_year = year.checked_add(floor_div(month0, 12))?;
    if !(-1_000_000_000..=1_000_000_000).contains(&mod_year) {
        return None;
    }
    if mod_month0 == 1 {
        return Some(if is_leap_year(mod_year) { 29 } else { 28 });
    }
    MONTH_LENGTHS
        .get(usize::try_from(mod_month0).ok()?)
        .copied()
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
///
/// Domain: `|year| <= 400_000` and `month` in 1..=12; values outside are
/// clamped. `day` may be any `u8` (it is simply added).
// Range proof: after the clamps |year| <= 400 000, 1 <= m <= 12 and
// 0 <= d <= 255, so |era| <= 1001, 0 <= yoe <= 399, 0 <= mp <= 11,
// 0 <= doy <= 591, 0 <= doe <= 146 322, and every product and sum, the
// result included, is below 1.5e8 in magnitude.
#[allow(clippy::arithmetic_side_effects)]
pub(crate) fn days_from_civil(year: i64, month: u8, day: u8) -> i64 {
    let year = year.clamp(-MAX_MATH_YEAR, MAX_MATH_YEAR);
    let m = i64::from(month.clamp(1, 12));
    let d = i64::from(day);
    let y = if m <= 2 { year - 1 } else { year };
    let era = floor_div(y, 400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * DAYS_IN_400_YEARS + doe - DAYS_TO_EPOCH
}

/// Civil date `(year, month, day)` of a day number since 1970-01-01.
///
/// Domain: `|days| <= 147_000_000` (which covers every year within
/// ±400 000); values outside are clamped.
// Range proof: |z| < 1.5e8 after the clamp, so |era| <= 1007 and
// 0 <= doe <= 146 096; the other values have the ranges noted beside
// them, and every product stays under 1e9.
#[allow(clippy::arithmetic_side_effects)]
pub(crate) fn civil_from_days(days: i64) -> (i64, u8, u8) {
    let z = days.clamp(-MAX_DAYS, MAX_DAYS) + DAYS_TO_EPOCH;
    let era = floor_div(z, DAYS_IN_400_YEARS);
    let doe = z - era * DAYS_IN_400_YEARS; // 0..=146096
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365; // 0..=399
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 0..=365
    let mp = (5 * doy + 2) / 153; // 0..=11
    let d = doy - (153 * mp + 2) / 5 + 1; // 1..=31
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // 1..=12
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, to_u8(m), to_u8(d))
}

/// `Date.UTC` semantics: every field may be out of range and rolls over.
/// The sum is formed in `i128`. `None` if the result is outside
/// ±[`MAX_LOCAL_MS`] (Luxon's "invalid input").
// Range proof: each input is an i64 widened to i128, so every product
// below is under 2^95 in magnitude and a sum of five of them is under
// 2^98; nothing can overflow an i128. The results are range-checked
// before they are narrowed.
#[allow(clippy::arithmetic_side_effects)]
pub(crate) fn local_ms_from_raw(f: &RawFields) -> Option<i64> {
    let ym: i128 = i128::from(f.year) * 12 + (i128::from(f.month) - 1);
    let y = ym.div_euclid(12);
    let m = ym.rem_euclid(12) + 1;
    if y.abs() > i128::from(MAX_MATH_YEAR) {
        return None;
    }
    let y = i64::try_from(y).ok()?;
    let m = u8::try_from(m).ok()?;
    let days: i128 = i128::from(days_from_civil(y, m, 1)) + (i128::from(f.day) - 1);
    let ms: i128 = days * i128::from(MS_PER_DAY)
        + i128::from(f.hour) * 3_600_000
        + i128::from(f.minute) * 60_000
        + i128::from(f.second) * 1000
        + i128::from(f.millisecond);
    if ms.abs() > i128::from(MAX_LOCAL_MS) {
        return None;
    }
    i64::try_from(ms).ok()
}

/// Local milliseconds of valid civil fields.
// Range proof: |days| < 1.5e8, so |days * MS_PER_DAY| < 1.3e16; the
// fields are u8 and u16, so the time part is below 9.5e8.
#[allow(clippy::arithmetic_side_effects)]
pub(crate) fn local_ms_from_civil(c: &Civil) -> i64 {
    days_from_civil(i64::from(c.year), c.month, c.day) * MS_PER_DAY
        + i64::from(c.hour) * 3_600_000
        + i64::from(c.minute) * 60_000
        + i64::from(c.second) * 1000
        + i64::from(c.millisecond)
}

/// Civil fields of a local millisecond value.
///
/// Domain: `|local_ms| <= MAX_LOCAL_MS`; values outside are clamped.
pub(crate) fn civil_from_local_ms(local_ms: i64) -> Civil {
    let local_ms = local_ms.clamp(-MAX_LOCAL_MS, MAX_LOCAL_MS);
    let days = floor_div(local_ms, MS_PER_DAY); // |days| <= 100_000_005
    let rem = floor_mod(local_ms, MS_PER_DAY); // 0..86_400_000
    let (y, month, day) = civil_from_days(days);
    Civil {
        year: i32::try_from(y).unwrap_or(0),
        month,
        day,
        hour: to_u8(rem / 3_600_000),
        minute: to_u8(rem / 60_000 % 60),
        second: to_u8(rem / 1000 % 60),
        millisecond: to_u16(rem % 1000),
    }
}

/// ISO weekday of a civil date: 1 = Monday … 7 = Sunday. Works for any year
/// (the Gregorian calendar repeats every 400 years, a whole number of weeks).
pub(crate) fn day_of_week(year: i64, month: u8, day: u8) -> u8 {
    // y is in 2000..=2399, |days| < 1.5e8, and the remainder is in 0..=6.
    let y = floor_mod(year, 400).saturating_add(2000);
    let days = days_from_civil(y, month, day);
    // 1970-01-01 was a Thursday (4).
    to_u8(floor_mod(days.saturating_add(3), 7).saturating_add(1))
}

fn ladder(year: i64) -> &'static [u16; 12] {
    if is_leap_year(year) {
        &ORDINAL_LADDER_LEAP
    } else {
        &ORDINAL_LADDER
    }
}

/// Day of the year, 1..=366, of a valid civil date.
pub(crate) fn ordinal(year: i64, month: u8, day: u8) -> u16 {
    let idx = usize::from(month.clamp(1, 12)).saturating_sub(1);
    let base = ladder(year).get(idx).copied().unwrap_or(0);
    // base <= 335 and day <= 255.
    base.saturating_add(u16::from(day))
}

/// Month and day of an ordinal: the largest month whose cumulative offset is
/// below the ordinal. The ordinal is clamped into the year.
pub(crate) fn month_day_from_ordinal(year: i64, ordinal: u16) -> (u8, u8) {
    let ordinal = ordinal.clamp(1, to_u16(days_in_year(year)));
    for (idx, base) in ladder(year).iter().enumerate().rev() {
        if *base < ordinal {
            // idx <= 11; ordinal - base is in 1..=31.
            return (
                to_u8(i64::try_from(idx).unwrap_or(0).saturating_add(1)),
                to_u8(i64::from(ordinal.saturating_sub(*base))),
            );
        }
    }
    (1, 1)
}

/// Luxon `isoWeekdayToLocal`: position of an ISO weekday in a week that
/// starts on ISO weekday `start_of_week`. Both are clamped to 1..=7.
pub(crate) fn iso_weekday_to_local(iso_weekday: u8, start_of_week: u8) -> u8 {
    let wd = iso_weekday.clamp(1, 7);
    let sow = start_of_week.clamp(1, 7);
    // wd + 7 is in 8..=14 and sow in 1..=7, so the difference is in 1..=13.
    (wd.saturating_add(7).saturating_sub(sow) % 7).saturating_add(1)
}

/// Luxon `firstWeekOffset`.
pub(crate) fn first_week_offset(year: i64, min_days: u8, start_of_week: u8) -> i64 {
    let min_days = min_days.clamp(1, 7);
    let first = iso_weekday_to_local(day_of_week(year, 1, min_days), start_of_week);
    // Result in -7..=5.
    i64::from(min_days)
        .saturating_sub(i64::from(first))
        .saturating_sub(1)
}

/// Luxon `weeksInWeekYear`: 52 or 53 (or 54 for unusual week settings).
pub(crate) fn weeks_in_week_year(week_year: i64, min_days: u8, start_of_week: u8) -> u8 {
    // Reduce into one 400-year cycle so that `y + 1` cannot overflow.
    let y = floor_mod(week_year, 400).saturating_add(2000);
    let this = first_week_offset(y, min_days, start_of_week);
    let next = first_week_offset(y.saturating_add(1), min_days, start_of_week);
    // 365 or 366, minus and plus an offset in -7..=5.
    to_u8(days_in_year(y).saturating_sub(this).saturating_add(next) / 7)
}

/// Luxon `gregorianToWeek`. With `min_days = 4, start_of_week = 1` this is
/// the ISO week date. `weekday` in the result is the local weekday.
pub(crate) fn gregorian_to_week(
    year: i64,
    month: u8,
    day: u8,
    min_days: u8,
    start_of_week: u8,
) -> WeekDate {
    let min_days = min_days.clamp(1, 7);
    let ord = i64::from(ordinal(year, month, day));
    let weekday = i64::from(iso_weekday_to_local(
        day_of_week(year, month, day),
        start_of_week,
    ));
    // ord <= 590, so the numerator is in -6..=603.
    let numerator = ord
        .saturating_sub(weekday)
        .saturating_add(14)
        .saturating_sub(i64::from(min_days));
    let mut week_number = floor_div(numerator, 7);
    let week_year;
    if week_number < 1 {
        week_year = year.saturating_sub(1);
        week_number = i64::from(weeks_in_week_year(week_year, min_days, start_of_week));
    } else if week_number > i64::from(weeks_in_week_year(year, min_days, start_of_week)) {
        week_year = year.saturating_add(1);
        week_number = 1;
    } else {
        week_year = year;
    }
    WeekDate {
        week_year,
        week_number,
        weekday,
    }
}

/// Luxon `weekToGregorian` up to the ordinal: returns `(year, ordinal)` with
/// the ordinal folded once into the neighbouring year when it leaves the
/// week year. For validated input the ordinal is in range; for loose input
/// (Luxon `set`) it may still be out of range and is meant to be rolled over
/// through [`local_ms_from_raw`] as `month = 1, day = ordinal`.
/// `None` on arithmetic overflow.
pub(crate) fn week_to_year_ordinal(
    w: &WeekDate,
    min_days: u8,
    start_of_week: u8,
) -> Option<(i64, i64)> {
    let min_days = min_days.clamp(1, 7);
    let wd_ref = i64::from(iso_weekday_to_local(
        day_of_week(w.week_year, 1, min_days),
        start_of_week,
    ));
    let mut ordinal = w
        .week_number
        .checked_mul(7)?
        .checked_add(w.weekday)?
        .checked_sub(wd_ref)?
        .checked_sub(7)?
        .checked_add(i64::from(min_days))?;
    let year_len = days_in_year(w.week_year);
    let year;
    if ordinal < 1 {
        year = w.week_year.checked_sub(1)?;
        ordinal = ordinal.checked_add(days_in_year(year))?;
    } else if ordinal > year_len {
        year = w.week_year.checked_add(1)?;
        ordinal = ordinal.checked_sub(year_len)?;
    } else {
        year = w.week_year;
    }
    Some((year, ordinal))
}

/// Luxon `hasInvalidGregorianData`: month 1..=12, day 1..=days in month.
/// The error carries the unit name Luxon reports.
pub(crate) fn validate_gregorian(year: i64, month: i64, day: i64) -> Result<(), Error> {
    if !(1..=12).contains(&month) {
        return Err(Error::out_of_range("month", month));
    }
    let max_day = if month == 2 {
        if is_leap_year(year) { 29 } else { 28 }
    } else {
        usize::try_from(month.saturating_sub(1))
            .ok()
            .and_then(|i| MONTH_LENGTHS.get(i))
            .copied()
            .unwrap_or(31)
    };
    if !(1..=max_day).contains(&day) {
        return Err(Error::out_of_range("day", day));
    }
    Ok(())
}

/// Luxon `hasInvalidOrdinalData`: ordinal 1..=days in year.
pub(crate) fn validate_ordinal(year: i64, ordinal: i64) -> Result<(), Error> {
    if !(1..=days_in_year(year)).contains(&ordinal) {
        return Err(Error::out_of_range("ordinal", ordinal));
    }
    Ok(())
}

/// Luxon `hasInvalidWeekData`: week 1..=weeks in the week year, weekday 1..=7.
pub(crate) fn validate_week(w: &WeekDate, min_days: u8, start_of_week: u8) -> Result<(), Error> {
    let weeks = i64::from(weeks_in_week_year(w.week_year, min_days, start_of_week));
    if !(1..=weeks).contains(&w.week_number) {
        return Err(Error::out_of_range("week", w.week_number));
    }
    if !(1..=7).contains(&w.weekday) {
        return Err(Error::out_of_range("weekday", w.weekday));
    }
    Ok(())
}

/// Luxon `hasInvalidTimeData`: hour 0..=23 (or 24:00:00.000), minute and
/// second 0..=59, millisecond 0..=999.
pub(crate) fn validate_time(
    hour: i64,
    minute: i64,
    second: i64,
    millisecond: i64,
) -> Result<(), Error> {
    let valid_hour =
        (0..=23).contains(&hour) || (hour == 24 && minute == 0 && second == 0 && millisecond == 0);
    if !valid_hour {
        return Err(Error::out_of_range("hour", hour));
    }
    if !(0..=59).contains(&minute) {
        return Err(Error::out_of_range("minute", minute));
    }
    if !(0..=59).contains(&second) {
        return Err(Error::out_of_range("second", second));
    }
    if !(0..=999).contains(&millisecond) {
        return Err(Error::out_of_range("millisecond", millisecond));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::MAX_TS;

    fn raw(
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        minute: i64,
        second: i64,
        millisecond: i64,
    ) -> RawFields {
        RawFields {
            year,
            month,
            day,
            hour,
            minute,
            second,
            millisecond,
        }
    }

    #[test]
    fn floor_helpers() {
        assert_eq!(floor_div(7, 2), 3);
        assert_eq!(floor_div(-7, 2), -4);
        assert_eq!(floor_mod(-7, 2), 1);
        assert_eq!(floor_mod(-1, 12), 11);
        assert_eq!(floor_div(i64::MIN, 1), i64::MIN);
        assert_eq!(floor_div(5, 0), 0);
        assert_eq!(floor_mod(5, -3), 0);
    }

    #[test]
    fn leap_years() {
        // R§3.1: proleptic Gregorian, year 0 is leap.
        for y in [0, 4, 400, 2000, 2016, 2020, -4, -400] {
            assert!(is_leap_year(y), "{y}");
        }
        for y in [1, 100, 1900, 2100, 2017, -1, -100] {
            assert!(!is_leap_year(y), "{y}");
        }
        assert_eq!(days_in_year(2016), 366);
        assert_eq!(days_in_year(2017), 365);
        assert!(!is_leap_year(i64::MAX));
        assert!(is_leap_year(i64::MIN));
    }

    #[test]
    fn month_lengths() {
        assert_eq!(days_in_month(2017, 2), Some(28));
        assert_eq!(days_in_month(2016, 2), Some(29));
        assert_eq!(days_in_month(1900, 2), Some(28));
        assert_eq!(days_in_month(2000, 2), Some(29));
        let lens: Vec<i64> = (1..=12).map(|m| days_in_month(2017, m).unwrap()).collect();
        assert_eq!(lens, vec![31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
        // Out-of-range months roll into the year (Luxon floorMod).
        assert_eq!(days_in_month(2015, 14), Some(29)); // Feb 2016
        assert_eq!(days_in_month(2017, 0), Some(31)); // Dec 2016
        assert_eq!(days_in_month(2017, -10), Some(29)); // Feb 2016
        assert_eq!(days_in_month(2017, 13), Some(31));
        assert_eq!(days_in_month(i64::MAX, 13), None);
        assert_eq!(days_in_month(0, i64::MIN), None);
        assert_eq!(days_in_month(2_000_000_000, 1), None);
    }

    #[test]
    fn day_numbers() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(2017, 5, 15), 17_301);
        assert_eq!(days_from_civil(0, 1, 1), -719_528);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(-719_528), (0, 1, 1));
        assert_eq!(civil_from_days(-719_529), (-1, 12, 31));
    }

    #[test]
    fn day_numbers_at_the_limits() {
        // R§3.12: ±8.64e15 ms are -271821-04-20 and +275760-09-13.
        assert_eq!(days_from_civil(275_760, 9, 13), 100_000_000);
        assert_eq!(days_from_civil(-271_821, 4, 20), -100_000_000);
        assert_eq!(civil_from_days(100_000_000), (275_760, 9, 13));
        assert_eq!(civil_from_days(-100_000_000), (-271_821, 4, 20));
        // The documented domain and beyond: clamped, no overflow.
        let top = days_from_civil(MAX_MATH_YEAR, 12, 31);
        assert_eq!(civil_from_days(top), (MAX_MATH_YEAR, 12, 31));
        let bottom = days_from_civil(-MAX_MATH_YEAR, 1, 1);
        assert_eq!(civil_from_days(bottom), (-MAX_MATH_YEAR, 1, 1));
        assert!(top < MAX_DAYS && bottom > -MAX_DAYS);
        assert!(civil_from_days(MAX_DAYS).0 > MAX_MATH_YEAR);
        assert!(civil_from_days(-MAX_DAYS).0 < -MAX_MATH_YEAR);
        assert_eq!(civil_from_days(i64::MAX), civil_from_days(MAX_DAYS));
        assert_eq!(civil_from_days(i64::MIN), civil_from_days(-MAX_DAYS));
        assert_eq!(
            days_from_civil(i64::MAX, 12, 31),
            days_from_civil(MAX_MATH_YEAR, 12, 31)
        );
        assert_eq!(
            days_from_civil(i64::MIN, 1, 1),
            days_from_civil(-MAX_MATH_YEAR, 1, 1)
        );
        assert_eq!(days_from_civil(2017, 0, 1), days_from_civil(2017, 1, 1));
        assert_eq!(days_from_civil(2017, 200, 1), days_from_civil(2017, 12, 1));
    }

    #[test]
    fn civil_round_trip_every_day_of_some_years() {
        for year in [
            -271_821i64,
            -1,
            0,
            1,
            99,
            100,
            1900,
            1970,
            2000,
            2016,
            2100,
            275_760,
        ] {
            let start = days_from_civil(year, 1, 1);
            let mut prev = None;
            for n in 0..days_in_year(year) {
                let (y, m, d) = civil_from_days(start + n);
                assert_eq!(y, year);
                assert_eq!(days_from_civil(y, m, d), start + n);
                assert_eq!(i64::from(ordinal(y, m, d)), n + 1);
                assert_eq!(month_day_from_ordinal(y, ordinal(y, m, d)), (m, d));
                if let Some((pm, pd)) = prev {
                    assert!((m, d) > (pm, pd));
                }
                prev = Some((m, d));
            }
        }
    }

    #[test]
    fn date_utc_rollover() {
        // R§3.1: Date.UTC normalizes overflow in every field.
        let base = local_ms_from_raw(&raw(2017, 1, 1, 0, 0, 0, 0)).unwrap();
        assert_eq!(base, 1_483_228_800_000);
        assert_eq!(local_ms_from_raw(&raw(2016, 13, 1, 0, 0, 0, 0)), Some(base));
        assert_eq!(local_ms_from_raw(&raw(2017, 1, 0, 24, 0, 0, 0)), Some(base));
        assert_eq!(local_ms_from_raw(&raw(2017, 0, 32, 0, 0, 0, 0)), Some(base));
        assert_eq!(
            local_ms_from_raw(&raw(2017, 1, 1, 0, 75, 0, 0)),
            Some(base + 75 * 60_000)
        );
        assert_eq!(
            local_ms_from_raw(&raw(2017, 1, 1, 0, 0, 0, -1)),
            Some(base - 1)
        );
        assert_eq!(
            local_ms_from_raw(&raw(2017, 2, 31, 0, 0, 0, 0)),
            local_ms_from_raw(&raw(2017, 3, 3, 0, 0, 0, 0))
        );
        assert_eq!(
            local_ms_from_raw(&raw(2017, -11, 1, 0, 0, 0, 0)),
            local_ms_from_raw(&raw(2016, 1, 1, 0, 0, 0, 0))
        );
        // Ordinal passed as "January + ordinal" (Luxon uncomputeOrdinal).
        assert_eq!(
            local_ms_from_raw(&raw(2016, 1, 200, 0, 0, 0, 0)),
            local_ms_from_raw(&raw(2016, 7, 18, 0, 0, 0, 0))
        );
        // Years 0..99 are not remapped to 1900..1999.
        assert_eq!(
            civil_from_local_ms(local_ms_from_raw(&raw(99, 1, 1, 0, 0, 0, 0)).unwrap()).year,
            99
        );
        assert_eq!(local_ms_from_raw(&raw(1970, 1, 1, 0, 0, 0, 0)), Some(0));
    }

    #[test]
    fn local_ms_limits() {
        assert_eq!(
            local_ms_from_raw(&raw(275_760, 9, 13, 0, 0, 0, 0)),
            Some(MAX_TS)
        );
        assert_eq!(
            local_ms_from_raw(&raw(-271_821, 4, 20, 0, 0, 0, 0)),
            Some(-MAX_TS)
        );
        assert_eq!(
            local_ms_from_raw(&raw(275_760, 9, 17, 4, 0, 0, 0)),
            Some(MAX_LOCAL_MS)
        );
        assert_eq!(local_ms_from_raw(&raw(275_760, 9, 17, 4, 0, 0, 1)), None);
        assert_eq!(
            local_ms_from_raw(&raw(-271_821, 4, 15, 20, 0, 0, 0)),
            Some(-MAX_LOCAL_MS)
        );
        assert_eq!(
            local_ms_from_raw(&raw(-271_821, 4, 15, 19, 59, 59, 999)),
            None
        );
        let big = [i64::MAX, i64::MIN];
        for a in big {
            for b in big {
                assert_eq!(local_ms_from_raw(&raw(a, b, a, b, a, b, a)), None);
                assert_eq!(local_ms_from_raw(&raw(2017, a, 1, 0, 0, 0, 0)), None);
                assert_eq!(local_ms_from_raw(&raw(2017, 1, b, 0, 0, 0, 0)), None);
                assert_eq!(local_ms_from_raw(&raw(2017, 1, 1, 0, 0, 0, a)), None);
            }
        }
        // Large fields that cancel are fine.
        assert_eq!(
            local_ms_from_raw(&raw(1970, 1, 1, 1_000_000_000, -60_000_000_000, 0, 0)),
            Some(0)
        );
    }

    #[test]
    fn civil_fields() {
        let c = civil_from_local_ms(1_494_839_423_004);
        assert_eq!(
            c,
            Civil {
                year: 2017,
                month: 5,
                day: 15,
                hour: 9,
                minute: 10,
                second: 23,
                millisecond: 4
            }
        );
        assert_eq!(local_ms_from_civil(&c), 1_494_839_423_004);
        let c = civil_from_local_ms(-1);
        assert_eq!(
            c,
            Civil {
                year: 1969,
                month: 12,
                day: 31,
                hour: 23,
                minute: 59,
                second: 59,
                millisecond: 999
            }
        );
        let c = civil_from_local_ms(MAX_TS);
        assert_eq!((c.year, c.month, c.day, c.hour), (275_760, 9, 13, 0));
        let c = civil_from_local_ms(-MAX_TS);
        assert_eq!((c.year, c.month, c.day, c.hour), (-271_821, 4, 20, 0));
        // New York at the maximum instant: +275760-09-12T20:00 (R§3.12).
        let c = civil_from_local_ms(MAX_TS - 4 * 3_600_000);
        assert_eq!((c.year, c.month, c.day, c.hour), (275_760, 9, 12, 20));
        let c = civil_from_local_ms(MAX_LOCAL_MS);
        assert_eq!(local_ms_from_civil(&c), MAX_LOCAL_MS);
        let c = civil_from_local_ms(-MAX_LOCAL_MS);
        assert_eq!(local_ms_from_civil(&c), -MAX_LOCAL_MS);
        assert_eq!(
            civil_from_local_ms(i64::MAX),
            civil_from_local_ms(MAX_LOCAL_MS)
        );
        assert_eq!(
            civil_from_local_ms(i64::MIN),
            civil_from_local_ms(-MAX_LOCAL_MS)
        );
        assert_eq!(RawFields::from(&c).year, i64::from(c.year));
    }

    #[test]
    fn weekdays() {
        assert_eq!(day_of_week(1970, 1, 1), 4);
        assert_eq!(day_of_week(2017, 5, 15), 1);
        assert_eq!(day_of_week(2017, 5, 25), 4);
        assert_eq!(day_of_week(2000, 1, 1), 6);
        assert_eq!(day_of_week(1983, 10, 14), 5);
        assert_eq!(day_of_week(2021, 1, 3), 7);
        assert_eq!(day_of_week(275_760, 9, 13), 6);
        assert_eq!(day_of_week(-271_821, 4, 20), 2);
        // Any year works (400-year cycle).
        assert_eq!(
            day_of_week(i64::MAX, 1, 1),
            day_of_week(floor_mod(i64::MAX, 400) + 2000, 1, 1)
        );
        assert_eq!(day_of_week(2017 + 400_000_000, 5, 15), 1);
        assert_eq!(day_of_week(2017 - 400_000_000, 5, 15), 1);
        assert_eq!(day_of_week(i64::MIN, 1, 1), day_of_week(2192, 1, 1));
    }

    #[test]
    fn ordinals() {
        // R§3.1 examples.
        assert_eq!(month_day_from_ordinal(2016, 200), (7, 18));
        assert_eq!(month_day_from_ordinal(2000, 366), (12, 31));
        assert_eq!(month_day_from_ordinal(2005, 234), (8, 22));
        assert_eq!(month_day_from_ordinal(2017, 1), (1, 1));
        assert_eq!(month_day_from_ordinal(2017, 59), (2, 28));
        assert_eq!(month_day_from_ordinal(2017, 60), (3, 1));
        assert_eq!(month_day_from_ordinal(2016, 60), (2, 29));
        assert_eq!(ordinal(2016, 7, 18), 200);
        assert_eq!(ordinal(2017, 12, 31), 365);
        assert_eq!(ordinal(2016, 12, 31), 366);
        // Clamped.
        assert_eq!(month_day_from_ordinal(2017, 0), (1, 1));
        assert_eq!(month_day_from_ordinal(2017, 366), (12, 31));
        assert_eq!(month_day_from_ordinal(2017, u16::MAX), (12, 31));
    }

    fn iso(y: i64, m: u8, d: u8) -> (i64, i64, i64) {
        let w = gregorian_to_week(y, m, d, 4, 1);
        (w.week_year, w.week_number, w.weekday)
    }

    #[test]
    fn iso_weeks() {
        // R§3.10 verified list.
        assert_eq!(iso(2005, 1, 1), (2004, 53, 6));
        assert_eq!(iso(2005, 1, 2), (2004, 53, 7));
        assert_eq!(iso(2007, 1, 1), (2007, 1, 1));
        assert_eq!(iso(2007, 12, 31), (2008, 1, 1));
        assert_eq!(iso(2008, 12, 29), (2009, 1, 1));
        assert_eq!(iso(2009, 12, 31), (2009, 53, 4));
        assert_eq!(iso(2010, 1, 3), (2009, 53, 7));
        assert_eq!(iso(2010, 1, 4), (2010, 1, 1));
        assert_eq!(iso(2014, 12, 31), (2015, 1, 3));
        assert_eq!(iso(2020, 12, 31), (2020, 53, 4));
        assert_eq!(iso(2021, 1, 3), (2020, 53, 7));
        assert_eq!(iso(2022, 1, 1), (2021, 52, 6));
        for (y, n) in [
            (2004, 53),
            (2013, 52),
            (2009, 53),
            (2015, 53),
            (2020, 53),
            (2021, 52),
        ] {
            assert_eq!(weeks_in_week_year(y, 4, 1), n, "{y}");
        }
        assert_eq!(
            weeks_in_week_year(i64::MAX, 4, 1),
            weeks_in_week_year(floor_mod(i64::MAX, 400) + 2000, 4, 1)
        );
        assert!(matches!(weeks_in_week_year(i64::MIN, 4, 1), 52 | 53));
    }

    #[test]
    fn locale_weeks() {
        // R§3.10: en-US (Sunday start = ISO weekday 7, minimal days 1).
        let w = gregorian_to_week(2022, 1, 1, 1, 7);
        assert_eq!((w.week_year, w.week_number, w.weekday), (2022, 1, 7));
        let w = gregorian_to_week(2005, 1, 2, 1, 7);
        assert_eq!((w.week_year, w.week_number, w.weekday), (2005, 2, 1));
        let w = gregorian_to_week(2007, 12, 30, 1, 7);
        assert_eq!((w.week_year, w.week_number, w.weekday), (2008, 1, 1));
        assert_eq!(weeks_in_week_year(2020, 1, 7), 52);
        assert_eq!(weeks_in_week_year(2020, 4, 1), 53);
        // de-DE (Monday, 4): 2014-12-31 is 2015/1/3.
        let w = gregorian_to_week(2014, 12, 31, 4, 1);
        assert_eq!((w.week_year, w.week_number, w.weekday), (2015, 1, 3));
        assert_eq!(iso_weekday_to_local(7, 7), 1);
        assert_eq!(iso_weekday_to_local(1, 7), 2);
        assert_eq!(iso_weekday_to_local(6, 7), 7);
        assert_eq!(iso_weekday_to_local(3, 1), 3);
        assert_eq!(iso_weekday_to_local(5, 6), 7);
        // Out-of-range settings are clamped, never panic.
        assert_eq!(iso_weekday_to_local(0, 0), 1);
        assert_eq!(iso_weekday_to_local(255, 255), 1);
        let _ = gregorian_to_week(2020, 6, 1, 0, 0);
        let _ = gregorian_to_week(2020, 6, 1, 255, 255);
        let _ = weeks_in_week_year(2020, 255, 0);
    }

    fn from_week(wy: i64, wn: i64, wd: i64, min_days: u8, sow: u8) -> (i64, u8, u8) {
        let (y, ord) = week_to_year_ordinal(
            &WeekDate {
                week_year: wy,
                week_number: wn,
                weekday: wd,
            },
            min_days,
            sow,
        )
        .unwrap();
        let (m, d) = month_day_from_ordinal(y, u16::try_from(ord).unwrap());
        (y, m, d)
    }

    #[test]
    fn week_to_gregorian() {
        // R§3.10.
        assert_eq!(from_week(2016, 2, 3, 4, 1), (2016, 1, 13));
        assert_eq!(from_week(2009, 53, 7, 4, 1), (2010, 1, 3));
        assert_eq!(from_week(2004, 53, 6, 4, 1), (2005, 1, 1));
        assert_eq!(from_week(2009, 1, 1, 4, 1), (2008, 12, 29));
        assert_eq!(from_week(2022, 1, 1, 1, 7), (2021, 12, 26));
        let w = WeekDate {
            week_year: i64::MAX,
            week_number: i64::MAX,
            weekday: 1,
        };
        assert_eq!(week_to_year_ordinal(&w, 4, 1), None);
        let w = WeekDate {
            week_year: i64::MIN,
            week_number: 1,
            weekday: i64::MIN,
        };
        assert_eq!(week_to_year_ordinal(&w, 4, 1), None);
        let w = WeekDate {
            week_year: i64::MAX,
            week_number: 53,
            weekday: 7,
        };
        let _ = week_to_year_ordinal(&w, 4, 1);
    }

    #[test]
    fn week_round_trip() {
        for (min_days, sow) in [(4u8, 1u8), (1, 7), (1, 6), (7, 1), (4, 7), (1, 1)] {
            let start = days_from_civil(1995, 1, 1);
            for n in 0..(366 * 12) {
                let (y, m, d) = civil_from_days(start + n);
                let w = gregorian_to_week(y, m, d, min_days, sow);
                assert!(
                    validate_week(&w, min_days, sow).is_ok(),
                    "{y}-{m}-{d} {w:?}"
                );
                let (yy, ord) = week_to_year_ordinal(&w, min_days, sow).unwrap();
                assert_eq!(
                    (yy, ord),
                    (y, i64::from(ordinal(y, m, d))),
                    "{y}-{m}-{d} {min_days} {sow}"
                );
            }
        }
    }

    #[test]
    fn validators() {
        // R§3.12 and R§7.1.
        assert!(validate_gregorian(2017, 2, 28).is_ok());
        assert!(validate_gregorian(2016, 2, 29).is_ok());
        assert!(validate_gregorian(i64::MAX, 12, 31).is_ok());
        assert_eq!(
            validate_gregorian(2017, 2, 30),
            Err(Error::UnitOutOfRange {
                unit: "day",
                value: 30.0
            })
        );
        assert_eq!(
            validate_gregorian(2017, 13, 1),
            Err(Error::UnitOutOfRange {
                unit: "month",
                value: 13.0
            })
        );
        assert_eq!(
            validate_gregorian(2017, 0, 1)
                .unwrap_err()
                .explanation()
                .unwrap(),
            "you specified 0 (of type number) as a month, which is invalid"
        );
        assert_eq!(
            validate_gregorian(2017, 6, 400),
            Err(Error::UnitOutOfRange {
                unit: "day",
                value: 400.0
            })
        );
        assert_eq!(
            validate_gregorian(2017, 6, 0),
            Err(Error::UnitOutOfRange {
                unit: "day",
                value: 0.0
            })
        );
        assert!(validate_gregorian(2017, i64::MIN, i64::MAX).is_err());

        assert!(validate_ordinal(2016, 366).is_ok());
        assert_eq!(
            validate_ordinal(2017, 366),
            Err(Error::UnitOutOfRange {
                unit: "ordinal",
                value: 366.0
            })
        );
        assert!(validate_ordinal(2017, 0).is_err());

        let w = |wy, wn, wd| WeekDate {
            week_year: wy,
            week_number: wn,
            weekday: wd,
        };
        assert!(validate_week(&w(2009, 53, 7), 4, 1).is_ok());
        assert_eq!(
            validate_week(&w(2013, 53, 1), 4, 1),
            Err(Error::UnitOutOfRange {
                unit: "week",
                value: 53.0
            })
        );
        assert_eq!(
            validate_week(&w(2013, 0, 1), 4, 1),
            Err(Error::UnitOutOfRange {
                unit: "week",
                value: 0.0
            })
        );
        assert_eq!(
            validate_week(&w(2013, 1, 8), 4, 1),
            Err(Error::UnitOutOfRange {
                unit: "weekday",
                value: 8.0
            })
        );
        assert_eq!(
            validate_week(&w(2013, 1, 0), 4, 1),
            Err(Error::UnitOutOfRange {
                unit: "weekday",
                value: 0.0
            })
        );
        assert!(validate_week(&w(i64::MAX, 1, 1), 4, 1).is_ok());

        assert!(validate_time(0, 0, 0, 0).is_ok());
        assert!(validate_time(23, 59, 59, 999).is_ok());
        assert!(validate_time(24, 0, 0, 0).is_ok());
        assert_eq!(
            validate_time(24, 0, 0, 1),
            Err(Error::UnitOutOfRange {
                unit: "hour",
                value: 24.0
            })
        );
        assert_eq!(
            validate_time(25, 0, 0, 0),
            Err(Error::UnitOutOfRange {
                unit: "hour",
                value: 25.0
            })
        );
        assert_eq!(
            validate_time(-1, 0, 0, 0),
            Err(Error::UnitOutOfRange {
                unit: "hour",
                value: -1.0
            })
        );
        assert_eq!(
            validate_time(23, 60, 0, 0),
            Err(Error::UnitOutOfRange {
                unit: "minute",
                value: 60.0
            })
        );
        // No leap seconds: 23:59:60 is invalid.
        assert_eq!(
            validate_time(23, 59, 60, 0),
            Err(Error::UnitOutOfRange {
                unit: "second",
                value: 60.0
            })
        );
        assert_eq!(
            validate_time(23, 59, 59, 1000),
            Err(Error::UnitOutOfRange {
                unit: "millisecond",
                value: 1000.0
            })
        );
    }
}
