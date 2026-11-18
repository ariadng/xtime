// OWNER: WP6
//! `Interval::to_locale_string`.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::Interval;
use crate::options::FormatOptions;

impl Interval {
    /// Luxon `toLocaleString`: both endpoints formatted in the start's
    /// locale and joined with the locale's range separator.
    pub fn to_locale_string(&self, fmt: FormatOptions) -> String {
        // STUB
        String::new()
    }
}
