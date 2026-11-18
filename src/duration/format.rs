// OWNER: WP3
//! Token formatting of durations: `to_format` (R§4.9).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::Duration;

/// Options of [`Duration::to_format_with`].
///
/// ```
/// let o = xtime::DurationFormatOptions::default();
/// assert!(o.floor);
/// assert_eq!(o.sign_mode, xtime::SignMode::Negative);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurationFormatOptions {
    /// Floor every value before printing. Luxon's default is `true`.
    pub floor: bool,
    /// Where minus (and plus) signs are shown.
    pub sign_mode: SignMode,
}

impl Default for DurationFormatOptions {
    fn default() -> Self {
        DurationFormatOptions {
            floor: true,
            sign_mode: SignMode::Negative,
        }
    }
}

/// Sign display of [`Duration::to_format_with`] (Luxon `signMode`).
///
/// ```
/// assert_eq!(xtime::SignMode::default(), xtime::SignMode::Negative);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SignMode {
    /// A minus sign on every negative unit. The default.
    #[default]
    Negative,
    /// A plus or minus sign on every unit.
    All,
    /// For a negative duration, a minus sign on the largest unit only.
    NegativeLargestOnly,
}

impl Duration {
    /// Luxon `Duration#toFormat`: tokens `S s m h d w M y`, repeated for
    /// padding; quotes for literal text.
    pub fn to_format(&self, fmt: &str) -> String {
        self.to_format_with(fmt, DurationFormatOptions::default())
    }

    /// [`Duration::to_format`] with options.
    pub fn to_format_with(&self, fmt: &str, o: DurationFormatOptions) -> String {
        // STUB
        String::new()
    }
}
