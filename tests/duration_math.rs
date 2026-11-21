// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Duration values, arithmetic and unit conversion (R§4.1 to R§4.6, R§7.7).
//!
//! Every expected value in the tables at the end of this file is the output
//! of Luxon master f427515 for the same input, with the units given in
//! canonical order (years first), and results are compared bit for bit
//! (including the sign of zero). Luxon sums in the caller's key order, so
//! for another order the last digit can differ (`{days: -68, weeks: -68}`
//! as years is `-1.4939936775553215` there and `…213` here).
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

#[macro_use]
mod common;

use common::{Rng, assert_err_kind, iters};
use xtime::{
    ConversionAccuracy, ConversionMatrix, Duration, DurationObject, DurationOptions, ErrorKind,
    IntoDuration, NumberingSystem, Unit, UnitSet,
};

type Pairs = &'static [(&'static str, f64)];
/// Input, target units, Luxon's result.
type ShiftCase = (Pairs, &'static [&'static str], Pairs);
/// Input, Luxon's result.
type UnaryCase = (Pairs, Pairs);
/// Input, unit, casual result, longterm result.
type AsCase = (Pairs, &'static str, f64, f64);
/// Input, casual result, longterm result.
type MillisCase = (Pairs, f64, f64);

fn object(pairs: &[(&str, f64)]) -> DurationObject {
    DurationObject::from_pairs(pairs).unwrap()
}

fn dur(pairs: &[(&str, f64)]) -> Duration {
    Duration::from_object(object(pairs)).unwrap()
}

fn longterm(pairs: &[(&str, f64)]) -> Duration {
    let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    Duration::from_object_with(object(pairs), &o).unwrap()
}

fn unit_set(names: &[&str]) -> UnitSet {
    names
        .iter()
        .map(|n| n.parse::<Unit>().unwrap())
        .fold(UnitSet::EMPTY, UnitSet::with)
}

/// The set units with the bit patterns of their values.
fn bits(d: &Duration) -> Vec<(String, u64)> {
    let obj = d.to_object();
    Unit::ALL
        .into_iter()
        .filter_map(|u| obj.get(u).map(|v| (u.to_string(), v.to_bits())))
        .collect()
}

#[track_caller]
fn assert_values(actual: &Duration, expected: &[(&str, f64)], context: &str) {
    let want: Vec<(String, u64)> = expected
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_bits()))
        .collect();
    assert_eq!(
        bits(actual),
        want,
        "{context}: got {actual:?}, want {expected:?}"
    );
}

// ---------------------------------------------------------------- shift_to

#[test]
fn shift_to_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, units, expected) in SHIFT {
        let got = dur(input).shift_to(unit_set(units));
        assert_values(&got, expected, &format!("{input:?} -> {units:?}"));
    }
}

#[test]
fn shift_to_longterm_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, units, expected) in SHIFT_LONGTERM {
        let got = longterm(input).shift_to(unit_set(units));
        assert_values(&got, expected, &format!("longterm {input:?} -> {units:?}"));
    }
}

#[test]
fn shift_to_random_cases_match_luxon_bit_for_bit() {
    let _guard = common::zoned_ctx_utc();
    for (input, units, expected) in SHIFT_RANDOM {
        let got = dur(input).shift_to(unit_set(units));
        assert_values(&got, expected, &format!("{input:?} -> {units:?}"));
    }
    for (input, units, expected) in SHIFT_RANDOM_LONGTERM {
        let got = longterm(input).shift_to(unit_set(units));
        assert_values(&got, expected, &format!("longterm {input:?} -> {units:?}"));
    }
}

#[test]
fn shift_to_verified_list_of_the_research_report() {
    let _guard = common::zoned_ctx_utc();
    // R§4.4 "Verified", written out so that a reader sees the behaviour.
    let d = dur(&[("hours", 1.0), ("seconds", 30.0)]).shift_to(Unit::Minute | Unit::Millisecond);
    assert_eq!(
        d.to_object(),
        DurationObject::new().minutes(60).milliseconds(30000)
    );
    let d = dur(&[("days", 396.0)]).shift_to(Unit::Year | Unit::Month | Unit::Hour);
    assert_eq!(
        d.to_object(),
        DurationObject::new().years(1).months(1).hours(24)
    );
    let d = dur(&[("years", 1.0), ("days", -1.0)]).shift_to(Unit::Month | Unit::Day);
    assert_eq!(d.to_object(), DurationObject::new().months(11).days(29));
    let d = dur(&[("hours", 3.0), ("minutes", -122.0)]).shift_to(Unit::Hour | Unit::Minute);
    assert_eq!(d.to_object(), DurationObject::new().hours(0).minutes(58));
    let d = dur(&[("milliseconds", 1.0)]).shift_to(Unit::Year);
    assert_eq!(d.years(), 3.1709791983764586e-11);
    let d = dur(&[("minutes", 61.0)]).shift_to(Unit::Hour);
    assert_eq!(d.hours(), 1.0166666666666666);
    // snapFloatingPoint: 0.3 * 60 is 17.999999999999996 before the snap.
    let d = dur(&[("minutes", 0.3)]).shift_to(Unit::Second);
    assert_eq!(d.seconds(), 18.0);
    // Leftovers are not snapped.
    let d = dur(&[("days", 1.1)]).shift_to(Unit::Day | Unit::Hour);
    assert_eq!((d.days(), d.hours()), (1.0, 2.400000000000002));
}

#[test]
fn shift_to_only_has_the_target_units() {
    let _guard = common::zoned_ctx_utc();
    let d = dur(&[("years", 1.0), ("hours", 5.0)]);
    let s = d.shift_to(Unit::Day | Unit::Minute);
    for unit in Unit::ALL {
        assert_eq!(
            s.has(unit),
            unit == Unit::Day || unit == Unit::Minute,
            "{unit}"
        );
    }
    // An empty set means "the current units" (Luxon shiftTo() without
    // arguments).
    let n = dur(&[("hours", 2.0), ("minutes", 90.0)]).shift_to(UnitSet::EMPTY);
    assert_eq!(n.to_object(), DurationObject::new().hours(3).minutes(30));
    let empty = dur(&[]).shift_to(UnitSet::EMPTY);
    assert_eq!(empty.to_object(), DurationObject::new());
    // A single unit converts to a set.
    assert_eq!(Duration::from_minutes(90).shift_to(Unit::Hour).hours(), 1.5);
    // Shifting keeps locale, numbering system and conversion table.
    let o = DurationOptions::new()
        .locale("en-GB")
        .numbering_system(NumberingSystem::Beng)
        .conversion_accuracy(ConversionAccuracy::Longterm);
    let d = Duration::from_object_with(DurationObject::new().years(1), &o).unwrap();
    let s = d.shift_to(Unit::Day);
    assert_eq!(s.locale(), "en-GB");
    assert_eq!(s.numbering_system(), Some(NumberingSystem::Beng));
    assert_eq!(s.conversion_accuracy(), ConversionAccuracy::Longterm);
    assert_eq!(s.days(), 365.2425);
}

#[test]
fn mixed_sign_fraction_survives_quirk_10() {
    let _guard = common::zoned_ctx_utc();
    // R§4.5: pass 2 borrows trunc((-0.5 - 59) / 60) = 0, so nothing moves.
    let d = dur(&[("minutes", 1.0), ("seconds", -0.5)]).normalize();
    assert_eq!(
        d.to_object(),
        DurationObject::new().minutes(1).seconds(-0.5)
    );
}

// ---------------------------------------------------------------- as_unit

#[test]
fn as_unit_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, unit, casual, long) in AS {
        let unit: Unit = unit.parse().unwrap();
        let got = dur(input).as_unit(unit);
        assert_eq!(
            got.to_bits(),
            casual.to_bits(),
            "{input:?} as {unit}: {got}"
        );
        let got = longterm(input).as_unit(unit);
        assert_eq!(
            got.to_bits(),
            long.to_bits(),
            "longterm {input:?} as {unit}: {got}"
        );
    }
}

#[test]
fn casual_matrix_is_inconsistent_like_luxon() {
    let _guard = common::zoned_ctx_utc();
    // R§7.7 row 2 (Luxon's own documentation example).
    let v = Duration::from_years(1)
        .shift_to(Unit::Month)
        .shift_to(Unit::Day)
        .as_unit(Unit::Year);
    assert_eq!(v, 0.9863013698630136);
    // R§7.7 row 1: 50 000 casual years are about 33 real years short.
    let years = Duration::from_years(50_000);
    let real_year_ms = 365.2425 * 86_400_000.0;
    let short_by = (50_000.0 * real_year_ms - years.to_millis()) / real_year_ms;
    assert!((short_by - 33.2).abs() < 0.1, "{short_by}");
}

// ---------------------------------------------------------------- normalize, shift_to_all, rescale

#[test]
fn normalize_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, expected) in NORMALIZE {
        let got = dur(input).normalize();
        assert_values(&got, expected, &format!("normalize {input:?}"));
    }
}

#[test]
fn shift_to_all_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, expected) in SHIFT_TO_ALL {
        let got = dur(input).shift_to_all();
        assert_values(&got, expected, &format!("shift_to_all {input:?}"));
        assert!(!got.has(Unit::Quarter));
    }
}

#[test]
fn rescale_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, expected) in RESCALE {
        let got = dur(input).rescale();
        assert_values(&got, expected, &format!("rescale {input:?}"));
    }
}

#[test]
fn remove_zeros_drops_both_zeros() {
    let _guard = common::zoned_ctx_utc();
    let d = dur(&[("years", 2.0), ("days", 0.0), ("hours", -0.0)]).remove_zeros();
    assert_eq!(d.to_object(), DurationObject::new().years(2));
    assert!(!d.has(Unit::Day) && !d.has(Unit::Hour));
    assert_eq!(dur(&[]).remove_zeros().to_object(), DurationObject::new());
    let all_zero = dur(&[("hours", 0.0), ("minutes", 0.0)]).remove_zeros();
    assert_eq!(all_zero.to_object(), DurationObject::new());
}

// ---------------------------------------------------------------- to_millis

#[test]
fn to_millis_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    for (input, casual, long) in TO_MILLIS {
        let got = dur(input).to_millis();
        assert_eq!(got.to_bits(), casual.to_bits(), "{input:?}: {got}");
        let got = longterm(input).to_millis();
        assert_eq!(got.to_bits(), long.to_bits(), "longterm {input:?}: {got}");
    }
}

// ---------------------------------------------------------------- construction

#[test]
fn empty_duration() {
    let _guard = common::zoned_ctx_utc();
    let d = Duration::from_object(DurationObject::new()).unwrap();
    assert_eq!(d.to_millis(), 0.0);
    assert_eq!(d.to_iso(), "PT0S");
    assert_eq!(d.to_human(), "");
    assert_eq!(d.to_object(), DurationObject::new());
    assert_eq!(d.normalize().to_object(), DurationObject::new());
    assert_eq!(d.rescale().to_object(), DurationObject::new());
    assert_eq!(d.negate().to_object(), DurationObject::new());
    assert_eq!(d.as_unit(Unit::Hour), 0.0);
    assert_eq!(format!("{d:?}"), "Duration { values: {} }");
    for unit in Unit::ALL {
        assert_eq!(d.get(unit), 0.0);
        assert!(!d.has(unit));
    }
}

#[test]
fn non_finite_values_are_rejected_everywhere() {
    let _guard = common::zoned_ctx_utc();
    let d = Duration::from_hours(1);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        // R§2.3: Luxon throws InvalidArgumentError("Invalid unit value X").
        let e = assert_err_kind(
            Duration::from_object(DurationObject::new().hours(bad)),
            ErrorKind::InvalidArgument,
        );
        assert!(e.reason().starts_with("Invalid unit value "), "{e}");
        assert_err_kind(
            d.set(DurationObject::new().minutes(bad)),
            ErrorKind::InvalidArgument,
        );
        assert_err_kind(
            d.plus(DurationObject::new().minutes(bad)),
            ErrorKind::InvalidArgument,
        );
        assert_err_kind(
            d.minus(DurationObject::new().minutes(bad)),
            ErrorKind::InvalidArgument,
        );
        assert_err_kind(d.map_units(|_, _| bad), ErrorKind::InvalidArgument);
        assert_err_kind(
            DurationObject::new().days(bad).into_duration(),
            ErrorKind::InvalidArgument,
        );
    }
    let e = Duration::from_object(DurationObject::new().hours(f64::NAN)).unwrap_err();
    assert_eq!(e.reason(), "Invalid unit value NaN");
    let e = Duration::from_object(DurationObject::new().hours(f64::NEG_INFINITY)).unwrap_err();
    assert_eq!(e.reason(), "Invalid unit value -Infinity");
    // A sum that overflows is rejected too.
    let huge = dur(&[("years", f64::MAX)]);
    assert_err_kind(huge.plus(&huge), ErrorKind::InvalidArgument);
    assert_err_kind(huge.minus(huge.negate()), ErrorKind::InvalidArgument);
    assert_err_kind(huge.map_units(|v, _| v * 2.0), ErrorKind::InvalidArgument);
}

#[test]
fn huge_and_tiny_values_stay_finite() {
    let _guard = common::zoned_ctx_utc();
    for value in [
        f64::MAX,
        f64::MIN,
        1e300,
        -1e300,
        9.007199254740993e15,
        f64::MIN_POSITIVE,
        5e-324,
        -5e-324,
    ] {
        for unit in Unit::ALL {
            let d = dur(&[(unit.plural(), value)]);
            let results = [
                d.normalize(),
                d.rescale(),
                d.shift_to_all(),
                d.shift_to(Unit::Year | Unit::Millisecond),
                d.shift_to(Unit::Millisecond),
                d.shift_to(Unit::Year),
                d.negate(),
                d.remove_zeros(),
            ];
            for r in &results {
                for u in Unit::ALL {
                    assert!(r.get(u).is_finite(), "{value} {unit}: {r:?}");
                }
            }
            for u in Unit::ALL {
                assert!(d.as_unit(u).is_finite(), "{value} {unit} as {u}");
            }
            // Text output never fails and never prints an exponent.
            let iso = d.to_iso();
            assert!(iso.starts_with('P') && !iso.contains('e'), "{iso}");
            let _ = d.to_human();
            let _ = d.to_format("y M w d h m s S");
            let _ = d.to_iso_time();
            let _ = d.to_millis();
        }
    }
}

// ---------------------------------------------------------------- arithmetic

#[test]
fn plus_and_minus() {
    let _guard = common::zoned_ctx_utc();
    // R§4.6
    let d = Duration::from_hours(1).plus(1000).unwrap();
    assert_values(&d, &[("hours", 1.0), ("milliseconds", 1000.0)], "plus ms");
    let d = dur(&[("hours", 1.0), ("minutes", 5.0)])
        .minus(DurationObject::new().hours(2))
        .unwrap();
    assert_values(&d, &[("hours", -1.0), ("minutes", 5.0)], "minus");
    // R§7.7 row 10
    let d = dur(&[("hours", 0.1)])
        .plus(DurationObject::new().hours(0.2))
        .unwrap();
    assert_eq!(d.hours(), 0.30000000000000004);
    // The union of the units, in canonical order; a cancelled unit stays.
    let d = dur(&[("years", 1.0), ("seconds", 2.0)])
        .plus(dur(&[("months", 3.0), ("seconds", -2.0)]))
        .unwrap();
    assert_values(
        &d,
        &[("years", 1.0), ("months", 3.0), ("seconds", 0.0)],
        "union",
    );
    let other = dur(&[("days", 3.0), ("hours", 2.0)]);
    let d = dur(&[("days", 1.0)]).minus(&other).unwrap();
    assert_values(&d, &[("days", -2.0), ("hours", -2.0)], "minus duration");
    // std::time::Duration and operators.
    let d = Duration::from_seconds(1)
        .plus(std::time::Duration::from_millis(2500))
        .unwrap();
    assert_values(&d, &[("seconds", 3.0), ("milliseconds", 500.0)], "std");
    let sum = (Duration::from_hours(1) + Duration::from_minutes(30)).unwrap();
    assert_values(&sum, &[("hours", 1.0), ("minutes", 30.0)], "Add");
    let diff = (Duration::from_hours(1) - Duration::from_hours(3)).unwrap();
    assert_values(&diff, &[("hours", -2.0)], "Sub");
    let neg = -Duration::from_hours(1);
    assert_values(&neg, &[("hours", -1.0)], "Neg");
    // Subtracting from nothing never gives a negative zero.
    let d = dur(&[]).minus(dur(&[("hours", 0.0)])).unwrap();
    assert_values(&d, &[("hours", 0.0)], "0 - 0");
}

#[test]
fn plus_keeps_the_configuration_of_the_receiver() {
    let _guard = common::zoned_ctx_utc();
    let o = DurationOptions::new()
        .locale("en-GB")
        .conversion_accuracy(ConversionAccuracy::Longterm);
    let a = Duration::from_object_with(DurationObject::new().years(1), &o).unwrap();
    let b = Duration::from_years(1);
    let sum = a.plus(&b).unwrap();
    assert_eq!(sum.locale(), "en-GB");
    assert_eq!(sum.as_unit(Unit::Day), 730.485);
    let sum = b.plus(&a).unwrap();
    assert_eq!(sum.locale(), "en-US");
    assert_eq!(sum.as_unit(Unit::Day), 730.0);
}

#[test]
fn negate_never_makes_negative_zero() {
    let _guard = common::zoned_ctx_utc();
    // R§7.7 row 8
    let d = dur(&[("hours", 0.0), ("minutes", 5.0), ("seconds", -3.5)]).negate();
    assert_values(
        &d,
        &[("hours", 0.0), ("minutes", -5.0), ("seconds", 3.5)],
        "negate",
    );
    let d = dur(&[("hours", -0.0)]).negate();
    assert_values(&d, &[("hours", 0.0)], "negate -0");
    // A stored negative zero reads as zero.
    let d = dur(&[("hours", -0.5)]).shift_to(Unit::Hour | Unit::Minute);
    assert!(d.hours().is_sign_positive());
    assert_eq!(d.hours(), 0.0);
    assert_eq!(d.minutes(), -30.0);
    assert_eq!(
        format!("{d:?}"),
        "Duration { values: {\"hours\":0,\"minutes\":-30} }"
    );
}

#[test]
fn map_units_and_set() {
    let _guard = common::zoned_ctx_utc();
    // R§7.7 row 9
    let d = dur(&[("hours", 1.0), ("minutes", 30.0)]);
    assert_values(
        &d.map_units(|v, _| v * 2.0).unwrap(),
        &[("hours", 2.0), ("minutes", 60.0)],
        "double",
    );
    let mut seen = Vec::new();
    let mapped = d
        .map_units(|v, u| {
            seen.push(u);
            if u == Unit::Hour { v * 2.0 } else { v }
        })
        .unwrap();
    assert_values(&mapped, &[("hours", 2.0), ("minutes", 30.0)], "hours only");
    assert_eq!(seen, vec![Unit::Hour, Unit::Minute]);
    // R§4.6 set: merge.
    let s = d.set(DurationObject::new().minutes(5).seconds(2)).unwrap();
    assert_values(
        &s,
        &[("hours", 1.0), ("minutes", 5.0), ("seconds", 2.0)],
        "set",
    );
    assert_values(
        &d.set(DurationObject::new()).unwrap(),
        &[("hours", 1.0), ("minutes", 30.0)],
        "set nothing",
    );
    // get by unit and by name.
    assert_eq!(d.get(Unit::Minute), 30.0);
    assert_eq!(d.get("HOUR".parse().unwrap()), 1.0);
    assert_eq!(
        "fortnights".parse::<Unit>().unwrap_err().kind(),
        ErrorKind::InvalidUnit
    );
}

// ---------------------------------------------------------------- equality, configuration

#[test]
fn equals_is_luxons_check() {
    let _guard = common::zoned_ctx_utc();
    let a = dur(&[("hours", 1.0)]);
    // R§7.7 row 11
    assert!(a.equals(&dur(&[("hours", 1.0), ("minutes", 0.0)])));
    assert!(!a.equals(&dur(&[("minutes", 60.0)])));
    let fr = Duration::from_object_with(
        object(&[("hours", 1.0)]),
        &DurationOptions::new().locale("fr"),
    )
    .unwrap();
    assert!(!a.equals(&fr));
    let arab = Duration::from_object_with(
        object(&[("hours", 1.0)]),
        &DurationOptions::new().numbering_system(NumberingSystem::Arab),
    )
    .unwrap();
    assert!(!a.equals(&arab));
    // Quirk 22: the conversion accuracy is not compared.
    assert!(a.equals(&longterm(&[("hours", 1.0)])));
    // PartialEq compares the values only.
    assert_eq!(a, fr);
    assert_eq!(a, arab);
    assert_ne!(a, dur(&[("minutes", 60.0)]));
    assert_eq!(dur(&[("hours", 0.0)]), dur(&[("minutes", -0.0)]));
    assert!(dur(&[("hours", 0.0)]).equals(&dur(&[])));
}

#[test]
fn reconfigure_switches_the_matrix_quirk_6_fixed() {
    let _guard = common::zoned_ctx_utc();
    let year = Duration::from_years(1);
    assert_eq!(year.as_unit(Unit::Day), 365.0);
    // R§7.7 row 3: Luxon answers 365 here; xtime switches the table.
    let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    let long = year.reconfigure(&o);
    assert_eq!(long.conversion_accuracy(), ConversionAccuracy::Longterm);
    assert_eq!(long.matrix(), &ConversionMatrix::LONGTERM);
    assert_eq!(long.as_unit(Unit::Day), 365.2425);
    // R§7.7 row 4
    assert_eq!(longterm(&[("years", 1.0)]).as_unit(Unit::Day), 365.2425);
    assert_eq!(longterm(&[("years", 1.0)]).as_unit(Unit::Week), 52.1775);
    // And back.
    let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Casual);
    assert_eq!(long.reconfigure(&o).as_unit(Unit::Day), 365.0);
    // Options that are not set keep everything.
    let same = long.reconfigure(&DurationOptions::new());
    assert_eq!(same.matrix(), &ConversionMatrix::LONGTERM);
    assert!(same.equals(&long));
    // Locale and numbering system.
    let o = DurationOptions::new()
        .locale("en-GB")
        .numbering_system(NumberingSystem::Thai);
    let r = long.reconfigure(&o);
    assert_eq!(r.locale(), "en-GB");
    assert_eq!(r.numbering_system(), Some(NumberingSystem::Thai));
    assert_eq!(r.as_unit(Unit::Day), 365.2425);
    assert_eq!(r.years(), 1.0);
    // Only the numbering system: the locale stays.
    let r2 = r.reconfigure(&DurationOptions::new().numbering_system(NumberingSystem::Latn));
    assert_eq!(r2.locale(), "en-GB");
    assert_eq!(r2.numbering_system(), Some(NumberingSystem::Latn));
}

#[test]
fn custom_matrix() {
    let _guard = common::zoned_ctx_utc();
    // R§4.2: a 10-hour day.
    let m = ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Day, Unit::Hour, 10.0)])
        .unwrap();
    let o = DurationOptions::new().matrix(m.clone());
    let d = Duration::from_object_with(DurationObject::new().days(1), &o).unwrap();
    assert_eq!(d.as_unit(Unit::Hour), 10.0);
    assert_eq!(d.as_unit(Unit::Minute), 600.0);
    assert_eq!(d.to_millis(), 36_000_000.0);
    assert_eq!(d.matrix(), &m);
    let s = Duration::from_object_with(DurationObject::new().hours(25), &o)
        .unwrap()
        .shift_to(Unit::Day | Unit::Hour);
    assert_eq!(s.to_object(), DurationObject::new().days(2).hours(5));
    // The matrix travels with derived durations.
    assert_eq!(
        d.plus(DurationObject::new().days(1))
            .unwrap()
            .as_unit(Unit::Hour),
        20.0
    );
    assert_eq!(d.negate().as_unit(Unit::Hour), -10.0);
    // reconfigure: kept when no accuracy is named, replaced otherwise.
    let kept = d.reconfigure(&DurationOptions::new().locale("en-GB"));
    assert_eq!(kept.as_unit(Unit::Hour), 10.0);
    let replaced =
        d.reconfigure(&DurationOptions::new().conversion_accuracy(ConversionAccuracy::Casual));
    assert_eq!(replaced.as_unit(Unit::Hour), 24.0);
    let added = Duration::from_days(1).reconfigure(&o);
    assert_eq!(added.as_unit(Unit::Hour), 10.0);
}

#[test]
fn std_duration_conversions() {
    let _guard = common::zoned_ctx_utc();
    let d = Duration::from(std::time::Duration::new(90, 250_000_000));
    assert_values(
        &d,
        &[("seconds", 90.0), ("milliseconds", 250.0)],
        "from std",
    );
    let back = std::time::Duration::try_from(&d).unwrap();
    assert_eq!(back, std::time::Duration::from_millis(90_250));
    let e = std::time::Duration::try_from(&Duration::from_millis(-1)).unwrap_err();
    assert_eq!(e.kind(), ErrorKind::InvalidArgument);
    assert!(std::time::Duration::try_from(&dur(&[("years", 1e300)])).is_err());
    assert_eq!(
        std::time::Duration::try_from(&dur(&[])).unwrap(),
        std::time::Duration::ZERO
    );
}

// ---------------------------------------------------------------- properties

#[test]
fn shifting_preserves_the_total() {
    let _guard = common::zoned_ctx_utc();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    // Units from weeks down convert consistently in the casual table, so
    // the total in milliseconds must survive any shift between them.
    let small = [
        Unit::Week,
        Unit::Day,
        Unit::Hour,
        Unit::Minute,
        Unit::Second,
        Unit::Millisecond,
    ];
    for i in 0..iters().min(5000) {
        let mut pairs: Vec<(&str, f64)> = Vec::new();
        for unit in small {
            if rng.coin() {
                pairs.push((unit.plural(), rng.range_i64(-100_000, 100_000) as f64));
            }
        }
        let d = dur(&pairs);
        let mut target = UnitSet::EMPTY;
        for unit in small {
            if rng.coin() {
                target = target.with(unit);
            }
        }
        if target.is_empty() {
            target = target.with(*rng.pick(&small));
        }
        let shifted = d.shift_to(target);
        let (a, b) = (d.to_millis(), shifted.to_millis());
        assert!(
            (a - b).abs() <= 1e-6 * a.abs().max(1.0),
            "seed {seed} iteration {i}: {d:?} -> {shifted:?}: {a} != {b}"
        );
        // Every unit agrees with the overall sign, except for a remainder
        // below one unit (quirk 10).
        for unit in small {
            let v = shifted.get(unit);
            assert!(
                v.abs() < 1.0 || (v < 0.0) == (a < 0.0),
                "seed {seed} iteration {i}: {d:?} -> {shifted:?}"
            );
        }
        // Normalizing twice changes nothing more.
        let once = d.normalize();
        assert_eq!(once.normalize(), once, "seed {seed} iteration {i}: {d:?}");
        // rescale is shift_to_all without the zeros.
        assert_eq!(d.rescale(), d.shift_to_all().remove_zeros());
        // a + b - b == a for integers.
        let other = Duration::from_minutes(rng.range_i64(-1000, 1000));
        assert_eq!(d.plus(&other).unwrap().minus(&other).unwrap(), d);
        assert_eq!(d.negate().negate(), d);
    }
}

// ---------------------------------------------------------------- Luxon's outputs

const SHIFT: &[ShiftCase] = &[
    (
        &[("hours", 1.0), ("seconds", 30.0)],
        &["minutes", "milliseconds"],
        &[("minutes", 60.0), ("milliseconds", 30000.0)],
    ),
    (
        &[("days", 396.0)],
        &["years", "months", "hours"],
        &[("years", 1.0), ("months", 1.0), ("hours", 24.0)],
    ),
    (
        &[("years", 1.0), ("days", -1.0)],
        &["months", "days"],
        &[("months", 11.0), ("days", 29.0)],
    ),
    (
        &[("months", 4.0), ("weeks", 2.0), ("days", 6.0)],
        &["weeks", "hours"],
        &[("weeks", 18.0), ("hours", 144.0)],
    ),
    (
        &[("hours", 2.5)],
        &["hours", "minutes"],
        &[("hours", 2.0), ("minutes", 30.0)],
    ),
    (
        &[("minutes", -125.0)],
        &["hours", "minutes"],
        &[("hours", -2.0), ("minutes", -5.0)],
    ),
    (
        &[("hours", 3.0), ("minutes", -122.0)],
        &["hours", "minutes"],
        &[("hours", 0.0), ("minutes", 58.0)],
    ),
    (
        &[("hours", -3.0), ("minutes", 122.0)],
        &["hours", "minutes"],
        &[("hours", 0.0), ("minutes", -58.0)],
    ),
    (
        &[("years", 2.5)],
        &["years", "months"],
        &[("years", 2.0), ("months", 6.0)],
    ),
    (
        &[("milliseconds", 1.0)],
        &["years"],
        &[("years", 3.1709791983764586e-11)],
    ),
    (
        &[("minutes", 61.0)],
        &["hours"],
        &[("hours", 1.0166666666666666)],
    ),
    (&[("minutes", 0.3)], &["seconds"], &[("seconds", 18.0)]),
    (
        &[("days", 1.1)],
        &["days", "hours"],
        &[("days", 1.0), ("hours", 2.400000000000002)],
    ),
    (
        &[("hours", -0.5)],
        &["hours", "minutes"],
        &[("hours", -0.0), ("minutes", -30.0)],
    ),
    (&[("quarters", 1.0)], &["months"], &[("months", 3.0)]),
    (
        &[("quarters", 1.5), ("days", 3.0)],
        &["years", "quarters", "weeks"],
        &[
            ("years", 0.0),
            ("quarters", 1.0),
            ("weeks", 6.928571428571429),
        ],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 2.0),
            ("months", 3.0),
            ("weeks", 4.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
        &["days"],
        &[("days", 670.2549538078705)],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 2.0),
            ("months", 3.0),
            ("weeks", 4.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
        &["milliseconds"],
        &[("milliseconds", 57910028009.0)],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 2.0),
            ("months", 3.0),
            ("weeks", 4.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
        &["years", "days", "seconds"],
        &[("years", 1.0), ("days", 305.0), ("seconds", 22028.009)],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 2.0),
            ("months", 3.0),
            ("weeks", 4.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
        &[
            "years",
            "quarters",
            "months",
            "weeks",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 1.0),
            ("quarters", 3.0),
            ("months", 1.0),
            ("weeks", 0.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
    ),
    (
        &[("seconds", 1000000000000000.0)],
        &["years", "months", "days", "hours", "minutes", "seconds"],
        &[
            ("years", 31709791.0),
            ("months", 11.0),
            ("days", 29.0),
            ("hours", 1.0),
            ("minutes", 46.0),
            ("seconds", 40.0),
        ],
    ),
    (
        &[("milliseconds", 9007199254740991.0)],
        &["years", "days", "milliseconds"],
        &[
            ("years", 285616.0),
            ("days", 151.0),
            ("milliseconds", 32340991.0),
        ],
    ),
    (
        &[("hours", 0.1), ("minutes", 0.2), ("seconds", 0.3)],
        &["milliseconds"],
        &[("milliseconds", 372300.0)],
    ),
    (
        &[("hours", 0.1), ("minutes", 0.2), ("seconds", 0.3)],
        &["hours", "minutes", "seconds", "milliseconds"],
        &[
            ("hours", 0.0),
            ("minutes", 6.0),
            ("seconds", 12.0),
            ("milliseconds", 300.00000000001137),
        ],
    ),
    (
        &[("weeks", 1.7), ("days", -3.3), ("hours", 12.9)],
        &["days", "minutes"],
        &[("days", 9.0), ("minutes", 198.00000000000205)],
    ),
    (
        &[("days", 1.0), ("hours", -25.0)],
        &["days", "hours"],
        &[("days", 0.0), ("hours", -1.0)],
    ),
    (
        &[("days", 1.0), ("hours", -24.0)],
        &["days", "hours"],
        &[("days", 0.0), ("hours", 0.0)],
    ),
    (&[], &["hours"], &[("hours", 0.0)]),
    (&[("hours", 0.0)], &["minutes"], &[("minutes", 0.0)]),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        &["minutes", "seconds"],
        &[("minutes", 1.0), ("seconds", -0.5)],
    ),
    (
        &[("years", -1.5), ("months", 7.0)],
        &["years", "months", "days"],
        &[("years", 0.0), ("months", -11.0), ("days", 0.0)],
    ),
    (
        &[("milliseconds", -1.0)],
        &["hours", "minutes", "seconds", "milliseconds"],
        &[
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", -1.0),
        ],
    ),
    (&[("milliseconds", 5e-324)], &["years"], &[("years", 0.0)]),
    (
        &[("months", 1.5)],
        &["weeks", "days"],
        &[("weeks", 6.0), ("days", 0.0)],
    ),
    (
        &[("seconds", 3661.5)],
        &["hours", "minutes", "seconds"],
        &[("hours", 1.0), ("minutes", 1.0), ("seconds", 1.5)],
    ),
    (
        &[("years", 1000000000000000.0), ("milliseconds", -1.0)],
        &["years", "milliseconds"],
        &[
            ("years", 999999999999999.0),
            ("milliseconds", 31535999999.0),
        ],
    ),
    (
        &[("days", 100000000000000000000.0)],
        &["years", "hours"],
        &[("years", 273972602739726000.0), ("hours", 0.0)],
    ),
    (
        &[("seconds", 1e-10)],
        &["hours", "milliseconds"],
        &[("hours", 0.0), ("milliseconds", 1.0000000000000001e-7)],
    ),
    (
        &[
            ("hours", 23.0),
            ("minutes", 59.0),
            ("seconds", 59.0),
            ("milliseconds", 1000.0),
        ],
        &["days", "hours", "minutes", "seconds", "milliseconds"],
        &[
            ("days", 1.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("weeks", -1.0), ("days", 8.0)],
        &["weeks", "days"],
        &[("weeks", 0.0), ("days", 1.0)],
    ),
    (
        &[("weeks", 1.0), ("days", -8.0)],
        &["weeks", "days"],
        &[("weeks", 0.0), ("days", -1.0)],
    ),
];

const SHIFT_LONGTERM: &[ShiftCase] = &[
    (&[("years", 1.0)], &["days"], &[("days", 365.2425)]),
    (&[("years", 1.0)], &["weeks"], &[("weeks", 52.1775)]),
    (
        &[("years", 1.0)],
        &["months", "days"],
        &[("months", 12.0), ("days", 0.0)],
    ),
    (
        &[("days", 1000.0)],
        &["years", "months", "days"],
        &[
            ("years", 2.0),
            ("months", 8.0),
            ("days", 26.019999999999982),
        ],
    ),
    (
        &[("months", 1.0)],
        &["weeks"],
        &[("weeks", 4.3481250000000005)],
    ),
    (
        &[("quarters", 1.0)],
        &["days", "hours"],
        &[("days", 91.0), ("hours", 7.455000000000041)],
    ),
    (
        &[("years", 1.0)],
        &["milliseconds"],
        &[("milliseconds", 31556952000.0)],
    ),
    (
        &[("months", 1.0)],
        &["hours", "minutes"],
        &[("hours", 730.0), ("minutes", 29.10000000000082)],
    ),
    (&[("days", 365.2425)], &["years"], &[("years", 1.0)]),
    (
        &[("milliseconds", 31556952000.0)],
        &["years", "milliseconds"],
        &[("years", 1.0), ("milliseconds", 0.000003814697265625)],
    ),
    (
        &[("years", 1.5), ("months", -7.0), ("days", 12.25)],
        &["years", "weeks", "hours"],
        &[
            ("years", 0.0),
            ("weeks", 49.0),
            ("hours", 97.33499999999981),
        ],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 2.0),
            ("months", 3.0),
            ("weeks", 4.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
        &[
            "years",
            "quarters",
            "months",
            "weeks",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 1.0),
            ("quarters", 3.0),
            ("months", 0.0),
            ("weeks", 4.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
    ),
];

const SHIFT_RANDOM: &[ShiftCase] = &[
    (
        &[
            ("quarters", 5.1),
            ("months", 25.13810822274536),
            ("milliseconds", 0.0),
        ],
        &["months", "weeks", "days", "minutes", "seconds"],
        &[
            ("months", 40.0),
            ("weeks", 1.0),
            ("days", 5.0),
            ("minutes", 384.0),
            ("seconds", 31.412465565481398),
        ],
    ),
    (
        &[
            ("years", 5224904.0),
            ("quarters", 0.0),
            ("days", 24.75),
            ("hours", 0.08561528660356998),
        ],
        &["quarters", "months", "hours"],
        &[
            ("quarters", 20899616.0),
            ("months", 0.0),
            ("hours", 594.0856152866036),
        ],
    ),
    (
        &[
            ("days", 0.3403965171892196),
            ("minutes", -88.32348939031363),
            ("seconds", 2121425.0),
        ],
        &["years", "months", "weeks", "minutes", "milliseconds"],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 3.0),
            ("minutes", 5518.0),
            ("milliseconds", 55849.7217297554),
        ],
    ),
    (
        &[
            ("years", 0.05373639217577875),
            ("days", 2.0),
            ("hours", 4632489.0),
            ("milliseconds", -0.5059520257636905),
        ],
        &["quarters", "months", "days", "hours", "minutes"],
        &[
            ("quarters", 2121.0),
            ("months", 1.0),
            ("days", 0.0),
            ("hours", 17.0),
            ("minutes", 16.94569549116848),
        ],
    ),
    (
        &[
            ("years", -73.0274406960234),
            ("quarters", -0.5544899569358677),
            ("months", 0.0),
            ("days", 58.64089410752058),
            ("seconds", 0.0),
        ],
        &["weeks", "days", "hours"],
        &[
            ("weeks", -3796.0),
            ("days", -1.0),
            ("hours", -19.34652782790363),
        ],
    ),
    (
        &[("quarters", 66.6)],
        &["years", "weeks", "days", "hours", "milliseconds"],
        &[
            ("years", 16.0),
            ("weeks", 33.0),
            ("days", 5.0),
            ("hours", 14.0),
            ("milliseconds", 1439999.9999553075),
        ],
    ),
    (
        &[
            ("years", -5.0),
            ("months", 6.0),
            ("days", -695426.0),
            ("hours", 8436605.0),
            ("minutes", 4.0),
            ("seconds", -9857955.0),
            ("milliseconds", -18.5),
        ],
        &["years", "months", "weeks", "hours", "minutes", "seconds"],
        &[
            ("years", -947.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("hours", -165.0),
            ("minutes", -15.0),
            ("seconds", -15.0185),
        ],
    ),
    (
        &[("years", 8.0), ("hours", -0.8381906957365572)],
        &["years", "weeks", "days", "minutes", "seconds"],
        &[
            ("years", 7.0),
            ("weeks", 51.0),
            ("days", 6.0),
            ("minutes", 1389.0),
            ("seconds", 42.51349534839392),
        ],
    ),
    (
        &[("months", 18.22681096382439)],
        &["years", "quarters", "weeks", "days", "minutes", "seconds"],
        &[
            ("years", 1.0),
            ("quarters", 2.0),
            ("weeks", 0.0),
            ("days", 6.0),
            ("minutes", 505.0),
            ("seconds", 1.083683967590332),
        ],
    ),
    (
        &[
            ("minutes", 57.0),
            ("seconds", -76.12345253583044),
            ("milliseconds", 0.0),
        ],
        &["years", "quarters", "months", "weeks"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("months", 0.0),
            ("weeks", 0.005528896407844195),
        ],
    ),
    (
        &[("years", -2262776.0), ("quarters", 20.0)],
        &["weeks"],
        &[("weeks", -117664092.0)],
    ),
    (
        &[
            ("quarters", 6.0),
            ("weeks", 65.33863272052258),
            ("days", 31.742795300669968),
            ("minutes", 0.7270407483447343),
        ],
        &["years", "minutes"],
        &[("years", 2.0), ("minutes", 442243.77009658073)],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", -3.5),
            ("months", -5.0),
            ("weeks", 199.0),
            ("days", 10.0),
            ("hours", 0.0),
            ("seconds", 0.0),
        ],
        &["years", "quarters", "minutes", "seconds"],
        &[
            ("years", 2.0),
            ("quarters", 2.0),
            ("minutes", 33840.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[
            ("years", -489.0),
            ("weeks", 0.7417994970455766),
            ("minutes", 46.404934325255454),
        ],
        &["weeks", "days"],
        &[("weeks", -25427.0), ("days", -1.775177871843981)],
    ),
    (
        &[
            ("years", -6.5),
            ("quarters", -0.0),
            ("hours", 7.0),
            ("milliseconds", 513.0),
        ],
        &["years", "days", "milliseconds"],
        &[
            ("years", -6.0),
            ("days", -182.0),
            ("milliseconds", -17999487.0),
        ],
    ),
    (
        &[
            ("quarters", 244.0),
            ("months", 0.4785638500470668),
            ("weeks", 5.0),
        ],
        &["quarters", "minutes", "milliseconds"],
        &[
            ("quarters", 244.0),
            ("minutes", 71073.0),
            ("milliseconds", 57499.32199716568),
        ],
    ),
    (
        &[
            ("years", 9.0),
            ("quarters", -15.9),
            ("hours", 0.0),
            ("minutes", 216.0),
        ],
        &["months", "days", "hours", "seconds", "milliseconds"],
        &[
            ("months", 60.0),
            ("days", 9.0),
            ("hours", 3.0),
            ("seconds", 2159.0),
            ("milliseconds", 999.9999926330929),
        ],
    ),
    (
        &[("milliseconds", 8793605.0)],
        &["years", "weeks"],
        &[("years", 0.0), ("weeks", 0.014539690806878306)],
    ),
    (
        &[("weeks", 1890567.0), ("days", 0.6734830832574517)],
        &["years", "days", "seconds"],
        &[
            ("years", 36357.0),
            ("days", 21.0),
            ("seconds", 58188.93839344382),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", 596.0),
            ("weeks", -0.7856723924633116),
        ],
        &["years", "months", "weeks", "minutes"],
        &[
            ("years", 148.0),
            ("months", 11.0),
            ("weeks", 3.0),
            ("minutes", 2160.4222839698195),
        ],
    ),
    (
        &[
            ("quarters", 50.288096885196865),
            ("days", 0.0),
            ("seconds", -686.0),
            ("milliseconds", 43.0),
        ],
        &["quarters", "days", "minutes"],
        &[
            ("quarters", 50.0),
            ("days", 26.0),
            ("minutes", 300.7832195304712),
        ],
    ),
    (
        &[
            ("quarters", -9299560.0),
            ("days", 55.1),
            ("minutes", -87.3),
            ("milliseconds", 6.0),
        ],
        &[
            "years",
            "quarters",
            "weeks",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", -2324889.0),
            ("quarters", -3.0),
            ("weeks", -5.0),
            ("hours", -23.0),
            ("seconds", -197.0),
            ("milliseconds", -993.9999998769908),
        ],
    ),
    (
        &[("quarters", 0.0), ("weeks", 739.0)],
        &["years", "quarters", "weeks", "hours", "minutes"],
        &[
            ("years", 14.0),
            ("quarters", 0.0),
            ("weeks", 11.0),
            ("hours", 0.0),
            ("minutes", 0.0),
        ],
    ),
    (
        &[
            ("months", -2814573.0),
            ("days", 391711.0),
            ("milliseconds", -45.7),
        ],
        &["months", "days", "hours", "seconds"],
        &[
            ("months", -2801515.0),
            ("days", -29.0),
            ("hours", 0.0),
            ("seconds", -0.045700000000000005),
        ],
    ),
    (
        &[
            ("years", -3.0),
            ("months", 3132758.0),
            ("weeks", -94.57210134714842),
            ("days", -2.0),
            ("milliseconds", -75.05662594921887),
        ],
        &["months", "days", "minutes", "milliseconds"],
        &[
            ("months", 3132698.0),
            ("days", 9.0),
            ("minutes", 1433.0),
            ("milliseconds", 13030.188010586426),
        ],
    ),
    (
        &[
            ("months", 0.0),
            ("minutes", 41.7),
            ("seconds", 40.7),
            ("milliseconds", 11.457474902272224),
        ],
        &["quarters", "minutes", "seconds", "milliseconds"],
        &[
            ("quarters", 0.0),
            ("minutes", 42.0),
            ("seconds", 22.0),
            ("milliseconds", 711.4574749024456),
        ],
    ),
    (
        &[("months", 0.0), ("hours", -25.0), ("milliseconds", -0.0)],
        &["months", "weeks", "days", "milliseconds"],
        &[
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", -1.0),
            ("milliseconds", -3600000.0),
        ],
    ),
    (
        &[
            ("years", -2.0),
            ("quarters", 503.0),
            ("weeks", 12.1),
            ("minutes", -51.26385742332786),
            ("milliseconds", 73.13837357796729),
        ],
        &["months", "hours", "minutes", "milliseconds"],
        &[
            ("months", 1488.0),
            ("hours", 15.0),
            ("minutes", 56.0),
            ("milliseconds", 44241.69297369131),
        ],
    ),
    (
        &[("years", 7.0), ("minutes", -71.6647250810638)],
        &["quarters", "weeks", "hours", "seconds", "milliseconds"],
        &[
            ("quarters", 27.0),
            ("weeks", 12.0),
            ("hours", 166.0),
            ("seconds", 2900.0),
            ("milliseconds", 116.49513617157936),
        ],
    ),
    (
        &[("weeks", -9482247.0), ("milliseconds", 0.25)],
        &["weeks", "days", "seconds"],
        &[("weeks", -9482247.0), ("days", 0.0), ("seconds", 0.00025)],
    ),
    (
        &[
            ("quarters", 782.0),
            ("weeks", 403.0),
            ("hours", 49.1),
            ("minutes", 93.40305000077933),
            ("seconds", 0.15302821015939116),
            ("milliseconds", -22.8),
        ],
        &[
            "quarters",
            "weeks",
            "days",
            "hours",
            "minutes",
            "milliseconds",
        ],
        &[
            ("quarters", 813.0),
            ("weeks", 0.0),
            ("days", 2.0),
            ("hours", 2.0),
            ("minutes", 39.0),
            ("milliseconds", 24313.22825692435),
        ],
    ),
    (
        &[
            ("quarters", 0.27744974102824926),
            ("months", -14.0),
            ("days", 0.0),
        ],
        &["years", "quarters", "months", "weeks", "milliseconds"],
        &[
            ("years", -1.0),
            ("quarters", 0.0),
            ("months", -1.0),
            ("weeks", 0.0),
            ("milliseconds", -405580759.51337814),
        ],
    ),
    (
        &[
            ("years", 1970135.0),
            ("quarters", -7.25),
            ("weeks", 39.936605212278664),
            ("days", 0.0),
            ("minutes", -0.0),
            ("seconds", 0.0),
        ],
        &["quarters", "months", "days", "hours"],
        &[
            ("quarters", 7880535.0),
            ("months", 2.0),
            ("days", 14.0),
            ("hours", 1.3496756628155708),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("hours", 0.0),
            ("minutes", -997.0),
            ("seconds", 0.43194996332749724),
            ("milliseconds", 1.863969280384481),
        ],
        &["weeks", "hours", "seconds"],
        &[
            ("weeks", 0.0),
            ("hours", -16.0),
            ("seconds", -2219.566186067392),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("days", 0.0),
            ("hours", -557.0),
            ("minutes", 0.35778075736016035),
            ("seconds", 91.4),
        ],
        &["quarters", "days", "milliseconds"],
        &[
            ("quarters", 0.0),
            ("days", -23.0),
            ("milliseconds", -17887133.15455839),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("days", 0.6044479547999799),
            ("minutes", 3.0),
            ("milliseconds", -3692978.0),
        ],
        &["quarters", "weeks", "days", "minutes", "milliseconds"],
        &[
            ("quarters", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("minutes", 811.0),
            ("milliseconds", 51325.29471826553),
        ],
    ),
    (
        &[("weeks", 5.0), ("hours", -87.4)],
        &["months", "hours", "minutes"],
        &[
            ("months", 1.0),
            ("hours", 80.0),
            ("minutes", 35.99999999999966),
        ],
    ),
    (
        &[
            ("years", 608663.0),
            ("quarters", -12.9),
            ("months", 0.0),
            ("minutes", 6020893.0),
            ("milliseconds", 5.0),
        ],
        &["quarters", "hours", "milliseconds"],
        &[
            ("quarters", 2434685.0),
            ("hours", 102.0),
            ("milliseconds", 2220005.732243061),
        ],
    ),
    (
        &[
            ("months", 23.25),
            ("days", 0.02825444331392646),
            ("minutes", -9290203.0),
        ],
        &["months", "weeks", "hours", "milliseconds"],
        &[
            ("months", -191.0),
            ("weeks", -3.0),
            ("hours", -36.0),
            ("milliseconds", -138816.097676754),
        ],
    ),
    (
        &[
            ("years", 371.0),
            ("months", -0.5732614735607058),
            ("weeks", 28.1),
            ("minutes", -6.0),
            ("seconds", -9.75),
        ],
        &["years", "quarters", "weeks", "days", "milliseconds"],
        &[
            ("years", 371.0),
            ("quarters", 1.0),
            ("weeks", 12.0),
            ("days", 5.0),
            ("milliseconds", 55676093.16194144),
        ],
    ),
    (
        &[
            ("years", 99.3),
            ("weeks", 28.0),
            ("hours", -0.2621651233639568),
            ("minutes", 934.0),
            ("seconds", -25.6),
        ],
        &[
            "years",
            "months",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 99.0),
            ("months", 10.0),
            ("days", 18.0),
            ("hours", 15.0),
            ("minutes", 17.0),
            ("seconds", 50.0),
            ("milliseconds", 605.5558013526011),
        ],
    ),
    (
        &[
            ("weeks", -32.5),
            ("hours", -49.35646723024547),
            ("minutes", 742.0),
        ],
        &["quarters", "months", "minutes"],
        &[
            ("quarters", -2.0),
            ("months", -1.0),
            ("minutes", -27419.38803381473),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", 24.0),
            ("months", -217.0),
            ("days", -2651527.0),
        ],
        &["years", "months", "weeks", "minutes"],
        &[
            ("years", -7276.0),
            ("months", -6.0),
            ("weeks", -2.0),
            ("minutes", -4320.0),
        ],
    ),
    (
        &[
            ("years", 84.8),
            ("quarters", 24.5),
            ("months", 8614137.0),
            ("weeks", 380.0),
        ],
        &["quarters", "months", "days"],
        &[
            ("quarters", 2871771.0),
            ("months", 2.0),
            ("days", 24.000000016763806),
        ],
    ),
    (
        &[
            ("months", 82.71676683798432),
            ("weeks", 321.0),
            ("seconds", 10.75),
        ],
        &["quarters", "minutes"],
        &[("quarters", 52.0), ("minutes", 33844.506567589444)],
    ),
    (
        &[
            ("months", 0.16307310946285725),
            ("weeks", 5374706.0),
            ("seconds", 9408542.0),
        ],
        &["weeks", "minutes"],
        &[("weeks", 5374722.0), ("minutes", 2104.141106875737)],
    ),
    (
        &[
            ("years", 5396909.0),
            ("quarters", 58.6),
            ("months", 873417.0),
            ("weeks", 2020531.0),
            ("days", 0.0),
            ("hours", -6.0),
        ],
        &["years", "milliseconds"],
        &[("years", 5508564.0), ("milliseconds", 23703840000.0)],
    ),
    (
        &[
            ("quarters", -7.0),
            ("days", 15.25),
            ("hours", 5977034.0),
            ("milliseconds", 0.19721884769387543),
        ],
        &["weeks", "milliseconds"],
        &[("weeks", 35488.0), ("milliseconds", 460800000.19721884)],
    ),
    (
        &[
            ("months", -53.821587399579585),
            ("minutes", 780.0),
            ("milliseconds", -0.9345610337331891),
        ],
        &[
            "months",
            "weeks",
            "days",
            "hours",
            "minutes",
            "milliseconds",
        ],
        &[
            ("months", -53.0),
            ("weeks", -3.0),
            ("days", -1.0),
            ("hours", -11.0),
            ("minutes", -6.0),
            ("milliseconds", -24237.997492094524),
        ],
    ),
    (
        &[("days", 0.0), ("hours", -5676029.0)],
        &["years", "months", "days", "hours", "seconds"],
        &[
            ("years", -647.0),
            ("months", -11.0),
            ("days", -16.0),
            ("hours", -5.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[("months", 0.0), ("hours", 15.25)],
        &["seconds", "milliseconds"],
        &[("seconds", 54900.0), ("milliseconds", 0.0)],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 0.5539770794566721),
            ("hours", 12.0),
            ("minutes", 13.0),
        ],
        &["quarters", "days", "minutes"],
        &[
            ("quarters", 4.0),
            ("days", 50.0),
            ("minutes", 1326.1564920023084),
        ],
    ),
    (
        &[
            ("years", 4.0),
            ("quarters", 0.3094768514856696),
            ("months", 0.0),
            ("weeks", 97.42219196632504),
            ("hours", 0.0),
            ("milliseconds", 865.0),
        ],
        &["months"],
        &[("months", 73.2839788797574)],
    ),
    (
        &[("years", -7.0)],
        &["quarters", "months", "days", "hours", "seconds"],
        &[
            ("quarters", -28.0),
            ("months", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[
            ("years", 8.7),
            ("quarters", 0.0),
            ("months", 0.11302540358155966),
            ("hours", 0.5182017032057047),
        ],
        &["years", "hours", "seconds", "milliseconds"],
        &[
            ("years", 8.0),
            ("hours", 6213.0),
            ("seconds", 3227.0),
            ("milliseconds", 372.214920251281),
        ],
    ),
    (
        &[
            ("years", -0.2731713098473847),
            ("quarters", 679.0),
            ("weeks", 0.0),
            ("hours", 5.75),
        ],
        &["years", "quarters", "days"],
        &[
            ("years", 169.0),
            ("quarters", 1.0),
            ("days", 82.8052265488853),
        ],
    ),
    (
        &[
            ("months", 58.61673392355442),
            ("weeks", -6872807.0),
            ("milliseconds", 0.0),
        ],
        &[
            "years",
            "quarters",
            "months",
            "weeks",
            "hours",
            "milliseconds",
        ],
        &[
            ("years", -132164.0),
            ("quarters", -1.0),
            ("months", -2.0),
            ("weeks", -3.0),
            ("hours", -89.0),
            ("milliseconds", -1997292.137145996),
        ],
    ),
    (
        &[
            ("years", 24.0),
            ("days", -13.5),
            ("minutes", 67.31268502771854),
        ],
        &["quarters", "weeks", "days", "milliseconds"],
        &[
            ("quarters", 95.0),
            ("weeks", 11.0),
            ("days", 0.0),
            ("milliseconds", 47238761.10166311),
        ],
    ),
    (
        &[("years", 0.5739439867902547), ("minutes", 4.5)],
        &["months", "hours", "minutes"],
        &[
            ("months", 6.0),
            ("hours", 638.0),
            ("minutes", 57.062752068042755),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("months", 9.0),
            ("hours", 0.0),
            ("seconds", 3668397.0),
        ],
        &["weeks", "hours", "seconds", "milliseconds"],
        &[
            ("weeks", 42.0),
            ("hours", 10.0),
            ("seconds", 3597.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("months", 1.0),
            ("hours", 0.0),
            ("milliseconds", -0.18957293964922428),
        ],
        &["weeks", "seconds", "milliseconds"],
        &[
            ("weeks", 4.0),
            ("seconds", 0.0),
            ("milliseconds", -0.18957293964922428),
        ],
    ),
    (
        &[
            ("years", -3889240.0),
            ("quarters", 44.9),
            ("hours", 20.75),
            ("minutes", 0.1),
        ],
        &["quarters", "months", "seconds", "milliseconds"],
        &[
            ("quarters", -15556915.0),
            ("months", 0.0),
            ("seconds", -702893.0),
            ("milliseconds", -997.103214263916),
        ],
    ),
    (
        &[
            ("months", -40.05296814721078),
            ("weeks", 4.0),
            ("days", -0.6540832906030118),
            ("hours", 3.0),
            ("seconds", -12.25),
        ],
        &["quarters", "weeks", "hours", "minutes"],
        &[
            ("quarters", -13.0),
            ("weeks", 0.0),
            ("hours", -48.0),
            ("minutes", -17.759800673524538),
        ],
    ),
    (
        &[("years", 23.0), ("milliseconds", -5.5)],
        &["years", "months", "hours", "seconds"],
        &[
            ("years", 23.0),
            ("months", 0.0),
            ("hours", 0.0),
            ("seconds", -0.0055),
        ],
    ),
    (
        &[
            ("years", 0.33775765844620764),
            ("quarters", -8.0),
            ("seconds", 0.337705196114257),
            ("milliseconds", 32.787882862612605),
        ],
        &["weeks", "seconds"],
        &[("weeks", -86.0), ("seconds", -264056.3744370692)],
    ),
    (
        &[("months", -690.0), ("days", 0.0)],
        &["minutes", "seconds"],
        &[("minutes", -29808000.0), ("seconds", 0.0)],
    ),
    (
        &[("years", 0.0), ("days", 300.0), ("milliseconds", 0.1)],
        &["months", "days", "milliseconds"],
        &[("months", 10.0), ("days", 0.0), ("milliseconds", 0.1)],
    ),
    (
        &[
            ("quarters", -1.0),
            ("months", -0.29785481025464833),
            ("weeks", 95.2),
            ("days", -3373125.0),
            ("seconds", 11.1),
        ],
        &["years", "days", "minutes"],
        &[
            ("years", -9239.0),
            ("days", -322.0),
            ("minutes", -771.1428030007587),
        ],
    ),
    (
        &[
            ("years", -48.6),
            ("quarters", 4.712886246852577),
            ("seconds", -23.75),
            ("milliseconds", 348.0),
        ],
        &["years", "quarters", "months", "days", "seconds"],
        &[
            ("years", -47.0),
            ("quarters", -1.0),
            ("months", -2.0),
            ("days", -1.0),
            ("seconds", -72619.94647440754),
        ],
    ),
    (
        &[
            ("quarters", 62.03851799946278),
            ("hours", 24.53937369864434),
            ("seconds", 0.0),
        ],
        &["days"],
        &[("days", 5646.527611855224)],
    ),
    (
        &[("years", 95.41224944405258)],
        &["days", "minutes"],
        &[("days", 34825.0), ("minutes", 678.307794034481)],
    ),
    (
        &[
            ("quarters", -8.0),
            ("months", -27.6),
            ("weeks", -0.11102191894315183),
            ("hours", -6.75),
            ("minutes", -0.8716447842307389),
            ("seconds", -77.81760548241436),
        ],
        &["days", "hours", "seconds", "milliseconds"],
        &[
            ("days", -1557.0),
            ("hours", -1.0),
            ("seconds", -1576.0),
            ("milliseconds", -172.86935448646545),
        ],
    ),
    (
        &[
            ("months", -95.3),
            ("weeks", 933.0),
            ("days", 967.0),
            ("seconds", 919523.0),
        ],
        &[
            "years",
            "months",
            "days",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 12.0),
            ("months", 9.0),
            ("days", 5.0),
            ("hours", 15.0),
            ("seconds", 1523.0),
            ("milliseconds", 0.000007366907084360719),
        ],
    ),
    (
        &[("quarters", -325.0), ("hours", 34.5383859006688)],
        &["years", "weeks", "minutes", "milliseconds"],
        &[
            ("years", -81.0),
            ("weeks", -12.0),
            ("minutes", -8007.0),
            ("milliseconds", -41810.75759232044),
        ],
    ),
    (
        &[("years", -1479487.0), ("days", 31.528187822550535)],
        &["weeks", "minutes", "seconds", "milliseconds"],
        &[
            ("weeks", -76933319.0),
            ("minutes", -4999.0),
            ("seconds", -24.0),
            ("milliseconds", -572.1316337585449),
        ],
    ),
    (
        &[
            ("quarters", -0.6742963339202106),
            ("months", 7832660.0),
            ("weeks", -0.8719312762841582),
            ("hours", 4.4),
            ("minutes", -67.8099560085684),
            ("milliseconds", 19.0),
        ],
        &["months", "weeks", "days", "minutes"],
        &[
            ("months", 7832657.0),
            ("weeks", 3.0),
            ("days", 0.0),
            ("minutes", 564.2385635005722),
        ],
    ),
    (
        &[
            ("weeks", 3.0),
            ("days", 1154359.0),
            ("hours", 8.0),
            ("milliseconds", -68.8),
        ],
        &["years", "months", "hours", "minutes", "seconds"],
        &[
            ("years", 3162.0),
            ("months", 8.0),
            ("hours", 248.0),
            ("minutes", 0.0),
            ("seconds", -0.0688),
        ],
    ),
    (
        &[
            ("months", 0.747832641005516),
            ("days", 732329.0),
            ("hours", 6.9),
            ("minutes", 95.15188888181001),
        ],
        &["years", "months", "minutes", "milliseconds"],
        &[
            ("years", 2006.0),
            ("months", 5.0),
            ("minutes", 16975.0),
            ("milliseconds", 31318.81920620799),
        ],
    ),
    (
        &[("years", 0.0), ("milliseconds", 0.0)],
        &["years", "days", "hours", "minutes"],
        &[
            ("years", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
        ],
    ),
    (
        &[("weeks", -9328939.0), ("days", 0.3901021790225059)],
        &["hours", "milliseconds"],
        &[
            ("hours", -1567261742.0),
            ("milliseconds", -2295171.83303833),
        ],
    ),
    (
        &[
            ("years", 0.1774308851454407),
            ("quarters", -0.9049967564642429),
            ("months", 4.2),
            ("minutes", 0.9708989292848855),
        ],
        &["years", "quarters", "weeks"],
        &[
            ("years", 0.0),
            ("quarters", 1.0),
            ("weeks", 2.2615445128659815),
        ],
    ),
    (
        &[
            ("years", 9.0),
            ("quarters", 0.0),
            ("months", -4.4),
            ("days", -2526868.0),
            ("milliseconds", -382.0),
        ],
        &["quarters", "months", "days"],
        &[
            ("quarters", -27733.0),
            ("months", 0.0),
            ("days", -23.000004421296296),
        ],
    ),
    (
        &[
            ("years", 5.0),
            ("quarters", -644.0),
            ("months", 2.0),
            ("weeks", -22.5),
            ("days", 1652860.0),
            ("hours", 4867572.0),
            ("minutes", -986.0),
            ("milliseconds", 7883365.0),
        ],
        &["years", "quarters", "months", "days"],
        &[
            ("years", 4927.0),
            ("quarters", 3.0),
            ("months", 0.0),
            ("days", 6.406520428240746),
        ],
    ),
    (
        &[
            ("years", -79.8),
            ("quarters", 10.0),
            ("days", 0.20505208801478148),
            ("hours", 0.0),
            ("seconds", 3730557.0),
        ],
        &["quarters", "hours"],
        &[("quarters", -308.0), ("hours", -1579.612916554287)],
    ),
    (
        &[("years", 0.0), ("months", 0.0), ("minutes", 2107724.0)],
        &["seconds", "milliseconds"],
        &[("seconds", 126463440.0), ("milliseconds", 0.0)],
    ),
    (
        &[("days", -572.0)],
        &["months", "days", "hours", "seconds"],
        &[
            ("months", -19.0),
            ("days", -2.0),
            ("hours", 0.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[
            ("quarters", 21.4),
            ("days", 37.05645427107811),
            ("minutes", 0.5474139247089624),
            ("milliseconds", 0.5642991964705288),
        ],
        &["days", "minutes"],
        &[("days", 1984.0), ("minutes", 657.8415736819771)],
    ),
    (
        &[
            ("years", 0.0),
            ("weeks", -6072584.0),
            ("days", 587.0),
            ("hours", -3344585.0),
        ],
        &["years", "quarters", "hours", "minutes", "milliseconds"],
        &[
            ("years", -117160.0),
            ("quarters", -2.0),
            ("hours", -1361.0),
            ("minutes", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[
            ("months", 0.35137644363567233),
            ("weeks", -31.8),
            ("days", 0.0),
            ("minutes", -6.0),
            ("seconds", 0.0),
        ],
        &["quarters", "weeks", "days"],
        &[
            ("quarters", -2.0),
            ("weeks", -4.0),
            ("days", -2.7656262448678466),
        ],
    ),
    (
        &[("days", 0.4154601488262415)],
        &[
            "quarters",
            "months",
            "weeks",
            "hours",
            "minutes",
            "milliseconds",
        ],
        &[
            ("quarters", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("hours", 9.0),
            ("minutes", 58.0),
            ("milliseconds", 15756.858587265015),
        ],
    ),
    (
        &[
            ("quarters", -6215893.0),
            ("hours", -21.0),
            ("minutes", 17.1),
            ("milliseconds", 78.7),
        ],
        &["quarters", "weeks", "milliseconds"],
        &[
            ("quarters", -6215893.0),
            ("weeks", 0.0),
            ("milliseconds", -74573921.3),
        ],
    ),
    (
        &[
            ("years", -365.0),
            ("quarters", -46.99996642302722),
            ("months", 241.0),
            ("weeks", 72.99137623049319),
            ("days", 38.095094822347164),
        ],
        &["minutes", "seconds"],
        &[("minutes", -186801065.0), ("seconds", -35.46755611896515)],
    ),
    (
        &[
            ("years", 3.5035119857639074),
            ("quarters", -0.5099215831141919),
            ("months", 703.0),
            ("milliseconds", 48.630549223162234),
        ],
        &["years", "quarters", "days", "hours", "seconds"],
        &[
            ("years", 61.0),
            ("quarters", 3.0),
            ("days", 75.0),
            ("hours", 21.0),
            ("seconds", 43.14103411010001),
        ],
    ),
    (
        &[
            ("years", -956.0),
            ("hours", 98.65935377310961),
            ("minutes", 6.75),
        ],
        &["months", "minutes", "milliseconds"],
        &[
            ("months", -11471.0),
            ("minutes", -37273.0),
            ("milliseconds", -41326.41680538654),
        ],
    ),
    (
        &[("months", 50.5), ("seconds", 0.0)],
        &["quarters", "months", "seconds"],
        &[("quarters", 16.0), ("months", 2.0), ("seconds", 1296000.0)],
    ),
    (
        &[
            ("years", 3.5863863304257393),
            ("quarters", 12.5),
            ("weeks", -9949652.0),
            ("days", 16.0),
        ],
        &["years", "days"],
        &[("years", -191332.0), ("days", -257.46898939460516)],
    ),
    (
        &[("years", 47.4), ("days", -437.0), ("hours", 5.0)],
        &["quarters", "minutes"],
        &[("quarters", 184.0), ("minutes", 104843.99999999926)],
    ),
    (
        &[("days", 560.0), ("seconds", 8645778.0)],
        &["quarters", "weeks", "days", "minutes", "seconds"],
        &[
            ("quarters", 7.0),
            ("weeks", 3.0),
            ("days", 2.0),
            ("minutes", 96.0),
            ("seconds", 18.0),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", 8.75),
            ("minutes", 4.25),
            ("seconds", -3.25),
        ],
        &["quarters", "hours"],
        &[("quarters", 8.0), ("hours", 1638.0699305555556)],
    ),
    (
        &[
            ("quarters", -8.0),
            ("months", -134.0),
            ("hours", 77.0),
            ("seconds", -13.25),
            ("milliseconds", 0.7490319269709289),
        ],
        &["years", "quarters", "seconds"],
        &[
            ("years", -13.0),
            ("quarters", 0.0),
            ("seconds", -4906813.249250968),
        ],
    ),
    (
        &[
            ("months", 0.6143391642253846),
            ("weeks", 0.0),
            ("minutes", 5.8),
        ],
        &["years", "days", "minutes"],
        &[
            ("years", 0.0),
            ("days", 18.0),
            ("minutes", 625.2518945366144),
        ],
    ),
    (
        &[("days", 67.6), ("hours", 0.0), ("milliseconds", 4.75)],
        &["weeks"],
        &[("weeks", 9.657142864996693)],
    ),
    (
        &[
            ("years", 22.75),
            ("quarters", 0.05087818671017885),
            ("months", 65.5),
            ("days", -7705409.0),
            ("hours", -4371704.0),
            ("seconds", 714358.0),
        ],
        &["months", "hours", "minutes"],
        &[
            ("months", -262579.0),
            ("hours", -611.0),
            ("minutes", -40.2203356941541),
        ],
    ),
    (
        &[
            ("years", 32.9),
            ("weeks", 0.15890180855058134),
            ("hours", 24.75),
            ("minutes", -34.9),
            ("seconds", 63.37782035116106),
            ("milliseconds", 7697337.0),
        ],
        &["months", "milliseconds"],
        &[("months", 394.0), ("milliseconds", 2264470528.631625)],
    ),
    (
        &[
            ("weeks", 37.16769178863615),
            ("days", -4.289843933656812),
            ("seconds", -0.4322919121477753),
            ("milliseconds", 42.2),
        ],
        &["weeks", "seconds"],
        &[("weeks", 36.0), ("seconds", 335577.08780728164)],
    ),
    (
        &[
            ("quarters", -441.0),
            ("months", -18.75),
            ("weeks", 0.8688499517738819),
            ("days", -0.75),
            ("minutes", 0.7671680068597198),
            ("seconds", 66.7),
        ],
        &["days", "seconds", "milliseconds"],
        &[
            ("days", -40688.0),
            ("seconds", -14406.0),
            ("milliseconds", -819.0867446355696),
        ],
    ),
    (
        &[("months", -4424823.0), ("hours", 0.28715405659750104)],
        &["quarters", "weeks", "minutes", "seconds"],
        &[
            ("quarters", -1474940.0),
            ("weeks", -12.0),
            ("minutes", -10062.0),
            ("seconds", -46.24539624899626),
        ],
    ),
    (
        &[
            ("years", 15.66236533690244),
            ("months", 388.0),
            ("hours", 0.0),
            ("minutes", 82.2699514683336),
            ("milliseconds", 64.2),
        ],
        &["hours", "seconds"],
        &[("hours", 416563.0), ("seconds", 2489.525843435061)],
    ),
    (
        &[("quarters", 15.5), ("seconds", 0.0)],
        &["months", "days", "seconds"],
        &[("months", 46.0), ("days", 15.0), ("seconds", 0.0)],
    ),
    (
        &[("weeks", -5.0), ("minutes", 30.8)],
        &["quarters", "weeks", "days", "seconds"],
        &[
            ("quarters", 0.0),
            ("weeks", -4.0),
            ("days", -6.0),
            ("seconds", -84552.0),
        ],
    ),
    (
        &[("months", -6.0), ("minutes", 0.0)],
        &["quarters", "hours", "minutes", "seconds", "milliseconds"],
        &[
            ("quarters", -2.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[
            ("months", -524.0),
            ("days", -5.0),
            ("hours", 0.0),
            ("seconds", -15.25),
            ("milliseconds", 31.6),
        ],
        &["quarters", "weeks", "seconds"],
        &[
            ("quarters", -174.0),
            ("weeks", -8.0),
            ("seconds", -432015.2184),
        ],
    ),
    (
        &[
            ("years", -0.6122357922140509),
            ("hours", 707.0),
            ("minutes", 83.9),
            ("seconds", 352.0),
        ],
        &["years", "milliseconds"],
        &[("years", -0.0), ("milliseconds", -16756881943.26231)],
    ),
    (
        &[
            ("months", -5.0),
            ("hours", -28.053215169347823),
            ("minutes", 62.596945581026375),
            ("seconds", -62.6),
        ],
        &["years", "minutes", "seconds"],
        &[
            ("years", 0.0),
            ("minutes", -217621.0),
            ("seconds", -38.35787479057908),
        ],
    ),
    (
        &[
            ("quarters", -1.0),
            ("hours", -9.5),
            ("milliseconds", 1007641.0),
        ],
        &["minutes"],
        &[("minutes", -131593.20598333335)],
    ),
    (
        &[
            ("quarters", 0.0),
            ("weeks", 16.8),
            ("days", -0.5707645318470895),
            ("hours", 20.75),
            ("milliseconds", 5.0),
        ],
        &["weeks", "hours", "minutes", "seconds"],
        &[
            ("weeks", 16.0),
            ("hours", 141.0),
            ("minutes", 27.0),
            ("seconds", 5.949448411894427),
        ],
    ),
    (
        &[
            ("quarters", 0.8686708591412753),
            ("months", 0.08402133802883327),
            ("weeks", 320.0),
        ],
        &["quarters", "days", "hours", "milliseconds"],
        &[
            ("quarters", 25.0),
            ("days", 46.0),
            ("hours", 13.0),
            ("milliseconds", 2421071.08309865),
        ],
    ),
    (
        &[
            ("years", 65.44024229515344),
            ("weeks", 6473485.0),
            ("days", 17.7),
        ],
        &["weeks", "hours", "seconds", "milliseconds"],
        &[
            ("weeks", 6476890.0),
            ("hours", 70.0),
            ("seconds", 2724.0),
            ("milliseconds", 85.65759652674387),
        ],
    ),
    (
        &[
            ("months", 0.03656321810558438),
            ("weeks", 7606827.0),
            ("minutes", 4042393.0),
            ("milliseconds", -19.0),
        ],
        &["weeks", "hours", "minutes"],
        &[
            ("weeks", 7607228.0),
            ("hours", 29.0),
            ("minutes", 47.22863735049565),
        ],
    ),
    (
        &[("quarters", -116.0), ("months", 8204200.0), ("hours", 10.0)],
        &["months", "milliseconds"],
        &[("months", 8203852.0), ("milliseconds", 36000000.0)],
    ),
    (
        &[("months", 36.8), ("minutes", 0.0)],
        &["months", "minutes"],
        &[("months", 36.0), ("minutes", 34559.999999999876)],
    ),
    (
        &[
            ("years", 3.7),
            ("quarters", 6.0),
            ("months", 0.0),
            ("weeks", 0.0),
        ],
        &[
            "quarters",
            "weeks",
            "days",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("quarters", 20.0),
            ("weeks", 10.0),
            ("days", 2.0),
            ("hours", 19.0),
            ("seconds", 720.0),
            ("milliseconds", 0.000005586571205640212),
        ],
    ),
    (
        &[("weeks", -7.25), ("minutes", 70.32650138717145)],
        &["years", "quarters", "minutes", "seconds"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("minutes", -73009.0),
            ("seconds", -40.40991676971316),
        ],
    ),
    (
        &[
            ("years", 46.90730986185372),
            ("quarters", 6845083.0),
            ("days", -3.25),
        ],
        &["weeks", "days", "minutes"],
        &[
            ("weeks", 88988517.0),
            ("days", 5.0),
            ("minutes", 15.537114143371582),
        ],
    ),
    (
        &[
            ("years", -81.1179346870631),
            ("months", -16.9),
            ("weeks", 15.25),
            ("minutes", 88.73767226468772),
        ],
        &["weeks", "days", "hours", "minutes", "milliseconds"],
        &[
            ("weeks", -4270.0),
            ("days", -3.0),
            ("hours", -7.0),
            ("minutes", -35.0),
            ("milliseconds", -54473.923944169655),
        ],
    ),
    (
        &[
            ("quarters", -32493.0),
            ("months", 7436558.0),
            ("weeks", 237.0),
        ],
        &["weeks", "days", "hours", "seconds"],
        &[
            ("weeks", 29324060.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[
            ("days", -9.0),
            ("minutes", 0.7196128170471638),
            ("seconds", -59.31321531534195),
        ],
        &["years", "quarters", "seconds", "milliseconds"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("seconds", -777616.0),
            ("milliseconds", -136.44629251211882),
        ],
    ),
    (
        &[("years", -16.25), ("weeks", 0.0), ("minutes", 32.0)],
        &["months", "hours"],
        &[("months", -195.0), ("hours", 0.5333333333333333)],
    ),
    (
        &[("days", 0.23471156926825643)],
        &["years"],
        &[("years", 0.000643045395255497)],
    ),
    (
        &[("months", 17.25), ("minutes", 50.2), ("seconds", -1.0)],
        &[
            "years",
            "months",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 1.0),
            ("months", 5.0),
            ("days", 7.0),
            ("hours", 12.0),
            ("minutes", 50.0),
            ("seconds", 11.0),
            ("milliseconds", 1.7053025658242404e-10),
        ],
    ),
    (
        &[("weeks", 0.0), ("days", -2788458.0), ("minutes", 5.25)],
        &["years", "quarters", "days"],
        &[
            ("years", -7639.0),
            ("quarters", -2.0),
            ("days", -40.99635416666667),
        ],
    ),
    (
        &[("minutes", -0.7798162631224841), ("milliseconds", 34.3)],
        &["months", "days", "milliseconds"],
        &[
            ("months", 0.0),
            ("days", 0.0),
            ("milliseconds", -46754.67578734904),
        ],
    ),
    (
        &[
            ("years", -2.0),
            ("months", 0.6697689509019256),
            ("hours", -77.4),
            ("seconds", 0.0),
            ("milliseconds", 7247403.0),
        ],
        &["months", "minutes"],
        &[("months", -23.0), ("minutes", -18789.191271036816)],
    ),
    (
        &[
            ("quarters", -96.88937372993678),
            ("weeks", -58.2),
            ("hours", -9002997.0),
            ("seconds", 64.60816895123571),
            ("milliseconds", 0.5953552706632763),
        ],
        &["years", "months", "days", "milliseconds"],
        &[
            ("years", -1053.0),
            ("months", -1.0),
            ("days", -5.0),
            ("milliseconds", -27465515.224085182),
        ],
    ),
    (
        &[
            ("months", 59.72310013603419),
            ("days", 0.0),
            ("minutes", -30.37616633810103),
            ("seconds", -86.77723181899637),
        ],
        &["quarters", "months", "days"],
        &[
            ("quarters", 19.0),
            ("months", 2.0),
            ("days", 21.67090515495969),
        ],
    ),
    (
        &[
            ("minutes", 2140222.0),
            ("seconds", 60.617318167351186),
            ("milliseconds", 33.148878323845565),
        ],
        &["quarters", "weeks", "seconds", "milliseconds"],
        &[
            ("quarters", 16.0),
            ("weeks", 4.0),
            ("seconds", 195780.0),
            ("milliseconds", 650.4670456750318),
        ],
    ),
    (
        &[("months", 21.4), ("weeks", 9.0)],
        &["years", "quarters", "days", "hours", "minutes", "seconds"],
        &[
            ("years", 1.0),
            ("quarters", 3.0),
            ("days", 75.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[
            ("years", 98.0),
            ("quarters", 0.7062941531185061),
            ("weeks", 0.0),
        ],
        &["years", "quarters", "days"],
        &[
            ("years", 98.0),
            ("quarters", 0.0),
            ("days", 64.27276793378405),
        ],
    ),
    (
        &[
            ("quarters", -1.5),
            ("months", 64.5988459000364),
            ("weeks", 373.0),
            ("minutes", 36.4),
        ],
        &["years", "hours", "minutes", "milliseconds"],
        &[
            ("years", 12.0),
            ("hours", 1547.0),
            ("minutes", 46.0),
            ("milliseconds", 32572.894334793007),
        ],
    ),
    (
        &[
            ("months", 22.0),
            ("days", 0.2342324135825038),
            ("minutes", 132.0),
            ("seconds", 9382222.0),
        ],
        &[
            "quarters",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("quarters", 8.0),
            ("days", 47.0),
            ("hours", 21.0),
            ("minutes", 59.0),
            ("seconds", 39.0),
            ("milliseconds", 680.5335283279419),
        ],
    ),
    (
        &[
            ("years", -72.9138424154371),
            ("quarters", 0.0),
            ("minutes", 44.0),
            ("milliseconds", 1244517.0),
        ],
        &["quarters", "months", "days", "hours"],
        &[
            ("quarters", -291.0),
            ("months", -1.0),
            ("days", -28.0),
            ("hours", -22.519436876564026),
        ],
    ),
    (
        &[
            ("months", 0.0),
            ("weeks", 1.0),
            ("minutes", -0.0),
            ("milliseconds", 23.25),
        ],
        &["weeks", "days", "hours", "seconds"],
        &[
            ("weeks", 1.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("seconds", 0.02325),
        ],
    ),
    (
        &[
            ("days", 4.0),
            ("hours", 0.0),
            ("minutes", 5.0),
            ("seconds", 0.0),
        ],
        &[
            "quarters",
            "months",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("quarters", 0.0),
            ("months", 0.0),
            ("days", 4.0),
            ("hours", 0.0),
            ("minutes", 5.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[
            ("years", -62.5),
            ("quarters", 9.0),
            ("weeks", 88.2),
            ("seconds", 6.0),
        ],
        &["quarters", "hours", "milliseconds"],
        &[
            ("quarters", -234.0),
            ("hours", -470.0),
            ("milliseconds", -1433999.9999986906),
        ],
    ),
    (
        &[
            ("months", -38.497954327613115),
            ("weeks", 79.59881548304111),
            ("hours", 3.0),
            ("seconds", 21.75),
            ("milliseconds", 37.004903075285256),
        ],
        &["months", "weeks", "seconds"],
        &[
            ("months", -18.0),
            ("weeks", -2.0),
            ("seconds", -226865.71821348357),
        ],
    ),
    (
        &[
            ("hours", 5.0),
            ("minutes", -444.0),
            ("seconds", 1.0),
            ("milliseconds", 0.0),
        ],
        &["hours"],
        &[("hours", -2.399722222222222)],
    ),
    (
        &[
            ("weeks", 6.0),
            ("days", 7131304.0),
            ("hours", 27.2),
            ("milliseconds", 0.2754411355126649),
        ],
        &["years", "months", "weeks", "days", "milliseconds"],
        &[
            ("years", 19537.0),
            ("months", 11.0),
            ("weeks", 2.0),
            ("days", 2.0),
            ("milliseconds", 11520000.275441134),
        ],
    ),
    (
        &[
            ("days", 0.3360073692165315),
            ("minutes", 517.0),
            ("seconds", 858.0),
        ],
        &["hours", "seconds"],
        &[("hours", 16.0), ("seconds", 3309.036700308323)],
    ),
    (
        &[
            ("years", 95.3883517999202),
            ("weeks", -10.0),
            ("days", -91.66411731857806),
            ("seconds", 0.5844204118475318),
        ],
        &["quarters", "months", "days", "hours", "minutes"],
        &[
            ("quarters", 379.0),
            ("months", 2.0),
            ("days", 5.0),
            ("hours", 3.0),
            ("minutes", 25.2538802201394),
        ],
    ),
    (
        &[
            ("quarters", -31.296650832518935),
            ("months", 2.5),
            ("hours", -35.0),
            ("seconds", 1.0),
            ("milliseconds", 65.7),
        ],
        &["years", "months"],
        &[("years", -7.0), ("months", -7.438563197518225)],
    ),
    (
        &[
            ("months", 87.0),
            ("hours", -0.3895993030164391),
            ("seconds", 3240013.0),
        ],
        &["weeks", "minutes"],
        &[("weeks", 353.0), ("minutes", 3576.8407084856804)],
    ),
    (
        &[("quarters", -0.25), ("months", 22.51031040214002)],
        &["quarters", "weeks", "seconds"],
        &[
            ("quarters", 7.0),
            ("weeks", 2.0),
            ("seconds", 478542.9248571396),
        ],
    ),
    (
        &[("weeks", 45.62216158956289)],
        &["years", "quarters", "months", "weeks"],
        &[
            ("years", 0.0),
            ("quarters", 3.0),
            ("months", 1.0),
            ("weeks", 2.622161589562893),
        ],
    ),
    (
        &[
            ("days", -91.1200757836923),
            ("hours", 233.0),
            ("minutes", -88.2),
            ("seconds", 70.4),
            ("milliseconds", -955.0),
        ],
        &[
            "years",
            "months",
            "weeks",
            "days",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 0.0),
            ("months", -2.0),
            ("weeks", -2.0),
            ("days", -5.0),
            ("hours", -11.0),
            ("seconds", -1197.0),
            ("milliseconds", -102.71101474775605),
        ],
    ),
    (
        &[
            ("quarters", -8294038.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 6.0),
            ("seconds", -12.5),
            ("milliseconds", 1.0),
        ],
        &["quarters", "months", "days", "hours"],
        &[
            ("quarters", -8294037.0),
            ("months", -2.0),
            ("days", -24.0),
            ("hours", -0.003471944444444444),
        ],
    ),
    (
        &[
            ("weeks", 21.75),
            ("minutes", 1.0),
            ("milliseconds", -4.920866992324591),
        ],
        &["hours", "minutes"],
        &[("hours", 3654.0), ("minutes", 0.9999179855501279)],
    ),
    (
        &[("months", 0.8853126533795148), ("days", 5.0)],
        &["months", "days", "seconds", "milliseconds"],
        &[
            ("months", 1.0),
            ("days", 1.0),
            ("seconds", 48330.0),
            ("milliseconds", 397.5597023963928),
        ],
    ),
    (
        &[
            ("years", -4.0),
            ("quarters", 0.9199214717373252),
            ("months", 13.75),
            ("minutes", -0.12599953077733517),
        ],
        &["days", "hours", "seconds", "milliseconds"],
        &[
            ("days", -963.0),
            ("hours", -18.0),
            ("seconds", -3216.0),
            ("milliseconds", -980.5843010544777),
        ],
    ),
    (
        &[
            ("months", -423.0),
            ("weeks", -0.7071811819914728),
            ("hours", 1307301.0),
        ],
        &["quarters", "hours", "milliseconds"],
        &[
            ("quarters", 457.0),
            ("hours", 1150.0),
            ("milliseconds", 696821.1315572262),
        ],
    ),
    (
        &[
            ("years", -7.75),
            ("quarters", 25.0),
            ("weeks", 88.77110767643899),
        ],
        &["seconds", "milliseconds"],
        &[("seconds", 5844765.0), ("milliseconds", 922.7102994918823)],
    ),
    (
        &[
            ("years", 0.0),
            ("months", 4652926.0),
            ("seconds", 60.72571885306388),
        ],
        &["weeks", "minutes", "seconds"],
        &[
            ("weeks", 18611704.0),
            ("minutes", 1.0),
            ("seconds", 0.7257188530638814),
        ],
    ),
    (
        &[("quarters", 0.0), ("days", -62.537968857213855)],
        &["years", "months", "seconds"],
        &[
            ("years", 0.0),
            ("months", -2.0),
            ("seconds", -219280.50926327705),
        ],
    ),
    (
        &[
            ("years", 4899591.0),
            ("quarters", -19.758678413927555),
            ("months", 90.7911891117692),
            ("days", 0.0),
            ("hours", -0.12967615947127342),
            ("seconds", 59.0),
        ],
        &["years", "quarters", "days", "seconds"],
        &[
            ("years", 4899593.0),
            ("quarters", 2.0),
            ("days", 45.0),
            ("seconds", 59721.18186765909),
        ],
    ),
    (
        &[
            ("quarters", 0.8459028208162636),
            ("months", 5236630.0),
            ("weeks", 38.42879130970687),
            ("hours", 5660386.0),
            ("milliseconds", 0.8390560569241643),
        ],
        &["quarters", "months", "weeks", "minutes", "milliseconds"],
        &[
            ("quarters", 1748138.0),
            ("months", 2.0),
            ("weeks", 3.0),
            ("minutes", 7882.0),
            ("milliseconds", 37297.3058834495),
        ],
    ),
    (
        &[
            ("years", 135.0),
            ("quarters", 0.0),
            ("weeks", -1.0),
            ("milliseconds", 18.25),
        ],
        &["years", "milliseconds"],
        &[("years", 134.0), ("milliseconds", 30931200018.25)],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", -20.0),
            ("weeks", 0.8413128843531013),
            ("seconds", 23.5),
        ],
        &["months", "weeks", "minutes", "seconds"],
        &[
            ("months", -59.0),
            ("weeks", -3.0),
            ("minutes", -1599.0),
            ("seconds", -10.467543244361877),
        ],
    ),
    (
        &[
            ("quarters", -543.0),
            ("months", -48.6),
            ("weeks", 0.0),
            ("hours", 0.0),
            ("seconds", 0.0),
        ],
        &["months"],
        &[("months", -1677.6)],
    ),
    (
        &[("hours", -0.5363476716447622), ("milliseconds", 698.0)],
        &["years", "quarters", "months", "days", "minutes"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("months", 0.0),
            ("days", 0.0),
            ("minutes", -32.169226965352394),
        ],
    ),
    (
        &[
            ("quarters", -5.5),
            ("months", 83.58670498710126),
            ("weeks", 95.07153709419072),
            ("days", -4580637.0),
            ("minutes", -567.0),
        ],
        &["months", "weeks", "minutes", "seconds", "milliseconds"],
        &[
            ("months", -152597.0),
            ("weeks", 0.0),
            ("minutes", -4989.0),
            ("seconds", -57.0),
            ("milliseconds", -660.6380939483643),
        ],
    ),
    (
        &[("days", 0.0), ("minutes", 6.0), ("seconds", 676.0)],
        &["quarters", "months", "minutes", "seconds", "milliseconds"],
        &[
            ("quarters", 0.0),
            ("months", 0.0),
            ("minutes", 17.0),
            ("seconds", 16.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[
            ("quarters", 0.08201644383370876),
            ("days", 15.0),
            ("seconds", -56.2),
            ("milliseconds", 73.3),
        ],
        &["years", "quarters", "days", "hours", "milliseconds"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("days", 22.0),
            ("hours", 11.0),
            ("milliseconds", 389961.29815177916),
        ],
    ),
    (
        &[("quarters", -0.0), ("months", 0.0), ("milliseconds", -2.0)],
        &["years", "quarters", "days", "hours", "seconds"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("seconds", -0.002),
        ],
    ),
    (
        &[
            ("weeks", 422.0),
            ("hours", 6491419.0),
            ("minutes", -41.951217385940254),
            ("seconds", 0.0),
        ],
        &["months", "hours", "seconds"],
        &[
            ("months", 9121.0),
            ("hours", 234.0),
            ("seconds", 1082.9269568435848),
        ],
    ),
    (
        &[
            ("months", -0.9502951600588858),
            ("weeks", 0.0),
            ("hours", -801751.0),
            ("minutes", 0.0),
            ("milliseconds", 24.157531466335058),
        ],
        &["quarters", "months", "days", "hours", "seconds"],
        &[
            ("quarters", -367.0),
            ("months", -1.0),
            ("days", -7.0),
            ("hours", -19.0),
            ("seconds", -765.0307151005603),
        ],
    ),
    (
        &[
            ("years", -47.6),
            ("quarters", -3.0),
            ("months", -7.25),
            ("weeks", 33.26411950401962),
            ("seconds", 40.19510147627443),
        ],
        &["days", "hours", "minutes", "seconds"],
        &[
            ("days", -17631.0),
            ("hours", -15.0),
            ("minutes", -37.0),
            ("seconds", -0.32886745873838663),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("months", 128751.0),
            ("hours", 47.4),
            ("minutes", 14.566971058957279),
            ("milliseconds", 0.0),
        ],
        &["quarters"],
        &[("quarters", 42917.02181446101)],
    ),
    (
        &[("quarters", 3999491.0), ("days", -0.4885005771648139)],
        &["quarters", "hours", "minutes"],
        &[
            ("quarters", 3999490.0),
            ("hours", 2172.0),
            ("minutes", 16.55916888266802),
        ],
    ),
    (
        &[("quarters", 0.0), ("days", -1.0), ("minutes", -7.5)],
        &["years", "months", "weeks", "days", "minutes"],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", -1.0),
            ("minutes", -7.5),
        ],
    ),
    (
        &[
            ("weeks", 0.22345771524123847),
            ("hours", 198.0),
            ("minutes", 7556038.0),
            ("milliseconds", 0.0),
        ],
        &["years", "months", "days", "hours"],
        &[
            ("years", 14.0),
            ("months", 4.0),
            ("days", 27.0),
            ("hours", 1.5075628271947288),
        ],
    ),
    (
        &[
            ("quarters", -2.5),
            ("hours", -10.924025299027562),
            ("minutes", 191.0),
            ("milliseconds", -4911274.0),
        ],
        &["months"],
        &[("months", -7.5126457426992665)],
    ),
    (
        &[
            ("quarters", -0.96345817274414),
            ("months", 3.0),
            ("minutes", -3.0),
        ],
        &["months", "weeks", "days", "hours", "milliseconds"],
        &[
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 3.0),
            ("hours", 1.0),
            ("milliseconds", 2225965.492129326),
        ],
    ),
    (
        &[("years", 72.0), ("quarters", -1.0), ("hours", 6.0)],
        &["months", "weeks", "days", "hours", "seconds"],
        &[
            ("months", 861.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 6.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[("months", 0.0), ("days", 792.0)],
        &["years", "months", "milliseconds"],
        &[
            ("years", 2.0),
            ("months", 2.0),
            ("milliseconds", 172800000.0),
        ],
    ),
    (
        &[
            ("years", -8872729.0),
            ("months", 47.4),
            ("hours", 42.334723798558116),
            ("seconds", 83.57053687795997),
        ],
        &["years", "quarters", "weeks", "days", "minutes"],
        &[
            ("years", -8872725.0),
            ("quarters", 0.0),
            ("weeks", -3.0),
            ("days", -1.0),
            ("minutes", -50.52372980527093),
        ],
    ),
    (
        &[
            ("quarters", -72.97042889986187),
            ("months", 0.0),
            ("weeks", 20.75),
            ("hours", -21.25),
            ("minutes", 9.0),
        ],
        &["years", "quarters", "months", "seconds"],
        &[
            ("years", -17.0),
            ("quarters", -3.0),
            ("months", -1.0),
            ("seconds", -170015.1253259182),
        ],
    ),
    (
        &[
            ("months", 12.5),
            ("days", 4.0),
            ("hours", 321.0),
            ("seconds", 7.0),
        ],
        &["years", "quarters", "weeks", "days", "seconds"],
        &[
            ("years", 1.0),
            ("quarters", 0.0),
            ("weeks", 4.0),
            ("days", 3.0),
            ("seconds", 32407.0),
        ],
    ),
    (
        &[("years", 9.0), ("quarters", -22.25), ("milliseconds", 0.0)],
        &["years", "months", "hours", "seconds"],
        &[
            ("years", 3.0),
            ("months", 5.0),
            ("hours", 180.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[("milliseconds", -35.101995966397226)],
        &["quarters", "months"],
        &[("quarters", 0.0), ("months", -1.3542436715431028e-8)],
    ),
    (
        &[
            ("years", 84.0),
            ("months", 37.0),
            ("weeks", -1.0),
            ("minutes", -407.0),
        ],
        &["quarters", "days", "minutes"],
        &[("quarters", 348.0), ("days", 22.0), ("minutes", 1033.0)],
    ),
    (
        &[("minutes", 0.0), ("seconds", -9.0)],
        &["weeks", "days", "hours", "seconds"],
        &[
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("seconds", -9.0),
        ],
    ),
    (
        &[
            ("quarters", -4944327.0),
            ("months", 347.0),
            ("weeks", -4455702.0),
            ("minutes", 21.7),
            ("seconds", 100.0),
        ],
        &["months", "weeks", "hours", "minutes", "seconds"],
        &[
            ("months", -15946559.0),
            ("weeks", -1.0),
            ("hours", -167.0),
            ("minutes", -36.0),
            ("seconds", -38.0),
        ],
    ),
    (
        &[
            ("months", -1.0),
            ("weeks", -1.0),
            ("days", 3.8684163009747863),
            ("hours", -79.69601086806506),
            ("minutes", 4.0),
            ("seconds", 12.75),
            ("milliseconds", -22.9),
        ],
        &["years", "days", "milliseconds"],
        &[
            ("years", 0.0),
            ("days", -36.0),
            ("milliseconds", -38821743.62081268),
        ],
    ),
    (
        &[
            ("days", 3231988.0),
            ("hours", 15.0),
            ("seconds", 0.8742301124148071),
            ("milliseconds", 1.0),
        ],
        &["quarters"],
        &[("quarters", 35516.35851659483)],
    ),
    (
        &[
            ("months", 5861025.0),
            ("minutes", 21.535062231123447),
            ("seconds", -21.25),
            ("milliseconds", 95.96963187213987),
        ],
        &["years", "weeks", "minutes", "milliseconds"],
        &[
            ("years", 488418.0),
            ("weeks", 36.0),
            ("minutes", 21.0),
            ("milliseconds", 10949.703499278985),
        ],
    ),
    (
        &[
            ("quarters", -0.5387952665332705),
            ("weeks", 2.0),
            ("milliseconds", 84.13588667754084),
        ],
        &["years", "seconds"],
        &[("years", 0.0), ("seconds", -3026623.819455299)],
    ),
    (
        &[
            ("quarters", 0.0),
            ("weeks", 8.0),
            ("seconds", -48.71466571930796),
        ],
        &["days", "hours"],
        &[("days", 56.0), ("hours", -0.013531851588696655)],
    ),
    (
        &[("milliseconds", 52.59120410773903)],
        &["quarters", "days", "seconds"],
        &[
            ("quarters", 0.0),
            ("days", 0.0),
            ("seconds", 0.05259120410773903),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("hours", 0.0),
            ("milliseconds", -12.946940190158784),
        ],
        &["months", "days", "milliseconds"],
        &[
            ("months", 0.0),
            ("days", 0.0),
            ("milliseconds", -12.946940190158784),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("months", 0.34481489076279104),
            ("days", 0.0),
            ("hours", -57.4),
            ("minutes", 0.0),
        ],
        &["years", "minutes", "seconds"],
        &[
            ("years", 0.0),
            ("minutes", 11452.0),
            ("seconds", 0.19685715436935425),
        ],
    ),
    (
        &[
            ("quarters", 83.88167014345527),
            ("weeks", -0.372052485588938),
        ],
        &["years", "days", "hours", "seconds"],
        &[
            ("years", 20.0),
            ("days", 350.0),
            ("hours", 15.0),
            ("seconds", 225.99261850118637),
        ],
    ),
    (
        &[
            ("days", 17.25),
            ("hours", 2748261.0),
            ("minutes", 4.0),
            ("seconds", -8221186.0),
            ("milliseconds", 0.0),
        ],
        &["weeks"],
        &[("weeks", 16347.567880291006)],
    ),
    (
        &[
            ("quarters", 0.5422664482612163),
            ("months", 34.378093434497714),
            ("weeks", -0.6762154421303421),
            ("hours", 6854696.0),
            ("minutes", 139.0),
            ("seconds", 28.44766336493194),
        ],
        &["years", "quarters", "hours"],
        &[
            ("years", 785.0),
            ("quarters", 1.0),
            ("hours", 2073.257570358332),
        ],
    ),
    (
        &[("days", -8.0), ("seconds", -6.0), ("milliseconds", 10.25)],
        &[
            "years",
            "months",
            "weeks",
            "days",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", -1.0),
            ("days", -1.0),
            ("seconds", -5.0),
            ("milliseconds", -989.75),
        ],
    ),
    (
        &[("months", -8.0), ("hours", -204.0), ("seconds", 21.75)],
        &["hours", "seconds"],
        &[("hours", -5963.0), ("seconds", -3578.25)],
    ),
    (
        &[("days", -64.6), ("seconds", 96.91661633551121)],
        &[
            "quarters",
            "months",
            "weeks",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("quarters", 0.0),
            ("months", -2.0),
            ("weeks", 0.0),
            ("minutes", -6622.0),
            ("seconds", -23.0),
            ("milliseconds", -83.38366399766528),
        ],
    ),
    (
        &[("quarters", 70.9), ("months", -486.0), ("seconds", -7.0)],
        &["years", "months", "weeks", "days", "hours"],
        &[
            ("years", -22.0),
            ("months", -9.0),
            ("weeks", -1.0),
            ("days", -1.0),
            ("hours", -9.601944444432984),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("minutes", 4.859428014606237),
        ],
        &["months", "weeks", "seconds", "milliseconds"],
        &[
            ("months", 0.0),
            ("weeks", 0.0),
            ("seconds", 291.0),
            ("milliseconds", 565.6808763742447),
        ],
    ),
    (
        &[
            ("years", 3.0),
            ("days", 12.0),
            ("minutes", 7.0),
            ("milliseconds", 0.0),
        ],
        &["months", "weeks", "days", "seconds"],
        &[
            ("months", 36.0),
            ("weeks", 1.0),
            ("days", 5.0),
            ("seconds", 420.0),
        ],
    ),
    (
        &[("days", -1.0), ("seconds", 87.9)],
        &["weeks", "hours", "minutes", "seconds"],
        &[
            ("weeks", 0.0),
            ("hours", -23.0),
            ("minutes", -58.0),
            ("seconds", -32.099999999999994),
        ],
    ),
    (
        &[("years", 16.25), ("quarters", 0.0)],
        &["days", "minutes", "milliseconds"],
        &[("days", 5931.0), ("minutes", 360.0), ("milliseconds", 0.0)],
    ),
    (
        &[
            ("months", 19.0),
            ("days", 4865641.0),
            ("seconds", 21.098515624180436),
            ("milliseconds", 14.5),
        ],
        &["years", "days", "minutes", "seconds"],
        &[
            ("years", 13332.0),
            ("days", 36.0),
            ("minutes", 0.0),
            ("seconds", 21.113015624180438),
        ],
    ),
    (
        &[("weeks", 84.1), ("seconds", 0.0)],
        &["years", "minutes", "milliseconds"],
        &[("years", 1.0), ("minutes", 323568.0), ("milliseconds", 0.0)],
    ),
    (
        &[
            ("quarters", 73.87319128029048),
            ("hours", 18.25),
            ("minutes", -69.7),
            ("seconds", 0.0),
        ],
        &["months", "hours"],
        &[("months", 221.0), ("hours", 463.1814987607797)],
    ),
    (
        &[
            ("years", 4435377.0),
            ("quarters", -0.2553520519286394),
            ("hours", 0.37407675571739674),
            ("seconds", 87.42467202246189),
            ("milliseconds", 0.0),
        ],
        &["years", "quarters", "weeks", "hours", "seconds"],
        &[
            ("years", 4435376.0),
            ("quarters", 3.0),
            ("weeks", 9.0),
            ("hours", 114.0),
            ("seconds", 2554.127908870578),
        ],
    ),
    (
        &[
            ("years", 46.5),
            ("months", 66.12399579025805),
            ("weeks", 3.0),
            ("days", 0.0),
        ],
        &["weeks", "hours"],
        &[("weeks", 2685.0), ("hours", 83.32517105340958)],
    ),
    (
        &[
            ("quarters", 7.0),
            ("hours", -0.8894643085077405),
            ("seconds", 1743329.0),
        ],
        &["years", "months", "milliseconds"],
        &[
            ("years", 1.0),
            ("months", 9.0),
            ("milliseconds", 1740126928.4893723),
        ],
    ),
    (
        &[("years", -1.0), ("milliseconds", -1635126.0)],
        &["years", "quarters", "hours", "minutes"],
        &[
            ("years", -1.0),
            ("quarters", 0.0),
            ("hours", 0.0),
            ("minutes", -27.2521),
        ],
    ),
    (
        &[("months", -5.0), ("weeks", 15.75), ("days", -1622163.0)],
        &["years", "weeks", "minutes"],
        &[("years", -4444.0), ("weeks", -18.0), ("minutes", -9720.0)],
    ),
    (
        &[("minutes", -69.3)],
        &["months", "hours", "minutes"],
        &[
            ("months", 0.0),
            ("hours", -1.0),
            ("minutes", -9.299999999999997),
        ],
    ),
    (
        &[
            ("quarters", 0.6650298980530351),
            ("weeks", 92.3),
            ("days", 657.0),
            ("seconds", -174.0),
        ],
        &["weeks", "days", "hours", "seconds"],
        &[
            ("weeks", 194.0),
            ("days", 5.0),
            ("hours", 14.0),
            ("seconds", 2797.070452190361),
        ],
    ),
    (
        &[
            ("months", -4197335.0),
            ("weeks", -18.75),
            ("days", -6167129.0),
            ("seconds", 0.0),
        ],
        &["years", "seconds", "milliseconds"],
        &[
            ("years", -366674.0),
            ("seconds", -16005600.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[
            ("quarters", 80.29526742175221),
            ("months", 97.73515679407865),
            ("days", 0.2722117705270648),
            ("hours", 2055566.0),
            ("milliseconds", 0.9704848644323647),
        ],
        &["years", "weeks", "seconds"],
        &[
            ("years", 262.0),
            ("weeks", 44.0),
            ("seconds", 545120.9909636995),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", -20.36278371233493),
            ("months", 0.3028600108809769),
            ("minutes", -0.03854569862596691),
        ],
        &[
            "years", "quarters", "months", "weeks", "days", "hours", "seconds",
        ],
        &[
            ("years", -5.0),
            ("quarters", 0.0),
            ("months", 0.0),
            ("weeks", -3.0),
            ("days", 0.0),
            ("hours", -23.0),
            ("seconds", -3062.4450606526807),
        ],
    ),
    (
        &[
            ("years", 44.5),
            ("days", 44.57256286405027),
            ("milliseconds", -75.60705076903105),
        ],
        &["weeks", "seconds"],
        &[("weeks", 2320.0), ("seconds", 222269.3558468925)],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", 636.0),
            ("hours", 5.0),
            ("seconds", 960.0),
        ],
        &["years", "quarters", "hours", "seconds"],
        &[
            ("years", 159.0),
            ("quarters", 0.0),
            ("hours", 5.0),
            ("seconds", 960.0),
        ],
    ),
    (
        &[
            ("quarters", -5071773.0),
            ("days", -43.621767847798765),
            ("seconds", -70.27234204579145),
            ("milliseconds", 570.0),
        ],
        &["months", "weeks", "hours", "milliseconds"],
        &[
            ("months", -15215320.0),
            ("weeks", -1.0),
            ("hours", -158.0),
            ("milliseconds", -3390444.391859062),
        ],
    ),
    (
        &[
            ("months", -506.0),
            ("hours", 0.0),
            ("minutes", -8.25),
            ("milliseconds", 0.0),
        ],
        &["days"],
        &[("days", -15180.005729166667)],
    ),
    (
        &[
            ("years", 0.6706211077980697),
            ("weeks", -78.0),
            ("days", 1.0),
        ],
        &["years", "quarters", "weeks", "hours"],
        &[
            ("years", -0.0),
            ("quarters", -3.0),
            ("weeks", -3.0),
            ("hours", -165.45400227606297),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("weeks", -68.79582265391946),
            ("hours", 30.175199802033603),
            ("seconds", 67.9),
        ],
        &["quarters", "months", "days", "minutes"],
        &[
            ("quarters", -5.0),
            ("months", 0.0),
            ("days", -25.0),
            ("minutes", -450.2486967194577),
        ],
    ),
    (
        &[
            ("quarters", 3218579.0),
            ("months", -792.0),
            ("weeks", 23.75),
            ("days", -0.9916375810280442),
            ("hours", 618.0),
        ],
        &["years", "quarters", "months", "days", "hours", "seconds"],
        &[
            ("years", 804579.0),
            ("quarters", 1.0),
            ("months", 0.0),
            ("days", 14.0),
            ("hours", 0.0),
            ("seconds", 722.5129991769791),
        ],
    ),
    (
        &[("minutes", 34.9), ("seconds", -8.0)],
        &["years", "months", "days", "hours"],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("days", 0.0),
            ("hours", 0.5794444444444444),
        ],
    ),
    (
        &[
            ("quarters", 17.25),
            ("weeks", 60.14416560065001),
            ("days", -30.142260063439608),
            ("minutes", -47.6),
        ],
        &["years", "months", "weeks", "days", "hours"],
        &[
            ("years", 5.0),
            ("months", 4.0),
            ("weeks", 3.0),
            ("days", 0.0),
            ("hours", 20.012246053318183),
        ],
    ),
    (
        &[
            ("years", 3.0),
            ("quarters", -0.41657257289625704),
            ("days", -4220062.0),
            ("minutes", 496.0),
        ],
        &["months", "weeks", "days"],
        &[
            ("months", -140634.0),
            ("weeks", 0.0),
            ("days", -0.6476516788411475),
        ],
    ),
    (
        &[("years", 55.3), ("minutes", -8.0), ("seconds", -4.0)],
        &["years", "months", "hours"],
        &[
            ("years", 55.0),
            ("months", 3.0),
            ("hours", 431.865555555531),
        ],
    ),
    (
        &[("months", 28.970132465474308), ("seconds", -30.1)],
        &["months", "weeks", "hours", "milliseconds"],
        &[
            ("months", 28.0),
            ("weeks", 3.0),
            ("hours", 147.0),
            ("milliseconds", 3314360.4754447937),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("months", 0.0),
            ("minutes", 72.43256221991032),
            ("seconds", 0.0546070234850049),
        ],
        &["months", "minutes", "milliseconds"],
        &[
            ("months", 0.0),
            ("minutes", 72.0),
            ("milliseconds", 26008.340218104422),
        ],
    ),
    (
        &[
            ("quarters", 6884352.0),
            ("months", 9.0),
            ("days", 20.6),
            ("milliseconds", 0.0),
        ],
        &["months", "hours", "milliseconds"],
        &[
            ("months", 20653065.0),
            ("hours", 494.0),
            ("milliseconds", 1440000.0000001227),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("months", -293.0),
            ("weeks", 0.0),
            ("seconds", 0.25),
        ],
        &[
            "years",
            "months",
            "days",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", -24.0),
            ("months", -4.0),
            ("days", -29.0),
            ("hours", -23.0),
            ("seconds", -3599.0),
            ("milliseconds", -750.0),
        ],
    ),
    (
        &[
            ("months", -17.95484907925129),
            ("weeks", 5.8),
            ("hours", 454.0),
            ("milliseconds", 0.4625283619388938),
        ],
        &["weeks", "days"],
        &[("weeks", -63.0), ("days", -2.219107547016119)],
    ),
    (
        &[
            ("months", 70.36305610090494),
            ("weeks", 854.0),
            ("days", 3.8),
            ("seconds", -18.25),
            ("milliseconds", 2.25),
        ],
        &["years", "weeks", "seconds"],
        &[
            ("years", 22.0),
            ("weeks", 11.0),
            ("seconds", 601807.0715592346),
        ],
    ),
    (
        &[("hours", 14.011462568305433)],
        &["weeks", "minutes"],
        &[("weeks", 0.0), ("minutes", 840.687754098326)],
    ),
    (
        &[
            ("quarters", 5312298.0),
            ("months", 5.0),
            ("weeks", 0.0),
            ("days", -76.5848686452955),
            ("hours", 859.0),
            ("milliseconds", 64.58440129645169),
        ],
        &["years", "weeks", "minutes"],
        &[
            ("years", 1328074.0),
            ("weeks", 40.0),
            ("minutes", 1737.7902271811672),
        ],
    ),
    (
        &[
            ("years", 308.0),
            ("quarters", 99.8),
            ("days", -87.3),
            ("hours", -4.0),
            ("seconds", 0.0),
            ("milliseconds", 3.2),
        ],
        &["months", "days", "hours"],
        &[
            ("months", 3992.0),
            ("days", 14.0),
            ("hours", 12.800000888954441),
        ],
    ),
    (
        &[
            ("years", -0.3888512896373868),
            ("quarters", 37.3),
            ("months", 10.5),
            ("weeks", -56.083575473167),
            ("days", 4032953.0),
        ],
        &["weeks", "days", "minutes"],
        &[
            ("weeks", 576586.0),
            ("days", 5.0),
            ("minutes", 249.2672543786466),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("weeks", 3093197.0),
            ("days", 3.0),
            ("milliseconds", 22.5),
        ],
        &["quarters", "months", "days", "minutes", "milliseconds"],
        &[
            ("quarters", 237938.0),
            ("months", 0.0),
            ("days", 24.0),
            ("minutes", 0.0),
            ("milliseconds", 22.5),
        ],
    ),
    (
        &[("months", -40.4), ("weeks", 0.0), ("milliseconds", -5.0)],
        &["years", "quarters", "days", "hours", "milliseconds"],
        &[
            ("years", -3.0),
            ("quarters", -1.0),
            ("days", -42.0),
            ("hours", 0.0),
            ("milliseconds", -4.999996316619217),
        ],
    ),
    (
        &[
            ("quarters", -876.0),
            ("hours", 0.0),
            ("minutes", 93.06785562075675),
            ("milliseconds", 14.6),
        ],
        &["months", "weeks", "days", "seconds"],
        &[
            ("months", -2627.0),
            ("weeks", -3.0),
            ("days", -6.0),
            ("seconds", -80815.9140627546),
        ],
    ),
    (
        &[
            ("quarters", -26.3),
            ("months", -6.0),
            ("seconds", 3.25),
            ("milliseconds", 2690503.0),
        ],
        &["years", "months", "weeks", "hours", "milliseconds"],
        &[
            ("years", -7.0),
            ("months", 0.0),
            ("weeks", -3.0),
            ("hours", -100.0),
            ("milliseconds", -186247.00000515673),
        ],
    ),
    (
        &[
            ("months", 6.5),
            ("minutes", 0.0),
            ("seconds", 8.0),
            ("milliseconds", -23.0),
        ],
        &["years", "quarters", "milliseconds"],
        &[
            ("years", 0.0),
            ("quarters", 2.0),
            ("milliseconds", 1296007977.0),
        ],
    ),
    (
        &[
            ("quarters", 19.5),
            ("months", 0.4971684019546956),
            ("hours", 0.5521936006844044),
            ("minutes", 8.1),
            ("milliseconds", -275.0),
        ],
        &["quarters", "days", "minutes", "seconds"],
        &[
            ("quarters", 19.0),
            ("days", 60.0),
            ("minutes", 638.0),
            ("seconds", 54.11982903480666),
        ],
    ),
];

const SHIFT_RANDOM_LONGTERM: &[ShiftCase] = &[
    (
        &[
            ("quarters", -14.5),
            ("weeks", 0.20305073074996471),
            ("seconds", 461.0),
        ],
        &["quarters", "months", "weeks", "seconds"],
        &[
            ("quarters", -14.0),
            ("months", -1.0),
            ("weeks", -1.0),
            ("seconds", -586806.9180424215),
        ],
    ),
    (
        &[("weeks", 0.0), ("hours", -24.25), ("seconds", 0.0)],
        &["years"],
        &[("years", -0.002766426871644638)],
    ),
    (
        &[("days", 0.0)],
        &["years", "minutes", "seconds"],
        &[("years", 0.0), ("minutes", 0.0), ("seconds", 0.0)],
    ),
    (
        &[
            ("quarters", 289.0),
            ("weeks", -0.651226211572066),
            ("hours", 5.0),
            ("milliseconds", 0.0),
        ],
        &["years", "quarters", "months", "minutes", "milliseconds"],
        &[
            ("years", 72.0),
            ("quarters", 0.0),
            ("months", 2.0),
            ("minutes", 37564.0),
            ("milliseconds", 44387.24121442647),
        ],
    ),
    (
        &[
            ("years", -1.0),
            ("quarters", 4991164.0),
            ("minutes", 3.0),
            ("milliseconds", -640.0),
        ],
        &["quarters", "days", "minutes", "seconds"],
        &[
            ("quarters", 4991160.0),
            ("days", 0.0),
            ("minutes", 3.0),
            ("seconds", -0.64),
        ],
    ),
    (
        &[
            ("years", 84.36545180156827),
            ("quarters", 70.5),
            ("months", 0.13837506738491356),
            ("minutes", -0.5),
        ],
        &["quarters", "weeks", "days", "minutes", "seconds"],
        &[
            ("quarters", 407.0),
            ("weeks", 13.0),
            ("days", 1.0),
            ("minutes", 49.0),
            ("seconds", 47.24035861961397),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("months", -637.0),
            ("weeks", 0.0),
            ("days", 0.8642783791292459),
            ("minutes", -0.4741090745665133),
        ],
        &["years", "months", "weeks", "seconds"],
        &[
            ("years", -53.0),
            ("months", 0.0),
            ("weeks", -4.0),
            ("seconds", -135900.79458770738),
        ],
    ),
    (
        &[
            ("years", 18.3),
            ("weeks", 2.0),
            ("minutes", 0.0),
            ("seconds", 55.69788150023669),
        ],
        &["quarters", "hours", "minutes", "milliseconds"],
        &[
            ("quarters", 73.0),
            ("hours", 774.0),
            ("minutes", 18.0),
            ("milliseconds", 23297.881522530588),
        ],
    ),
    (
        &[("days", -7.5), ("minutes", 4356948.0)],
        &["years", "quarters", "days"],
        &[("years", 8.0), ("quarters", 1.0), ("days", 4.9077083333336)],
    ),
    (
        &[
            ("quarters", 0.0),
            ("months", -9.0),
            ("hours", 0.0),
            ("seconds", 345.0),
            ("milliseconds", -17.5),
        ],
        &["years", "quarters", "days", "hours"],
        &[
            ("years", 0.0),
            ("quarters", -3.0),
            ("days", 0.0),
            ("hours", 0.09582847222222222),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("hours", 8302439.0),
            ("milliseconds", 901.0),
        ],
        &["quarters", "hours"],
        &[("quarters", 3788.0), ("hours", 1207.4602502777404)],
    ),
    (
        &[
            ("days", 4.25),
            ("minutes", -4.0),
            ("seconds", 52.17122856993228),
            ("milliseconds", -0.0),
        ],
        &["quarters", "days", "hours", "minutes"],
        &[
            ("quarters", 0.0),
            ("days", 4.0),
            ("hours", 5.0),
            ("minutes", 56.86952047616554),
        ],
    ),
    (
        &[
            ("years", -251.0),
            ("months", 703.0),
            ("days", -7.3),
            ("minutes", 0.9462938848882914),
            ("seconds", -5.0),
        ],
        &["seconds"],
        &[("seconds", -6072714182.222366)],
    ),
    (
        &[
            ("years", 0.0),
            ("months", 33.58309173490852),
            ("minutes", -99.8),
            ("milliseconds", -0.10081599280238152),
        ],
        &[
            "quarters",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("quarters", 11.0),
            ("days", 17.0),
            ("hours", 16.0),
            ("minutes", 16.0),
            ("seconds", 35.0),
            ("milliseconds", 157.40792784830364),
        ],
    ),
    (
        &[
            ("days", -2.0),
            ("minutes", 0.3146315619815141),
            ("seconds", 0.0),
        ],
        &["years", "milliseconds"],
        &[("years", 0.0), ("milliseconds", -172781122.1062811)],
    ),
    (
        &[("years", 53.4), ("minutes", -91.8)],
        &["quarters", "weeks", "seconds", "milliseconds"],
        &[
            ("quarters", 213.0),
            ("weeks", 7.0),
            ("seconds", 494434.0),
            ("milliseconds", 799.9999554012902),
        ],
    ),
    (
        &[
            ("weeks", -16.25),
            ("days", -1012996.0),
            ("hours", 74.63210010901093),
            ("seconds", 0.0),
            ("milliseconds", 2224160.0),
        ],
        &["quarters", "days", "hours", "milliseconds"],
        &[
            ("quarters", -11095.0),
            ("days", -14.689374999999998),
            ("hours", -12.0),
            ("milliseconds", -3528279.6027325112),
        ],
    ),
    (
        &[("minutes", 457.0), ("milliseconds", 208.0)],
        &["years", "weeks", "days"],
        &[("years", 0.0), ("weeks", 0.0), ("days", 0.3173635185185185)],
    ),
    (
        &[("quarters", 6827644.0), ("months", 35.0), ("weeks", 0.0)],
        &["months", "days", "hours"],
        &[("months", 20482967.0), ("days", 0.0), ("hours", 0.0)],
    ),
    (
        &[("days", 0.0), ("hours", 1.0), ("seconds", 5526983.0)],
        &["months", "minutes", "seconds"],
        &[("months", 2.0), ("minutes", 4518.0), ("seconds", 11.0)],
    ),
    (
        &[
            ("months", 0.0),
            ("weeks", 0.0),
            ("hours", -88.00224245060235),
            ("seconds", 0.5298735164105892),
        ],
        &["years", "quarters", "days", "minutes", "milliseconds"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("days", -3.0),
            ("minutes", -960.0),
            ("milliseconds", -7542.94865205884),
        ],
    ),
    (
        &[
            ("quarters", 0.36841159127652645),
            ("hours", -7347153.0),
            ("minutes", 23.350928095169365),
            ("milliseconds", 516.0),
        ],
        &["years", "quarters", "weeks", "hours", "minutes"],
        &[
            ("years", -838.0),
            ("quarters", 0.0),
            ("weeks", -3.0),
            ("hours", -84.0),
            ("minutes", -5.595046241873434),
        ],
    ),
    (
        &[
            ("years", 3465518.0),
            ("months", -9999439.0),
            ("weeks", 0.1652883959468454),
        ],
        &["months", "hours", "minutes"],
        &[
            ("months", 31586777.0),
            ("hours", 27.0),
            ("minutes", 46.107031144201756),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("days", -0.45911173103377223),
            ("seconds", -4.9),
        ],
        &["days", "minutes", "seconds", "milliseconds"],
        &[
            ("days", -0.0),
            ("minutes", -661.0),
            ("seconds", -12.0),
            ("milliseconds", -153.56131792068516),
        ],
    ),
    (
        &[
            ("months", 0.0),
            ("weeks", -0.7086030310019851),
            ("minutes", 63.8),
            ("milliseconds", 20.25),
        ],
        &["years", "quarters", "months", "weeks"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("months", 0.0),
            ("weeks", -0.7022736324404771),
        ],
    ),
    (
        &[
            ("years", 4.0),
            ("months", 0.0),
            ("weeks", 23.5),
            ("days", 2185311.0),
            ("hours", 7141739.0),
            ("seconds", -0.0),
            ("milliseconds", 3.0),
        ],
        &[
            "years", "quarters", "weeks", "days", "hours", "minutes", "seconds",
        ],
        &[
            ("years", 6802.0),
            ("quarters", 1.0),
            ("weeks", 4.911249999999999),
            ("days", 3.0),
            ("hours", 18.0),
            ("minutes", 5.0),
            ("seconds", 42.0030065705608),
        ],
    ),
    (
        &[
            ("quarters", -0.7171962969005108),
            ("weeks", -8.5),
            ("days", -57.4),
            ("seconds", -7.4872791999951005),
        ],
        &["years", "months", "days"],
        &[
            ("years", 0.0),
            ("months", -5.0),
            ("days", -30.203353775995268),
        ],
    ),
    (
        &[
            ("quarters", -7.5),
            ("months", 3.0),
            ("weeks", 2385612.0),
            ("hours", -80.80617841333151),
            ("milliseconds", -69.93367073591799),
        ],
        &["quarters", "hours", "minutes", "milliseconds"],
        &[
            ("quarters", 182877.0),
            ("hours", 1774.0),
            ("minutes", 42.0),
            ("milliseconds", 4687.755805146298),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", 10.75),
            ("weeks", 9.0),
            ("hours", 8551600.0),
            ("seconds", -13.0),
            ("milliseconds", -3861042.0),
        ],
        &["months", "weeks", "hours", "minutes", "seconds"],
        &[
            ("months", 11740.0),
            ("weeks", 4.0),
            ("hours", 103.0),
            ("minutes", 9.0),
            ("seconds", 54.45799946296066),
        ],
    ),
    (
        &[
            ("days", -3.0),
            ("hours", -0.49337074160575867),
            ("seconds", 0.0),
        ],
        &["years", "quarters", "minutes"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("minutes", -4349.6022444963455),
        ],
    ),
    (
        &[("days", 0.0), ("hours", -1124243.0), ("milliseconds", 45.0)],
        &["days", "minutes", "seconds"],
        &[("days", -46843.0), ("minutes", -660.0), ("seconds", 0.045)],
    ),
    (
        &[
            ("years", 4.0),
            ("weeks", 0.0),
            ("seconds", -2.0),
            ("milliseconds", 0.4853443210013211),
        ],
        &["months", "weeks", "seconds", "milliseconds"],
        &[
            ("months", 47.0),
            ("weeks", 4.0),
            ("seconds", 210544.0),
            ("milliseconds", 0.48534455383196473),
        ],
    ),
    (
        &[("weeks", 7695449.0), ("seconds", 21.5)],
        &[
            "years",
            "months",
            "days",
            "hours",
            "minutes",
            "milliseconds",
        ],
        &[
            ("years", 147485.0),
            ("months", 11.0),
            ("days", 18.0),
            ("hours", 1.0),
            ("minutes", 58.0),
            ("milliseconds", 15499.774690832972),
        ],
    ),
    (
        &[
            ("quarters", 0.0),
            ("months", -14.5),
            ("weeks", 21.7),
            ("seconds", -10.75),
            ("milliseconds", -5.25),
        ],
        &["years", "quarters", "days", "seconds", "milliseconds"],
        &[
            ("years", 0.0),
            ("quarters", -3.0),
            ("days", -15.0),
            ("seconds", -43453.0),
            ("milliseconds", -755.2500003929017),
        ],
    ),
    (
        &[
            ("months", 8653148.0),
            ("days", 20.25),
            ("minutes", -646.0),
            ("seconds", 49.715953948907554),
        ],
        &["months", "hours", "milliseconds"],
        &[
            ("months", 8653148.0),
            ("hours", 475.0),
            ("milliseconds", 889715.9539489076),
        ],
    ),
    (
        &[("years", 891.0), ("months", 8283176.0)],
        &["years", "months", "weeks", "hours", "minutes", "seconds"],
        &[
            ("years", 691155.0),
            ("months", 8.0),
            ("weeks", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
        ],
    ),
    (
        &[("years", -3711388.0), ("months", -7.0)],
        &["quarters", "hours"],
        &[("quarters", -14845554.0), ("hours", -730.485)],
    ),
    (
        &[
            ("weeks", -9.309235960245132),
            ("days", 0.005949609912931919),
            ("hours", 7394584.0),
            ("seconds", 50.966023188084364),
        ],
        &["years", "months", "seconds"],
        &[
            ("years", 843.0),
            ("months", 4.0),
            ("seconds", 1843219.103564215),
        ],
    ),
    (
        &[("months", 0.0), ("milliseconds", 0.35635942895896733)],
        &["years", "months", "weeks", "hours"],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("hours", 9.898873026637982e-8),
        ],
    ),
    (
        &[
            ("years", 18.4),
            ("hours", 3.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
        ],
        &["quarters", "months", "days"],
        &[
            ("quarters", 73.0),
            ("months", 1.0),
            ("days", 24.47449999999948),
        ],
    ),
    (
        &[("months", 0.0), ("days", -77.4), ("hours", 1010457.0)],
        &["years", "quarters", "months", "weeks", "hours"],
        &[
            ("years", 115.0),
            ("quarters", 0.0),
            ("months", 0.0),
            ("weeks", 3.0),
            ("hours", 26.100000000069883),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("quarters", 0.5727137550711632),
            ("minutes", 7.0),
            ("milliseconds", 52.777578751556575),
        ],
        &["years", "months", "weeks", "days", "seconds"],
        &[
            ("years", 0.0),
            ("months", 1.0),
            ("weeks", 3.0),
            ("days", 0.0),
            ("seconds", 74549.17240769214),
        ],
    ),
    (
        &[
            ("years", 6094922.0),
            ("months", -312098.0),
            ("seconds", 0.11384954280219972),
            ("milliseconds", 80.5605350760743),
        ],
        &["years", "days"],
        &[("years", 6068913.0), ("days", 304.36875225011664)],
    ),
    (
        &[
            ("years", 136.0),
            ("months", 0.6175919186789542),
            ("hours", 0.9279193305410445),
        ],
        &["months", "hours", "minutes", "milliseconds"],
        &[
            ("months", 1632.0),
            ("hours", 452.0),
            ("minutes", 4.0),
            ("milliseconds", 10387.368252950182),
        ],
    ),
    (
        &[
            ("quarters", 42.49233959708363),
            ("months", 0.0),
            ("weeks", -0.403523160610348),
            ("days", -730.0),
        ],
        &["weeks"],
        &[("weeks", 449.5967748853831)],
    ),
    (
        &[
            ("years", 28.197218826971948),
            ("quarters", 0.0),
            ("weeks", 6805846.0),
            ("days", 41.6),
            ("hours", -6541881.0),
            ("minutes", 24.0),
        ],
        &[
            "years",
            "quarters",
            "days",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 129718.0),
            ("quarters", 1.0),
            ("days", 65.689375),
            ("hours", 10.0),
            ("seconds", 2825.0),
            ("milliseconds", 55.88864636592916),
        ],
    ),
    (
        &[
            ("years", -11.821953998878598),
            ("months", 0.0),
            ("weeks", 794.0),
            ("days", 4572234.0),
            ("hours", 0.0),
            ("minutes", 439.0),
        ],
        &["years", "weeks", "days", "milliseconds"],
        &[
            ("years", 12521.0),
            ("weeks", 39.0),
            ("days", 0.0),
            ("milliseconds", 7113111.16069825),
        ],
    ),
    (
        &[
            ("years", 8355280.0),
            ("quarters", 0.0),
            ("weeks", 0.0),
            ("days", 2394810.0),
            ("milliseconds", 5.0),
        ],
        &[
            "years", "quarters", "months", "weeks", "days", "hours", "seconds",
        ],
        &[
            ("years", 8361836.0),
            ("quarters", 3.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 6.0),
            ("hours", 5.0),
            ("seconds", 2574.0049935634843),
        ],
    ),
    (
        &[("months", -5.0), ("days", 7958880.0), ("milliseconds", 9.0)],
        &["days"],
        &[("days", 7958727.815625104)],
    ),
    (
        &[
            ("quarters", 2987166.0),
            ("months", -4.75),
            ("days", -0.23390787444077432),
            ("hours", -38.0),
            ("seconds", -0.10325852385722101),
        ],
        &["weeks", "days", "minutes"],
        &[
            ("weeks", 38965692.0),
            ("days", 4.0),
            ("minutes", 66.74596085840604),
        ],
    ),
    (
        &[
            ("years", 0.721713975770399),
            ("days", 24.5),
            ("minutes", 25.597452092915773),
        ],
        &["quarters", "minutes"],
        &[("quarters", 3.0), ("minutes", 20428.58563735365)],
    ),
    (
        &[
            ("years", 10.5),
            ("weeks", 880.0),
            ("seconds", 0.822672110516578),
        ],
        &["quarters", "weeks", "hours", "minutes"],
        &[
            ("quarters", 109.0),
            ("weeks", 6.0),
            ("hours", 4.0),
            ("minutes", 30.913711202025297),
        ],
    ),
    (
        &[
            ("quarters", 0.6931993223261088),
            ("months", 2084278.0),
            ("minutes", 4.0),
            ("seconds", 1.57358821015805),
        ],
        &["months", "weeks", "seconds"],
        &[
            ("months", 2084280.0),
            ("weeks", 0.0),
            ("seconds", 209564.00885759623),
        ],
    ),
    (
        &[
            ("years", -49.124435312114656),
            ("months", 4.0),
            ("weeks", -4393702.0),
            ("hours", 808.0),
            ("seconds", 0.0),
            ("milliseconds", 3.0),
        ],
        &["quarters", "days", "seconds", "milliseconds"],
        &[
            ("quarters", -337022.0),
            ("days", -11.0),
            ("seconds", -39627.0),
            ("milliseconds", -168.43962525005918),
        ],
    ),
    (
        &[("years", 7085837.0), ("months", -55.7)],
        &["months", "weeks", "days", "hours", "milliseconds"],
        &[
            ("months", 85029988.0),
            ("weeks", 1.0),
            ("days", 2.0),
            ("hours", 3.0),
            ("milliseconds", 523792.16274625546),
        ],
    ),
    (
        &[
            ("quarters", -9800969.0),
            ("months", 7784505.0),
            ("weeks", 0.0),
            ("hours", -3.0),
        ],
        &["weeks", "hours", "milliseconds"],
        &[
            ("weeks", -93999514.0),
            ("hours", -35.0),
            ("milliseconds", -3491994.9531555176),
        ],
    ),
    (
        &[
            ("years", -0.6754179953131825),
            ("quarters", 5248795.0),
            ("months", 627671.0),
        ],
        &["quarters", "months", "minutes", "seconds"],
        &[
            ("quarters", 5458015.0),
            ("months", 2.0),
            ("minutes", 39226.0),
            ("seconds", 20.74196567555191),
        ],
    ),
    (
        &[
            ("quarters", 12.9),
            ("days", 0.0),
            ("hours", 4.0),
            ("minutes", -15.5),
            ("milliseconds", -15.493817906826735),
        ],
        &[
            "years",
            "quarters",
            "days",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 3.0),
            ("quarters", 0.0),
            ("days", 82.0),
            ("hours", 8.0),
            ("seconds", 184.0),
            ("milliseconds", 184.50618480419507),
        ],
    ),
    (
        &[
            ("months", 10.0),
            ("days", -30.6),
            ("hours", 8.5),
            ("milliseconds", 1398904.0),
        ],
        &[
            "years",
            "quarters",
            "weeks",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 0.0),
            ("quarters", 3.0),
            ("weeks", 0.0),
            ("hours", 4.0),
            ("minutes", 58.0),
            ("seconds", 24.0),
            ("milliseconds", 904.0000001565468),
        ],
    ),
    (
        &[
            ("years", 21.0),
            ("months", 6853716.0),
            ("days", 1518619.0),
            ("hours", 0.0),
            ("seconds", 57.3),
        ],
        &["quarters", "days", "hours", "minutes"],
        &[
            ("quarters", 2301287.0),
            ("days", 31.0),
            ("hours", 23.0),
            ("minutes", 54.65499997317791),
        ],
    ),
    (
        &[
            ("months", -6.75),
            ("weeks", 3.0),
            ("days", -0.1539757375139743),
            ("minutes", 3.0),
        ],
        &["months", "weeks", "seconds", "milliseconds"],
        &[
            ("months", -6.0),
            ("weeks", 0.0),
            ("seconds", -171033.0),
            ("milliseconds", -3.7212077295407653),
        ],
    ),
    (
        &[
            ("quarters", 298.0),
            ("months", 0.0),
            ("days", 0.4931247381027788),
            ("minutes", 0.0),
            ("seconds", 78.66576071828604),
            ("milliseconds", -13.0),
        ],
        &["years", "quarters", "days", "seconds"],
        &[
            ("years", 74.0),
            ("quarters", 2.0),
            ("days", 0.0),
            ("seconds", 42684.630132798375),
        ],
    ),
    (
        &[("minutes", -6147626.0)],
        &["months", "minutes", "seconds", "milliseconds"],
        &[
            ("months", -140.0),
            ("minutes", -11552.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("weeks", 0.0), ("hours", 1.0), ("seconds", -395.0)],
        &["years", "quarters", "months", "minutes"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("months", 0.0),
            ("minutes", 53.416666666666664),
        ],
    ),
    (
        &[("years", 61.4), ("quarters", 956.0), ("minutes", 49.8)],
        &["years"],
        &[("years", 300.40009468595065)],
    ),
    (
        &[("months", 94.2), ("days", 5.0), ("seconds", -8.0)],
        &["weeks", "milliseconds"],
        &[("weeks", 410.0), ("milliseconds", 186065200.00002253)],
    ),
    (
        &[
            ("years", 333.0),
            ("quarters", 0.5077476336155087),
            ("months", 0.0),
            ("hours", -21.3),
            ("minutes", 17.75),
            ("milliseconds", 35020.0),
        ],
        &[
            "years",
            "months",
            "weeks",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 333.0),
            ("months", 1.0),
            ("weeks", 2.0),
            ("hours", 25.0),
            ("minutes", 13.0),
            ("seconds", 35.0),
            ("milliseconds", 945.5295485181136),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("days", -3.0),
            ("seconds", 0.0),
            ("milliseconds", 48.7),
        ],
        &["quarters", "weeks"],
        &[("quarters", 0.0), ("weeks", -0.42857134804894176)],
    ),
    (
        &[
            ("years", -0.27504661632701755),
            ("days", 42.8),
            ("seconds", 0.0),
        ],
        &["years", "months", "weeks", "seconds"],
        &[
            ("years", -0.0),
            ("months", -1.0),
            ("weeks", -3.0),
            ("seconds", -537566.8691941097),
        ],
    ),
    (
        &[
            ("years", 43.9),
            ("days", 14.25),
            ("minutes", 30.0),
            ("milliseconds", -3453376.0),
        ],
        &[
            "quarters",
            "months",
            "weeks",
            "hours",
            "minutes",
            "milliseconds",
        ],
        &[
            ("quarters", 175.0),
            ("months", 2.0),
            ("weeks", 0.6518749999999995),
            ("hours", 85.0),
            ("minutes", 55.0),
            ("milliseconds", 43423.99995510116),
        ],
    ),
    (
        &[
            ("quarters", 315.0),
            ("minutes", 8325560.0),
            ("seconds", 887.0),
        ],
        &["weeks", "days", "milliseconds"],
        &[
            ("weeks", 4934.0),
            ("days", 6.0),
            ("milliseconds", 42857000.00033003),
        ],
    ),
    (
        &[
            ("months", -90.5),
            ("days", -58.313610893674195),
            ("minutes", 86.4),
            ("seconds", -3095412.0),
            ("milliseconds", 75.94270084518939),
        ],
        &["days", "hours", "seconds"],
        &[
            ("days", -2848.0),
            ("hours", -14.0),
            ("seconds", -2936.9052707558726),
        ],
    ),
    (
        &[
            ("quarters", 88.22403359226882),
            ("months", 0.555763702839613),
            ("weeks", 2848608.0),
            ("hours", -618.0),
            ("minutes", 0.0),
            ("seconds", 2.0),
        ],
        &["quarters", "months"],
        &[("quarters", 218466.0), ("months", 1.1813345105534871)],
    ),
    (
        &[
            ("months", 38.27716065570712),
            ("hours", 0.7250445380341262),
            ("minutes", 79.23527371603996),
        ],
        &["years", "months", "weeks", "minutes", "seconds"],
        &[
            ("years", 3.0),
            ("months", 2.0),
            ("weeks", 1.0),
            ("minutes", 2190.0),
            ("seconds", 26.40246306372319),
        ],
    ),
    (
        &[("years", 5.0), ("hours", -12.0), ("minutes", 4650879.0)],
        &["months", "hours", "milliseconds"],
        &[
            ("months", 166.0),
            ("hours", 71.0),
            ("milliseconds", 864000.0000223517),
        ],
    ),
    (
        &[
            ("quarters", 12.75),
            ("weeks", 0.0),
            ("days", 532.0),
            ("hours", -834.0),
            ("minutes", -811.0),
            ("seconds", 80.2),
        ],
        &["weeks", "days", "minutes", "seconds"],
        &[
            ("weeks", 237.0),
            ("days", 1.0),
            ("minutes", 1293.0),
            ("seconds", 24.700000008938517),
        ],
    ),
    (
        &[
            ("quarters", 2171048.0),
            ("weeks", 245.0),
            ("days", -275.0),
            ("hours", 56.0),
            ("seconds", 682.0),
        ],
        &["quarters", "weeks", "hours", "minutes", "seconds"],
        &[
            ("quarters", 2171063.0),
            ("weeks", 10.0),
            ("hours", 64.0),
            ("minutes", 21.0),
            ("seconds", 51.99999999165084),
        ],
    ),
    (
        &[("hours", 0.0), ("minutes", -6.0), ("seconds", -6.0)],
        &["quarters", "months", "weeks", "minutes"],
        &[
            ("quarters", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("minutes", -6.1),
        ],
    ),
    (
        &[
            ("years", 71.22119567357004),
            ("hours", 55.41572184301913),
            ("minutes", -32.0),
            ("seconds", 0.0),
        ],
        &["years", "months", "weeks", "days", "hours", "milliseconds"],
        &[
            ("years", 71.0),
            ("months", 2.0),
            ("weeks", 3.0),
            ("days", 1.0),
            ("hours", 4.0),
            ("milliseconds", 3145852.092191841),
        ],
    ),
    (
        &[
            ("years", -2.75),
            ("months", -8458040.0),
            ("hours", -0.5607324913144112),
        ],
        &["quarters", "months"],
        &[("quarters", -2819357.0), ("months", -2.000767616708508)],
    ),
    (
        &[
            ("years", 38.3),
            ("quarters", -1938223.0),
            ("weeks", 37.45500009972602),
            ("days", -7.0),
            ("hours", 83.0859856447205),
            ("seconds", 335.0),
        ],
        &["months", "weeks", "hours"],
        &[
            ("months", -5814200.0),
            ("weeks", -3.0),
            ("hours", -154.93994231787997),
        ],
    ),
    (
        &[
            ("years", 0.23844574973918498),
            ("months", 1.5),
            ("hours", 6.0),
            ("minutes", 0.0),
            ("seconds", -0.04315143288113177),
            ("milliseconds", -32.8528675949201),
        ],
        &["years", "quarters", "months", "weeks", "minutes"],
        &[
            ("years", 0.0),
            ("quarters", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("minutes", 6117.600051986207),
        ],
    ),
    (
        &[
            ("years", -47.4),
            ("months", -0.005397093715146184),
            ("days", -4018181.0),
            ("milliseconds", -2.0),
        ],
        &["months", "weeks"],
        &[("months", -132585.0), ("weeks", -2.9409850984773556)],
    ),
    (
        &[
            ("years", -0.9073582831770182),
            ("quarters", -248.0),
            ("months", -17.24824197590351),
            ("weeks", 0.23603806248866022),
            ("seconds", 33.3),
        ],
        &["quarters", "months", "weeks", "seconds"],
        &[
            ("quarters", -257.0),
            ("months", -1.0),
            ("weeks", 0.0),
            ("seconds", -216280.01199078266),
        ],
    ),
    (
        &[
            ("years", 7342814.0),
            ("months", 5.0),
            ("weeks", 14.5),
            ("days", -7.0),
            ("minutes", 16.498321341350675),
            ("seconds", -7.0),
        ],
        &["months", "hours", "seconds"],
        &[
            ("months", 88113776.0),
            ("hours", 76.0),
            ("seconds", 2944.8992804796653),
        ],
    ),
    (
        &[
            ("quarters", 353.0),
            ("months", 9703203.0),
            ("days", 3940261.0),
            ("hours", -67.2),
            ("seconds", 0.7276840114500374),
        ],
        &["years", "quarters", "months", "days"],
        &[
            ("years", 819476.0),
            ("quarters", 2.0),
            ("months", 0.0),
            ("days", 22.11000842241766),
        ],
    ),
    (
        &[
            ("quarters", 39.83113470021635),
            ("weeks", 360.0),
            ("days", -125994.0),
            ("hours", 0.0),
            ("seconds", -0.0),
        ],
        &["quarters", "months", "weeks"],
        &[
            ("quarters", -1312.0),
            ("months", -1.0),
            ("weeks", -1.0024744377213781),
        ],
    ),
    (
        &[
            ("weeks", 51.217762124724686),
            ("days", 0.0),
            ("hours", 0.05688737006857991),
            ("minutes", -0.18936199508607388),
            ("seconds", 45.5),
            ("milliseconds", -23.0),
        ],
        &["years", "quarters", "weeks", "days", "hours"],
        &[
            ("years", 0.0),
            ("quarters", 3.0),
            ("weeks", 12.0),
            ("days", 0.0),
            ("hours", 14.285400790564466),
        ],
    ),
    (
        &[
            ("months", -18.85523721575737),
            ("weeks", -134.0),
            ("hours", 7.0),
            ("minutes", 3.1),
            ("seconds", 0.0),
        ],
        &["years", "quarters", "months", "hours"],
        &[
            ("years", -4.0),
            ("quarters", 0.0),
            ("months", -1.0),
            ("hours", -484.6512908858548),
        ],
    ),
    (
        &[
            ("years", 7.7485543908551335),
            ("weeks", 978.0),
            ("minutes", 3183254.0),
            ("seconds", -9937725.0),
            ("milliseconds", -17.0),
        ],
        &["years", "quarters", "weeks"],
        &[
            ("years", 32.0),
            ("quarters", 0.0),
            ("weeks", 11.987781026132064),
        ],
    ),
    (
        &[
            ("years", -718.0),
            ("quarters", 0.0),
            ("weeks", 284.0),
            ("days", 2258093.0),
            ("seconds", 4.0),
        ],
        &["quarters", "weeks", "days", "milliseconds"],
        &[
            ("quarters", 21879.0),
            ("weeks", 6.9556249999999995),
            ("days", 3.0),
            ("milliseconds", 2703999.9855215717),
        ],
    ),
    (
        &[("weeks", -82.3), ("days", 20.25), ("milliseconds", -590.0)],
        &["months", "days", "minutes", "milliseconds"],
        &[
            ("months", -18.0),
            ("days", -7.0),
            ("minutes", -1420.0),
            ("milliseconds", -12589.999990030119),
        ],
    ),
    (
        &[
            ("years", 0.7659575410652906),
            ("months", -0.5589364846237004),
            ("seconds", 5.0),
        ],
        &["quarters", "months", "milliseconds"],
        &[
            ("quarters", 2.0),
            ("months", 2.0),
            ("milliseconds", 1663461372.7421658),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("weeks", 0.6239026733674109),
            ("hours", 2.0),
            ("seconds", 0.019494780572131276),
        ],
        &["years", "weeks", "hours"],
        &[
            ("years", 0.0),
            ("weeks", 0.0),
            ("hours", 106.81565454094185),
        ],
    ),
    (
        &[
            ("years", 246307.0),
            ("weeks", 0.0),
            ("seconds", 44.6834241040051),
            ("milliseconds", -1.0),
        ],
        &["quarters", "months", "weeks", "days"],
        &[
            ("quarters", 985228.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0005171576863889479),
        ],
    ),
    (
        &[
            ("years", -18.0),
            ("hours", 7.0),
            ("minutes", 9.6),
            ("seconds", 28.3392850542441),
        ],
        &["years", "quarters", "days", "minutes", "milliseconds"],
        &[
            ("years", -17.0),
            ("quarters", -3.0),
            ("days", -91.0),
            ("minutes", -17.0),
            ("milliseconds", -13660.71494590187),
        ],
    ),
    (
        &[
            ("months", 0.10826097778044641),
            ("hours", -24.031317397020757),
            ("minutes", 12.75),
        ],
        &[
            "years",
            "months",
            "days",
            "hours",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("days", 2.0),
            ("hours", 7.0),
            ("seconds", 951.0),
            ("milliseconds", 130.64494310401642),
        ],
    ),
    (
        &[("hours", 4550300.0), ("seconds", 0.8667423706501722)],
        &["months", "weeks", "days", "minutes", "seconds"],
        &[
            ("months", 6229.0),
            ("weeks", 0.0),
            ("days", 4.0),
            ("minutes", 776.0),
            ("seconds", 6.866740895435214),
        ],
    ),
    (
        &[
            ("weeks", -5068888.0),
            ("days", -0.0),
            ("hours", 58.7),
            ("minutes", 0.0),
        ],
        &["quarters", "months", "hours"],
        &[
            ("quarters", -388588.0),
            ("months", 0.0),
            ("hours", -9.759999956190583),
        ],
    ),
    (
        &[("milliseconds", 0.0)],
        &["quarters", "minutes"],
        &[("quarters", 0.0), ("minutes", 0.0)],
    ),
    (
        &[("months", 7388734.0), ("weeks", 0.0)],
        &["months", "weeks", "days"],
        &[("months", 7388734.0), ("weeks", 0.0), ("days", 0.0)],
    ),
    (
        &[
            ("years", -39.9175449507311),
            ("weeks", 8.0),
            ("seconds", 0.16524734371341765),
        ],
        &["years", "weeks", "days", "minutes"],
        &[
            ("years", -39.0),
            ("weeks", -39.0),
            ("days", -6.0),
            ("minutes", -182.03004693836158),
        ],
    ),
    (
        &[("years", 0.0), ("months", -61.6)],
        &["quarters", "months", "weeks"],
        &[
            ("quarters", -20.0),
            ("months", -1.0),
            ("weeks", -2.6088750000000065),
        ],
    ),
    (
        &[
            ("years", 0.0),
            ("days", 17.202112241648138),
            ("minutes", 6.75),
        ],
        &["days", "minutes", "milliseconds"],
        &[
            ("days", 17.0),
            ("minutes", 297.0),
            ("milliseconds", 47497.678399086),
        ],
    ),
    (
        &[
            ("years", 10.25),
            ("quarters", 4.0),
            ("months", -0.2461847527883947),
            ("hours", 5.0),
            ("minutes", 76.50124956853688),
            ("seconds", -69.8),
            ("milliseconds", -0.9341459688730538),
        ],
        &["months", "weeks", "hours", "minutes"],
        &[
            ("months", 134.0),
            ("weeks", 3.0),
            ("hours", 52.0),
            ("minutes", 54.38175222827935),
        ],
    ),
    (
        &[
            ("quarters", 10.75),
            ("hours", -2.0),
            ("minutes", 91.23994063120335),
        ],
        &["years", "quarters", "weeks", "hours", "minutes"],
        &[
            ("years", 2.0),
            ("quarters", 2.0),
            ("weeks", 9.0),
            ("hours", 131.0),
            ("minutes", 6.71494063120349),
        ],
    ),
    (
        &[
            ("weeks", -16.75),
            ("minutes", -158.0),
            ("milliseconds", 0.0),
        ],
        &["months", "hours", "minutes", "seconds"],
        &[
            ("months", -3.0),
            ("hours", -625.0),
            ("minutes", -10.0),
            ("seconds", -41.999999998624844),
        ],
    ),
    (
        &[
            ("months", 5.25),
            ("days", -6.0),
            ("hours", 19.75),
            ("milliseconds", 18.25),
        ],
        &["quarters", "months"],
        &[("quarters", 1.0), ("months", 2.079907534130673)],
    ),
    (
        &[
            ("quarters", 0.7437831084243953),
            ("weeks", -44.5),
            ("days", 21.5),
            ("hours", 8.0),
            ("minutes", 1.0),
        ],
        &["years", "hours"],
        &[("years", 0.0), ("hours", -5322.016121461151)],
    ),
    (
        &[
            ("hours", -0.7261645393446088),
            ("minutes", -0.9567067839670926),
        ],
        &["years", "days"],
        &[("years", 0.0), ("days", -0.030921235517113625)],
    ),
    (
        &[
            ("quarters", -9.0),
            ("months", -3.0),
            ("milliseconds", -0.41984915221109986),
        ],
        &["quarters", "months", "weeks", "days"],
        &[
            ("quarters", -10.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", -4.8593651876284705e-9),
        ],
    ),
    (
        &[
            ("days", 37.64010320883244),
            ("hours", 578.0),
            ("minutes", -1.0),
            ("milliseconds", 0.0),
        ],
        &["months", "weeks", "hours", "minutes"],
        &[
            ("months", 1.0),
            ("weeks", 4.0),
            ("hours", 78.0),
            ("minutes", 51.64862071871676),
        ],
    ),
    (
        &[("years", -18.160170619376004), ("months", -7198032.0)],
        &["hours", "milliseconds"],
        &[
            ("hours", -5258213594.0),
            ("milliseconds", -1104548.2635498047),
        ],
    ),
    (
        &[
            ("years", 0.8581371977925301),
            ("months", 3613361.0),
            ("weeks", 961.0),
            ("days", -2.0),
            ("minutes", -0.8043671105988324),
        ],
        &["quarters", "hours", "minutes", "seconds", "milliseconds"],
        &[
            ("quarters", 1204530.0),
            ("hours", 1640.545),
            ("minutes", 39.0),
            ("seconds", 10.0),
            ("milliseconds", 98.12674557906576),
        ],
    ),
    (
        &[("days", 12.8), ("milliseconds", 50.58351212646812)],
        &["months", "weeks", "minutes"],
        &[
            ("months", 0.0),
            ("weeks", 1.0),
            ("minutes", 8352.000843058535),
        ],
    ),
    (
        &[("days", -25.061394064687192), ("seconds", 87.4)],
        &["quarters", "hours", "minutes", "seconds"],
        &[
            ("quarters", 0.0),
            ("hours", -601.0),
            ("minutes", -26.0),
            ("seconds", -57.04718897342681),
        ],
    ),
    (
        &[("years", -0.07565186824649572), ("hours", -240852.0)],
        &[
            "years",
            "quarters",
            "months",
            "weeks",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ],
        &[
            ("years", -27.0),
            ("quarters", -2.0),
            ("months", 0.0),
            ("weeks", -2.6518749999999995),
            ("hours", -9.0),
            ("minutes", -35.0),
            ("seconds", -8.0),
            ("milliseconds", -374.9650443678547),
        ],
    ),
    (
        &[
            ("quarters", 0.977737468900159),
            ("days", -63.4),
            ("hours", 6.5),
            ("milliseconds", 0.0),
        ],
        &["years", "quarters", "weeks", "minutes", "seconds"],
        &[
            ("years", 0.0),
            ("quarters", 0.0),
            ("weeks", 3.0),
            ("minutes", 7414.0),
            ("seconds", 3.593670952741377),
        ],
    ),
    (
        &[
            ("years", 9465490.0),
            ("months", -3938895.0),
            ("minutes", -0.4443468765821308),
            ("seconds", 974.0),
        ],
        &["months", "weeks", "days", "hours", "seconds"],
        &[
            ("months", 109646985.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("seconds", 947.3391874050722),
        ],
    ),
    (
        &[
            ("years", -13.5),
            ("quarters", -863.0),
            ("days", 0.0),
            ("hours", -22.75),
            ("milliseconds", 0.0),
        ],
        &["years", "quarters", "months", "hours"],
        &[
            ("years", -229.0),
            ("quarters", -1.0),
            ("months", 0.0),
            ("hours", -22.75),
        ],
    ),
];

const AS: &[AsCase] = &[
    (&[("years", 1.0)], "days", 365.0, 365.2425),
    (&[("years", 1.0)], "months", 12.0, 12.0),
    (&[("hours", 60.0)], "days", 2.5, 2.5),
    (
        &[("months", 4.0), ("weeks", 2.0), ("days", 6.0)],
        "days",
        140.0,
        141.7475,
    ),
    (&[("quarters", 1.0)], "days", 91.0, 91.310625),
    (&[("weeks", 1.0)], "months", 0.25, 0.22998418858703462),
    (&[("years", 1.0)], "weeks", 52.0, 52.1775),
    (&[("months", 1.0)], "weeks", 4.0, 4.3481250000000005),
    (&[("weeks", 5.0)], "months", 1.25, 1.149920942935173),
    (&[("hours", 1.0), ("minutes", 30.0)], "hours", 1.5, 1.5),
    (
        &[("milliseconds", 1.0)],
        "years",
        3.1709791983764586e-11,
        3.168873850681143e-11,
    ),
    (&[("seconds", 90.0)], "minutes", 1.5, 1.5),
    (&[], "hours", 0.0, 0.0),
    (&[("days", -1.5)], "hours", -36.0, -36.0),
    (
        &[("hours", 1.0)],
        "quarters",
        0.0004578754578754579,
        0.0004563178344980846,
    ),
    (&[("years", 1.0)], "quarters", 4.0, 4.0),
    (&[("years", 1.0)], "hours", 8760.0, 8765.82),
    (&[("years", 1.0)], "minutes", 525600.0, 525949.2),
    (&[("years", 1.0)], "seconds", 31536000.0, 31556952.0),
    (
        &[("years", 1.0)],
        "milliseconds",
        31536000000.0,
        31556952000.0,
    ),
    (&[("quarters", 1.0)], "weeks", 13.0, 13.044375),
    (&[("months", 1.0)], "days", 30.0, 30.436875),
    (&[("weeks", 1.0)], "days", 7.0, 7.0),
    (&[("days", 1.0)], "seconds", 86400.0, 86400.0),
    (&[("hours", 1.0)], "milliseconds", 3600000.0, 3600000.0),
    (
        &[("minutes", 1.0)],
        "hours",
        0.016666666666666666,
        0.016666666666666666,
    ),
    (
        &[("seconds", 1.0)],
        "days",
        0.000011574074074074073,
        0.000011574074074074073,
    ),
    (
        &[("milliseconds", 1.0)],
        "weeks",
        1.6534391534391535e-9,
        1.6534391534391535e-9,
    ),
    (&[("days", 7.0)], "weeks", 1.0, 1.0),
    (&[("days", 30.0)], "months", 1.0, 0.9856465225158627),
    (&[("days", 365.0)], "years", 1.0, 0.9993360575508052),
    (&[("hours", 0.1), ("minutes", 0.2)], "seconds", 372.0, 372.0),
];

const NORMALIZE: &[UnaryCase] = &[
    (
        &[("years", 2.0), ("days", 5000.0)],
        &[("years", 15.0), ("days", 255.0)],
    ),
    (&[("days", 5000.0)], &[("days", 5000.0)]),
    (
        &[("hours", 12.0), ("minutes", -45.0)],
        &[("hours", 11.0), ("minutes", 15.0)],
    ),
    (
        &[("years", 2.5), ("days", 0.0), ("hours", 0.0)],
        &[("years", 2.0), ("days", 182.0), ("hours", 12.0)],
    ),
    (
        &[("hours", -12.0), ("minutes", 45.0)],
        &[("hours", -11.0), ("minutes", -15.0)],
    ),
    (
        &[("years", 1.0), ("months", -13.0)],
        &[("years", 0.0), ("months", -1.0)],
    ),
    (
        &[("minutes", 1.0), ("seconds", -0.5)],
        &[("minutes", 1.0), ("seconds", -0.5)],
    ),
    (
        &[("hours", 2.0), ("minutes", 90.0)],
        &[("hours", 3.0), ("minutes", 30.0)],
    ),
    (&[], &[]),
    (
        &[("hours", 0.0), ("minutes", 0.0)],
        &[("hours", 0.0), ("minutes", 0.0)],
    ),
    (
        &[("weeks", 1.0), ("days", 10.0), ("hours", 50.0)],
        &[("weeks", 2.0), ("days", 5.0), ("hours", 2.0)],
    ),
    (
        &[
            ("minutes", 59.0),
            ("seconds", 60.0),
            ("milliseconds", 1000.0),
        ],
        &[("minutes", 60.0), ("seconds", 1.0), ("milliseconds", 0.0)],
    ),
    (
        &[("years", 1.0), ("quarters", 5.0), ("months", 14.0)],
        &[("years", 3.0), ("quarters", 1.0), ("months", 2.0)],
    ),
    (
        &[("days", 1.5), ("hours", 1.5), ("minutes", 1.5)],
        &[("days", 1.0), ("hours", 13.0), ("minutes", 31.5)],
    ),
    (
        &[("hours", -1.0), ("seconds", 1.0)],
        &[("hours", 0.0), ("seconds", -3599.0)],
    ),
    (
        &[("hours", 1.0), ("milliseconds", -1.0)],
        &[("hours", 0.0), ("milliseconds", 3599999.0)],
    ),
    (
        &[("months", 1.0), ("weeks", 5.0)],
        &[("months", 2.0), ("weeks", 1.0)],
    ),
    (
        &[("quarters", 1.0), ("weeks", 14.0)],
        &[("quarters", 2.0), ("weeks", 1.0)],
    ),
    (
        &[("seconds", 0.1), ("milliseconds", 0.1)],
        &[("seconds", 0.0), ("milliseconds", 100.1)],
    ),
];

const SHIFT_TO_ALL: &[UnaryCase] = &[
    (
        &[("milliseconds", 90000.0)],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 1.0),
            ("seconds", 30.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("quarters", 1.0)],
        &[
            ("years", 0.0),
            ("months", 3.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("hours", 25.0), ("minutes", -1.0)],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 1.0),
            ("hours", 0.0),
            ("minutes", 59.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("days", 400.0)],
        &[
            ("years", 1.0),
            ("months", 1.0),
            ("weeks", 0.0),
            ("days", 5.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("years", 1.5)],
        &[
            ("years", 1.0),
            ("months", 6.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("seconds", 10000000000.0)],
        &[
            ("years", 317.0),
            ("months", 1.0),
            ("weeks", 0.0),
            ("days", 5.0),
            ("hours", 17.0),
            ("minutes", 46.0),
            ("seconds", 40.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("milliseconds", -90061001.0)],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", -1.0),
            ("hours", -1.0),
            ("minutes", -1.0),
            ("seconds", -1.0),
            ("milliseconds", -1.0),
        ],
    ),
    (
        &[("weeks", 6.0), ("days", 10.0)],
        &[
            ("years", 0.0),
            ("months", 1.0),
            ("weeks", 3.0),
            ("days", 3.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("hours", 0.0)],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[("milliseconds", 0.5)],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.5),
        ],
    ),
    (
        &[("months", 13.0), ("days", 45.0), ("hours", 49.0)],
        &[
            ("years", 1.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 3.0),
            ("hours", 1.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        &[
            ("years", 1.0),
            ("months", 4.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
    ),
    (
        &[("seconds", -0.001)],
        &[
            ("years", 0.0),
            ("months", 0.0),
            ("weeks", 0.0),
            ("days", 0.0),
            ("hours", 0.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", -1.0),
        ],
    ),
    (
        &[("days", 36.5)],
        &[
            ("years", 0.0),
            ("months", 1.0),
            ("weeks", 0.0),
            ("days", 6.0),
            ("hours", 12.0),
            ("minutes", 0.0),
            ("seconds", 0.0),
            ("milliseconds", 0.0),
        ],
    ),
];

const RESCALE: &[UnaryCase] = &[
    (
        &[("milliseconds", 90000.0)],
        &[("minutes", 1.0), ("seconds", 30.0)],
    ),
    (&[("quarters", 1.0)], &[("months", 3.0)]),
    (
        &[("hours", 25.0), ("minutes", -1.0)],
        &[("days", 1.0), ("minutes", 59.0)],
    ),
    (
        &[("days", 400.0)],
        &[("years", 1.0), ("months", 1.0), ("days", 5.0)],
    ),
    (&[], &[]),
    (&[("years", 1.5)], &[("years", 1.0), ("months", 6.0)]),
    (
        &[("seconds", 10000000000.0)],
        &[
            ("years", 317.0),
            ("months", 1.0),
            ("days", 5.0),
            ("hours", 17.0),
            ("minutes", 46.0),
            ("seconds", 40.0),
        ],
    ),
    (
        &[("milliseconds", -90061001.0)],
        &[
            ("days", -1.0),
            ("hours", -1.0),
            ("minutes", -1.0),
            ("seconds", -1.0),
            ("milliseconds", -1.0),
        ],
    ),
    (
        &[("weeks", 6.0), ("days", 10.0)],
        &[("months", 1.0), ("weeks", 3.0), ("days", 3.0)],
    ),
    (&[("hours", 0.0)], &[]),
    (&[("milliseconds", 0.5)], &[("milliseconds", 0.5)]),
    (
        &[("months", 13.0), ("days", 45.0), ("hours", 49.0)],
        &[
            ("years", 1.0),
            ("months", 2.0),
            ("weeks", 2.0),
            ("days", 3.0),
            ("hours", 1.0),
        ],
    ),
    (
        &[
            ("years", 1.0),
            ("quarters", 1.0),
            ("months", 1.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
        &[
            ("years", 1.0),
            ("months", 4.0),
            ("weeks", 1.0),
            ("days", 1.0),
            ("hours", 1.0),
            ("minutes", 1.0),
            ("seconds", 1.0),
            ("milliseconds", 1.0),
        ],
    ),
    (&[("seconds", -0.001)], &[("milliseconds", -1.0)]),
    (
        &[("days", 36.5)],
        &[("months", 1.0), ("days", 6.0), ("hours", 12.0)],
    ),
];

const TO_MILLIS: &[MillisCase] = &[
    (&[("months", 1.0)], 2592000000.0, 2629746000.0),
    (&[("years", 1.0)], 31536000000.0, 31556951999.999996),
    (&[], 0.0, 0.0),
    (
        &[
            ("years", 1.0),
            ("quarters", 2.0),
            ("months", 3.0),
            ("weeks", 4.0),
            ("days", 5.0),
            ("hours", 6.0),
            ("minutes", 7.0),
            ("seconds", 8.0),
            ("milliseconds", 9.0),
        ],
        57910028009.0,
        58097894009.0,
    ),
    (&[("hours", 1.5), ("minutes", -30.0)], 3600000.0, 3600000.0),
    (&[("seconds", 0.0005)], 0.5, 0.5),
    (&[("quarters", 1.0)], 7862400000.0, 7889237999.999999),
    (&[("weeks", 1.0)], 604800000.0, 604800000.0),
    (&[("days", 1.0)], 86400000.0, 86400000.0),
    (&[("hours", 1.0)], 3600000.0, 3600000.0),
    (&[("minutes", 1.0)], 60000.0, 60000.0),
    (&[("seconds", 1.0)], 1000.0, 1000.0),
    (&[("milliseconds", 1.0)], 1.0, 1.0),
    (
        &[("years", -2.5), ("days", 0.1)],
        -78831360000.0,
        -78883739999.99998,
    ),
    (
        &[("milliseconds", 9007199254740991.0)],
        9007199254740991.0,
        9007199254740991.0,
    ),
    (&[("years", 1e100)], 3.1536e110, 3.1556951999999995e110),
];
