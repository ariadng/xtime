// OWNER: WP1
//! TZif (RFC 8536/9636) parser, versions 1 to 4.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::iana::TzInfo;
use crate::error::TzDataError;

/// Parses and fully validates a TZif file.
pub(crate) fn parse_tzif(bytes: &[u8]) -> Result<TzInfo, TzDataError> {
    // STUB
    Err(TzDataError::Malformed("not implemented"))
}
