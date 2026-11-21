// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP3
//! Token formatting of durations: `to_format` (R§4.9).

use super::Duration;
use crate::format::tokens::tokenize;
use crate::limits::MAX_FORMAT_STRING;
use crate::locale::LocaleConfig;
use crate::locale::numbering::NumberingSystem;
use crate::unit::{Unit, UnitSet};
use crate::util::num::{SignDisplay, format_decimal};

/// Options of [`Duration::to_format_with`].
///
/// The fields are public and the struct can be written as a literal, as
/// before; the builder methods are the style of the other option types
/// (`HumanOptions`, `DurationOptions`) and work in a `const`.
///
/// ```
/// use xtime::{DurationFormatOptions, SignMode};
/// let o = DurationFormatOptions::default();
/// assert!(o.floor);
/// assert_eq!(o.sign_mode, SignMode::Negative);
/// const SIGNED: DurationFormatOptions =
///     DurationFormatOptions::new().floor(false).sign_mode(SignMode::All);
/// assert_eq!(SIGNED, DurationFormatOptions { floor: false, sign_mode: SignMode::All });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurationFormatOptions {
    /// Floor every value before printing. Luxon's default is `true`.
    pub floor: bool,
    /// Where minus (and plus) signs are shown.
    pub sign_mode: SignMode,
}

impl DurationFormatOptions {
    /// Luxon's defaults: floored values, a minus sign on negative units.
    ///
    /// ```
    /// assert_eq!(xtime::DurationFormatOptions::new(), xtime::DurationFormatOptions::default());
    /// ```
    pub const fn new() -> Self {
        DurationFormatOptions {
            floor: true,
            sign_mode: SignMode::Negative,
        }
    }

    /// Sets whether every value is floored before printing.
    ///
    /// ```
    /// let o = xtime::DurationFormatOptions::new().floor(false);
    /// assert_eq!(xtime::Duration::from_minutes(90).to_format_with("h", o), "1.5");
    /// ```
    pub const fn floor(mut self, floor: bool) -> Self {
        self.floor = floor;
        self
    }

    /// Sets where signs are shown.
    ///
    /// ```
    /// use xtime::{Duration, DurationFormatOptions, SignMode};
    /// let o = DurationFormatOptions::new().sign_mode(SignMode::All);
    /// assert_eq!(Duration::from_minutes(90).to_format_with("h:mm", o), "+1:+30");
    /// ```
    pub const fn sign_mode(mut self, sign_mode: SignMode) -> Self {
        self.sign_mode = sign_mode;
        self
    }
}

impl Default for DurationFormatOptions {
    fn default() -> Self {
        DurationFormatOptions::new()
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

/// The characters a number is written with besides its digits.
///
/// The two Arabic numbering systems bring their own separators and wrap
/// the sign in a direction mark, as ICU does (for `arab` the mark is the
/// locale's, `LocaleData::arab_signs`); every other system uses the
/// separators of the locale and plain `-` / `+`.
pub(super) struct NumberSymbols {
    /// The decimal separator.
    pub decimal: char,
    /// The grouping separator.
    pub group: String,
    /// The minus sign, with its direction marks.
    pub minus: String,
    /// The plus sign, with its direction marks.
    pub plus: String,
}

/// The number symbols of a locale configuration (see [`NumberSymbols`]).
pub(super) fn number_symbols(loc: &LocaleConfig) -> NumberSymbols {
    // The signs of the `arab` system depend on the locale (French writes
    // U+200F before the plus sign, the others U+061C): `arab_signs`.
    let [arab_minus, arab_plus] = &loc.data().arab_signs;
    let or_default = |own: &'_ str, default: &'static str| -> String {
        if own.is_empty() {
            default.to_string()
        } else {
            own.to_string()
        }
    };
    match loc.numbering_system() {
        NumberingSystem::Arab => NumberSymbols {
            decimal: '\u{66b}',
            group: "\u{66c}".to_string(),
            minus: or_default(arab_minus, "\u{61c}-"),
            plus: or_default(arab_plus, "\u{61c}+"),
        },
        NumberingSystem::Arabext => NumberSymbols {
            decimal: '\u{66b}',
            group: "\u{66c}".to_string(),
            minus: "\u{200e}-\u{200e}".to_string(),
            plus: "\u{200e}+\u{200e}".to_string(),
        },
        _ => NumberSymbols {
            decimal: loc.data().decimal_separator,
            group: loc.data().group_separator.to_string(),
            minus: "-".to_string(),
            plus: "+".to_string(),
        },
    }
}

/// Writes a number as `Intl.NumberFormat` does without grouping: at
/// least `min_int` integer digits, at most `max_frac` fraction digits
/// (rounded half away from zero), in the digits, decimal separator and sign
/// characters of the locale configuration ([`NumberSymbols`]).
pub(super) fn write_number(
    out: &mut String,
    v: f64,
    min_int: usize,
    max_frac: u8,
    sign: SignDisplay,
    loc: &LocaleConfig,
) {
    let NumberSymbols {
        decimal,
        minus,
        plus,
        ..
    } = number_symbols(loc);
    let (minus, plus) = (minus.as_str(), plus.as_str());
    let negative = v.is_sign_negative();
    match sign {
        SignDisplay::Auto => {
            if negative {
                out.push_str(minus);
            }
        }
        SignDisplay::Always => out.push_str(if negative { minus } else { plus }),
        SignDisplay::Never => {}
    }
    format_decimal(
        out,
        v.abs(),
        min_int,
        max_frac,
        SignDisplay::Never,
        &loc.digits(),
        decimal,
    );
}

/// Luxon `tokenToField`: the unit of a format token, by its first letter.
fn token_unit(token: &str) -> Option<Unit> {
    match token.chars().next()? {
        'S' => Some(Unit::Millisecond),
        's' => Some(Unit::Second),
        'm' => Some(Unit::Minute),
        'h' => Some(Unit::Hour),
        'd' => Some(Unit::Day),
        'w' => Some(Unit::Week),
        'M' => Some(Unit::Month),
        'y' => Some(Unit::Year),
        _ => None,
    }
}

/// The longest prefix of `fmt` that fits the format-string cap, cut on a
/// character boundary.
fn capped(fmt: &str) -> &str {
    crate::util::prefix_within(fmt, MAX_FORMAT_STRING)
}

impl Duration {
    /// Luxon `Duration#toFormat`: writes the duration with a format string.
    ///
    /// | Token | Unit |
    /// |---|---|
    /// | `S` | milliseconds |
    /// | `s` | seconds |
    /// | `m` | minutes |
    /// | `h` | hours |
    /// | `d` | days |
    /// | `w` | weeks |
    /// | `M` | months |
    /// | `y` | years |
    ///
    /// - Repeating a token pads with zeros to that width (`hh` gives `01`).
    /// - Text in single quotes is copied; any other character is copied as
    ///   it is.
    /// - The duration is first shifted to exactly the units the format
    ///   names, so `"M"` on one year prints `12`.
    /// - Values are floored (`-1.5` hours prints `-2`); see
    ///   [`DurationFormatOptions::floor`].
    /// - Digits follow the numbering system of the duration.
    ///
    /// Only the first 1024 bytes of the format are used (cut at a
    /// character boundary); the rest is dropped without notice, because
    /// this method cannot fail. Check the length yourself when the format
    /// comes from outside.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().years(1).days(6).seconds(2)).unwrap();
    /// assert_eq!(d.to_format("y d s"), "1 6 2");
    /// assert_eq!(d.to_format("yy dd sss"), "01 06 002");
    /// assert_eq!(d.to_format("M S"), "12 518402000");
    /// assert_eq!(Duration::from_minutes(90).to_format("hh:mm:ss"), "01:30:00");
    /// assert_eq!(Duration::from_days(1).to_format("w d 'days'"), "0 1 days");
    /// ```
    pub fn to_format(&self, fmt: &str) -> String {
        self.to_format_with(fmt, DurationFormatOptions::default())
    }

    /// [`Duration::to_format`] with options.
    ///
    /// - `floor: false` prints fractions, rounded to at most three digits.
    /// - [`SignMode::All`] puts a plus or minus sign on every unit.
    /// - [`SignMode::NegativeLargestOnly`] puts the minus sign of a negative
    ///   duration on its largest unit only (`-1:30`, and `-0:30` when that
    ///   unit is zero).
    ///
    /// ```
    /// use xtime::{Duration, DurationFormatOptions, DurationObject, SignMode};
    /// let d = Duration::from_object(DurationObject::new().hours(1.5)).unwrap();
    /// assert_eq!(d.to_format("h"), "1");
    /// let o = DurationFormatOptions { floor: false, ..Default::default() };
    /// assert_eq!(d.to_format_with("h", o), "1.5");
    ///
    /// let d = Duration::from_object(DurationObject::new().minutes(-1).seconds(-30)).unwrap();
    /// assert_eq!(d.to_format("m:ss"), "-1:-30");
    /// let o = DurationFormatOptions { sign_mode: SignMode::NegativeLargestOnly, ..Default::default() };
    /// assert_eq!(d.to_format_with("m:ss", o), "-1:30");
    /// let o = DurationFormatOptions { sign_mode: SignMode::All, ..Default::default() };
    /// assert_eq!(d.negate().to_format_with("m:ss", o), "+1:+30");
    /// ```
    pub fn to_format_with(&self, fmt: &str, o: DurationFormatOptions) -> String {
        let tokens = tokenize(capped(fmt));
        let units = tokens
            .iter()
            .filter(|t| !t.literal)
            .filter_map(|t| token_unit(&t.val))
            .fold(UnitSet::EMPTY, UnitSet::with);
        let collapsed = self.shift_to(units);
        let is_negative = collapsed.to_millis() < 0.0;
        // `shift_to` builds its result largest unit first.
        let largest = units.iter().next();
        let largest_only = o.sign_mode == SignMode::NegativeLargestOnly;

        let mut out = String::with_capacity(fmt.len());
        for token in &tokens {
            let unit = if token.literal {
                None
            } else {
                token_unit(&token.val)
            };
            let Some(unit) = unit else {
                out.push_str(&token.val);
                continue;
            };
            let is_largest = Some(unit) == largest;
            let sign = if largest_only && !is_largest {
                SignDisplay::Never
            } else if o.sign_mode == SignMode::All {
                SignDisplay::Always
            } else {
                SignDisplay::Auto
            };
            let mut value = collapsed.get(unit);
            if is_negative && largest_only {
                if !is_largest {
                    value = -value;
                } else if value == 0.0 && !crate::settings::release372() {
                    // Keeps the minus sign on a largest unit that is zero
                    // (master; the published release prints `0`).
                    value = -0.0;
                }
            }
            if o.floor {
                value = value.floor();
            }
            write_number(
                &mut out,
                value,
                token.val.chars().count(),
                3,
                sign,
                self.loc(),
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_units() {
        assert_eq!(token_unit("SSS"), Some(Unit::Millisecond));
        assert_eq!(token_unit("s"), Some(Unit::Second));
        assert_eq!(token_unit("mm"), Some(Unit::Minute));
        assert_eq!(token_unit("h"), Some(Unit::Hour));
        assert_eq!(token_unit("d"), Some(Unit::Day));
        assert_eq!(token_unit("w"), Some(Unit::Week));
        assert_eq!(token_unit("M"), Some(Unit::Month));
        assert_eq!(token_unit("yyyy"), Some(Unit::Year));
        for other in ["q", "Q", "x", ":", "", "D", "H", "Y", "W"] {
            assert_eq!(token_unit(other), None, "{other}");
        }
    }

    #[test]
    fn format_cap_cuts_on_a_character_boundary() {
        assert_eq!(capped("h:mm"), "h:mm");
        let exact = "h".repeat(MAX_FORMAT_STRING);
        assert_eq!(capped(&exact).len(), MAX_FORMAT_STRING);
        let long = "h".repeat(MAX_FORMAT_STRING + 10);
        assert_eq!(capped(&long).len(), MAX_FORMAT_STRING);
        // 'é' is two bytes: an odd cap cannot split it.
        let wide = format!("h{}", "é".repeat(MAX_FORMAT_STRING));
        let cut = capped(&wide);
        assert!(cut.len() <= MAX_FORMAT_STRING);
        assert!(cut.len() >= MAX_FORMAT_STRING - 1);
        assert!(cut.ends_with('é'));
    }

    #[test]
    fn numbers_in_arabic_systems_use_icu_symbols() {
        let loc = |ns| {
            let mut loc = LocaleConfig::en_us();
            loc.numbering = Some(ns);
            loc
        };
        let fmt = |v: f64, sign, ns| {
            let mut s = String::new();
            write_number(&mut s, v, 1, 3, sign, &loc(ns));
            s
        };
        use NumberingSystem::{Arab, Arabext, Latn};
        assert_eq!(
            fmt(-1.5, SignDisplay::Auto, Arab),
            "\u{61c}-\u{661}\u{66b}\u{665}"
        );
        assert_eq!(
            fmt(1.5, SignDisplay::Always, Arab),
            "\u{61c}+\u{661}\u{66b}\u{665}"
        );
        assert_eq!(
            fmt(-1.5, SignDisplay::Auto, Arabext),
            "\u{200e}-\u{200e}\u{6f1}\u{66b}\u{6f5}"
        );
        assert_eq!(fmt(-1.5, SignDisplay::Auto, Latn), "-1.5");
        assert_eq!(fmt(-1.5, SignDisplay::Never, Latn), "1.5");
        assert_eq!(fmt(-0.0, SignDisplay::Auto, Latn), "-0");
        assert_eq!(fmt(0.0, SignDisplay::Always, Latn), "+0");
    }
}
