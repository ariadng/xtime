// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP4
//! The 22 format presets, their patterns, `expand_format` and
//! `parse_format_for_opts`.
//!
//! The preset constants are Luxon's option bags (R§1.4). A preset, or any
//! other option bag, becomes a list of [`Item`]s (fields and literal text)
//! built from the locale's stored patterns; `to_locale_string`, the macro
//! tokens of `to_format` and the macro expansion of `from_format` all read
//! that list.
//!
//! The date part and the time part of a bag are resolved separately, as
//! ICU's pattern generator does, each in three steps:
//!
//! 1. the locale's skeleton table (`LocaleData::date_skeletons`,
//!    `time_skeletons`), generated from `Intl` for the built-in locales:
//!    the exact request, then the request at numeric widths with the
//!    tokens widened ([`raise_widths`]);
//! 2. the preset patterns (`LocaleData::patterns`): the five date presets
//!    and the time presets are exact;
//! 3. the best fit: the closest preset pattern with the fields that were
//!    not asked for removed ([`drop_unwanted`]).

use super::datetime::capped;
use super::tokens::{FormatToken, tokenize};
use crate::datetime::DateTime;
use crate::locale::en::EN_US;
use crate::locale::{LocaleConfig, PresetPatterns, S, SkeletonTable};
use crate::options::{
    FormatOptions, HourCycle, LocaleOptions, MonthWidth, NumWidth, PartKind, TextWidth,
    ZoneNameWidth,
};
use crate::settings::ctx;
use crate::util::ascii::{is_js_whitespace, is_js_whitespace_only};

const NONE: FormatOptions = FormatOptions {
    weekday: None,
    era: None,
    year: None,
    month: None,
    day: None,
    hour: None,
    minute: None,
    second: None,
    time_zone_name: None,
    hour_cycle: None,
    hour12: None,
};

const N: Option<NumWidth> = Some(NumWidth::Numeric);
const H23: Option<HourCycle> = Some(HourCycle::H23);

impl FormatOptions {
    /// An option bag with nothing set (the same as `default()`), as the
    /// start of a builder chain. Works in a `const`.
    ///
    /// ```
    /// use xtime::{DateTime, FormatOptions, MonthWidth, NumWidth};
    /// const MONTH_YEAR: FormatOptions = FormatOptions::new()
    ///     .month(MonthWidth::Long)
    ///     .year(NumWidth::Numeric);
    /// let dt = DateTime::utc_ymd(2014, 8, 6).unwrap();
    /// assert_eq!(dt.to_locale_string(MONTH_YEAR), "August 2014");
    /// const NO_AM_PM: FormatOptions = FormatOptions::TIME_SIMPLE.hour12(false);
    /// assert_eq!(dt.to_locale_string(NO_AM_PM), "00:00");
    /// assert_eq!(FormatOptions::new(), FormatOptions::default());
    /// ```
    pub const fn new() -> Self {
        NONE
    }

    /// Sets the weekday width.
    ///
    /// ```
    /// use xtime::{FormatOptions, TextWidth};
    /// assert_eq!(FormatOptions::DATE_MED.weekday(TextWidth::Short), FormatOptions::DATE_MED_WITH_WEEKDAY);
    /// ```
    pub const fn weekday(mut self, width: TextWidth) -> Self {
        self.weekday = Some(width);
        self
    }

    /// Sets the era width.
    ///
    /// ```
    /// use xtime::{DateTime, FormatOptions, NumWidth, TextWidth};
    /// let dt = DateTime::utc_ymd(2014, 8, 6).unwrap();
    /// let bag = FormatOptions::new().year(NumWidth::Numeric).era(TextWidth::Short);
    /// assert_eq!(dt.to_locale_string(bag), "2014 AD");
    /// ```
    pub const fn era(mut self, width: TextWidth) -> Self {
        self.era = Some(width);
        self
    }

    /// Sets the year width.
    ///
    /// ```
    /// use xtime::{FormatOptions, NumWidth};
    /// assert_eq!(FormatOptions::new().year(NumWidth::TwoDigit).year, Some(NumWidth::TwoDigit));
    /// ```
    pub const fn year(mut self, width: NumWidth) -> Self {
        self.year = Some(width);
        self
    }

    /// Sets the month width.
    ///
    /// ```
    /// use xtime::{FormatOptions, MonthWidth};
    /// assert_eq!(FormatOptions::DATE_SHORT.month(MonthWidth::Short), FormatOptions::DATE_MED);
    /// ```
    pub const fn month(mut self, width: MonthWidth) -> Self {
        self.month = Some(width);
        self
    }

    /// Sets the day width.
    ///
    /// ```
    /// use xtime::{FormatOptions, NumWidth};
    /// assert_eq!(FormatOptions::new().day(NumWidth::Numeric).day, Some(NumWidth::Numeric));
    /// ```
    pub const fn day(mut self, width: NumWidth) -> Self {
        self.day = Some(width);
        self
    }

    /// Sets the hour width.
    ///
    /// ```
    /// use xtime::{FormatOptions, NumWidth};
    /// let bag = FormatOptions::new().hour(NumWidth::Numeric).minute(NumWidth::Numeric);
    /// assert_eq!(bag, FormatOptions::TIME_SIMPLE);
    /// ```
    pub const fn hour(mut self, width: NumWidth) -> Self {
        self.hour = Some(width);
        self
    }

    /// Sets the minute width.
    ///
    /// ```
    /// use xtime::{FormatOptions, NumWidth};
    /// assert_eq!(FormatOptions::new().minute(NumWidth::TwoDigit).minute, Some(NumWidth::TwoDigit));
    /// ```
    pub const fn minute(mut self, width: NumWidth) -> Self {
        self.minute = Some(width);
        self
    }

    /// Sets the second width.
    ///
    /// ```
    /// use xtime::{FormatOptions, NumWidth};
    /// assert_eq!(FormatOptions::TIME_SIMPLE.second(NumWidth::Numeric), FormatOptions::TIME_WITH_SECONDS);
    /// ```
    pub const fn second(mut self, width: NumWidth) -> Self {
        self.second = Some(width);
        self
    }

    /// Sets the zone-name width.
    ///
    /// ```
    /// use xtime::{FormatOptions, ZoneNameWidth};
    /// assert_eq!(
    ///     FormatOptions::TIME_WITH_SECONDS.time_zone_name(ZoneNameWidth::Short),
    ///     FormatOptions::TIME_WITH_SHORT_OFFSET
    /// );
    /// ```
    pub const fn time_zone_name(mut self, width: ZoneNameWidth) -> Self {
        self.time_zone_name = Some(width);
        self
    }

    /// Sets the hour cycle.
    ///
    /// ```
    /// use xtime::{FormatOptions, HourCycle};
    /// assert_eq!(FormatOptions::TIME_SIMPLE.hour_cycle(HourCycle::H23), FormatOptions::TIME_24_SIMPLE);
    /// ```
    pub const fn hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.hour_cycle = Some(cycle);
        self
    }

    /// Forces a 12-hour (`true`) or 24-hour (`false`) clock; wins over
    /// the hour cycle.
    ///
    /// ```
    /// use xtime::{DateTime, FormatOptions};
    /// let dt = DateTime::utc(2014, 8, 6, 13, 7, 0, 0).unwrap();
    /// assert_eq!(dt.to_locale_string(FormatOptions::TIME_SIMPLE.hour12(false)), "13:07");
    /// ```
    pub const fn hour12(mut self, twelve: bool) -> Self {
        self.hour12 = Some(twelve);
        self
    }

    /// `10/14/1983`
    pub const DATE_SHORT: Self = FormatOptions {
        year: N,
        month: Some(MonthWidth::Numeric),
        day: N,
        ..NONE
    };
    /// `Oct 14, 1983`
    pub const DATE_MED: Self = FormatOptions {
        year: N,
        month: Some(MonthWidth::Short),
        day: N,
        ..NONE
    };
    /// `Fri, Oct 14, 1983`
    pub const DATE_MED_WITH_WEEKDAY: Self = FormatOptions {
        weekday: Some(TextWidth::Short),
        ..Self::DATE_MED
    };
    /// `October 14, 1983`
    pub const DATE_FULL: Self = FormatOptions {
        year: N,
        month: Some(MonthWidth::Long),
        day: N,
        ..NONE
    };
    /// `Friday, October 14, 1983`
    pub const DATE_HUGE: Self = FormatOptions {
        weekday: Some(TextWidth::Long),
        ..Self::DATE_FULL
    };
    /// `1:30 PM`
    pub const TIME_SIMPLE: Self = FormatOptions {
        hour: N,
        minute: N,
        ..NONE
    };
    /// `1:30:23 PM`
    pub const TIME_WITH_SECONDS: Self = FormatOptions {
        second: N,
        ..Self::TIME_SIMPLE
    };
    /// `1:30:23 PM EDT`
    pub const TIME_WITH_SHORT_OFFSET: Self = FormatOptions {
        time_zone_name: Some(ZoneNameWidth::Short),
        ..Self::TIME_WITH_SECONDS
    };
    /// `1:30:23 PM Eastern Daylight Time`
    pub const TIME_WITH_LONG_OFFSET: Self = FormatOptions {
        time_zone_name: Some(ZoneNameWidth::Long),
        ..Self::TIME_WITH_SECONDS
    };
    /// `13:30`
    pub const TIME_24_SIMPLE: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_SIMPLE
    };
    /// `13:30:23`
    pub const TIME_24_WITH_SECONDS: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_WITH_SECONDS
    };
    /// `13:30:23 EDT`
    pub const TIME_24_WITH_SHORT_OFFSET: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_WITH_SHORT_OFFSET
    };
    /// `13:30:23 Eastern Daylight Time`
    pub const TIME_24_WITH_LONG_OFFSET: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_WITH_LONG_OFFSET
    };
    /// `10/14/1983, 1:30 PM`
    pub const DATETIME_SHORT: Self = FormatOptions {
        hour: N,
        minute: N,
        ..Self::DATE_SHORT
    };
    /// `10/14/1983, 1:30:23 PM`
    pub const DATETIME_SHORT_WITH_SECONDS: Self = FormatOptions {
        second: N,
        ..Self::DATETIME_SHORT
    };
    /// `Oct 14, 1983, 1:30 PM`
    pub const DATETIME_MED: Self = FormatOptions {
        hour: N,
        minute: N,
        ..Self::DATE_MED
    };
    /// `Oct 14, 1983, 1:30:23 PM`
    pub const DATETIME_MED_WITH_SECONDS: Self = FormatOptions {
        second: N,
        ..Self::DATETIME_MED
    };
    /// `Fri, Oct 14, 1983, 1:30 PM`
    pub const DATETIME_MED_WITH_WEEKDAY: Self = FormatOptions {
        weekday: Some(TextWidth::Short),
        ..Self::DATETIME_MED
    };
    /// `October 14, 1983 at 1:30 PM EDT`
    pub const DATETIME_FULL: Self = FormatOptions {
        hour: N,
        minute: N,
        time_zone_name: Some(ZoneNameWidth::Short),
        ..Self::DATE_FULL
    };
    /// `October 14, 1983 at 1:30:23 PM EDT`
    pub const DATETIME_FULL_WITH_SECONDS: Self = FormatOptions {
        second: N,
        ..Self::DATETIME_FULL
    };
    /// `Friday, October 14, 1983 at 1:30 PM Eastern Daylight Time`
    pub const DATETIME_HUGE: Self = FormatOptions {
        hour: N,
        minute: N,
        time_zone_name: Some(ZoneNameWidth::Long),
        ..Self::DATE_HUGE
    };
    /// `Friday, October 14, 1983 at 1:30:23 PM Eastern Daylight Time`
    pub const DATETIME_HUGE_WITH_SECONDS: Self = FormatOptions {
        second: N,
        ..Self::DATETIME_HUGE
    };
}

/// One piece of a locale pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Item {
    /// Text that is copied.
    Lit(String),
    /// A date or time field, with the plain `to_format` token that prints
    /// it.
    Field {
        /// The `Intl` part type of the field.
        kind: PartKind,
        /// The token, such as `MMMM` or `hh`.
        token: String,
    },
}

/// The option bag of a macro token (`D`, `tt`, `FFFF`, …).
pub(crate) fn macro_options(token: &str) -> Option<FormatOptions> {
    Some(match token {
        "D" => FormatOptions::DATE_SHORT,
        "DD" => FormatOptions::DATE_MED,
        "DDD" => FormatOptions::DATE_FULL,
        "DDDD" => FormatOptions::DATE_HUGE,
        "t" => FormatOptions::TIME_SIMPLE,
        "tt" => FormatOptions::TIME_WITH_SECONDS,
        "ttt" => FormatOptions::TIME_WITH_SHORT_OFFSET,
        "tttt" => FormatOptions::TIME_WITH_LONG_OFFSET,
        "T" => FormatOptions::TIME_24_SIMPLE,
        "TT" => FormatOptions::TIME_24_WITH_SECONDS,
        "TTT" => FormatOptions::TIME_24_WITH_SHORT_OFFSET,
        "TTTT" => FormatOptions::TIME_24_WITH_LONG_OFFSET,
        "f" => FormatOptions::DATETIME_SHORT,
        "ff" => FormatOptions::DATETIME_MED,
        "fff" => FormatOptions::DATETIME_FULL,
        "ffff" => FormatOptions::DATETIME_HUGE,
        "F" => FormatOptions::DATETIME_SHORT_WITH_SECONDS,
        "FF" => FormatOptions::DATETIME_MED_WITH_SECONDS,
        "FFF" => FormatOptions::DATETIME_FULL_WITH_SECONDS,
        "FFFF" => FormatOptions::DATETIME_HUGE_WITH_SECONDS,
        _ => return None,
    })
}

/// The field a pattern token prints; `None` for anything that is not one
/// of the tokens the stored patterns use.
fn token_kind(token: &str) -> Option<PartKind> {
    Some(match token {
        "y" | "yy" | "yyyy" | "yyyyyy" => PartKind::Year,
        "M" | "MM" | "MMM" | "MMMM" | "MMMMM" | "L" | "LL" | "LLL" | "LLLL" | "LLLLL" => {
            PartKind::Month
        }
        "d" | "dd" => PartKind::Day,
        "EEE" | "EEEE" | "EEEEE" | "ccc" | "cccc" | "ccccc" => PartKind::Weekday,
        "h" | "hh" | "H" | "HH" => PartKind::Hour,
        "m" | "mm" => PartKind::Minute,
        "s" | "ss" => PartKind::Second,
        "a" => PartKind::DayPeriod,
        "ZZZZ" | "ZZZZZ" => PartKind::TimeZoneName,
        "G" | "GG" | "GGGGG" => PartKind::Era,
        _ => return None,
    })
}

/// Appends literal text, joining it with a literal that is already last.
fn push_lit(items: &mut Vec<Item>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(Item::Lit(last)) = items.last_mut() {
        last.push_str(text);
    } else {
        items.push(Item::Lit(text.to_string()));
    }
}

/// Appends items, joining literals at the seam.
fn append(items: &mut Vec<Item>, more: Vec<Item>) {
    for item in more {
        match item {
            Item::Lit(text) => push_lit(items, &text),
            field => items.push(field),
        }
    }
}

/// Splits a stored pattern into fields and literal text.
pub(crate) fn items_of(pattern: &str) -> Vec<Item> {
    let mut items = Vec::new();
    for token in tokenize(capped(pattern)) {
        let kind = if token.literal {
            None
        } else {
            token_kind(&token.val)
        };
        match kind {
            Some(kind) => items.push(Item::Field {
                kind,
                token: token.val,
            }),
            None => push_lit(&mut items, &token.val),
        }
    }
    items
}

/// Fills `{0}` and `{1}` of a join pattern with item lists. A list whose
/// placeholder is missing is still kept: `{1}` goes to the front, `{0}` to
/// the end.
fn join_items(join: &str, zero: Vec<Item>, one: Vec<Item>) -> Vec<Item> {
    let mut zero = Some(zero);
    let mut one = Some(one);
    let mut out = Vec::new();
    let mut rest = capped(join);
    // Every round consumes the three bytes of a placeholder.
    loop {
        let next = match (rest.find("{0}"), rest.find("{1}")) {
            (Some(a), Some(b)) if a < b => Some((a, true)),
            (_, Some(b)) => Some((b, false)),
            (Some(a), None) => Some((a, true)),
            (None, None) => None,
        };
        let Some((at, is_zero)) = next else {
            break;
        };
        let (before, tail) = rest.split_at_checked(at).unwrap_or((rest, ""));
        append(&mut out, items_of(before));
        let filler = if is_zero { zero.take() } else { one.take() };
        if let Some(items) = filler {
            append(&mut out, items);
        }
        rest = tail.get(3..).unwrap_or("");
    }
    append(&mut out, items_of(rest));
    if let Some(mut front) = one.take() {
        if !out.is_empty() {
            push_lit(&mut front, " ");
        }
        append(&mut front, out);
        out = front;
    }
    if let Some(back) = zero.take() {
        if !out.is_empty() {
            push_lit(&mut out, " ");
        }
        append(&mut out, back);
    }
    out
}

/// `true` for a field that is still in the list.
fn is_field(slot: &Option<Item>) -> bool {
    matches!(slot, Some(Item::Field { .. }))
}

/// The nearest remaining item before (or after) `from`.
fn neighbour(slots: &[Option<Item>], from: usize, before: bool) -> Option<usize> {
    let live = |i: &usize| slots.get(*i).is_some_and(Option::is_some);
    if before {
        (0..from).rev().find(live)
    } else {
        (from.saturating_add(1)..slots.len()).find(live)
    }
}

/// `true` when the slot is literal text with more than white space in it.
fn is_punctuated(slots: &[Option<Item>], index: Option<usize>) -> bool {
    match index.and_then(|i| slots.get(i)) {
        Some(Some(Item::Lit(text))) => !is_js_whitespace_only(text),
        _ => false,
    }
}

/// Removes the slot when it is literal text.
fn clear_literal(slots: &mut [Option<Item>], index: Option<usize>) {
    if let Some(slot) = index.and_then(|i| slots.get_mut(i)) {
        if matches!(slot, Some(Item::Lit(_))) {
            *slot = None;
        }
    }
}

/// Removes the fields that were not asked for, each with the separator
/// that belongs to it:
///
/// - in a pattern that ends with text (`y年M月d日`), the text after the
///   field;
/// - otherwise the text after the first field, the text before the last
///   field, and for a field in the middle the neighbour with punctuation
///   in it (`MMMM d, y` without the day is `MMMM y`).
///
/// White space left at either end is trimmed.
fn drop_unwanted(items: Vec<Item>, wanted: impl Fn(PartKind) -> bool) -> Vec<Item> {
    let suffix_style = matches!(items.first(), Some(Item::Field { .. }))
        && matches!(items.last(), Some(Item::Lit(_)));
    let mut slots: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    let mut removed = false;
    for i in 0..slots.len() {
        let unwanted = matches!(
            slots.get(i),
            Some(Some(Item::Field { kind, .. })) if !wanted(*kind)
        );
        if !unwanted {
            continue;
        }
        removed = true;
        let has_previous = slots.iter().take(i).any(is_field);
        let has_next = slots.iter().skip(i.saturating_add(1)).any(is_field);
        let before = neighbour(&slots, i, true);
        let after = neighbour(&slots, i, false);
        if let Some(slot) = slots.get_mut(i) {
            *slot = None;
        }
        if suffix_style || !has_previous {
            clear_literal(&mut slots, after);
        } else if !has_next {
            clear_literal(&mut slots, before);
            clear_literal(&mut slots, after);
        } else if is_punctuated(&slots, after) && !is_punctuated(&slots, before) {
            clear_literal(&mut slots, after);
        } else {
            clear_literal(&mut slots, before);
        }
    }
    let mut out = Vec::new();
    append(&mut out, slots.into_iter().flatten().collect());
    if removed {
        if let Some(Item::Lit(text)) = out.first_mut() {
            *text = text.trim_start_matches(is_js_whitespace).to_string();
        }
        if let Some(Item::Lit(text)) = out.last_mut() {
            *text = text.trim_end_matches(is_js_whitespace).to_string();
        }
        out.retain(|item| !matches!(item, Item::Lit(text) if text.is_empty()));
    }
    out
}

/// `true` when the list has a field of a kind.
fn has_kind(items: &[Item], wanted: PartKind) -> bool {
    items
        .iter()
        .any(|item| matches!(item, Item::Field { kind, .. } if *kind == wanted))
}

/// A text token of `count` letters, in the form (`M` or `L`, `E` or `c`)
/// of the pattern's own token when that is a name, else in `format_letter`.
fn text_token(current: &str, format_letter: char, standalone_letter: char, count: usize) -> String {
    let letter = if current.len() >= 3 && current.starts_with(standalone_letter) {
        standalone_letter
    } else {
        format_letter
    };
    std::iter::repeat_n(letter, count).collect()
}

/// The token of a field at the requested width; `None` keeps the token of
/// the pattern. Numeric fields keep the pattern's own width unless two
/// digits are asked for, as CLDR's skeleton matching does.
fn rewritten(kind: PartKind, token: &str, f: &FormatOptions) -> Option<String> {
    let two = Some(NumWidth::TwoDigit);
    match kind {
        PartKind::Year => match f.year {
            Some(NumWidth::TwoDigit) => Some("yy".to_string()),
            Some(NumWidth::Numeric) if token == "yy" => Some("y".to_string()),
            _ => None,
        },
        // The pattern was chosen for the month's width class (numeric,
        // short or long) and is kept as the locale writes it: Japanese
        // prints a number where English prints a name.
        PartKind::Month => match f.month? {
            MonthWidth::TwoDigit => (token != "MM").then(|| "MM".to_string()),
            MonthWidth::Narrow => Some(text_token(token, 'M', 'L', 5)),
            MonthWidth::Numeric | MonthWidth::Short | MonthWidth::Long => None,
        },
        PartKind::Day => (f.day == two && token != "dd").then(|| "dd".to_string()),
        PartKind::Era => {
            let wanted = match f.era? {
                TextWidth::Short => "G",
                TextWidth::Long => "GG",
                TextWidth::Narrow => "GGGGG",
            };
            (token != wanted).then(|| wanted.to_string())
        }
        PartKind::Weekday => match f.weekday? {
            TextWidth::Short if token.len() == 3 => None,
            TextWidth::Short => Some(text_token(token, 'E', 'c', 3)),
            TextWidth::Long if token.len() == 4 => None,
            TextWidth::Long => Some(text_token(token, 'E', 'c', 4)),
            TextWidth::Narrow => Some(text_token(token, 'E', 'c', 5)),
        },
        PartKind::Hour => {
            if f.hour != two {
                return None;
            }
            let padded = if token.starts_with('h') { "hh" } else { "HH" };
            (token != padded).then(|| padded.to_string())
        }
        // A minute or second on its own is never padded, whatever width
        // was asked for.
        PartKind::Minute => match f.minute {
            Some(_) if f.hour.is_none() && f.second.is_none() => Some("m".to_string()),
            Some(NumWidth::TwoDigit) => (token != "mm").then(|| "mm".to_string()),
            _ => None,
        },
        PartKind::Second => match f.second {
            Some(_) if f.minute.is_none() => Some("s".to_string()),
            Some(NumWidth::TwoDigit) => (token != "ss").then(|| "ss".to_string()),
            _ => None,
        },
        _ => None,
    }
}

/// Rewrites every field to the requested width.
fn apply_widths(items: &mut [Item], f: &FormatOptions) {
    for item in items.iter_mut() {
        if let Item::Field { kind, token } = item {
            if let Some(new_token) = rewritten(*kind, token, f) {
                *token = new_token;
            }
        }
    }
}

/// `primary`, or `fallback` when a locale does not define it.
fn pick<'a>(primary: &'a str, fallback: &'a str) -> &'a str {
    if primary.is_empty() {
        fallback
    } else {
        primary
    }
}

/// One preset pattern of a locale; the `en-US` pattern of the same slot
/// when the locale leaves it empty (a registered locale may).
fn slot<'a>(p: &'a PresetPatterns, get: fn(&PresetPatterns) -> &S) -> &'a str {
    let own: &'a str = get(p);
    if own.is_empty() {
        get(&EN_US.patterns)
    } else {
        own
    }
}

/// The date skeleton of an option bag (see `LocaleData::date_skeletons`).
/// `exact` keeps the two-digit widths and the era width; otherwise every
/// number is numeric and the era short.
pub(crate) fn date_skeleton(f: &FormatOptions, exact: bool) -> String {
    let mut key = String::new();
    match f.era {
        Some(TextWidth::Long) if exact => key.push_str("GGGG"),
        Some(TextWidth::Narrow) if exact => key.push_str("GGGGG"),
        Some(_) => key.push('G'),
        None => {}
    }
    match f.year {
        Some(NumWidth::TwoDigit) if exact => key.push_str("yy"),
        Some(_) => key.push('y'),
        None => {}
    }
    match f.month {
        Some(MonthWidth::TwoDigit) if exact => key.push_str("MM"),
        Some(MonthWidth::Numeric | MonthWidth::TwoDigit) => key.push('M'),
        Some(MonthWidth::Short) => key.push_str("MMM"),
        Some(MonthWidth::Long) => key.push_str("MMMM"),
        Some(MonthWidth::Narrow) => key.push_str("MMMMM"),
        None => {}
    }
    match f.day {
        Some(NumWidth::TwoDigit) if exact => key.push_str("dd"),
        Some(_) => key.push('d'),
        None => {}
    }
    match f.weekday {
        Some(TextWidth::Short) => key.push('E'),
        Some(TextWidth::Long) => key.push_str("EEEE"),
        Some(TextWidth::Narrow) => key.push_str("EEEEE"),
        None => {}
    }
    key
}

/// The time skeleton of an option bag (see `LocaleData::time_skeletons`).
/// `zone` adds the zone-name letters.
pub(crate) fn time_skeleton(f: &FormatOptions, exact: bool, zone: bool) -> String {
    let mut key = String::new();
    let mut number = |width: Option<NumWidth>, letter: char| match width {
        Some(NumWidth::TwoDigit) if exact => {
            key.push(letter);
            key.push(letter);
        }
        Some(_) => key.push(letter),
        None => {}
    };
    // `hour12` wins over the hour cycle, as in `Intl`.
    let hour_letter = match (f.hour12, f.hour_cycle) {
        (Some(true), _) | (None, Some(HourCycle::H12)) => 'h',
        (Some(false), _) | (None, Some(HourCycle::H23)) => 'H',
        (None, Some(HourCycle::H11)) => 'K',
        (None, Some(HourCycle::H24)) => 'k',
        (None, None) => 'j',
    };
    number(f.hour, hour_letter);
    number(f.minute, 'm');
    number(f.second, 's');
    if zone {
        match f.time_zone_name {
            Some(ZoneNameWidth::Short) => key.push('z'),
            Some(ZoneNameWidth::Long) => key.push_str("zzzz"),
            None => {}
        }
    }
    key
}

/// Widens the tokens of a pattern that answers a request at numeric widths
/// to the widths that were asked for: two digits where `2-digit` was
/// requested, and the era in its long or narrow form. This is the rule the
/// locale generator assumes (`derive` in tools/localegen/skeletons.mjs);
/// requests for which `Intl` does something else have their own entry.
fn raise_widths(items: &mut [Item], f: &FormatOptions) {
    let two = Some(NumWidth::TwoDigit);
    for item in items.iter_mut() {
        let Item::Field { kind, token } = item else {
            continue;
        };
        let wider: Option<&str> = match (*kind, token.as_str()) {
            (PartKind::Era, "G") => match f.era {
                Some(TextWidth::Long) => Some("GG"),
                Some(TextWidth::Narrow) => Some("GGGGG"),
                _ => None,
            },
            (PartKind::Year, "y") if f.year == two => Some("yy"),
            (PartKind::Month, "M") if f.month == Some(MonthWidth::TwoDigit) => Some("MM"),
            (PartKind::Month, "L") if f.month == Some(MonthWidth::TwoDigit) => Some("LL"),
            (PartKind::Day, "d") if f.day == two => Some("dd"),
            (PartKind::Hour, "h") if f.hour == two => Some("hh"),
            (PartKind::Hour, "H") if f.hour == two => Some("HH"),
            (PartKind::Minute, "m") if f.minute == two => Some("mm"),
            (PartKind::Second, "s") if f.second == two => Some("ss"),
            _ => None,
        };
        if let Some(wider) = wider {
            *token = wider.to_string();
        }
    }
}

/// The items of a skeleton table entry for a request: the exact key, then
/// the key at numeric widths with the tokens widened.
fn skeleton_items(
    table: SkeletonTable<'_>,
    f: &FormatOptions,
    exact: &str,
    base: &str,
) -> Option<Vec<Item>> {
    if table.is_empty() {
        return None;
    }
    if let Some(pattern) = table.find(exact) {
        return Some(items_of(pattern));
    }
    let mut items = items_of(table.find(base)?);
    raise_widths(&mut items, f);
    Some(items)
}

/// The literal a locale writes after a leading weekday (`", "` in
/// `Fri, Oct 14`), from its `DATE_MED_WITH_WEEKDAY` pattern.
fn weekday_separator(p: &PresetPatterns) -> String {
    let items = items_of(slot(p, |p| &p.date_med_with_weekday));
    match (items.first(), items.get(1)) {
        (
            Some(Item::Field {
                kind: PartKind::Weekday,
                ..
            }),
            Some(Item::Lit(text)),
        ) => text.clone(),
        _ => ", ".to_string(),
    }
}

/// The date part of an option bag: the locale's skeleton pattern when it
/// has one, else the closest stored date pattern, cut down to the
/// requested fields and widths.
fn date_items(f: &FormatOptions, loc: &LocaleConfig) -> Vec<Item> {
    let p = loc.patterns();
    let exact = date_skeleton(f, true);
    let base = date_skeleton(f, false);
    if let Some(items) = skeleton_items(loc.date_skeletons(), f, &exact, &base) {
        return items;
    }
    // A narrow month sits in the medium pattern, as a short one does.
    let long = f.month == Some(MonthWidth::Long);
    let short = matches!(f.month, Some(MonthWidth::Short | MonthWidth::Narrow));
    let full = slot(p, |p| &p.date_full);
    let med = slot(p, |p| &p.date_med);
    let pattern: &str = match (long, short, f.weekday.is_some()) {
        (true, _, true) => pick(&p.date_huge, full),
        (true, _, false) => full,
        (_, true, true) => pick(&p.date_med_with_weekday, med),
        (_, true, false) => med,
        _ => slot(p, |p| &p.date_short),
    };
    let all = items_of(pattern);
    let before = all.len();
    let mut items = drop_unwanted(all, |kind| match kind {
        PartKind::Weekday => f.weekday.is_some(),
        PartKind::Year => f.year.is_some(),
        PartKind::Month => f.month.is_some(),
        PartKind::Day => f.day.is_some(),
        // The patterns of a calendar with eras write the era next to the
        // year.
        PartKind::Era => f.year.is_some() || f.era.is_some(),
        _ => true,
    });
    let cut = items.len() != before;
    if f.weekday.is_some() && !has_kind(&items, PartKind::Weekday) {
        let mut with_weekday = vec![Item::Field {
            kind: PartKind::Weekday,
            token: "EEE".to_string(),
        }];
        if !items.is_empty() {
            push_lit(&mut with_weekday, &weekday_separator(p));
        }
        append(&mut with_weekday, items);
        items = with_weekday;
    }
    apply_widths(&mut items, f);
    let numeric_month = matches!(f.month, Some(MonthWidth::Numeric | MonthWidth::TwoDigit));
    let lone_weekday = f.year.is_none() && f.month.is_none() && f.day.is_none();
    for item in items.iter_mut() {
        let Item::Field { kind, token } = item else {
            continue;
        };
        match *kind {
            // A numeric day keeps the padding of the pattern only next to
            // a numeric month (`06/08` but `6 Aug`, and `6` on its own).
            PartKind::Day if cut && token == "dd" && f.day == N && !numeric_month => {
                *token = "d".to_string();
            }
            // Without a day the month stands alone: Russian `август 2014`,
            // not the genitive `августа`.
            PartKind::Month if f.day.is_none() && token.len() >= 3 && token.starts_with('M') => {
                *token = token.replace('M', "L");
            }
            // A weekday on its own is in its standalone form.
            PartKind::Weekday if lone_weekday && token.starts_with('E') => {
                *token = token.replace('E', "c");
            }
            _ => {}
        }
    }
    if let Some(width) = f.era.filter(|_| !has_kind(&items, PartKind::Era)) {
        let era = Item::Field {
            kind: PartKind::Era,
            token: match width {
                TextWidth::Short => "G",
                TextWidth::Long => "GG",
                TextWidth::Narrow => "GGGGG",
            }
            .to_string(),
        };
        // The era follows the year, or ends the date when there is no year.
        let year_at = items
            .iter()
            .position(|item| matches!(item, Item::Field { kind, .. } if *kind == PartKind::Year));
        let mut with_era = Vec::with_capacity(items.len().saturating_add(2));
        let last = items.len().saturating_sub(1);
        for (i, item) in items.into_iter().enumerate() {
            with_era.push(item);
            if year_at.map_or(i == last, |at| at == i) {
                with_era.push(Item::Lit(" ".to_string()));
                with_era.push(era.clone());
            }
        }
        if with_era.is_empty() {
            with_era.push(era);
        }
        items = with_era;
    }
    items
}

/// The 12-hour or 24-hour choice an option bag forces, if any.
fn forced_twelve(f: &FormatOptions) -> Option<bool> {
    f.hour12.or(match f.hour_cycle {
        Some(HourCycle::H11 | HourCycle::H12) => Some(true),
        Some(HourCycle::H23 | HourCycle::H24) => Some(false),
        None => None,
    })
}

/// The time part of an option bag, and whether it already holds the zone
/// name. The locale's skeleton pattern when it has one (with the zone name
/// first, then without), else the closest stored time pattern.
fn time_items(f: &FormatOptions, loc: &LocaleConfig) -> (Vec<Item>, bool) {
    let p = loc.patterns();
    let table = loc.time_skeletons();
    if f.time_zone_name.is_some() {
        let exact = time_skeleton(f, true, true);
        let base = time_skeleton(f, false, true);
        if let Some(items) = skeleton_items(table, f, &exact, &base) {
            return (items, true);
        }
    }
    let exact = time_skeleton(f, true, false);
    let base = time_skeleton(f, false, false);
    if let Some(items) = skeleton_items(table, f, &exact, &base) {
        return (items, false);
    }
    let seconds = f.second.is_some();
    let zoned = f.time_zone_name.is_some();
    let simple = slot(p, |p| &p.time_simple);
    let with_seconds = slot(p, |p| &p.time_with_seconds);
    let pattern: &str = match (forced_twelve(f), seconds) {
        (Some(true), false) => slot(p, |p| &p.time_12_simple),
        (Some(true), true) => slot(p, |p| &p.time_12_with_seconds),
        (Some(false), false) => slot(p, |p| &p.time_24_simple),
        (Some(false), true) if zoned => pick(
            &p.time_24_with_seconds_zoned,
            slot(p, |p| &p.time_24_with_seconds),
        ),
        (Some(false), true) => slot(p, |p| &p.time_24_with_seconds),
        (None, false) => simple,
        (None, true) if zoned => pick(&p.time_with_seconds_zoned, with_seconds),
        (None, true) => with_seconds,
    };
    let mut items = drop_unwanted(items_of(pattern), |kind| match kind {
        PartKind::Hour | PartKind::DayPeriod => f.hour.is_some(),
        PartKind::Minute => f.minute.is_some(),
        PartKind::Second => f.second.is_some(),
        _ => true,
    });
    apply_widths(&mut items, f);
    (items, false)
}

/// The fields and literals an option bag produces in a locale. Never
/// empty: a bag without any date or time field is a numeric date, as in
/// `Intl.DateTimeFormat`.
pub(crate) fn pattern_items(fmt: &FormatOptions, loc: &LocaleConfig) -> Vec<Item> {
    let p = loc.patterns();
    let mut f = *fmt;
    let mut has_date =
        f.weekday.is_some() || f.year.is_some() || f.month.is_some() || f.day.is_some();
    let has_time = f.hour.is_some() || f.minute.is_some() || f.second.is_some();
    if !has_date && !has_time {
        f.year = N;
        f.month = Some(MonthWidth::Numeric);
        f.day = N;
        has_date = true;
    }
    // A calendar with its own eras always names the era, as ICU does. The
    // locale's patterns for the calendar say where; a locale without them
    // gets the era after the year.
    let bare_calendar = loc.other_calendar().is_some() && loc.calendar_data().is_none();
    if f.year.is_some() && f.era.is_none() && bare_calendar {
        f.era = Some(TextWidth::Short);
    }
    // A weekday on its own next to a time has patterns of its own
    // (`Wed 1:07 PM`, without the comma of the date-time glue).
    let weekday_only = f.weekday.is_some()
        && f.era.is_none()
        && f.year.is_none()
        && f.month.is_none()
        && f.day.is_none();
    if weekday_only && has_time && f.time_zone_name.is_none() {
        let mut exact = date_skeleton(&f, true);
        exact.push_str(&time_skeleton(&f, true, false));
        let mut base = date_skeleton(&f, false);
        base.push_str(&time_skeleton(&f, false, false));
        if let Some(items) = skeleton_items(loc.date_skeletons(), &f, &exact, &base) {
            return items;
        }
    }
    let date = if has_date {
        Some(date_items(&f, loc))
    } else {
        // An era next to a time, without a date, is the era alone.
        f.era.map(|width| {
            vec![Item::Field {
                kind: PartKind::Era,
                token: match width {
                    TextWidth::Short => "G",
                    TextWidth::Long => "GG",
                    TextWidth::Narrow => "GGGGG",
                }
                .to_string(),
            }]
        })
    };
    let mut time = None;
    let mut zone_done = false;
    if has_time {
        let (items, with_zone) = time_items(&f, loc);
        time = Some(items);
        zone_done = with_zone;
    }
    if let Some(width) = f.time_zone_name.filter(|_| !zone_done) {
        let zone = vec![Item::Field {
            kind: PartKind::TimeZoneName,
            token: match width {
                ZoneNameWidth::Short => "ZZZZ",
                ZoneNameWidth::Long => "ZZZZZ",
            }
            .to_string(),
        }];
        time = Some(match time {
            Some(time) => join_items(pick(&p.zone_join, "{0} {1}"), time, zone),
            None => zone,
        });
    }
    match (date, time) {
        (Some(date), Some(time)) => {
            // The glue follows the month: the full patterns for a long
            // name, the medium one for a short name, the short one for a
            // number or a narrow name.
            let long = f.month == Some(MonthWidth::Long);
            let med = f.month == Some(MonthWidth::Short);
            let join: &str = match (long, med) {
                (true, _) if f.weekday.is_some() => &p.datetime_join_huge,
                (true, _) => &p.datetime_join_full,
                (_, true) => &p.datetime_join_med,
                _ => &p.datetime_join_short,
            };
            join_items(pick(join, "{1}, {0}"), time, date)
        }
        (Some(date), None) => date,
        (None, Some(time)) => time,
        (None, None) => Vec::new(),
    }
}

/// Writes literal text in pattern syntax: quoted when it holds letters,
/// with `''` for a quote character.
#[cfg_attr(not(test), allow(dead_code))] // exercised by the unit tests only
fn write_literal(out: &mut String, text: &str) {
    for (i, segment) in text.split('\'').enumerate() {
        if i > 0 {
            out.push_str("''");
        }
        if segment.is_empty() {
            continue;
        }
        if segment.chars().any(char::is_alphabetic) {
            out.push('\'');
            out.push_str(segment);
            out.push('\'');
        } else {
            out.push_str(segment);
        }
    }
}

/// The token pattern of a preset (or of any option bag that matches one) in
/// a locale; `None` when the options match no pattern.
#[cfg_attr(not(test), allow(dead_code))] // exercised by the unit tests only
pub(crate) fn preset_pattern(fmt: &FormatOptions, loc: &LocaleConfig) -> Option<String> {
    let items = pattern_items(fmt, loc);
    if items.is_empty() {
        return None;
    }
    let mut out = String::new();
    for item in &items {
        match item {
            Item::Lit(text) => write_literal(&mut out, text),
            Item::Field { token, .. } => out.push_str(token),
        }
    }
    Some(out)
}

/// Luxon `tokenForPart`: the `from_format` token of one piece of a
/// formatted preset. `None` is Luxon's `undefined`: a field whose style the
/// options do not give, or one that cannot be parsed (an era).
fn parse_token(item: &Item, f: &FormatOptions) -> Option<FormatToken> {
    let (kind, token) = match item {
        Item::Lit(text) => {
            // White space stands for "any white space" in the parser.
            let space = is_js_whitespace_only(text);
            return Some(FormatToken {
                literal: !space,
                val: if space { " ".to_string() } else { text.clone() },
            });
        }
        Item::Field { kind, token } => (*kind, token.as_str()),
    };
    let numeric = |width: Option<NumWidth>, one: &'static str, two: &'static str| {
        width.map(|w| match w {
            NumWidth::Numeric => one,
            NumWidth::TwoDigit => two,
        })
    };
    let val = match kind {
        PartKind::Year => numeric(f.year, "yyyyy", "yy"),
        PartKind::Month => match f.month? {
            MonthWidth::Numeric => Some("M"),
            MonthWidth::TwoDigit => Some("MM"),
            MonthWidth::Short => Some("MMM"),
            MonthWidth::Long => Some("MMMM"),
            MonthWidth::Narrow => None,
        },
        PartKind::Day => numeric(f.day, "d", "dd"),
        PartKind::Weekday => match f.weekday? {
            TextWidth::Short => Some("EEE"),
            TextWidth::Long => Some("EEEE"),
            TextWidth::Narrow => None,
        },
        PartKind::DayPeriod => Some("a"),
        PartKind::Hour if token.starts_with('h') => numeric(f.hour, "h", "hh"),
        PartKind::Hour => numeric(f.hour, "H", "HH"),
        PartKind::Minute => numeric(f.minute, "m", "mm"),
        PartKind::Second => numeric(f.second, "s", "ss"),
        PartKind::TimeZoneName => f.time_zone_name.map(|w| match w {
            // Offset names cannot be parsed; Luxon reads a short one as a
            // numeric offset.
            ZoneNameWidth::Short => "ZZZ",
            ZoneNameWidth::Long => "ZZZZZ",
        }),
        _ => None,
    }?;
    Some(FormatToken {
        literal: false,
        val: val.to_string(),
    })
}

/// Luxon `formatOptsToTokens`: one entry per piece of the formatted
/// options, `None` where Luxon has `undefined`.
fn parse_tokens(fmt: &FormatOptions, loc: &LocaleConfig) -> Vec<Option<FormatToken>> {
    pattern_items(fmt, loc)
        .iter()
        .map(|item| parse_token(item, fmt))
        .collect()
}

/// The expansion of a macro token (`D`, `DD`, `t`, `ffff`, …) into plain
/// tokens for `from_format`; `None` when `token` is not a macro token.
pub(crate) fn macro_expansion(token: &str, loc: &LocaleConfig) -> Option<Vec<FormatToken>> {
    let opts = macro_options(token)?;
    // A piece without a parse token leaves the macro unexpanded, as in
    // Luxon (an output calendar that adds an era does this).
    parse_tokens(&opts, loc).into_iter().collect()
}

impl DateTime {
    /// Luxon `DateTime.parseFormatForOpts`: the `from_format` token string
    /// that matches what the given options produce in a locale.
    ///
    /// The tokens are the ones the parser wants, not the ones that print
    /// the same text: a numeric year is `yyyyy` and a short offset name is
    /// `ZZZ`. A field the options print by default but do not name has no
    /// token. `None` when the locale options ask for a calendar that is not
    /// built in ([`DateTime::expand_format`] cannot return `None` and
    /// falls back to the default locale for such options).
    ///
    /// ```
    /// use xtime::{DateTime, FormatOptions, LocaleOptions};
    /// let en = LocaleOptions::new();
    /// assert_eq!(
    ///     DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &en).as_deref(),
    ///     Some("M/d/yyyyy")
    /// );
    /// assert_eq!(
    ///     DateTime::parse_format_for_opts(FormatOptions::DATETIME_FULL, &en).as_deref(),
    ///     Some("MMMM d, yyyyy at h:m a ZZZ")
    /// );
    /// let gb = LocaleOptions::new().locale("en-GB");
    /// assert_eq!(
    ///     DateTime::parse_format_for_opts(FormatOptions::DATETIME_MED, &gb).as_deref(),
    ///     Some("d MMM yyyyy, H:m")
    /// );
    /// ```
    pub fn parse_format_for_opts(fmt: FormatOptions, loc: &LocaleOptions) -> Option<String> {
        let loc = LocaleConfig::from_options(loc, &ctx()).ok()?;
        Some(
            parse_tokens(&fmt, &loc)
                .into_iter()
                .flatten()
                .map(|token| token.val)
                .collect(),
        )
    }

    /// Luxon `DateTime.expandFormat`: a format string with its macro tokens
    /// replaced by plain tokens for a locale.
    ///
    /// Quotes are not kept, so quoted text does not round-trip (as in
    /// Luxon). Only the first 1024 bytes of the format are used. Locale
    /// options that ask for a calendar that is not built in fall back to
    /// the default locale.
    ///
    /// ```
    /// use xtime::{DateTime, LocaleOptions};
    /// let en = LocaleOptions::new();
    /// assert_eq!(DateTime::expand_format("D", &en), "M/d/yyyyy");
    /// assert_eq!(DateTime::expand_format("yyyy 'at' tt", &en), "yyyy at h:m:s a");
    /// let gb = LocaleOptions::new().locale("en-GB");
    /// assert_eq!(DateTime::expand_format("ff", &gb), "d MMM yyyyy, H:m");
    /// ```
    pub fn expand_format(fmt: &str, loc: &LocaleOptions) -> String {
        let ctx = ctx();
        let loc =
            LocaleConfig::from_options(loc, &ctx).unwrap_or_else(|_| LocaleConfig::from_ctx(&ctx));
        let mut out = String::new();
        for token in tokenize(capped(fmt)) {
            let expansion = if token.literal {
                None
            } else {
                macro_expansion(&token.val, &loc)
            };
            match expansion {
                Some(tokens) => tokens.iter().for_each(|t| out.push_str(&t.val)),
                None => out.push_str(&token.val),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_match_luxon() {
        let p = FormatOptions::DATETIME_HUGE_WITH_SECONDS;
        assert_eq!(p.weekday, Some(TextWidth::Long));
        assert_eq!(p.year, N);
        assert_eq!(p.month, Some(MonthWidth::Long));
        assert_eq!(p.day, N);
        assert_eq!(p.hour, N);
        assert_eq!(p.minute, N);
        assert_eq!(p.second, N);
        assert_eq!(p.time_zone_name, Some(ZoneNameWidth::Long));
        assert_eq!(p.hour_cycle, None);
        assert_eq!(p.era, None);

        let p = FormatOptions::TIME_24_WITH_SHORT_OFFSET;
        assert_eq!(p.hour_cycle, H23);
        assert_eq!((p.hour, p.minute, p.second), (N, N, N));
        assert_eq!(p.time_zone_name, Some(ZoneNameWidth::Short));
        assert_eq!(p.year, None);

        assert_eq!(FormatOptions::DATE_SHORT.month, Some(MonthWidth::Numeric));
        assert_eq!(
            FormatOptions::DATE_MED_WITH_WEEKDAY.weekday,
            Some(TextWidth::Short)
        );
        assert_eq!(
            FormatOptions::DATETIME_MED_WITH_WEEKDAY.weekday,
            Some(TextWidth::Short)
        );
        assert_eq!(
            FormatOptions::DATETIME_FULL.time_zone_name,
            Some(ZoneNameWidth::Short)
        );
        assert_eq!(FormatOptions::DATETIME_SHORT.second, None);
        assert_eq!(
            FormatOptions::TIME_SIMPLE,
            FormatOptions {
                hour: N,
                minute: N,
                ..NONE
            }
        );
    }

    fn pattern(f: FormatOptions) -> String {
        preset_pattern(&f, &LocaleConfig::en_us()).unwrap()
    }

    #[test]
    fn en_us_preset_patterns() {
        assert_eq!(pattern(FormatOptions::DATE_SHORT), "M/d/y");
        assert_eq!(pattern(FormatOptions::DATE_MED), "MMM d, y");
        assert_eq!(
            pattern(FormatOptions::DATE_MED_WITH_WEEKDAY),
            "EEE, MMM d, y"
        );
        assert_eq!(pattern(FormatOptions::DATE_FULL), "MMMM d, y");
        assert_eq!(pattern(FormatOptions::DATE_HUGE), "EEEE, MMMM d, y");
        assert_eq!(pattern(FormatOptions::TIME_SIMPLE), "h:mm a");
        assert_eq!(pattern(FormatOptions::TIME_WITH_SECONDS), "h:mm:ss a");
        assert_eq!(
            pattern(FormatOptions::TIME_WITH_SHORT_OFFSET),
            "h:mm:ss a ZZZZ"
        );
        assert_eq!(
            pattern(FormatOptions::TIME_WITH_LONG_OFFSET),
            "h:mm:ss a ZZZZZ"
        );
        assert_eq!(pattern(FormatOptions::TIME_24_SIMPLE), "HH:mm");
        assert_eq!(pattern(FormatOptions::TIME_24_WITH_SECONDS), "HH:mm:ss");
        assert_eq!(
            pattern(FormatOptions::TIME_24_WITH_SHORT_OFFSET),
            "HH:mm:ss ZZZZ"
        );
        assert_eq!(
            pattern(FormatOptions::TIME_24_WITH_LONG_OFFSET),
            "HH:mm:ss ZZZZZ"
        );
        assert_eq!(pattern(FormatOptions::DATETIME_SHORT), "M/d/y, h:mm a");
        assert_eq!(
            pattern(FormatOptions::DATETIME_SHORT_WITH_SECONDS),
            "M/d/y, h:mm:ss a"
        );
        assert_eq!(pattern(FormatOptions::DATETIME_MED), "MMM d, y, h:mm a");
        assert_eq!(
            pattern(FormatOptions::DATETIME_MED_WITH_SECONDS),
            "MMM d, y, h:mm:ss a"
        );
        assert_eq!(
            pattern(FormatOptions::DATETIME_MED_WITH_WEEKDAY),
            "EEE, MMM d, y, h:mm a"
        );
        assert_eq!(
            pattern(FormatOptions::DATETIME_FULL),
            "MMMM d, y' at 'h:mm a ZZZZ"
        );
        assert_eq!(
            pattern(FormatOptions::DATETIME_FULL_WITH_SECONDS),
            "MMMM d, y' at 'h:mm:ss a ZZZZ"
        );
        assert_eq!(
            pattern(FormatOptions::DATETIME_HUGE),
            "EEEE, MMMM d, y' at 'h:mm a ZZZZZ"
        );
        assert_eq!(
            pattern(FormatOptions::DATETIME_HUGE_WITH_SECONDS),
            "EEEE, MMMM d, y' at 'h:mm:ss a ZZZZZ"
        );
    }

    #[test]
    fn patterns_survive_the_tokenizer() {
        // The serialized pattern splits into the same fields and literals.
        for f in [
            FormatOptions::DATETIME_FULL,
            FormatOptions::DATETIME_HUGE_WITH_SECONDS,
            FormatOptions::DATE_SHORT,
        ] {
            let loc = LocaleConfig::en_us();
            assert_eq!(items_of(&pattern(f)), pattern_items(&f, &loc));
        }
        let mut out = String::new();
        write_literal(&mut out, "o'clock, it's");
        assert_eq!(out, "'o''''clock, it''''s'");
        assert_eq!(items_of(&out), vec![Item::Lit("o'clock, it's".to_string())]);
    }

    #[test]
    fn option_bags_that_are_not_presets() {
        // Defaults: nothing asked for is a numeric date.
        assert_eq!(pattern(NONE), "M/d/y");
        let year_month = FormatOptions {
            year: N,
            month: Some(MonthWidth::Numeric),
            ..NONE
        };
        assert_eq!(pattern(year_month), "M/y");
        let month_day = FormatOptions {
            month: Some(MonthWidth::Long),
            day: N,
            ..NONE
        };
        assert_eq!(pattern(month_day), "MMMM d");
        let year = FormatOptions { year: N, ..NONE };
        assert_eq!(pattern(year), "y");
        let weekday = FormatOptions {
            weekday: Some(TextWidth::Long),
            ..NONE
        };
        assert_eq!(pattern(weekday), "EEEE");
        let two_digit = FormatOptions {
            year: Some(NumWidth::TwoDigit),
            month: Some(MonthWidth::TwoDigit),
            day: Some(NumWidth::TwoDigit),
            hour: Some(NumWidth::TwoDigit),
            minute: Some(NumWidth::TwoDigit),
            ..NONE
        };
        assert_eq!(pattern(two_digit), "MM/dd/yy, hh:mm a");
        let weekday_short_date = FormatOptions {
            weekday: Some(TextWidth::Short),
            ..FormatOptions::DATE_SHORT
        };
        assert_eq!(pattern(weekday_short_date), "EEE, M/d/y");
        let hour = FormatOptions { hour: N, ..NONE };
        assert_eq!(pattern(hour), "h a");
        let hour24 = FormatOptions {
            hour: N,
            hour12: Some(false),
            ..NONE
        };
        assert_eq!(pattern(hour24), "HH");
        let minute_second = FormatOptions {
            minute: N,
            second: N,
            ..NONE
        };
        assert_eq!(pattern(minute_second), "mm:ss");
        let minute = FormatOptions { minute: N, ..NONE };
        assert_eq!(pattern(minute), "m");
        let era = FormatOptions {
            era: Some(TextWidth::Short),
            ..FormatOptions::DATE_FULL
        };
        assert_eq!(pattern(era), "MMMM d, y G");
        let zone_only = FormatOptions {
            time_zone_name: Some(ZoneNameWidth::Short),
            ..NONE
        };
        assert_eq!(pattern(zone_only), "M/d/y, ZZZZ");
        let narrow = FormatOptions {
            month: Some(MonthWidth::Narrow),
            ..FormatOptions::DATE_FULL
        };
        assert_eq!(pattern(narrow), "MMMMM d, y");
    }

    #[test]
    fn join_patterns() {
        let a = || items_of("h:mm");
        let b = || items_of("y");
        let text = |items: Vec<Item>| -> String {
            items
                .iter()
                .map(|item| match item {
                    Item::Lit(text) => text.as_str(),
                    Item::Field { token, .. } => token.as_str(),
                })
                .collect()
        };
        assert_eq!(text(join_items("{1} 'at' {0}", a(), b())), "y at h:mm");
        assert_eq!(text(join_items("{0}, {1}", a(), b())), "h:mm, y");
        // Missing placeholders do not lose a part.
        assert_eq!(text(join_items("", a(), b())), "y h:mm");
        assert_eq!(text(join_items("{0}{0}!", a(), b())), "y h:mm!");
        assert_eq!(text(join_items("{1}{2}{", a(), b())), "y{2}{ h:mm");
    }

    #[test]
    fn macro_tokens_expand_like_luxon() {
        let en = LocaleConfig::en_us();
        let expand = |token: &str| -> String {
            macro_expansion(token, &en)
                .unwrap()
                .iter()
                .map(|t| t.val.as_str())
                .collect()
        };
        // DateTime.expandFormat(token) of Luxon in en-US.
        assert_eq!(expand("D"), "M/d/yyyyy");
        assert_eq!(expand("DD"), "MMM d, yyyyy");
        assert_eq!(expand("DDD"), "MMMM d, yyyyy");
        assert_eq!(expand("DDDD"), "EEEE, MMMM d, yyyyy");
        assert_eq!(expand("t"), "h:m a");
        assert_eq!(expand("tt"), "h:m:s a");
        assert_eq!(expand("ttt"), "h:m:s a ZZZ");
        assert_eq!(expand("tttt"), "h:m:s a ZZZZZ");
        assert_eq!(expand("T"), "H:m");
        assert_eq!(expand("TT"), "H:m:s");
        assert_eq!(expand("TTT"), "H:m:s ZZZ");
        assert_eq!(expand("TTTT"), "H:m:s ZZZZZ");
        assert_eq!(expand("f"), "M/d/yyyyy, h:m a");
        assert_eq!(expand("ff"), "MMM d, yyyyy, h:m a");
        assert_eq!(expand("fff"), "MMMM d, yyyyy at h:m a ZZZ");
        assert_eq!(expand("ffff"), "EEEE, MMMM d, yyyyy at h:m a ZZZZZ");
        assert_eq!(expand("F"), "M/d/yyyyy, h:m:s a");
        assert_eq!(expand("FF"), "MMM d, yyyyy, h:m:s a");
        assert_eq!(expand("FFF"), "MMMM d, yyyyy at h:m:s a ZZZ");
        assert_eq!(expand("FFFF"), "EEEE, MMMM d, yyyyy at h:m:s a ZZZZZ");
        assert_eq!(macro_expansion("yyyy", &en), None);
        assert_eq!(macro_expansion("DDDDD", &en), None);

        // White space becomes the non-literal " " token; other text is a
        // literal.
        let tokens = macro_expansion("fff", &en).unwrap();
        let shape: Vec<(bool, &str)> = tokens.iter().map(|t| (t.literal, t.val.as_str())).collect();
        assert_eq!(
            shape,
            vec![
                (false, "MMMM"),
                (false, " "),
                (false, "d"),
                (true, ", "),
                (false, "yyyyy"),
                (true, " at "),
                (false, "h"),
                (true, ":"),
                (false, "m"),
                (false, " "),
                (false, "a"),
                (false, " "),
                (false, "ZZZ"),
            ]
        );
    }
}
