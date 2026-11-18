//! Differential tests: every line of `tests/parse_vectors/*.tsv` is an
//! input with the answer real Luxon 3.7.2 gave for it (default zone UTC,
//! now = 2020-07-15T12:34:56.789Z, `setZone: true`). The files were
//! produced at development time with Node; the tests only read them.
//!
//! The generator leaves out inputs that fall under a documented difference
//! (offsets beyond ±99:59, fractions Luxon rounds through a float,
//! Luxon's broken `fullwide` digits 8 and 9, named zones outside
//! 1975–2024).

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
        .disambiguation(Disambiguation::LuxonCompat);
    if let Some(tag) = &v.locale {
        opts = opts.locale(tag);
    }
    if let Some(ns) = v.numbering {
        opts = opts.numbering_system(ns);
    }
    opts
}

fn check(data: &str, call: impl Fn(&Vector, &DateTimeOptions) -> xtime::Result<DateTime>) {
    let _guard = common::fixed_ctx_utc();
    let tz = common::tz_available();
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut failures: Vec<String> = Vec::new();
    for v in vectors(data) {
        let locale_ok = v
            .locale
            .as_deref()
            .is_none_or(parse_support::locale_available);
        if (v.needs_tz && !tz) || !locale_ok {
            skipped += 1;
            continue;
        }
        ran += 1;
        let got = actual(call(&v, &options(&v)));
        if !agrees(&v, &got) {
            failures.push(format!(
                "line {} [{}] input {:?} format {:?} locale {:?} numbering {:?}\n    luxon: {:?}\n    xtime: {:?}",
                v.line, v.api, v.input, v.format, v.locale, v.numbering, v.expected, got
            ));
        }
    }
    println!("{ran} vectors checked, {skipped} skipped");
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
