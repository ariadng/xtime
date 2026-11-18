// OWNER: WP3
//! Unit conversion: `shift_to`, `normalize`, `rescale`, `as_unit`,
//! `to_millis` (R§4.3 to R§4.5).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::Duration;
use crate::unit::{Unit, UnitSet};

/// `to_millis` of raw values with the casual matrix (used by
/// `DateTime::plus` for the time part).
pub(crate) fn casual_millis(values: &[Option<f64>; 9]) -> f64 {
    // STUB
    0.0
}

impl Duration {
    /// Luxon `Duration#as`: the whole duration expressed in one unit.
    pub fn as_unit(&self, unit: Unit) -> f64 {
        // STUB
        0.0
    }

    /// Luxon `Duration#shiftTo`: the same duration expressed in exactly the
    /// given units.
    pub fn shift_to(&self, units: impl Into<UnitSet>) -> Duration {
        // STUB
        self.clone()
    }

    /// Luxon `Duration#shiftToAll`: shifted to every unit except quarters.
    pub fn shift_to_all(&self) -> Duration {
        // STUB
        self.clone()
    }

    /// Luxon `Duration#normalize`: the same units with values carried
    /// (`{hours: 2, minutes: 90}` becomes `{hours: 3, minutes: 30}`).
    pub fn normalize(&self) -> Duration {
        // STUB
        self.clone()
    }

    /// Luxon `Duration#rescale`: zero units removed, then shifted to the
    /// largest fitting units.
    pub fn rescale(&self) -> Duration {
        // STUB
        self.clone()
    }

    /// Luxon `Duration#removeZeros`: a copy without the units that are zero.
    pub fn remove_zeros(&self) -> Duration {
        // STUB
        self.clone()
    }

    /// Luxon `Duration#toMillis`: the total in milliseconds under the
    /// duration's conversion matrix.
    pub fn to_millis(&self) -> f64 {
        // STUB
        0.0
    }
}
