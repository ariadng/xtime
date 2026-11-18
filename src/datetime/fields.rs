// OWNER: WP2
//! Getters, week data, DST queries, possible offsets, and the plain
//! conversions (`to_millis`, `to_object`, …).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::DateTime;
use crate::error::Result;
use crate::locale::Calendar;
use crate::locale::numbering::NumberingSystem;
use crate::options::ResolvedLocaleOptions;
use crate::unit::{DateField, DateObject};
use crate::zone::TimeZone;
use std::time::SystemTime;

impl DateTime {
    /// Luxon `DateTime#get`: the value of any field.
    pub fn get(&self, field: DateField) -> i64 {
        // STUB
        0
    }

    /// The calendar year.
    pub fn year(&self) -> i32 {
        // STUB
        0
    }

    /// The quarter, 1–4.
    pub fn quarter(&self) -> u8 {
        // STUB
        0
    }

    /// The month, 1–12.
    pub fn month(&self) -> u8 {
        // STUB
        0
    }

    /// The day of the month, 1–31.
    pub fn day(&self) -> u8 {
        // STUB
        0
    }

    /// The hour, 0–23.
    pub fn hour(&self) -> u8 {
        // STUB
        0
    }

    /// The minute, 0–59.
    pub fn minute(&self) -> u8 {
        // STUB
        0
    }

    /// The second, 0–59.
    pub fn second(&self) -> u8 {
        // STUB
        0
    }

    /// The millisecond, 0–999.
    pub fn millisecond(&self) -> u16 {
        // STUB
        0
    }

    /// The ISO week-numbering year.
    pub fn week_year(&self) -> i32 {
        // STUB
        0
    }

    /// The ISO week number, 1–53.
    pub fn week_number(&self) -> u8 {
        // STUB
        0
    }

    /// The ISO weekday, 1 = Monday … 7 = Sunday.
    pub fn weekday(&self) -> u8 {
        // STUB
        0
    }

    /// The day of the year, 1–366.
    pub fn ordinal(&self) -> u16 {
        // STUB
        0
    }

    /// `true` on a weekend day of the locale.
    pub fn is_weekend(&self) -> bool {
        // STUB
        false
    }

    /// The weekday counted from the locale's first day of the week, 1–7.
    pub fn local_weekday(&self) -> u8 {
        // STUB
        0
    }

    /// The week number under the locale's week rules.
    pub fn local_week_number(&self) -> u8 {
        // STUB
        0
    }

    /// The week-numbering year under the locale's week rules.
    pub fn local_week_year(&self) -> i32 {
        // STUB
        0
    }

    /// The abbreviated month name in the value's locale, such as `Aug`.
    pub fn month_short(&self) -> String {
        // STUB
        String::new()
    }

    /// The full month name in the value's locale, such as `August`.
    pub fn month_long(&self) -> String {
        // STUB
        String::new()
    }

    /// The abbreviated weekday name in the value's locale, such as `Wed`.
    pub fn weekday_short(&self) -> String {
        // STUB
        String::new()
    }

    /// The full weekday name in the value's locale, such as `Wednesday`.
    pub fn weekday_long(&self) -> String {
        // STUB
        String::new()
    }

    /// The locale tag.
    pub fn locale(&self) -> &str {
        self.loc.locale.tag()
    }

    /// The explicitly configured numbering system, if any.
    pub fn numbering_system(&self) -> Option<NumberingSystem> {
        self.loc.numbering
    }

    /// The explicitly configured output calendar, if any.
    pub fn output_calendar(&self) -> Option<Calendar> {
        self.loc.calendar
    }

    /// The zone.
    pub fn zone(&self) -> &TimeZone {
        &self.zone
    }

    /// The name of the zone.
    pub fn zone_name(&self) -> String {
        // STUB
        String::new()
    }

    /// The UTC offset in minutes, truncated toward zero (as Luxon's ISO
    /// output prints it). See [`DateTime::offset_seconds`] for the exact
    /// value.
    pub fn offset(&self) -> i32 {
        // STUB
        0
    }

    /// The exact UTC offset in seconds (extension).
    pub fn offset_seconds(&self) -> i32 {
        self.offset
    }

    /// The short name of the offset, such as `EDT`.
    pub fn offset_name_short(&self) -> Option<String> {
        // STUB
        None
    }

    /// The long name of the offset, such as `Eastern Daylight Time`.
    pub fn offset_name_long(&self) -> Option<String> {
        // STUB
        None
    }

    /// `true` when the zone's offset never changes.
    pub fn is_offset_fixed(&self) -> bool {
        // STUB
        false
    }

    /// `true` when daylight saving time is in effect.
    pub fn is_in_dst(&self) -> bool {
        // STUB
        false
    }

    /// `true` when the value was created from a local time that does not
    /// exist (a DST gap) and was moved forward.
    pub fn was_hole(&self) -> bool {
        self.was_hole
    }

    /// Luxon `getPossibleOffsets`: the one or two instants that share this
    /// local time (two inside a DST overlap), earlier first.
    pub fn get_possible_offsets(&self) -> Vec<DateTime> {
        // STUB
        vec![self.clone()]
    }

    /// `true` in a leap year.
    pub fn is_in_leap_year(&self) -> bool {
        // STUB
        false
    }

    /// Days in this value's month, 28–31.
    pub fn days_in_month(&self) -> u8 {
        // STUB
        0
    }

    /// Days in this value's year, 365 or 366.
    pub fn days_in_year(&self) -> u16 {
        // STUB
        0
    }

    /// Weeks in this value's ISO week year, 52 or 53.
    pub fn weeks_in_week_year(&self) -> u8 {
        // STUB
        0
    }

    /// Weeks in this value's locale week year.
    pub fn weeks_in_local_week_year(&self) -> u8 {
        // STUB
        0
    }

    /// The locale, numbering system and calendar that formatting uses.
    pub fn resolved_locale_options(&self) -> ResolvedLocaleOptions {
        // STUB
        ResolvedLocaleOptions {
            locale: self.loc.locale.tag().to_string(),
            numbering_system: NumberingSystem::Latn,
            output_calendar: Calendar::Gregory,
        }
    }

    /// Epoch milliseconds.
    pub fn to_millis(&self) -> i64 {
        self.ts
    }

    /// Epoch seconds, with the milliseconds as a fraction.
    pub fn to_seconds(&self) -> f64 {
        // STUB
        0.0
    }

    /// Epoch seconds, rounded down.
    pub fn to_unix_integer(&self) -> i64 {
        // STUB
        0
    }

    /// Luxon `toObject`: year, month, day, hour, minute, second and
    /// millisecond.
    pub fn to_object(&self) -> DateObject {
        // STUB
        DateObject::new()
    }

    /// Luxon `toJSDate`, for `std::time::SystemTime`. Fails when the
    /// platform's `SystemTime` cannot represent the instant.
    pub fn to_system_time(&self) -> Result<SystemTime> {
        crate::util::stub()
    }
}
