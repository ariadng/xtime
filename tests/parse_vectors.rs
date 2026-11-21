// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Differential tests: every line of `tests/parse_vectors/*.tsv` is an
//! input with the answer real Luxon gave for it (default zone UTC,
//! now = 2020-07-15T12:34:56.789Z, `setZone: true`). The files were
//! produced at development time with Node; the tests only read them.
//!
//! The Luxon that produced them is the project's reference: `moment/luxon`
//! `master` at commit f427515, which is later than the published 3.7.2
//! release (it still calls itself 3.7.2) and is not released. See
//! `docs/plan/deviations.md`, "Luxon reference version".
//!
//! The generator leaves out inputs that fall under a documented difference
//! (offsets beyond ±99:59, fractions Luxon rounds through a float,
//! Luxon's broken `fullwide` digits 8 and 9, named zones outside
//! 1975–2024).
//!
//! Two differences were introduced after the files were generated, for
//! security (docs/plan/deviations.md, "Security review"). Their vectors
//! stay in the files; `documented_difference` says what xtime must answer
//! for them instead of Luxon's answer:
//!
//! - a numeric offset with minutes above 59 (`+05:60`, `-0199`) is not an
//!   offset, so the text is unparsable (Luxon reads it as hours plus up to
//!   99 minutes);
//! - weekday 0 and week number 0 are out of range (Luxon ignores them).
//!
//! One difference goes the other way (deviations.md, row R-10): white
//! space inside the literal text of a macro expansion is any white space
//! that is not a line break, so xtime reads `8/6/2014,<NBSP>1:07<NNBSP>PM`
//! with the format `f`, which Luxon refuses because its expansion holds a
//! plain space after the comma. `documented_acceptance` names the instant
//! xtime must give.
//!
//! Text with an offset that disagrees with a `[zone]` is refused by
//! default; the vectors run with `strict_offset(false)`, which is the
//! Luxon reading.

#[macro_use]
mod common;
#[macro_use]
mod parse_support;

use parse_support::{Expected, Vector, actual, agrees, vectors};
use xtime::{DateTime, DateTimeOptions, Disambiguation};

fn options(v: &Vector) -> DateTimeOptions {
    // Luxon resolves a repeated local time by the offset in effect "now".
    let mut opts = DateTimeOptions::new()
        .set_zone(true)
        .strict_offset(false)
        .disambiguation(Disambiguation::LuxonCompat);
    if let Some(tag) = &v.locale {
        opts = opts.locale(tag);
    }
    if let Some(ns) = v.numbering {
        opts = opts.numbering_system(ns);
    }
    opts
}

/// `true` when the text ends in a numeric offset whose minutes are above
/// 59: a sign, two digits, an optional colon, and two digits from 60 up
/// (a `[zone]` may follow).
fn ends_in_offset_minutes_above_59(input: &str) -> bool {
    let input = match (input.rfind('['), input.ends_with(']')) {
        (Some(at), true) => &input[..at],
        _ => input,
    };
    let b = input.as_bytes();
    let n = b.len();
    if n < 5 || !b[n - 1].is_ascii_digit() || !(b'6'..=b'9').contains(&b[n - 2]) {
        return false;
    }
    let hours_end = if b[n - 3] == b':' { n - 3 } else { n - 2 };
    hours_end >= 3
        && b[hours_end - 1].is_ascii_digit()
        && b[hours_end - 2].is_ascii_digit()
        && matches!(b[hours_end - 3], b'+' | b'-')
}

/// `true` when a format with the token `ZZ` reads text that holds, at any
/// place, a numeric offset with a colon whose minutes are above 59
/// (`+00:70`): the same deviation as above, for an offset that is not at
/// the end of the text.
fn has_offset_token_minutes_above_59(v: &Vector) -> bool {
    if !v.format.contains("ZZ") {
        return false;
    }
    v.input.as_bytes().windows(6).any(|w| {
        matches!(w[0], b'+' | b'-')
            && w[1].is_ascii_digit()
            && w[2].is_ascii_digit()
            && w[3] == b':'
            && (b'6'..=b'9').contains(&w[4])
            && w[5].is_ascii_digit()
    })
}

/// The reason xtime must give where it deliberately differs from Luxon
/// (see the head of this file); `None` when the vector must agree.
fn documented_difference(v: &Vector) -> Option<&'static str> {
    if ends_in_offset_minutes_above_59(&v.input) || has_offset_token_minutes_above_59(v) {
        return Some("unparsable");
    }
    if v.input == "0" && matches!(v.format.as_str(), "E" | "c" | "W") {
        return Some("unit out of range");
    }
    None
}

/// The instant xtime must give for a vector that Luxon refuses and xtime
/// deliberately reads; `None` for every other vector.
fn documented_acceptance(v: &Vector) -> Option<i64> {
    let loose_space = v.format == "f" && v.input == "8/6/2014,\u{a0}1:07\u{202f}PM";
    // 2014-08-06T13:07:00.000Z, as for the same text with plain spaces.
    loose_space.then_some(1_407_330_420_000)
}

fn check(data: &str, call: impl Fn(&Vector, &DateTimeOptions) -> xtime::Result<DateTime>) {
    let _guard = common::zoned_ctx_utc();
    let tz = common::zones_available();
    // `Zulu` is one of the old names a system may not install.
    let backward = common::backward_names_available();
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut different = 0usize;
    let mut failures: Vec<String> = Vec::new();
    for v in vectors(data) {
        let locale_ok = v
            .locale
            .as_deref()
            .is_none_or(parse_support::locale_available);
        let needs_backward = v.input.ends_with(" Zulu");
        if (v.needs_tz && !tz) || (needs_backward && !backward) || !locale_ok {
            skipped += 1;
            continue;
        }
        ran += 1;
        let got = actual(call(&v, &options(&v)));
        if let Some(wanted) = documented_acceptance(&v) {
            // Luxon refuses this one; xtime must read exactly this instant.
            assert!(
                matches!(&v.expected, Expected::Invalid { reason, .. } if reason == "unparsable"),
                "line {}: no longer a difference: {:?}",
                v.line,
                v.expected
            );
            assert!(
                matches!(&got, Expected::Ok { ts, .. } if *ts == wanted),
                "line {}: {got:?}",
                v.line
            );
            different += 1;
            continue;
        }
        if let Some(wanted) = documented_difference(&v) {
            // Never a silent pass: the answer is Luxon's, or exactly the
            // documented one.
            let documented = matches!(&got, Expected::Invalid { reason, .. } if reason == wanted);
            let same = agrees(&v, &got);
            if same || documented {
                different += usize::from(!same);
                continue;
            }
        }
        if !agrees(&v, &got) {
            failures.push(format!(
                "line {} [{}] input {:?} format {:?} locale {:?} numbering {:?}\n    luxon: {:?}\n    xtime: {:?}",
                v.line, v.api, v.input, v.format, v.locale, v.numbering, v.expected, got
            ));
        }
    }
    println!("{ran} vectors checked, {skipped} skipped, {different} differ as documented");
    assert!(ran > 0);
    if !failures.is_empty() {
        for f in failures.iter().take(25) {
            println!("{f}");
        }
        panic!("{} of {ran} vectors differ from Luxon", failures.len());
    }
}

#[test]
fn iso_matches_luxon() {
    check(include_str!("parse_vectors/iso.tsv"), |v, o| {
        DateTime::from_iso_with(&v.input, o)
    });
}

#[test]
fn rfc2822_matches_luxon() {
    check(include_str!("parse_vectors/rfc2822.tsv"), |v, o| {
        DateTime::from_rfc2822_with(&v.input, o)
    });
}

#[test]
fn http_matches_luxon() {
    check(include_str!("parse_vectors/http.tsv"), |v, o| {
        DateTime::from_http_with(&v.input, o)
    });
}

#[test]
fn sql_matches_luxon() {
    check(include_str!("parse_vectors/sql.tsv"), |v, o| {
        DateTime::from_sql_with(&v.input, o)
    });
}

#[test]
fn from_format_matches_luxon() {
    check(include_str!("parse_vectors/format.tsv"), |v, o| {
        DateTime::from_format_with(&v.input, &v.format, o)
    });
}

/// Macro tokens (`D`, `tt`, `f`, …) are expanded by the formatting package.
/// Skips while that package is a stub.
#[test]
fn from_format_macro_tokens_match_luxon() {
    macros_or_skip!();
    check(include_str!("parse_vectors/macro.tsv"), |v, o| {
        DateTime::from_format_with(&v.input, &v.format, o)
    });
}

#[test]
fn vector_files_are_well_formed() {
    for data in [
        include_str!("parse_vectors/iso.tsv"),
        include_str!("parse_vectors/rfc2822.tsv"),
        include_str!("parse_vectors/http.tsv"),
        include_str!("parse_vectors/sql.tsv"),
        include_str!("parse_vectors/format.tsv"),
    ] {
        let all = vectors(data);
        assert!(all.len() > 100);
        assert!(
            all.iter()
                .any(|v| matches!(v.expected, Expected::Ok { .. }))
        );
        assert!(
            all.iter()
                .any(|v| matches!(v.expected, Expected::Invalid { .. }))
        );
    }
}
