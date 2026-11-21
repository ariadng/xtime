// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP4
//! `DateTime::to_format` and the token table (R§5.2).

use super::presets::Item;
use super::tokens::{FormatToken, tokenize};
use super::{locale_string, presets};
use crate::datetime::DateTime;
use crate::error::Result;
use crate::isofmt::write_offset;
use crate::limits::MAX_FORMAT_STRING;
use crate::locale::calendar::{CalendarDate, calendar_date, calendar_era_name};
use crate::locale::numbering::NumberingSystem;
use crate::locale::{Calendar, LocaleConfig};
use crate::math::floor_div;
use crate::options::{
    FormatOptions, FormatOverrides, HourCycle, MonthWidth, NumWidth, OffsetNameFormat, OffsetStyle,
    PartKind, TextWidth,
};
use crate::settings::ctx;
use crate::util::num::pad_int;
use crate::zone::Zone as _;
use std::borrow::Cow;

/// How a token is rendered.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mode {
    /// Print `Z` for a universal zone at offset zero (technical formats).
    pub allow_z: bool,
    /// `Intl.DateTimeFormat` conventions (`to_locale_string` and the macro
    /// tokens): years before 1 are printed as the year of the era, and
    /// whole-hour fixed offsets are named `GMT+3`.
    pub intl: bool,
    /// An explicitly requested hour cycle (`h11` and `h24` change the
    /// number printed by the hour tokens).
    pub hour_cycle: Option<HourCycle>,
}

impl Mode {
    /// The mode of `to_format`.
    pub(crate) const PLAIN: Mode = Mode {
        allow_z: false,
        intl: false,
        hour_cycle: None,
    };
}

/// The part of a format string that is used: at most
/// [`MAX_FORMAT_STRING`] bytes, cut at a character boundary.
pub(crate) fn capped(fmt: &str) -> &str {
    crate::util::prefix_within(fmt, MAX_FORMAT_STRING)
}

/// Writes an integer left-padded with zeros to `width` digits in the
/// numbering system of `loc`. The Arabic systems wrap the minus sign in a
/// direction mark, as `Intl.NumberFormat` does.
fn num(out: &mut String, value: i64, width: usize, loc: &LocaleConfig) {
    if value < 0 {
        out.push_str(match loc.numbering_system() {
            NumberingSystem::Arab => "\u{61c}-",
            NumberingSystem::Arabext => "\u{200e}-\u{200e}",
            _ => "-",
        });
    }
    let magnitude = value.checked_abs().unwrap_or(i64::MAX);
    pad_int(out, magnitude, width, &loc.digits());
}

/// Luxon's `String(n).slice(-2)` read back as a number: `2014` gives 14,
/// `5` gives 5 and `-5` gives -5.
fn last_two(n: i64) -> i64 {
    let text = n.to_string();
    let tail: String = {
        let mut chars: Vec<char> = text.chars().rev().take(2).collect();
        chars.reverse();
        chars.into_iter().collect()
    };
    tail.parse::<i64>().unwrap_or(0)
}

/// The entry of a one-based name table, or the empty string.
fn name<'a, const N: usize>(names: &'a [Cow<'static, str>; N], index: u8) -> &'a str {
    usize::from(index)
        .checked_sub(1)
        .and_then(|i| names.get(i))
        .map_or("", |s| s.as_ref())
}

/// `true` for a locale whose month "names" are numbers. `Intl` gives
/// Japanese months as a number followed by the literal `月`, so Luxon's
/// name tokens print just the number there (the stored names, `8月`, are
/// what `Info::months` lists and `from_format` reads).
fn months_are_numbers(loc: &LocaleConfig) -> bool {
    let tag = loc.data().tag.as_ref();
    let language = tag.split('-').next().unwrap_or(tag);
    language.eq_ignore_ascii_case("ja")
}

/// Writes a month name token.
fn write_month_name(
    out: &mut String,
    month: u8,
    names: &[Cow<'static, str>; 12],
    loc: &LocaleConfig,
) {
    if months_are_numbers(loc) {
        num(out, i64::from(month), 0, loc);
    } else {
        out.push_str(name(names, month));
    }
}

/// The date of `dt` in the output calendar of `loc`, when that is not the
/// Gregorian calendar.
pub(crate) fn output_date(dt: &DateTime, loc: &LocaleConfig) -> Option<CalendarDate> {
    let cal = loc.other_calendar()?;
    let c = dt.civil();
    Some(calendar_date(cal, c.year, c.month, c.day, dt.ts()))
}

/// Writes a year token: `width` is the number of `y` letters (1, 2, 4, 6).
fn write_year(out: &mut String, dt: &DateTime, width: usize, loc: &LocaleConfig, mode: Mode) {
    let year = dt.year();
    if let Some(date) = output_date(dt, loc) {
        // Luxon takes these from `Intl`: the calendar's year, unpadded, or
        // its last two digits (with its sign: -332 is `-32`).
        let y = date.year;
        if width == 2 {
            // |y % 100| < 100.
            num(out, y.checked_rem(100).unwrap_or(0), 2, loc);
        } else {
            num(out, y, 0, loc);
        }
        return;
    }
    let y = i64::from(year);
    if mode.intl {
        // `Intl` prints the year of the era: 44 BC is "44".
        // |year| <= 275 760, so the subtraction cannot overflow.
        let y = if y <= 0 { 1i64.saturating_sub(y) } else { y };
        if width == 2 {
            num(out, y.rem_euclid(100), 2, loc);
        } else {
            num(out, y, if width == 1 { 0 } else { width }, loc);
        }
        return;
    }
    match width {
        1 => num(out, y, 0, loc),
        2 => num(out, last_two(y), 2, loc),
        _ => num(out, y, width, loc),
    }
}

/// Writes an offset token (`Z`, `ZZ`, `ZZZ`).
fn write_offset_token(out: &mut String, dt: &DateTime, style: OffsetStyle, mode: Mode) {
    if mode.allow_z && dt.is_offset_fixed() && dt.offset_seconds() == 0 {
        out.push('Z');
    } else {
        write_offset(out, dt.offset_seconds(), style);
    }
}

/// Writes the name of the offset (`ZZZZ`, `ZZZZZ`).
fn write_offset_name(
    out: &mut String,
    dt: &DateTime,
    format: OffsetNameFormat,
    loc: &LocaleConfig,
    mode: Mode,
) {
    let text = if mode.intl {
        locale_string::intl_zone_name(dt, format, loc)
    } else {
        dt.zone()
            .offset_name(dt.ts(), format, &loc.locale)
            .unwrap_or_default()
    };
    out.push_str(&text);
}

/// `true` when Luxon answers a name token from its own English tables
/// instead of `Intl`: an `en` or `en-US` locale with Latin digits and the
/// Gregorian calendar.
fn uses_english_tables(loc: &LocaleConfig) -> bool {
    let tag = loc.locale.tag();
    let english = tag.eq_ignore_ascii_case("en")
        || tag.eq_ignore_ascii_case("en-US")
        || loc.data().tag.eq_ignore_ascii_case("en-US");
    english
        && loc.numbering_system() == NumberingSystem::Latn
        && matches!(loc.calendar, None | Some(Calendar::Gregory))
}

/// Writes the era name in a width.
///
/// Year 0 is 1 BC. `Intl` says so, and so does Luxon in every locale it
/// formats through `Intl`. Luxon's English fast path (`to_format` in
/// `en-US`) tests `year < 0` and prints `AD` for year 0; xtime keeps that
/// for the same case only.
fn write_era(out: &mut String, dt: &DateTime, width: TextWidth, loc: &LocaleConfig, mode: Mode) {
    let cal = loc.calendar.unwrap_or(Calendar::Gregory);
    let zero_is_bc = mode.intl || !uses_english_tables(loc);
    out.push_str(&calendar_era_name(
        cal,
        dt.year(),
        width,
        loc.data(),
        loc.calendar_names(),
        zero_is_bc,
    ));
}

/// The request Luxon makes to `Intl` for a numeric date token when the
/// output calendar is not the Gregorian one, and the part it reads back.
fn calendar_token_request(token: &str) -> Option<(PartKind, FormatOptions)> {
    let bag = FormatOptions::new();
    let (numeric, two) = (NumWidth::Numeric, NumWidth::TwoDigit);
    Some(match token {
        "y" | "yyyy" | "yyyyyy" => (PartKind::Year, bag.year(numeric)),
        "yy" => (PartKind::Year, bag.year(two)),
        "M" => (PartKind::Month, bag.month(MonthWidth::Numeric)),
        "MM" => (PartKind::Month, bag.month(MonthWidth::TwoDigit)),
        "L" => (PartKind::Month, bag.month(MonthWidth::Numeric).day(numeric)),
        "LL" => (
            PartKind::Month,
            bag.month(MonthWidth::TwoDigit).day(numeric),
        ),
        "d" => (PartKind::Day, bag.day(numeric)),
        "dd" => (PartKind::Day, bag.day(two)),
        _ => return None,
    })
}

/// Writes the text of one plain token of the table of R§5.2. Returns
/// `false`, writing nothing, when `token` is not such a token (a macro
/// token or unknown text).
///
/// With an output calendar other than the Gregorian one, Luxon does not
/// print the numeric date tokens itself: it formats a small option bag
/// with `Intl` and takes the part it wants, so the locale's pattern for
/// that bag decides the padding (`M` is `01` in British English with an
/// Islamic calendar). The same is done here, one level deep.
pub(crate) fn write_token(
    out: &mut String,
    dt: &DateTime,
    token: &str,
    loc: &LocaleConfig,
    mode: Mode,
) -> bool {
    if !mode.intl && loc.other_calendar().is_some() {
        if let Some((wanted, bag)) = calendar_token_request(token) {
            let field = presets::pattern_items(&bag, loc)
                .into_iter()
                .find_map(|item| match item {
                    Item::Field { kind, token } if kind == wanted => Some(token),
                    _ => None,
                });
            if let Some(field) = field {
                let intl = Mode { intl: true, ..mode };
                return write_field(out, dt, &field, loc, intl);
            }
        }
    }
    write_field(out, dt, token, loc, mode)
}

/// Writes one token as it stands.
fn write_field(
    out: &mut String,
    dt: &DateTime,
    token: &str,
    loc: &LocaleConfig,
    mode: Mode,
) -> bool {
    let c = dt.civil();
    let data = loc.data();
    // The month and day of the output calendar, for the tokens that print
    // them (Luxon reads those from `Intl` when a calendar is set).
    let date = match token.as_bytes().first() {
        Some(b'd' | b'L' | b'M') => output_date(dt, loc),
        _ => None,
    };
    let month = date.map_or(c.month, |d| d.month);
    let day = date.map_or(i64::from(c.day), |d| d.day);
    let months = loc.months();
    let weekdays = loc.weekdays();
    let ms = i64::from(c.millisecond);
    let hour = i64::from(c.hour);
    let hour12 = match (mode.hour_cycle, hour % 12) {
        (Some(HourCycle::H11), h) => h,
        (_, 0) => 12,
        (_, h) => h,
    };
    let hour24 = match (mode.hour_cycle, hour) {
        (Some(HourCycle::H24), 0) => 24,
        (_, h) => h,
    };
    match token {
        "S" => num(out, ms, 0, loc),
        "u" | "SSS" => num(out, ms, 3, loc),
        "uu" => num(out, ms / 10, 2, loc),
        "uuu" => num(out, ms / 100, 0, loc),
        "s" => num(out, i64::from(c.second), 0, loc),
        "ss" => num(out, i64::from(c.second), 2, loc),
        "m" => num(out, i64::from(c.minute), 0, loc),
        "mm" => num(out, i64::from(c.minute), 2, loc),
        "h" => num(out, hour12, 0, loc),
        "hh" => num(out, hour12, 2, loc),
        "H" => num(out, hour24, 0, loc),
        "HH" => num(out, hour24, 2, loc),
        "Z" => write_offset_token(out, dt, OffsetStyle::Narrow, mode),
        "ZZ" => write_offset_token(out, dt, OffsetStyle::Short, mode),
        "ZZZ" => write_offset_token(out, dt, OffsetStyle::Techie, mode),
        "ZZZZ" => write_offset_name(out, dt, OffsetNameFormat::Short, loc, mode),
        "ZZZZZ" => write_offset_name(out, dt, OffsetNameFormat::Long, loc, mode),
        "z" => out.push_str(&dt.zone_name()),
        "a" => {
            let index = usize::from(c.hour >= 12);
            out.push_str(data.meridiems.get(index).map_or("", |s| s.as_ref()));
        }
        "d" => num(out, day, 0, loc),
        "dd" => num(out, day, 2, loc),
        "c" | "E" => num(out, i64::from(dt.weekday()), 0, loc),
        "ccc" => out.push_str(name(&weekdays.standalone.short, dt.weekday())),
        "cccc" => out.push_str(name(&weekdays.standalone.long, dt.weekday())),
        "ccccc" => out.push_str(name(&weekdays.standalone.narrow, dt.weekday())),
        "EEE" => out.push_str(name(&weekdays.format.short, dt.weekday())),
        "EEEE" => out.push_str(name(&weekdays.format.long, dt.weekday())),
        "EEEEE" => out.push_str(name(&weekdays.format.narrow, dt.weekday())),
        "L" | "M" => num(out, i64::from(month), 0, loc),
        "LL" | "MM" => num(out, i64::from(month), 2, loc),
        "LLL" => write_month_name(out, month, &months.standalone.short, loc),
        "LLLL" => write_month_name(out, month, &months.standalone.long, loc),
        "LLLLL" => write_month_name(out, month, &months.standalone.narrow, loc),
        "MMM" => write_month_name(out, month, &months.format.short, loc),
        "MMMM" => write_month_name(out, month, &months.format.long, loc),
        "MMMMM" => write_month_name(out, month, &months.format.narrow, loc),
        "y" => write_year(out, dt, 1, loc, mode),
        "yy" => write_year(out, dt, 2, loc, mode),
        "yyyy" => write_year(out, dt, 4, loc, mode),
        "yyyyyy" => write_year(out, dt, 6, loc, mode),
        "G" => write_era(out, dt, TextWidth::Short, loc, mode),
        "GG" => write_era(out, dt, TextWidth::Long, loc, mode),
        "GGGGG" => write_era(out, dt, TextWidth::Narrow, loc, mode),
        "kk" => num(out, last_two(i64::from(dt.week_year())), 2, loc),
        "kkkk" => num(out, i64::from(dt.week_year()), 4, loc),
        "W" => num(out, i64::from(dt.week_number()), 0, loc),
        "WW" => num(out, i64::from(dt.week_number()), 2, loc),
        "n" => num(out, i64::from(dt.local_week_number()), 0, loc),
        "nn" => num(out, i64::from(dt.local_week_number()), 2, loc),
        "ii" => num(out, last_two(i64::from(dt.local_week_year())), 2, loc),
        "iiii" => num(out, i64::from(dt.local_week_year()), 4, loc),
        "o" => num(out, i64::from(dt.ordinal()), 0, loc),
        "ooo" => num(out, i64::from(dt.ordinal()), 3, loc),
        "q" => num(out, i64::from(dt.quarter()), 0, loc),
        "qq" => num(out, i64::from(dt.quarter()), 2, loc),
        "X" => num(out, floor_div(dt.ts(), 1000), 0, loc),
        "x" => num(out, dt.ts(), 0, loc),
        _ => return false,
    }
    true
}

/// Formats tokens under a mode. Macro tokens are formatted from the
/// locale's preset pattern, whose tokens are all plain: one level, no
/// recursion.
fn format_tokens(dt: &DateTime, tokens: &[FormatToken], loc: &LocaleConfig, mode: Mode) -> String {
    let mut out = String::new();
    for token in tokens {
        if token.literal {
            out.push_str(&token.val);
        } else if write_token(&mut out, dt, &token.val, loc, mode) {
            // A plain token.
        } else if let Some(opts) = presets::macro_options(&token.val) {
            out.push_str(&locale_string::join(&locale_string::format_parts(
                dt, &opts, loc,
            )));
        } else {
            out.push_str(&token.val);
        }
    }
    out
}

/// Formats `dt` with already tokenized input under a locale configuration.
/// With `allow_z`, the offset tokens `Z`, `ZZ` and `ZZZ` print `Z` for a
/// fixed zone at offset zero (the technical formats); every token is
/// available either way.
pub(crate) fn format_with_tokens(
    dt: &DateTime,
    tokens: &[FormatToken],
    loc: &LocaleConfig,
    allow_z: bool,
) -> String {
    let mode = Mode {
        allow_z,
        ..Mode::PLAIN
    };
    format_tokens(dt, tokens, loc, mode)
}

/// Luxon `toTechFormat`: a format string in `en-US` with Western digits,
/// whatever the locale of the value.
pub(crate) fn tech_format(dt: &DateTime, fmt: &str, allow_z: bool) -> String {
    format_with_tokens(dt, &tokenize(fmt), &LocaleConfig::en_us(), allow_z)
}

impl DateTime {
    /// Luxon `toFormat`: formats with a token string such as
    /// `"yyyy LLL dd"`. Uses `en-US` unless the value has an explicit
    /// locale.
    ///
    /// | Token | Output | Example |
    /// |---|---|---|
    /// | `S`, `SSS` | millisecond, plain or three digits | `54`, `054` |
    /// | `u`, `uu`, `uuu` | fractional second: three, two, one digit | `054`, `05`, `0` |
    /// | `s`, `ss` / `m`, `mm` | second / minute | `4`, `04` |
    /// | `h`, `hh` / `H`, `HH` | hour on the 12-hour / 24-hour clock | `1`, `01` / `13` |
    /// | `a` | meridiem | `PM` |
    /// | `Z`, `ZZ`, `ZZZ` | offset: narrow, short, techie | `-4`, `-04:00`, `-0400` |
    /// | `ZZZZ`, `ZZZZZ` | offset name: short, long | `EDT`, `Eastern Daylight Time` |
    /// | `z` | zone name | `America/New_York` |
    /// | `d`, `dd` | day of the month | `6`, `06` |
    /// | `c`, `E` | ISO weekday number | `3` |
    /// | `ccc`, `cccc`, `ccccc` / `EEE`, `EEEE`, `EEEEE` | weekday name, standalone / format form | `Wed`, `Wednesday`, `W` |
    /// | `L`, `LL` / `M`, `MM` | month number | `8`, `08` |
    /// | `LLL`, `LLLL`, `LLLLL` / `MMM`, `MMMM`, `MMMMM` | month name, standalone / format form | `Aug`, `August`, `A` |
    /// | `y`, `yy`, `yyyy`, `yyyyyy` | year: plain, two digits, padded to four or six | `2014`, `14`, `2014`, `002014` |
    /// | `G`, `GG`, `GGGGG` | era: short, long, narrow | `AD`, `Anno Domini`, `A` |
    /// | `kk`, `kkkk` / `W`, `WW` | ISO week year / ISO week number | `14`, `2014` / `32` |
    /// | `ii`, `iiii` / `n`, `nn` | week year / week number of the locale | `14`, `2014` / `32` |
    /// | `o`, `ooo` | day of the year | `218` |
    /// | `q`, `qq` | quarter | `3`, `03` |
    /// | `X`, `x` | Unix seconds / milliseconds | `1407344824`, `1407344824054` |
    /// | `D`, `DD`, `DDD`, `DDDD` | date presets, short to huge | `8/6/2014` … |
    /// | `t`, `tt`, `ttt`, `tttt` | time presets | `1:07 PM` … |
    /// | `T`, `TT`, `TTT`, `TTTT` | 24-hour time presets | `13:07` … |
    /// | `f`, `ff`, `fff`, `ffff` | date and time presets | `8/6/2014, 1:07 PM` … |
    /// | `F`, `FF`, `FFF`, `FFFF` | date and time presets with seconds | `8/6/2014, 1:07:04 PM` … |
    ///
    /// - Text in single quotes is copied; `''` is a quote character. White
    ///   space is copied. Any other run of characters that is not a token
    ///   (`yyyyy`, `Q`, `-`) is copied as it is.
    /// - Digits follow the numbering system of the value. With an output
    ///   calendar other than the Gregorian one, the year, month, day and
    ///   era tokens (`y…`, `M…`, `L…`, `d`, `dd`, `G…`) and the macro
    ///   tokens print the date of that calendar, as Luxon does through
    ///   `Intl`: the numbers unpadded or as the locale's pattern pads them
    ///   (`yyyy` is `1435`, and `M` is `01` in British English with an
    ///   Islamic calendar). The ordinal, the quarter, the weekday number
    ///   and the week tokens stay Gregorian.
    /// - Unlike Luxon, the macro tokens use the same locale as the rest of
    ///   the string, never the locale of the host.
    ///
    /// Only the first 1024 bytes of the format are used (cut at a
    /// character boundary); the rest is dropped without notice, because
    /// this method cannot fail. Use [`DateTime::to_format_with`] to get an
    /// error for a longer format, or check the length yourself when the
    /// format comes from outside.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap();
    /// assert_eq!(dt.to_format("yyyy LLL dd"), "2014 Aug 06");
    /// assert_eq!(dt.to_format("EEEE, h:mm a 'on' q/yy"), "Wednesday, 1:07 PM on 3/14");
    /// assert_eq!(dt.to_format("Z ZZ ZZZ ZZZZ z"), "+0 +00:00 +0000 UTC UTC");
    /// assert_eq!(dt.to_format("DDDD 'at' T"), "Wednesday, August 6, 2014 at 13:07");
    /// assert_eq!(dt.to_format("yyyyy"), "yyyyy");
    /// ```
    pub fn to_format(&self, fmt: &str) -> String {
        format_with_tokens(self, &tokenize(capped(fmt)), self.loc(), false)
    }

    /// [`DateTime::to_format`] with a locale, numbering system or output
    /// calendar for this call only. Fails when the locale tag asks for a
    /// calendar that is not built in, and with `InputTooLong` when the
    /// format is longer than 1024 bytes (this method can say so;
    /// [`DateTime::to_format`] cannot and uses the first 1024 bytes).
    ///
    /// ```
    /// use xtime::{Calendar, DateTime, FormatOverrides, NumberingSystem};
    /// let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap();
    /// let arab = FormatOverrides::new().numbering_system(NumberingSystem::Arab);
    /// assert_eq!(dt.to_format_with("yyyy-MM-dd", &arab).unwrap(), "٢٠١٤-٠٨-٠٦");
    /// let buddhist = FormatOverrides::new().output_calendar(Calendar::Buddhist);
    /// assert_eq!(dt.to_format_with("d LLL y G", &buddhist).unwrap(), "6 Aug 2557 BE");
    /// let islamic = FormatOverrides::new().output_calendar(Calendar::IslamicCivil);
    /// assert_eq!(dt.to_format_with("d MMMM y G", &islamic).unwrap(), "9 Shawwal 1435 AH");
    /// ```
    pub fn to_format_with(&self, fmt: &str, o: &FormatOverrides) -> Result<String> {
        if fmt.len() > MAX_FORMAT_STRING {
            return Err(crate::error::Error::InputTooLong {
                len: fmt.len(),
                max: MAX_FORMAT_STRING,
            });
        }
        let loc = self.loc().merged(&o.loc, &ctx())?;
        Ok(format_with_tokens(
            self,
            &tokenize(capped(fmt)),
            &loc,
            false,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_cuts_at_a_character_boundary() {
        assert_eq!(capped("yyyy"), "yyyy");
        let exact = "h".repeat(MAX_FORMAT_STRING);
        assert_eq!(capped(&exact).len(), MAX_FORMAT_STRING);
        let long = "h".repeat(MAX_FORMAT_STRING + 10);
        assert_eq!(capped(&long).len(), MAX_FORMAT_STRING);
        let wide = format!("h{}", "é".repeat(MAX_FORMAT_STRING));
        let cut = capped(&wide);
        assert!(cut.len() <= MAX_FORMAT_STRING);
        assert!(cut.len() >= MAX_FORMAT_STRING - 1);
        assert!(wide.starts_with(cut));
    }

    #[test]
    fn two_digit_years_follow_luxon() {
        assert_eq!(last_two(2014), 14);
        assert_eq!(last_two(5), 5);
        assert_eq!(last_two(-44), 44);
        assert_eq!(last_two(-5), -5);
        assert_eq!(last_two(-100), 0);
        assert_eq!(last_two(0), 0);
    }

    #[test]
    fn tech_format_ignores_the_locale_of_the_value() {
        let dt = DateTime::utc(1970, 1, 1, 0, 0, 0, 0).unwrap();
        assert_eq!(
            tech_format(&dt, "EEE, dd LLL yyyy HH:mm:ss ZZZ", false),
            "Thu, 01 Jan 1970 00:00:00 +0000"
        );
        assert_eq!(tech_format(&dt, "HH:mm ZZ", true), "00:00 Z");
        assert_eq!(tech_format(&dt, "HH:mm Z", false), "00:00 +0");
    }
}
