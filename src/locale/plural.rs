// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP7
//! Plural rules for the shipped locales (CLDR cardinal rules).
//!
//! Numbers reach this module as `f64` and are printed with as few decimals
//! as they need, so a whole number has no visible fraction digits (CLDR
//! operand `v = 0`) and any other number has some.

use super::{PluralCategory, PluralRule};

/// The plural category of `n` under `rule`. The sign of `n` is ignored, as
/// in CLDR; NaN and the infinities are `other`.
///
/// | Rule | Locales | `one` | `few` | `many` |
/// |---|---|---|---|---|
/// | `OneOther` | en, de, nl, it | 1 | | |
/// | `OneIsOne` | es | 1 | | |
/// | `ZeroOneIsOne` | fr, pt-BR | 0 up to, not including, 2 | | |
/// | `Slavic` | ru | whole, ends in 1, not in 11 | whole, ends in 2–4, not in 12–14 | every other whole number |
/// | `NoPlural` | ja | | | |
///
/// `OneOther` and `OneIsOne` differ only for a 1 that is written with
/// fraction digits (`1.0`), which this function cannot see: the caller
/// that prints such a number (`Duration::to_human_with` with a minimum of
/// fraction digits) picks `other` for `OneOther` and for `Slavic` itself.
///
/// CLDR also puts whole millions of fr, es, it and pt in `many`. The shipped
/// patterns of that category equal those of `other` (the generator checks
/// it), so the category is not modelled.
pub(crate) fn plural_category(rule: PluralRule, n: f64) -> PluralCategory {
    if let PluralRule::Custom(custom) = rule {
        return custom(n);
    }
    if !n.is_finite() {
        return PluralCategory::Other;
    }
    let n = n.abs();
    match rule {
        PluralRule::OneOther | PluralRule::OneIsOne if n == 1.0 => PluralCategory::One,
        PluralRule::ZeroOneIsOne if n < 2.0 => PluralCategory::One,
        PluralRule::Slavic => slavic(n),
        _ => PluralCategory::Other,
    }
}

/// East Slavic rule for a finite `n >= 0`.
fn slavic(n: f64) -> PluralCategory {
    if n.fract() != 0.0 {
        return PluralCategory::Other;
    }
    // Remainders of a whole f64 are exact.
    let last = n % 10.0;
    let last_two = n % 100.0;
    if last == 1.0 && last_two != 11.0 {
        PluralCategory::One
    } else if (2.0..=4.0).contains(&last) && !(12.0..=14.0).contains(&last_two) {
        PluralCategory::Few
    } else {
        PluralCategory::Many
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PluralCategory::{Few, Many, One, Other};

    /// The values `tools/localegen/gen.mjs --plurals` prints the categories of.
    const VALUES: [f64; 26] = [
        0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 10.0, 11.0, 12.0, 14.0, 15.0, 20.0, 21.0,
        22.0, 25.0, 100.0, 101.0, 102.0, 111.0, 112.0, 121.0, 1000.0, 1001.0,
    ];

    fn categories(rule: PluralRule) -> Vec<PluralCategory> {
        VALUES.iter().map(|v| plural_category(rule, *v)).collect()
    }

    #[test]
    fn one_other() {
        // Intl.PluralRules of en-US, en-GB, de, nl, it and es (ICU 78).
        let got = categories(PluralRule::OneOther);
        for (v, c) in VALUES.iter().zip(got) {
            assert_eq!(c, if *v == 1.0 { One } else { Other }, "{v}");
        }
    }

    #[test]
    fn zero_one_is_one() {
        // Intl.PluralRules of fr and pt-BR (ICU 78).
        let got = categories(PluralRule::ZeroOneIsOne);
        for (v, c) in VALUES.iter().zip(got) {
            assert_eq!(c, if *v < 2.0 { One } else { Other }, "{v}");
        }
    }

    #[test]
    fn slavic_rule() {
        // Intl.PluralRules of ru (ICU 78), in the order of VALUES.
        let want = [
            Many, Other, One, Other, Few, Other, Few, Few, Many, Many, Many, Many, Many, Many,
            Many, One, Few, Many, Many, One, Few, Many, Many, One, Many, One,
        ];
        assert_eq!(categories(PluralRule::Slavic), want);
    }

    #[test]
    fn no_plural_and_custom() {
        assert!(categories(PluralRule::NoPlural).iter().all(|c| *c == Other));
        fn dual(n: f64) -> PluralCategory {
            if n == 2.0 {
                PluralCategory::Two
            } else {
                PluralCategory::Other
            }
        }
        let rule = PluralRule::Custom(dual);
        assert_eq!(plural_category(rule, 2.0), PluralCategory::Two);
        assert_eq!(plural_category(rule, -2.0), Other);
        assert_eq!(plural_category(rule, f64::NAN), Other);
    }

    #[test]
    fn signs_and_odd_numbers() {
        assert_eq!(plural_category(PluralRule::OneOther, -1.0), One);
        assert_eq!(plural_category(PluralRule::OneOther, -0.0), Other);
        assert_eq!(plural_category(PluralRule::ZeroOneIsOne, -0.0), One);
        assert_eq!(plural_category(PluralRule::ZeroOneIsOne, -1.5), One);
        assert_eq!(plural_category(PluralRule::ZeroOneIsOne, -2.0), Other);
        assert_eq!(plural_category(PluralRule::Slavic, -21.0), One);
        assert_eq!(plural_category(PluralRule::Slavic, -3.0), Few);
        assert_eq!(plural_category(PluralRule::Slavic, 1e300), Many);
        assert_eq!(
            plural_category(PluralRule::Slavic, 9_007_199_254_740_991.0),
            One
        );
        for rule in [
            PluralRule::OneOther,
            PluralRule::ZeroOneIsOne,
            PluralRule::Slavic,
            PluralRule::NoPlural,
        ] {
            for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert_eq!(plural_category(rule, v), Other);
            }
            for v in [f64::MAX, f64::MIN, f64::MIN_POSITIVE, f64::EPSILON] {
                let _ = plural_category(rule, v);
            }
        }
    }
}
