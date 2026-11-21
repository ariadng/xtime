// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP6
//! `Interval::to_locale_string`: a small model of `Intl` `formatRange`.

use super::Interval;
use crate::datetime::DateTime;
use crate::format::datetime::output_date;
use crate::format::locale_string::{format_parts, format_pattern};
use crate::format::presets::{date_skeleton, time_skeleton};
use crate::locale::LocaleConfig;
use crate::options::{FormatOptions, FormatPart, MonthWidth, NumWidth, PartKind};

/// The range separator used when a locale has none (registered locales
/// may leave it empty): an en dash between thin spaces, as in CLDR's root
/// locale.
const DEFAULT_SEPARATOR: &str = "\u{2009}\u{2013}\u{2009}";

/// The glue between a date and a time range when the locale has no usable
/// pattern.
const DEFAULT_GLUE: &str = "{1}, {0}";

fn join(parts: &[FormatPart]) -> String {
    parts.iter().map(|part| part.value.as_str()).collect()
}

/// The parts of one endpoint inside a range. CLDR's patterns put a narrow
/// no-break space (U+202F) before the day period; `Intl` prints it in
/// ranges (in a single value, browsers and Node replace it with a plain
/// space, which is what `DateTime::to_locale_string` prints).
fn range_parts(dt: &DateTime, fmt: &FormatOptions, loc: &LocaleConfig) -> Vec<FormatPart> {
    let mut parts = format_parts(dt, fmt, loc);
    let mut day_period_follows = false;
    for part in parts.iter_mut().rev() {
        if day_period_follows && part.kind == PartKind::Literal && part.value == " " {
            part.value = "\u{202f}".to_string();
        }
        day_period_follows = part.kind == PartKind::DayPeriod;
    }
    parts
}

fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

/// Removes from the end of `a` the day period and zone name it shares with
/// `b`, so that `5:00 PM UTC` – `7:00 PM UTC` prints as
/// `5:00 – 7:00 PM UTC`.
fn strip_shared_tail(a: &mut Vec<FormatPart>, b: &[FormatPart]) {
    let mut seen = 0usize;
    let mut drop = 0usize;
    for (pa, pb) in a.iter().rev().zip(b.iter().rev()) {
        if pa != pb {
            break;
        }
        // `seen` counts parts of `a`: it cannot exceed its length.
        match pa.kind {
            PartKind::DayPeriod | PartKind::TimeZoneName => {
                seen = seen.saturating_add(1);
                drop = seen;
            }
            PartKind::Literal if is_blank(&pa.value) => seen = seen.saturating_add(1),
            _ => break,
        }
    }
    if drop == 0 {
        return;
    }
    a.truncate(a.len().saturating_sub(drop));
    while a
        .last()
        .is_some_and(|p| p.kind == PartKind::Literal && is_blank(&p.value))
    {
        a.pop();
    }
}

/// `date` and `times` joined with the locale's date-time pattern
/// (`{1}, {0}` in most locales).
fn glue(loc: &LocaleConfig, date: &str, times: &str) -> String {
    let pattern: &str = &loc.patterns().datetime_join_med;
    let usable = pattern.contains("{0}") && pattern.contains("{1}") && !pattern.contains('\'');
    let pattern = if usable { pattern } else { DEFAULT_GLUE };
    // One pass, each placeholder once: neither text is scanned again.
    crate::util::fill_pattern(pattern, times, date)
}

/// The greatest field in which two values of one zone differ: `y`, `M`,
/// `d`, `a` (AM or PM), `h`, `m` or `s`; `None` when they agree down to
/// the second.
fn greatest_difference(start: &DateTime, end: &DateTime, loc: &LocaleConfig) -> Option<char> {
    let (a, b) = (start.civil(), end.civil());
    // The date fields are those of the output calendar; the first one
    // tells the two Minguo eras apart, which share their year numbers.
    let date = |dt: &DateTime, c: &crate::math::Civil| match output_date(dt, loc) {
        Some(d) => {
            let republic = loc.calendar == Some(crate::locale::Calendar::Roc) && c.year >= 1912;
            (republic, d.year, i64::from(d.month), d.day)
        }
        None => (
            false,
            i64::from(c.year),
            i64::from(c.month),
            i64::from(c.day),
        ),
    };
    let (da, db) = (date(start, a), date(end, b));
    let year_differs = (da.0, da.1) != (db.0, db.1);
    let pairs = [
        ('y', i64::from(year_differs), 0),
        ('M', da.2, db.2),
        ('d', da.3, db.3),
        ('a', i64::from(a.hour >= 12), i64::from(b.hour >= 12)),
        ('h', i64::from(a.hour), i64::from(b.hour)),
        ('m', i64::from(a.minute), i64::from(b.minute)),
        ('s', i64::from(a.second), i64::from(b.second)),
    ];
    pairs
        .into_iter()
        .find(|(_, x, y)| x != y)
        .map(|(field, _, _)| field)
}

/// The range under the locale's range pattern for this option bag and
/// this pair of values, when it has one (`LocaleData::range_patterns`).
fn pattern_range(
    start: &DateTime,
    end: &DateTime,
    fmt: &FormatOptions,
    loc: &LocaleConfig,
) -> Option<String> {
    let table = loc.range_patterns();
    // The patterns are those of the output calendar; a locale without
    // tables for it has none that fit.
    if table.is_empty() || (loc.other_calendar().is_some() && loc.calendar_data().is_none()) {
        return None;
    }
    let field = greatest_difference(start, end, loc)?;
    let mut key = date_skeleton(fmt, true);
    key.push_str(&time_skeleton(fmt, true, true));
    key.push('/');
    key.push(field);
    let [before, last, after] = table.find(&key)?;
    // A zone name that is written once must be the name of both ends.
    if fmt.time_zone_name.is_some() && start.offset_seconds() != end.offset_seconds() {
        return None;
    }
    let mut out = format_pattern(start, before, fmt, loc);
    out.push_str(&format_pattern(end, last, fmt, loc));
    out.push_str(&format_pattern(start, after, fmt, loc));
    Some(out)
}

/// The range text of two values that are in the same zone.
fn format_range(
    start: &DateTime,
    end: &DateTime,
    fmt: &FormatOptions,
    loc: &LocaleConfig,
) -> String {
    let separator: &str = &loc.patterns().range_separator;
    let separator = if separator.is_empty() {
        DEFAULT_SEPARATOR
    } else {
        separator
    };
    let has_date =
        fmt.weekday.is_some() || fmt.year.is_some() || fmt.month.is_some() || fmt.day.is_some();
    let has_time = fmt.hour.is_some() || fmt.minute.is_some() || fmt.second.is_some();
    let same_day =
        (start.year(), start.month(), start.day()) == (end.year(), end.month(), end.day());

    if has_time && !has_date && !same_day {
        // Times on different days: `formatRange` adds the numeric date.
        if let Some(range) = pattern_range(start, end, fmt, loc) {
            return range;
        }
        let mut dated = *fmt;
        dated.year = Some(NumWidth::Numeric);
        dated.month = Some(MonthWidth::Numeric);
        dated.day = Some(NumWidth::Numeric);
        let a = join(&range_parts(start, &dated, loc));
        let b = join(&range_parts(end, &dated, loc));
        return format!("{a}{separator}{b}");
    }

    let a = join(&format_parts(start, fmt, loc));
    let b = join(&format_parts(end, fmt, loc));
    // Nothing that is shown differs: one value, as `formatRange` prints.
    if a == b {
        return a;
    }
    if let Some(range) = pattern_range(start, end, fmt, loc) {
        return range;
    }

    if has_time && same_day {
        // Same day: the date once, then the two times.
        let mut time_only = *fmt;
        time_only.weekday = None;
        time_only.era = None;
        time_only.year = None;
        time_only.month = None;
        time_only.day = None;
        let mut from = range_parts(start, &time_only, loc);
        let to = range_parts(end, &time_only, loc);
        if fmt.second.is_none() {
            strip_shared_tail(&mut from, &to);
        }
        let times = format!("{}{separator}{}", join(&from), join(&to));
        if !has_date {
            return times;
        }
        let mut date_only = *fmt;
        date_only.hour = None;
        date_only.minute = None;
        date_only.second = None;
        date_only.time_zone_name = None;
        let date = join(&format_parts(start, &date_only, loc));
        return glue(loc, &date, &times);
    }

    let a = join(&range_parts(start, fmt, loc));
    let b = join(&range_parts(end, fmt, loc));
    format!("{a}{separator}{b}")
}

impl Interval {
    /// Luxon `toLocaleString`: the interval as a range in the start's
    /// locale and zone (the end is shown in the start's zone, as
    /// `Intl.DateTimeFormat#formatRange` does).
    ///
    /// How the range is built:
    ///
    /// - Endpoints that print the same give one value: `11/7/2022`.
    /// - The locale's range pattern for this format and for the greatest
    ///   field in which the two ends differ
    ///   ([`crate::LocaleData::range_patterns`]). The built-in locales
    ///   have the patterns of `Intl` (ICU 78) for the 22 presets and a few
    ///   shorter requests: `5:00 – 7:00 PM`, `17:00–19:00` (British
    ///   English), `17:00–19:00 Uhr` (German), `Nov 7 – 9, 2022`,
    ///   `07.–08.11.2022`, `Nov 7, 2022, 5:00 – 7:00 PM`, and for times on
    ///   different days `11/7/2022, 9:00 AM – 11/8/2022, 9:00 AM`.
    /// - Without a pattern (another option bag, a registered locale
    ///   without range patterns, a Buddhist or Minguo output calendar):
    ///   times on the same day print the date once and a shared AM/PM
    ///   marker once, and everything else is `A – B` with both endpoints
    ///   in full and the locale's range separator (an en dash between thin
    ///   spaces, U+2009, in most locales).
    ///
    /// Against `Intl.DateTimeFormat#formatRange` on 6 000 random ranges
    /// in UTC over 16 presets and the ten built-in locales, 96.8 % are
    /// equal. What differs is the zone name: `Intl` prints `Coordinated
    /// Universal Time` (translated) for a long name where xtime prints
    /// `UTC`, and inside a range it shortens a long name (`EST`, `GMT-5`)
    /// where xtime keeps it. `tests/interval_vectors/ranges.tsv` lists
    /// the sampled cases.
    ///
    /// ```
    /// use xtime::{DateTime, FormatOptions, Interval};
    /// let a = DateTime::utc(2022, 11, 7, 17, 0, 0, 0).unwrap();
    /// let b = DateTime::utc(2022, 11, 7, 19, 0, 0, 0).unwrap();
    /// let c = DateTime::utc(2022, 11, 8, 9, 0, 0, 0).unwrap();
    /// let evening = Interval::from_date_times(&a, &b).unwrap();
    /// assert_eq!(evening.to_locale_string(FormatOptions::DATE_SHORT), "11/7/2022");
    /// assert_eq!(
    ///     evening.to_locale_string(FormatOptions::TIME_24_SIMPLE),
    ///     "17:00\u{2009}–\u{2009}19:00"
    /// );
    /// let days = Interval::from_date_times(&a, &c).unwrap();
    /// assert_eq!(
    ///     days.to_locale_string(FormatOptions::DATE_SHORT),
    ///     "11/7/2022\u{2009}–\u{2009}11/8/2022"
    /// );
    /// ```
    pub fn to_locale_string(&self, fmt: FormatOptions) -> String {
        let start = self.start();
        let end = self.end().to_zone(start.zone());
        format_range(start, &end, &fmt, start.loc())
    }
}
