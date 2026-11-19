// OWNER: WP6
//! `Interval::to_locale_string`: a small model of `Intl` `formatRange`.

use super::Interval;
use crate::datetime::DateTime;
use crate::format::locale_string::format_parts;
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
    let pattern: &str = &loc.data().patterns.datetime_join_med;
    let usable = pattern.contains("{0}") && pattern.contains("{1}") && !pattern.contains('\'');
    let pattern = if usable { pattern } else { DEFAULT_GLUE };
    // One pass, each placeholder once: neither text is scanned again.
    crate::util::fill_pattern(pattern, times, date)
}

/// The range text of two values that are in the same zone.
fn format_range(
    start: &DateTime,
    end: &DateTime,
    fmt: &FormatOptions,
    loc: &LocaleConfig,
) -> String {
    let separator: &str = &loc.data().patterns.range_separator;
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
    /// xtime implements the common shapes of `formatRange`, not CLDR's
    /// full interval patterns:
    ///
    /// - Endpoints that print the same give one value: `11/7/2022`.
    /// - Times on the same day print the date once, and a shared AM/PM
    ///   marker and zone name once when there are no seconds:
    ///   `5:00 – 7:00 PM`, `Nov 7, 2022, 5:00 – 7:00 PM`.
    /// - A time-only format across different days gains the numeric date:
    ///   `11/7/2022, 9:00 AM – 11/8/2022, 9:00 AM`.
    /// - Everything else is `A – B` with both endpoints in full:
    ///   `November 7, 2022 – November 8, 2022`, where `Intl` would shorten
    ///   to `November 7 – 8, 2022`.
    ///
    /// The separator is the locale's range separator (an en dash between
    /// thin spaces, U+2009, in most locales).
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
