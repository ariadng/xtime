// OWNER: WP7
//! Week data (first day, minimal days, weekend) per region.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::WeekSettings;

/// Week settings of a region (an ISO 3166 alpha-2 code or UN M.49 number,
/// upper case). `None` and unknown regions give the ISO settings.
pub(crate) fn week_settings_for_region(region: Option<&str>) -> WeekSettings {
    // STUB: only the United States is known until WP7 adds the region table.
    match region {
        Some("US") => WeekSettings::US,
        _ => WeekSettings::ISO,
    }
}
