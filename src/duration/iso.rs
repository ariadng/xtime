// OWNER: WP3
//! ISO 8601 text for durations: `to_iso`, `to_iso_time`, `from_iso`,
//! `from_iso_time` (R§4.7, R§4.8, R§5.10).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::{Duration, DurationOptions};
use crate::error::{Error, Result};
use crate::options::IsoOptions;
use std::fmt;
use std::str::FromStr;

impl Duration {
    /// Luxon `Duration.fromISO`: parses `P1Y2M3DT4H5M6.5S` and its variants.
    pub fn from_iso(text: &str) -> Result<Duration> {
        Duration::from_iso_with(text, &DurationOptions::default())
    }

    /// [`Duration::from_iso`] with options.
    pub fn from_iso_with(text: &str, o: &DurationOptions) -> Result<Duration> {
        crate::util::stub()
    }

    /// Luxon `Duration.fromISOTime`: parses a time of day such as
    /// `11:22:33.444` as a duration.
    pub fn from_iso_time(text: &str) -> Result<Duration> {
        Duration::from_iso_time_with(text, &DurationOptions::default())
    }

    /// [`Duration::from_iso_time`] with options.
    pub fn from_iso_time_with(text: &str, o: &DurationOptions) -> Result<Duration> {
        crate::util::stub()
    }

    /// Luxon `Duration#toISO`: `P3YT45S`. Never uses exponent notation.
    pub fn to_iso(&self) -> String {
        // STUB
        String::new()
    }

    /// Luxon `Duration#toISOTime`: the duration as a time of day
    /// (`11:22:33.444`); `None` when it is negative or 24 hours or more.
    pub fn to_iso_time(&self) -> Option<String> {
        self.to_iso_time_with(&IsoOptions::default())
    }

    /// [`Duration::to_iso_time`] with options (format, suppression, prefix).
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Option<String> {
        // STUB
        None
    }

    /// Luxon `Duration#toJSON`: the ISO text.
    pub fn to_json(&self) -> String {
        self.to_iso()
    }
}

impl fmt::Display for Duration {
    /// [`Duration::to_iso`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso())
    }
}

impl FromStr for Duration {
    type Err = Error;

    /// [`Duration::from_iso`].
    fn from_str(s: &str) -> Result<Duration> {
        Duration::from_iso(s)
    }
}
