// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP5
//! The `DateTime` parsing entry points and `FromStr`.
#![deny(clippy::arithmetic_side_effects)]

use super::tokens::{Explain, MERIDIEM_CONFLICT, Outcome, TokenParser, parse_locale};
use super::{OFFSET_MISMATCH, build, check_len, http, iso, parse_data_to_date_time, rfc2822, sql};
use crate::datetime::DateTime;
use crate::datetime::create::{CreateParams, ParsedFields};
use crate::error::{Error, Result, echo};
use crate::limits::{MAX_FORMAT_INPUT, MAX_TEXT_INPUT};
use crate::options::DateTimeOptions;
use crate::settings::{Ctx, ctx};
use crate::unit::DateObject;
use std::str::FromStr;

/// One of the fixed grammars.
type Grammar = fn(&str, &Ctx) -> Result<Option<ParsedFields>>;

/// The shared body of `from_rfc2822`, `from_http` and `from_sql`.
fn parse_technical(
    text: &str,
    opts: &DateTimeOptions,
    format_name: &str,
    grammar: Grammar,
) -> Result<DateTime> {
    check_len(text, MAX_TEXT_INPUT)?;
    let ctx = ctx();
    let cp = CreateParams {
        ctx: &ctx,
        opts,
        override_now: None,
        format_name,
        input: text,
    };
    let parsed = grammar(text, &ctx)?;
    build(parsed, &cp, None)
}

/// The shared body of `from_format` and `from_format_parser`.
pub(super) fn parse_with_tokens(
    text: &str,
    parser: &TokenParser,
    opts: &DateTimeOptions,
    ctx: &Ctx,
) -> Result<DateTime> {
    let format_name = format!("format {}", parser.format());
    let cp = CreateParams {
        ctx,
        opts,
        override_now: None,
        format_name: &format_name,
        input: text,
    };
    let parsed = parser.run(text, ctx).into_parsed()?;
    // Text with both a zone name (`z`) and a numeric offset (`Z`) is held
    // to the same rule as ISO text with `±hh:mm[Zone]`: by default the
    // zone must have that offset at that wall time. A fixed zone here is
    // the offset itself, so there is nothing to check.
    let offset_beside_zone = parsed
        .as_ref()
        .filter(|p| p.zone.as_ref().is_some_and(|z| z.as_fixed().is_none()))
        .and_then(|p| p.specific_offset)
        .filter(|_| opts.resolved_strict_offset(ctx));
    build(parsed, &cp, offset_beside_zone)
}

/// An `Explain` that only reports an error.
fn failed_explain(text: &str, error: Error) -> Explain {
    Explain {
        input: if text.len() > MAX_FORMAT_INPUT {
            echo(text)
        } else {
            text.to_string()
        },
        tokens: Vec::new(),
        pattern: String::new(),
        raw_matches: None,
        matches: Vec::new(),
        result: DateObject::new(),
        zone: None,
        specific_offset: None,
        error: Some(error),
    }
}

impl DateTime {
    /// Luxon `DateTime.fromISO`: parses ISO 8601 text.
    ///
    /// Accepted: calendar dates (`2016-05-25`, `20160525`, `2016-05`,
    /// `2016`, `+002016-05-25`), week dates (`2016-W21-3`), ordinal dates
    /// (`2016-200`), an optional time after `T` (`09`, `09:24`,
    /// `09:24:15.123`, also without colons), an offset (`Z`, `+05:30`,
    /// `+0530`, `+05`), a zone in brackets (`[Europe/Paris]`), and a time
    /// alone. A fraction is cut to milliseconds. An offset beside a
    /// bracketed zone must be one the zone has at that time (see
    /// [`DateTime::from_iso_with`]).
    ///
    /// Text without an offset is read in the default zone, and the result
    /// is expressed in the default zone.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// let dt = DateTime::from_iso("2016-05-25T09:24:15.123+05:30").unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day()), (2016, 5, 25));
    /// assert_eq!((dt.hour(), dt.minute(), dt.second(), dt.millisecond()), (3, 54, 15, 123));
    ///
    /// let err = DateTime::from_iso("2016-05-25 09:24").unwrap_err();
    /// assert_eq!(err.reason(), "unparsable");
    /// assert_eq!(
    ///     err.explanation().as_deref(),
    ///     Some("the input \"2016-05-25 09:24\" can't be parsed as ISO 8601")
    /// );
    /// ```
    pub fn from_iso(text: &str) -> Result<DateTime> {
        DateTime::from_iso_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_iso`] with options: the zone to read zone-less
    /// text in and to express the result in, `set_zone(true)` to keep the
    /// zone of the text, the locale, the treatment of `:60`
    /// ([`crate::LeapSecondPolicy`]), and `strict_offset(false)` to
    /// accept an offset that disagrees with a bracketed zone.
    ///
    /// When the text has both an offset and a bracketed zone
    /// (`…-05:00[America/New_York]`), the two must agree, as RFC 9557
    /// asks: the zone must have that offset at that wall time, and the
    /// offset then picks the instant (also between the two instants of a
    /// repeated wall time, so `to_iso_with` with `extended_zone(true)`
    /// always reads back to the same instant). Text whose offset the zone
    /// does not have there is an error with the reason `offset mismatch`.
    /// `Z[Zone]` is the UTC instant, expressed in the zone. Luxon ignores
    /// the offset in all these cases; `strict_offset(false)` gives that
    /// lenient reading (see [`DateTimeOptions::strict_offset`]).
    ///
    /// A numeric offset has minutes from 00 to 59; `+05:99` is not parsed
    /// (Luxon reads it as +06:39).
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions, LeapSecondPolicy};
    /// let keep = DateTimeOptions::new().set_zone(true);
    /// let dt = DateTime::from_iso_with("2016-05-25T09:24:15+05:30", &keep).unwrap();
    /// assert_eq!((dt.hour(), dt.offset(), dt.zone_name()), (9, 330, "UTC+5:30".to_string()));
    ///
    /// let utc = DateTimeOptions::new().zone("utc");
    /// let dt = DateTime::from_iso_with("2016-W21-3", &utc).unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day()), (2016, 5, 25));
    /// assert!(DateTime::from_iso_with("2016-12-31T23:59:60", &utc).is_err());
    /// let clamp = utc.clone().leap_seconds(LeapSecondPolicy::Clamp);
    /// assert_eq!(DateTime::from_iso_with("2016-12-31T23:59:60", &clamp).unwrap().second(), 59);
    /// ```
    pub fn from_iso_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        check_len(text, MAX_TEXT_INPUT)?;
        let ctx = ctx();
        let cp = CreateParams {
            ctx: &ctx,
            opts,
            override_now: None,
            format_name: "ISO 8601",
            input: text,
        };
        parse_data_to_date_time(iso::parse_iso(text, &ctx)?, &cp)
    }

    /// Luxon `DateTime.fromRFC2822`: parses an RFC 2822 date such as
    /// `Tue, 01 Nov 2016 13:23:12 +0630`. The weekday and the seconds are
    /// optional, comments in parentheses are skipped, and the obsolete
    /// zone names (`GMT`, `UT`, `EST`, `EDT`, …, `PST`, `PDT`) and `Z` are
    /// understood.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// let dt = DateTime::from_rfc2822("Fri, 25 Nov 2016 13:23:12 +0600").unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day(), dt.hour()), (2016, 11, 25, 7));
    /// let err = DateTime::from_rfc2822("Wed, 01 Nov 2016 13:23:12 +0600").unwrap_err();
    /// assert_eq!(err.reason(), "mismatched weekday");
    /// ```
    pub fn from_rfc2822(text: &str) -> Result<DateTime> {
        DateTime::from_rfc2822_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_rfc2822`] with options.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let keep = DateTimeOptions::new().set_zone(true);
    /// let dt = DateTime::from_rfc2822_with("1 Nov 16 13:23:12 PST", &keep).unwrap();
    /// assert_eq!((dt.year(), dt.hour(), dt.offset()), (2016, 13, -480));
    /// ```
    pub fn from_rfc2822_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        parse_technical(text, opts, "RFC 2822", rfc2822::parse_rfc2822)
    }

    /// Luxon `DateTime.fromHTTP`: parses the three HTTP date forms
    /// (`Sun, 06 Nov 1994 08:49:37 GMT`, `Sunday, 06-Nov-94 08:49:37 GMT`,
    /// `Sun Nov  6 08:49:37 1994`). They are always UTC.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// for text in [
    ///     "Sun, 06 Nov 1994 08:49:37 GMT",
    ///     "Sunday, 06-Nov-94 08:49:37 GMT",
    ///     "Sun Nov  6 08:49:37 1994",
    /// ] {
    ///     assert_eq!(DateTime::from_http(text).unwrap().to_millis(), 784_111_777_000);
    /// }
    /// ```
    pub fn from_http(text: &str) -> Result<DateTime> {
        DateTime::from_http_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_http`] with options.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let opts = DateTimeOptions::new().zone("UTC+1");
    /// let dt = DateTime::from_http_with("Sun, 06 Nov 1994 08:49:37 GMT", &opts).unwrap();
    /// assert_eq!((dt.hour(), dt.offset()), (9, 60));
    /// ```
    pub fn from_http_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        parse_technical(text, opts, "HTTP", http::parse_http)
    }

    /// Luxon `DateTime.fromSQL`: parses an SQL date (`2017-05-15`), time
    /// (`09:12:34.342`) or date-time (`2017-05-15 09:12:34`), optionally
    /// followed by an offset or a zone name.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// let dt = DateTime::from_sql("2017-05-15 09:12:34.342 +06:00").unwrap();
    /// assert_eq!((dt.day(), dt.hour(), dt.minute(), dt.millisecond()), (15, 3, 12, 342));
    /// assert_eq!(DateTime::from_sql("2017-05-15T09:12:34").unwrap_err().reason(), "unparsable");
    /// ```
    pub fn from_sql(text: &str) -> Result<DateTime> {
        DateTime::from_sql_with(text, &DateTimeOptions::default())
    }

    /// [`DateTime::from_sql`] with options.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let opts = DateTimeOptions::new().zone("UTC-3");
    /// let dt = DateTime::from_sql_with("2017-05-15 09:12", &opts).unwrap();
    /// assert_eq!((dt.hour(), dt.offset()), (9, -180));
    /// ```
    pub fn from_sql_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        parse_technical(text, opts, "SQL", sql::parse_sql)
    }

    /// Luxon `DateTime.fromFormat`: parses text with a token format such as
    /// `"yyyy-MM-dd HH:mm"`.
    ///
    /// Tokens: `y yy yyyy yyyyy yyyyyy` year, `M MM` / `L LL` month number,
    /// `MMM MMMM` / `LLL LLLL` month name, `d dd` day, `o ooo` ordinal,
    /// `H HH` 24-hour, `h hh` 12-hour, `a` meridiem, `m mm`, `s ss`,
    /// `S SSS` milliseconds, `u uu uuu` fraction of a second, `E` / `c`
    /// weekday number, `EEE EEEE` / `ccc cccc` weekday name, `kk kkkk`
    /// week year, `W WW` week number, `q qq` quarter, `G GG` era,
    /// `Z ZZ ZZZ` offset, `z` zone name, and the macro tokens `D` … `FFFF`.
    /// Anything else, and text in single quotes, must appear literally.
    /// Letters match without regard to case.
    ///
    /// An offset has minutes from 00 to 59, and weekday and week numbers
    /// start at 1 (Luxon accepts `+05:99` and ignores a 0). When the text
    /// has both a zone name (`z`) and an offset (`Z`), the zone must have
    /// that offset at that time, as in [`DateTime::from_iso_with`];
    /// `strict_offset(false)` gives Luxon's reading, where the zone wins.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// let dt = DateTime::from_format("May 25, 1982 at 9:10 pm", "MMMM d, yyyy 'at' h:mm a").unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day(), dt.hour(), dt.minute()), (1982, 5, 25, 21, 10));
    ///
    /// let err = DateTime::from_format("1982-05", "yyyy/MM").unwrap_err();
    /// assert_eq!(
    ///     err.explanation().as_deref(),
    ///     Some("the input \"1982-05\" can't be parsed as format yyyy/MM")
    /// );
    /// ```
    pub fn from_format(text: &str, fmt: &str) -> Result<DateTime> {
        DateTime::from_format_with(text, fmt, &DateTimeOptions::default())
    }

    /// [`DateTime::from_format`] with options. The locale and the
    /// numbering system of the options decide which names and digits are
    /// read.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions, NumberingSystem};
    /// let opts = DateTimeOptions::new().zone("utc").numbering_system(NumberingSystem::Arab);
    /// let dt = DateTime::from_format_with("١٩٨٢", "yyyy", &opts).unwrap();
    /// assert_eq!(dt.year(), 1982);
    ///
    /// let keep = DateTimeOptions::new().set_zone(true);
    /// let dt = DateTime::from_format_with("2014-08-06 13:07 +0530", "yyyy-MM-dd HH:mm ZZZ", &keep).unwrap();
    /// assert_eq!((dt.hour(), dt.offset()), (13, 330));
    /// ```
    pub fn from_format_with(text: &str, fmt: &str, opts: &DateTimeOptions) -> Result<DateTime> {
        check_len(text, MAX_FORMAT_INPUT)?;
        let ctx = ctx();
        let loc = parse_locale(&opts.loc, &ctx)?;
        let parser = TokenParser::compile(fmt, loc)?;
        parse_with_tokens(text, &parser, opts, &ctx)
    }

    /// Luxon `DateTime.fromFormatExplain`: everything the parser worked
    /// out, for debugging a format. Never fails; a failure is reported in
    /// [`Explain::error`].
    ///
    /// Text with both a zone name (`z`) and an offset (`Z`) is held to the
    /// same rule as in [`DateTime::from_format_with`]: when the zone does
    /// not have that offset at that time, the error is the `offset
    /// mismatch` that `from_format_with` returns for the same input and
    /// options (not with `strict_offset(false)`, which switches the check
    /// off). Field ranges are still not checked here.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions, ErrorKind};
    /// let opts = DateTimeOptions::new();
    /// let e = DateTime::from_format_explain("Aug 6 1982", "MMMM d yyyy", &opts);
    /// assert_eq!(e.raw_matches, None);
    /// assert!(e.pattern.starts_with("^(January|February|"));
    /// assert_eq!(e.error.map(|e| e.kind()), Some(ErrorKind::Unparsable));
    ///
    /// let e = DateTime::from_format_explain("6 August 1982 +02:00", "d MMMM yyyy Z", &opts);
    /// assert_eq!(e.raw_matches.unwrap(), ["6", " ", "August", " ", "1982", " ", "+02:00"]);
    /// assert_eq!(e.specific_offset, Some(120));
    /// assert_eq!(e.zone.unwrap().to_string(), "UTC+2");
    /// assert!(e.error.is_none());
    /// ```
    pub fn from_format_explain(text: &str, fmt: &str, opts: &DateTimeOptions) -> Explain {
        if let Err(e) = check_len(text, MAX_FORMAT_INPUT) {
            return failed_explain(text, e);
        }
        let ctx = ctx();
        let parser =
            match parse_locale(&opts.loc, &ctx).and_then(|loc| TokenParser::compile(fmt, loc)) {
                Ok(parser) => parser,
                Err(e) => return failed_explain(text, e),
            };
        let Outcome {
            raw_matches,
            matches,
            result,
            zone,
            specific_offset,
            conflict,
            hour_error,
        } = parser.run(text, &ctx);
        let (zone, zone_error) = match zone {
            Some(Ok(zone)) => (Some(zone), None),
            Some(Err(e)) => (None, Some(e)),
            None => (None, None),
        };
        let unparsable = || Error::unparsable(text, &format!("format {fmt}"));
        let error = if raw_matches.is_none() {
            Some(unparsable())
        } else if conflict {
            Some(Error::ConflictingSpecification(MERIDIEM_CONFLICT))
        } else if hour_error.is_some() {
            hour_error
        } else if zone_error.is_some() {
            zone_error
        } else if result.is_empty() && zone.is_none() {
            Some(unparsable())
        } else {
            None
        };
        // The offset check of `from_format_with` needs the value itself, so
        // the text is read once more when the check applies. Any other
        // failure of that reading (a field out of range) is not reported:
        // this function explains the match, not the date.
        let offset_beside_zone = error.is_none()
            && specific_offset.is_some()
            && zone.as_ref().is_some_and(|z| z.as_fixed().is_none())
            && opts.resolved_strict_offset(&ctx);
        let error = if offset_beside_zone {
            parse_with_tokens(text, &parser, opts, &ctx)
                .err()
                .filter(|e| matches!(e, Error::Custom { reason, .. } if reason == OFFSET_MISMATCH))
        } else {
            error
        };
        Explain {
            input: text.to_string(),
            pattern: parser.pattern(),
            tokens: parser.tokens().to_vec(),
            raw_matches,
            matches,
            result,
            zone,
            specific_offset,
            error,
        }
    }

    /// Luxon `DateTime.fromFormatParser`: parses text with a reusable
    /// compiled format. The locale and numbering system of `opts` must be
    /// the ones the parser was built with.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions, ErrorKind, LocaleOptions, TokenParser};
    /// let parser = TokenParser::new("d MMM yyyy", &LocaleOptions::new().locale("en-GB")).unwrap();
    /// let opts = DateTimeOptions::new().zone("utc").locale("en-GB");
    /// let dt = DateTime::from_format_parser("6 Aug 2014", &parser, &opts).unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day()), (2014, 8, 6));
    ///
    /// let other = DateTimeOptions::new().zone("utc");
    /// let err = DateTime::from_format_parser("6 Aug 2014", &parser, &other).unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::InvalidArgument);
    /// ```
    pub fn from_format_parser(
        text: &str,
        parser: &TokenParser,
        opts: &DateTimeOptions,
    ) -> Result<DateTime> {
        check_len(text, MAX_FORMAT_INPUT)?;
        let ctx = ctx();
        let loc = parse_locale(&opts.loc, &ctx)?;
        parser.check_locale(&loc)?;
        parse_with_tokens(text, parser, opts, &ctx)
    }
}

impl FromStr for DateTime {
    type Err = Error;

    /// [`DateTime::from_iso`].
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt: DateTime = "2016-05-25T09:24:15Z".parse().unwrap();
    /// assert_eq!(dt.to_millis(), 1_464_168_255_000);
    /// ```
    fn from_str(s: &str) -> Result<DateTime> {
        DateTime::from_iso(s)
    }
}
