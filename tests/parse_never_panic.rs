// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Never-panic loops over every parsing entry point: random, mutated,
//! multi-byte and oversized input from the fixed-seed generator. The only
//! assertions are invariants that hold for any input: the call returns, a
//! value is inside the supported range, an error message stays short.

#[macro_use]
mod common;
#[macro_use]
mod parse_support;

use common::Rng;
use xtime::{
    DateTime, DateTimeOptions, Disambiguation, ErrorKind, LeapSecondPolicy, LocaleOptions,
    NumberingSystem, TokenParser,
};

const MAX_TS: i64 = 8_640_000_000_000_000;

const SEEDS: [&str; 40] = [
    "2016-05-25T09:24:15.123+05:30",
    "2016-05-25T09:24:15.123+05:30[Europe/Paris]",
    "20160525T092415Z",
    "2016-W21-3T09:24",
    "2016-200T24:00",
    "+002016-05-25",
    "-271821-04-20T00:00:00Z",
    "+275760-09-13T00:00:00Z",
    "09:24:15,123456",
    "2016-12-31T23:59:60Z",
    "2016-11-06T01:30:00-05:00[America/New_York]",
    "2016-05-25T09:24:15[+05:30]",
    "Fri, 25 Nov 2016 13:23:12 +0600",
    "Tue, 01 Nov 2016 13:23:12 EDT (comment)",
    "1 Nov 16 13:23 Z",
    "Sun, 06 Nov 1994 08:49:37 GMT",
    "Sunday, 06-Nov-94 08:49:37 GMT",
    "Sun Nov  6 08:49:37 1994",
    "2017-05-15 09:12:34.342 America/Los_Angeles",
    "2017-05-15 09:12:34.342 +06:00",
    "09:12:34 UTC",
    "8/6/2014, 1:07 PM",
    "August 6, 2014 at 1:07 PM EDT",
    "Wednesday, August 6, 2014",
    "2014-08-06 13:07 Europe/Paris",
    "Q3 2014",
    "BC 44",
    "١٩٨٢-٠٥-٢٥",
    "一九八二年五月二五日",
    "25 mai 1982",
    "1:07 p.\u{202F}m.",
    "2014年8月6日 午後1:07",
    "6 августа 2014 г.",
    "+05:30",
    "-0030",
    "((((((((((",
    "))))((((",
    "[[[[]]]]",
    "",
    " ",
];

const FORMATS: [&str; 30] = [
    "yyyy-MM-dd'T'HH:mm:ss.SSSZZ",
    "yyyy-MM-dd HH:mm z",
    "M/d/yyyy, h:mm a",
    "EEEE, MMMM d, yyyy",
    "EEE dd LLL yy",
    "kkkk-'W'WW-E",
    "yyyy ooo",
    "'Q'q yyyy",
    "G y",
    "GG yyyyy",
    "ss.u",
    "ss.uu uuu S SSS",
    "h a H",
    "dMyyyy",
    "yMMdd",
    "ZZZH",
    "z z z",
    "zd",
    "D",
    "DDDD",
    "t",
    "TT",
    "f",
    "FFFF",
    "ffff",
    "yyyy年M月d日",
    "X x ZZZZ ZZZZZ",
    "''''",
    "'",
    "",
];

const TOKEN_CHARS: &str = "yMLdoHhmsSuaqkWEcZzGDtTfFXx'' -/:.,年";

const TEXT_CHARS: &str = "0123456789012345678901234567890123456789--::..,,//  TtZzWw++[]()APMapm\t\n\r\u{00A0}\u{202F}é日١٩一〇\u{1F600}\u{0301}\0";

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// A random string over an alphabet.
fn random_text(rng: &mut Rng, alphabet: &[char], max_len: usize) -> String {
    let len = rng.below(max_len + 1);
    rng.string_from(alphabet, len)
}

/// A seed with a few random edits.
fn mutated(rng: &mut Rng, seed: &str, alphabet: &[char]) -> String {
    let mut text = chars(seed);
    for _ in 0..1 + rng.below(4) {
        let at = rng.below(text.len() + 1);
        match rng.below(5) {
            0 if !text.is_empty() => {
                text.remove(at.min(text.len() - 1));
            }
            1 => text.insert(at, *rng.pick(alphabet)),
            2 if !text.is_empty() => {
                let i = at.min(text.len() - 1);
                text[i] = *rng.pick(alphabet);
            }
            3 if text.len() > 1 => {
                let i = at.min(text.len() - 2);
                text.swap(i, i + 1);
            }
            _ => {
                // Repeat a slice of the text.
                let i = at.min(text.len());
                let piece: Vec<char> = text[i..].iter().take(8).copied().collect();
                for (k, c) in piece.into_iter().enumerate() {
                    text.insert(i + k, c);
                }
            }
        }
    }
    text.into_iter().collect()
}

/// Bytes cut in the middle of a character, repaired the lossy way.
fn cut_mid_character(rng: &mut Rng, seed: &str) -> String {
    let bytes = seed.as_bytes();
    let end = rng.below(bytes.len() + 1);
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// Text around and beyond the length caps.
fn oversized(rng: &mut Rng, alphabet: &[char]) -> String {
    let unit = match rng.below(4) {
        0 => rng.pick(&SEEDS).to_string(),
        1 => rng.pick(alphabet).to_string(),
        2 => "9".to_string(),
        _ => "é".to_string(),
    };
    let unit = if unit.is_empty() {
        " ".to_string()
    } else {
        unit
    };
    let target = *rng.pick(&[1000usize, 1023, 1024, 1025, 2047, 2048, 2049, 5000, 70_000]);
    unit.repeat(target / unit.len() + rng.below(2))
}

fn any_text(rng: &mut Rng, alphabet: &[char]) -> String {
    match rng.below(20) {
        0 => oversized(rng, alphabet),
        1 | 2 => cut_mid_character(rng, rng.clone().pick::<&str>(&SEEDS)),
        3..=7 => random_text(rng, alphabet, 40),
        8 => random_text(rng, alphabet, 400),
        _ => {
            let seed = *rng.pick(&SEEDS);
            mutated(rng, seed, alphabet)
        }
    }
}

fn any_format(rng: &mut Rng, token_chars: &[char]) -> String {
    match rng.below(10) {
        0 => oversized(rng, token_chars),
        1..=3 => random_text(rng, token_chars, 24),
        4 => random_text(rng, token_chars, 300),
        _ => {
            let seed = *rng.pick(&FORMATS);
            if rng.coin() {
                seed.to_string()
            } else {
                mutated(rng, seed, token_chars)
            }
        }
    }
}

fn any_options(rng: &mut Rng) -> DateTimeOptions {
    let mut opts = DateTimeOptions::new();
    match rng.below(8) {
        0 => opts = opts.zone("utc"),
        1 => opts = opts.zone("UTC+14"),
        2 => opts = opts.zone("America/New_York"),
        3 => opts = opts.zone("Australia/Lord_Howe"),
        4 => opts = opts.zone("Not/AZone"),
        5 => opts = opts.zone(-5999),
        _ => {}
    }
    if rng.coin() {
        opts = opts.set_zone(true);
    }
    if rng.below(3) == 0 {
        opts = opts.locale(rng.pick::<&str>(&[
            "en-US",
            "en-GB",
            "fr",
            "de",
            "es",
            "ja",
            "id",
            "ru",
            "pt-BR",
            "tlh",
            "",
            "x",
            "ar-u-nu-arab",
            "th-u-ca-buddhist",
            "ja-u-ca-japanese",
        ]));
    }
    if rng.below(4) == 0 {
        let names = [
            "latn", "arab", "arabext", "bali", "beng", "deva", "fullwide", "gujr", "hanidec",
            "khmr", "knda", "laoo", "limb", "mlym", "mong", "mymr", "orya", "tamldec", "telu",
            "thai", "tibt",
        ];
        let ns: NumberingSystem = rng.pick(&names).parse().expect("numbering system");
        opts = opts.numbering_system(ns);
    }
    match rng.below(6) {
        0 => opts = opts.disambiguation(Disambiguation::Later),
        1 => opts = opts.disambiguation(Disambiguation::Reject),
        2 => opts = opts.disambiguation(Disambiguation::LuxonCompat),
        _ => {}
    }
    if rng.below(4) == 0 {
        opts = opts.leap_seconds(LeapSecondPolicy::Clamp);
    }
    if rng.below(4) == 0 {
        opts = opts.strict_offset(true);
    }
    opts
}

/// What must hold for any outcome of any parser.
fn check(result: &xtime::Result<DateTime>, what: &str, seed: u64, iteration: usize) {
    match result {
        Ok(dt) => {
            assert!(
                (-MAX_TS..=MAX_TS).contains(&dt.to_millis()),
                "{what}: out of range (seed {seed}, iteration {iteration})"
            );
            assert!(
                dt.offset_seconds().abs() < 100 * 3600,
                "{what}: offset (seed {seed}, iteration {iteration})"
            );
        }
        Err(e) => {
            let reason = e.reason();
            let explanation = e.explanation().unwrap_or_default();
            assert!(
                reason.chars().count() <= 600 && explanation.chars().count() <= 1200,
                "{what}: long error (seed {seed}, iteration {iteration})"
            );
            let shown = e.to_string();
            assert!(
                !shown.contains('\n') && !shown.contains('\0') && !shown.contains('\u{1b}'),
                "{what}: raw control character in {shown:?} (seed {seed}, iteration {iteration})"
            );
        }
    }
}

#[test]
fn fixed_grammars_never_panic() {
    let _guard = common::zoned_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = chars(TEXT_CHARS);
    for i in 0..common::iters() {
        let text = any_text(&mut rng, &alphabet);
        let opts = any_options(&mut rng);
        check(&DateTime::from_iso(&text), "from_iso", seed, i);
        check(
            &DateTime::from_iso_with(&text, &opts),
            "from_iso_with",
            seed,
            i,
        );
        check(&text.parse::<DateTime>(), "FromStr", seed, i);
        check(&DateTime::from_rfc2822(&text), "from_rfc2822", seed, i);
        check(
            &DateTime::from_rfc2822_with(&text, &opts),
            "from_rfc2822_with",
            seed,
            i,
        );
        check(&DateTime::from_http(&text), "from_http", seed, i);
        check(
            &DateTime::from_http_with(&text, &opts),
            "from_http_with",
            seed,
            i,
        );
        check(&DateTime::from_sql(&text), "from_sql", seed, i);
        check(
            &DateTime::from_sql_with(&text, &opts),
            "from_sql_with",
            seed,
            i,
        );
        // The length cap is the first check of every entry point.
        if text.len() > 1024 {
            for r in [
                DateTime::from_iso(&text),
                DateTime::from_rfc2822(&text),
                DateTime::from_http(&text),
                DateTime::from_sql(&text),
            ] {
                assert_eq!(
                    r.unwrap_err().kind(),
                    ErrorKind::InputTooLong,
                    "seed {seed}, iteration {i}"
                );
            }
        }
    }
}

#[test]
fn from_format_never_panics() {
    let _guard = common::zoned_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = chars(TEXT_CHARS);
    let token_chars = chars(TOKEN_CHARS);
    for i in 0..common::iters() {
        let text = any_text(&mut rng, &alphabet);
        let fmt = any_format(&mut rng, &token_chars);
        let opts = any_options(&mut rng);
        check(&DateTime::from_format(&text, &fmt), "from_format", seed, i);
        let with = DateTime::from_format_with(&text, &fmt, &opts);
        check(&with, "from_format_with", seed, i);
        let explain = DateTime::from_format_explain(&text, &fmt, &opts);
        // The explanation and the parse agree on whether the text matches.
        if explain.raw_matches.is_none() {
            assert!(with.is_err(), "seed {seed}, iteration {i}");
            assert!(explain.error.is_some(), "seed {seed}, iteration {i}");
            assert!(explain.matches.is_empty(), "seed {seed}, iteration {i}");
        }
        if let Some(raw) = &explain.raw_matches {
            assert_eq!(
                raw.len(),
                explain.tokens.len(),
                "seed {seed}, iteration {i}"
            );
            assert_eq!(raw.concat(), text, "seed {seed}, iteration {i}");
        }
        if text.len() > 2048 {
            assert_eq!(
                with.unwrap_err().kind(),
                ErrorKind::InputTooLong,
                "seed {seed}, iteration {i}"
            );
        }
    }
}

#[test]
fn token_parser_never_panics() {
    let _guard = common::zoned_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = chars(TEXT_CHARS);
    let token_chars = chars(TOKEN_CHARS);
    for i in 0..common::iters() / 4 {
        let fmt = any_format(&mut rng, &token_chars);
        let mut loc = LocaleOptions::new();
        if rng.coin() {
            loc = loc.locale(rng.pick::<&str>(&[
                "en-US",
                "fr",
                "ja",
                "de",
                "zz",
                "\u{0}",
                "en-u-nu-thai",
            ]));
        }
        if rng.below(4) == 0 {
            loc = loc.numbering_system(NumberingSystem::Hanidec);
        }
        match TokenParser::new(&fmt, &loc) {
            Ok(parser) => {
                assert_eq!(parser.format(), fmt, "seed {seed}, iteration {i}");
                assert!(parser.tokens().len() <= 256, "seed {seed}, iteration {i}");
                assert!(fmt.len() <= 1024, "seed {seed}, iteration {i}");
                let pattern = parser.pattern();
                assert!(pattern.starts_with('^') && pattern.ends_with('$'));
                for _ in 0..4 {
                    let text = any_text(&mut rng, &alphabet);
                    let opts = any_options(&mut rng);
                    let r = DateTime::from_format_parser(&text, &parser, &opts);
                    check(&r, "from_format_parser", seed, i);
                }
                // The same parser gives the same answer as `from_format`.
                let text = any_text(&mut rng, &alphabet);
                let mut opts = DateTimeOptions::new().zone("utc");
                if !parser.locale().is_empty() && rng.coin() {
                    opts = opts.set_zone(true);
                }
                let direct = DateTime::from_format_with(&text, &fmt, &opts);
                if let Ok(same_locale) = TokenParser::new(&fmt, &LocaleOptions::new()) {
                    let reused = DateTime::from_format_parser(&text, &same_locale, &opts);
                    assert_eq!(
                        direct
                            .as_ref()
                            .map(DateTime::to_millis)
                            .map_err(|e| e.kind()),
                        reused
                            .as_ref()
                            .map(DateTime::to_millis)
                            .map_err(|e| e.kind()),
                        "seed {seed}, iteration {i}: {text:?} / {fmt:?}"
                    );
                }
            }
            Err(e) => {
                assert!(
                    matches!(
                        e.kind(),
                        ErrorKind::InputTooLong
                            | ErrorKind::InvalidArgument
                            | ErrorKind::UnsupportedCalendar
                    ),
                    "seed {seed}, iteration {i}: {e}"
                );
            }
        }
    }
}

#[test]
fn every_single_character_and_short_string() {
    let _guard = common::zoned_ctx_utc();
    // Exhaustive over a small alphabet: all strings up to length three.
    let alphabet = chars("0:-+TZW.[] é");
    let mut texts = vec![String::new()];
    let mut frontier = vec![String::new()];
    for _ in 0..3 {
        let mut next = Vec::new();
        for prefix in &frontier {
            for c in &alphabet {
                let mut s = prefix.clone();
                s.push(*c);
                next.push(s);
            }
        }
        texts.extend(next.iter().cloned());
        frontier = next;
    }
    for text in &texts {
        check(&DateTime::from_iso(text), "from_iso", 0, 0);
        check(&DateTime::from_sql(text), "from_sql", 0, 0);
        check(&DateTime::from_rfc2822(text), "from_rfc2822", 0, 0);
        check(&DateTime::from_http(text), "from_http", 0, 0);
        check(&DateTime::from_format(text, "H:mZ"), "from_format", 0, 0);
        check(&DateTime::from_format("0:0+0", text), "from_format", 0, 0);
    }
}
