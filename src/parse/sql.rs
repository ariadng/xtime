// OWNER: WP5
//! SQL date, time and date-time grammar (R§5.9).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::datetime::create::ParsedFields;

/// Parses an SQL date, time or date-time. `None` when it does not match.
pub(crate) fn parse_sql(text: &str) -> Option<ParsedFields> {
    // STUB
    None
}
