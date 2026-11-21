// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP7
//! The Islamic (Hijri) calendars: day number to year, month and day, and
//! back.
//!
//! The five calendars are the ones ICU has, and each follows ICU's
//! arithmetic exactly, because `Intl.DateTimeFormat` is what Luxon prints:
//!
//! | Calendar | Rule |
//! |---|---|
//! | `islamic-civil` | Tabular: 30-year cycle with leap years 2, 5, 7, 10, 13, 16, 18, 21, 24, 26 and 29; 1 Muharram 1 is Friday 16 July 622 (Julian). |
//! | `islamic-tbla` | The same table one day earlier: 1 Muharram 1 is Thursday 15 July 622 (Julian). |
//! | `islamic-umalqura` | The Umm al-Qura table of Saudi Arabia for the years 1300 to 1600 (`umalqura.rs`), and `islamic-civil` before and after it. |
//! | `islamic`, `islamic-rgsa` | ICU's astronomical calendar: a month begins on the day after the last day whose "moon age" (the difference of the ecliptic longitudes of moon and sun, from the low-precision formulas of ICU's `CalendarAstronomer`) is negative at 00:00 UTC. ICU 78 uses this one rule for both identifiers. |
//!
//! The first three are integer arithmetic. The astronomical calendar is
//! ICU's floating-point computation, step for step, so that it gives the
//! same day as ICU also far from the present, where its formulas no longer
//! describe the real moon. Like ICU it counts years before the Hijra with
//! zero and negative numbers, in the one era the calendar has.

use super::Calendar;
use super::umalqura::{END_DAY, FIRST_DAY, FIRST_YEAR, LAST_YEAR, MONTH_LENGTHS};
use crate::math::floor_div;
use crate::util::num::f64_to_i64_trunc;

/// Day number (from 1970-01-01) of 1 Muharram 1 in the civil calendar:
/// 19 July 622 Gregorian, 16 July 622 Julian.
const CIVIL_EPOCH_DAY: i64 = -492_148;

/// Day number of the epoch of the `islamic-tbla` calendar, one day earlier.
const TBLA_EPOCH_DAY: i64 = -492_149;

/// Days in a 30-year cycle of the tabular calendar.
const CYCLE_DAYS: i64 = 10_631;

/// Milliseconds in a day.
const DAY_MS: i64 = 86_400_000;

/// The largest day count the functions accept, as a distance from the
/// epoch: far more than the supported instants need (about 1.0e8 days),
/// and small enough that no step below can overflow an `i64`.
const MAX_DAYS: i64 = 1_000_000_000_000;

/// A date of an Islamic calendar.
///
/// `month` is 1 to 12. `day` is 1 to 30 for every date the tabular
/// calendars produce; the astronomical calendar can give other numbers far
/// from the present, exactly where ICU does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HijriDate {
    /// The year; zero and negative before the Hijra.
    pub year: i64,
    /// The month, 1 = Muharram … 12 = Dhu al-Hijjah.
    pub month: u8,
    /// The day of the month.
    pub day: i64,
}

/// `true` for the five Islamic calendars.
pub(crate) fn is_islamic(cal: Calendar) -> bool {
    matches!(
        cal,
        Calendar::Islamic
            | Calendar::IslamicCivil
            | Calendar::IslamicTbla
            | Calendar::IslamicUmalqura
            | Calendar::IslamicRgsa
    )
}

/// A month number in 0..=11 as the 1-based `u8` of [`HijriDate`].
fn month_number(month0: i64) -> u8 {
    u8::try_from(month0.clamp(0, 11)).map_or(1, |m| m.saturating_add(1))
}

// ------------------------------------------------------------- tabular

/// Days from the epoch to the first day of a year of the tabular calendar
/// (ICU `IslamicCivilCalendar::yearStart`).
///
/// Callers pass |year| <= 3.0e9, so every product is below 2.0e12 in
/// magnitude and nothing saturates.
fn civil_year_start(year: i64) -> i64 {
    let leap_days = floor_div(year.saturating_mul(11).saturating_add(3), 30);
    year.saturating_sub(1)
        .saturating_mul(354)
        .saturating_add(leap_days)
}

/// Days from the start of a year to the first day of month `month0`
/// (0 to 11): the months alternate between 30 and 29 days.
fn civil_month_offset(month0: i64) -> i64 {
    // ceil(29.5 * month0); 0 <= month0 <= 11, so the product is at most 649.
    floor_div(month0.clamp(0, 11).saturating_mul(59).saturating_add(1), 2)
}

/// The tabular date of a day counted from the calendar's epoch
/// (ICU `IslamicCivilCalendar::handleComputeFields`).
///
/// |days| <= MAX_DAYS = 1.0e12, so `30 * days` is at most 3.0e13, the year
/// at most 3.0e9 in magnitude, and every other term is smaller than
/// these: nothing saturates.
fn civil_from_epoch_days(days: i64) -> HijriDate {
    let days = days.clamp(-MAX_DAYS, MAX_DAYS);
    let year = floor_div(days.saturating_mul(30).saturating_add(10_646), CYCLE_DAYS);
    let in_year = days.saturating_sub(civil_year_start(year));
    // ceil((in_year - 29) / 29.5), at most 11.
    let month0 = floor_div(in_year.saturating_mul(2), 59).clamp(0, 11);
    let day = in_year
        .saturating_sub(civil_month_offset(month0))
        .saturating_add(1);
    HijriDate {
        year,
        month: month_number(month0),
        day,
    }
}

/// The day, counted from the calendar's epoch, of a tabular date. The
/// month is taken modulo nothing: it must be 1 to 12.
fn civil_to_epoch_days(year: i64, month: u8, day: i64) -> Option<i64> {
    if !(1..=12).contains(&month) || year.checked_abs()? > 3_000_000_000 {
        return None;
    }
    let month0 = i64::from(month).checked_sub(1)?;
    civil_year_start(year)
        .checked_add(civil_month_offset(month0))?
        .checked_add(day)?
        .checked_sub(1)
}

// --------------------------------------------------------- Umm al-Qura

/// The length of month `month0` (0 to 11) of a year of the table.
fn umalqura_month_length(mask: u16, month0: u32) -> i64 {
    // Bit 11 is the first month.
    let bit = 11u32.saturating_sub(month0.min(11));
    if mask.checked_shr(bit).unwrap_or(0) & 1 == 1 {
        30
    } else {
        29
    }
}

/// The Umm al-Qura date of a day number inside the table.
fn umalqura_from_day(day_number: i64) -> Option<HijriDate> {
    if !(FIRST_DAY..END_DAY).contains(&day_number) {
        return None;
    }
    let mut rest = day_number.checked_sub(FIRST_DAY)?;
    let mut year = FIRST_YEAR;
    // At most 301 years of 12 months.
    for mask in MONTH_LENGTHS {
        for month0 in 0u32..12 {
            let length = umalqura_month_length(mask, month0);
            if rest < length {
                return Some(HijriDate {
                    year,
                    month: month_number(i64::from(month0)),
                    day: rest.checked_add(1)?,
                });
            }
            rest = rest.checked_sub(length)?;
        }
        year = year.checked_add(1)?;
    }
    None
}

/// The day number of an Umm al-Qura date of the years of the table.
fn umalqura_to_day(year: i64, month: u8, day: i64) -> Option<i64> {
    if !(FIRST_YEAR..=LAST_YEAR).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    let mut start = FIRST_DAY;
    let mut current = FIRST_YEAR;
    for mask in MONTH_LENGTHS {
        let months = if current == year {
            u32::from(month).saturating_sub(1)
        } else {
            12
        };
        for month0 in 0..months {
            start = start.checked_add(umalqura_month_length(mask, month0))?;
        }
        if current == year {
            return start.checked_add(day)?.checked_sub(1);
        }
        current = current.checked_add(1)?;
    }
    None
}

// -------------------------------------------------------- astronomical

/// ICU `CalendarAstronomer::SYNODIC_MONTH`.
const SYNODIC_MONTH: f64 = 29.530_588_853;

/// ICU `CalendarAstronomer::PI` (the same `f64`).
const PI: f64 = std::f64::consts::PI;

/// ICU `HIJRA_MILLIS`: 00:00 UTC of the civil epoch day.
const HIJRA_MS: i64 = CIVIL_EPOCH_DAY.saturating_mul(DAY_MS);

/// Most days a search for the start of a month may walk. Near the present
/// it walks one or two; at the limits of the supported range ICU's
/// formulas have drifted about 110 days from its own first guess.
const MAX_WALK: u32 = 2_000;

/// Most months the search for the month of a day may step back.
const MAX_MONTH_STEPS: u32 = 64;

/// ICU `norm2PI`: an angle in 0..2π.
fn norm_2pi(angle: f64) -> f64 {
    let range = PI * 2.0;
    angle - range * (angle / range).floor()
}

/// ICU `trueAnomaly`: Kepler's equation by Newton's method.
fn true_anomaly(mean_anomaly: f64, eccentricity: f64) -> f64 {
    let mut e = mean_anomaly;
    // The iteration converges in a few rounds; the bound is for safety.
    for _ in 0..64 {
        let delta = e - eccentricity * e.sin() - mean_anomaly;
        e -= delta / (1.0 - eccentricity * e.cos());
        if delta.abs() <= 1e-5 {
            break;
        }
    }
    2.0 * ((e / 2.0).tan() * ((1.0 + eccentricity) / (1.0 - eccentricity)).sqrt()).atan()
}

/// ICU `moonAge` of the Islamic calendar: the moon's ecliptic longitude
/// minus the sun's at an instant, in degrees from -180 to 180
/// (`CalendarAstronomer::getMoonAge`, written in the same order of
/// operations so that the same `f64` comes out).
fn moon_age(ms: f64) -> f64 {
    let julian_day = (ms + 210_866_760_000_000.0) / 86_400_000.0;
    let day = julian_day - 2_447_891.5;

    // The sun (ICU `getSunLongitude`).
    let sun_eta_g = 279.403_303 * PI / 180.0;
    let sun_omega_g = 282.768_422 * PI / 180.0;
    let epoch_angle = norm_2pi(PI * 2.0 / 365.242_191 * day);
    let mean_anomaly_sun = norm_2pi(epoch_angle + sun_eta_g - sun_omega_g);
    let sun_longitude = norm_2pi(true_anomaly(mean_anomaly_sun, 0.016_713) + sun_omega_g);

    // The moon (ICU `getMoonPosition`).
    let moon_l0 = 318.351_648 * PI / 180.0;
    let moon_p0 = 36.340_410 * PI / 180.0;
    let moon_n0 = 318.510_107 * PI / 180.0;
    let moon_i = 5.145_366 * PI / 180.0;
    let mean_longitude = norm_2pi(13.176_396_6 * PI / 180.0 * day + moon_l0);
    let mut mean_anomaly_moon = norm_2pi(mean_longitude - 0.111_404_1 * PI / 180.0 * day - moon_p0);
    let evection =
        1.2739 * PI / 180.0 * (2.0 * (mean_longitude - sun_longitude) - mean_anomaly_moon).sin();
    let annual = 0.1858 * PI / 180.0 * mean_anomaly_sun.sin();
    let a3 = 0.3700 * PI / 180.0 * mean_anomaly_sun.sin();
    mean_anomaly_moon += evection - annual - a3;
    let center = 6.2886 * PI / 180.0 * mean_anomaly_moon.sin();
    let a4 = 0.2140 * PI / 180.0 * (2.0 * mean_anomaly_moon).sin();
    let mut moon_longitude = mean_longitude + evection + center - annual + a4;
    let variation = 0.6583 * PI / 180.0 * (2.0 * (moon_longitude - sun_longitude)).sin();
    moon_longitude += variation;
    let mut node_longitude = norm_2pi(moon_n0 - 0.052_953_9 * PI / 180.0 * day);
    node_longitude -= 0.16 * PI / 180.0 * mean_anomaly_sun.sin();
    let y = (moon_longitude - node_longitude).sin();
    let x = (moon_longitude - node_longitude).cos();
    let moon_eclip_long = (y * moon_i.cos()).atan2(x) + node_longitude;

    let age = norm_2pi(moon_eclip_long - sun_longitude) * 180.0 / PI;
    if age > 180.0 { age - 360.0 } else { age }
}

/// ICU `trueMonthStart`: the day, counted from the civil epoch, on which
/// month `month` (counted from the epoch, origin 0) begins. `None` when
/// the search does not end within its bound.
fn true_month_start(month: i64) -> Option<i64> {
    let day_ms = 86_400_000.0_f64;
    // |month| <= 4.0e10 at every call, far inside the exact range of f64.
    let guess = (month as f64 * SYNODIC_MONTH).floor();
    let mut origin = HIJRA_MS as f64 + guess * day_ms;
    if moon_age(origin) >= 0.0 {
        let mut steps = 0u32;
        loop {
            origin -= day_ms;
            if moon_age(origin) < 0.0 {
                break;
            }
            steps = steps.checked_add(1).filter(|s| *s < MAX_WALK)?;
        }
    } else {
        let mut steps = 0u32;
        loop {
            origin += day_ms;
            if moon_age(origin) >= 0.0 {
                break;
            }
            steps = steps.checked_add(1).filter(|s| *s < MAX_WALK)?;
        }
    }
    let origin = f64_to_i64_trunc(origin)?;
    floor_div(origin.checked_sub(HIJRA_MS)?, DAY_MS).checked_add(1)
}

/// ICU `IslamicCalendar::handleComputeFields`: the astronomical date of a
/// local day, counted from the civil epoch. `utc_ms` is the instant that
/// is being formatted; ICU uses the moon's age at that instant as a hint
/// for which month to try first.
fn astronomical_from_epoch_days(days: i64, utc_ms: i64) -> Option<HijriDate> {
    if days.checked_abs()? > MAX_DAYS {
        return None;
    }
    let mut month = f64_to_i64_trunc((days as f64 / SYNODIC_MONTH).floor())?;
    let start_guess = f64_to_i64_trunc((month as f64 * SYNODIC_MONTH).floor())?;
    if days.checked_sub(start_guess)? >= 25 && moon_age(utc_ms as f64) > 0.0 {
        month = month.checked_add(1)?;
    }
    let mut steps = 0u32;
    while true_month_start(month)? > days {
        month = month.checked_sub(1)?;
        steps = steps.checked_add(1).filter(|s| *s < MAX_MONTH_STEPS)?;
    }
    // ICU: `month >= 0 ? month / 12 + 1 : (month + 1) / 12`, with C's
    // division that rounds toward zero.
    let year = if month >= 0 {
        month.checked_div(12)?.checked_add(1)?
    } else {
        month.checked_add(1)?.checked_div(12)?
    };
    let month0 = month.rem_euclid(12);
    let first = year.checked_sub(1)?.checked_mul(12)?.checked_add(month0)?;
    let day = days.checked_sub(true_month_start(first)?)?.checked_add(1)?;
    Some(HijriDate {
        year,
        month: month_number(month0),
        day,
    })
}

// --------------------------------------------------------------- public

/// The date of a day in an Islamic calendar.
///
/// `day_number` is the local calendar day counted from 1970-01-01 (the
/// proleptic Gregorian day number of `math::days_from_civil`) and `utc_ms`
/// the instant being formatted, which only the astronomical calendars
/// look at. A calendar that is not Islamic is treated as `islamic-civil`.
/// Never fails and never panics: day numbers beyond ±1.0e12 are clamped,
/// and an astronomical search that does not end falls back to the civil
/// date.
pub(crate) fn hijri_from_day_number(cal: Calendar, day_number: i64, utc_ms: i64) -> HijriDate {
    let day_number = day_number.clamp(-MAX_DAYS, MAX_DAYS);
    // |day_number| <= 1.0e12 and the epochs are about -4.9e5.
    let civil = || civil_from_epoch_days(day_number.saturating_sub(CIVIL_EPOCH_DAY));
    match cal {
        Calendar::IslamicTbla => civil_from_epoch_days(day_number.saturating_sub(TBLA_EPOCH_DAY)),
        Calendar::IslamicUmalqura => umalqura_from_day(day_number).unwrap_or_else(civil),
        Calendar::Islamic | Calendar::IslamicRgsa => {
            astronomical_from_epoch_days(day_number.saturating_sub(CIVIL_EPOCH_DAY), utc_ms)
                .unwrap_or_else(civil)
        }
        _ => civil(),
    }
}

/// The day number (from 1970-01-01) of a date of an Islamic calendar: the
/// inverse of [`hijri_from_day_number`] for every date that function
/// produces. `None` for a month outside 1 to 12, a year beyond ±3.0e9, or
/// an astronomical month whose start cannot be found.
pub(crate) fn hijri_to_day_number(cal: Calendar, year: i64, month: u8, day: i64) -> Option<i64> {
    match cal {
        Calendar::IslamicTbla => civil_to_epoch_days(year, month, day)?.checked_add(TBLA_EPOCH_DAY),
        Calendar::IslamicUmalqura if (FIRST_YEAR..=LAST_YEAR).contains(&year) => {
            umalqura_to_day(year, month, day)
        }
        Calendar::Islamic | Calendar::IslamicRgsa => {
            if !(1..=12).contains(&month) || year.checked_abs()? > 3_000_000_000 {
                return None;
            }
            let first = year
                .checked_sub(1)?
                .checked_mul(12)?
                .checked_add(i64::from(month))?
                .checked_sub(1)?;
            true_month_start(first)?
                .checked_add(day)?
                .checked_sub(1)?
                .checked_add(CIVIL_EPOCH_DAY)
        }
        _ => civil_to_epoch_days(year, month, day)?.checked_add(CIVIL_EPOCH_DAY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Calendar; 5] = [
        Calendar::Islamic,
        Calendar::IslamicCivil,
        Calendar::IslamicTbla,
        Calendar::IslamicUmalqura,
        Calendar::IslamicRgsa,
    ];

    fn ymd(cal: Calendar, day: i64) -> (i64, u8, i64) {
        let d = hijri_from_day_number(cal, day, day * DAY_MS);
        (d.year, d.month, d.day)
    }

    #[test]
    fn known_dates() {
        // Intl.DateTimeFormat("en-u-ca-…") of ICU 78.3 for 2014-08-06 and
        // for the civil epoch day, 622-07-19 (Gregorian).
        let day = crate::math::days_from_civil(2014, 8, 6);
        assert_eq!(ymd(Calendar::Islamic, day), (1435, 10, 11));
        assert_eq!(ymd(Calendar::IslamicRgsa, day), (1435, 10, 11));
        assert_eq!(ymd(Calendar::IslamicCivil, day), (1435, 10, 9));
        assert_eq!(ymd(Calendar::IslamicUmalqura, day), (1435, 10, 10));
        assert_eq!(ymd(Calendar::IslamicTbla, day), (1435, 10, 10));
        let epoch = crate::math::days_from_civil(622, 7, 19);
        assert_eq!(epoch, CIVIL_EPOCH_DAY);
        assert_eq!(ymd(Calendar::IslamicCivil, epoch), (1, 1, 1));
        assert_eq!(ymd(Calendar::IslamicUmalqura, epoch), (1, 1, 1));
        assert_eq!(ymd(Calendar::IslamicTbla, epoch), (1, 1, 2));
        assert_eq!(ymd(Calendar::Islamic, epoch), (1, 1, 2));
        // Years before the Hijra count down through zero.
        assert_eq!(ymd(Calendar::IslamicCivil, epoch - 1), (0, 12, 29));
        let early = crate::math::days_from_civil(600, 1, 1);
        assert_eq!(ymd(Calendar::IslamicCivil, early), (-23, 10, 6));
        assert_eq!(ymd(Calendar::IslamicTbla, early), (-23, 10, 7));
        assert_eq!(ymd(Calendar::Islamic, early), (-23, 10, 7));
    }

    #[test]
    fn the_table_meets_the_civil_calendar_at_both_ends() {
        assert_eq!(ymd(Calendar::IslamicUmalqura, FIRST_DAY), (1300, 1, 1));
        assert_eq!(
            ymd(Calendar::IslamicUmalqura, FIRST_DAY - 1),
            (1299, 12, 29)
        );
        assert_eq!(ymd(Calendar::IslamicUmalqura, END_DAY - 1), (1600, 12, 30));
        assert_eq!(ymd(Calendar::IslamicUmalqura, END_DAY), (1601, 1, 1));
        assert_eq!(ymd(Calendar::IslamicCivil, END_DAY), (1601, 1, 1));
        assert_eq!(ymd(Calendar::IslamicCivil, FIRST_DAY), (1300, 1, 1));
    }

    #[test]
    fn round_trips() {
        for cal in ALL {
            for day in (-600_000..200_000).step_by(37) {
                let d = hijri_from_day_number(cal, day, day * DAY_MS);
                assert_eq!(
                    hijri_to_day_number(cal, d.year, d.month, d.day),
                    Some(day),
                    "{cal:?} {day} {d:?}"
                );
                assert!((1..=12).contains(&d.month) && (1..=30).contains(&d.day));
            }
        }
    }

    #[test]
    fn days_follow_each_other() {
        for cal in ALL {
            let mut last = ymd(cal, -40_000);
            for day in -39_999..80_000 {
                let now = ymd(cal, day);
                let next_day = now == (last.0, last.1, last.2 + 1);
                let next_month = now.2 == 1
                    && (29..=30).contains(&last.2)
                    && (now.0, now.1)
                        == if last.1 == 12 {
                            (last.0 + 1, 1)
                        } else {
                            (last.0, last.1 + 1)
                        };
                assert!(
                    next_day || next_month,
                    "{cal:?} {day}: {last:?} then {now:?}"
                );
                last = now;
            }
        }
    }

    #[test]
    fn extreme_inputs_do_not_panic() {
        for cal in ALL {
            for day in [
                i64::MIN,
                i64::MIN + 1,
                -MAX_DAYS - 1,
                -100_000_000,
                -1,
                0,
                1,
                100_000_000,
                MAX_DAYS + 1,
                i64::MAX,
            ] {
                for ms in [i64::MIN, -1, 0, 1, i64::MAX] {
                    let d = hijri_from_day_number(cal, day, ms);
                    assert!((1..=12).contains(&d.month));
                }
            }
            for year in [
                i64::MIN,
                -3_000_000_001,
                -1,
                0,
                1,
                1300,
                1600,
                3_000_000_001,
                i64::MAX,
            ] {
                for month in [0u8, 1, 12, 13, 255] {
                    for day in [i64::MIN, 0, 1, 30, i64::MAX] {
                        let _ = hijri_to_day_number(cal, year, month, day);
                    }
                }
            }
        }
    }
}
