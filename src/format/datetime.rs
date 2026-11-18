// OWNER: WP4
//! `DateTime::to_format` and the token table (R§5.2).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::tokens::FormatToken;
use crate::datetime::DateTime;
use crate::error::Result;
use crate::locale::LocaleConfig;
use crate::options::FormatOverrides;

/// Formats `dt` with already tokenized input under a locale configuration.
/// `allow_z` enables the `Z`-family and zone-name tokens.
pub(crate) fn format_with_tokens(
    dt: &DateTime,
    tokens: &[FormatToken],
    loc: &LocaleConfig,
    allow_z: bool,
) -> String {
    // STUB
    String::new()
}

impl DateTime {
    /// Luxon `toFormat`: formats with a token string such as
    /// `"yyyy LLL dd"`. Uses `en-US` unless the value has an explicit
    /// locale.
    pub fn to_format(&self, fmt: &str) -> String {
        // STUB
        String::new()
    }

    /// [`DateTime::to_format`] with a locale, numbering system or output
    /// calendar for this call only.
    pub fn to_format_with(&self, fmt: &str, o: &FormatOverrides) -> Result<String> {
        crate::util::stub()
    }
}
