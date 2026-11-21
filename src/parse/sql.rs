// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP5
//! SQL date, time and date-time grammar (R§5.9).
//!
//! Luxon's regular expressions:
//!
//! ```text
//! sqlYmd  = (\d{4})-(\d\d)-(\d\d)
//! sqlTime = timeBase ' '?(?:offset|(iana))?
//! ^sqlYmd(?: sqlTime)?$     or     ^sqlTime$
//! ```
#![deny(clippy::arithmetic_side_effects)]

use super::{fixed_zone, iana_name, named_zone, offset, time_base};
use crate::datetime::create::ParsedFields;
use crate::error::Result;
use crate::limits::MAX_TEXT_INPUT;
use crate::settings::Ctx;
use crate::unit::DateObject;
use crate::util::cursor::Cursor;

/// The zone part of SQL text, before any lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SqlZone<'a> {
    None,
    /// Minutes.
    Offset(i32),
    Name(&'a str),
}

/// `sqlTime` followed by the end of the input.
///
/// After the clock and an optional space, the offset reading is tried
/// before the name reading, as in the regular expression (`Z` is an
/// offset, `Zulu` is a name).
fn time_to_end<'a>(c: &mut Cursor<'a>, text: &'a str, f: &mut DateObject) -> Option<SqlZone<'a>> {
    let t = time_base(c)?;
    f.hour = Some(t.hour);
    f.minute = Some(t.minute);
    f.second = Some(t.second);
    f.millisecond = t.millisecond;
    c.eat(b' ');
    if c.is_eof() {
        return Some(SqlZone::None);
    }
    let mark = c.pos();
    if let Some(minutes) = offset(c) {
        if c.is_eof() {
            return Some(SqlZone::Offset(minutes));
        }
        c.reset(mark);
    }
    match iana_name(c, text) {
        Some(name) if c.is_eof() => Some(SqlZone::Name(name)),
        _ => None,
    }
}

/// `^sqlYmd(?: sqlTime)?$`
fn date_time<'a>(text: &'a str) -> Option<(DateObject, SqlZone<'a>)> {
    let mut c = Cursor::new(text);
    let year = c.digits_exact(4)?;
    if !c.eat(b'-') {
        return None;
    }
    let month = c.digits_exact(2)?;
    if !c.eat(b'-') {
        return None;
    }
    let day = c.digits_exact(2)?;
    // Luxon's extractor sets the clock to zero when there is no time.
    let mut f = DateObject::ymd(year, month, day).hms(0, 0, 0);
    if c.is_eof() {
        return Some((f, SqlZone::None));
    }
    if !c.eat(b' ') {
        return None;
    }
    let zone = time_to_end(&mut c, text, &mut f)?;
    Some((f, zone))
}

/// `^sqlTime$`
fn time_only<'a>(text: &'a str) -> Option<(DateObject, SqlZone<'a>)> {
    let mut c = Cursor::new(text);
    let mut f = DateObject::new();
    let zone = time_to_end(&mut c, text, &mut f)?;
    Some((f, zone))
}

/// Parses an SQL date, time or date-time (Luxon `parseSQL`).
///
/// `Ok(None)` when the text does not match; `Err` when it matches but
/// names a zone that cannot be used.
pub(crate) fn parse_sql(text: &str, ctx: &Ctx) -> Result<Option<ParsedFields>> {
    if text.len() > MAX_TEXT_INPUT {
        return Ok(None);
    }
    let Some((fields, zone)) = date_time(text).or_else(|| time_only(text)) else {
        return Ok(None);
    };
    let zone = match zone {
        SqlZone::None => None,
        SqlZone::Offset(minutes) => Some(fixed_zone(minutes)?),
        SqlZone::Name(name) => Some(named_zone(name, ctx)?),
    };
    Ok(Some(ParsedFields {
        fields,
        zone,
        specific_offset: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(text: &str) -> Option<(DateObject, SqlZone<'_>)> {
        date_time(text).or_else(|| time_only(text))
    }

    #[test]
    fn dates_and_times() {
        let d = DateObject::ymd(2017, 5, 15);
        assert_eq!(scan("2017-05-15"), Some((d.hms(0, 0, 0), SqlZone::None)));
        assert_eq!(
            scan("2017-05-15 09:12:34"),
            Some((d.hms(9, 12, 34), SqlZone::None))
        );
        assert_eq!(
            scan("2017-05-15 09:12:34.342"),
            Some((d.hms(9, 12, 34).millisecond(342), SqlZone::None))
        );
        assert_eq!(
            scan("09:12"),
            Some((DateObject::new().hms(9, 12, 0), SqlZone::None))
        );
        assert_eq!(
            scan("09:12 "),
            Some((DateObject::new().hms(9, 12, 0), SqlZone::None))
        );
        for bad in [
            "2017-05-15T09:12:34",
            "2017-5-15",
            "20170515",
            "2017-05-15  09:12",
            "2017-05-15 ",
            "",
        ] {
            assert_eq!(scan(bad), None, "{bad}");
        }
    }

    #[test]
    fn zones() {
        let zone = |text| scan(text).map(|(_, z)| z);
        assert_eq!(zone("09:12+06:00"), Some(SqlZone::Offset(360)));
        assert_eq!(zone("09:12 +06:00"), Some(SqlZone::Offset(360)));
        assert_eq!(zone("09:12 -0630"), Some(SqlZone::Offset(-390)));
        assert_eq!(zone("09:12Z"), Some(SqlZone::Offset(0)));
        assert_eq!(zone("09:12 z"), Some(SqlZone::Offset(0)));
        assert_eq!(zone("09:12 Zulu"), Some(SqlZone::Name("Zulu")));
        assert_eq!(zone("09:12 UTC"), Some(SqlZone::Name("UTC")));
        assert_eq!(
            zone("2017-05-15 09:12:34.342 America/Los_Angeles"),
            Some(SqlZone::Name("America/Los_Angeles"))
        );
        assert_eq!(zone("09:12 +abc"), Some(SqlZone::Name("+abc")));
        assert_eq!(zone("09:12 +06:0"), None);
        assert_eq!(zone("09:12  UTC"), None);
        assert_eq!(zone("09:12 UTC "), None);
    }
}
