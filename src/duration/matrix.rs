// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP3
//! Conversion matrices between duration units (R§4.2).
//!
//! The casual and longterm tables are written with Luxon's operations in
//! Luxon's order, so every entry is bit-identical to Luxon (the tables are
//! the same in the published 3.7.2 and on master `f427515`; checked
//! against the real library, including `months → weeks` =
//! `4.3481250000000005` and `years → milliseconds` = `31556951999.999996`).

use super::ConversionAccuracy;
use crate::error::{Error, Result};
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

/// The range of a usable ratio. The lower bound keeps subnormal and other
/// vanishing ratios out (a ratio of 5e-324 made `shift_to_all` lose the
/// whole duration); the upper bound keeps every product of two ratios and
/// a duration value far from overflow.
const MIN_RATIO: f64 = 1e-9;
const MAX_RATIO: f64 = 1e18;

/// `true` for a ratio a table may hold. NaN fails both comparisons.
fn usable_ratio(ratio: f64) -> bool {
    (MIN_RATIO..=MAX_RATIO).contains(&ratio)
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
    /// `(bigger, smaller, ratio)` entries (Luxon's `matrix` option).
    ///
    /// Every ratio must be a number from 1e-9 to 1e18 (so not zero, not
    /// negative, not subnormal, not infinite, not NaN), and `bigger` must
    /// be the larger unit; anything else is `InvalidArgument`. The same
    /// range applies to every ratio derived from the given ones. A later
    /// entry for the same pair replaces an earlier one.
    ///
    /// Pairs that are not listed but span a changed pair are recomputed
    /// through the intermediate unit, so a 10-hour day also gives 600-minute
    /// days and 70-hour weeks. When several intermediate units qualify, the
    /// smallest one is used (months to hours go through days, as in Luxon's
    /// own tables). List a pair explicitly to pin it.
    ///
    /// That rule has consequences that are easy to miss:
    ///
    /// - Overriding years to months does not change years to days: with
    ///   `(Year, Month, 13.0)` a year is still 52 weeks × 7 days = 364
    ///   days, not 13 × 30, because years to days goes through weeks (the
    ///   smallest unit between the two), and neither years to weeks nor
    ///   weeks to days was changed.
    /// - Overriding weeks to days changes everything above it: with
    ///   `(Week, Day, 5.0)` a month is 4 weeks × 5 = 20 days and a year is
    ///   52 × 5 = 260 days.
    ///
    /// When you change one ratio and want the others to follow a
    /// particular route, list those pairs too.
    ///
    /// ```
    /// use xtime::{ConversionAccuracy, ConversionMatrix, Duration, DurationObject, DurationOptions, Unit};
    /// let m = ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Day, Unit::Hour, 10.0)]).unwrap();
    /// assert_eq!(m.ratio(Unit::Day, Unit::Minute), Some(600.0));
    /// assert_eq!(m.ratio(Unit::Week, Unit::Hour), Some(70.0));
    /// assert_eq!(m.ratio(Unit::Hour, Unit::Minute), Some(60.0));
    /// let d = Duration::from_object_with(DurationObject::new().days(1), &DurationOptions::new().matrix(m)).unwrap();
    /// assert_eq!(d.as_unit(Unit::Hour), 10.0);
    /// assert!(ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Hour, Unit::Day, 24.0)]).is_err());
    /// assert!(ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Day, Unit::Hour, 0.0)]).is_err());
    /// let m = ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Year, Unit::Month, 13.0)]).unwrap();
    /// assert_eq!(m.ratio(Unit::Year, Unit::Day), Some(364.0));
    /// let m = ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Week, Unit::Day, 5.0)]).unwrap();
    /// assert_eq!(m.ratio(Unit::Month, Unit::Day), Some(20.0));
    /// assert_eq!(m.ratio(Unit::Year, Unit::Day), Some(260.0));
    /// ```
    pub fn custom(
        base: ConversionAccuracy,
        overrides: &[(Unit, Unit, f64)],
    ) -> Result<ConversionMatrix> {
        let mut matrix = match base {
            ConversionAccuracy::Casual => ConversionMatrix::CASUAL,
            ConversionAccuracy::Longterm => ConversionMatrix::LONGTERM,
        };
        let mut changed = [[false; 9]; 9];
        for (bigger, smaller, ratio) in overrides {
            if bigger.index() >= smaller.index() {
                return Err(Error::InvalidArgument(format!(
                    "Invalid conversion matrix: {bigger} is not a larger unit than {smaller}"
                )));
            }
            if !usable_ratio(*ratio) {
                return Err(Error::InvalidArgument(format!(
                    "Invalid conversion matrix: the ratio of {bigger} to {smaller} must be between 1e-9 and 1e18"
                )));
            }
            matrix.put(*bigger, *smaller, *ratio);
            if let Some(flag) = changed
                .get_mut(bigger.index())
                .and_then(|row| row.get_mut(smaller.index()))
            {
                *flag = true;
            }
        }
        let was_changed = |changed: &[[bool; 9]; 9], b: Unit, s: Unit| {
            changed
                .get(b.index())
                .and_then(|row| row.get(s.index()))
                .copied()
                .unwrap_or(false)
        };
        // Shortest spans first, so that a derived pair is final before a
        // wider pair is built on it. At most 9 * 9 * 9 steps.
        for span in 2..Unit::ALL.len() {
            for (bigger, smaller) in Unit::ALL.into_iter().zip(Unit::ALL.into_iter().skip(span)) {
                if was_changed(&changed, bigger, smaller) {
                    continue;
                }
                let between = Unit::ALL
                    .into_iter()
                    .rev()
                    .filter(|m| m.index() > bigger.index() && m.index() < smaller.index());
                for middle in between {
                    if !was_changed(&changed, bigger, middle)
                        && !was_changed(&changed, middle, smaller)
                    {
                        continue;
                    }
                    let product = matrix.conv(bigger, middle) * matrix.conv(middle, smaller);
                    if !usable_ratio(product) {
                        return Err(Error::InvalidArgument(format!(
                            "Invalid conversion matrix: the ratio of {bigger} to {smaller} is out of range"
                        )));
                    }
                    matrix.put(bigger, smaller, product);
                    if let Some(flag) = changed
                        .get_mut(bigger.index())
                        .and_then(|row| row.get_mut(smaller.index()))
                    {
                        *flag = true;
                    }
                    break;
                }
            }
        }
        Ok(matrix)
    }

    fn put(&mut self, bigger: Unit, smaller: Unit, ratio: f64) {
        if let Some(slot) = self
            .ratios
            .get_mut(bigger.index())
            .and_then(|row| row.get_mut(smaller.index()))
        {
            *slot = ratio;
        }
    }

    /// [`ConversionMatrix::ratio`] for internal math: 1 for a pair that has
    /// no ratio. Every table has the full upper triangle, so callers that
    /// pass `bigger` above `smaller` always get the real ratio.
    pub(crate) fn conv(&self, bigger: Unit, smaller: Unit) -> f64 {
        self.ratio(bigger, smaller).unwrap_or(1.0)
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
    fn longterm_table_matches_luxon_bit_for_bit() {
        // JSON.stringify(Duration.fromObject({}, {conversionAccuracy: "longterm"}).matrix)
        // from Luxon (the same in 3.7.2 and on master f427515).
        let m = &ConversionMatrix::LONGTERM;
        let rows: [(Unit, [f64; 8]); 3] = [
            (
                Unit::Year,
                [
                    4.0,
                    12.0,
                    52.1775,
                    365.2425,
                    8765.82,
                    525949.2,
                    31556951.999999996,
                    31556951999.999996,
                ],
            ),
            (
                Unit::Quarter,
                [
                    0.0,
                    3.0,
                    13.044375,
                    91.310625,
                    2191.455,
                    131487.3,
                    7889237.999999999,
                    7889237999.999999,
                ],
            ),
            (
                Unit::Month,
                [
                    0.0,
                    0.0,
                    4.3481250000000005,
                    30.436875,
                    730.485,
                    43829.1,
                    2629746.0,
                    2629746000.0,
                ],
            ),
        ];
        for (bigger, expected) in rows {
            for (smaller, want) in Unit::ALL.into_iter().skip(1).zip(expected) {
                let want = if want == 0.0 { None } else { Some(want) };
                assert_eq!(m.ratio(bigger, smaller), want, "{bigger:?} {smaller:?}");
            }
        }
        for bigger in [
            Unit::Week,
            Unit::Day,
            Unit::Hour,
            Unit::Minute,
            Unit::Second,
        ] {
            for smaller in Unit::ALL {
                assert_eq!(
                    m.ratio(bigger, smaller),
                    ConversionMatrix::CASUAL.ratio(bigger, smaller)
                );
            }
        }
    }

    #[test]
    fn custom_tables() {
        let m = ConversionMatrix::custom(ConversionAccuracy::Casual, &[]).unwrap();
        assert_eq!(m, ConversionMatrix::CASUAL);
        let m = ConversionMatrix::custom(ConversionAccuracy::Longterm, &[]).unwrap();
        assert_eq!(m, ConversionMatrix::LONGTERM);

        let m =
            ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Day, Unit::Hour, 10.0)])
                .unwrap();
        assert_eq!(m.ratio(Unit::Day, Unit::Hour), Some(10.0));
        assert_eq!(m.ratio(Unit::Day, Unit::Minute), Some(600.0));
        assert_eq!(m.ratio(Unit::Day, Unit::Second), Some(36_000.0));
        assert_eq!(m.ratio(Unit::Day, Unit::Millisecond), Some(36_000_000.0));
        assert_eq!(m.ratio(Unit::Week, Unit::Day), Some(7.0));
        assert_eq!(m.ratio(Unit::Week, Unit::Hour), Some(70.0));
        assert_eq!(m.ratio(Unit::Week, Unit::Millisecond), Some(252_000_000.0));
        assert_eq!(m.ratio(Unit::Month, Unit::Week), Some(4.0));
        assert_eq!(m.ratio(Unit::Month, Unit::Day), Some(30.0));
        assert_eq!(m.ratio(Unit::Month, Unit::Hour), Some(300.0));
        assert_eq!(m.ratio(Unit::Quarter, Unit::Hour), Some(910.0));
        assert_eq!(m.ratio(Unit::Year, Unit::Hour), Some(3650.0));
        assert_eq!(m.ratio(Unit::Year, Unit::Minute), Some(219_000.0));
        assert_eq!(m.ratio(Unit::Year, Unit::Month), Some(12.0));
        assert_eq!(m.ratio(Unit::Hour, Unit::Minute), Some(60.0));
        assert_eq!(m.ratio(Unit::Minute, Unit::Millisecond), Some(60_000.0));

        // An explicit entry wins over a derived one, and the last entry
        // for a pair wins.
        let m = ConversionMatrix::custom(
            ConversionAccuracy::Casual,
            &[
                (Unit::Day, Unit::Hour, 10.0),
                (Unit::Day, Unit::Minute, 1.0),
                (Unit::Day, Unit::Minute, 601.0),
            ],
        )
        .unwrap();
        assert_eq!(m.ratio(Unit::Day, Unit::Minute), Some(601.0));
        assert_eq!(m.ratio(Unit::Day, Unit::Second), Some(36_060.0));

        for bad in [
            (Unit::Hour, Unit::Day, 24.0),
            (Unit::Day, Unit::Day, 1.0),
            (Unit::Day, Unit::Hour, 0.0),
            (Unit::Day, Unit::Hour, -24.0),
            (Unit::Day, Unit::Hour, f64::NAN),
            (Unit::Day, Unit::Hour, f64::INFINITY),
        ] {
            let e = ConversionMatrix::custom(ConversionAccuracy::Casual, &[bad]).unwrap_err();
            assert_eq!(e.kind(), crate::ErrorKind::InvalidArgument, "{bad:?}");
        }
        // A derived product that overflows is rejected.
        let e = ConversionMatrix::custom(
            ConversionAccuracy::Casual,
            &[
                (Unit::Year, Unit::Day, 1e200),
                (Unit::Day, Unit::Hour, 1e200),
            ],
        )
        .unwrap_err();
        assert_eq!(e.kind(), crate::ErrorKind::InvalidArgument);
        // C20: subnormal, vanishing and huge ratios are refused.
        for ratio in [
            5e-324,
            f64::MIN_POSITIVE,
            1e-10,
            1e19,
            1e290,
            -1.0,
            0.0,
            -0.0,
        ] {
            assert!(
                ConversionMatrix::custom(
                    ConversionAccuracy::Casual,
                    &[(Unit::Day, Unit::Hour, ratio)]
                )
                .is_err(),
                "{ratio:e}"
            );
        }
        // A derived ratio out of range is refused as well.
        assert!(
            ConversionMatrix::custom(
                ConversionAccuracy::Casual,
                &[(Unit::Year, Unit::Day, 1e12), (Unit::Day, Unit::Hour, 1e12),],
            )
            .is_err()
        );
        // Small and large ratios inside the range are fine.
        for ratio in [1e-9, 0.5, 1e6] {
            assert!(
                ConversionMatrix::custom(
                    ConversionAccuracy::Casual,
                    &[(Unit::Day, Unit::Hour, ratio)]
                )
                .is_ok()
            );
        }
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
