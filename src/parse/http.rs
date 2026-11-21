// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP5
//! The three HTTP date forms (R§5.8): RFC 1123, RFC 850 and asctime.
//!
//! ```text
//! rfc1123: ^(Mon|…|Sun), (\d\d) (Jan|…|Dec) (\d{4}) (\d\d):(\d\d):(\d\d) GMT$
//! rfc850:  ^(Monday|…|Sunday), (\d\d)-(Jan|…|Dec)-(\d\d) (\d\d):(\d\d):(\d\d) GMT$
//! asctime: ^(Mon|…|Sun) (Jan|…|Dec) ( \d|\d\d) (\d\d):(\d\d):(\d\d) (\d{4})$
//! ```
#![deny(clippy::arithmetic_side_effects)]

use super::{MONTHS_SHORT, WEEKDAYS_LONG, WEEKDAYS_SHORT, eat_name, untruncate_year};
use crate::datetime::create::ParsedFields;
use crate::error::Result;
use crate::limits::MAX_TEXT_INPUT;
use crate::settings::Ctx;
use crate::unit::DateObject;
use crate::util::cursor::Cursor;
use crate::zone::TimeZone;

/// Consumes `lit` exactly.
fn lit(c: &mut Cursor<'_>, lit: &[u8]) -> Option<()> {
    if c.rest().starts_with(lit) {
        c.reset(c.pos().saturating_add(lit.len()));
        Some(())
    } else {
        None
    }
}

/// `(\d\d):(\d\d):(\d\d)`
fn clock(c: &mut Cursor<'_>, f: &mut DateObject) -> Option<()> {
    f.hour = Some(c.digits_exact(2)?);
    lit(c, b":")?;
    f.minute = Some(c.digits_exact(2)?);
    lit(c, b":")?;
    f.second = Some(c.digits_exact(2)?);
    Some(())
}

/// `Sun, 06 Nov 1994 08:49:37 GMT`
fn rfc1123(text: &str, _: &Ctx) -> Option<DateObject> {
    let mut c = Cursor::new(text);
    let mut f = DateObject::new();
    f.weekday = Some(eat_name(&mut c, &WEEKDAYS_SHORT)?);
    lit(&mut c, b", ")?;
    f.day = Some(c.digits_exact(2)?);
    lit(&mut c, b" ")?;
    f.month = Some(eat_name(&mut c, &MONTHS_SHORT)?);
    lit(&mut c, b" ")?;
    f.year = Some(c.digits_exact(4)?);
    lit(&mut c, b" ")?;
    clock(&mut c, &mut f)?;
    lit(&mut c, b" GMT")?;
    c.is_eof().then_some(f)
}

/// `Sunday, 06-Nov-94 08:49:37 GMT`
fn rfc850(text: &str, ctx: &Ctx) -> Option<DateObject> {
    let mut c = Cursor::new(text);
    let mut f = DateObject::new();
    f.weekday = Some(eat_name(&mut c, &WEEKDAYS_LONG)?);
    lit(&mut c, b", ")?;
    f.day = Some(c.digits_exact(2)?);
    lit(&mut c, b"-")?;
    f.month = Some(eat_name(&mut c, &MONTHS_SHORT)?);
    lit(&mut c, b"-")?;
    f.year = Some(untruncate_year(c.digits_exact(2)?, ctx));
    lit(&mut c, b" ")?;
    clock(&mut c, &mut f)?;
    lit(&mut c, b" GMT")?;
    c.is_eof().then_some(f)
}

/// `Sun Nov  6 08:49:37 1994`
fn asctime(text: &str, _: &Ctx) -> Option<DateObject> {
    let mut c = Cursor::new(text);
    let mut f = DateObject::new();
    f.weekday = Some(eat_name(&mut c, &WEEKDAYS_SHORT)?);
    lit(&mut c, b" ")?;
    f.month = Some(eat_name(&mut c, &MONTHS_SHORT)?);
    lit(&mut c, b" ")?;
    // `( \d|\d\d)`: a space and one digit, or two digits.
    f.day = Some(if c.eat(b' ') {
        c.digits_exact(1)?
    } else {
        c.digits_exact(2)?
    });
    lit(&mut c, b" ")?;
    clock(&mut c, &mut f)?;
    lit(&mut c, b" ")?;
    f.year = Some(c.digits_exact(4)?);
    c.is_eof().then_some(f)
}

/// Parses an HTTP date (Luxon `parseHTTPDate`); the zone is always UTC.
///
/// `Ok(None)` when the text does not match. The `Result` is there for
/// symmetry with the other parsers; this one has no error of its own.
pub(crate) fn parse_http(text: &str, ctx: &Ctx) -> Result<Option<ParsedFields>> {
    if text.len() > MAX_TEXT_INPUT {
        return Ok(None);
    }
    let forms: [fn(&str, &Ctx) -> Option<DateObject>; 3] = [rfc1123, rfc850, asctime];
    Ok(forms
        .iter()
        .find_map(|form| form(text, ctx))
        .map(|fields| ParsedFields {
            fields,
            zone: Some(TimeZone::UTC),
            specific_offset: None,
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Settings, SettingsOverride};

    fn fields(text: &str) -> Option<DateObject> {
        let _guard = Settings::scoped(SettingsOverride::builtin());
        let ctx = crate::settings::ctx();
        parse_http(text, &ctx).unwrap().map(|p| p.fields)
    }

    #[test]
    fn three_forms() {
        let want = DateObject::ymd(1994, 11, 6).hms(8, 49, 37).weekday(7);
        assert_eq!(fields("Sun, 06 Nov 1994 08:49:37 GMT"), Some(want));
        assert_eq!(fields("Sunday, 06-Nov-94 08:49:37 GMT"), Some(want));
        assert_eq!(fields("Sun Nov  6 08:49:37 1994"), Some(want));
        assert_eq!(fields("Sun Nov 06 08:49:37 1994"), Some(want));
        assert_eq!(
            fields("Monday, 06-Nov-60 08:49:37 GMT"),
            Some(want.year(2060).weekday(1))
        );
    }

    #[test]
    fn rejects_everything_else() {
        for bad in [
            "",
            "Sun, 6 Nov 1994 08:49:37 GMT",
            "Sun, 06 Nov 1994 08:49:37 UTC",
            "Sun, 06 Nov 1994 08:49:37 gmt",
            "sun, 06 Nov 1994 08:49:37 GMT",
            "Sun, 06 Nov 1994 08:49:37 GMT ",
            " Sun, 06 Nov 1994 08:49:37 GMT",
            "Sun, 06 Nov 94 08:49:37 GMT",
            "Sun, 06-Nov-94 08:49:37 GMT",
            "Sunday, 06-Nov-1994 08:49:37 GMT",
            "Sun Nov 6 08:49:37 1994",
            "Sun Nov   6 08:49:37 1994",
            "Sun Nov  6 08:49:37 94",
            "Sun Nov  6 08:49 1994",
        ] {
            assert_eq!(fields(bad), None, "{bad:?}");
        }
    }
}
