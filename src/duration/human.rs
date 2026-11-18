// OWNER: WP3
//! Human-readable durations: `to_human` (R§4.10).
//!
//! Unit and list patterns come from the locale data (`LocaleData::units`,
//! `LocaleData::lists`). A locale without them (an empty pattern) falls
//! back to the built-in English patterns below, which are the en-US
//! patterns of CLDR.

use super::Duration;
use super::format::write_number;
use crate::locale::plural::plural_category;
use crate::locale::{ListPattern, PluralCategory, PluralForms};
use crate::unit::Unit;
use crate::util::num::{SignDisplay, format_decimal};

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

/// Fills `{0}` and `{1}` of a CLDR pattern. Inserted text is not scanned
/// again, and a placeholder without an argument is dropped.
fn fill(pattern: &str, args: [&str; 2]) -> String {
    let [first, second] = args;
    let mut out = String::with_capacity(
        pattern
            .len()
            .saturating_add(first.len())
            .saturating_add(second.len()),
    );
    let mut rest = pattern;
    // Every round consumes at least the three bytes of a placeholder.
    while let Some(at) = rest.find('{') {
        let (before, tail) = rest.split_at_checked(at).unwrap_or((rest, ""));
        out.push_str(before);
        if let Some(after) = tail.strip_prefix("{0}") {
            out.push_str(first);
            rest = after;
        } else if let Some(after) = tail.strip_prefix("{1}") {
            out.push_str(second);
            rest = after;
        } else {
            out.push('{');
            rest = tail.strip_prefix('{').unwrap_or("");
        }
    }
    out.push_str(rest);
    out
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

/// `Intl.ListFormat` (type conjunction) with the four CLDR patterns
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
    /// the numbering system of the duration. Unit names and the list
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
    pub fn to_human_with(&self, o: &HumanOptions) -> String {
        let loc = self.loc();
        let data = loc.data();
        let max_frac = o.maximum_fraction_digits.unwrap_or(3);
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

            let mut number = String::new();
            write_number(&mut number, value, 1, max_frac, SignDisplay::Auto, loc);

            // The number as printed, in ASCII: it decides the plural form
            // (1.0004 prints as "1" and is singular).
            let mut plain = String::new();
            format_decimal(
                &mut plain,
                value.abs(),
                1,
                max_frac,
                SignDisplay::Never,
                &ASCII_DIGITS,
                '.',
            );
            let forms = data
                .units
                .units
                .get(unit.index())
                .and_then(|widths| widths.get(width))
                .filter(|forms| !forms.other.is_empty());
            let pattern = match forms {
                Some(forms) => {
                    let shown = plain.parse::<f64>().unwrap_or(value.abs());
                    plural_form(forms, plural_category(data.plural, shown))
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
        let from_locale = data
            .lists
            .get(style)
            .filter(|p: &&ListPattern| !p.pair.is_empty());
        let patterns: [&str; 4] = match from_locale {
            Some(p) => [&p.pair, &p.start, &p.middle, &p.end],
            None => ENGLISH_LISTS.get(style).copied().unwrap_or(["{0}, {1}"; 4]),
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
        assert_eq!(fill("{0}{0}", ["{1}", "x"]), "{1}{1}");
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
