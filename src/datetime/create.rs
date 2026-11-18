// OWNER: WP2
//! Creation: `now`, `local`, `utc`, `from_millis`, `from_seconds`,
//! `from_object` and the shared `from_fields` engine (R§3.4).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::DateTime;
use crate::error::Result;
use crate::options::{DateTimeOptions, LocaleOptions};
use crate::settings::Ctx;
use crate::unit::DateObject;
use crate::zone::TimeZone;
use std::time::SystemTime;

/// What a parser hands to the creation engine (Luxon `parseDataToDateTime`
/// plus `fromObject`).
#[derive(Debug, Clone)]
pub(crate) struct ParsedFields {
    /// The parsed fields.
    pub fields: DateObject,
    /// A zone found in the text.
    pub zone: Option<TimeZone>,
    /// The offset guess in seconds (Luxon `specificOffset`).
    pub specific_offset: Option<i32>,
}

/// Everything `from_fields` needs besides the fields.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CreateParams<'a> {
    /// The settings snapshot of the call.
    pub ctx: &'a Ctx,
    /// The caller's options.
    pub opts: &'a DateTimeOptions,
    /// Replaces "now" for defaulted fields (`Interval::from_iso` passes the
    /// start instant).
    pub override_now: Option<i64>,
    /// `"ISO 8601"`, `"RFC 2822"`, `"HTTP"`, `"SQL"` or `"format <fmt>"`,
    /// for error messages.
    pub format_name: &'a str,
    /// The original text, for error messages.
    pub input: &'a str,
}

/// Luxon `fromObject` with all of R§3.4; used by `from_object` and by every
/// parser.
pub(crate) fn from_fields(p: &ParsedFields, cp: &CreateParams<'_>) -> Result<DateTime> {
    crate::util::stub()
}

fn ymd_hms(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> DateObject {
    DateObject::ymd(i64::from(y), i64::from(mo), i64::from(d))
        .hms(i64::from(h), i64::from(mi), i64::from(s))
        .millisecond(i64::from(ms))
}

impl DateTime {
    /// Luxon `DateTime.now()`: the current instant in the default zone.
    pub fn now() -> DateTime {
        // STUB
        DateTime::placeholder()
    }

    /// The current instant in UTC (extension).
    pub fn utc_now() -> DateTime {
        // STUB
        DateTime::placeholder()
    }

    /// Luxon `DateTime.local(...)`: a local time in the default zone.
    #[allow(clippy::too_many_arguments)]
    pub fn local(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> Result<DateTime> {
        DateTime::local_with(ymd_hms(y, mo, d, h, mi, s, ms), &DateTimeOptions::default())
    }

    /// Midnight of a calendar date in the default zone (extension).
    pub fn local_ymd(y: i32, mo: u8, d: u8) -> Result<DateTime> {
        DateTime::local(y, mo, d, 0, 0, 0, 0)
    }

    /// Luxon `DateTime.local(..., opts)`: missing lower units take their
    /// minimum; missing leading units are an error.
    pub fn local_with(fields: DateObject, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.utc(...)`: a time in UTC.
    #[allow(clippy::too_many_arguments)]
    pub fn utc(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> Result<DateTime> {
        DateTime::utc_with(ymd_hms(y, mo, d, h, mi, s, ms), &LocaleOptions::default())
    }

    /// Midnight UTC of a calendar date (extension).
    pub fn utc_ymd(y: i32, mo: u8, d: u8) -> Result<DateTime> {
        DateTime::utc(y, mo, d, 0, 0, 0, 0)
    }

    /// Luxon `DateTime.utc(..., opts)`.
    pub fn utc_with(fields: DateObject, opts: &LocaleOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromMillis`: an instant from epoch milliseconds, in
    /// the default zone. Outside ±8.64e15 gives `TimestampOutOfRange`.
    pub fn from_millis(ms: i64) -> Result<DateTime> {
        DateTime::from_millis_with(ms, &DateTimeOptions::default())
    }

    /// [`DateTime::from_millis`] with options.
    pub fn from_millis_with(ms: i64, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromSeconds`: an instant from epoch seconds
    /// (fractions are truncated to milliseconds).
    pub fn from_seconds(s: f64) -> Result<DateTime> {
        DateTime::from_seconds_with(s, &DateTimeOptions::default())
    }

    /// [`DateTime::from_seconds`] with options.
    pub fn from_seconds_with(s: f64, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromJSDate`, for `std::time::SystemTime`.
    pub fn from_system_time(t: SystemTime) -> Result<DateTime> {
        DateTime::from_system_time_with(t, &DateTimeOptions::default())
    }

    /// [`DateTime::from_system_time`] with options.
    pub fn from_system_time_with(t: SystemTime, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromObject`: calendar, ordinal, ISO week or locale
    /// week fields; missing leading fields default from "now", missing
    /// trailing fields to their minimum.
    pub fn from_object(obj: DateObject) -> Result<DateTime> {
        DateTime::from_object_with(obj, &DateTimeOptions::default())
    }

    /// [`DateTime::from_object`] with options.
    pub fn from_object_with(obj: DateObject, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.resetCache`: empties the zone cache.
    pub fn reset_cache() {
        crate::settings::Settings::reset_caches();
    }
}
