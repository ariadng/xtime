// OWNER: WP2
//! `set`, `plus`, `minus`, `start_of`, `end_of`, zone changes and
//! `reconfigure` (R§3.5 to R§3.7, R§3.13).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::DateTime;
use crate::duration::IntoDuration;
use crate::error::Result;
use crate::options::{LocaleOptions, StartOfOptions};
use crate::unit::{DateObject, Unit};
use crate::zone::{TimeZone, ToZone};

impl DateTime {
    /// Luxon `toUTC()`: the same instant in UTC.
    pub fn to_utc(&self) -> DateTime {
        // STUB
        self.clone()
    }

    /// Luxon `toUTC(offset)`: the same instant in a fixed-offset zone.
    pub fn to_utc_offset(&self, offset_minutes: i32) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `toUTC(offset, {keepLocalTime: true})`: the same wall-clock
    /// time in a fixed-offset zone.
    pub fn to_utc_keep_local(&self, offset_minutes: i32) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `toLocal()`: the same instant in the default zone.
    pub fn to_local(&self) -> DateTime {
        // STUB
        self.clone()
    }

    /// The same instant in another zone (extension; the infallible form of
    /// [`DateTime::set_zone`] for an already resolved zone).
    pub fn to_zone(&self, zone: &TimeZone) -> DateTime {
        // STUB
        self.clone()
    }

    /// Luxon `setZone(zone)`: the same instant in another zone.
    pub fn set_zone(&self, zone: impl ToZone) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `setZone(zone, {keepLocalTime: true})`: the same wall-clock
    /// time in another zone.
    pub fn set_zone_keep_local(&self, zone: impl ToZone) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `reconfigure`: a copy with another locale, numbering system,
    /// output calendar or week settings.
    pub fn reconfigure(&self, opts: &LocaleOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `setLocale`: a copy with another locale.
    pub fn set_locale(&self, tag: &str) -> DateTime {
        // STUB
        self.clone()
    }

    /// Luxon `set`: replaces fields without validating them; out-of-range
    /// values roll over, and the day is clamped to the month when it is not
    /// given. See [`DateTime::set_checked`] for the validating form.
    pub fn set(&self, values: DateObject) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Like [`DateTime::set`], but validates ranges the way
    /// [`DateTime::from_object`] does (extension).
    pub fn set_checked(&self, values: DateObject) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `plus`: calendar units first (with month-end clamp), then
    /// exact time units.
    pub fn plus(&self, d: impl IntoDuration) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `minus`.
    pub fn minus(&self, d: impl IntoDuration) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `startOf`: the first instant of the enclosing unit.
    pub fn start_of(&self, unit: Unit) -> Result<DateTime> {
        self.start_of_with(unit, StartOfOptions::default())
    }

    /// [`DateTime::start_of`] with options (locale weeks).
    pub fn start_of_with(&self, unit: Unit, opts: StartOfOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `endOf`: the last millisecond of the enclosing unit.
    pub fn end_of(&self, unit: Unit) -> Result<DateTime> {
        self.end_of_with(unit, StartOfOptions::default())
    }

    /// [`DateTime::end_of`] with options (locale weeks).
    pub fn end_of_with(&self, unit: Unit, opts: StartOfOptions) -> Result<DateTime> {
        crate::util::stub()
    }
}
