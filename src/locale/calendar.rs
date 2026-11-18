// OWNER: WP7
//! Year and era conversions for the non-Gregorian output calendars
//! (buddhist, roc).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::{Calendar, LocaleData};
use crate::options::TextWidth;

/// The year number of a Gregorian year in `cal`.
pub(crate) fn calendar_year(cal: Calendar, gregorian_year: i32) -> i32 {
    // STUB: the Gregorian year itself.
    gregorian_year
}

/// The era name of a Gregorian year in `cal`.
pub(crate) fn calendar_era_name(
    cal: Calendar,
    gregorian_year: i32,
    width: TextWidth,
    data: &LocaleData,
) -> String {
    // STUB: no era name.
    String::new()
}
