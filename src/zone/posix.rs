// OWNER: WP1
//! POSIX TZ string parser and evaluator (`EST5EDT,M3.2.0,M11.1.0`).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::iana::OffsetInfo;
use crate::error::TzDataError;

/// A parsed POSIX TZ rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PosixTz {
    // Placeholder field; WP1 defines the real representation.
    _placeholder: (),
}

/// Parses a POSIX TZ string.
pub(crate) fn parse_posix_tz(s: &[u8]) -> Result<PosixTz, TzDataError> {
    // STUB
    Err(TzDataError::Malformed("not implemented"))
}

impl PosixTz {
    /// The offset in effect at an instant under this rule.
    pub(crate) fn offset_at(&self, unix_secs: i64) -> OffsetInfo<'_> {
        // STUB: UTC.
        OffsetInfo {
            utoff: 0,
            is_dst: false,
            abbr: "UTC",
        }
    }
}
