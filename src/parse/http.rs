// OWNER: WP5
//! The three HTTP date forms (R§5.8): RFC 1123, RFC 850 and asctime.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::datetime::create::ParsedFields;

/// Parses an HTTP date (always UTC). `None` when it does not match.
pub(crate) fn parse_http(text: &str) -> Option<ParsedFields> {
    // STUB
    None
}
