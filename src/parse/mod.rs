// OWNER: WP5
//! Parsing: ISO 8601, RFC 2822, HTTP, SQL and token formats.
//!
//! Every parser is a hand-written byte-cursor matcher (no regex, no
//! recursion) that checks the input length cap first. Parsers produce
//! `datetime::create::ParsedFields`; [`parse_data_to_date_time`] turns
//! those into a `DateTime`.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

pub(crate) mod datetime;
pub(crate) mod http;
pub(crate) mod iso;
pub(crate) mod rfc2822;
pub(crate) mod sql;
pub(crate) mod tokens;

use crate::datetime::DateTime;
use crate::datetime::create::{CreateParams, ParsedFields};
use crate::error::Result;

/// Luxon `parseDataToDateTime` (R§5.6): builds the `DateTime` from parsed
/// fields, applying the zone rules of the string parsers. `None` gives
/// `Unparsable` with the input and format name of `cp`.
pub(crate) fn parse_data_to_date_time(
    parsed: Option<ParsedFields>,
    cp: &CreateParams<'_>,
) -> Result<DateTime> {
    crate::util::stub()
}
