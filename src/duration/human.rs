// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP3
//! Human-readable durations: `to_human` (R§4.10).
//!
//! Unit and list patterns come from the locale data (`LocaleData::units`,
//! `LocaleData::lists`). A locale without them (an empty pattern) falls
//! back to the built-in English patterns below, which are the en-US
//! patterns of CLDR.

use super::Duration;
use super::format::{NumberSymbols, number_symbols};
use crate::locale::plural::plural_category;
use crate::locale::{ListPattern, LocaleConfig, PluralCategory, PluralForms, PluralRule};
use crate::unit::Unit;
use crate::util::num::{SignDisplay as PlainSign, digit_char, format_decimal};

/// English unit patterns `[long, short, narrow]` × `[one, other]`, in
/// `Unit` order (quarters are never printed).
const ENGLISH_UNITS: [[[&str; 2]; 3]; 9] = [
    [
        ["{0} year", "{0} years"],
        ["{0} yr", "{0} yrs"],
        ["{0}y", "{0}y"],
    ],
    [
        ["{0} quarter", "{0} quarters"],
        ["{0} qtr", "{0} qtrs"],
        ["{0}q", "{0}q"],
    ],
    [
        ["{0} month", "{0} months"],
        ["{0} mth", "{0} mths"],
        ["{0}m", "{0}m"],
    ],
    [
        ["{0} week", "{0} weeks"],
        ["{0} wk", "{0} wks"],
        ["{0}w", "{0}w"],
    ],
    [
        ["{0} day", "{0} days"],
        ["{0} day", "{0} days"],
        ["{0}d", "{0}d"],
    ],
    [
        ["{0} hour", "{0} hours"],
        ["{0} hr", "{0} hr"],
        ["{0}h", "{0}h"],
    ],
    [
        ["{0} minute", "{0} minutes"],
        ["{0} min", "{0} min"],
        ["{0}m", "{0}m"],
    ],
    [
        ["{0} second", "{0} seconds"],
        ["{0} sec", "{0} sec"],
        ["{0}s", "{0}s"],
    ],
    [
        ["{0} millisecond", "{0} milliseconds"],
        ["{0} ms", "{0} ms"],
        ["{0}ms", "{0}ms"],
    ],
];

const ASCII_DIGITS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

/// English list patterns `[long, short, narrow]` × `[pair, start, middle,
/// end]`.
const ENGLISH_LISTS: [[&str; 4]; 3] = [
    ["{0} and {1}", "{0}, {1}", "{0}, {1}", "{0}, and {1}"],
    ["{0} & {1}", "{0}, {1}", "{0}, {1}", "{0}, & {1}"],
    ["{0}, {1}", "{0}, {1}", "{0}, {1}", "{0}, {1}"],
];

/// English list patterns of the type `disjunction`.
const ENGLISH_OR_LISTS: [[&str; 4]; 3] = [["{0} or {1}", "{0}, {1}", "{0}, {1}", "{0}, or {1}"]; 3];

/// English list patterns of the type `unit`.
const ENGLISH_UNIT_LISTS: [[&str; 4]; 3] = [["{0}, {1}"; 4], ["{0}, {1}"; 4], ["{0} {1}"; 4]];

/// What kind of list the units form (`Intl.ListFormat` `type`).
///
/// ```
/// use xtime::{Duration, DurationObject, HumanOptions, ListStyle, ListType};
/// let d = Duration::from_object(DurationObject::new().hours(1).minutes(2)).unwrap();
/// let or = HumanOptions::new().list_type(ListType::Disjunction);
/// assert_eq!(d.to_human_with(&or), "1 hour or 2 minutes");
/// let unit = HumanOptions::new().list_type(ListType::Unit).list_style(ListStyle::Narrow);
/// assert_eq!(d.to_human_with(&unit), "1 hour 2 minutes");
/// assert_eq!(ListType::default(), ListType::Conjunction);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ListType {
    /// `1 day, 2 hours, and 3 minutes`. Luxon's default.
    #[default]
    Conjunction,
    /// `1 day, 2 hours, or 3 minutes`
    Disjunction,
    /// `1 day, 2 hours, 3 minutes`: a list of measurements.
    Unit,
}

/// When a number carries its sign (`Intl.NumberFormat` `signDisplay`).
///
/// ```
/// use xtime::{Duration, HumanOptions, SignDisplay};
/// let d = Duration::from_hours(3);
/// let always = HumanOptions::new().sign_display(SignDisplay::Always);
/// assert_eq!(d.to_human_with(&always), "+3 hours");
/// assert_eq!(SignDisplay::default(), SignDisplay::Auto);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum SignDisplay {
    /// A minus sign on negative values, negative zero included. Luxon's
    /// (and `Intl`'s) default.
    #[default]
    Auto,
    /// A plus or minus sign on every value.
    Always,
    /// No sign.
    Never,
    /// A plus or minus sign on every value that does not print as zero.
    ExceptZero,
    /// A minus sign on negative values that do not print as zero.
    Negative,
}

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
    pub(crate) list_type: ListType,
    pub(crate) unit_display: UnitDisplay,
    pub(crate) show_zeros: bool,
    pub(crate) maximum_fraction_digits: Option<u8>,
    pub(crate) minimum_fraction_digits: u8,
    pub(crate) use_grouping: bool,
    pub(crate) sign_display: SignDisplay,
}

impl Default for HumanOptions {
    /// Luxon's defaults: narrow list, long units, zero units shown.
    fn default() -> Self {
        HumanOptions {
            list_style: ListStyle::Narrow,
            list_type: ListType::Conjunction,
            unit_display: UnitDisplay::Long,
            show_zeros: true,
            maximum_fraction_digits: None,
            minimum_fraction_digits: 0,
            use_grouping: false,
            sign_display: SignDisplay::Auto,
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

    /// The kind of list the units form (`Intl.ListFormat` `type`;
    /// default: a conjunction).
    ///
    /// ```
    /// let _ = xtime::HumanOptions::new().list_type(xtime::ListType::Disjunction);
    /// ```
    #[must_use]
    pub fn list_type(mut self, list_type: ListType) -> Self {
        self.list_type = list_type;
        self
    }

    /// The smallest number of fraction digits printed (default 0):
    /// `1.50 hours` with 2. When it is larger than the maximum, the
    /// maximum is raised to it. At most 100 are used.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, HumanOptions};
    /// let d = Duration::from_object(DurationObject::new().hours(1.5)).unwrap();
    /// let two = HumanOptions::new().minimum_fraction_digits(2);
    /// assert_eq!(d.to_human_with(&two), "1.50 hours");
    /// ```
    #[must_use]
    pub fn minimum_fraction_digits(mut self, digits: u8) -> Self {
        self.minimum_fraction_digits = digits;
        self
    }

    /// Whether the integer digits are grouped (`Intl.NumberFormat`
    /// `useGrouping: true`; default `false`, as in Luxon): `1,234 hours`.
    ///
    /// ```
    /// use xtime::{Duration, HumanOptions};
    /// let d = Duration::from_hours(1234);
    /// assert_eq!(d.to_human(), "1234 hours");
    /// assert_eq!(d.to_human_with(&HumanOptions::new().use_grouping(true)), "1,234 hours");
    /// ```
    #[must_use]
    pub fn use_grouping(mut self, on: bool) -> Self {
        self.use_grouping = on;
        self
    }

    /// When a number carries its sign (`Intl.NumberFormat` `signDisplay`).
    ///
    /// ```
    /// let _ = xtime::HumanOptions::new().sign_display(xtime::SignDisplay::ExceptZero);
    /// ```
    #[must_use]
    pub fn sign_display(mut self, sign: SignDisplay) -> Self {
        self.sign_display = sign;
        self
    }
}

impl ListStyle {
    /// Position in `LocaleData::lists`.
    fn index(self) -> usize {
        match self {
            ListStyle::Long => 0,
            ListStyle::Short => 1,
            ListStyle::Narrow => 2,
        }
    }
}

impl UnitDisplay {
    /// Position in the width arrays of `UnitData`.
    fn index(self) -> usize {
        match self {
            UnitDisplay::Long => 0,
            UnitDisplay::Short => 1,
            UnitDisplay::Narrow => 2,
        }
    }
}

/// Fills `{0}` and `{1}` of a CLDR pattern, each at most once. Inserted
/// text is not scanned again, and a repeated placeholder is dropped, so the
/// output of a list of n items grows by at most one pattern per item
/// whatever the locale data says.
fn fill(pattern: &str, args: [&str; 2]) -> String {
    let [first, second] = args;
    crate::util::fill_pattern(pattern, first, second)
}

/// The pattern of a plural category; a missing category uses `other`.
fn plural_form(forms: &PluralForms, category: PluralCategory) -> &str {
    let specific = match category {
        PluralCategory::Zero => forms.zero.as_deref(),
        PluralCategory::One => forms.one.as_deref(),
        PluralCategory::Two => forms.two.as_deref(),
        PluralCategory::Few => forms.few.as_deref(),
        PluralCategory::Many => forms.many.as_deref(),
        PluralCategory::Other => None,
    };
    specific.unwrap_or(&forms.other)
}

/// The number of one unit as `Intl.NumberFormat` writes it with the
/// options of `to_human`, and the same number in plain ASCII without its
/// sign (it decides the plural form: 1.0004 prints as `1` and is singular).
fn human_number(value: f64, o: &HumanOptions, loc: &LocaleConfig) -> (String, String) {
    // More fraction digits than an f64 holds change nothing.
    let min_frac = o.minimum_fraction_digits.min(100);
    let max_frac = o.maximum_fraction_digits.unwrap_or(3).max(min_frac);
    let mut plain = String::new();
    format_decimal(
        &mut plain,
        value.abs(),
        1,
        max_frac,
        PlainSign::Never,
        &ASCII_DIGITS,
        '.',
    );
    if !value.is_finite() {
        return (plain.clone(), plain);
    }
    let shown_frac = plain.split_once('.').map_or(0, |(_, frac)| frac.len());
    if shown_frac < usize::from(min_frac) {
        if shown_frac == 0 {
            plain.push('.');
        }
        // At most 100 zeros.
        for _ in shown_frac..usize::from(min_frac) {
            plain.push('0');
        }
    }
    let is_zero = plain.bytes().all(|b| b == b'0' || b == b'.');
    let negative = value.is_sign_negative();
    let NumberSymbols {
        decimal,
        group,
        minus,
        plus,
    } = number_symbols(loc);
    let sign: &str = match o.sign_display {
        SignDisplay::Auto if negative => &minus,
        SignDisplay::Always if negative => &minus,
        SignDisplay::Always => &plus,
        SignDisplay::ExceptZero if is_zero => "",
        SignDisplay::ExceptZero if negative => &minus,
        SignDisplay::ExceptZero => &plus,
        SignDisplay::Negative if negative && !is_zero => &minus,
        SignDisplay::Auto | SignDisplay::Never | SignDisplay::Negative => "",
    };
    let digits = loc.digits();
    let (int_part, frac_part) = plain.split_once('.').unwrap_or((&plain, ""));
    let mut out = String::with_capacity(plain.len().saturating_add(16));
    out.push_str(sign);
    let len = int_part.len();
    for (i, b) in int_part.bytes().enumerate() {
        // `useGrouping: true` groups every number, also where the locale
        // would leave a four-digit number alone. `i < len`.
        if o.use_grouping && i > 0 && len.saturating_sub(i) % 3 == 0 {
            out.push_str(&group);
        }
        out.push(digit_char(&digits, b.wrapping_sub(b'0')));
    }
    if !frac_part.is_empty() {
        out.push(decimal);
        for b in frac_part.bytes() {
            out.push(digit_char(&digits, b.wrapping_sub(b'0')));
        }
    }
    (out, plain)
}

/// `Intl.ListFormat` with the four CLDR patterns
/// `[pair, start, middle, end]`.
fn join_list(parts: &[String], patterns: [&str; 4]) -> String {
    let [pair, start, middle, end] = patterns;
    match parts {
        [] => String::new(),
        [only] => only.clone(),
        [a, b] => fill(pair, [a, b]),
        [first, inner @ .., before_last, last] => {
            let mut acc = fill(end, [before_last, last]);
            for item in inner.iter().rev() {
                acc = fill(middle, [item, &acc]);
            }
            fill(start, [first, &acc])
        }
    }
}

impl Duration {
    /// Luxon `Duration#toHuman`: `1 day, 5 hours, 6 minutes`.
    ///
    /// Every unit that is set is printed, largest first, zero units
    /// included; nothing is normalized. Quarters are folded into months.
    /// Numbers have at most three fraction digits and no grouping, and use
    /// the numbering system of the duration ([`HumanOptions`] changes the
    /// fraction digits, the grouping, the sign and the kind of list). Unit names and the list
    /// pattern come from the duration's locale; a locale that has none uses
    /// English. An empty duration gives an empty string.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().months(1).weeks(0).hours(5).minutes(6)).unwrap();
    /// assert_eq!(d.to_human(), "1 month, 0 weeks, 5 hours, 6 minutes");
    /// let d = Duration::from_object(DurationObject::new().quarters(2).months(1)).unwrap();
    /// assert_eq!(d.to_human(), "7 months");
    /// ```
    pub fn to_human(&self) -> String {
        self.to_human_with(&HumanOptions::default())
    }

    /// [`Duration::to_human`] with options.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, HumanOptions, ListStyle, UnitDisplay};
    /// let d = Duration::from_object(DurationObject::new().months(1).weeks(0).hours(5).minutes(6)).unwrap();
    /// let long = HumanOptions::new().list_style(ListStyle::Long);
    /// assert_eq!(d.to_human_with(&long), "1 month, 0 weeks, 5 hours, and 6 minutes");
    /// let no_zeros = HumanOptions::new().show_zeros(false);
    /// assert_eq!(d.to_human_with(&no_zeros), "1 month, 5 hours, 6 minutes");
    /// let narrow = HumanOptions::new().unit_display(UnitDisplay::Narrow);
    /// assert_eq!(d.to_human_with(&narrow), "1m, 0w, 5h, 6m");
    /// ```
    ///
    /// Known differences from `Intl` at the edges of the number range: for
    /// a value of 1e19 or more, ICU picks the plural form from an
    /// overflowed integer (French `…an` where the rule says `…ans`); xtime
    /// applies the rule to the value. And for values with more than 15
    /// significant digits the review found four cases in 4 000 where the
    /// last fraction digit differs from ICU.
    ///
    /// Of the options Luxon passes on to `Intl.NumberFormat` and
    /// `Intl.ListFormat`, these are offered: `listStyle`, `type`,
    /// `unitDisplay`, `maximumFractionDigits`, `minimumFractionDigits`,
    /// `useGrouping` (on or off) and `signDisplay`. The others (`notation`,
    /// `roundingMode`, significant digits, …) are not.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject, HumanOptions, ListType, SignDisplay};
    /// let d = Duration::from_object(DurationObject::new().hours(1234).minutes(-2.5)).unwrap();
    /// let opts = HumanOptions::new()
    ///     .list_type(ListType::Disjunction)
    ///     .use_grouping(true)
    ///     .minimum_fraction_digits(1)
    ///     .sign_display(SignDisplay::Always);
    /// assert_eq!(d.to_human_with(&opts), "+1,234.0 hours or -2.5 minutes");
    /// ```
    pub fn to_human_with(&self, o: &HumanOptions) -> String {
        let loc = self.loc();
        let data = loc.data();
        let width = o.unit_display.index();

        let mut parts: Vec<String> = Vec::with_capacity(Unit::ALL.len());
        for unit in Unit::ALL {
            if unit == Unit::Quarter {
                continue;
            }
            let mut value = self.raw(unit);
            if unit == Unit::Month {
                if let Some(quarters) = self.raw(Unit::Quarter).filter(|q| *q != 0.0) {
                    let months = quarters * self.matrix().conv(Unit::Quarter, Unit::Month);
                    value = Some((value.unwrap_or(0.0) + months).clamp(f64::MIN, f64::MAX));
                }
            }
            let Some(value) = value else {
                continue;
            };
            if value == 0.0 && !o.show_zeros {
                continue;
            }

            let (number, plain) = human_number(value, o, loc);
            let forms = data
                .units
                .units
                .get(unit.index())
                .and_then(|widths| widths.get(width))
                .filter(|forms| !forms.other.is_empty());
            let pattern = match forms {
                Some(forms) => {
                    let shown = plain.parse::<f64>().unwrap_or(value.abs());
                    // A number written with fraction digits (`1.0`) is
                    // never the singular in these two rules, also when the
                    // digits are zeros.
                    let fraction_shown = plain.contains('.');
                    let category = match data.plural {
                        PluralRule::OneOther | PluralRule::Slavic if fraction_shown => {
                            PluralCategory::Other
                        }
                        rule => plural_category(rule, shown),
                    };
                    plural_form(forms, category)
                }
                None => ENGLISH_UNITS
                    .get(unit.index())
                    .and_then(|widths| widths.get(width))
                    .and_then(|forms| forms.get(usize::from(plain != "1")))
                    .copied()
                    .unwrap_or("{0}"),
            };
            parts.push(fill(pattern, [&number, ""]));
        }

        let style = o.list_style.index();
        let (lists, english) = match o.list_type {
            ListType::Conjunction => (&data.lists, &ENGLISH_LISTS),
            ListType::Disjunction => (&data.lists_or, &ENGLISH_OR_LISTS),
            ListType::Unit => (&data.lists_unit, &ENGLISH_UNIT_LISTS),
        };
        let from_locale = lists
            .get(style)
            .filter(|p: &&ListPattern| !p.pair.is_empty());
        let patterns: [&str; 4] = match from_locale {
            Some(p) => [&p.pair, &p.start, &p.middle, &p.end],
            None => english.get(style).copied().unwrap_or(["{0}, {1}"; 4]),
        };
        join_list(&parts, patterns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_fill() {
        assert_eq!(fill("{0} and {1}", ["a", "b"]), "a and b");
        assert_eq!(fill("{1}, {0}", ["a", "b"]), "b, a");
        assert_eq!(fill("{0}{0}", ["{1}", "x"]), "{1}");
        assert_eq!(fill("no placeholder", ["a", "b"]), "no placeholder");
        assert_eq!(fill("{2} {x} { {0", ["a", "b"]), "{2} {x} { {0");
        assert_eq!(fill("", ["a", "b"]), "");
        assert_eq!(fill("é{0}é", ["ü", ""]), "éüé");
    }

    #[test]
    fn list_join() {
        let items = |n: usize| -> Vec<String> { (1..=n).map(|i| i.to_string()).collect() };
        let long = ENGLISH_LISTS[0];
        assert_eq!(join_list(&items(0), long), "");
        assert_eq!(join_list(&items(1), long), "1");
        assert_eq!(join_list(&items(2), long), "1 and 2");
        assert_eq!(join_list(&items(3), long), "1, 2, and 3");
        assert_eq!(join_list(&items(5), long), "1, 2, 3, 4, and 5");
        assert_eq!(join_list(&items(4), ENGLISH_LISTS[1]), "1, 2, 3, & 4");
        assert_eq!(join_list(&items(4), ENGLISH_LISTS[2]), "1, 2, 3, 4");
        let odd = ["{0}+{1}", "<{0};{1}", "{0}|{1}", "{0}>{1}"];
        assert_eq!(join_list(&items(4), odd), "<1;2|3>4");
    }

    #[test]
    fn plural_forms() {
        let forms = PluralForms {
            zero: None,
            one: Some("{0} day".into()),
            two: None,
            few: None,
            many: None,
            other: "{0} days".into(),
        };
        assert_eq!(plural_form(&forms, PluralCategory::One), "{0} day");
        assert_eq!(plural_form(&forms, PluralCategory::Other), "{0} days");
        assert_eq!(plural_form(&forms, PluralCategory::Few), "{0} days");
    }
}
