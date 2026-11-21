// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Helpers of the locale data tests: a reference implementation of how the
//! formatting code is meant to read `LocaleData`.
//!
//! - [`preset_pattern`] composes the token pattern of one of the 22 presets
//!   from `LocaleData::patterns`.
//! - [`render`] formats such a pattern for a fixed civil time.
//! - [`relative`], [`human`] and [`list`] fill the relative-time, unit and
//!   list patterns.
#![allow(dead_code)]

use xtime::__internal::tokenize;
use xtime::{ListPattern, LocaleData, PluralCategory, PluralForms, PluralRule};

/// The 22 presets, in Luxon's order.
pub const PRESETS: [&str; 22] = [
    "DATE_SHORT",
    "DATE_MED",
    "DATE_MED_WITH_WEEKDAY",
    "DATE_FULL",
    "DATE_HUGE",
    "TIME_SIMPLE",
    "TIME_WITH_SECONDS",
    "TIME_WITH_SHORT_OFFSET",
    "TIME_WITH_LONG_OFFSET",
    "TIME_24_SIMPLE",
    "TIME_24_WITH_SECONDS",
    "TIME_24_WITH_SHORT_OFFSET",
    "TIME_24_WITH_LONG_OFFSET",
    "DATETIME_SHORT",
    "DATETIME_SHORT_WITH_SECONDS",
    "DATETIME_MED",
    "DATETIME_MED_WITH_SECONDS",
    "DATETIME_MED_WITH_WEEKDAY",
    "DATETIME_FULL",
    "DATETIME_FULL_WITH_SECONDS",
    "DATETIME_HUGE",
    "DATETIME_HUGE_WITH_SECONDS",
];

/// The token pattern of a preset: date pattern, time pattern, zone token and
/// join, as `tools/localegen/extract.mjs` (`COMPOSITION`) defines them.
pub fn preset_pattern(data: &LocaleData, preset: &str) -> String {
    let p = &data.patterns;
    // (date, time, zone token, join)
    let (date, time, zone, join): (Option<&str>, Option<&str>, Option<&str>, Option<&str>) =
        match preset {
            "DATE_SHORT" => (Some(&p.date_short), None, None, None),
            "DATE_MED" => (Some(&p.date_med), None, None, None),
            "DATE_MED_WITH_WEEKDAY" => (Some(&p.date_med_with_weekday), None, None, None),
            "DATE_FULL" => (Some(&p.date_full), None, None, None),
            "DATE_HUGE" => (Some(&p.date_huge), None, None, None),
            "TIME_SIMPLE" => (None, Some(&p.time_simple), None, None),
            "TIME_WITH_SECONDS" => (None, Some(&p.time_with_seconds), None, None),
            "TIME_WITH_SHORT_OFFSET" => {
                (None, Some(&p.time_with_seconds_zoned), Some("ZZZZ"), None)
            }
            "TIME_WITH_LONG_OFFSET" => {
                (None, Some(&p.time_with_seconds_zoned), Some("ZZZZZ"), None)
            }
            "TIME_24_SIMPLE" => (None, Some(&p.time_24_simple), None, None),
            "TIME_24_WITH_SECONDS" => (None, Some(&p.time_24_with_seconds), None, None),
            "TIME_24_WITH_SHORT_OFFSET" => (
                None,
                Some(&p.time_24_with_seconds_zoned),
                Some("ZZZZ"),
                None,
            ),
            "TIME_24_WITH_LONG_OFFSET" => (
                None,
                Some(&p.time_24_with_seconds_zoned),
                Some("ZZZZZ"),
                None,
            ),
            "DATETIME_SHORT" => (
                Some(&p.date_short),
                Some(&p.time_simple),
                None,
                Some(&p.datetime_join_short),
            ),
            "DATETIME_SHORT_WITH_SECONDS" => (
                Some(&p.date_short),
                Some(&p.time_with_seconds),
                None,
                Some(&p.datetime_join_short),
            ),
            "DATETIME_MED" => (
                Some(&p.date_med),
                Some(&p.time_simple),
                None,
                Some(&p.datetime_join_med),
            ),
            "DATETIME_MED_WITH_SECONDS" => (
                Some(&p.date_med),
                Some(&p.time_with_seconds),
                None,
                Some(&p.datetime_join_med),
            ),
            "DATETIME_MED_WITH_WEEKDAY" => (
                Some(&p.datetime_med_with_weekday),
                Some(&p.time_simple),
                None,
                Some(&p.datetime_join_med),
            ),
            "DATETIME_FULL" => (
                Some(&p.date_full),
                Some(&p.time_simple),
                Some("ZZZZ"),
                Some(&p.datetime_join_full),
            ),
            "DATETIME_FULL_WITH_SECONDS" => (
                Some(&p.date_full),
                Some(&p.time_with_seconds_zoned),
                Some("ZZZZ"),
                Some(&p.datetime_join_full),
            ),
            "DATETIME_HUGE" => (
                Some(&p.date_huge),
                Some(&p.time_simple),
                Some("ZZZZZ"),
                Some(&p.datetime_join_huge),
            ),
            "DATETIME_HUGE_WITH_SECONDS" => (
                Some(&p.date_huge),
                Some(&p.time_with_seconds_zoned),
                Some("ZZZZZ"),
                Some(&p.datetime_join_huge),
            ),
            other => panic!("unknown preset {other}"),
        };
    let time = time.map(|t| match zone {
        Some(z) => p.zone_join.replace("{0}", t).replace("{1}", z),
        None => t.to_string(),
    });
    match (date, time, join) {
        (Some(d), None, _) => d.to_string(),
        (None, Some(t), _) => t,
        (Some(d), Some(t), Some(j)) => j.replace("{1}", d).replace("{0}", &t),
        _ => panic!("bad composition for {preset}"),
    }
}

/// A civil time with its weekday and zone names.
#[derive(Clone, Copy)]
pub struct Sample {
    pub year: i32,
    pub month: usize,
    pub day: u32,
    /// ISO weekday, 1 = Monday.
    pub weekday: usize,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub zone_short: &'static str,
    pub zone_long: &'static str,
}

/// Friday 1983-10-14 13:30:23, the date of R§5.13.
pub const R_5_13: Sample = Sample {
    year: 1983,
    month: 10,
    day: 14,
    weekday: 5,
    hour: 13,
    minute: 30,
    second: 23,
    zone_short: "EDT",
    zone_long: "Eastern Daylight Time",
};

/// Monday 2009-01-05 03:04:05: one digit in every field.
pub const ONE_DIGIT: Sample = Sample {
    year: 2009,
    month: 1,
    day: 5,
    weekday: 1,
    hour: 3,
    minute: 4,
    second: 5,
    zone_short: "EST",
    zone_long: "Eastern Standard Time",
};

/// The tokens the stored patterns may use.
pub const KNOWN_TOKENS: [&str; 25] = [
    "y", "yy", "M", "MM", "MMM", "MMMM", "LLL", "LLLL", "d", "dd", "EEE", "EEEE", "ccc", "cccc",
    "h", "hh", "H", "HH", "m", "mm", "s", "ss", "a", "ZZZZ", "ZZZZZ",
];

/// Formats a token pattern the way `to_format` does, for the tokens of
/// [`KNOWN_TOKENS`].
pub fn render(data: &LocaleData, pattern: &str, t: Sample) -> String {
    let h12 = if t.hour % 12 == 0 { 12 } else { t.hour % 12 };
    let mut out = String::new();
    for token in tokenize(pattern) {
        if token.literal {
            out.push_str(&token.val);
            continue;
        }
        let text = match token.val.as_str() {
            "y" => t.year.to_string(),
            "yy" => format!("{:02}", t.year % 100),
            "M" => t.month.to_string(),
            "MM" => format!("{:02}", t.month),
            "MMM" => data.months.format.short[t.month - 1].to_string(),
            "MMMM" => data.months.format.long[t.month - 1].to_string(),
            "LLL" => data.months.standalone.short[t.month - 1].to_string(),
            "LLLL" => data.months.standalone.long[t.month - 1].to_string(),
            "d" => t.day.to_string(),
            "dd" => format!("{:02}", t.day),
            "EEE" => data.weekdays.format.short[t.weekday - 1].to_string(),
            "EEEE" => data.weekdays.format.long[t.weekday - 1].to_string(),
            "ccc" => data.weekdays.standalone.short[t.weekday - 1].to_string(),
            "cccc" => data.weekdays.standalone.long[t.weekday - 1].to_string(),
            "h" => h12.to_string(),
            "hh" => format!("{h12:02}"),
            "H" => t.hour.to_string(),
            "HH" => format!("{:02}", t.hour),
            "m" => t.minute.to_string(),
            "mm" => format!("{:02}", t.minute),
            "s" => t.second.to_string(),
            "ss" => format!("{:02}", t.second),
            "a" => data.meridiems[usize::from(t.hour >= 12)].to_string(),
            "ZZZZ" => t.zone_short.to_string(),
            "ZZZZZ" => t.zone_long.to_string(),
            other => {
                assert!(
                    !other.chars().any(char::is_alphabetic),
                    "unknown token {other} in {pattern}"
                );
                other.to_string()
            }
        };
        out.push_str(&text);
    }
    out
}

/// A preset, composed and rendered.
pub fn preset(data: &LocaleData, name: &str, t: Sample) -> String {
    render(data, &preset_pattern(data, name), t)
}

/// The plural category of the built-in rules (a copy of
/// `locale::plural::plural_category`, which is private to the crate).
pub fn category(rule: PluralRule, n: f64) -> PluralCategory {
    let n = n.abs();
    match rule {
        PluralRule::OneOther | PluralRule::OneIsOne if n == 1.0 => PluralCategory::One,
        PluralRule::ZeroOneIsOne if n < 2.0 => PluralCategory::One,
        PluralRule::Slavic if n.fract() != 0.0 => PluralCategory::Other,
        PluralRule::Slavic => {
            let (last, last_two) = (n % 10.0, n % 100.0);
            if last == 1.0 && last_two != 11.0 {
                PluralCategory::One
            } else if (2.0..=4.0).contains(&last) && !(12.0..=14.0).contains(&last_two) {
                PluralCategory::Few
            } else {
                PluralCategory::Many
            }
        }
        PluralRule::Custom(f) => f(n),
        _ => PluralCategory::Other,
    }
}

/// The pattern of a plural category; a missing one falls back to `other`.
pub fn form(forms: &PluralForms, cat: PluralCategory) -> &str {
    let picked = match cat {
        PluralCategory::Zero => forms.zero.as_ref(),
        PluralCategory::One => forms.one.as_ref(),
        PluralCategory::Two => forms.two.as_ref(),
        PluralCategory::Few => forms.few.as_ref(),
        PluralCategory::Many => forms.many.as_ref(),
        PluralCategory::Other => None,
    };
    picked.unwrap_or(&forms.other)
}

/// Prints a number the way JavaScript does for the values the tests use.
pub fn number(data: &LocaleData, n: f64) -> String {
    let text = if n.fract() == 0.0 {
        format!("{n:.0}")
    } else {
        n.to_string()
    };
    text.replace('.', &data.decimal_separator.to_string())
}

/// Index of a unit in `RelativeData`: years, quarters, months, weeks, days,
/// hours, minutes, seconds.
pub const REL_UNITS: [&str; 8] = [
    "years", "quarters", "months", "weeks", "days", "hours", "minutes", "seconds",
];

/// Index of a width: long, short, narrow.
pub const STYLES: [&str; 3] = ["long", "short", "narrow"];

fn index(names: &[&str], name: &str) -> usize {
    names
        .iter()
        .position(|n| *n == name)
        .unwrap_or_else(|| panic!("unknown name {name}"))
}

/// `Intl.RelativeTimeFormat(locale, {style, numeric}).format(count, unit)`
/// (for `en-US`: Luxon's own `formatRelativeTime`). Negative zero is past.
pub fn relative(data: &LocaleData, count: f64, unit: &str, style: &str, auto: bool) -> String {
    let u = index(&REL_UNITS, unit);
    let s = index(&STYLES, style);
    if auto && u < 5 && (count == 0.0 || count.abs() == 1.0) {
        // -1 → 0, 0 → 1, +1 → 2
        let which = if count == 0.0 {
            1
        } else if count < 0.0 {
            0
        } else {
            2
        };
        if let Some(word) = &data.relative.auto[u][s][which] {
            return word.to_string();
        }
    }
    let past = count.is_sign_negative();
    let table = if past {
        &data.relative.past
    } else {
        &data.relative.future
    };
    let magnitude = count.abs();
    form(&table[u][s], category(data.plural, magnitude)).replace("{0}", &number(data, magnitude))
}

/// Index of a unit in `UnitData`, `Unit::ALL` order.
pub const HUMAN_UNITS: [&str; 9] = [
    "years",
    "quarters",
    "months",
    "weeks",
    "days",
    "hours",
    "minutes",
    "seconds",
    "milliseconds",
];

/// `Intl.NumberFormat(locale, {style: "unit", unit, unitDisplay}).format(n)`.
pub fn unit(data: &LocaleData, n: f64, unit: &str, display: &str) -> String {
    let forms = &data.units.units[index(&HUMAN_UNITS, unit)][index(&STYLES, display)];
    let sign = if n < 0.0 { "-" } else { "" };
    let magnitude = number(data, n.abs());
    form(forms, category(data.plural, n)).replace("{0}", &format!("{sign}{magnitude}"))
}

/// `Intl.ListFormat(locale, {type: "conjunction", style}).format(items)`.
pub fn list(pattern: &ListPattern, items: &[String]) -> String {
    let fill = |p: &str, a: &str, b: &str| p.replace("{0}", a).replace("{1}", b);
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => fill(&pattern.pair, a, b),
        [first, middle @ .., last] => {
            // Built from the end: end(…, last), then middle, then start.
            let mut tail = fill(
                &pattern.end,
                middle.last().expect("three or more items"),
                last,
            );
            for item in middle.iter().rev().skip(1) {
                tail = fill(&pattern.middle, item, &tail);
            }
            fill(&pattern.start, first, &tail)
        }
    }
}

/// `Duration#toHuman` for the given `(value, unit)` pairs.
pub fn human(data: &LocaleData, parts: &[(f64, &str)], display: &str, list_style: &str) -> String {
    let items: Vec<String> = parts
        .iter()
        .map(|(n, u)| unit(data, *n, u, display))
        .collect();
    list(&data.lists[index(&STYLES, list_style)], &items)
}
