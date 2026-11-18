// OWNER: WP5
//! RFC 2822 date grammar (R§5.7): comments, obsolete zones, two-digit years.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::datetime::create::ParsedFields;

/// Parses an RFC 2822 date. `None` when it does not match.
pub(crate) fn parse_rfc2822(text: &str) -> Option<ParsedFields> {
    // STUB
    None
}
