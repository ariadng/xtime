// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP5
//! ISO 8601 date and time grammar (R§5.5), including the abbreviated end
//! forms of ISO intervals (used by WP6).
//!
//! Luxon's regular expressions, anchored at both ends:
//!
//! ```text
//! offset   = (?:([Zz])|([+-]\d\d)(?::?(\d\d))?)
//! zoneExt  = (?:offset?(?:\[(iana)\])?)?
//! time     = (\d\d)(?::?(\d\d)(?::?(\d\d)(?:[.,](\d{1,30}))?)?)? zoneExt
//! timeExt  = (?:[Tt] time)?
//! ymd      = ([+-]\d{6}|\d{4})(?:-?(\d\d)(?:-?(\d\d))?)?
//! week     = (\d{4})-?W(\d\d)(?:-?(\d))?
//! ordinal  = (\d{4})-?(\d{3})
//! ```
//!
//! tried in the order `ymd timeExt`, `week timeExt`, `ordinal timeExt`,
//! `time`. Each form is one straight-line function. Inside a form every
//! optional part is taken when it is there: the character after an
//! optional part can never start that part, so a backtracking matcher has
//! no other way to succeed.
#![deny(clippy::arithmetic_side_effects)]

use super::{fixed_zone, iana_name, named_zone, offset, sep_two_digits, time_base};
use crate::datetime::create::ParsedFields;
use crate::error::Result;
use crate::limits::MAX_TEXT_INPUT;
use crate::settings::Ctx;
use crate::unit::DateObject;
use crate::util::cursor::Cursor;

/// The content of a `[...]` suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bracket<'a> {
    /// A zone name (not yet looked up).
    Name(&'a str),
    /// An offset in minutes, `[+05:30]` (RFC 9557; Luxon rejects it).
    Offset(i32),
}

/// What the grammar found, before any zone is looked up.
#[derive(Debug, Clone, Copy, Default)]
struct Raw<'a> {
    fields: DateObject,
    /// The numeric offset in minutes.
    offset: Option<i32>,
    /// The offset was written as `Z`.
    zulu: bool,
    bracket: Option<Bracket<'a>>,
}

/// The result of the ISO date-time grammar.
#[derive(Debug, Clone)]
pub(crate) struct IsoParsed {
    /// Fields and zone, as Luxon extracts them.
    pub parsed: ParsedFields,
    /// The numeric offset in seconds when the text has both an offset and a
    /// bracketed zone (Luxon ignores the offset then; by default xtime
    /// checks it against the zone).
    pub offset_beside_zone: Option<i32>,
    /// That offset was written as `Z`: the clock fields are UTC.
    pub zulu_beside_zone: bool,
}

/// One date form: reads the date and stores its fields.
type DateForm = fn(&mut Cursor<'_>, &mut DateObject) -> Option<()>;

/// `-?(\d\d)` style group with a different width: an optional `-` and
/// exactly `n` digits. Consumes nothing when the digits are missing.
fn dash_digits(c: &mut Cursor<'_>, n: usize) -> Option<i64> {
    let mark = c.pos();
    c.eat(b'-');
    match c.digits_exact(n) {
        Some(v) => Some(v),
        None => {
            c.reset(mark);
            None
        }
    }
}

/// `([+-]\d{6}|\d{4})(?:-?(\d\d)(?:-?(\d\d))?)?`
fn ymd(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    let year = match c.eat_any(b"+-") {
        Some(b'-') => c.digits_exact(6)?.checked_neg()?,
        Some(_) => c.digits_exact(6)?,
        None => c.digits_exact(4)?,
    };
    f.year = Some(year);
    f.month = Some(1);
    f.day = Some(1);
    if let Some(month) = sep_two_digits(c, b'-') {
        f.month = Some(month);
        if let Some(day) = sep_two_digits(c, b'-') {
            f.day = Some(day);
        }
    }
    Some(())
}

/// `(\d{4})-?W(\d\d)(?:-?(\d))?`
fn week(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    f.week_year = Some(c.digits_exact(4)?);
    c.eat(b'-');
    if !c.eat(b'W') {
        return None;
    }
    f.week_number = Some(c.digits_exact(2)?);
    f.weekday = dash_digits(c, 1);
    Some(())
}

/// `(\d{4})-?(\d{3})`
fn ordinal(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    f.year = Some(c.digits_exact(4)?);
    c.eat(b'-');
    f.ordinal = Some(c.digits_exact(3)?);
    Some(())
}

/// Interval end, `(\d\d)-(\d\d)`: month and day.
fn end_month_day(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    end_month(c, f)?;
    end_day(c, f)
}

/// Interval end, `(\d\d)-`: a month alone (Luxon's expression allows it).
fn end_month(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    f.month = Some(c.digits_exact(2)?);
    c.eat(b'-').then_some(())
}

/// Interval end, `(\d\d)`: a day.
fn end_day(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    f.day = Some(c.digits_exact(2)?);
    Some(())
}

/// Interval end without a date part.
fn end_nothing(_: &mut Cursor<'_>, _: &mut DateObject) -> Option<()> {
    Some(())
}

/// Interval end, `W(\d\d)-(\d)`: week number and weekday.
fn end_week_weekday(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    if !c.eat(b'W') {
        return None;
    }
    f.week_number = Some(c.digits_exact(2)?);
    if !c.eat(b'-') {
        return None;
    }
    end_weekday(c, f)
}

/// Interval end, `(\d)`: a weekday.
fn end_weekday(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    f.weekday = Some(c.digits_exact(1)?);
    Some(())
}

/// Interval end, `(\d{3})`: an ordinal.
fn end_ordinal(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    f.ordinal = Some(c.digits_exact(3)?);
    Some(())
}

/// The full date forms, in Luxon's order.
const FULL_FORMS: [DateForm; 3] = [ymd, week, ordinal];

/// Luxon `partialIsoIntervalEndDate`,
/// `(?:(?:(\d\d)-)?(\d\d)?|(?:W(\d\d)-)?(\d)|(\d{3}))`, as its seven
/// possible readings in priority order.
const END_FORMS: [DateForm; 7] = [
    end_month_day,
    end_month,
    end_day,
    end_nothing,
    end_week_weekday,
    end_weekday,
    end_ordinal,
];

/// The content of a bracket: an offset `±hh:mm` or a zone name.
fn bracket<'a>(c: &mut Cursor<'a>, text: &'a str) -> Option<Bracket<'a>> {
    let mark = c.pos();
    if let Some(sign) = c.eat_any(b"+-") {
        let hours = c.digits_exact(2);
        let colon = c.eat(b':');
        let minutes = c.digits_exact(2);
        if let (Some(h), true, Some(m), Some(b']')) = (hours, colon, minutes, c.peek()) {
            if let Some(offset) = super::signed_offset(sign == b'-', h, m) {
                return Some(Bracket::Offset(offset));
            }
        }
        c.reset(mark);
    }
    iana_name(c, text).map(Bracket::Name)
}

/// `time`: the clock, then `(?:offset?(?:\[(iana)\])?)?`.
fn time<'a>(c: &mut Cursor<'a>, text: &'a str, raw: &mut Raw<'a>) -> Option<()> {
    let t = time_base(c)?;
    raw.fields.hour = Some(t.hour);
    raw.fields.minute = Some(t.minute);
    raw.fields.second = Some(t.second);
    raw.fields.millisecond = t.millisecond;
    raw.zulu = matches!(c.peek(), Some(b'Z' | b'z'));
    raw.offset = offset(c);
    let mark = c.pos();
    if c.eat(b'[') {
        match bracket(c, text) {
            Some(found) if c.eat(b']') => raw.bracket = Some(found),
            _ => c.reset(mark),
        }
    }
    Some(())
}

/// `timeExt` followed by the end of the input. Without a time the clock
/// fields are zero, as in Luxon's extractor.
fn time_ext_to_end<'a>(c: &mut Cursor<'a>, text: &'a str, raw: &mut Raw<'a>) -> Option<()> {
    if c.eat_any(b"Tt").is_some() {
        time(c, text, raw)?;
    } else {
        raw.fields.hour = Some(0);
        raw.fields.minute = Some(0);
        raw.fields.second = Some(0);
    }
    c.is_eof().then_some(())
}

/// The first of `forms` that, followed by `timeExt`, covers the whole text.
fn scan_dated<'a>(text: &'a str, forms: &[DateForm]) -> Option<Raw<'a>> {
    for form in forms {
        let mut c = Cursor::new(text);
        let mut raw = Raw::default();
        if form(&mut c, &mut raw.fields).is_some()
            && time_ext_to_end(&mut c, text, &mut raw).is_some()
        {
            return Some(raw);
        }
    }
    None
}

/// The four forms of `parseISODate`.
fn scan_full(text: &str) -> Option<Raw<'_>> {
    if let Some(raw) = scan_dated(text, &FULL_FORMS) {
        return Some(raw);
    }
    let mut c = Cursor::new(text);
    let mut raw = Raw::default();
    if time(&mut c, text, &mut raw).is_some() && c.is_eof() {
        return Some(raw);
    }
    None
}

/// Looks the zone up. A numeric offset beside a bracketed zone is handed
/// on separately; the caller decides what it means (quirk 23).
fn finish(raw: Raw<'_>, ctx: &Ctx) -> Result<IsoParsed> {
    let (zone, offset_beside_zone) = match (raw.bracket, raw.offset) {
        (Some(Bracket::Name(name)), offset) => (Some(named_zone(name, ctx)?), offset),
        (Some(Bracket::Offset(minutes)), offset) => (Some(fixed_zone(minutes)?), offset),
        (None, Some(minutes)) => (Some(fixed_zone(minutes)?), None),
        (None, None) => (None, None),
    };
    Ok(IsoParsed {
        parsed: ParsedFields {
            fields: raw.fields,
            zone,
            specific_offset: None,
        },
        // At most 5999 minutes.
        offset_beside_zone: offset_beside_zone.map(|m| m.saturating_mul(60)),
        zulu_beside_zone: raw.zulu && offset_beside_zone.is_some(),
    })
}

/// [`parse_iso_date_time`] with the numeric offset kept for the strict mode.
pub(super) fn parse_iso(text: &str, ctx: &Ctx) -> Result<Option<IsoParsed>> {
    if text.len() > MAX_TEXT_INPUT {
        return Ok(None);
    }
    match scan_full(text) {
        Some(raw) => finish(raw, ctx).map(Some),
        None => Ok(None),
    }
}

/// Parses an ISO 8601 date, time or date-time (Luxon `parseISODate`).
///
/// `Ok(None)` when the text does not match; `Err` when it matches but
/// names a zone that cannot be used (`UnsupportedZone`, or
/// `InvalidZoneOffset` for an offset beyond ±99:59).
#[cfg_attr(not(test), allow(dead_code))] // exercised by the unit tests only
pub(crate) fn parse_iso_date_time(text: &str, ctx: &Ctx) -> Result<Option<ParsedFields>> {
    Ok(parse_iso(text, ctx)?.map(|p| p.parsed))
}

/// Parses the end of an ISO interval (R§5.11, Luxon `parseISOIntervalEnd`):
/// the abbreviated forms first, then a full date-time.
///
/// Returns like [`parse_iso`]: the numeric offset beside a bracketed zone
/// is kept, so that the end of an interval is held to the same rule as
/// its start.
pub(crate) fn parse_iso_interval_end(text: &str, ctx: &Ctx) -> Result<Option<IsoParsed>> {
    if text.len() > MAX_TEXT_INPUT {
        return Ok(None);
    }
    match scan_dated(text, &END_FORMS).or_else(|| scan_full(text)) {
        Some(raw) => finish(raw, ctx).map(Some),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(text: &str) -> Option<DateObject> {
        scan_full(text).map(|raw| raw.fields)
    }

    fn date(y: i64, m: i64, d: i64) -> DateObject {
        DateObject::ymd(y, m, d).hms(0, 0, 0)
    }

    #[test]
    fn calendar_dates() {
        assert_eq!(fields("2016"), Some(date(2016, 1, 1)));
        assert_eq!(fields("2016-05"), Some(date(2016, 5, 1)));
        assert_eq!(fields("201605"), Some(date(2016, 5, 1)));
        assert_eq!(fields("2016-05-25"), Some(date(2016, 5, 25)));
        assert_eq!(fields("20160525"), Some(date(2016, 5, 25)));
        assert_eq!(fields("2016-0525"), Some(date(2016, 5, 25)));
        assert_eq!(fields("201605-25"), Some(date(2016, 5, 25)));
        assert_eq!(fields("+002016-05-25"), Some(date(2016, 5, 25)));
        assert_eq!(fields("-000001-01-01"), Some(date(-1, 1, 1)));
        assert_eq!(fields("-000000"), Some(date(0, 1, 1)));
        // ymd is tried before the time-only form.
        assert_eq!(fields("0924"), Some(date(924, 1, 1)));
        assert_eq!(fields("092415"), Some(date(924, 15, 1)));
        for bad in [
            "2016-5-25",
            "2016-05-2",
            "+2016-05-25",
            "20160",
            "2016--05",
            "2016-05-25-",
        ] {
            assert_eq!(fields(bad), None, "{bad}");
        }
    }

    #[test]
    fn week_and_ordinal_dates() {
        let week = |wy, wn, wd: Option<i64>| {
            let mut f = DateObject::new().week_year(wy).week_number(wn).hms(0, 0, 0);
            f.weekday = wd;
            Some(f)
        };
        assert_eq!(fields("2016-W21-3"), week(2016, 21, Some(3)));
        assert_eq!(fields("2016W213"), week(2016, 21, Some(3)));
        assert_eq!(fields("2016-W21"), week(2016, 21, None));
        assert_eq!(fields("2016W21"), week(2016, 21, None));
        assert_eq!(fields("2016-w21-3"), None);
        let ord = |y, o| Some(DateObject::new().year(y).ordinal(o).hms(0, 0, 0));
        assert_eq!(fields("2016-200"), ord(2016, 200));
        assert_eq!(fields("2016200"), ord(2016, 200));
        // The calendar form is tried first and takes this one.
        assert_eq!(fields("2016-2000"), Some(date(2016, 20, 0)));
        assert_eq!(fields("2016-20"), Some(date(2016, 20, 1)));
        assert_eq!(fields("2016-2001"), Some(date(2016, 20, 1)));
        assert_eq!(fields("2016-20000"), None);
    }

    #[test]
    fn times() {
        let t = |h, m, s| DateObject::new().hms(h, m, s);
        assert_eq!(fields("09:24"), Some(t(9, 24, 0)));
        assert_eq!(fields("09"), Some(t(9, 0, 0)));
        assert_eq!(fields("09:24:15.5"), Some(t(9, 24, 15).millisecond(500)));
        assert_eq!(
            fields("2016-05-25T09:24:15,123456"),
            Some(DateObject::ymd(2016, 5, 25).hms(9, 24, 15).millisecond(123))
        );
        assert_eq!(
            fields("2016-05-25t0924"),
            Some(DateObject::ymd(2016, 5, 25).hms(9, 24, 0))
        );
        for bad in [
            "T09:24",
            "2016-05-25 09:24",
            "2016-05-25T",
            "2016-05-25T9",
            "09:24:15.",
            "9",
        ] {
            assert_eq!(fields(bad), None, "{bad}");
        }
        let long = format!("09:24:15.{}", "1".repeat(31));
        assert_eq!(fields(&long), None);
        let ok = format!("09:24:15.{}", "1".repeat(30));
        assert_eq!(fields(&ok), Some(t(9, 24, 15).millisecond(111)));
    }

    #[test]
    fn offsets_and_brackets() {
        let raw = scan_full("2016-05-25T09:24:15+05:30[Europe/Paris]").unwrap();
        assert_eq!(raw.offset, Some(330));
        assert_eq!(raw.bracket, Some(Bracket::Name("Europe/Paris")));
        let raw = scan_full("09:24z").unwrap();
        assert_eq!((raw.offset, raw.bracket), (Some(0), None));
        let raw = scan_full("09:24[Etc/GMT+5]").unwrap();
        assert_eq!(
            (raw.offset, raw.bracket),
            (None, Some(Bracket::Name("Etc/GMT+5")))
        );
        let raw = scan_full("09:24-0530[-05:30]").unwrap();
        assert_eq!(
            (raw.offset, raw.bracket),
            (Some(-330), Some(Bracket::Offset(-330)))
        );
        for bad in [
            "09:24[",
            "09:24[]",
            "09:24[Europe/Paris",
            "09:24[5]",
            "09:24+5",
            "09:24[+05:30",
        ] {
            assert!(scan_full(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn interval_ends() {
        let end = |text| scan_dated(text, &END_FORMS).map(|raw| raw.fields);
        let zero = DateObject::new().hms(0, 0, 0);
        assert_eq!(end("15"), Some(zero.day(15)));
        assert_eq!(end("03-14"), Some(zero.month(3).day(14)));
        assert_eq!(end("03-"), Some(zero.month(3)));
        assert_eq!(end(""), Some(zero));
        assert_eq!(end("7"), Some(zero.weekday(7)));
        assert_eq!(end("W01-7"), Some(zero.week_number(1).weekday(7)));
        assert_eq!(end("100"), Some(zero.ordinal(100)));
        assert_eq!(
            end("11-15T12:00"),
            Some(DateObject::new().month(11).day(15).hms(12, 0, 0))
        );
        assert_eq!(end("T15:30"), Some(DateObject::new().hms(15, 30, 0)));
        // Not an abbreviated form: falls through to the full grammar.
        assert_eq!(end("15:30"), None);
        assert_eq!(end("2008-05-11"), None);
    }
    /// The end part of an interval is completed from the start (R§5.11).
    #[test]
    fn interval_ends_are_completed_from_the_start() {
        use crate::datetime::DateTime;
        use crate::datetime::create::CreateParams;
        use crate::options::DateTimeOptions;
        use crate::settings::{Settings, SettingsOverride};

        let _guard = Settings::scoped(
            SettingsOverride::builtin()
                .now(1_594_816_496_789)
                .zone("utc")
                .unwrap(),
        );
        let ctx = crate::settings::ctx();
        let end_of = |text: &str| -> (i64, i64) {
            let (s, e) = text.split_once('/').unwrap();
            let start = DateTime::from_iso_with(s, &DateTimeOptions::new().set_zone(true)).unwrap();
            let opts = DateTimeOptions::new()
                .zone(start.zone().clone())
                .set_zone(true);
            let cp = CreateParams {
                ctx: &ctx,
                opts: &opts,
                override_now: Some(start.to_millis()),
                format_name: "ISO 8601",
                input: e,
            };
            let parsed = parse_iso_interval_end(e, &ctx).unwrap();
            let end = crate::parse::parse_data_to_date_time(parsed, &cp).unwrap();
            (start.to_millis(), end.to_millis())
        };
        let utc = |y, mo, d, h, mi| DateTime::utc(y, mo, d, h, mi, 0, 0).unwrap().to_millis();
        assert_eq!(
            end_of("2007-03-01T13:00:00Z/2008-05-11T15:30:00Z"),
            (utc(2007, 3, 1, 13, 0), utc(2008, 5, 11, 15, 30))
        );
        assert_eq!(
            end_of("2007-12-14T13:30/15:30"),
            (utc(2007, 12, 14, 13, 30), utc(2007, 12, 14, 15, 30))
        );
        assert_eq!(
            end_of("2008-02-15/03-14"),
            (utc(2008, 2, 15, 0, 0), utc(2008, 3, 14, 0, 0))
        );
        assert_eq!(
            end_of("2007-11-13/15"),
            (utc(2007, 11, 13, 0, 0), utc(2007, 11, 15, 0, 0))
        );
        assert_eq!(
            end_of("2009-W01-1/W01-7"),
            (utc(2008, 12, 29, 0, 0), utc(2009, 1, 4, 0, 0))
        );
        assert_eq!(
            end_of("2009-W01-1/7"),
            (utc(2008, 12, 29, 0, 0), utc(2009, 1, 4, 0, 0))
        );
        assert_eq!(
            end_of("2009-001/100"),
            (utc(2009, 1, 1, 0, 0), utc(2009, 4, 10, 0, 0))
        );
        // The end inherits the offset of the start.
        assert_eq!(
            end_of("2007-11-13T09:00+05:00/11-15T12:00"),
            (utc(2007, 11, 13, 4, 0), utc(2007, 11, 15, 7, 0))
        );
        // No match is "unparsable" with the input and the format name.
        let opts = DateTimeOptions::new();
        let cp = CreateParams {
            ctx: &ctx,
            opts: &opts,
            override_now: None,
            format_name: "ISO 8601",
            input: "P1D",
        };
        let parsed = parse_iso_interval_end("P1D", &ctx).unwrap();
        let err = crate::parse::parse_data_to_date_time(parsed, &cp).unwrap_err();
        assert_eq!(
            err.explanation().as_deref(),
            Some("the input \"P1D\" can't be parsed as ISO 8601")
        );
        assert!(parse_iso_date_time("2016-05-25", &ctx).unwrap().is_some());
        assert!(parse_iso_date_time("nope", &ctx).unwrap().is_none());
        assert!(parse_iso_date_time("09:24[No/Zone]", &ctx).is_err());
    }
}
