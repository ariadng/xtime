// OWNER: WP4
//! `to_relative` and `to_relative_calendar` (R§3.11).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::datetime::DateTime;
use crate::error::Result;
use crate::options::RelativeOptions;

impl DateTime {
    /// Luxon `toRelative()`: `in 2 days`, `3 hours ago`. Fails only within
    /// one unit of the range limits.
    pub fn to_relative(&self) -> Result<String> {
        self.to_relative_with(&RelativeOptions::default())
    }

    /// [`DateTime::to_relative`] with options.
    pub fn to_relative_with(&self, o: &RelativeOptions) -> Result<String> {
        crate::util::stub()
    }

    /// Luxon `toRelativeCalendar()`: `tomorrow`, `last month`.
    pub fn to_relative_calendar(&self) -> Result<String> {
        self.to_relative_calendar_with(&RelativeOptions::default())
    }

    /// [`DateTime::to_relative_calendar`] with options.
    pub fn to_relative_calendar_with(&self, o: &RelativeOptions) -> Result<String> {
        crate::util::stub()
    }
}
