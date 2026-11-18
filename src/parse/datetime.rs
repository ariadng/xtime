// OWNER: WP5
//! The `DateTime` parsing entry points and `FromStr`.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::tokens::{Explain, TokenParser};
use crate::datetime::DateTime;
use crate::error::{Error, Result};
use crate::options::DateTimeOptions;
use crate::unit::DateObject;
use std::str::FromStr;

impl DateTime {
    /// Luxon `DateTime.fromISO`: parses ISO 8601 text.
    pub fn from_iso(text: &str) -> Result<DateTime> {
        DateTime::from_iso_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_iso`] with options.
    pub fn from_iso_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromRFC2822`.
    pub fn from_rfc2822(text: &str) -> Result<DateTime> {
        DateTime::from_rfc2822_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_rfc2822`] with options.
    pub fn from_rfc2822_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromHTTP`: parses the three HTTP date forms.
    pub fn from_http(text: &str) -> Result<DateTime> {
        DateTime::from_http_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_http`] with options.
    pub fn from_http_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromSQL`.
    pub fn from_sql(text: &str) -> Result<DateTime> {
        DateTime::from_sql_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_sql`] with options.
    pub fn from_sql_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromFormat`: parses text with a token format such as
    /// `"yyyy-MM-dd HH:mm"`.
    pub fn from_format(text: &str, fmt: &str) -> Result<DateTime> {
        DateTime::from_format_with(text, fmt, &DateTimeOptions::default())
    }

    /// [`DateTime::from_format`] with options.
    pub fn from_format_with(text: &str, fmt: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        crate::util::stub()
    }

    /// Luxon `DateTime.fromFormatExplain`: everything the parser worked
    /// out, for debugging a format. Never fails; a failure is reported in
    /// [`Explain::error`].
    pub fn from_format_explain(text: &str, fmt: &str, opts: &DateTimeOptions) -> Explain {
        // STUB
        Explain {
            input: String::new(),
            tokens: Vec::new(),
            pattern: String::new(),
            raw_matches: None,
            matches: Vec::new(),
            result: DateObject::new(),
            zone: None,
            specific_offset: None,
            error: Some(Error::InvalidArgument("not implemented".into())),
        }
    }

    /// Luxon `DateTime.fromFormatParser`: parses text with a reusable
    /// compiled format.
    pub fn from_format_parser(
        text: &str,
        parser: &TokenParser,
        opts: &DateTimeOptions,
    ) -> Result<DateTime> {
        crate::util::stub()
    }
}

impl FromStr for DateTime {
    type Err = Error;

    /// [`DateTime::from_iso`].
    fn from_str(s: &str) -> Result<DateTime> {
        DateTime::from_iso(s)
    }
}
