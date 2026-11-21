// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP5
//! The `from_format` engine (R§5.3): `TokenParser`, `Explain`, digit
//! parsing in every numbering system.
//!
//! Luxon turns a format into one regular expression, `^(u1)(u2)…(un)$`
//! with the flag `i`, and lets a backtracking matcher find the groups.
//! Here every token becomes a [`Matcher`] that lists, for an input
//! position, the places where it can end, in the order a backtracking
//! matcher would try them. [`search`] walks those lists depth first with
//! an explicit stack. No matcher depends on what an earlier one captured,
//! so a pair (token, position) that failed once fails always; such pairs
//! are remembered and never expanded again. The first complete path is
//! therefore the match a backtracking matcher reports, found in time
//! bounded by tokens × positions × choices, with a step budget on top.
#![deny(clippy::arithmetic_side_effects)]

use super::{check_len, fixed_zone, millis_from_fraction, named_zone, untruncate_year};
use crate::datetime::create::ParsedFields;
use crate::error::{Error, Result};
use crate::format::presets::macro_expansion;
use crate::format::tokens::{FormatToken, tokenize};
use crate::limits::{MAX_FORMAT_STRING, MAX_PARSE_TOKENS};
use crate::locale::{LocaleConfig, NumberingSystem};
use crate::options::LocaleOptions;
use crate::settings::Ctx;
use crate::unit::DateObject;
use crate::util::ascii::{is_js_whitespace, is_js_whitespace_only};
use crate::zone::TimeZone;

/// Upper bound on the work of one match, in elementary steps. A format
/// and input that need more are reported as not matching.
const STEP_BUDGET: usize = 4_000_000;

/// Longest text the `z` token matches, in characters.
const MAX_ZONE_TOKEN: usize = 256;

/// The message of Luxon's `ConflictingSpecificationError` for `a` with `H`.
pub(super) const MERIDIEM_CONFLICT: &str = "Can't include meridiem when specifying 24-hour format";

/// One piece of a name: Luxon turns `.` into an optional dot and any white
/// space into "one white-space character".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Atom {
    /// A character, compared case-insensitively (stored canonical).
    Char(char),
    /// An optional `.` inside the name.
    Dot,
    /// One white-space character.
    Ws,
    /// A space or U+00A0: the only white space the published 3.7.2
    /// release treats as interchangeable inside a name.
    Blank,
}

/// One alternative of a name list.
#[derive(Debug, Clone)]
struct Name {
    /// The name as the locale spells it.
    text: String,
    /// The name without its trailing dots.
    atoms: Vec<Atom>,
    /// Number of dots at the end of the name. Each is optional, and they
    /// are the only place where one name can end at several positions.
    trailing_dots: usize,
    /// Luxon `stripInsensitivities`: no dots, plain spaces, lower case.
    stripped: String,
    /// Built with the white-space rule of the published 3.7.2 release:
    /// only a space and U+00A0 are interchangeable.
    blank_only: bool,
    /// The value the name stands for.
    value: i64,
}

/// What a token accepts.
#[derive(Debug, Clone)]
enum Matcher {
    /// `\d{min,max}` in the numbering system of the parser; longest first.
    Digits { min: u8, max: u8 },
    /// An alternation of names, in list order.
    OneOf(Vec<Name>),
    /// `([+-]\d{1,2})(?::(\d{2}))?` with `colon`, else
    /// `([+-]\d{1,2})(\d{2})?`.
    Offset { colon: bool },
    /// `[a-z_+-/]{1,256}?` plus digits; shortest first.
    ZoneName,
    /// `[^\S\n\r]`: one white-space character that is not a line break.
    Space,
    /// The text itself (stored canonical), compared case-insensitively.
    Literal(Vec<char>),
    /// Text that a macro token expanded into (stored canonical), compared
    /// case-insensitively, where every white-space character of the text
    /// accepts any one white-space character that is not a line break.
    MacroLiteral(Vec<char>),
}

/// How the matched text becomes a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Deser {
    /// Nothing is stored (literals).
    Skip,
    /// An integer.
    Int,
    /// An integer completed by the two-digit cutoff year.
    TwoDigitYear,
    /// The digits themselves (a fraction of a second).
    Fraction,
    /// The value of the matched name.
    Name,
    /// A UTC offset in minutes.
    Offset,
    /// The matched text.
    Text,
}

/// A compiled token.
#[derive(Debug, Clone)]
struct Unit {
    matcher: Matcher,
    deser: Deser,
    /// The key the value is stored under: the first letter of the token.
    key: Option<char>,
    /// The piece of Luxon's regular expression this unit stands for.
    source: String,
}

/// JavaScript's case folding for regular expressions without the `u`
/// flag: the simple upper-case mapping, except that a non-ASCII character
/// never folds to an ASCII one, and characters outside the basic plane do
/// not fold at all.
fn canon(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_uppercase();
    }
    if u32::from(c) > 0xFFFF {
        return c;
    }
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(u), None) if !u.is_ascii() && u32::from(u) <= 0xFFFF => u,
        _ => c,
    }
}

/// The class of the `z` token: Luxon's `[a-z_+-/]` (the range `+-/` is
/// `+`, `,`, `-`, `.`, `/`), plus digits so that `Etc/GMT+5` can be read.
fn zone_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | ',' | '-' | '.' | '/')
}

/// `[^\S\n\r]`
fn space_char(c: char) -> bool {
    is_js_whitespace(c) && c != '\n' && c != '\r'
}

/// `true` for the two characters the published 3.7.2 release reads as
/// one inside a name: the space and the no-break space.
fn blank_char(c: char) -> bool {
    c == ' ' || c == '\u{a0}'
}

/// Builds a name with the white-space rule of Luxon master (`release`
/// false: any white space matches any white space) or of the published
/// 3.7.2 release (`release` true: only a space and U+00A0 are
/// interchangeable; every other character must be itself).
fn build_name_for(text: &str, value: i64, release: bool) -> Name {
    let mut atoms: Vec<Atom> = text
        .chars()
        .map(|c| {
            if c == '.' {
                Atom::Dot
            } else if release {
                if blank_char(c) {
                    Atom::Blank
                } else {
                    Atom::Char(canon(c))
                }
            } else if is_js_whitespace(c) {
                Atom::Ws
            } else {
                Atom::Char(canon(c))
            }
        })
        .collect();
    let mut trailing_dots = 0usize;
    while atoms.last() == Some(&Atom::Dot) {
        atoms.pop();
        trailing_dots = trailing_dots.saturating_add(1);
    }
    Name {
        text: text.to_string(),
        atoms,
        trailing_dots,
        stripped: strip_insensitivities(text.chars(), release),
        blank_only: release,
        value,
    }
}

/// Luxon `stripInsensitivities`: without dots, white space as a plain
/// space (with `release`, only the space and U+00A0), in lower case.
fn strip_insensitivities(chars: impl Iterator<Item = char>, release: bool) -> String {
    let plain: String = chars
        .filter(|c| *c != '.')
        .map(|c| {
            let space = if release {
                blank_char(c)
            } else {
                is_js_whitespace(c)
            };
            if space { ' ' } else { c }
        })
        .collect();
    plain.to_lowercase()
}

/// A name list whose values count up from `start`.
fn names<T: AsRef<str>>(list: &[T], start: i64) -> Vec<Name> {
    let mut out = Vec::with_capacity(list.len());
    let mut value = start;
    let release = crate::settings::release372();
    for text in list {
        out.push(build_name_for(text.as_ref(), value, release));
        value = value.saturating_add(1);
    }
    out
}

/// Weekday names. Luxon's parser reads `EEE` with the stand-alone names
/// and `ccc` with the format names (the reverse of its formatter); the
/// names of the other form are accepted after them, so text written by
/// `to_format` reads back in every locale. Only input Luxon would reject
/// is affected.
fn weekday_names<T: AsRef<str>>(first: &[T], second: &[T]) -> Vec<Name> {
    let mut out = names(first, 1);
    for extra in names(second, 1) {
        if !out.iter().any(|n| n.text == extra.text) {
            out.push(extra);
        }
    }
    out
}

/// The digit class of a numbering system as Luxon writes it.
fn digit_class(ns: NumberingSystem) -> String {
    if ns == NumberingSystem::Latn {
        return "\\d".to_string();
    }
    let digits = ns.digits();
    if ns == NumberingSystem::Hanidec {
        let all: String = digits.iter().collect();
        return format!("[{all}]");
    }
    match (digits.first(), digits.last()) {
        (Some(zero), Some(nine)) => format!("[{zero}-{nine}]"),
        _ => "\\d".to_string(),
    }
}

/// `\d{min,max}` written like Luxon's `digitRegex`.
fn digits_source(ns: NumberingSystem, min: u8, max: u8) -> String {
    let class = digit_class(ns);
    if min == max {
        if min == 1 {
            class
        } else {
            format!("{class}{{{min}}}")
        }
    } else {
        format!("{class}{{{min},{max}}}")
    }
}

/// Luxon `escapeToken`.
fn escape_token(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let special = matches!(
            c,
            '-' | '['
                | ']'
                | '{'
                | '}'
                | '('
                | ')'
                | '*'
                | '+'
                | '?'
                | '.'
                | ','
                | '\\'
                | '^'
                | '$'
                | '|'
                | '#'
        ) || is_js_whitespace(c);
        if special {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Luxon `fixListRegex` over a whole list.
fn names_source(list: &[Name]) -> String {
    let mut out = String::new();
    for (i, name) in list.iter().enumerate() {
        if i > 0 {
            out.push('|');
        }
        for c in name.text.chars() {
            if c == '.' {
                out.push_str("\\.?");
            } else if name.blank_only {
                if blank_char(c) {
                    out.push_str("[ \u{a0}]");
                } else {
                    out.push(c);
                }
            } else if is_js_whitespace(c) {
                out.push_str("\\s");
            } else {
                out.push(c);
            }
        }
    }
    out
}

fn literal_unit(text: &str) -> Unit {
    Unit {
        matcher: Matcher::Literal(text.chars().map(canon).collect()),
        deser: Deser::Skip,
        key: None,
        source: escape_token(text),
    }
}

/// The unit of a literal part of a macro expansion that holds white space
/// next to other text (`" г."`, `", "`).
///
/// Luxon wants such a part character for character, and what the
/// character is depends on the host's ICU and even on the zone: Luxon
/// itself prints U+202F before the Russian `г.` in UTC and a plain space in
/// an IANA zone, and reads back only the one its expansion happens to hold.
/// xtime reads every white-space character of such a part as "one
/// white-space character that is not a line break", the rule Luxon applies
/// to a part made of white space only. Text written by either form parses.
fn macro_literal_unit(text: &str) -> Unit {
    let mut source = String::with_capacity(text.len());
    let mut one = [0u8; 4];
    for c in text.chars() {
        if space_char(c) {
            source.push_str("[^\\S\\n\\r]");
        } else {
            source.push_str(&escape_token(c.encode_utf8(&mut one)));
        }
    }
    Unit {
        matcher: Matcher::MacroLiteral(text.chars().map(canon).collect()),
        deser: Deser::Skip,
        key: None,
        source,
    }
}

/// Luxon `unitForToken`.
fn unit_for_token(token: &FormatToken, loc: &LocaleConfig, ns: NumberingSystem) -> Unit {
    if token.literal {
        return literal_unit(&token.val);
    }
    let key = token.val.chars().next();
    let digits = |min: u8, max: u8, deser: Deser| Unit {
        matcher: Matcher::Digits { min, max },
        deser,
        key,
        source: digits_source(ns, min, max),
    };
    let one_of = |list: Vec<Name>| Unit {
        source: names_source(&list),
        matcher: Matcher::OneOf(list),
        deser: Deser::Name,
        key,
    };
    let data = loc.data();
    match token.val.as_str() {
        "G" => match data.eras.first() {
            Some(short) => one_of(names(short, 0)),
            None => literal_unit(&token.val),
        },
        "GG" => match data.eras.get(1) {
            Some(long) => one_of(names(long, 0)),
            None => literal_unit(&token.val),
        },
        "y" => digits(1, 6, Deser::Int),
        "yy" | "kk" => digits(2, 4, Deser::TwoDigitYear),
        "yyyy" | "kkkk" => digits(4, 4, Deser::Int),
        "yyyyy" => digits(4, 6, Deser::Int),
        "yyyyyy" => digits(6, 6, Deser::Int),
        "M" | "L" | "d" | "H" | "h" | "m" | "q" | "s" | "W" => digits(1, 2, Deser::Int),
        "MM" | "LL" | "dd" | "HH" | "hh" | "mm" | "qq" | "ss" | "WW" => digits(2, 2, Deser::Int),
        "MMM" => one_of(names(&data.months.format.short, 1)),
        "MMMM" => one_of(names(&data.months.format.long, 1)),
        "LLL" => one_of(names(&data.months.standalone.short, 1)),
        "LLLL" => one_of(names(&data.months.standalone.long, 1)),
        "o" | "S" => digits(1, 3, Deser::Int),
        "ooo" | "SSS" => digits(3, 3, Deser::Int),
        "u" => digits(1, 9, Deser::Fraction),
        "uu" => digits(1, 2, Deser::Fraction),
        "uuu" | "E" | "c" => digits(1, 1, Deser::Int),
        "a" => one_of(names(&data.meridiems, 0)),
        "EEE" => one_of(weekday_names(
            &data.weekdays.standalone.short,
            &data.weekdays.format.short,
        )),
        "EEEE" => one_of(weekday_names(
            &data.weekdays.standalone.long,
            &data.weekdays.format.long,
        )),
        "ccc" => one_of(weekday_names(
            &data.weekdays.format.short,
            &data.weekdays.standalone.short,
        )),
        "cccc" => one_of(weekday_names(
            &data.weekdays.format.long,
            &data.weekdays.standalone.long,
        )),
        "Z" | "ZZ" => Unit {
            matcher: Matcher::Offset { colon: true },
            deser: Deser::Offset,
            key,
            source: format!(
                "([+-]{})(?::({}))?",
                digits_source(ns, 1, 2),
                digits_source(ns, 2, 2)
            ),
        },
        "ZZZ" => Unit {
            matcher: Matcher::Offset { colon: false },
            deser: Deser::Offset,
            key,
            source: format!(
                "([+-]{})({})?",
                digits_source(ns, 1, 2),
                digits_source(ns, 2, 2)
            ),
        },
        "z" => Unit {
            matcher: Matcher::ZoneName,
            deser: Deser::Text,
            key,
            source: "[a-z0-9_+-/]{1,256}?".to_string(),
        },
        // Where a macro token expanded into white space.
        " " => Unit {
            matcher: Matcher::Space,
            deser: Deser::Text,
            key,
            source: "[^\\S\\n\\r]".to_string(),
        },
        _ => literal_unit(&token.val),
    }
}

/// `true` for the pieces of a macro expansion that are plain text: quoted
/// text, white space, and punctuation or other symbols that no token is
/// made of. Letters outside quotes are tokens (or, like `ZZZZ`, kept as
/// they are).
fn is_literal_part(token: &FormatToken) -> bool {
    token.literal || !token.val.chars().any(|c| c.is_ascii_alphabetic())
}

/// Brings the expansion of a macro token into the shape Luxon derives from
/// `Intl.DateTimeFormat#formatToParts` (`tokenForPart`): the text between
/// two fields is one part. A part of white space only becomes the special
/// `" "` token, which matches any one white-space character that is not a
/// line break; any other part must appear exactly (`", "` wants a comma
/// and a plain space).
///
/// The formatting package may hand the text between two fields over in
/// several pieces; joining them here makes the result independent of how
/// it was cut.
fn join_literal_parts(expanded: Vec<FormatToken>) -> Vec<FormatToken> {
    fn flush(text: &mut String, out: &mut Vec<FormatToken>) {
        if text.is_empty() {
            return;
        }
        if is_js_whitespace_only(text) {
            text.clear();
            out.push(FormatToken {
                literal: false,
                val: " ".to_string(),
            });
        } else {
            out.push(FormatToken {
                literal: true,
                val: std::mem::take(text),
            });
        }
    }
    let mut out = Vec::with_capacity(expanded.len());
    let mut text = String::new();
    for token in expanded {
        if is_literal_part(&token) {
            text.push_str(&token.val);
        } else {
            flush(&mut text, &mut out);
            out.push(token);
        }
    }
    flush(&mut text, &mut out);
    out
}

/// The input as characters, plain and case-folded.
#[derive(Debug)]
struct Input {
    raw: Vec<char>,
    canon: Vec<char>,
}

impl Input {
    /// `text` is at most `MAX_FORMAT_INPUT` bytes long.
    fn new(text: &str) -> Input {
        let raw: Vec<char> = text.chars().collect();
        let canon = raw.iter().map(|c| canon(*c)).collect();
        Input { raw, canon }
    }

    fn len(&self) -> usize {
        self.raw.len()
    }

    fn raw(&self, i: usize) -> Option<char> {
        self.raw.get(i).copied()
    }

    fn text(&self, start: usize, end: usize) -> String {
        self.raw
            .get(start..end)
            .map(|chars| chars.iter().collect())
            .unwrap_or_default()
    }
}

/// Where a matcher is in its list of choices for one start position.
#[derive(Debug, Clone, Copy, Default)]
struct ChoiceState {
    started: bool,
    /// The next alternative to try (names, offset shapes, zone length).
    idx: usize,
    /// How many shorter ends of the current alternative remain.
    left: usize,
    /// The end of the choice returned last.
    end: usize,
    /// The alternative that produced the choice returned last.
    pick: usize,
}

/// Matches one name at `pos`. Returns the end without trailing dots and
/// how many trailing dots follow in the input (at most the name's own).
fn match_name(name: &Name, inp: &Input, pos: usize, steps: &mut usize) -> Option<(usize, usize)> {
    let mut p = pos;
    for atom in &name.atoms {
        *steps = steps.saturating_add(1);
        match atom {
            Atom::Char(c) => {
                if inp.canon.get(p) != Some(c) {
                    return None;
                }
                p = p.saturating_add(1);
            }
            Atom::Ws => {
                if !inp.raw(p).is_some_and(is_js_whitespace) {
                    return None;
                }
                p = p.saturating_add(1);
            }
            Atom::Blank => {
                if !inp.raw(p).is_some_and(blank_char) {
                    return None;
                }
                p = p.saturating_add(1);
            }
            // A dot inside a name is followed by something that is not a
            // dot, so it must be taken when it is there.
            Atom::Dot => {
                if inp.raw(p) == Some('.') {
                    p = p.saturating_add(1);
                }
            }
        }
    }
    let mut dots = 0usize;
    while dots < name.trailing_dots && inp.raw(p.saturating_add(dots)) == Some('.') {
        dots = dots.saturating_add(1);
    }
    *steps = steps.saturating_add(dots);
    Some((p, dots))
}

/// `true` when `count` digits of the numbering system start at `pos`.
fn digits_at(inp: &Input, ns: NumberingSystem, pos: usize, count: usize) -> bool {
    (0..count).all(|i| {
        inp.raw(pos.saturating_add(i))
            .is_some_and(|c| ns.digit_value(c).is_some())
    })
}

/// The end of an offset of the given shape at `pos`: a sign, `hour_digits`
/// digits and, with `minutes`, an optional-by-shape colon and two digits.
fn offset_end(
    inp: &Input,
    ns: NumberingSystem,
    pos: usize,
    colon: bool,
    hour_digits: usize,
    minutes: bool,
) -> Option<usize> {
    if !matches!(inp.raw(pos), Some('+' | '-')) {
        return None;
    }
    let mut p = pos.saturating_add(1);
    if !digits_at(inp, ns, p, hour_digits) {
        return None;
    }
    p = p.saturating_add(hour_digits);
    if minutes {
        if colon {
            if inp.raw(p) != Some(':') {
                return None;
            }
            p = p.saturating_add(1);
        }
        if !digits_at(inp, ns, p, 2) {
            return None;
        }
        // Minutes above 59 are not part of an offset.
        let minutes_end = p.saturating_add(2);
        if digits_value(inp, ns, p, minutes_end).is_none_or(|m| m > 59) {
            return None;
        }
        p = minutes_end;
    }
    Some(p)
}

/// The shapes of an offset in the order a backtracking matcher tries
/// them: two hour digits before one, with minutes before without.
const OFFSET_SHAPES: [(usize, bool); 4] = [(2, true), (2, false), (1, true), (1, false)];

/// The next place where `matcher` can end when it starts at `pos`, in
/// priority order; `None` when there is no further choice.
fn next_choice(
    matcher: &Matcher,
    ns: NumberingSystem,
    inp: &Input,
    pos: usize,
    st: &mut ChoiceState,
    steps: &mut usize,
) -> Option<usize> {
    *steps = steps.saturating_add(1);
    match matcher {
        Matcher::Digits { min, max } => {
            if st.started {
                if st.left == 0 {
                    return None;
                }
                st.left = st.left.saturating_sub(1);
                st.end = st.end.saturating_sub(1);
                return Some(st.end);
            }
            st.started = true;
            let (min, max) = (usize::from(*min), usize::from(*max));
            let mut count = 0usize;
            while count < max
                && inp
                    .raw(pos.saturating_add(count))
                    .is_some_and(|c| ns.digit_value(c).is_some())
            {
                count = count.saturating_add(1);
            }
            *steps = steps.saturating_add(count);
            if count < min {
                return None;
            }
            st.left = count.saturating_sub(min);
            st.end = pos.saturating_add(count);
            Some(st.end)
        }
        Matcher::OneOf(list) => {
            if st.left > 0 {
                // The same name with one trailing dot less.
                st.left = st.left.saturating_sub(1);
                st.end = st.end.saturating_sub(1);
                return Some(st.end);
            }
            while let Some(name) = list.get(st.idx) {
                let index = st.idx;
                st.idx = st.idx.saturating_add(1);
                if let Some((end, dots)) = match_name(name, inp, pos, steps) {
                    st.pick = index;
                    st.left = dots;
                    st.end = end.saturating_add(dots);
                    return Some(st.end);
                }
            }
            None
        }
        Matcher::Offset { colon } => {
            while let Some((hour_digits, minutes)) = OFFSET_SHAPES.get(st.idx).copied() {
                let index = st.idx;
                st.idx = st.idx.saturating_add(1);
                if let Some(end) = offset_end(inp, ns, pos, *colon, hour_digits, minutes) {
                    st.pick = index;
                    st.end = end;
                    return Some(end);
                }
            }
            None
        }
        Matcher::ZoneName => {
            // `idx` characters are matched; try one more.
            if st.idx >= MAX_ZONE_TOKEN {
                return None;
            }
            let next = pos.saturating_add(st.idx);
            if !inp.raw(next).is_some_and(zone_char) {
                st.idx = MAX_ZONE_TOKEN;
                return None;
            }
            st.idx = st.idx.saturating_add(1);
            st.end = next.saturating_add(1);
            Some(st.end)
        }
        Matcher::Space => {
            if st.started || !inp.raw(pos).is_some_and(space_char) {
                return None;
            }
            st.started = true;
            st.end = pos.saturating_add(1);
            Some(st.end)
        }
        Matcher::Literal(chars) => {
            if st.started {
                return None;
            }
            st.started = true;
            *steps = steps.saturating_add(chars.len());
            let end = pos.saturating_add(chars.len());
            if inp.canon.get(pos..end) != Some(chars.as_slice()) {
                return None;
            }
            st.end = end;
            Some(end)
        }
        Matcher::MacroLiteral(chars) => {
            if st.started {
                return None;
            }
            st.started = true;
            *steps = steps.saturating_add(chars.len());
            let end = pos.saturating_add(chars.len());
            let found = inp.canon.get(pos..end)?;
            let raw = inp.raw.get(pos..end)?;
            let matches = chars.iter().zip(found).zip(raw).all(|((want, have), raw)| {
                if space_char(*want) {
                    space_char(*raw)
                } else {
                    want == have
                }
            });
            if !matches {
                return None;
            }
            st.end = end;
            Some(end)
        }
    }
}

/// One level of the search: a unit, where it starts, and its choices.
#[derive(Debug, Clone, Copy)]
struct Frame {
    unit: usize,
    pos: usize,
    st: ChoiceState,
}

/// The set of (unit, position) pairs known to fail.
struct Failed {
    bits: Vec<u64>,
    width: usize,
}

impl Failed {
    /// `units <= MAX_PARSE_TOKENS` and `len <= MAX_FORMAT_INPUT`, so the
    /// set has at most 257 × 2049 bits.
    fn new(units: usize, len: usize) -> Failed {
        let width = len.saturating_add(1);
        let cells = units.saturating_add(1).saturating_mul(width);
        Failed {
            bits: vec![0; (cells / 64).saturating_add(1)],
            width,
        }
    }

    fn slot(&self, unit: usize, pos: usize) -> (usize, u64) {
        let cell = unit.saturating_mul(self.width).saturating_add(pos);
        (cell / 64, 1u64 << (cell % 64))
    }

    fn contains(&self, unit: usize, pos: usize) -> bool {
        let (word, mask) = self.slot(unit, pos);
        self.bits.get(word).is_some_and(|w| w & mask != 0)
    }

    fn insert(&mut self, unit: usize, pos: usize) {
        let (word, mask) = self.slot(unit, pos);
        if let Some(w) = self.bits.get_mut(word) {
            *w |= mask;
        }
    }
}

/// Finds the match a backtracking matcher would report for
/// `^(u1)(u2)…(un)$`: one frame per unit, each holding its start and its
/// chosen end. `None` when the input does not match, or when the step
/// budget is used up.
fn search(units: &[Unit], ns: NumberingSystem, inp: &Input) -> Option<Vec<Frame>> {
    let len = inp.len();
    let mut failed = Failed::new(units.len(), len);
    let mut stack: Vec<Frame> = Vec::with_capacity(units.len().saturating_add(1));
    stack.push(Frame {
        unit: 0,
        pos: 0,
        st: ChoiceState::default(),
    });
    let mut steps = 0usize;
    // Every round either pushes a state that has not failed before, or
    // pops one for good; the budget bounds the rounds in any case.
    while steps <= STEP_BUDGET {
        steps = steps.saturating_add(1);
        let top = stack.last_mut()?;
        let Some(unit) = units.get(top.unit) else {
            // Past the last unit: the input must be used up (`$`).
            if top.pos == len {
                stack.pop();
                return Some(stack);
            }
            failed.insert(top.unit, top.pos);
            stack.pop();
            continue;
        };
        match next_choice(&unit.matcher, ns, inp, top.pos, &mut top.st, &mut steps) {
            Some(end) => {
                let next = top.unit.saturating_add(1);
                if !failed.contains(next, end) {
                    stack.push(Frame {
                        unit: next,
                        pos: end,
                        st: ChoiceState::default(),
                    });
                }
            }
            None => {
                failed.insert(top.unit, top.pos);
                stack.pop();
            }
        }
    }
    None
}

/// The value of the digits in `start..end` (at most nine of them).
fn digits_value(inp: &Input, ns: NumberingSystem, start: usize, end: usize) -> Option<i64> {
    let mut value: i64 = 0;
    for c in inp.raw.get(start..end)? {
        let digit = ns.digit_value(*c)?;
        value = value.checked_mul(10)?.checked_add(i64::from(digit))?;
    }
    Some(value)
}

/// The value a unit captured between `frame.pos` and `frame.st.end`.
fn capture(
    unit: &Unit,
    ns: NumberingSystem,
    inp: &Input,
    frame: &Frame,
    ctx: &Ctx,
) -> Option<MatchValue> {
    let (start, end) = (frame.pos, frame.st.end);
    match unit.deser {
        Deser::Skip => None,
        Deser::Int => digits_value(inp, ns, start, end).map(MatchValue::Number),
        Deser::TwoDigitYear => {
            digits_value(inp, ns, start, end).map(|y| MatchValue::Number(untruncate_year(y, ctx)))
        }
        Deser::Fraction => {
            let mut digits = String::new();
            for c in inp.raw.get(start..end)? {
                digits.push(char::from(b'0'.saturating_add(ns.digit_value(*c)?)));
            }
            Some(MatchValue::Text(digits))
        }
        Deser::Name => {
            let Matcher::OneOf(list) = &unit.matcher else {
                return None;
            };
            // Luxon looks the matched text up again, ignoring dots, white
            // space and case; the alternative that matched is the answer
            // whenever that lookup finds nothing.
            let release = list.first().is_some_and(|n| n.blank_only);
            let stripped = strip_insensitivities(inp.raw.get(start..end)?.iter().copied(), release);
            let found = list
                .iter()
                .find(|n| n.stripped == stripped)
                .or_else(|| list.get(frame.st.pick))?;
            Some(MatchValue::Number(found.value))
        }
        Deser::Offset => {
            let (hour_digits, minutes) = OFFSET_SHAPES.get(frame.st.pick).copied()?;
            let negative = inp.raw(start) == Some('-');
            let hours_start = start.saturating_add(1);
            let hours_end = hours_start.saturating_add(hour_digits);
            let hours = digits_value(inp, ns, hours_start, hours_end)?;
            let mins = if minutes {
                digits_value(inp, ns, end.saturating_sub(2), end)?
            } else {
                0
            };
            super::signed_offset(negative, hours, mins).map(MatchValue::Offset)
        }
        Deser::Text => Some(MatchValue::Text(inp.text(start, end))),
    }
}

/// A compiled parse format that can be reused for many inputs (Luxon
/// `DateTime.buildFormatParser`).
///
/// ```
/// use xtime::{DateTime, DateTimeOptions, LocaleOptions, TokenParser};
/// let parser = TokenParser::new("yyyy-MM-dd HH:mm", &LocaleOptions::new()).unwrap();
/// let opts = DateTimeOptions::new().zone("utc");
/// let a = DateTime::from_format_parser("2014-08-06 13:07", &parser, &opts).unwrap();
/// let b = DateTime::from_format_parser("1999-12-31 23:59", &parser, &opts).unwrap();
/// assert_eq!((a.year(), a.month(), a.day(), a.hour(), a.minute()), (2014, 8, 6, 13, 7));
/// assert_eq!((b.year(), b.minute()), (1999, 59));
/// ```
#[derive(Debug, Clone)]
pub struct TokenParser {
    format: String,
    locale: String,
    tokens: Vec<FormatToken>,
    loc: LocaleConfig,
    numbering: NumberingSystem,
    units: Vec<Unit>,
}

/// Luxon `Locale.fromOpts({locale, numberingSystem, defaultToEN: true})`:
/// the locale `from_format` reads names and digits with.
pub(super) fn parse_locale(opts: &LocaleOptions, ctx: &Ctx) -> Result<LocaleConfig> {
    let only = LocaleOptions {
        locale: opts.locale.clone(),
        numbering_system: opts.numbering_system,
        ..LocaleOptions::default()
    };
    LocaleConfig::from_options(&only, ctx)
}

/// Luxon `Locale#toString`.
fn describe_locale(loc: &LocaleConfig) -> String {
    format!(
        "Locale({}, {}, {})",
        loc.locale.tag(),
        loc.numbering.map_or("null", NumberingSystem::name),
        loc.calendar.map_or("null", |c| c.name()),
    )
}

impl TokenParser {
    /// Compiles a format string for a locale. Fails when the format is
    /// longer than 1024 bytes or has more than 256 tokens after macro
    /// tokens are expanded.
    ///
    /// Only the locale and the numbering system of `loc` matter.
    ///
    /// ```
    /// use xtime::{ErrorKind, LocaleOptions, TokenParser};
    /// let parser = TokenParser::new("d/M/yyyy", &LocaleOptions::new()).unwrap();
    /// assert_eq!(parser.tokens().len(), 5);
    /// let too_long = "y ".repeat(600);
    /// let err = TokenParser::new(&too_long, &LocaleOptions::new()).unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::InputTooLong);
    /// ```
    pub fn new(fmt: &str, loc: &LocaleOptions) -> Result<TokenParser> {
        let ctx = crate::settings::ctx();
        let loc = parse_locale(loc, &ctx)?;
        TokenParser::compile(fmt, loc)
    }

    /// Luxon `new TokenParser(locale, format)`.
    pub(super) fn compile(fmt: &str, loc: LocaleConfig) -> Result<TokenParser> {
        TokenParser::compile_with(fmt, loc, macro_expansion)
    }

    /// [`TokenParser::compile`] with the macro expansion passed in.
    fn compile_with(
        fmt: &str,
        loc: LocaleConfig,
        expand: impl Fn(&str, &LocaleConfig) -> Option<Vec<FormatToken>>,
    ) -> Result<TokenParser> {
        check_len(fmt, MAX_FORMAT_STRING)?;
        let mut tokens: Vec<FormatToken> = Vec::new();
        // How many of the tokens so far came out of a macro expansion, as
        // ranges of indexes: literal text in them is read loosely.
        let mut from_macro: Vec<std::ops::Range<usize>> = Vec::new();
        for token in tokenize(fmt) {
            // Luxon `maybeExpandMacroToken`: one level, never re-expanded.
            let expansion = if token.literal {
                None
            } else {
                expand(&token.val, &loc)
            };
            match expansion {
                Some(expanded) => {
                    let start = tokens.len();
                    tokens.extend(join_literal_parts(expanded));
                    from_macro.push(start..tokens.len());
                }
                None => tokens.push(token),
            }
            if tokens.len() > MAX_PARSE_TOKENS {
                return Err(Error::InvalidArgument(format!(
                    "the format has more than {MAX_PARSE_TOKENS} tokens"
                )));
            }
        }
        // Luxon uses the explicit numbering system only; the digits a
        // locale prefers by itself play no part in parsing.
        let numbering = loc.numbering.unwrap_or(NumberingSystem::Latn);
        let units = tokens
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let expanded = from_macro.iter().any(|range| range.contains(&i));
                if expanded && t.literal && t.val.chars().any(space_char) {
                    macro_literal_unit(&t.val)
                } else {
                    unit_for_token(t, &loc, numbering)
                }
            })
            .collect();
        Ok(TokenParser {
            format: fmt.to_string(),
            locale: loc.locale.tag().to_string(),
            tokens,
            loc,
            numbering,
            units,
        })
    }

    /// The format string.
    ///
    /// ```
    /// use xtime::{LocaleOptions, TokenParser};
    /// let parser = TokenParser::new("HH:mm", &LocaleOptions::new()).unwrap();
    /// assert_eq!(parser.format(), "HH:mm");
    /// ```
    pub fn format(&self) -> &str {
        &self.format
    }

    /// The locale tag the parser was built for.
    ///
    /// ```
    /// use xtime::{LocaleOptions, TokenParser};
    /// let parser = TokenParser::new("HH:mm", &LocaleOptions::new().locale("en-GB")).unwrap();
    /// assert_eq!(parser.locale(), "en-GB");
    /// ```
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// The tokens after macro expansion.
    ///
    /// ```
    /// use xtime::{LocaleOptions, TokenParser};
    /// let parser = TokenParser::new("HH 'h'", &LocaleOptions::new()).unwrap();
    /// let tokens: Vec<(bool, &str)> =
    ///     parser.tokens().iter().map(|t| (t.literal, t.val.as_str())).collect();
    /// assert_eq!(tokens, [(false, "HH"), (true, " "), (true, "h")]);
    /// ```
    pub fn tokens(&self) -> &[FormatToken] {
        &self.tokens
    }

    /// One entry per token of [`TokenParser::tokens`] (Luxon's
    /// `TokenParser#units`): the token, the piece of the pattern that
    /// matches it, and the key of the value it sets, which is the key of
    /// [`Explain::matches`]. A literal sets nothing.
    ///
    /// ```
    /// use xtime::{LocaleOptions, TokenParser};
    /// let parser = TokenParser::new("d/M 'at' HH", &LocaleOptions::new()).unwrap();
    /// let units = parser.units();
    /// let keys: Vec<Option<char>> = units.iter().map(|u| u.key).collect();
    /// assert_eq!(keys, [Some('d'), None, Some('M'), None, None, None, Some('H')]);
    /// assert_eq!(units[0].token.val, "d");
    /// assert_eq!(units[0].pattern, r"\d{1,2}");
    /// // What the format can set:
    /// let set: String = units.iter().filter_map(|u| u.key).collect();
    /// assert_eq!(set, "dMH");
    /// ```
    pub fn units(&self) -> Vec<ParserUnit<'_>> {
        self.tokens
            .iter()
            .zip(&self.units)
            .map(|(token, unit)| ParserUnit {
                token,
                pattern: &unit.source,
                key: unit.key,
            })
            .collect()
    }

    /// A description of what the parser accepts, written as the regular
    /// expression Luxon would build (it is matched case-insensitively).
    /// xtime does not compile it; it is for people.
    ///
    /// ```
    /// use xtime::{LocaleOptions, TokenParser};
    /// let parser = TokenParser::new("d/M/yyyy a", &LocaleOptions::new()).unwrap();
    /// assert_eq!(parser.pattern(), r"^(\d{1,2})(/)(\d{1,2})(/)(\d{4})(\ )(AM|PM)$");
    /// ```
    pub fn pattern(&self) -> String {
        let mut out = String::from("^");
        for unit in &self.units {
            out.push('(');
            out.push_str(&unit.source);
            out.push(')');
        }
        out.push('$');
        out
    }

    /// Luxon `fromFormatParser`'s check that the call and the parser agree
    /// on the locale.
    pub(super) fn check_locale(&self, called_with: &LocaleConfig) -> Result<()> {
        if called_with.equals(&self.loc) {
            return Ok(());
        }
        Err(Error::InvalidArgument(format!(
            "fromFormatParser called with a locale of {}, but the format parser was created for {}",
            describe_locale(called_with),
            describe_locale(&self.loc)
        )))
    }

    /// Luxon `explainFromTokens`: matches `text` and works the values out.
    /// `text` must be within `MAX_FORMAT_INPUT`.
    pub(super) fn run(&self, text: &str, ctx: &Ctx) -> Outcome {
        let inp = Input::new(text);
        let Some(frames) = search(&self.units, self.numbering, &inp) else {
            return Outcome::default();
        };
        let mut raw_matches = Vec::with_capacity(frames.len());
        let mut matches: Vec<(char, MatchValue)> = Vec::new();
        for (unit, frame) in self.units.iter().zip(&frames) {
            raw_matches.push(inp.text(frame.pos, frame.st.end));
            if let Some(key) = unit.key {
                match capture(unit, self.numbering, &inp, frame, ctx) {
                    Some(value) => upsert(&mut matches, key, value),
                    // Cannot happen: a matched span always has a value.
                    None => return Outcome::default(),
                }
            }
        }
        let mut outcome = date_time_from_matches(matches, ctx);
        outcome.raw_matches = Some(raw_matches);
        outcome
    }
}

/// One unit of a [`TokenParser`]: a token and how it is read (see
/// [`TokenParser::units`]).
///
/// ```
/// use xtime::{LocaleOptions, ParserUnit, TokenParser};
/// let parser = TokenParser::new("yyyy", &LocaleOptions::new()).unwrap();
/// let units: Vec<ParserUnit<'_>> = parser.units();
/// assert_eq!((units[0].token.val.as_str(), units[0].pattern, units[0].key), ("yyyy", r"\d{4}", Some('y')));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParserUnit<'a> {
    /// The token of the format, after macro expansion.
    pub token: &'a FormatToken,
    /// The piece of Luxon's regular expression that reads the token
    /// (what [`TokenParser::pattern`] joins).
    pub pattern: &'a str,
    /// The key the matched value is stored under (the first letter of the
    /// token); `None` for literal text, which sets nothing.
    pub key: Option<char>,
}

/// A value one token matched (see [`Explain::matches`]).
///
/// ```
/// use xtime::{DateTime, DateTimeOptions, MatchValue};
/// let e = DateTime::from_format_explain("7 +05:30", "d Z", &DateTimeOptions::new());
/// assert_eq!(e.matches, [('d', MatchValue::Number(7)), ('Z', MatchValue::Offset(330))]);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum MatchValue {
    /// A number: a field value, or an index into a name list.
    Number(i64),
    /// Text, such as a zone name or the digits of a fraction.
    Text(String),
    /// A UTC offset in minutes.
    Offset(i32),
}

/// Everything `from_format` worked out, for debugging a format (Luxon
/// `DateTime.fromFormatExplain`).
///
/// ```
/// use xtime::{DateObject, DateTime, DateTimeOptions, MatchValue};
/// let e = DateTime::from_format_explain("August 32 1982", "MMMM d yyyy", &DateTimeOptions::new());
/// assert_eq!(e.raw_matches.as_deref().map(<[String]>::len), Some(5));
/// assert_eq!(
///     e.matches,
///     [('M', MatchValue::Number(8)), ('d', MatchValue::Number(32)), ('y', MatchValue::Number(1982))]
/// );
/// assert_eq!(e.result, DateObject::ymd(1982, 8, 32));
/// assert!(e.error.is_none()); // the day is only rejected when the DateTime is built
/// ```
#[derive(Debug, Clone)]
pub struct Explain {
    /// The input text.
    pub input: String,
    /// The tokens after macro expansion.
    pub tokens: Vec<FormatToken>,
    /// A description of what the format accepts, written as the regular
    /// expression Luxon would build.
    pub pattern: String,
    /// The text each token matched; `None` when the input did not match.
    pub raw_matches: Option<Vec<String>>,
    /// The value per token letter, in the order the letters first appear
    /// (the last token of a letter wins). As in Luxon, the values are shown
    /// after post-processing: a quarter adds `M`, a meridiem adjusts `h`,
    /// the era `BC` negates `y`, a fraction `u` adds `S`.
    pub matches: Vec<(char, MatchValue)>,
    /// The fields the matches produce.
    pub result: DateObject,
    /// A zone found in the text.
    pub zone: Option<TimeZone>,
    /// The offset found in the text, in minutes (Luxon's unit).
    pub specific_offset: Option<i32>,
    /// Why parsing failed, when it did: the input is too long or does not
    /// match, a meridiem next to a 24-hour token, a 12-hour value out of
    /// range, a zone that cannot be used, or an offset (`Z`) that the zone
    /// of the text (`z`) does not have at that time (`offset mismatch`,
    /// unless `strict_offset(false)`). Field ranges are not checked here;
    /// they are when the `DateTime` is built.
    pub error: Option<Error>,
}

/// What [`TokenParser::run`] found. The default is "no match".
#[derive(Debug, Default)]
pub(super) struct Outcome {
    pub raw_matches: Option<Vec<String>>,
    pub matches: Vec<(char, MatchValue)>,
    pub result: DateObject,
    /// The zone of a `z` or `Z` token; an error when it cannot be used.
    pub zone: Option<Result<TimeZone>>,
    /// Minutes.
    pub specific_offset: Option<i32>,
    /// Both `a` and `H` matched.
    pub conflict: bool,
    /// A 12-hour value outside 1–12 next to a meridiem.
    pub hour_error: Option<Error>,
}

impl Outcome {
    /// The first reason the outcome cannot become a `DateTime`, in Luxon's
    /// order; `Ok` with the fields otherwise.
    pub(super) fn into_parsed(self) -> Result<Option<ParsedFields>> {
        if self.raw_matches.is_none() {
            return Ok(None);
        }
        if self.conflict {
            return Err(Error::ConflictingSpecification(MERIDIEM_CONFLICT));
        }
        if let Some(e) = self.hour_error {
            return Err(e);
        }
        let zone = self.zone.transpose()?;
        Ok(Some(ParsedFields {
            fields: self.result,
            zone,
            // At most 6039 minutes.
            specific_offset: self.specific_offset.map(|m| m.saturating_mul(60)),
        }))
    }
}

fn number(matches: &[(char, MatchValue)], key: char) -> Option<i64> {
    matches.iter().find_map(|(k, v)| match v {
        MatchValue::Number(n) if *k == key => Some(*n),
        _ => None,
    })
}

/// Stores a value under a key, keeping the position of the key's first
/// appearance (the insertion order of a JavaScript object).
fn upsert(matches: &mut Vec<(char, MatchValue)>, key: char, value: MatchValue) {
    match matches.iter_mut().find(|(k, _)| *k == key) {
        Some(slot) => slot.1 = value,
        None => matches.push((key, value)),
    }
}

/// Luxon `dateTimeFromMatches`.
fn date_time_from_matches(mut matches: Vec<(char, MatchValue)>, ctx: &Ctx) -> Outcome {
    let mut zone: Option<Result<TimeZone>> = None;
    let mut specific_offset = None;
    for (key, value) in &matches {
        if let ('z', MatchValue::Text(name)) = (*key, value) {
            zone = Some(named_zone(name, ctx));
        }
    }
    for (key, value) in &matches {
        if let ('Z', MatchValue::Offset(minutes)) = (*key, value) {
            let fixed = fixed_zone(*minutes);
            if zone.is_none() || fixed.is_err() {
                zone = Some(fixed);
            }
            specific_offset = Some(*minutes);
        }
    }
    if let Some(quarter) = number(&matches, 'q') {
        // At most (99 - 1) * 3 + 1.
        let month = quarter
            .saturating_sub(1)
            .saturating_mul(3)
            .saturating_add(1);
        upsert(&mut matches, 'M', MatchValue::Number(month));
    }
    let meridiem = number(&matches, 'a');
    let mut hour_error = None;
    if let Some(hour) = number(&matches, 'h') {
        // The published 3.7.2 release has no range check: `13 PM` is 13
        // and `0 AM` is 0 there.
        let checked = !ctx.reference.is_release();
        if checked && meridiem.is_some() && !(1..=12).contains(&hour) {
            hour_error = Some(Error::InvalidHour12 { value: hour });
        } else if hour < 12 && meridiem == Some(1) {
            upsert(
                &mut matches,
                'h',
                MatchValue::Number(hour.saturating_add(12)),
            );
        } else if hour == 12 && meridiem == Some(0) {
            upsert(&mut matches, 'h', MatchValue::Number(0));
        }
    }
    if number(&matches, 'G') == Some(0) {
        if let Some(year) = number(&matches, 'y').filter(|y| *y != 0) {
            upsert(&mut matches, 'y', MatchValue::Number(year.saturating_neg()));
        }
    }
    let fraction = matches.iter().find_map(|(k, v)| match (k, v) {
        ('u', MatchValue::Text(digits)) => Some(millis_from_fraction(digits.bytes())),
        // `uuu` is one digit: tenths of a second.
        ('u', MatchValue::Number(tenths)) => Some((*tenths).clamp(0, 9).saturating_mul(100)),
        _ => None,
    });
    if let Some(millis) = fraction {
        upsert(&mut matches, 'S', MatchValue::Number(millis));
    }

    let mut result = DateObject::new();
    for (key, value) in &matches {
        let MatchValue::Number(n) = value else {
            continue;
        };
        let n = Some(*n);
        match key {
            'S' => result.millisecond = n,
            's' => result.second = n,
            'm' => result.minute = n,
            'h' | 'H' => result.hour = n,
            'd' => result.day = n,
            'o' => result.ordinal = n,
            'L' | 'M' => result.month = n,
            'y' => result.year = n,
            'E' | 'c' => result.weekday = n,
            'W' => result.week_number = n,
            'k' => result.week_year = n,
            _ => {}
        }
    }
    let has = |key: char| matches.iter().any(|(k, _)| *k == key);
    let conflict = has('a') && has('H');
    Outcome {
        raw_matches: None,
        matches,
        result,
        zone,
        specific_offset,
        conflict,
        hour_error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Settings, SettingsOverride};

    fn parser(fmt: &str) -> TokenParser {
        TokenParser::compile(fmt, LocaleConfig::en_us()).unwrap()
    }

    fn run(text: &str, fmt: &str) -> Outcome {
        let _guard = Settings::scoped(SettingsOverride::builtin());
        let ctx = crate::settings::ctx();
        parser(fmt).run(text, &ctx)
    }

    fn raw(text: &str, fmt: &str) -> Option<Vec<String>> {
        run(text, fmt).raw_matches
    }

    fn strs(v: &[&str]) -> Option<Vec<String>> {
        Some(v.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn digits_backtrack_like_a_regex() {
        // (\d{1,2})(\d{1,2})(\d{4}): greedy, then give back.
        assert_eq!(raw("1232014", "dMyyyy"), strs(&["12", "3", "2014"]));
        assert_eq!(raw("12122014", "dMyyyy"), strs(&["12", "12", "2014"]));
        assert_eq!(raw("122014", "dMyyyy"), strs(&["1", "2", "2014"]));
        assert_eq!(raw("12014", "dMyyyy"), None);
        // (\d{1,6})(\d{2})
        assert_eq!(raw("201405", "yMM"), strs(&["2014", "05"]));
        assert_eq!(raw("12345678", "yMM"), strs(&["123456", "78"]));
        assert_eq!(raw("123456789", "yMM"), None);
    }

    #[test]
    fn offsets_backtrack_like_a_regex() {
        assert_eq!(raw("+1234", "ZZZ"), strs(&["+1234"]));
        assert_eq!(raw("+123", "ZZZ"), strs(&["+123"]));
        assert_eq!(run("+123", "ZZZ").specific_offset, Some(83));
        assert_eq!(run("+1234", "ZZZ").specific_offset, Some(754));
        assert_eq!(run("-5", "Z").specific_offset, Some(-300));
        assert_eq!(run("-00:30", "Z").specific_offset, Some(-30));
        assert_eq!(raw("+05:3", "Z"), None);
        // The offset gives digits back to the token that follows.
        assert_eq!(raw("+1234", "ZZZH"), strs(&["+12", "34"]));
        assert_eq!(raw("+12345", "ZZZH"), strs(&["+1234", "5"]));
        assert_eq!(raw("+123", "ZZZHH"), strs(&["+1", "23"]));
    }

    #[test]
    fn zone_names_are_lazy() {
        assert_eq!(
            raw("Europe/Paris 5", "z d"),
            strs(&["Europe/Paris", " ", "5"])
        );
        assert_eq!(raw("UTC5", "zd"), strs(&["UTC", "5"]));
        assert_eq!(raw("Etc/GMT+5", "z"), strs(&["Etc/GMT+5"]));
        assert_eq!(raw("", "z"), None);
        let long = "a".repeat(257);
        assert_eq!(raw(&long, "z"), None);
        assert!(raw(&"a".repeat(256), "z").is_some());
    }

    #[test]
    fn names_ignore_case_and_dots() {
        let months = |text| number(&run(text, "LLL").matches, 'L');
        assert_eq!(months("may"), Some(5));
        assert_eq!(months("MAY"), Some(5));
        assert_eq!(months("Sep"), Some(9));
        assert_eq!(months("Sept"), None);
        assert_eq!(raw("Sep.", "LLL."), strs(&["Sep", "."]));
        let n = build_name_for("a. m.", 0, false);
        assert_eq!(n.atoms.len(), 4);
        assert_eq!(n.trailing_dots, 1);
        assert_eq!(n.stripped, "a m");
        let inp = Input::new("A.\u{00A0}M.x");
        let mut steps = 0;
        assert_eq!(match_name(&n, &inp, 0, &mut steps), Some((4, 1)));
        let inp = Input::new("am");
        assert_eq!(match_name(&n, &inp, 0, &mut steps), None);
        let inp = Input::new("a m");
        assert_eq!(match_name(&n, &inp, 0, &mut steps), Some((3, 0)));
    }

    #[test]
    fn trailing_dots_can_be_given_back() {
        let list = vec![build_name_for("sept.", 9, false)];
        let units = vec![
            Unit {
                source: names_source(&list),
                matcher: Matcher::OneOf(list),
                deser: Deser::Name,
                key: Some('M'),
            },
            literal_unit("."),
        ];
        let frames = search(&units, NumberingSystem::Latn, &Input::new("sept.")).unwrap();
        assert_eq!(frames.iter().map(|f| f.st.end).collect::<Vec<_>>(), [4, 5]);
        let frames = search(&units, NumberingSystem::Latn, &Input::new("SEPT..")).unwrap();
        assert_eq!(frames.iter().map(|f| f.st.end).collect::<Vec<_>>(), [5, 6]);
        assert!(search(&units, NumberingSystem::Latn, &Input::new("sept")).is_none());
    }

    #[test]
    fn case_folding_is_javascript_s() {
        assert_eq!(canon('a'), 'A');
        assert_eq!(canon('é'), 'É');
        assert_eq!(canon('ß'), 'ß'); // upper case is two characters
        assert_eq!(canon('ſ'), 'ſ'); // would fold to ASCII S
        assert_eq!(canon('ı'), 'ı'); // would fold to ASCII I
        assert_eq!(canon('\u{212A}'), '\u{212A}'); // Kelvin sign
        assert_eq!(canon('𐐨'), '𐐨'); // outside the basic plane
        assert!(raw("HELLO 2014", "'hello' yyyy").is_some());
        assert!(raw("ÉTÉ", "'été'").is_some());
        assert!(raw("ſ", "'s'").is_none());
    }

    #[test]
    fn post_processing() {
        let o = run("Q3 2014", "'Q'q yyyy");
        assert_eq!(o.result, DateObject::new().month(7).year(2014));
        assert_eq!(
            o.matches,
            [
                ('q', MatchValue::Number(3)),
                ('y', MatchValue::Number(2014)),
                ('M', MatchValue::Number(7))
            ]
        );
        assert_eq!(run("BC 44", "G y").result, DateObject::new().year(-44));
        assert_eq!(run("AD 44", "G y").result, DateObject::new().year(44));
        assert_eq!(
            run("04.5", "ss.S").result,
            DateObject::new().second(4).millisecond(5)
        );
        assert_eq!(
            run("04.5", "ss.u").result,
            DateObject::new().second(4).millisecond(500)
        );
        assert_eq!(run("04.57", "ss.uu").result.millisecond, Some(570));
        assert_eq!(run("04.5", "ss.uuu").result.millisecond, Some(500));
        assert_eq!(run("04.123456789", "ss.u").result.millisecond, Some(123));
        assert_eq!(run("12 AM", "h a").result.hour, Some(0));
        assert_eq!(run("12 PM", "h a").result.hour, Some(12));
        assert_eq!(run("1 pm", "h a").result.hour, Some(13));
        assert_eq!(run("13", "h").result.hour, Some(13));
        assert_eq!(
            run("13 PM", "h a").hour_error,
            Some(Error::InvalidHour12 { value: 13 })
        );
        assert!(run("13 PM", "H a").conflict);
        assert!(!run("13 PM", "h a").conflict);
        // The later token of a letter wins; `h` and `H` share the field in
        // order of first appearance.
        assert_eq!(run("1 2", "d d").result.day, Some(2));
        assert_eq!(run("1 2", "h H").result.hour, Some(2));
        assert_eq!(run("1 2", "H h").result.hour, Some(2));
        assert_eq!(run("1 2 3", "H h H").result.hour, Some(2));
    }

    #[test]
    fn two_digit_years_use_the_cutoff() {
        assert_eq!(run("60", "yy").result.year, Some(2060));
        assert_eq!(run("61", "yy").result.year, Some(1961));
        assert_eq!(run("1960", "yy").result.year, Some(1960));
        assert_eq!(run("061", "yy").result.year, Some(1961));
        assert_eq!(run("61", "kk").result.week_year, Some(1961));
        let _guard = Settings::scoped(SettingsOverride::builtin().two_digit_cutoff_year(2050));
        let ctx = crate::settings::ctx();
        assert_eq!(parser("yy").run("50", &ctx).result.year, Some(2050));
        assert_eq!(parser("yy").run("51", &ctx).result.year, Some(1951));
    }

    #[test]
    fn other_numbering_systems() {
        let _guard = Settings::scoped(SettingsOverride::builtin());
        let ctx = crate::settings::ctx();
        for ns in NumberingSystem::ALL {
            let mut loc = LocaleConfig::en_us();
            loc.numbering = Some(ns);
            let p = TokenParser::compile("yyyy-MM-dd ZZ", loc).unwrap();
            let d = ns.digits();
            let text: String = "1982-05-25 +05:30"
                .chars()
                .map(|c| match c.to_digit(10) {
                    Some(v) => d[v as usize],
                    None => c,
                })
                .collect();
            let o = p.run(&text, &ctx);
            assert_eq!(o.result, DateObject::ymd(1982, 5, 25), "{ns:?}");
            assert_eq!(o.specific_offset, Some(330), "{ns:?}");
            if ns != NumberingSystem::Latn {
                assert!(
                    p.run("1982-05-25 +05:30", &ctx).raw_matches.is_none(),
                    "{ns:?}"
                );
            }
        }
    }

    #[test]
    fn patterns_read_like_luxon_s() {
        assert_eq!(
            parser("MMMM d yyyy").pattern(),
            "^(January|February|March|April|May|June|July|August|September|October|November|December)(\\ )(\\d{1,2})(\\ )(\\d{4})$"
        );
        assert_eq!(parser("E.u").pattern(), "^(\\d)(\\.)(\\d{1,9})$");
        assert_eq!(
            parser("Z ZZZ").pattern(),
            "^(([+-]\\d{1,2})(?::(\\d{2}))?)(\\ )(([+-]\\d{1,2})(\\d{2})?)$"
        );
        let mut loc = LocaleConfig::en_us();
        loc.numbering = Some(NumberingSystem::Arab);
        let p = TokenParser::compile("yy", loc).unwrap();
        assert_eq!(p.pattern(), "^([\u{0660}-\u{0669}]{2,4})$");
    }

    fn tok(literal: bool, val: &str) -> FormatToken {
        FormatToken {
            literal,
            val: val.to_string(),
        }
    }

    #[test]
    fn literal_parts_of_an_expansion_are_joined() {
        // Luxon's tokens for `f` in en-US.
        let luxon = vec![
            tok(false, "M"),
            tok(true, "/"),
            tok(false, "d"),
            tok(true, "/"),
            tok(false, "yyyyy"),
            tok(true, ", "),
            tok(false, "h"),
            tok(true, ":"),
            tok(false, "m"),
            tok(false, " "),
            tok(false, "a"),
        ];
        // Already in shape: unchanged.
        assert_eq!(join_literal_parts(luxon.clone()), luxon);
        // The same pattern cut the way the tokenizer cuts it.
        assert_eq!(join_literal_parts(tokenize("M/d/yyyyy, h:m a")), luxon);
        // White space of any kind and length is the one-space token.
        assert_eq!(
            join_literal_parts(tokenize("h:m\u{202F}\u{00A0}a")),
            luxon[6..].to_vec()
        );
        // Quoted text joins its neighbours; letters outside quotes do not.
        assert_eq!(
            join_literal_parts(tokenize("d 'at' h ZZZZ")),
            vec![
                tok(false, "d"),
                tok(true, " at "),
                tok(false, "h"),
                tok(false, " "),
                tok(false, "ZZZZ"),
            ]
        );
        assert_eq!(
            join_literal_parts(tokenize("yyyyy年M月d日 EEEE")),
            vec![
                tok(false, "yyyyy"),
                tok(true, "年"),
                tok(false, "M"),
                tok(true, "月"),
                tok(false, "d"),
                tok(true, "日 "),
                tok(false, "EEEE"),
            ]
        );
        assert_eq!(join_literal_parts(Vec::new()), Vec::new());
    }

    /// What Luxon's `expandFormat` returns in en-US and en-GB (Node 22).
    fn luxon_expansion(token: &str, loc: &LocaleConfig) -> Option<Vec<FormatToken>> {
        let us = [
            ("D", "M/d/yyyyy"),
            ("DD", "MMM d, yyyyy"),
            ("DDD", "MMMM d, yyyyy"),
            ("DDDD", "EEEE, MMMM d, yyyyy"),
            ("t", "h:m a"),
            ("tt", "h:m:s a"),
            ("T", "H:m"),
            ("TT", "H:m:s"),
            ("f", "M/d/yyyyy, h:m a"),
            ("ff", "MMM d, yyyyy, h:m a"),
            ("F", "M/d/yyyyy, h:m:s a"),
            ("FF", "MMM d, yyyyy, h:m:s a"),
            ("fff", "MMMM d, yyyyy 'at' h:m a ZZZ"),
        ];
        let gb = [
            ("D", "d/M/yyyyy"),
            ("DD", "d MMM yyyyy"),
            ("DDD", "d MMMM yyyyy"),
            ("DDDD", "EEEE, d MMMM yyyyy"),
            ("t", "H:m"),
            ("tt", "H:m:s"),
            ("T", "H:m"),
            ("TT", "H:m:s"),
            ("f", "d/M/yyyyy, H:m"),
            ("ff", "d MMM yyyyy, H:m"),
            ("F", "d/M/yyyyy, H:m:s"),
            ("FF", "d MMM yyyyy, H:m:s"),
            ("fff", "d MMMM yyyyy 'at' H:m ZZZ"),
        ];
        let table = if loc.locale.tag() == "en-GB" { gb } else { us };
        table
            .iter()
            .find(|(name, _)| *name == token)
            .map(|(_, pattern)| tokenize(pattern))
    }

    /// The macro vectors of `tests/parse_vectors/macro.tsv` (answers of
    /// real Luxon), run with Luxon's own expansions. This checks the
    /// parsing side of macro tokens independently of the formatting
    /// package, whatever shape its expansions arrive in.
    #[test]
    fn macro_vectors_match_luxon_with_luxon_s_expansions() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/parse_vectors/macro.tsv");
        let Ok(data) = std::fs::read_to_string(path) else {
            println!("skipped: {path} is not there");
            return;
        };
        let _guard = Settings::scoped(
            SettingsOverride::builtin()
                .now(1_594_816_496_789)
                .zone("utc")
                .unwrap(),
        );
        let ctx = crate::settings::ctx();
        let unescape = |s: &str| {
            s.replace("\\\\", "\u{0}")
                .replace("\\t", "\t")
                .replace("\\n", "\n")
                .replace("\\r", "\r")
                .replace('\u{0}', "\\")
        };
        let mut checked = 0;
        for (idx, line) in data.lines().enumerate() {
            let cols: Vec<String> = line.split('\t').map(unescape).collect();
            let [_, flags, text, fmt, status, a, ..] = cols.as_slice() else {
                panic!("line {}: {line:?}", idx + 1);
            };
            let tag = flags.strip_prefix("loc=").unwrap_or("en-US");
            let opts = crate::options::DateTimeOptions::new()
                .locale(tag)
                .set_zone(true);
            let loc = parse_locale(&opts.loc, &ctx).unwrap();
            let parser = TokenParser::compile_with(fmt, loc, luxon_expansion).unwrap();
            let got = crate::parse::datetime::parse_with_tokens(text, &parser, &opts, &ctx);
            let line_no = idx + 1;
            // Deviation R-10: white space in the literal text of a macro
            // expansion is any white space. Luxon wants the plain space of
            // its expansion after the comma and refuses this vector.
            if fmt == "f" && text == "8/6/2014,\u{a0}1:07\u{202f}PM" {
                assert_eq!((status.as_str(), a.as_str()), ("ERR", "unparsable"));
                assert_eq!(
                    got.unwrap().to_millis(),
                    1_407_330_420_000,
                    "line {line_no}"
                );
                checked += 1;
                continue;
            }
            match (status.as_str(), got) {
                ("OK", Ok(dt)) => {
                    assert_eq!(dt.to_millis().to_string(), *a, "line {line_no}: {line}")
                }
                ("ERR", Err(e)) => assert_eq!(e.reason(), a.as_str(), "line {line_no}: {line}"),
                (_, got) => panic!("line {line_no}: {line}\n  xtime: {got:?}"),
            }
            checked += 1;
        }
        assert!(checked > 100);
    }

    #[test]
    fn token_and_length_caps() {
        let fmt = "y ".repeat(128);
        assert_eq!(parser(&fmt).tokens().len(), 256);
        let fmt = "y ".repeat(129);
        let err = TokenParser::compile(&fmt, LocaleConfig::en_us()).unwrap_err();
        assert!(matches!(err, Error::InvalidArgument(_)));
        let fmt = "y".repeat(1025);
        let err = TokenParser::compile(&fmt, LocaleConfig::en_us()).unwrap_err();
        assert_eq!(
            err,
            Error::InputTooLong {
                len: 1025,
                max: 1024
            }
        );
    }

    #[test]
    fn hostile_pairs_stop_at_the_budget() {
        // 128 lazy zone tokens over 2048 characters. A backtracking regex
        // needs astronomically many steps here; the memo finds the match.
        let fmt = "z'a'".repeat(128);
        let text = "a".repeat(2048);
        let started = std::time::Instant::now();
        let m = raw(&text, &fmt).unwrap();
        assert_eq!(m.len(), 256);
        assert_eq!(m.iter().map(|s| s.chars().count()).sum::<usize>(), 2048);
        // The same with an input that cannot match: more states times
        // choices than the budget allows, so the search gives up.
        let text = format!("{}!", "a".repeat(2047));
        assert!(run(&text, &fmt).raw_matches.is_none());
        assert!(started.elapsed() < std::time::Duration::from_secs(20));
    }

    #[test]
    fn memo_makes_dead_ends_cheap() {
        // Without the memo this needs about 2^64 steps.
        let fmt = "dM".repeat(64);
        let text = format!("{}x", "1".repeat(160));
        assert!(run(&text, &fmt).raw_matches.is_none());
        let text = "1".repeat(192);
        let m = raw(&text, &fmt).unwrap();
        assert_eq!(m.len(), 128);
        // Greedy first: the leading tokens take two digits.
        assert_eq!(m[0], "11");
        assert_eq!(m[127], "1");
    }
}
