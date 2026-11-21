// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP4
//! `to_locale_string`, `to_locale_parts` and the skeleton best-fit
//! (R§5.13).

use super::datetime::{Mode, write_token};
use super::presets::{Item, pattern_items};
use crate::datetime::DateTime;
use crate::error::Result;
use crate::locale::LocaleConfig;
use crate::options::{FormatOptions, FormatOverrides, FormatPart, OffsetNameFormat, PartKind};
use crate::settings::ctx;
use crate::zone::Zone as _;
use std::fmt::Write as _;

/// The zone name `Intl.DateTimeFormat` prints for `dt` under Luxon's rules.
///
/// - A fixed offset of whole hours from −12 to +14, other than zero, is
///   formatted by Luxon through `Etc/GMT∓h`, which ICU names `GMT+3`
///   (short) or `GMT+03:00` (long).
/// - Every other zone prints its own offset name: `UTC`, `UTC+5:30`, `EDT`.
pub(crate) fn intl_zone_name(
    dt: &DateTime,
    format: OffsetNameFormat,
    loc: &LocaleConfig,
) -> String {
    let offset = dt.offset_seconds();
    if dt.zone().as_fixed().is_some() && offset != 0 && offset % 3600 == 0 {
        let hours = offset / 3600;
        if (-12..=14).contains(&hours) {
            let sign = if hours < 0 { '-' } else { '+' };
            let magnitude = hours.unsigned_abs();
            let mut out = String::from("GMT");
            out.push(sign);
            // Writing to a String cannot fail.
            let _ = match format {
                OffsetNameFormat::Short => write!(out, "{magnitude}"),
                OffsetNameFormat::Long => write!(out, "{magnitude:02}:00"),
            };
            return localize_digits(&out, loc);
        }
    }
    let name = dt
        .zone()
        .offset_name(dt.ts(), format, &loc.locale)
        .unwrap_or_default();
    localize_digits(&name, loc)
}

/// `text` with its ASCII digits in the numbering system of `loc`
/// (`GMT-११` with `deva`), as `Intl` writes the digits of an offset name.
fn localize_digits(text: &str, loc: &LocaleConfig) -> String {
    let digits = loc.digits();
    if digits.first() == Some(&'0') {
        return text.to_string();
    }
    text.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) if c.is_ascii_digit() => digits
                .get(usize::try_from(d).unwrap_or(0))
                .copied()
                .unwrap_or(c),
            _ => c,
        })
        .collect()
}

/// The mode of `to_locale_string` for an option bag.
fn intl_mode(fmt: &FormatOptions) -> Mode {
    Mode {
        allow_z: false,
        intl: true,
        // `hour12` wins over `hour_cycle`, as in `Intl`.
        hour_cycle: if fmt.hour12.is_some() {
            None
        } else {
            fmt.hour_cycle
        },
    }
}

/// The text of `dt` under a stored pattern (a piece of a range pattern),
/// formatted the way the option bag `fmt` is. Literal text is copied as
/// it is.
pub(crate) fn format_pattern(
    dt: &DateTime,
    pattern: &str,
    fmt: &FormatOptions,
    loc: &LocaleConfig,
) -> String {
    let mode = intl_mode(fmt);
    let mut out = String::new();
    for item in super::presets::items_of(pattern) {
        match item {
            Item::Lit(text) => out.push_str(&text),
            Item::Field { token, .. } => {
                if !write_token(&mut out, dt, &token, loc, mode) {
                    out.push_str(&token);
                }
            }
        }
    }
    out
}

/// The typed parts of `dt` formatted with an option bag in a locale.
pub(crate) fn format_parts(
    dt: &DateTime,
    fmt: &FormatOptions,
    loc: &LocaleConfig,
) -> Vec<FormatPart> {
    let mode = intl_mode(fmt);
    let items = pattern_items(fmt, loc);
    let mut parts: Vec<FormatPart> = Vec::with_capacity(items.len());
    for item in &items {
        let (kind, value) = match item {
            Item::Lit(text) => (PartKind::Literal, text.clone()),
            Item::Field { kind, token } => {
                let mut value = String::new();
                if !write_token(&mut value, dt, token, loc, mode) {
                    value.push_str(token);
                }
                (*kind, value)
            }
        };
        match parts.last_mut() {
            Some(last) if kind == PartKind::Literal && last.kind == PartKind::Literal => {
                last.value.push_str(&value);
            }
            _ => parts.push(FormatPart { kind, value }),
        }
    }
    parts
}

/// The parts joined into one string, as `Intl.DateTimeFormat#format`
/// prints it: V8 writes a plain space where the parts have a narrow
/// no-break space (U+202F, inside the Spanish `a. m.` for example).
pub(crate) fn join(parts: &[FormatPart]) -> String {
    parts
        .iter()
        .flat_map(|part| part.value.chars())
        .map(|c| if c == '\u{202f}' { ' ' } else { c })
        .collect()
}

impl DateTime {
    /// Luxon `toLocaleString`: formats with a preset or any option bag in
    /// the value's locale, for example
    /// `dt.to_locale_string(FormatOptions::DATE_FULL)`.
    ///
    /// What is exact and what is an approximation:
    ///
    /// - The 22 presets print what `Intl.DateTimeFormat` prints for the
    ///   built-in locales (Gregorian calendar; zone names apart).
    /// - Every other option bag is split into its date fields and its time
    ///   fields. Each half is looked up in the locale's skeleton tables
    ///   ([`crate::LocaleData::date_skeletons`],
    ///   [`crate::LocaleData::time_skeletons`]), which the built-in locales
    ///   carry for every combination of era, year, month, day and weekday
    ///   and of hour, minute, second, hour cycle and zone name that `Intl`
    ///   (ICU 78) answers with a plain pattern. Those print what `Intl`
    ///   prints: `13 Uhr`, `6.8.`, `2014年`, `Wed 6 Aug`.
    /// - A request that is in no table (always the case for a registered
    ///   locale without tables) is fitted to the closest preset pattern:
    ///   fields that were not asked for are removed and the others are
    ///   set to the requested width. That is an approximation of ICU's
    ///   skeleton matching, not a copy of it.
    /// - `tests/format_vectors/bags.tsv` lists, for a sample of several
    ///   thousand bags in every built-in locale and output calendar, what
    ///   `Intl` prints; xtime prints the same for every one of them.
    /// - An option bag without any date or time field prints a numeric
    ///   date.
    /// - Digits follow the numbering system, also inside a zone name such
    ///   as `GMT+5:30`.
    /// - An output calendar ([`crate::Calendar`]: Buddhist, Minguo and the
    ///   five Islamic ones) prints its own year, month and day, with the
    ///   month and era names and the patterns the locale has for that
    ///   calendar ([`crate::LocaleData::calendars`]): `Shaw. 10, 1435 AH`,
    ///   `9 Syawal 1435 H`, `6 août 2557 E. B.`. The dates are ICU's: its
    ///   five Islamic rules, and for the Buddhist and Minguo calendars the
    ///   Julian calendar before 15 October 1582. A registered locale
    ///   without tables for the calendar prints the English names with
    ///   its Gregorian pattern and the era after the year.
    /// - Zone names are those of [`DateTime::offset_name_short`] and
    ///   [`DateTime::offset_name_long`], except that a fixed offset of
    ///   whole hours prints as `GMT+3`, as in Luxon.
    /// - Spaces are plain spaces, also where the locale data has a narrow
    ///   no-break space (as `Intl.DateTimeFormat#format` in V8).
    ///
    /// ```
    /// use xtime::{DateTime, FormatOptions};
    /// let dt = DateTime::utc(1983, 10, 14, 13, 30, 23, 0).unwrap();
    /// assert_eq!(dt.to_locale_string(FormatOptions::DATE_SHORT), "10/14/1983");
    /// assert_eq!(dt.to_locale_string(FormatOptions::DATE_HUGE), "Friday, October 14, 1983");
    /// assert_eq!(dt.to_locale_string(FormatOptions::TIME_WITH_SECONDS), "1:30:23 PM");
    /// assert_eq!(
    ///     dt.to_locale_string(FormatOptions::DATETIME_FULL),
    ///     "October 14, 1983 at 1:30 PM UTC"
    /// );
    /// let gb = dt.set_locale("en-GB");
    /// assert_eq!(gb.to_locale_string(FormatOptions::DATETIME_MED), "14 Oct 1983, 13:30");
    /// ```
    pub fn to_locale_string(&self, fmt: FormatOptions) -> String {
        join(&format_parts(self, &fmt, self.loc()))
    }

    /// [`DateTime::to_locale_string`] with a locale, numbering system or
    /// output calendar for this call only. Fails only when the locale tag
    /// asks for a calendar that is not built in.
    ///
    /// ```
    /// use xtime::{Calendar, DateTime, FormatOptions, FormatOverrides};
    /// let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 0).unwrap();
    /// let gb = FormatOverrides::new().locale("en-GB");
    /// assert_eq!(
    ///     dt.to_locale_string_with(FormatOptions::DATE_FULL, &gb).unwrap(),
    ///     "6 August 2014"
    /// );
    /// let buddhist = FormatOverrides::new().output_calendar(Calendar::Buddhist);
    /// assert_eq!(
    ///     dt.to_locale_string_with(FormatOptions::DATE_SHORT, &buddhist).unwrap(),
    ///     "8/6/2557 BE"
    /// );
    /// let islamic = FormatOverrides::new().output_calendar(Calendar::IslamicUmalqura);
    /// assert_eq!(
    ///     dt.to_locale_string_with(FormatOptions::DATE_MED, &islamic).unwrap(),
    ///     "Shaw. 10, 1435 AH"
    /// );
    /// ```
    pub fn to_locale_string_with(&self, fmt: FormatOptions, o: &FormatOverrides) -> Result<String> {
        let loc = self.loc().merged(&o.loc, &ctx())?;
        Ok(join(&format_parts(self, &fmt, &loc)))
    }

    /// Luxon `toLocaleParts`: like [`DateTime::to_locale_string`], split
    /// into typed parts.
    ///
    /// ```
    /// use xtime::{DateTime, FormatOptions, PartKind};
    /// let dt = DateTime::utc_ymd(2014, 8, 6).unwrap();
    /// let parts = dt.to_locale_parts(FormatOptions::DATE_SHORT);
    /// let shape: Vec<(PartKind, &str)> = parts.iter().map(|p| (p.kind, p.value.as_str())).collect();
    /// assert_eq!(
    ///     shape,
    ///     vec![
    ///         (PartKind::Month, "8"),
    ///         (PartKind::Literal, "/"),
    ///         (PartKind::Day, "6"),
    ///         (PartKind::Literal, "/"),
    ///         (PartKind::Year, "2014"),
    ///     ]
    /// );
    /// ```
    pub fn to_locale_parts(&self, fmt: FormatOptions) -> Vec<FormatPart> {
        format_parts(self, &fmt, self.loc())
    }
}
