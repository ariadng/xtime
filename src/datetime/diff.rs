// OWNER: WP2
//! `diff`, `diff_now`, `until`, `has_same`, `equals`, `min`, `max`
//! (R§3.8, R§3.9).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::DateTime;
use crate::duration::Duration;
use crate::error::Result;
use crate::interval::Interval;
use crate::options::{DiffOptions, StartOfOptions};
use crate::unit::{Unit, UnitSet};

impl DateTime {
    /// Luxon `DateTime.min`: the earliest of the values; `None` for an
    /// empty slice. Ties keep the first.
    pub fn min(dts: &[DateTime]) -> Option<&DateTime> {
        // STUB
        None
    }

    /// Luxon `DateTime.max`: the latest of the values; `None` for an empty
    /// slice. Ties keep the first.
    pub fn max(dts: &[DateTime]) -> Option<&DateTime> {
        // STUB
        None
    }

    /// Luxon `diff`: `self - other` expressed in the given units.
    pub fn diff(&self, other: &DateTime, units: impl Into<UnitSet>) -> Result<Duration> {
        self.diff_with(other, units, &DiffOptions::default())
    }

    /// Luxon `diff` with its default unit: `self - other` in milliseconds.
    /// Infallible.
    pub fn diff_millis(&self, other: &DateTime) -> Duration {
        // STUB
        Duration::from_millis(0)
    }

    /// [`DateTime::diff`] with options (conversion accuracy).
    pub fn diff_with(
        &self,
        other: &DateTime,
        units: impl Into<UnitSet>,
        o: &DiffOptions,
    ) -> Result<Duration> {
        crate::util::stub()
    }

    /// Luxon `diffNow`: `self - now` in the given units.
    pub fn diff_now(&self, units: impl Into<UnitSet>) -> Result<Duration> {
        crate::util::stub()
    }

    /// Luxon `until`: the interval from this value to `other`.
    pub fn until(&self, other: &DateTime) -> Result<Interval> {
        crate::util::stub()
    }

    /// Luxon `hasSame`: `true` when both values fall in the same unit of
    /// time (same day, same month, …), seen in this value's zone.
    pub fn has_same(&self, other: &DateTime, unit: Unit) -> bool {
        self.has_same_with(other, unit, StartOfOptions::default())
    }

    /// [`DateTime::has_same`] with options (locale weeks).
    pub fn has_same_with(&self, other: &DateTime, unit: Unit, o: StartOfOptions) -> bool {
        // STUB
        false
    }

    /// Luxon `equals`: same instant, same zone and same locale
    /// configuration (locale, numbering system, output calendar).
    pub fn equals(&self, other: &DateTime) -> bool {
        // STUB
        false
    }
}
