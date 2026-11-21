// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `LuxonReference::Release372`: xtime against the published Luxon 3.7.2.
//!
//! `tests/release372_vectors/vectors.tsv` holds calls made on the published
//! release (tag `3.7.2`, commit 4262a38) under Node 22 and what they
//! returned; `tests/release372_vectors/gen.mjs` wrote it and describes the
//! line format. Every line is replayed here inside a scope with
//! `LuxonReference::Release372` and must give exactly the recorded answer:
//! floats bit for bit, the sign of zero included.
//!
//! The lines cover the behaviours in which the release differs from Luxon
//! master (D2, D3, D5 to D11, D13, D15 to D18 of
//! `docs/research/luxon-research-audit.md`, section 1) with random input:
//! mixed signs, fractions, both conversion accuracies, several zones.
//!
//! The clock is pinned to 2020-07-15T12:34:56.789Z and the default zone is
//! America/New_York, as in the generator.

#[macro_use]
mod common;

use std::collections::BTreeMap;
use xtime::{
    ConversionAccuracy, DateTime, DateTimeOptions, Duration, DurationFormatOptions, DurationObject,
    DurationOptions, IanaZone, Interval, IsoFormat, IsoOptions, LocaleOptions, LuxonReference,
    Settings, SettingsGuard, SettingsOverride, SignMode, StartOfOptions, Unit, UnitSet,
    WeekSettings, Zone,
};

const VECTORS: &str = include_str!("release372_vectors/vectors.tsv");

/// The generator's context plus the published release as the reference.
fn release_ctx() -> (SettingsGuard, SettingsGuard) {
    let base = common::zoned_ctx();
    let reference =
        Settings::scoped(SettingsOverride::new().luxon_reference(LuxonReference::Release372));
    (base, reference)
}

// ------------------------------------------------------------- decoding

/// A JavaScript number as the generator prints it.
fn number(text: &str) -> f64 {
    text.parse::<f64>()
        .unwrap_or_else(|_| panic!("not a number: {text:?}"))
}

/// The inverse of `JSON.stringify` for a string.
fn json(text: &str) -> String {
    let inner = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or_else(|| panic!("not a JSON string: {text:?}"));
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('b') => out.push('\u{8}'),
            Some('f') => out.push('\u{c}'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                let code = u32::from_str_radix(&hex, 16).unwrap();
                out.push(char::from_u32(code).unwrap());
            }
            Some(other) => out.push(other),
            None => panic!("dangling backslash in {text:?}"),
        }
    }
    out
}

/// Nine slots, `_` for a unit that is not set.
fn slots(text: &str) -> [Option<f64>; 9] {
    let mut out = [None; 9];
    let parts: Vec<&str> = text.split(',').collect();
    assert_eq!(parts.len(), 9, "{text:?}");
    for (slot, part) in out.iter_mut().zip(parts) {
        if part != "_" {
            *slot = Some(number(part));
        }
    }
    out
}

fn unit_set(text: &str) -> UnitSet {
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(|t| Unit::ALL[t.parse::<usize>().unwrap()])
        .fold(UnitSet::EMPTY, UnitSet::with)
}

fn object(values: &[Option<f64>; 9]) -> DurationObject {
    let pairs: Vec<(&str, f64)> = Unit::ALL
        .iter()
        .zip(values)
        .filter_map(|(unit, value)| value.map(|v| (unit.plural(), v)))
        .collect();
    DurationObject::from_pairs(&pairs).unwrap()
}

fn duration(accuracy: &str, values: &str) -> Duration {
    let accuracy = match accuracy {
        "casual" => ConversionAccuracy::Casual,
        "longterm" => ConversionAccuracy::Longterm,
        other => panic!("unknown accuracy {other:?}"),
    };
    Duration::from_object_with(
        object(&slots(values)),
        &DurationOptions::new().conversion_accuracy(accuracy),
    )
    .unwrap()
}

/// The values of a duration, printed so that two prints are equal exactly
/// when every unit is set alike and holds the same bits.
fn bits_of(d: &Duration) -> String {
    // `to_object` gives the stored values; `Duration::get` reads a
    // negative zero as 0.
    let stored = d.to_object();
    let values = Unit::ALL.map(|unit| stored.get(unit));
    bits_of_slots(&values)
}

fn bits_of_slots(values: &[Option<f64>; 9]) -> String {
    values
        .iter()
        .map(|value| match value {
            Some(v) => format!("{v:?}#{:016x}", v.to_bits()),
            None => "_".to_string(),
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn zoned(zone: &str) -> DateTimeOptions {
    DateTimeOptions::new().zone(zone)
}

fn at(ms: &str, zone: &str) -> DateTime {
    DateTime::from_millis_with(ms.parse().unwrap(), &zoned(zone)).unwrap()
}

fn week_settings(text: &str) -> Option<WeekSettings> {
    if text == "-" {
        return None;
    }
    let parts: Vec<&str> = text.split(',').collect();
    let weekend: Vec<u8> = parts[2].split('+').map(|d| d.parse().unwrap()).collect();
    Some(
        WeekSettings::new(
            parts[0].parse().unwrap(),
            parts[1].parse().unwrap(),
            &weekend,
        )
        .unwrap(),
    )
}

fn show_dt(result: xtime::Result<DateTime>) -> String {
    match result {
        Ok(dt) => dt.to_iso(),
        Err(e) => format!("INVALID({})", e.reason()),
    }
}

// --------------------------------------------------------------- replay

/// Runs one line; `Err` holds what xtime answered instead.
#[allow(clippy::too_many_lines)]
fn replay(f: &[&str]) -> Result<(), String> {
    let same = |got: String, want: &str| {
        if got == want { Ok(()) } else { Err(got) }
    };
    let same_values = |got: &Duration, want: &str| {
        let (got, want) = (bits_of(got), bits_of_slots(&slots(want)));
        if got == want {
            Ok(())
        } else {
            Err(format!("{got}\n      want {want}"))
        }
    };
    match f[0] {
        "shift" => same_values(&duration(f[1], f[2]).shift_to(unit_set(f[3])), f[4]),
        "normalize" => same_values(&duration(f[1], f[2]).normalize(), f[3]),
        "rescale" => same_values(&duration(f[1], f[2]).rescale(), f[3]),
        "shiftall" => same_values(&duration(f[1], f[2]).shift_to_all(), f[3]),
        "as" => {
            let unit = Unit::ALL[f[3].parse::<usize>().unwrap()];
            let got = duration(f[1], f[2]).as_unit(unit);
            let want = number(f[4]);
            if got.to_bits() == want.to_bits() {
                Ok(())
            } else {
                Err(format!("{got:?}"))
            }
        }
        "dfmt" => {
            let sign_mode = match f[4] {
                "negative" => SignMode::Negative,
                "all" => SignMode::All,
                "negativeLargestOnly" => SignMode::NegativeLargestOnly,
                other => panic!("unknown sign mode {other:?}"),
            };
            let o = DurationFormatOptions::new()
                .sign_mode(sign_mode)
                .floor(f[5] == "1");
            same(
                duration(f[1], f[2]).to_format_with(&json(f[3]), o),
                &json(f[6]),
            )
        }
        "diff" => {
            let d = at(f[1], f[2])
                .diff(&at(f[3], f[4]), unit_set(f[5]))
                .map_err(|e| e.to_string())?;
            same_values(&d, f[6])
        }
        "plus" | "minus" => {
            let start = at(f[1], f[2]);
            let d = object(&slots(f[3]));
            let result = if f[0] == "plus" {
                start.plus(d)
            } else {
                start.minus(d)
            }
            .map_err(|e| e.to_string())?;
            same(
                format!("{} {}", result.to_iso(), result.to_millis()),
                &format!("{} {}", f[4], f[5]),
            )
        }
        "ivdur" => {
            let i = Interval::from_date_times(&at(f[1], f[3]), &at(f[2], f[3])).unwrap();
            let d = i.to_duration(unit_set(f[4])).map_err(|e| e.to_string())?;
            same_values(&d, f[5])
        }
        "ivcount" => {
            let i = Interval::from_date_times(&at(f[1], f[3]), &at(f[2], f[3])).unwrap();
            let unit = Unit::ALL[f[4].parse::<usize>().unwrap()];
            same(i.count(unit).map_err(|e| e.to_string())?.to_string(), f[5])
        }
        "hassame" => {
            let i = Interval::from_date_times(&at(f[1], f[3]), &at(f[2], f[4])).unwrap();
            let unit = Unit::ALL[f[5].parse::<usize>().unwrap()];
            same(i.has_same(unit).to_string(), f[6])
        }
        "iso" => {
            let bits: Vec<char> = f[3].chars().collect();
            let o = IsoOptions::new()
                .format(if bits[0] == 'b' {
                    IsoFormat::Basic
                } else {
                    IsoFormat::Extended
                })
                .suppress_seconds(bits[1] == '1')
                .suppress_milliseconds(bits[2] == '1')
                .include_offset(bits[3] == '1')
                .extended_zone(bits[4] == '1');
            let dt = at(f[1], f[2]);
            let later = at(f[6], f[7]);
            let i = Interval::from_date_times(&dt, &later).unwrap();
            let got = [
                dt.to_iso_with(&o).unwrap(),
                dt.to_iso_time_with(&o).unwrap(),
                i.to_iso_with(&o).unwrap(),
                i.to_iso_time_with(&o).unwrap(),
            ];
            same(got.join(" | "), &[f[4], f[5], f[8], f[9]].join(" | "))
        }
        "iviso" => {
            let mut o = DateTimeOptions::new();
            if f[2] != "-" {
                o = o.zone(f[2]);
            }
            let o = o.set_zone(f[3] == "1");
            let got = match Interval::from_iso_with(&json(f[1]), &o) {
                Ok(i) => i.to_iso(),
                Err(e) => format!("INVALID({})", e.reason()),
            };
            same(got, f[4])
        }
        "reconf" => {
            let mut o = zoned("utc").locale(f[2]);
            if let Some(ws) = week_settings(f[3]) {
                o = o.week_settings(ws);
            }
            let dt = DateTime::from_millis_with(f[1].parse().unwrap(), &o).unwrap();
            let given = week_settings(f[4]).unwrap();
            let dt = dt
                .reconfigure(&LocaleOptions::new().week_settings(given))
                .unwrap();
            let start = dt
                .start_of_with(
                    Unit::Week,
                    StartOfOptions {
                        use_locale_weeks: true,
                    },
                )
                .unwrap();
            let got = [
                start.to_iso_date(),
                dt.local_week_number().to_string(),
                dt.local_weekday().to_string(),
                dt.local_week_year().to_string(),
                dt.is_weekend().to_string(),
            ];
            same(got.join(" "), &f[5..10].join(" "))
        }
        "ff" => {
            let o = zoned("utc").locale(f[3]);
            same(
                show_dt(DateTime::from_format_with(&json(f[1]), &json(f[2]), &o)),
                f[4],
            )
        }
        "rfc" => {
            let got = match DateTime::from_rfc2822_with(&json(f[1]), &zoned("utc")) {
                Ok(dt) => dt.to_iso(),
                Err(_) => "INVALID".to_string(),
            };
            same(got, f[2])
        }
        "zone" => {
            let zone = IanaZone::create(f[1]).map_err(|e| e.to_string())?;
            let base = DateTime::utc(2020, 1, 15, 12, 0, 0, 0).unwrap();
            let dt = base.set_zone(f[1]).map_err(|e| e.to_string())?;
            let keep = DateTimeOptions::new().set_zone(true);
            let got = [
                zone.name(),
                "true".to_string(),
                dt.zone_name(),
                dt.to_iso_with(&IsoOptions::new().extended_zone(true))
                    .unwrap(),
                dt.to_format("z"),
                DateTime::from_iso_with(&format!("2020-01-15T12:00[{}]", f[1]), &keep)
                    .map_err(|e| e.to_string())?
                    .zone_name(),
                DateTime::from_format_with(&format!("2020 {}", f[1]), "yyyy z", &keep)
                    .map_err(|e| e.to_string())?
                    .zone_name(),
            ];
            same(got.join(" "), &f[2..9].join(" "))
        }
        "zoneeq" => {
            let a = IanaZone::create(f[1]).map_err(|e| e.to_string())?;
            let b = IanaZone::create(f[2]).map_err(|e| e.to_string())?;
            let base = DateTime::utc(2020, 1, 15, 12, 0, 0, 0).unwrap();
            let da = base.set_zone(f[1]).map_err(|e| e.to_string())?;
            let db = base.set_zone(f[2]).map_err(|e| e.to_string())?;
            same(
                format!("{} {}", a.equals(&b), da.equals(&db)),
                &f[3..5].join(" "),
            )
        }
        other => panic!("unknown operation {other:?}"),
    }
}

/// Operations that need IANA zone data, and those that need the optional
/// locales.
fn needs(f: &[&str]) -> (bool, bool) {
    let named = |zone: &str| zone.contains('/');
    match f[0] {
        "diff" => (named(f[2]) || named(f[4]), false),
        "plus" | "minus" => (named(f[2]), false),
        "ivdur" | "ivcount" => (named(f[3]), false),
        "hassame" => (named(f[3]) || named(f[4]), false),
        "iso" => (named(f[2]) || named(f[7]), false),
        // The default zone (New York) reads the zone-less halves.
        "iviso" | "zone" | "zoneeq" => (true, false),
        "reconf" => (false, !f[2].starts_with("en")),
        "ff" => (false, !f[3].starts_with("en")),
        _ => (false, false),
    }
}

#[test]
fn published_release_vectors() {
    let have_tz = common::zones_available();
    let have_locales = xtime::Locale::is_available("fr");
    let have_backward = common::backward_names_available();
    let _ctx = release_ctx();
    assert_eq!(Settings::luxon_reference(), LuxonReference::Release372);

    let mut ran: BTreeMap<&str, usize> = BTreeMap::new();
    let mut skipped = 0usize;
    let mut failures: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for line in VECTORS.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let (tz, locales) = needs(&f);
        // `[Japan]` is an old spelling of the database, which a system may
        // not install.
        let backward = f[0] == "iviso" && f[1].contains("[Japan]") && !have_backward;
        if (tz && !have_tz) || (locales && !have_locales) || backward {
            skipped += 1;
            continue;
        }
        *ran.entry(f[0]).or_default() += 1;
        if let Err(got) = replay(&f) {
            failures
                .entry(f[0])
                .or_default()
                .push(format!("{line}\n      got  {got}"));
        }
    }
    let total: usize = ran.values().sum();
    println!(
        "RELEASE372 lines={total} skipped={skipped} {}",
        ran.iter()
            .map(|(op, n)| format!("{op}={n}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    if !failures.is_empty() {
        let mut report = String::new();
        for (op, list) in &failures {
            report.push_str(&format!("{op}: {} of {} differ\n", list.len(), ran[op]));
            for item in list.iter().take(6) {
                report.push_str(&format!("    {item}\n"));
            }
        }
        panic!("the published release is not reproduced:\n{report}");
    }
    // Every behaviour has lines that ran (in a build with zone data).
    if have_tz && have_locales && have_backward {
        for op in [
            "shift",
            "normalize",
            "rescale",
            "shiftall",
            "as",
            "dfmt",
            "diff",
            "plus",
            "minus",
            "ivdur",
            "ivcount",
            "hassame",
            "iso",
            "iviso",
            "reconf",
            "ff",
            "rfc",
            "zone",
            "zoneeq",
        ] {
            assert!(ran.get(op).copied().unwrap_or(0) > 0, "no {op} line ran");
        }
        // The number docs/parity.md and README.md quote.
        assert_eq!(total, 29_069);
    }
}

/// The vectors are about the differences: replayed under the default
/// reference (Luxon master), every operation has lines that give another
/// answer. This guards against a suite that would pass without the
/// setting.
#[test]
fn the_vectors_tell_the_two_references_apart() {
    if !common::zones_available()
        || !xtime::Locale::is_available("fr")
        || !common::backward_names_available()
    {
        println!("skipped: needs zone data with the old names and the optional locales");
        return;
    }
    let _guard = common::zoned_ctx();
    assert_eq!(Settings::luxon_reference(), LuxonReference::Master);
    let mut differing: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for line in VECTORS.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let entry = differing.entry(f[0]).or_default();
        entry.1 += 1;
        if replay(&f).is_err() {
            entry.0 += 1;
        }
    }
    println!(
        "RELEASE372 lines on which master differs: {}",
        differing
            .iter()
            .map(|(op, (differ, all))| format!("{op}={differ}/{all}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    for (op, (differ, _)) in &differing {
        // Counting whole units gives the same on both, and so does
        // adding: the two builds differ in the last bits of the
        // millisecond sum, which the result drops.
        if !matches!(*op, "ivcount" | "plus" | "minus") {
            assert!(*differ > 0, "no {op} line tells the references apart");
        }
    }
}

/// The same input under the default reference gives master's answers: the
/// setting is what makes the difference, and it is scoped.
#[test]
fn the_default_reference_is_master() {
    let _guard = common::zoned_ctx();
    assert_eq!(Settings::luxon_reference(), LuxonReference::Master);
    let d = Duration::from_object(DurationObject::new().days(396)).unwrap();
    let units = Unit::Year | Unit::Month | Unit::Hour;
    assert_eq!(d.shift_to(units).hours(), 24.0);
    {
        let _release =
            Settings::scoped(SettingsOverride::new().luxon_reference(LuxonReference::Release372));
        assert_eq!(d.shift_to(units).hours(), 144.0);
        // A scope inside can go back.
        let _master =
            Settings::scoped(SettingsOverride::new().luxon_reference(LuxonReference::Master));
        assert_eq!(d.shift_to(units).hours(), 24.0);
    }
    assert_eq!(d.shift_to(units).hours(), 24.0);
    // `builtin()` pins the default.
    let _release =
        Settings::scoped(SettingsOverride::new().luxon_reference(LuxonReference::Release372));
    let _builtin = Settings::scoped(SettingsOverride::builtin());
    assert_eq!(Settings::luxon_reference(), LuxonReference::Master);
}

/// What `Release372` leaves alone: where the release throws, prints text
/// nothing reads back or lacks the API, and the security defaults.
#[test]
fn what_the_release_reference_does_not_change() {
    let _ctx = release_ctx();
    let o = DurationObject::new;
    let dur = |object: DurationObject| Duration::from_object(object).unwrap();
    // D12: no exponent notation in ISO durations (the release: `P1e-7Y`).
    assert_eq!(dur(o().years(1e-7)).to_iso(), "P0.0000001Y");
    // D14: quarters in `to_human` (the release throws a RangeError).
    assert_eq!(dur(o().quarters(1)).to_human(), "3 months");
    // D4: the HTTP explanation names the input (the release prints
    // `[object Object]`).
    let e = DateTime::from_http("garbage").unwrap_err();
    assert_eq!(
        e.explanation().as_deref(),
        Some("the input \"garbage\" can't be parsed as HTTP")
    );
    // D18: `normalize_zone` stays (the release has no such function) and
    // still answers with the canonical name.
    if common::zones_available() {
        assert_eq!(
            IanaZone::normalize_zone("america/new_york").as_deref(),
            Some("America/New_York")
        );
        // D1: `was_hole` stays.
        assert!(
            DateTime::local(2017, 3, 12, 2, 30, 0, 0)
                .unwrap()
                .was_hole()
        );
    }
    // S-4: a second `/` is an error (the release ignores what follows).
    let utc = DateTimeOptions::new().zone("utc");
    assert!(Interval::from_iso_with("2020-01-01/2020-01-02/2020-01-03", &utc).is_err());
    // S-5: offset minutes above 59 (the release reads +05:99 as +06:39).
    assert!(DateTime::from_iso_with("2020-01-01T00:00+05:99", &utc).is_err());
    // S-6: weekday 0 in a week date (the release ignores it).
    assert!(DateTime::from_iso_with("2020-W01-0", &utc).is_err());
}
