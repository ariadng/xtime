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
            return out;
        }
    }
    dt.zone()
        .offset_name(dt.ts(), format, &loc.locale)
        .unwrap_or_default()
}

/// The typed parts of `dt` formatted with an option bag in a locale.
pub(crate) fn format_parts(
    dt: &DateTime,
    fmt: &FormatOptions,
    loc: &LocaleConfig,
) -> Vec<FormatPart> {
    let mode = Mode {
        allow_z: false,
        intl: true,
        // `hour12` wins over `hour_cycle`, as in `Intl`.
        hour_cycle: if fmt.hour12.is_some() {
            None
        } else {
            fmt.hour_cycle
        },
    };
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

/// The parts joined into one string.
fn join(parts: &[FormatPart]) -> String {
    parts.iter().map(|part| part.value.as_str()).collect()
}

impl DateTime {
    /// Luxon `toLocaleString`: formats with a preset or any option bag in
    /// the value's locale, for example
    /// `dt.to_locale_string(FormatOptions::DATE_FULL)`.
    ///
    /// - The 22 presets print what `Intl.DateTimeFormat` prints for the
    ///   built-in locales. Any other option bag is fitted to the closest
    ///   preset pattern of the locale: fields that were not asked for are
    ///   removed and the others are set to the requested width.
    /// - An option bag without any date or time field prints a numeric
    ///   date.
    /// - Digits follow the numbering system; the Buddhist and Minguo
    ///   output calendars change the year and add their era.
    /// - Zone names are those of [`DateTime::offset_name_short`] and
    ///   [`DateTime::offset_name_long`], except that a fixed offset of
    ///   whole hours prints as `GMT+3`, as in Luxon.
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
