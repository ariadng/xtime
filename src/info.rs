// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP6
//! `Info`: static queries about zones and locales (R§6.2).

use crate::datetime::DateTime;
use crate::error::Result;
use crate::format::presets::{Item, pattern_items};
use crate::locale::{LocaleConfig, Widths};
use crate::options::{FormatOptions, LocaleOptions, MonthWidth, NumWidth, PartKind, TextWidth};
use crate::settings::ctx;
use crate::unit::DateObject;
use crate::util::num::pad_int;
use crate::zone::{IanaZone, TimeZone, ToZone, TzSource, Zone as _};

/// Most zone names [`Info::available_zones`] returns.
const MAX_LISTED_ZONES: usize = 2048;

/// Luxon's `Info`: static queries. A namespace; it cannot be constructed.
pub struct Info {
    _not_constructible: (),
}

/// What the build supports (Luxon `Info.features()`).
///
/// ```
/// let f = xtime::Features { relative: true, locale_week: true, embedded_tzdb: false, system_tzdb: false };
/// assert!(f.relative);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Features {
    /// Relative-time formatting is available (always `true`).
    pub relative: bool,
    /// Locale week data is available (always `true`).
    pub locale_week: bool,
    /// The embedded time zone database is compiled in.
    pub embedded_tzdb: bool,
    /// A system zoneinfo directory was found. Always `false` while the tz
    /// source is `TzSource::Embedded`, which looks at no directory and no
    /// environment variable.
    pub system_tzdb: bool,
}

/// The locale configuration of an option bag (Luxon `Locale.create`). An
/// option bag that cannot be honoured (a locale tag asking for a calendar
/// that is not built in) falls back to the defaults.
fn config(loc: &LocaleOptions) -> LocaleConfig {
    let ctx = ctx();
    LocaleConfig::from_options(loc, &ctx).unwrap_or_else(|_| LocaleConfig::from_ctx(&ctx))
}

/// The primary language subtag of a tag.
fn language(tag: &str) -> &str {
    tag.split('-').next().unwrap_or(tag)
}

/// `true` when the locale's data is for the given language.
fn is_language(loc: &LocaleConfig, lang: &str) -> bool {
    language(&loc.data().tag).eq_ignore_ascii_case(lang)
}

/// `true` when Luxon answers from its built-in English tables instead of
/// `Intl`: an `en` or `en-US` locale with Latin digits.
fn uses_english_tables(loc: &LocaleConfig) -> bool {
    let tag = loc.locale.tag();
    let english = tag.eq_ignore_ascii_case("en")
        || tag.eq_ignore_ascii_case("en-US")
        || loc.data().tag.eq_ignore_ascii_case("en-US");
    english && loc.digits() == ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9']
}

/// The digits `Intl` prints for a numeric month inside a day-and-month
/// date (`{month, day}`), which is where Luxon reads the "format" form
/// from. ICU answers that request with the locale's day-month pattern,
/// and the pattern, not the request, decides the padding: `dd/MM` in
/// British English, French, Italian, Portuguese and Russian, `d/M` in
/// Spanish (also when two digits are asked for).
///
/// The width is read from the locale's own data: the month token of what
/// `to_locale_string` uses for `{month, day: numeric}` (the skeleton
/// tables, else the short date pattern cut down to month and day). So a
/// registered locale gets the padding of its patterns, not a guess.
///
/// With another output calendar the same holds for the month on its own
/// (`with_day` unset): British English prints `01` there.
fn format_month_width(loc: &LocaleConfig, two_digit: bool, with_day: bool) -> usize {
    if uses_english_tables(loc) && loc.other_calendar().is_none() {
        return if two_digit { 2 } else { 1 };
    }
    let mut bag = FormatOptions::new().month(if two_digit {
        MonthWidth::TwoDigit
    } else {
        MonthWidth::Numeric
    });
    if with_day {
        bag = bag.day(NumWidth::Numeric);
    }
    let token_width = pattern_items(&bag, loc)
        .into_iter()
        .find_map(|item| match item {
            Item::Field {
                kind: PartKind::Month,
                token,
            } => Some(token.len()),
            _ => None,
        });
    match token_width {
        Some(width @ (1 | 2)) => width,
        _ if two_digit => 2,
        _ => 1,
    }
}

/// The twelve numeric months.
fn numeric_months(loc: &LocaleConfig, width: usize) -> Vec<String> {
    let digits = loc.digits();
    // Japanese month "names" are the number with its counter (Luxon takes
    // the whole formatted string for `ja`).
    let suffix = if is_language(loc, "ja") { "月" } else { "" };
    (1..=12i64)
        .map(|m| {
            let mut out = String::new();
            pad_int(&mut out, m, width, &digits);
            out.push_str(suffix);
            out
        })
        .collect()
}

fn names<const N: usize>(names: &[crate::locale::S; N]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn months_of(length: MonthWidth, loc: &LocaleOptions, format: bool) -> Vec<String> {
    let mut config = config(loc);
    // Luxon's `Info.months` defaults `outputCalendar` to `"gregory"`: the
    // default output calendar of the settings does not apply here, only a
    // calendar in the options or in the locale tag does.
    if loc.output_calendar.is_none() {
        config.calendar = crate::locale::parse_locale_tag(config.locale.tag())
            .ok()
            .and_then(|parsed| parsed.calendar)
            .and_then(|name| name.parse().ok());
    }
    months_for(&config, length, format)
}

/// The twelve months of a locale configuration (Luxon `Locale#months`).
pub(crate) fn months_for(loc: &LocaleConfig, length: MonthWidth, format: bool) -> Vec<String> {
    let calendar = loc.other_calendar().is_some();
    // The names of the output calendar: Luxon reads them from `Intl` for
    // the first day of each month of 2009, a year in which month n of the
    // Islamic calendars begins a few days before Gregorian month n.
    let widths: &Widths<12> = if format {
        &loc.months().format
    } else {
        &loc.months().standalone
    };
    match length {
        MonthWidth::Numeric if format => numeric_months(loc, format_month_width(loc, false, true)),
        MonthWidth::TwoDigit if format => numeric_months(loc, format_month_width(loc, true, true)),
        MonthWidth::Numeric if calendar => {
            numeric_months(loc, format_month_width(loc, false, false))
        }
        MonthWidth::TwoDigit if calendar => {
            numeric_months(loc, format_month_width(loc, true, false))
        }
        MonthWidth::Numeric => numeric_months(loc, 1),
        MonthWidth::TwoDigit => numeric_months(loc, 2),
        // Japanese month names are numbers: they follow the numbering
        // system (`一月` with `hanidec`).
        _ if is_language(loc, "ja") => numeric_months(loc, 1),
        MonthWidth::Short => names(&widths.short),
        MonthWidth::Long => names(&widths.long),
        MonthWidth::Narrow => names(&widths.narrow),
    }
}

fn weekdays_of(length: TextWidth, loc: &LocaleOptions, format: bool) -> Vec<String> {
    let loc = config(loc);
    let widths: &Widths<7> = if format {
        &loc.weekdays().format
    } else {
        &loc.weekdays().standalone
    };
    match length {
        TextWidth::Short => names(&widths.short),
        TextWidth::Long => names(&widths.long),
        TextWidth::Narrow => names(&widths.narrow),
    }
}

impl Info {
    /// Luxon `Info.hasDST`: `true` when the zone's offset in June differs
    /// from its offset in December of the current year. Always `false`
    /// for UTC and fixed offsets.
    ///
    /// ```
    /// use xtime::Info;
    /// assert!(!Info::has_dst("utc").unwrap());
    /// assert!(!Info::has_dst("UTC+5").unwrap());
    /// assert!(Info::has_dst("Fantasia/Castle").is_err());
    /// if Info::is_valid_iana_zone("America/New_York") {
    ///     assert!(Info::has_dst("America/New_York").unwrap());
    ///     assert!(!Info::has_dst("Asia/Tokyo").unwrap());
    /// }
    /// ```
    pub fn has_dst(zone: impl ToZone) -> Result<bool> {
        let zone = zone.to_zone()?;
        if zone.is_universal() {
            return Ok(false);
        }
        let ctx = ctx();
        let now = DateTime::from_ts(ctx.now(), zone, LocaleConfig::from_ctx(&ctx))?;
        let december = now.set(DateObject::new().month(12))?;
        let june = december.set(DateObject::new().month(6))?;
        Ok(december.offset_seconds() != june.offset_seconds())
    }

    /// Luxon `Info.isValidIANAZone`: `true` when the name is a zone of the
    /// active time zone database. Case does not matter. `UTC` is a zone
    /// of the database; offset specifiers such as `UTC+5` are not.
    ///
    /// ```
    /// use xtime::Info;
    /// assert!(!Info::is_valid_iana_zone("Fantasia/Castle"));
    /// assert!(!Info::is_valid_iana_zone("UTC+5"));
    /// assert!(!Info::is_valid_iana_zone(""));
    /// ```
    pub fn is_valid_iana_zone(name: &str) -> bool {
        IanaZone::is_valid_zone(name)
    }

    /// Luxon `Info.normalizeZone`: resolves anything that names a zone
    /// (`"utc"`, `"UTC+5:30"`, `"system"`, an IANA name, a
    /// [`TimeZone`]). Where Luxon returns an invalid zone, this returns
    /// `UnsupportedZone`.
    ///
    /// ```
    /// use xtime::{Info, Zone};
    /// assert_eq!(Info::normalize_zone("utc").unwrap().name(), "UTC");
    /// assert_eq!(Info::normalize_zone("UTC+5:30").unwrap().name(), "UTC+5:30");
    /// assert!(Info::normalize_zone("Fantasia/Castle").is_err());
    /// ```
    pub fn normalize_zone(input: impl ToZone) -> Result<TimeZone> {
        input.to_zone()
    }

    /// Luxon `Info.getStartOfWeek`: the locale's first day of the week,
    /// 1 = Monday … 7 = Sunday.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions};
    /// assert_eq!(Info::get_start_of_week(&LocaleOptions::new().locale("en-US")), 7);
    /// assert_eq!(Info::get_start_of_week(&LocaleOptions::new().locale("en-GB")), 1);
    /// ```
    pub fn get_start_of_week(loc: &LocaleOptions) -> u8 {
        config(loc).week_settings().first_day()
    }

    /// Luxon `Info.getMinimumDaysInFirstWeek`: how many days of a year its
    /// first week must have.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions};
    /// assert_eq!(Info::get_minimum_days_in_first_week(&LocaleOptions::new().locale("en-US")), 1);
    /// assert_eq!(Info::get_minimum_days_in_first_week(&LocaleOptions::new().locale("en-GB")), 4);
    /// ```
    pub fn get_minimum_days_in_first_week(loc: &LocaleOptions) -> u8 {
        config(loc).week_settings().minimal_days()
    }

    /// Luxon `Info.getWeekendWeekdays`: the weekend days, 1 = Monday …
    /// 7 = Sunday.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions};
    /// assert_eq!(Info::get_weekend_weekdays(&LocaleOptions::new().locale("en-US")), [6, 7]);
    /// ```
    pub fn get_weekend_weekdays(loc: &LocaleOptions) -> Vec<u8> {
        config(loc).week_settings().weekend()
    }

    /// Luxon `Info.months`: the twelve month names in the form used on
    /// their own (standalone). `Numeric` and `TwoDigit` give the month
    /// numbers in the numbering system of the options.
    ///
    /// Month names are Gregorian for every output calendar xtime has.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions, MonthWidth, NumberingSystem};
    /// let en = LocaleOptions::new().locale("en-US");
    /// assert_eq!(Info::months(MonthWidth::Long, &en)[0], "January");
    /// assert_eq!(Info::months(MonthWidth::Short, &en)[11], "Dec");
    /// assert_eq!(Info::months(MonthWidth::Narrow, &en)[5], "J");
    /// assert_eq!(Info::months(MonthWidth::Numeric, &en)[8], "9");
    /// assert_eq!(Info::months(MonthWidth::TwoDigit, &en)[8], "09");
    /// let arab = en.numbering_system(NumberingSystem::Arab);
    /// assert_eq!(Info::months(MonthWidth::Numeric, &arab)[11], "١٢");
    /// ```
    pub fn months(length: MonthWidth, loc: &LocaleOptions) -> Vec<String> {
        months_of(length, loc, false)
    }

    /// Luxon `Info.monthsFormat`: the twelve month names in the form used
    /// inside a date (Russian `января` where [`Info::months`] gives
    /// `январь`).
    ///
    /// The numeric widths follow what `Intl` prints for a day-and-month
    /// date in the locale, as Luxon does: `Numeric` is `01` in British
    /// English, French, Italian, Portuguese and Russian.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions, MonthWidth};
    /// let en = LocaleOptions::new().locale("en-US");
    /// assert_eq!(Info::months_format(MonthWidth::Long, &en)[0], "January");
    /// assert_eq!(Info::months_format(MonthWidth::Numeric, &en)[0], "1");
    /// let gb = LocaleOptions::new().locale("en-GB");
    /// assert_eq!(Info::months_format(MonthWidth::Numeric, &gb)[0], "01");
    /// ```
    pub fn months_format(length: MonthWidth, loc: &LocaleOptions) -> Vec<String> {
        months_of(length, loc, true)
    }

    /// Luxon `Info.weekdays`: the seven standalone weekday names, Monday
    /// first.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions, TextWidth};
    /// let en = LocaleOptions::new().locale("en-US");
    /// assert_eq!(Info::weekdays(TextWidth::Long, &en)[0], "Monday");
    /// assert_eq!(Info::weekdays(TextWidth::Short, &en)[6], "Sun");
    /// assert_eq!(Info::weekdays(TextWidth::Narrow, &en)[1], "T");
    /// ```
    pub fn weekdays(length: TextWidth, loc: &LocaleOptions) -> Vec<String> {
        weekdays_of(length, loc, false)
    }

    /// Luxon `Info.weekdaysFormat`: the seven weekday names in the form
    /// used inside a date, Monday first.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions, TextWidth};
    /// let en = LocaleOptions::new().locale("en-US");
    /// assert_eq!(Info::weekdays_format(TextWidth::Short, &en)[0], "Mon");
    /// ```
    pub fn weekdays_format(length: TextWidth, loc: &LocaleOptions) -> Vec<String> {
        weekdays_of(length, loc, true)
    }

    /// Luxon `Info.meridiems`: the AM and PM markers.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions};
    /// assert_eq!(Info::meridiems(&LocaleOptions::new().locale("en-US")), ["AM", "PM"]);
    /// ```
    pub fn meridiems(loc: &LocaleOptions) -> Vec<String> {
        names(&config(loc).data().meridiems)
    }

    /// Luxon `Info.eras`: the two Gregorian era names, before and after
    /// year 1. The numbering system and output calendar of the options do
    /// not change them; a calendar inside the locale tag does, as in Luxon:
    /// `en-u-ca-islamic` gives the one era of that calendar twice, and
    /// `en-u-ca-roc` the two eras of the Minguo calendar.
    ///
    /// ```
    /// use xtime::{Info, LocaleOptions, TextWidth};
    /// let en = LocaleOptions::new().locale("en-US");
    /// assert_eq!(Info::eras(TextWidth::Short, &en), ["BC", "AD"]);
    /// assert_eq!(Info::eras(TextWidth::Long, &en), ["Before Christ", "Anno Domini"]);
    /// assert_eq!(Info::eras(TextWidth::Narrow, &en), ["B", "A"]);
    /// ```
    pub fn eras(length: TextWidth, loc: &LocaleOptions) -> Vec<String> {
        let mut loc = config(loc);
        // Luxon asks for the Gregorian calendar here, which a calendar in
        // the locale tag overrides (`en-u-ca-islamic` lists `AH` twice,
        // `en-u-ca-roc` lists `B.R.O.C.` and `Minguo`).
        loc.calendar = crate::locale::parse_locale_tag(loc.locale.tag())
            .ok()
            .and_then(|parsed| parsed.calendar)
            .and_then(|name| name.parse().ok());
        // `[short, long, narrow] × [BC, AD]`.
        let [short, long, narrow] = loc.calendar_names().map_or(&loc.data().eras, |c| &c.eras);
        names(match length {
            TextWidth::Short => short,
            TextWidth::Long => long,
            TextWidth::Narrow => narrow,
        })
    }

    /// Luxon `Info.features`, plus the time zone data sources of this build.
    ///
    /// ```
    /// let f = xtime::Info::features();
    /// assert!(f.relative && f.locale_week);
    /// assert_eq!(f.embedded_tzdb, cfg!(feature = "embedded-tzdb"));
    /// ```
    pub fn features() -> Features {
        Features {
            relative: true,
            locale_week: true,
            embedded_tzdb: crate::zone::embedded::is_available(),
            // The embedded source is hermetic: no environment variable is
            // read and no directory is looked at, so no system database is
            // reported.
            system_tzdb: match ctx().tz_source {
                TzSource::Embedded => false,
                _ => crate::zone::db::fs_root(&TzSource::System).is_some(),
            },
        }
    }

    /// Tags of the built-in and registered locales (extension).
    ///
    /// ```
    /// assert!(xtime::Info::available_locales().iter().any(|tag| tag == "en-US"));
    /// ```
    pub fn available_locales() -> Vec<String> {
        crate::locale::available_tags()
    }

    /// Names of the zones the active source offers, sorted, at most 2 048
    /// (extension).
    ///
    /// ```
    /// let zones = xtime::Info::available_zones();
    /// assert!(zones.len() <= 2048);
    /// assert!(zones.windows(2).all(|pair| pair[0] < pair[1]));
    /// ```
    pub fn available_zones() -> Vec<String> {
        crate::zone::db::list_zones(&ctx().tz_source, MAX_LISTED_ZONES)
    }
}
