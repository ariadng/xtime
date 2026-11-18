// OWNER: WP6
//! ISO 8601 intervals: `from_iso`, `to_iso*`, `to_format`, and the std
//! text traits.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::Interval;
use crate::error::{Error, Result};
use crate::options::{DateTimeOptions, IsoOptions};
use std::fmt;
use std::str::FromStr;

impl Interval {
    /// Luxon `Interval.fromISO`: `start/end`, `start/duration` or
    /// `duration/end`.
    pub fn from_iso(text: &str) -> Result<Interval> {
        Interval::from_iso_with(text, &DateTimeOptions::default())
    }

    /// [`Interval::from_iso`] with options.
    pub fn from_iso_with(text: &str, o: &DateTimeOptions) -> Result<Interval> {
        crate::util::stub()
    }

    /// Luxon `toISO()`: `<start ISO>/<end ISO>`.
    pub fn to_iso(&self) -> String {
        // STUB
        String::new()
    }

    /// [`Interval::to_iso`] with options.
    pub fn to_iso_with(&self, o: &IsoOptions) -> Result<String> {
        crate::util::stub()
    }

    /// Luxon `toISODate()`: `<start date>/<end date>`.
    pub fn to_iso_date(&self) -> String {
        // STUB
        String::new()
    }

    /// Luxon `toISOTime()`: `<start time>/<end time>`.
    pub fn to_iso_time(&self) -> String {
        // STUB
        String::new()
    }

    /// [`Interval::to_iso_time`] with options.
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Result<String> {
        crate::util::stub()
    }

    /// Luxon `toFormat(fmt)`: both endpoints formatted with a token string
    /// and joined with `" – "`.
    pub fn to_format(&self, fmt: &str) -> String {
        self.to_format_with(fmt, " \u{2013} ")
    }

    /// [`Interval::to_format`] with another separator.
    pub fn to_format_with(&self, fmt: &str, separator: &str) -> String {
        // STUB
        String::new()
    }
}

impl fmt::Debug for Interval {
    /// Luxon's inspect text: `Interval { start: <ISO>, end: <ISO> }`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Interval {{ start: {}, end: {} }}",
            self.start().to_iso(),
            self.end().to_iso()
        )
    }
}

impl fmt::Display for Interval {
    /// Luxon's `toString`: `[<start ISO> – <end ISO>)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{} \u{2013} {})",
            self.start().to_iso(),
            self.end().to_iso()
        )
    }
}

impl FromStr for Interval {
    type Err = Error;

    /// [`Interval::from_iso`].
    fn from_str(s: &str) -> Result<Interval> {
        Interval::from_iso(s)
    }
}
