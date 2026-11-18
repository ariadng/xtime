// OWNER: WP4
//! ISO 8601, RFC 2822, HTTP and SQL output, `Display` and `Debug`
//! (R§5.12, R§5.7 to R§5.9).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::datetime::DateTime;
use crate::error::Result;
use crate::options::{IsoOptions, SqlOptions};
use crate::zone::Zone as _;
use std::fmt;

impl DateTime {
    /// Luxon `toISO()`: `2017-05-15T09:10:23.000-04:00`.
    pub fn to_iso(&self) -> String {
        // STUB
        String::new()
    }

    /// [`DateTime::to_iso`] with options. Fails only when the precision is
    /// not one of year … millisecond.
    pub fn to_iso_with(&self, o: &IsoOptions) -> Result<String> {
        crate::util::stub()
    }

    /// Luxon `toISODate()`: `2017-05-15`.
    pub fn to_iso_date(&self) -> String {
        // STUB
        String::new()
    }

    /// [`DateTime::to_iso_date`] with options (format, precision).
    pub fn to_iso_date_with(&self, o: &IsoOptions) -> Result<String> {
        crate::util::stub()
    }

    /// Luxon `toISOWeekDate()`: `2017-W20-1`.
    pub fn to_iso_week_date(&self) -> String {
        // STUB
        String::new()
    }

    /// Luxon `toISOTime()`: `09:10:23.000-04:00`.
    pub fn to_iso_time(&self) -> String {
        // STUB
        String::new()
    }

    /// [`DateTime::to_iso_time`] with options.
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Result<String> {
        crate::util::stub()
    }

    /// Luxon `toRFC2822()`: `Mon, 15 May 2017 09:10:23 -0400`.
    pub fn to_rfc2822(&self) -> String {
        // STUB
        String::new()
    }

    /// Luxon `toHTTP()`: `Mon, 15 May 2017 13:10:23 GMT` (always in UTC).
    pub fn to_http(&self) -> String {
        // STUB
        String::new()
    }

    /// Luxon `toSQLDate()`: `2017-05-15`.
    pub fn to_sql_date(&self) -> String {
        // STUB
        String::new()
    }

    /// Luxon `toSQLTime()`: `09:10:23.000 -04:00`.
    pub fn to_sql_time(&self) -> String {
        self.to_sql_time_with(SqlOptions::default())
    }

    /// [`DateTime::to_sql_time`] with options.
    pub fn to_sql_time_with(&self, o: SqlOptions) -> String {
        // STUB
        String::new()
    }

    /// Luxon `toSQL()`: `2017-05-15 09:10:23.000 -04:00`.
    pub fn to_sql(&self) -> String {
        self.to_sql_with(SqlOptions::default())
    }

    /// [`DateTime::to_sql`] with options.
    pub fn to_sql_with(&self, o: SqlOptions) -> String {
        // STUB
        String::new()
    }

    /// Luxon `toJSON()`: the ISO text.
    pub fn to_json(&self) -> String {
        self.to_iso()
    }
}

impl fmt::Display for DateTime {
    /// [`DateTime::to_iso`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso())
    }
}

impl fmt::Debug for DateTime {
    /// Luxon's inspect text:
    /// `DateTime { ts: 2017-05-15T09:10:23.000-04:00, zone: America/New_York, locale: en-US }`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "DateTime {{ ts: {}, zone: {}, locale: {} }}",
            self.to_iso(),
            self.zone().name(),
            self.locale()
        )
    }
}
