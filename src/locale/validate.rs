//! Checks on locale data handed to `Locale::register`.
//!
//! Registered data is written into output as it is, and its patterns are
//! filled with other text. So before a locale is accepted every string is
//! capped, control characters are refused, and every pattern must have the
//! placeholders its use expects, each at most once. A pattern that repeats
//! a placeholder is how a small locale file turns into a huge output.
#![deny(clippy::arithmetic_side_effects)]

use super::{CalendarData, ListPattern, LocaleData, PluralForms, PresetPatterns, S, Widths};
use crate::error::{Error, Result};
use crate::limits::{MAX_LOCALE_DATA, MAX_LOCALE_STRING};

/// Most entries of a skeleton or range table of a registered locale.
const MAX_TABLE_ENTRIES: usize = 4096;

/// What placeholders a string may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// Plain text or a token pattern; braces are not looked at.
    Text,
    /// A unit or relative-time pattern: `{0}` at most once, no other brace.
    Number,
    /// A list pattern: `{0}` and `{1}` exactly once each, no other brace.
    Pair,
    /// A date-time join pattern in token syntax: `{0}` and `{1}` at most
    /// once each.
    Join,
}

fn invalid(what: &str, why: &str) -> Error {
    Error::InvalidArgument(format!("Invalid locale data: {what} {why}"))
}

/// Counts `{0}` and `{1}`; `None` when the text has any other brace.
fn placeholders(text: &str) -> Option<(usize, usize)> {
    let mut zero = 0usize;
    let mut one = 0usize;
    let mut rest = text;
    // Every round consumes at least one byte.
    while let Some(at) = rest.find(['{', '}']) {
        let tail = rest.get(at..).unwrap_or("");
        if let Some(after) = tail.strip_prefix("{0}") {
            zero = zero.saturating_add(1);
            rest = after;
        } else {
            rest = tail.strip_prefix("{1}")?;
            one = one.saturating_add(1);
        }
    }
    Some((zero, one))
}

/// Running state of one validation.
struct Checker {
    /// Bytes of every string seen so far.
    total: usize,
}

impl Checker {
    fn text(&mut self, what: &str, text: &str, shape: Shape) -> Result<()> {
        if text.len() > MAX_LOCALE_STRING {
            return Err(invalid(what, "is longer than 256 bytes"));
        }
        self.total = self.total.saturating_add(text.len());
        if self.total > MAX_LOCALE_DATA {
            return Err(invalid(
                "the locale",
                "holds more than 65536 bytes of text (counted for the Gregorian tables and for each calendar)",
            ));
        }
        if text.chars().any(char::is_control) {
            return Err(invalid(what, "contains a control character"));
        }
        let ok = match shape {
            Shape::Text => true,
            Shape::Number => matches!(placeholders(text), Some((0 | 1, 0))),
            Shape::Pair => placeholders(text) == Some((1, 1)),
            Shape::Join => text.matches("{0}").count() <= 1 && text.matches("{1}").count() <= 1,
        };
        if ok {
            Ok(())
        } else {
            Err(invalid(
                what,
                match shape {
                    Shape::Pair => "must hold {0} and {1} exactly once each and no other brace",
                    Shape::Join => "must not repeat {0} or {1}",
                    _ => "may hold {0} once and no other brace",
                },
            ))
        }
    }

    fn widths<const N: usize>(&mut self, what: &str, widths: &Widths<N>) -> Result<()> {
        for name in widths
            .long
            .iter()
            .chain(widths.short.iter())
            .chain(widths.narrow.iter())
        {
            self.text(what, name, Shape::Text)?;
        }
        Ok(())
    }

    fn forms(&mut self, what: &str, forms: &PluralForms) -> Result<()> {
        let optional = [&forms.zero, &forms.one, &forms.two, &forms.few, &forms.many];
        for form in optional.into_iter().flatten() {
            self.text(what, form, Shape::Number)?;
        }
        self.text(what, &forms.other, Shape::Number)
    }

    fn list(&mut self, list: &ListPattern) -> Result<()> {
        for pattern in [&list.pair, &list.start, &list.middle, &list.end] {
            self.text("a list pattern", pattern, Shape::Pair)?;
        }
        Ok(())
    }
}

/// Accepts locale data that is safe to format with: see the module text.
/// The tag is checked by the caller.
pub(super) fn validate(data: &LocaleData) -> Result<()> {
    let mut c = Checker { total: 0 };
    c.widths("a month name", &data.months.format)?;
    c.widths("a month name", &data.months.standalone)?;
    c.widths("a weekday name", &data.weekdays.format)?;
    c.widths("a weekday name", &data.weekdays.standalone)?;
    for name in &data.meridiems {
        c.text("a meridiem", name, Shape::Text)?;
    }
    for name in data.eras.iter().flatten() {
        c.text("an era name", name, Shape::Text)?;
    }
    if data.decimal_separator.is_control() {
        return Err(invalid("the decimal separator", "is a control character"));
    }
    c.text("the group separator", &data.group_separator, Shape::Text)?;

    c.patterns(&data.patterns)?;

    for table in [&data.relative.future, &data.relative.past] {
        for forms in table.iter().flatten() {
            c.forms("a relative-time pattern", forms)?;
        }
    }
    for word in data.relative.auto.iter().flatten().flatten().flatten() {
        c.text("a relative-time word", word, Shape::Text)?;
    }
    for forms in data.units.units.iter().flatten() {
        c.forms("a unit pattern", forms)?;
    }
    for list in data
        .lists
        .iter()
        .chain(&data.lists_or)
        .chain(&data.lists_unit)
    {
        c.list(list)?;
    }

    c.skeletons(&data.date_skeletons)?;
    c.skeletons(&data.time_skeletons)?;
    c.ranges(&data.range_patterns)?;
    for word in data.two_day_words.iter().flatten().flatten() {
        c.text("a relative-time word", word, Shape::Text)?;
    }
    for sign in &data.arab_signs {
        c.text("a sign", sign, Shape::Text)?;
    }
    let calendars = &data.calendars;
    for calendar in [&calendars.islamic, &calendars.buddhist, &calendars.roc]
        .into_iter()
        .flatten()
    {
        // Each calendar has the text budget of the Gregorian tables.
        Checker { total: 0 }.calendar(calendar)?;
    }
    Ok(())
}

impl Checker {
    fn patterns(&mut self, p: &PresetPatterns) -> Result<()> {
        let c = self;
        for pattern in [
            &p.date_short,
            &p.date_med,
            &p.date_med_with_weekday,
            &p.date_full,
            &p.date_huge,
            &p.time_simple,
            &p.time_with_seconds,
            &p.time_24_simple,
            &p.time_24_with_seconds,
            &p.time_12_simple,
            &p.time_12_with_seconds,
            &p.time_with_seconds_zoned,
            &p.time_24_with_seconds_zoned,
            &p.datetime_med_with_weekday,
            &p.range_separator,
        ] {
            c.text("a preset pattern", pattern, Shape::Text)?;
        }
        for pattern in [
            &p.zone_join,
            &p.datetime_join_short,
            &p.datetime_join_med,
            &p.datetime_join_full,
            &p.datetime_join_huge,
        ] {
            c.text("a join pattern", pattern, Shape::Join)?;
        }
        Ok(())
    }

    fn skeletons(&mut self, table: &[(S, S)]) -> Result<()> {
        if table.len() > MAX_TABLE_ENTRIES {
            return Err(invalid("a skeleton table", "holds more than 4096 entries"));
        }
        for (skeleton, pattern) in table {
            self.text("a skeleton", skeleton, Shape::Text)?;
            self.text("a skeleton pattern", pattern, Shape::Text)?;
        }
        Ok(())
    }

    fn ranges(&mut self, table: &[(S, [S; 3])]) -> Result<()> {
        if table.len() > MAX_TABLE_ENTRIES {
            return Err(invalid("the range table", "holds more than 4096 entries"));
        }
        for (key, pieces) in table {
            self.text("a range key", key, Shape::Text)?;
            for piece in pieces {
                self.text("a range pattern", piece, Shape::Text)?;
            }
        }
        Ok(())
    }

    /// The tables of one output calendar: the same checks as for the
    /// Gregorian tables.
    fn calendar(&mut self, data: &CalendarData) -> Result<()> {
        self.widths("a month name", &data.months.format)?;
        self.widths("a month name", &data.months.standalone)?;
        self.widths("a weekday name", &data.weekdays.format)?;
        self.widths("a weekday name", &data.weekdays.standalone)?;
        for name in data.eras.iter().flatten() {
            self.text("an era name", name, Shape::Text)?;
        }
        self.patterns(&data.patterns)?;
        self.skeletons(&data.date_skeletons)?;
        self.skeletons(&data.time_skeletons)?;
        self.ranges(&data.range_patterns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::Locale;

    fn base() -> LocaleData {
        let mut data = Locale::resolve("en-US").data().clone();
        data.tag = "x1".into();
        data
    }

    #[test]
    fn every_built_in_locale_passes() {
        for tag in crate::locale::available_tags() {
            let locale = Locale::resolve(&tag);
            assert!(validate(locale.data()).is_ok(), "{tag}");
        }
    }

    #[test]
    fn placeholder_counts() {
        assert_eq!(placeholders("{0} and {1}"), Some((1, 1)));
        assert_eq!(placeholders("{0}{0}{1}"), Some((2, 1)));
        assert_eq!(placeholders("plain"), Some((0, 0)));
        assert_eq!(placeholders("{2}"), None);
        assert_eq!(placeholders("{0"), None);
        assert_eq!(placeholders("0}"), None);
        assert_eq!(placeholders("{"), None);
    }

    #[test]
    fn repeated_and_malformed_placeholders_are_refused() {
        // C3: the pattern that grew `to_human` output exponentially.
        for bad in [
            "{0} {1}{1}",
            "{0}{0} {1}",
            "{0}",
            "{1}",
            "",
            "{0} {1} {2}",
            "{0} {1} {",
        ] {
            let mut data = base();
            data.lists[0].middle = bad.to_string().into();
            assert!(validate(&data).is_err(), "{bad:?}");
        }
        for bad in ["{0}{0} d", "{1} d", "{0} {x}"] {
            let mut data = base();
            data.units.units[0][0].other = bad.to_string().into();
            assert!(validate(&data).is_err(), "{bad:?}");
            let mut data = base();
            data.relative.future[0][0].one = Some(bad.to_string().into());
            assert!(validate(&data).is_err(), "{bad:?}");
        }
        for bad in ["{0}{0} {1}", "{1}, {0}{1}"] {
            let mut data = base();
            data.patterns.datetime_join_med = bad.to_string().into();
            assert!(validate(&data).is_err(), "{bad:?}");
        }
        let mut data = base();
        data.patterns.datetime_join_med = "".into();
        data.units.units[0][0].other = "years".into();
        assert!(validate(&data).is_ok());
    }

    #[test]
    fn sizes_and_control_characters_are_refused() {
        let mut data = base();
        data.months.format.long[0] = "x".repeat(MAX_LOCALE_STRING).into();
        assert!(validate(&data).is_ok());
        data.months.format.long[0] = "x".repeat(MAX_LOCALE_STRING + 1).into();
        assert!(validate(&data).is_err());

        // Every string within its cap, the sum over the total cap.
        let mut data = base();
        let long = "x".repeat(MAX_LOCALE_STRING);
        for table in [&mut data.relative.future, &mut data.relative.past] {
            for forms in table.iter_mut().flatten() {
                forms.zero = Some(long.clone().into());
                forms.one = Some(long.clone().into());
                forms.two = Some(long.clone().into());
                forms.few = Some(long.clone().into());
                forms.many = Some(long.clone().into());
                forms.other = long.clone().into();
            }
        }
        let err = validate(&data).unwrap_err();
        assert!(err.to_string().contains("65536"), "{err}");

        for bad in ["a\0b", "a\nb", "\u{1b}[31m", "\u{85}"] {
            let mut data = base();
            data.meridiems[0] = bad.to_string().into();
            assert!(validate(&data).is_err(), "{bad:?}");
        }
        let mut data = base();
        data.decimal_separator = '\0';
        assert!(validate(&data).is_err());
        // The tables added to `LocaleData` later are checked the same way.
        let mut data = base();
        data.date_skeletons = vec![("y".into(), "y\u{1b}".into())].into();
        assert!(validate(&data).is_err());
        let mut data = base();
        data.range_patterns = vec![("y/y".into(), ["y".into(), "\0".into(), "".into()])].into();
        assert!(validate(&data).is_err());
        let mut data = base();
        data.two_day_words[0][0] = Some("a\nb".into());
        assert!(validate(&data).is_err());
        let mut data = base();
        data.arab_signs[1] = "x".repeat(MAX_LOCALE_STRING + 1).into();
        assert!(validate(&data).is_err());
        let mut data = base();
        data.time_skeletons = vec![("j".into(), "h a".into()); MAX_TABLE_ENTRIES + 1].into();
        assert!(validate(&data).is_err());
        let mut data = base();
        data.time_skeletons = vec![("j".into(), "h a".into())].into();
        data.date_skeletons = Vec::new().into();
        data.range_patterns = Vec::new().into();
        assert!(validate(&data).is_ok());
        // Bidirectional marks are format characters, not controls.
        let mut data = base();
        data.patterns.date_short = "d\u{200f}/M\u{200f}/y".into();
        assert!(validate(&data).is_ok());
    }
}
