// OWNER: WP5
//! ISO 8601 date and time grammar (R§5.5), including the abbreviated end
//! forms of ISO intervals (used by WP6).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::datetime::create::ParsedFields;

/// Parses an ISO 8601 date, time or date-time. `None` when it does not match.
pub(crate) fn parse_iso_date_time(text: &str) -> Option<ParsedFields> {
    // STUB
    None
}

/// Parses the end of an ISO interval (R§5.11): the abbreviated forms first,
/// then a full date-time.
pub(crate) fn parse_iso_interval_end(text: &str) -> Option<ParsedFields> {
    // STUB
    None
}
