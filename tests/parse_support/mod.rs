// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Helpers shared by the `parse_*` integration tests: an ISO text writer
//! built on the public getters (so the tests do not depend on the
//! formatting package), a reader for the differential vector files, and a
//! probe for the macro-token support of the formatting package.
#![allow(dead_code, unused_macros)]

use xtime::{DateTime, DateTimeOptions, Locale, LocaleOptions, NumberingSystem};

/// Luxon's default `toISO()` text, from the public getters.
pub fn iso(dt: &DateTime) -> String {
    let y = dt.year();
    let year = if (0..=9999).contains(&y) {
        format!("{y:04}")
    } else if y < 0 {
        format!("-{:06}", -i64::from(y))
    } else {
        format!("+{y:06}")
    };
    let minutes = dt.offset().abs();
    let offset = if dt.is_offset_fixed() && dt.offset_seconds() == 0 {
        "Z".to_string()
    } else {
        let sign = if dt.offset_seconds() < 0 { '-' } else { '+' };
        format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
    };
    format!(
        "{year}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{offset}",
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        dt.millisecond()
    )
}

/// [`iso`] of a result, or `ERR <reason>`.
pub fn iso_r(r: xtime::Result<DateTime>) -> String {
    match r {
        Ok(dt) => iso(&dt),
        Err(e) => format!("ERR {}", e.reason()),
    }
}

/// Options that keep the zone found in the text.
pub fn keep() -> DateTimeOptions {
    DateTimeOptions::new().set_zone(true)
}

/// `true` once the formatting package expands macro tokens. Until then
/// `expand_format` is a stub that returns an empty string, and tests of
/// macro tokens skip.
pub fn macros_available() -> bool {
    !DateTime::expand_format("D", &LocaleOptions::new()).is_empty()
}

/// Returns from the current test when macro tokens are not implemented yet.
macro_rules! macros_or_skip {
    () => {
        if !$crate::parse_support::macros_available() {
            println!("skipped: macro tokens are not implemented yet");
            return;
        }
    };
}

/// `true` when the locale has its own data (feature `locales`).
pub fn locale_available(tag: &str) -> bool {
    Locale::is_available(tag)
}

/// Undoes the escaping of the vector files.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// What real Luxon answered for one vector.
#[derive(Debug, Clone, PartialEq)]
pub enum Expected {
    /// A valid `DateTime` (parsed with `setZone: true`).
    Ok { ts: i64, offset: i32, zone: String },
    /// An invalid `DateTime`.
    Invalid {
        reason: String,
        explanation: Option<String>,
    },
    /// A thrown error with this message.
    Throw(String),
}

/// One line of a vector file.
#[derive(Debug, Clone)]
pub struct Vector {
    pub line: usize,
    pub api: String,
    pub needs_tz: bool,
    pub locale: Option<String>,
    pub numbering: Option<NumberingSystem>,
    pub input: String,
    pub format: String,
    pub expected: Expected,
}

/// Parses a vector file: tab-separated `api, flags, input, format, status,
/// values…` with `\\`, `\t`, `\n`, `\r` escaped.
pub fn vectors(data: &str) -> Vec<Vector> {
    let mut out = Vec::new();
    for (idx, raw) in data.split('\n').enumerate() {
        if raw.is_empty() {
            continue;
        }
        let cols: Vec<String> = raw.split('\t').map(unescape).collect();
        assert!(cols.len() >= 6, "line {}: {raw:?}", idx + 1);
        let mut needs_tz = false;
        let mut locale = None;
        let mut numbering = None;
        for flag in cols[1].split(',').filter(|f| !f.is_empty()) {
            if flag == "tz" {
                needs_tz = true;
            } else if let Some(tag) = flag.strip_prefix("loc=") {
                locale = Some(tag.to_string());
            } else if let Some(nu) = flag.strip_prefix("nu=") {
                numbering = Some(nu.parse().expect("numbering system"));
            } else {
                panic!("line {}: unknown flag {flag}", idx + 1);
            }
        }
        let col = |i: usize| cols.get(i).cloned().unwrap_or_default();
        let expected = match cols[4].as_str() {
            "OK" => Expected::Ok {
                ts: col(5).parse().expect("ts"),
                offset: col(6).parse().expect("offset"),
                zone: col(7),
            },
            "ERR" => Expected::Invalid {
                reason: col(5),
                explanation: Some(col(6)).filter(|e| !e.is_empty()),
            },
            "THROW" => Expected::Throw(col(5)),
            other => panic!("line {}: unknown status {other}", idx + 1),
        };
        out.push(Vector {
            line: idx + 1,
            api: cols[0].clone(),
            needs_tz,
            locale,
            numbering,
            input: cols[2].clone(),
            format: cols[3].clone(),
            expected,
        });
    }
    out
}

/// What xtime answered, in the shape of [`Expected`].
pub fn actual(r: xtime::Result<DateTime>) -> Expected {
    match r {
        Ok(dt) => Expected::Ok {
            ts: dt.to_millis(),
            offset: dt.offset(),
            zone: dt.zone_name(),
        },
        Err(e) => Expected::Invalid {
            reason: e.reason().into_owned(),
            explanation: e.explanation(),
        },
    }
}

/// `true` when xtime repeats `s` in an error message exactly as Luxon
/// does: at most 120 characters and nothing that gets escaped.
pub fn echoed_verbatim(s: &str) -> bool {
    s.chars().count() <= 120
        && s.chars()
            .all(|c| c == '"' || c == '\'' || c.escape_debug().count() == 1)
}

/// `true` when the two answers agree. A thrown Luxon error corresponds to
/// an `Err` whose reason is the message. Where xtime escapes or truncates
/// the echoed input (control characters, long text), only the reasons are
/// compared.
pub fn agrees(v: &Vector, actual: &Expected) -> bool {
    match (&v.expected, actual) {
        (Expected::Throw(msg), Expected::Invalid { reason, .. }) => msg == reason,
        (Expected::Invalid { reason: a, .. }, Expected::Invalid { reason: b, .. })
            if !(echoed_verbatim(&v.input) && echoed_verbatim(&v.format)) =>
        {
            a == b
        }
        // Luxon reports a zone name as it was typed; xtime reports the
        // canonical spelling.
        (
            Expected::Ok { ts, offset, zone },
            Expected::Ok {
                ts: ts2,
                offset: offset2,
                zone: zone2,
            },
        ) => ts == ts2 && offset == offset2 && zone.eq_ignore_ascii_case(zone2),
        (a, b) => a == b,
    }
}
