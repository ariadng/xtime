// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `Interval::from_iso`: the three ISO forms, abbreviated ends, zones,
//! failures, and a never-panic loop.
//!
//! `tests/interval_vectors/from_iso.tsv` holds the answers real Luxon
//! master f427515 gave (now = 2020-07-15T12:34:56.789Z); it was produced
//! at development time with `tests/interval_vectors/gen.mjs`. That commit
//! is later than the published 3.7.2 release, which reads the end of an
//! interval on its own (an abbreviated end such as `2007-12-14T13:30/15:30`
//! takes its date from "now" there); `docs/plan/deviations.md` lists the
//! differences.

#[macro_use]
mod common;

use common::{Rng, assert_invalid};
use xtime::{
    DateTimeOptions, Disambiguation, ErrorKind, Interval, Settings, SettingsOverride, Zone,
};

fn utc() -> DateTimeOptions {
    DateTimeOptions::new().zone("utc")
}

fn show(result: xtime::Result<Interval>) -> String {
    match result {
        Ok(i) => i.to_iso(),
        Err(e) => format!("!{}|{}", e.reason(), e.explanation().unwrap_or_default()),
    }
}

/// `true` when the text has more than one `/` outside `[...]`.
fn has_second_separator(input: &str) -> bool {
    let mut in_brackets = false;
    let mut separators = 0;
    for c in input.chars() {
        match c {
            '[' => in_brackets = true,
            ']' => in_brackets = false,
            '/' if !in_brackets => separators += 1,
            _ => {}
        }
    }
    separators > 1
}

#[test]
fn luxon_vectors() {
    let tz = common::zones_available();
    let mut ran = 0usize;
    let mut failures: Vec<String> = Vec::new();
    for line in include_str!("interval_vectors/from_iso.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [zone, code, input, expected] = fields[..] else {
            panic!("malformed vector line: {line:?}");
        };
        let needs_tz = zone != "utc" || code.contains("zone=");
        if needs_tz && !tz {
            continue;
        }
        let _guard = Settings::scoped(
            SettingsOverride::builtin()
                .now(common::FIXED_NOW)
                .tz_source(common::test_tz_source())
                .zone(zone)
                .expect("the default zone of the vector resolves"),
        );
        // Luxon resolves a repeated local time by the offset in effect "now".
        let mut opts = DateTimeOptions::new().disambiguation(Disambiguation::LuxonCompat);
        for part in code.split(',') {
            match part {
                "-" => {}
                "setZone" => opts = opts.set_zone(true),
                other => match other.strip_prefix("zone=") {
                    Some(name) => opts = opts.zone(name),
                    None => panic!("unknown option {other:?}"),
                },
            }
        }
        let actual = show(Interval::from_iso_with(input, &opts));
        ran += 1;
        // Documented difference (docs/plan/deviations.md): Luxon ignores
        // everything after a second `/`; xtime refuses the text.
        if has_second_separator(input) {
            assert!(actual.starts_with("!unparsable"), "{input:?}: {actual}");
            continue;
        }
        if actual != expected {
            failures.push(format!(
                "[{zone} {code}] {input:?}\n   luxon: {expected}\n   xtime: {actual}"
            ));
        }
    }
    assert!(ran >= 160, "only {ran} vectors ran");
    assert!(
        failures.is_empty(),
        "{} of {ran} vectors differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn research_rows() {
    let _guard = common::zoned_ctx_utc();
    let iso = |text: &str| show(Interval::from_iso(text));
    // R 5.11, "Verified (zone utc)".
    let full = "2007-03-01T13:00:00.000Z/2008-05-11T15:30:00.000Z";
    assert_eq!(iso("2007-03-01T13:00:00Z/2008-05-11T15:30:00Z"), full);
    assert_eq!(iso("2007-03-01T13:00:00Z/P1Y2M10DT2H30M"), full);
    assert_eq!(iso("P1Y2M10DT2H30M/2008-05-11T15:30:00Z"), full);
    assert_eq!(
        iso("2007-12-14T13:30/15:30"),
        "2007-12-14T13:30:00.000Z/2007-12-14T15:30:00.000Z"
    );
    assert_eq!(
        iso("2008-02-15/03-14"),
        "2008-02-15T00:00:00.000Z/2008-03-14T00:00:00.000Z"
    );
    assert_eq!(
        iso("2007-11-13/15"),
        "2007-11-13T00:00:00.000Z/2007-11-15T00:00:00.000Z"
    );
    let week = "2008-12-29T00:00:00.000Z/2009-01-04T00:00:00.000Z";
    assert_eq!(iso("2009-W01-1/W01-7"), week);
    assert_eq!(iso("2009-W01-1/7"), week);
    assert_eq!(
        iso("2009-001/100"),
        "2009-01-01T00:00:00.000Z/2009-04-10T00:00:00.000Z"
    );
    // The end inherits the start's offset.
    assert_eq!(
        iso("2007-11-13T09:00+05:00/11-15T12:00"),
        "2007-11-13T04:00:00.000Z/2007-11-15T07:00:00.000Z"
    );
    let keep = DateTimeOptions::new().set_zone(true);
    assert_eq!(
        show(Interval::from_iso_with(
            "2007-11-13T09:00+05:00/12:00",
            &keep
        )),
        "2007-11-13T09:00:00.000+05:00/2007-11-13T12:00:00.000+05:00"
    );

    assert_invalid(
        Interval::from_iso("P1D/P2D"),
        "unparsable",
        Some("the input \"P1D/P2D\" can't be parsed as ISO 8601"),
    );
    assert_invalid(
        Interval::from_iso("2008/2007"),
        "end before start",
        Some(
            "The end of an interval must be after its start, but you had \
             start=2008-01-01T00:00:00.000Z and end=2007-01-01T00:00:00.000Z",
        ),
    );
    for text in ["2007--2008", "2007-03-01/", "/2007-03-01", "", "/", "2016"] {
        let e = common::assert_err_kind(Interval::from_iso(text), ErrorKind::Unparsable);
        assert_eq!(
            e.explanation().unwrap(),
            format!("the input \"{text}\" can't be parsed as ISO 8601")
        );
    }
}

#[test]
fn from_str_and_default_zone() {
    let _guard = common::zoned_ctx_utc();
    let i: Interval = "2016-05-25T09:00/PT1H".parse().unwrap();
    assert_eq!(
        i.to_iso(),
        "2016-05-25T09:00:00.000Z/2016-05-25T10:00:00.000Z"
    );
    assert!("nope".parse::<Interval>().is_err());
}

/// Quirk 11, fixed: a `/` inside a bracketed zone name does not split.
/// Luxon answers "unparsable" to every one of these.
#[test]
fn bracketed_zone_names() {
    zones_or_skip!();
    let _guard = common::zoned_ctx_utc();
    let keep = DateTimeOptions::new().set_zone(true);

    let i = Interval::from_iso_with("2007-11-13T09:00[Europe/Paris]/12:00", &keep).unwrap();
    assert_eq!(
        i.to_iso(),
        "2007-11-13T09:00:00.000+01:00/2007-11-13T12:00:00.000+01:00"
    );
    assert_eq!(i.start().zone().name(), "Europe/Paris");
    assert_eq!(i.end().zone().name(), "Europe/Paris");

    // Without `set_zone` both endpoints are converted to the default zone.
    let i = Interval::from_iso("2007-11-13T09:00[Europe/Paris]/12:00").unwrap();
    assert_eq!(
        i.to_iso(),
        "2007-11-13T08:00:00.000Z/2007-11-13T11:00:00.000Z"
    );

    let i = Interval::from_iso_with(
        "2007-11-13T09:00[Europe/Paris]/2007-11-13T12:00[America/New_York]",
        &keep,
    )
    .unwrap();
    assert_eq!(
        i.to_iso(),
        "2007-11-13T09:00:00.000+01:00/2007-11-13T12:00:00.000-05:00"
    );
    assert_eq!(i.end().zone().name(), "America/New_York");

    // A duration on either side of a bracketed date-time.
    let i = Interval::from_iso_with("2016-05-25T09:00[America/New_York]/PT90M", &keep).unwrap();
    assert_eq!(
        i.to_iso(),
        "2016-05-25T09:00:00.000-04:00/2016-05-25T10:30:00.000-04:00"
    );
    let i = Interval::from_iso_with("P1D/2016-03-13T12:00[America/New_York]", &keep).unwrap();
    assert_eq!(
        i.to_iso(),
        "2016-03-12T12:00:00.000-05:00/2016-03-13T12:00:00.000-04:00"
    );

    // An unknown zone, or brackets that never close, is still an error.
    for text in [
        "2007-11-13T09:00[Fantasia/Castle]/12:00",
        "2007-11-13T09:00[Europe/Paris/12:00",
        "2007-11-13T09:00[Europe/Paris]",
        "[Europe/Paris]/[Europe/Paris]",
    ] {
        common::assert_err_kind(Interval::from_iso(text), ErrorKind::Unparsable);
    }
}

#[test]
fn options_and_limits() {
    let _guard = common::zoned_ctx_utc();
    // The locale of the options reaches both endpoints.
    let fr = utc().locale("fr");
    let i = Interval::from_iso_with("2016-05-25/2016-05-26", &fr).unwrap();
    assert_eq!(i.start().locale(), "fr");
    assert_eq!(i.end().locale(), "fr");
    let i = Interval::from_iso_with("2016-05-25/P1D", &fr).unwrap();
    assert_eq!(i.end().locale(), "fr");

    // A zone option that cannot be resolved is an error, not a panic.
    let bad = DateTimeOptions::new().zone("Fantasia/Castle");
    assert!(Interval::from_iso_with("2016-05-25/2016-05-26", &bad).is_err());

    // Length cap: 2 × 1024 + 1 bytes.
    let long = format!("2016-05-25/{}", "9".repeat(2040));
    assert!(long.len() > 2049);
    let e = common::assert_err_kind(Interval::from_iso(&long), ErrorKind::InputTooLong);
    assert!(
        e.to_string().len() < 400,
        "the error does not echo the input"
    );
    let at_cap = format!("2016-05-25/{}", "9".repeat(2049 - 11));
    assert_eq!(at_cap.len(), 2049);
    common::assert_err_kind(Interval::from_iso(&at_cap), ErrorKind::Unparsable);

    // Out of range on either side.
    assert!(Interval::from_iso("2016-05-25/P999999999Y").is_err());
    assert!(Interval::from_iso("P999999999Y/2016-05-25").is_err());
    assert!(Interval::from_iso("+275760-09-13T00:00:00.000Z/PT1S").is_err());
    let edge = Interval::from_iso("+275760-09-12T23:59:59.999Z/PT0.001S").unwrap();
    assert_eq!(edge.end().to_millis(), 8_640_000_000_000_000);
    assert!(edge.split_by(1i64).unwrap().count() == 1);
}

/// Random and mutated text never panics, and what parses obeys the
/// invariant.
#[test]
fn never_panics() {
    let _guard = common::zoned_ctx_utc();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet: Vec<char> =
        "0123456789-:/TWPYMDHSZ+.,[] ptz\u{e9}\u{6708}\u{1f600}\0\nAmerica_NwYokEup"
            .chars()
            .collect();
    let seeds = [
        "2007-03-01T13:00:00Z/2008-05-11T15:30:00Z",
        "2007-03-01T13:00:00Z/P1Y2M10DT2H30M",
        "P1Y2M10DT2H30M/2008-05-11T15:30:00Z",
        "2009-W01-1/W01-7",
        "2009-001/100",
        "2007-11-13T09:00[Europe/Paris]/12:00",
        "2016-05-25T09:00:00.123456789+05:30/26T10:00",
        "-271821-04-20T00:00:00Z/+275760-09-13T00:00:00Z",
    ];
    let options = [
        DateTimeOptions::new(),
        DateTimeOptions::new().set_zone(true),
        DateTimeOptions::new().zone("UTC+14").locale("ja"),
    ];
    for i in 0..common::iters() {
        let text = if rng.coin() {
            let len = rng.below(48);
            rng.string_from(&alphabet, len)
        } else {
            // Mutate a valid interval: replace, insert or delete characters.
            let mut chars: Vec<char> = rng.pick(&seeds).chars().collect();
            for _ in 0..=rng.below(3) {
                let at = rng.below(chars.len().max(1));
                match rng.below(3) {
                    0 if at < chars.len() => chars[at] = *rng.pick(&alphabet),
                    1 => chars.insert(at.min(chars.len()), *rng.pick(&alphabet)),
                    _ if at < chars.len() => {
                        chars.remove(at);
                    }
                    _ => {}
                }
            }
            chars.into_iter().collect()
        };
        let opts = rng.pick(&options);
        if let Ok(interval) = Interval::from_iso_with(&text, opts) {
            assert!(
                interval.start() <= interval.end(),
                "seed {seed:#x}, iteration {i}: {text:?} gave {interval:?}"
            );
            // The text forms never panic either.
            let _ = (interval.to_iso(), interval.to_string(), interval.is_empty());
        }
    }
    // Oversized and degenerate input.
    for text in [
        "/".repeat(5000),
        "[".repeat(2049),
        "P".repeat(2049),
        format!("{}/{}", "1".repeat(1024), "2".repeat(1024)),
        "\u{1f600}/\u{1f600}".to_string(),
    ] {
        assert!(Interval::from_iso(&text).is_err());
    }
}
