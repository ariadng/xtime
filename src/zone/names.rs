// OWNER: WP7
//! Offset names: tzdata abbreviations plus a curated English long-name table.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::OffsetNameFormat;
use super::iana::OffsetInfo;
use crate::locale::Locale;

/// The short or long name of an offset of an IANA zone.
pub(crate) fn offset_name(
    zone_name: &str,
    info: &OffsetInfo<'_>,
    format: OffsetNameFormat,
    locale: &Locale,
) -> String {
    // STUB: the tzdata abbreviation.
    info.abbr.to_string()
}
