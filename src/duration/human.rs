// OWNER: WP3
//! Human-readable durations: `to_human` (R§4.10).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::Duration;

/// Width of a list (`Intl.ListFormat` style).
///
/// ```
/// assert_eq!(xtime::ListStyle::default(), xtime::ListStyle::Narrow);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListStyle {
    /// `1 day, 2 hours, and 3 minutes`
    Long,
    /// `1 day, 2 hours, & 3 minutes`
    Short,
    /// `1 day, 2 hours, 3 minutes`. Luxon's default.
    #[default]
    Narrow,
}

/// Width of unit names (`Intl.NumberFormat` `unitDisplay`).
///
/// ```
/// assert_eq!(xtime::UnitDisplay::default(), xtime::UnitDisplay::Long);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitDisplay {
    /// `2 hours`. Luxon's default.
    #[default]
    Long,
    /// `2 hr`
    Short,
    /// `2h`
    Narrow,
}

/// Options of [`Duration::to_human_with`].
///
/// ```
/// use xtime::{HumanOptions, ListStyle, UnitDisplay};
/// let _ = HumanOptions::new().list_style(ListStyle::Long).unit_display(UnitDisplay::Short).show_zeros(false);
/// ```
#[derive(Debug, Clone)]
pub struct HumanOptions {
    pub(crate) list_style: ListStyle,
    pub(crate) unit_display: UnitDisplay,
    pub(crate) show_zeros: bool,
    pub(crate) maximum_fraction_digits: Option<u8>,
}

impl Default for HumanOptions {
    /// Luxon's defaults: narrow list, long units, zero units shown.
    fn default() -> Self {
        HumanOptions {
            list_style: ListStyle::Narrow,
            unit_display: UnitDisplay::Long,
            show_zeros: true,
            maximum_fraction_digits: None,
        }
    }
}

impl HumanOptions {
    /// Luxon's defaults.
    ///
    /// ```
    /// let _ = xtime::HumanOptions::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// How the units are joined.
    ///
    /// ```
    /// let _ = xtime::HumanOptions::new().list_style(xtime::ListStyle::Long);
    /// ```
    #[must_use]
    pub fn list_style(mut self, style: ListStyle) -> Self {
        self.list_style = style;
        self
    }

    /// How unit names are written.
    ///
    /// ```
    /// let _ = xtime::HumanOptions::new().unit_display(xtime::UnitDisplay::Narrow);
    /// ```
    #[must_use]
    pub fn unit_display(mut self, display: UnitDisplay) -> Self {
        self.unit_display = display;
        self
    }

    /// Whether units that are zero are printed (default `true`).
    ///
    /// ```
    /// let _ = xtime::HumanOptions::new().show_zeros(false);
    /// ```
    #[must_use]
    pub fn show_zeros(mut self, on: bool) -> Self {
        self.show_zeros = on;
        self
    }

    /// The largest number of fraction digits printed (default 3).
    ///
    /// ```
    /// let _ = xtime::HumanOptions::new().maximum_fraction_digits(0);
    /// ```
    #[must_use]
    pub fn maximum_fraction_digits(mut self, digits: u8) -> Self {
        self.maximum_fraction_digits = Some(digits);
        self
    }
}

impl Duration {
    /// Luxon `Duration#toHuman`: `1 day, 5 hours, 6 minutes`.
    pub fn to_human(&self) -> String {
        self.to_human_with(&HumanOptions::default())
    }

    /// [`Duration::to_human`] with options.
    pub fn to_human_with(&self, o: &HumanOptions) -> String {
        // STUB
        String::new()
    }
}
