// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP5
//! Parsing: ISO 8601, RFC 2822, HTTP, SQL and token formats.
//!
//! Every parser is a hand-written byte-cursor matcher (no regex, no
//! recursion) that checks the input length cap first. Parsers produce
//! `datetime::create::ParsedFields`; [`parse_data_to_date_time`] turns
//! those into a `DateTime`.
//!
//! The grammars are Luxon's regular expressions (R§5.5–5.9). Each one is a
//! fixed list of straight-line variants tried in the priority order of the
//! regular expression, so the work is a small constant times the input
//! length.
#![deny(clippy::arithmetic_side_effects)]

pub(crate) mod datetime;
pub(crate) mod http;
pub(crate) mod iso;
pub(crate) mod rfc2822;
pub(crate) mod sql;
pub(crate) mod tokens;

use crate::datetime::DateTime;
use crate::datetime::create::{CreateParams, ParsedFields, from_fields};
use crate::error::{Error, Result};
use crate::settings::Ctx;
use crate::util::cursor::Cursor;
use crate::zone::{FixedOffsetZone, IanaZone, TimeZone, ToZone};

/// English short month names, as the technical formats spell them.
pub(super) const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// English short weekday names, Monday first.
pub(super) const WEEKDAYS_SHORT: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// English long weekday names, Monday first.
pub(super) const WEEKDAYS_LONG: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Longest fraction of a second the grammars accept, in digits.
const MAX_FRACTION_DIGITS: usize = 30;

/// Longest component of a zone name the grammars accept, in bytes.
const MAX_NAME_COMPONENT: usize = 256;

/// Luxon `parseDataToDateTime` (R§5.6) for the result of the ISO grammar:
/// builds the `DateTime`, applying the zone rules of the string parsers.
/// `None` gives `Unparsable` with the input and format name of `cp`.
///
/// This is where a numeric offset beside a bracketed zone is judged, for
/// `from_iso` and for both ends of an interval alike: by default the zone
/// must have that offset at that wall time ([`build`]), and `Z` means the
/// UTC instant ([`build_zulu`]); with the lenient option the zone decides
/// ([`build_with_offset_hint`]).
pub(crate) fn parse_data_to_date_time(
    found: Option<iso::IsoParsed>,
    cp: &CreateParams<'_>,
) -> Result<DateTime> {
    let Some(found) = found else {
        return build(None, cp, None);
    };
    match found.offset_beside_zone {
        Some(offset) if cp.opts.resolved_strict_offset(cp.ctx) => {
            if found.zulu_beside_zone {
                build_zulu(found.parsed, cp)
            } else {
                build(Some(found.parsed), cp, Some(offset))
            }
        }
        Some(offset) => build_with_offset_hint(found.parsed, cp, offset),
        None => build(Some(found.parsed), cp, None),
    }
}

/// Builds the `DateTime` of parsed fields, with the offset check of RFC 9557 (the
/// default; see `DateTimeOptions::strict_offset`): `must_have_offset` is
/// the numeric offset (seconds) the text gave next to a bracketed zone. It
/// is used as the offset guess, and the zone must really have that offset
/// at that wall time: the result has exactly that offset and the wall
/// time of the text. Anything else is an "offset mismatch" error.
/// The reason of the error for an offset the zone of the text does not
/// have at that time.
pub(super) const OFFSET_MISMATCH: &str = "offset mismatch";

pub(super) fn build(
    parsed: Option<ParsedFields>,
    cp: &CreateParams<'_>,
    must_have_offset: Option<i32>,
) -> Result<DateTime> {
    let Some(mut parsed) = parsed.filter(|p| !p.fields.is_empty() || p.zone.is_some()) else {
        return Err(Error::unparsable(cp.input, cp.format_name));
    };
    if must_have_offset.is_some() {
        parsed.specific_offset = must_have_offset;
    }
    let inst = from_fields(&parsed, cp)?;
    if let Some(expected) = must_have_offset {
        // A wall time the zone skips was moved to another one: the offset
        // of the text cannot be right for it either.
        if inst.offset_seconds() != expected || inst.was_hole() {
            return Err(Error::custom(
                OFFSET_MISMATCH,
                Some(format!(
                    "the offset of the input does not match the zone \"{}\" at that time",
                    crate::error::echo(&inst.zone_name())
                )),
            ));
        }
    }
    in_requested_zone(inst, cp)
}

/// The last step of every parser: the value stays in the zone of the text
/// with `set_zone`, and moves to the zone of the options otherwise.
fn in_requested_zone(inst: DateTime, cp: &CreateParams<'_>) -> Result<DateTime> {
    if cp.opts.set_zone {
        Ok(inst)
    } else {
        let zone = cp.opts.resolved_zone(cp.ctx)?;
        inst.set_zone(&zone)
    }
}

/// [`parse_data_to_date_time`] for text that ends in `Z[Zone]`. Following
/// RFC 9557, `Z` says that the clock fields are UTC and nothing about the
/// local offset: the instant is read in UTC and then expressed in the zone.
fn build_zulu(mut parsed: ParsedFields, cp: &CreateParams<'_>) -> Result<DateTime> {
    let zone = parsed.zone.replace(TimeZone::UTC);
    parsed.specific_offset = None;
    let inst = from_fields(&parsed, cp)?;
    let inst = match zone {
        Some(zone) => inst.set_zone(&zone)?,
        None => inst,
    };
    in_requested_zone(inst, cp)
}

/// [`parse_data_to_date_time`] for text that has a numeric offset next to
/// a bracketed zone (`…+10:30[Australia/Lord_Howe]`), in the lenient mode
/// (`strict_offset(false)`). The zone decides, as in Luxon, but when the wall time occurs
/// twice in the zone and the offset names one of the two instants, that
/// instant is taken, so that `to_iso` with the bracketed zone reads back
/// to the same instant. An offset the zone does not have at that time is
/// ignored as before. `Disambiguation::LuxonCompat` keeps Luxon's rule.
fn build_with_offset_hint(
    parsed: ParsedFields,
    cp: &CreateParams<'_>,
    hint: i32,
) -> Result<DateTime> {
    if cp.opts.resolved_disambiguation(cp.ctx) != crate::options::Disambiguation::LuxonCompat {
        let mut hinted = parsed.clone();
        hinted.specific_offset = Some(hint);
        if let Ok(inst) = from_fields(&hinted, cp) {
            if inst.offset_seconds() == hint && !inst.was_hole() {
                return in_requested_zone(inst, cp);
            }
        }
    }
    build(Some(parsed), cp, None)
}

/// `InputTooLong` when `text` is longer than `max` bytes.
pub(super) fn check_len(text: &str, max: usize) -> Result<()> {
    if text.len() > max {
        return Err(Error::InputTooLong {
            len: text.len(),
            max,
        });
    }
    Ok(())
}

/// Luxon `untruncateYear`: a year up to 99 is completed with the two-digit
/// cutoff year of the settings.
pub(super) fn untruncate_year(year: i64, ctx: &Ctx) -> i64 {
    if year > 99 {
        year
    } else if year > i64::from(ctx.cutoff_year) {
        year.saturating_add(1900)
    } else {
        year.saturating_add(2000)
    }
}

/// Luxon `signedOffset`: minutes take the sign of the hours, including
/// `-00`. The one place where the parts of a numeric offset found in text
/// become minutes.
///
/// `None` when the minutes are above 59 or the hours above 99 (the range
/// of a fixed zone). Luxon accepts minutes up to 99 and reads `+05:99` as
/// +06:39; xtime refuses such text in every parser.
pub(super) fn signed_offset(negative: bool, hours: i64, minutes: i64) -> Option<i32> {
    if !(0..=99).contains(&hours) || !(0..=59).contains(&minutes) {
        return None;
    }
    // At most 99 * 60 + 59.
    let total = i32::try_from(hours.saturating_mul(60).saturating_add(minutes)).ok()?;
    Some(if negative {
        total.saturating_neg()
    } else {
        total
    })
}

/// The fixed zone of an offset in minutes found in text.
pub(super) fn fixed_zone(minutes: i32) -> Result<TimeZone> {
    FixedOffsetZone::instance(minutes)?.to_zone()
}

/// The IANA zone of a name found in text (Luxon `IANAZone.create`). The
/// name goes through the zone name check of the database before anything
/// is looked up. `UTC` and `GMT` resolve even without a database.
pub(super) fn named_zone(name: &str, ctx: &Ctx) -> Result<TimeZone> {
    match IanaZone::create_in(name, &ctx.tz_source) {
        Ok(zone) => zone.to_zone(),
        Err(_) if name.eq_ignore_ascii_case("utc") || name.eq_ignore_ascii_case("gmt") => {
            Ok(TimeZone::UTC)
        }
        Err(e) => Err(e),
    }
}

/// The 1-based index of the name the input continues with. The names of a
/// list never start with one another, so at most one can match.
pub(super) fn eat_name(c: &mut Cursor<'_>, names: &[&str]) -> Option<i64> {
    let mut index: i64 = 0;
    for name in names {
        index = index.saturating_add(1);
        if c.rest().starts_with(name.as_bytes()) {
            c.reset(c.pos().saturating_add(name.len()));
            return Some(index);
        }
    }
    None
}

/// `:?(\d\d)` as an optional group: an optional separator and two digits.
/// Consumes nothing when the digits are missing.
pub(super) fn sep_two_digits(c: &mut Cursor<'_>, sep: u8) -> Option<i64> {
    let mark = c.pos();
    c.eat(sep);
    match c.digits_exact(2) {
        Some(v) => Some(v),
        None => {
            c.reset(mark);
            None
        }
    }
}

/// The clock part of ISO and SQL text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TimeBase {
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    /// Present only when the text has a fraction.
    pub millisecond: Option<i64>,
}

/// Luxon `isoTimeBaseRegex`:
/// `(\d\d)(?::?(\d\d)(?::?(\d\d)(?:[.,](\d{1,30}))?)?)?`.
///
/// Every optional part is taken when it is there: whatever may follow a
/// time (end of input, an offset, a zone, a space) starts with none of the
/// characters an optional part starts with, so the greedy reading is the
/// only one a backtracking matcher could succeed with.
///
/// The fraction is truncated to milliseconds, never rounded.
pub(super) fn time_base(c: &mut Cursor<'_>) -> Option<TimeBase> {
    let hour = c.digits_exact(2)?;
    let mut time = TimeBase {
        hour,
        minute: 0,
        second: 0,
        millisecond: None,
    };
    let Some(minute) = sep_two_digits(c, b':') else {
        return Some(time);
    };
    time.minute = minute;
    let Some(second) = sep_two_digits(c, b':') else {
        return Some(time);
    };
    time.second = second;
    let mark = c.pos();
    if c.eat_any(b".,").is_some() {
        let digits = c.take_while(MAX_FRACTION_DIGITS, |b| b.is_ascii_digit());
        if digits.is_empty() {
            c.reset(mark);
        } else {
            time.millisecond = Some(millis_from_fraction(digits.iter().copied()));
        }
    }
    Some(time)
}

/// Milliseconds of a fraction given as ASCII digits: the first three
/// digits, padded with zeros (`5` is 500, `1239` is 123).
pub(super) fn millis_from_fraction(digits: impl Iterator<Item = u8>) -> i64 {
    let mut value: i64 = 0;
    let mut taken = 0u8;
    for b in digits.take(3) {
        // At most three digits: the value stays below 1000.
        value = value
            .saturating_mul(10)
            .saturating_add(i64::from(b.wrapping_sub(b'0').min(9)));
        taken = taken.saturating_add(1);
    }
    while taken < 3 {
        value = value.saturating_mul(10);
        taken = taken.saturating_add(1);
    }
    value
}

/// Luxon `offsetRegex`: `(?:([Zz])|([+-]\d\d)(?::?(\d\d))?)`, in minutes.
/// Consumes nothing when there is no offset, and also when the minutes are
/// above 59 (the text is then not an offset at all).
pub(super) fn offset(c: &mut Cursor<'_>) -> Option<i32> {
    if c.eat_any(b"Zz").is_some() {
        return Some(0);
    }
    let mark = c.pos();
    let sign = c.eat_any(b"+-")?;
    let Some(hours) = c.digits_exact(2) else {
        c.reset(mark);
        return None;
    };
    let minutes = sep_two_digits(c, b':').unwrap_or(0);
    let found = signed_offset(sign == b'-', hours, minutes);
    if found.is_none() {
        c.reset(mark);
    }
    found
}

fn name_first(b: u8) -> bool {
    b.is_ascii_alphabetic() || matches!(b, b'_' | b'+' | b'-')
}

fn name_rest(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-')
}

/// Luxon `ianaRegex`:
/// `[A-Za-z_+-]{1,256}(?::?\/[A-Za-z0-9_+-]{1,256}(?:\/[A-Za-z0-9_+-]{1,256})?)?`.
///
/// Returns the matched text; whether it names a zone is decided later by
/// [`named_zone`]. Consumes nothing when there is no name.
pub(super) fn iana_name<'a>(c: &mut Cursor<'a>, text: &'a str) -> Option<&'a str> {
    let start = c.pos();
    if c.take_while(MAX_NAME_COMPONENT, name_first).is_empty() {
        return None;
    }
    let mark = c.pos();
    c.eat(b':');
    if c.eat(b'/') && !c.take_while(MAX_NAME_COMPONENT, name_rest).is_empty() {
        let mark = c.pos();
        if !(c.eat(b'/') && !c.take_while(MAX_NAME_COMPONENT, name_rest).is_empty()) {
            c.reset(mark);
        }
    } else {
        c.reset(mark);
    }
    match text.get(start..c.pos()) {
        Some(name) => Some(name),
        None => {
            c.reset(start);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_base_reads_greedily() {
        type Case = (&'static str, (i64, i64, i64, Option<i64>), usize);
        let cases: [Case; 9] = [
            ("09", (9, 0, 0, None), 2),
            ("09:24", (9, 24, 0, None), 5),
            ("0924", (9, 24, 0, None), 4),
            ("09:2415", (9, 24, 15, None), 7),
            ("092415.5", (9, 24, 15, Some(500)), 8),
            ("09:24:15,123456", (9, 24, 15, Some(123)), 15),
            ("09:24:15.", (9, 24, 15, None), 8),
            ("09:2", (9, 0, 0, None), 2),
            ("09:24.5", (9, 24, 0, None), 5),
        ];
        for (text, (h, m, s, ms), end) in cases {
            let mut c = Cursor::new(text);
            let t = time_base(&mut c).unwrap();
            assert_eq!((t.hour, t.minute, t.second, t.millisecond), (h, m, s, ms));
            assert_eq!(c.pos(), end, "{text}");
        }
        assert!(time_base(&mut Cursor::new("9:24")).is_none());
        // 31 fraction digits: 30 are taken, one is left over.
        let long = format!("10:00:00.{}", "1".repeat(31));
        let mut c = Cursor::new(&long);
        assert!(time_base(&mut c).is_some());
        assert_eq!(c.remaining(), 1);
    }

    #[test]
    fn offsets() {
        let cases = [
            ("Z", Some(0), 1),
            ("z", Some(0), 1),
            ("+05", Some(300), 3),
            ("+0530", Some(330), 5),
            ("-05:30", Some(-330), 6),
            ("-00:30", Some(-30), 6),
            ("+5", None, 0),
            ("+05:3", Some(300), 3),
            ("05", None, 0),
            ("+99:59", Some(5999), 6),
            // C10: minutes above 59 are not an offset.
            ("+99:99", None, 0),
            ("+05:60", None, 0),
            ("-0599", None, 0),
        ];
        for (text, want, end) in cases {
            let mut c = Cursor::new(text);
            assert_eq!(offset(&mut c), want, "{text}");
            assert_eq!(c.pos(), end, "{text}");
        }
    }

    #[test]
    fn zone_names() {
        let cases = [
            ("Europe/Paris", Some("Europe/Paris")),
            (
                "America/Argentina/Buenos_Aires",
                Some("America/Argentina/Buenos_Aires"),
            ),
            ("Etc/GMT+5", Some("Etc/GMT+5")),
            ("UTC", Some("UTC")),
            ("GMT0", Some("GMT")),
            ("Europe/", Some("Europe")),
            ("Europe:/Paris", Some("Europe:/Paris")),
            ("Europe:Paris", Some("Europe")),
            ("a/b/c/d", Some("a/b/c")),
            ("5x", None),
            ("", None),
        ];
        for (text, want) in cases {
            let mut c = Cursor::new(text);
            assert_eq!(iana_name(&mut c, text), want, "{text}");
            assert_eq!(c.pos(), want.map_or(0, str::len), "{text}");
        }
    }

    #[test]
    fn fractions_are_truncated() {
        assert_eq!(millis_from_fraction(b"5".iter().copied()), 500);
        assert_eq!(millis_from_fraction(b"05".iter().copied()), 50);
        assert_eq!(millis_from_fraction(b"1239".iter().copied()), 123);
        assert_eq!(millis_from_fraction(b"9999999999".iter().copied()), 999);
        assert_eq!(millis_from_fraction(b"".iter().copied()), 0);
    }

    #[test]
    fn offsets_keep_the_sign_of_zero_hours() {
        assert_eq!(signed_offset(true, 0, 30), Some(-30));
        assert_eq!(signed_offset(false, 5, 30), Some(330));
        assert_eq!(signed_offset(true, 99, 59), Some(-5999));
        assert_eq!(signed_offset(true, 99, 99), None);
        assert_eq!(signed_offset(false, 5, 60), None);
        assert_eq!(signed_offset(false, 100, 0), None);
        assert_eq!(signed_offset(false, -1, 0), None);
    }
}
