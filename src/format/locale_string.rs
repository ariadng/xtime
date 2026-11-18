// OWNER: WP4
//! `to_locale_string`, `to_locale_parts` and the skeleton best-fit
//! (R§5.13).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::datetime::DateTime;
use crate::error::Result;
use crate::locale::LocaleConfig;
use crate::options::{FormatOptions, FormatOverrides, FormatPart};

/// The typed parts of `dt` formatted with an option bag in a locale.
pub(crate) fn format_parts(
    dt: &DateTime,
    fmt: &FormatOptions,
    loc: &LocaleConfig,
) -> Vec<FormatPart> {
    // STUB
    Vec::new()
}

impl DateTime {
    /// Luxon `toLocaleString`: formats with a preset or any option bag in
    /// the value's locale, for example
    /// `dt.to_locale_string(FormatOptions::DATE_FULL)`.
    pub fn to_locale_string(&self, fmt: FormatOptions) -> String {
        // STUB
        String::new()
    }

    /// [`DateTime::to_locale_string`] with a locale, numbering system or
    /// output calendar for this call only.
    pub fn to_locale_string_with(&self, fmt: FormatOptions, o: &FormatOverrides) -> Result<String> {
        crate::util::stub()
    }

    /// Luxon `toLocaleParts`: like [`DateTime::to_locale_string`], split
    /// into typed parts.
    pub fn to_locale_parts(&self, fmt: FormatOptions) -> Vec<FormatPart> {
        // STUB
        Vec::new()
    }
}
