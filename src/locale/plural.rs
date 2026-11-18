// OWNER: WP7
//! Plural rules for the shipped locales.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::{PluralCategory, PluralRule};

/// The plural category of `n` under `rule`.
pub(crate) fn plural_category(rule: PluralRule, n: f64) -> PluralCategory {
    // STUB: every number is "other" until WP7 implements the rules.
    PluralCategory::Other
}
