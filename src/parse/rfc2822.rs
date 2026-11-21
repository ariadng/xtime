// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP5
//! RFC 2822 date grammar (R§5.7): comments, obsolete zones, two-digit years.
//!
//! Luxon first replaces comments, line feeds and tabs by a space, collapses
//! white space and trims, then matches
//!
//! ```text
//! ^(?:(Mon|…|Sun),\s)?(\d{1,2})\s(Jan|…|Dec)\s(\d{2,4})\s(\d\d):(\d\d)(?::(\d\d))?\s
//!  (?:(UT|GMT|[ECMP][SD]T)|([Zz])|(?:([+-]\d\d)(\d\d)))$
//! ```
#![deny(clippy::arithmetic_side_effects)]

use super::{MONTHS_SHORT, WEEKDAYS_SHORT, eat_name, fixed_zone, signed_offset, untruncate_year};
use crate::datetime::create::ParsedFields;
use crate::error::Result;
use crate::limits::MAX_TEXT_INPUT;
use crate::settings::Ctx;
use crate::unit::DateObject;
use crate::util::ascii::is_js_whitespace;
use crate::util::cursor::Cursor;

/// The obsolete zone names with their offsets in minutes.
const OBSOLETE_ZONES: [(&str, i32); 10] = [
    ("GMT", 0),
    ("UT", 0),
    ("EDT", -240),
    ("EST", -300),
    ("CDT", -300),
    ("CST", -360),
    ("MDT", -360),
    ("MST", -420),
    ("PDT", -420),
    ("PST", -480),
];

/// Luxon `preprocessRFC2822`, in two linear passes.
///
/// Pass 1 replaces every comment `(...)` that contains no parenthesis, and
/// every line feed and tab, by a space. Pass 2 turns every run of white
/// space into one space and trims. (Luxon keeps a lone white-space
/// character as it is, but its expression accepts any white space
/// wherever it accepts a space, so the result matches the same texts.)
fn preprocess(text: &str) -> String {
    let mut pass1 = String::with_capacity(text.len().min(MAX_TEXT_INPUT));
    let mut chars = text.char_indices();
    while let Some((idx, ch)) = chars.next() {
        match ch {
            '\n' | '\t' => pass1.push(' '),
            '(' => {
                // The comment ends at the next parenthesis, if that one
                // closes. The search stops at the first parenthesis, so the
                // pass stays linear.
                let after = text.get(idx.saturating_add(1)..).unwrap_or("");
                match after.find(['(', ')']) {
                    Some(end) if after.as_bytes().get(end) == Some(&b')') => {
                        pass1.push(' ');
                        // Skip the comment body and the closing parenthesis.
                        let skip_to = idx.saturating_add(1).saturating_add(end);
                        for (i, _) in chars.by_ref() {
                            if i >= skip_to {
                                break;
                            }
                        }
                    }
                    _ => pass1.push('('),
                }
            }
            other => pass1.push(other),
        }
    }
    let mut out = String::with_capacity(pass1.len());
    let mut pending_space = false;
    for ch in pass1.chars() {
        if is_js_whitespace(ch) {
            pending_space = true;
        } else {
            if pending_space && !out.is_empty() {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        }
    }
    out
}

/// The zone: an obsolete name, `Z`, or `±hhmm`, in minutes.
///
/// With `release` (the published Luxon 3.7.2) `UT` is not a zone: the
/// release matches the name but has no offset for it and reports the
/// text as invalid.
fn zone(c: &mut Cursor<'_>, release: bool) -> Option<i32> {
    for (name, minutes) in OBSOLETE_ZONES {
        if c.rest().starts_with(name.as_bytes()) {
            if release && name == "UT" {
                return None;
            }
            c.reset(c.pos().saturating_add(name.len()));
            return Some(minutes);
        }
    }
    if c.eat_any(b"Zz").is_some() {
        return Some(0);
    }
    let sign = c.eat_any(b"+-")?;
    let hours = c.digits_exact(2)?;
    let minutes = c.digits_exact(2)?;
    signed_offset(sign == b'-', hours, minutes)
}

/// The grammar on preprocessed text. Returns the fields and the offset in
/// minutes.
fn scan(text: &str, ctx: &Ctx) -> Option<(DateObject, i32)> {
    let mut c = Cursor::new(text);
    let mut f = DateObject::new();
    // The weekday group is optional, but nothing else can start with a
    // letter, so it is read whenever a name is there.
    if let Some(weekday) = eat_name(&mut c, &WEEKDAYS_SHORT) {
        if !(c.eat(b',') && c.eat(b' ')) {
            return None;
        }
        f.weekday = Some(weekday);
    }
    let (day, _) = c.digits_range(1, 2)?;
    if !c.eat(b' ') {
        return None;
    }
    let month = eat_name(&mut c, &MONTHS_SHORT)?;
    if !c.eat(b' ') {
        return None;
    }
    let (year, year_digits) = c.digits_range(2, 4)?;
    if !c.eat(b' ') {
        return None;
    }
    let hour = c.digits_exact(2)?;
    if !c.eat(b':') {
        return None;
    }
    let minute = c.digits_exact(2)?;
    if c.eat(b':') {
        f.second = Some(c.digits_exact(2)?);
    }
    if !c.eat(b' ') {
        return None;
    }
    let offset = zone(&mut c, ctx.reference.is_release())?;
    if !c.is_eof() {
        return None;
    }
    f.year = Some(if year_digits == 2 {
        untruncate_year(year, ctx)
    } else {
        year
    });
    f.month = Some(month);
    f.day = Some(day);
    f.hour = Some(hour);
    f.minute = Some(minute);
    Some((f, offset))
}

/// Parses an RFC 2822 date (Luxon `parseRFC2822Date`). The zone is always
/// a fixed offset.
///
/// `Ok(None)` when the text does not match; `Err(InvalidZoneOffset)` for
/// an offset beyond ±99:59.
pub(crate) fn parse_rfc2822(text: &str, ctx: &Ctx) -> Result<Option<ParsedFields>> {
    if text.len() > MAX_TEXT_INPUT {
        return Ok(None);
    }
    let cleaned = preprocess(text);
    let Some((fields, offset)) = scan(&cleaned, ctx) else {
        return Ok(None);
    };
    Ok(Some(ParsedFields {
        fields,
        zone: Some(fixed_zone(offset)?),
        specific_offset: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Settings, SettingsOverride};

    #[test]
    fn preprocessing() {
        let cases = [
            ("a (comment) b", "a b"),
            ("a(b)c", "a c"),
            ("(a(b)c)", "(a c)"),
            ("a ( b", "a ( b"),
            ("a ) b ( c", "a ) b ( c"),
            ("  a \n\t b  ", "a b"),
            ("a\u{00A0}b", "a b"),
            ("a\rb", "a b"),
            ("()", ""),
            ("((()))", "(( ))"),
            ("(é)x(日本)", "x"),
            ("", ""),
        ];
        for (input, want) in cases {
            assert_eq!(preprocess(input), want, "{input:?}");
        }
    }

    #[test]
    fn grammar() {
        let _guard = Settings::scoped(SettingsOverride::builtin());
        let ctx = crate::settings::ctx();
        let base = DateObject::ymd(2016, 11, 25).hour(13).minute(23);
        assert_eq!(
            scan("Fri, 25 Nov 2016 13:23:12 +0600", &ctx),
            Some((base.second(12).weekday(5), 360))
        );
        assert_eq!(scan("25 Nov 2016 13:23 Z", &ctx), Some((base, 0)));
        assert_eq!(scan("25 Nov 2016 13:23 z", &ctx), Some((base, 0)));
        assert_eq!(scan("25 Nov 2016 13:23 UT", &ctx), Some((base, 0)));
        assert_eq!(scan("25 Nov 16 13:23 PST", &ctx), Some((base, -480)));
        assert_eq!(
            scan("25 Nov 61 13:23 -0000", &ctx),
            Some((base.year(1961), 0))
        );
        assert_eq!(scan("25 Nov 016 13:23 GMT", &ctx), Some((base.year(16), 0)));
        assert_eq!(
            scan("5 Nov 2016 13:23 EDT", &ctx),
            Some((base.day(5), -240))
        );
        for bad in [
            "fri, 25 Nov 2016 13:23:12 +0600",
            "Fri 25 Nov 2016 13:23:12 +0600",
            "25 nov 2016 13:23 Z",
            "25 Nov 2016 13:23",
            "25 Nov 2016 13:23 +06:00",
            "25 Nov 2016 13:23 A",
            "25 Nov 2016 13:23 gmt",
            "25 Nov 20161 13:23 Z",
            "125 Nov 2016 13:23 Z",
            "25 Nov 6 13:23 Z",
            "25 Nov 2016 1:23 Z",
            "25 Nov 2016 13:23: Z",
            "25 Nov 2016 13:23 Z ",
            "",
        ] {
            assert_eq!(scan(bad, &ctx), None, "{bad}");
        }
    }
}
