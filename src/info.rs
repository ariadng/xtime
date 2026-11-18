// OWNER: WP6
//! `Info`: static queries about zones and locales (R§6.2).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::error::Result;
use crate::options::{LocaleOptions, MonthWidth, TextWidth};
use crate::zone::{TimeZone, ToZone};

/// Luxon's `Info`: static queries. A namespace; it cannot be constructed.
pub struct Info {
    _not_constructible: (),
}

/// What the build supports (Luxon `Info.features()`).
///
/// ```
/// let f = xtime::Features { relative: true, locale_week: true, embedded_tzdb: false, system_tzdb: false };
/// assert!(f.relative);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Features {
    /// Relative-time formatting is available (always `true`).
    pub relative: bool,
    /// Locale week data is available (always `true`).
    pub locale_week: bool,
    /// The embedded time zone database is compiled in.
    pub embedded_tzdb: bool,
    /// A system zoneinfo directory was found.
    pub system_tzdb: bool,
}

impl Info {
    /// Luxon `Info.hasDST`: `true` when the zone observes daylight saving
    /// time during the current year.
    pub fn has_dst(zone: impl ToZone) -> Result<bool> {
        crate::util::stub()
    }

    /// Luxon `Info.isValidIANAZone`.
    pub fn is_valid_iana_zone(name: &str) -> bool {
        // STUB
        false
    }

    /// Luxon `Info.normalizeZone`: resolves anything that names a zone.
    pub fn normalize_zone(input: impl ToZone) -> Result<TimeZone> {
        crate::util::stub()
    }

    /// Luxon `Info.getStartOfWeek`: the locale's first day of the week,
    /// 1 = Monday … 7 = Sunday.
    pub fn get_start_of_week(loc: &LocaleOptions) -> u8 {
        // STUB
        1
    }

    /// Luxon `Info.getMinimumDaysInFirstWeek`.
    pub fn get_minimum_days_in_first_week(loc: &LocaleOptions) -> u8 {
        // STUB
        4
    }

    /// Luxon `Info.getWeekendWeekdays`.
    pub fn get_weekend_weekdays(loc: &LocaleOptions) -> Vec<u8> {
        // STUB
        Vec::new()
    }

    /// Luxon `Info.months`: the twelve standalone month names.
    pub fn months(length: MonthWidth, loc: &LocaleOptions) -> Vec<String> {
        // STUB
        Vec::new()
    }

    /// Luxon `Info.monthsFormat`: the twelve month names in the form used
    /// inside a date.
    pub fn months_format(length: MonthWidth, loc: &LocaleOptions) -> Vec<String> {
        // STUB
        Vec::new()
    }

    /// Luxon `Info.weekdays`: the seven standalone weekday names, Monday
    /// first.
    pub fn weekdays(length: TextWidth, loc: &LocaleOptions) -> Vec<String> {
        // STUB
        Vec::new()
    }

    /// Luxon `Info.weekdaysFormat`: the seven weekday names in the form
    /// used inside a date.
    pub fn weekdays_format(length: TextWidth, loc: &LocaleOptions) -> Vec<String> {
        // STUB
        Vec::new()
    }

    /// Luxon `Info.meridiems`: the AM and PM markers.
    pub fn meridiems(loc: &LocaleOptions) -> Vec<String> {
        // STUB
        Vec::new()
    }

    /// Luxon `Info.eras`: the two era names (BC, AD).
    pub fn eras(length: TextWidth, loc: &LocaleOptions) -> Vec<String> {
        // STUB
        Vec::new()
    }

    /// Luxon `Info.features`, plus the time zone data sources of this build.
    pub fn features() -> Features {
        // STUB
        Features {
            relative: true,
            locale_week: true,
            embedded_tzdb: false,
            system_tzdb: false,
        }
    }

    /// Tags of the built-in and registered locales (extension).
    pub fn available_locales() -> Vec<String> {
        crate::locale::available_tags()
    }

    /// Names of the zones the active source offers, at most 2 048
    /// (extension).
    pub fn available_zones() -> Vec<String> {
        // STUB
        Vec::new()
    }
}
