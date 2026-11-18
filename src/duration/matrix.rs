// OWNER: WP3
//! Conversion matrices between duration units (R§4.2).
//!
//! Phase 0 ships the casual and longterm tables and `ratio`, because the
//! `Duration` shell needs the constants. WP3 owns the file, should verify
//! the values against R§4.2, and implements `custom`.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::ConversionAccuracy;
use crate::error::Result;
use crate::unit::Unit;

/// How many of a smaller unit make one of a bigger unit.
///
/// ```
/// use xtime::{ConversionMatrix, Unit};
/// assert_eq!(ConversionMatrix::CASUAL.ratio(Unit::Year, Unit::Day), Some(365.0));
/// assert_eq!(ConversionMatrix::LONGTERM.ratio(Unit::Year, Unit::Day), Some(365.2425));
/// assert_eq!(ConversionMatrix::CASUAL.ratio(Unit::Day, Unit::Year), None);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ConversionMatrix {
    /// `ratios[bigger][smaller]`, indexed by `Unit::index()`. Entries on and
    /// below the diagonal are 0 and mean "not defined".
    ratios: [[f64; 9]; 9],
}

// Luxon's constants, written with the same operations in the same order so
// that the values are bit-identical.
const DAYS_IN_YEAR_ACCURATE: f64 = 146_097.0 / 400.0;
const DAYS_IN_MONTH_ACCURATE: f64 = 146_097.0 / 4800.0;

const LOW_ORDER: [[f64; 9]; 6] = [
    // weeks
    [
        0.0,
        0.0,
        0.0,
        0.0,
        7.0,
        7.0 * 24.0,
        7.0 * 24.0 * 60.0,
        7.0 * 24.0 * 60.0 * 60.0,
        7.0 * 24.0 * 60.0 * 60.0 * 1000.0,
    ],
    // days
    [
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        24.0,
        24.0 * 60.0,
        24.0 * 60.0 * 60.0,
        24.0 * 60.0 * 60.0 * 1000.0,
    ],
    // hours
    [
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        60.0,
        60.0 * 60.0,
        60.0 * 60.0 * 1000.0,
    ],
    // minutes
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 60.0, 60.0 * 1000.0],
    // seconds
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1000.0],
    // milliseconds
    [0.0; 9],
];

const fn with_low_order(years: [f64; 9], quarters: [f64; 9], months: [f64; 9]) -> [[f64; 9]; 9] {
    let [weeks, days, hours, minutes, seconds, milliseconds] = LOW_ORDER;
    [
        years,
        quarters,
        months,
        weeks,
        days,
        hours,
        minutes,
        seconds,
        milliseconds,
    ]
}

impl ConversionMatrix {
    /// Luxon's default table: 365-day years, 91-day quarters, 30-day months.
    pub const CASUAL: ConversionMatrix = ConversionMatrix {
        ratios: with_low_order(
            [
                0.0,
                4.0,
                12.0,
                52.0,
                365.0,
                365.0 * 24.0,
                365.0 * 24.0 * 60.0,
                365.0 * 24.0 * 60.0 * 60.0,
                365.0 * 24.0 * 60.0 * 60.0 * 1000.0,
            ],
            [
                0.0,
                0.0,
                3.0,
                13.0,
                91.0,
                91.0 * 24.0,
                91.0 * 24.0 * 60.0,
                91.0 * 24.0 * 60.0 * 60.0,
                91.0 * 24.0 * 60.0 * 60.0 * 1000.0,
            ],
            [
                0.0,
                0.0,
                0.0,
                4.0,
                30.0,
                30.0 * 24.0,
                30.0 * 24.0 * 60.0,
                30.0 * 24.0 * 60.0 * 60.0,
                30.0 * 24.0 * 60.0 * 60.0 * 1000.0,
            ],
        ),
    };

    /// Luxon's `conversionAccuracy: "longterm"` table: average Gregorian
    /// years (365.2425 days) and months (30.436875 days).
    pub const LONGTERM: ConversionMatrix = ConversionMatrix {
        ratios: with_low_order(
            [
                0.0,
                4.0,
                12.0,
                DAYS_IN_YEAR_ACCURATE / 7.0,
                DAYS_IN_YEAR_ACCURATE,
                DAYS_IN_YEAR_ACCURATE * 24.0,
                DAYS_IN_YEAR_ACCURATE * 24.0 * 60.0,
                DAYS_IN_YEAR_ACCURATE * 24.0 * 60.0 * 60.0,
                DAYS_IN_YEAR_ACCURATE * 24.0 * 60.0 * 60.0 * 1000.0,
            ],
            [
                0.0,
                0.0,
                3.0,
                DAYS_IN_YEAR_ACCURATE / 28.0,
                DAYS_IN_YEAR_ACCURATE / 4.0,
                (DAYS_IN_YEAR_ACCURATE * 24.0) / 4.0,
                (DAYS_IN_YEAR_ACCURATE * 24.0 * 60.0) / 4.0,
                (DAYS_IN_YEAR_ACCURATE * 24.0 * 60.0 * 60.0) / 4.0,
                (DAYS_IN_YEAR_ACCURATE * 24.0 * 60.0 * 60.0 * 1000.0) / 4.0,
            ],
            [
                0.0,
                0.0,
                0.0,
                DAYS_IN_MONTH_ACCURATE / 7.0,
                DAYS_IN_MONTH_ACCURATE,
                DAYS_IN_MONTH_ACCURATE * 24.0,
                DAYS_IN_MONTH_ACCURATE * 24.0 * 60.0,
                DAYS_IN_MONTH_ACCURATE * 24.0 * 60.0 * 60.0,
                DAYS_IN_MONTH_ACCURATE * 24.0 * 60.0 * 60.0 * 1000.0,
            ],
        ),
    };

    /// A custom table: starts from a base table and overrides the given
    /// `(bigger, smaller, ratio)` entries. Every ratio must be finite and
    /// positive, and `bigger` must be the larger unit.
    pub fn custom(
        base: ConversionAccuracy,
        overrides: &[(Unit, Unit, f64)],
    ) -> Result<ConversionMatrix> {
        crate::util::stub()
    }

    /// How many `smaller` make one `bigger`; `None` when `bigger` is not the
    /// larger unit.
    ///
    /// ```
    /// use xtime::{ConversionMatrix, Unit};
    /// assert_eq!(ConversionMatrix::CASUAL.ratio(Unit::Hour, Unit::Millisecond), Some(3_600_000.0));
    /// assert_eq!(ConversionMatrix::CASUAL.ratio(Unit::Hour, Unit::Hour), None);
    /// ```
    pub fn ratio(&self, bigger: Unit, smaller: Unit) -> Option<f64> {
        let value = self
            .ratios
            .get(bigger.index())?
            .get(smaller.index())
            .copied()?;
        if value > 0.0 { Some(value) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn casual_table() {
        // R§4.2
        let m = &ConversionMatrix::CASUAL;
        let rows: [(Unit, [f64; 8]); 3] = [
            (
                Unit::Year,
                [
                    4.0,
                    12.0,
                    52.0,
                    365.0,
                    8760.0,
                    525_600.0,
                    31_536_000.0,
                    31_536_000_000.0,
                ],
            ),
            (
                Unit::Quarter,
                [
                    0.0,
                    3.0,
                    13.0,
                    91.0,
                    2184.0,
                    131_040.0,
                    7_862_400.0,
                    7_862_400_000.0,
                ],
            ),
            (
                Unit::Month,
                [
                    0.0,
                    0.0,
                    4.0,
                    30.0,
                    720.0,
                    43_200.0,
                    2_592_000.0,
                    2_592_000_000.0,
                ],
            ),
        ];
        for (bigger, expected) in rows {
            for (smaller, want) in Unit::ALL.into_iter().skip(1).zip(expected) {
                let want = if want == 0.0 { None } else { Some(want) };
                assert_eq!(m.ratio(bigger, smaller), want, "{bigger:?} {smaller:?}");
            }
        }
        assert_eq!(m.ratio(Unit::Week, Unit::Day), Some(7.0));
        assert_eq!(m.ratio(Unit::Week, Unit::Millisecond), Some(604_800_000.0));
        assert_eq!(m.ratio(Unit::Day, Unit::Hour), Some(24.0));
        assert_eq!(m.ratio(Unit::Day, Unit::Millisecond), Some(86_400_000.0));
        assert_eq!(m.ratio(Unit::Hour, Unit::Second), Some(3600.0));
        assert_eq!(m.ratio(Unit::Minute, Unit::Second), Some(60.0));
        assert_eq!(m.ratio(Unit::Minute, Unit::Millisecond), Some(60_000.0));
        assert_eq!(m.ratio(Unit::Second, Unit::Millisecond), Some(1000.0));
        assert_eq!(m.ratio(Unit::Millisecond, Unit::Second), None);
        assert_eq!(m.ratio(Unit::Week, Unit::Month), None);
        assert_eq!(m.ratio(Unit::Year, Unit::Year), None);
    }

    #[test]
    fn longterm_table() {
        // R§4.2
        let m = &ConversionMatrix::LONGTERM;
        assert_eq!(m.ratio(Unit::Year, Unit::Week), Some(52.1775));
        assert_eq!(m.ratio(Unit::Year, Unit::Day), Some(365.2425));
        // The products are computed with Luxon's operations in Luxon's
        // order, so they carry the same binary rounding as in JavaScript.
        assert_eq!(
            m.ratio(Unit::Year, Unit::Millisecond),
            Some(365.2425 * 24.0 * 60.0 * 60.0 * 1000.0)
        );
        assert!((m.ratio(Unit::Year, Unit::Millisecond).unwrap() - 31_556_952_000.0).abs() < 1e-3);
        assert_eq!(m.ratio(Unit::Quarter, Unit::Week), Some(13.044375));
        assert_eq!(m.ratio(Unit::Quarter, Unit::Day), Some(91.310625));
        // 30.436875 / 7 in binary floating point, as in JavaScript.
        assert_eq!(m.ratio(Unit::Month, Unit::Week), Some(4.3481250000000005));
        assert_eq!(m.ratio(Unit::Month, Unit::Day), Some(30.436875));
        assert!((m.ratio(Unit::Month, Unit::Millisecond).unwrap() - 2_629_746_000.0).abs() < 1e-3);
        assert_eq!(m.ratio(Unit::Year, Unit::Quarter), Some(4.0));
        assert_eq!(m.ratio(Unit::Year, Unit::Month), Some(12.0));
        assert_eq!(m.ratio(Unit::Quarter, Unit::Month), Some(3.0));
        assert_eq!(m.ratio(Unit::Day, Unit::Hour), Some(24.0));
    }
}
