// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Property and round-trip tests (proposal section 9.4).
//!
//! Every property runs over inputs from the fixed-seed generator.
//! `XTIME_TEST_ITERS` scales the loops and `XTIME_TEST_SEED` changes the
//! seed; every failure message carries the seed and the iteration.
//!
//! The `Interval` properties live with the interval tests.

#[macro_use]
mod common;
mod zone_support;

use common::Rng;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashSet};
use std::hash::{Hash, Hasher};
use xtime::__internal as m;
use xtime::{
    ConversionAccuracy, DateObject, DateTime, DateTimeOptions, Disambiguation, Duration,
    DurationObject, DurationOptions, IanaZone, IsoFormat, IsoOptions, LocalResolution,
    NumberingSystem, SqlOptions, StartOfOptions, TimeZone, Unit, UnitSet, Zone,
};

const MAX_TS: i64 = 8_640_000_000_000_000;
const MAX_OFFSET_SECS: i32 = 100 * 3600 - 1;
const DAY_MS: i64 = 86_400_000;

/// 0001-01-01T00:00:00Z and 9999-12-31T23:59:59.999Z.
const YEAR_1: i64 = -62_135_596_800_000;
const YEAR_9999_END: i64 = 253_402_300_799_999;

fn scaled(divisor: usize) -> usize {
    (common::iters() / divisor).max(20)
}

const ZONES: &[&str] = &[
    "utc",
    "UTC+5:30",
    "UTC-9:45",
    "UTC+14",
    "UTC-12",
    "UTC+99:59",
    "UTC-99:59",
    "America/New_York",
    "Europe/Paris",
    "Europe/Dublin",
    "Asia/Kolkata",
    "Asia/Kathmandu",
    "Asia/Tehran",
    "Australia/Lord_Howe",
    "Pacific/Apia",
    "Pacific/Kiritimati",
    "Pacific/Chatham",
    "America/St_Johns",
    "America/Sao_Paulo",
    "Africa/Casablanca",
    "Africa/Monrovia",
    "Antarctica/Troll",
    "America/Caracas",
];

fn zones() -> Vec<TimeZone> {
    ZONES
        .iter()
        .filter_map(|spec| TimeZone::parse(spec).ok())
        .collect()
}

fn in_zone(zone: &TimeZone) -> DateTimeOptions {
    DateTimeOptions::new().zone(zone)
}

/// An instant, biased towards the places where things go wrong.
fn any_ts(rng: &mut Rng) -> i64 {
    match rng.below(10) {
        0 => rng.range_i64(-MAX_TS, MAX_TS),
        1 => MAX_TS - rng.range_i64(0, 400 * DAY_MS),
        2 => -MAX_TS + rng.range_i64(0, 400 * DAY_MS),
        3 => rng.range_i64(YEAR_1 - 800 * DAY_MS, YEAR_1 + 800 * DAY_MS),
        4 => rng.range_i64(-4_000_000_000_000, -2_000_000_000_000), // 1843 to 1906
        _ => rng.range_i64(-1_000_000_000_000, 4_102_444_800_000),  // 1938 to 2100
    }
}

/// An instant in the years 1 to 9999 whatever the zone.
fn common_era_ts(rng: &mut Rng) -> i64 {
    match rng.below(6) {
        0 => rng.range_i64(YEAR_1 + 5 * DAY_MS, YEAR_9999_END - 5 * DAY_MS),
        1 => rng.range_i64(YEAR_1 + 5 * DAY_MS, YEAR_1 + 40_000 * DAY_MS),
        _ => rng.range_i64(-2_000_000_000_000, 4_102_444_800_000),
    }
}

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn whole_minute_offset(dt: &DateTime) -> bool {
    dt.offset_seconds() % 60 == 0
}

/// `true` when the wall-clock time of `dt` occurs once in its zone.
fn unambiguous(dt: &DateTime) -> bool {
    dt.get_possible_offsets().len() == 1
}

// ---------------------------------------------------------------------
// Civil round trip
// ---------------------------------------------------------------------

#[test]
fn civil_round_trip_over_the_full_range() {
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for i in 0..common::iters() {
        let year = match rng.below(4) {
            0 => rng.range_i64(-400_000, 400_000),
            1 => rng.range_i64(-271_821, 275_760),
            2 => rng.range_i64(-5, 5) * 100 + rng.range_i64(-2, 2),
            _ => rng.range_i64(1582, 2400),
        };
        let month = rng.range_i64(1, 12) as u8;
        let last = m::days_in_month(year, i64::from(month)).unwrap() as u8;
        let day = match rng.below(4) {
            0 => 1,
            1 => last,
            _ => rng.range_i64(1, i64::from(last)) as u8,
        };
        let days = m::days_from_civil(year, month, day);
        assert_eq!(
            m::civil_from_days(days),
            (year, month, day),
            "seed {seed}, iteration {i}: day number {days}"
        );
        // Consecutive days differ by one.
        let (ny, nm, nd) = m::civil_from_days(days + 1);
        if (year, month, day) != (400_000, 12, 31) {
            assert_eq!(
                m::days_from_civil(ny, nm, nd),
                days + 1,
                "seed {seed}, iteration {i}"
            );
            let expected = if day < last {
                (year, month, day + 1)
            } else if month < 12 {
                (year, month + 1, 1)
            } else {
                (year + 1, 1, 1)
            };
            assert_eq!((ny, nm, nd), expected, "seed {seed}, iteration {i}");
        }
        // The weekday moves by one, the ordinal agrees with the day number.
        let weekday = m::day_of_week(year, month, day);
        assert_eq!(i64::from(weekday), (days + 3).rem_euclid(7) + 1);
        let ordinal = m::ordinal(year, month, day);
        assert_eq!(m::month_day_from_ordinal(year, ordinal), (month, day));
        assert_eq!(
            i64::from(ordinal),
            days - m::days_from_civil(year, 1, 1) + 1
        );
        // Week dates read back, for every week rule.
        let (min_days, start) = (rng.range_i64(1, 7) as u8, rng.range_i64(1, 7) as u8);
        let week = m::gregorian_to_week(year, month, day, min_days, start);
        assert!((1..=53).contains(&week.1) && (1..=7).contains(&week.2));
        assert!(week.1 <= i64::from(m::weeks_in_week_year(week.0, min_days, start)));
        if (-399_990..=399_990).contains(&year) {
            let (y, ord) = m::week_to_year_ordinal(week, min_days, start).unwrap();
            assert_eq!(
                (y, ord),
                (year, i64::from(ordinal)),
                "seed {seed}, iteration {i}: {year}-{month}-{day} with week rule ({min_days}, {start})"
            );
        }
    }
}

#[test]
fn local_milliseconds_round_trip() {
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for i in 0..common::iters() {
        let local = rng.range_i64(-MAX_TS - 360_000_000, MAX_TS + 360_000_000);
        let fields = m::civil_from_local_ms(local);
        assert_eq!(
            m::local_ms_from_raw(fields),
            Some(local),
            "seed {seed}, iteration {i}: {fields:?}"
        );
    }
}

// ---------------------------------------------------------------------
// Timestamp round trip
// ---------------------------------------------------------------------

#[test]
fn timestamp_round_trip() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    for i in 0..common::iters() {
        let ts = any_ts(&mut rng);
        let zone = rng.pick(&zones);
        let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone}");
        assert_eq!(dt.to_millis(), ts, "{context}");
        assert_eq!(dt.offset_seconds(), zone.offset_seconds(ts), "{context}");
        assert_eq!(dt.to_unix_integer(), ts.div_euclid(1000), "{context}");
        assert_eq!(dt.to_seconds(), ts as f64 / 1000.0, "{context}");
        // The fields are the UTC fields of the shifted instant.
        let local = ts + i64::from(dt.offset_seconds()) * 1000;
        let f = m::civil_from_local_ms(local);
        assert_eq!(
            [
                i64::from(dt.year()),
                i64::from(dt.month()),
                i64::from(dt.day()),
                i64::from(dt.hour()),
                i64::from(dt.minute()),
                i64::from(dt.second()),
                i64::from(dt.millisecond())
            ],
            f,
            "{context}"
        );
        // Seconds read back when they are exact in a float.
        if ts % 1000 == 0 {
            let back = DateTime::from_seconds_with((ts / 1000) as f64, &in_zone(zone)).unwrap();
            assert_eq!(back.to_millis(), ts, "{context}");
        }
        // The fields build the same instant, or its twin in an overlap.
        let rebuilt = DateTime::from_object_with(dt.to_object(), &in_zone(zone));
        match rebuilt {
            Ok(rebuilt) => {
                let twins: Vec<i64> = dt
                    .get_possible_offsets()
                    .iter()
                    .map(|d| d.to_millis())
                    .collect();
                assert!(twins.contains(&rebuilt.to_millis()), "{context}: {twins:?}");
                assert!(twins.contains(&ts), "{context}");
                if twins.len() == 1 {
                    assert_eq!(rebuilt.to_millis(), ts, "{context}");
                    assert!(rebuilt.equals(&dt), "{context}");
                } else {
                    // Creation picks the earlier instant.
                    assert_eq!(Some(&rebuilt.to_millis()), twins.iter().min(), "{context}");
                }
            }
            // One hundred hours from an end of the time line the local
            // time may be unreachable through the fields.
            Err(e) => assert!(ts.abs() > MAX_TS - 400_000_000, "{context}: {e}"),
        }
        // Moving to another zone and back changes nothing.
        let other = rng.pick(&zones);
        let moved = dt.to_zone(other);
        assert_eq!(moved.to_millis(), ts, "{context}");
        assert!(moved.to_zone(zone).equals(&dt), "{context}");
        assert_eq!(dt.to_utc().to_millis(), ts, "{context}");
        // SystemTime, where the platform can hold the instant.
        if let Ok(t) = dt.to_system_time() {
            assert_eq!(
                DateTime::from_system_time(t).unwrap().to_millis(),
                ts,
                "{context}"
            );
        }
    }
}

// ---------------------------------------------------------------------
// Text round trips
// ---------------------------------------------------------------------

#[test]
fn iso_round_trip() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    let keep = DateTimeOptions::new().set_zone(true);
    // A fixed offset of whole hours is written as `[Etc/GMT+12]`, which
    // needs the zone database to be read again.
    let bracketed = common::tz_available();
    for i in 0..common::iters() {
        let ts = any_ts(&mut rng);
        let zone = rng.pick(&zones);
        let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
        if !whole_minute_offset(&dt) {
            // ISO 8601 has no seconds in the offset.
            continue;
        }
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone}");

        // The default writer, `Display`, `to_json` and `FromStr`.
        let iso = dt.to_iso();
        let back = DateTime::from_iso_with(&iso, &keep)
            .unwrap_or_else(|e| panic!("{context}: {iso}: {e}"));
        assert_eq!(back.to_millis(), ts, "{context}: {iso}");
        assert_eq!(
            back.offset_seconds(),
            dt.offset_seconds(),
            "{context}: {iso}"
        );
        assert_eq!(dt.to_string(), iso);
        assert_eq!(dt.to_json(), iso);
        assert_eq!(
            iso.parse::<DateTime>().unwrap().to_millis(),
            ts,
            "{context}: {iso}"
        );
        assert_eq!(
            DateTime::from_iso(&iso).unwrap().to_millis(),
            ts,
            "{context}: {iso}"
        );

        // Every option that keeps the full precision.
        let options = IsoOptions::new()
            .format(*rng.pick(&[IsoFormat::Extended, IsoFormat::Basic]))
            .suppress_seconds(rng.coin())
            .suppress_milliseconds(rng.coin())
            .extended_zone(rng.coin() && bracketed);
        let text = dt.to_iso_with(&options).unwrap();
        let back = DateTime::from_iso_with(&text, &keep)
            .unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
        assert_eq!(back.to_millis(), ts, "{context}: {text}");
        assert_eq!(
            back.offset_seconds(),
            dt.offset_seconds(),
            "{context}: {text}"
        );

        // With the zone in brackets the zone itself comes back.
        if bracketed {
            let text = dt
                .to_iso_with(&IsoOptions::new().extended_zone(true))
                .unwrap();
            let back = DateTime::from_iso_with(&text, &keep)
                .unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
            assert_eq!(back.to_millis(), ts, "{context}: {text}");
            // (A fixed offset is written as `[Etc/GMT+12]` or `[+05:30]`
            // and comes back as that zone, as in Luxon.)
            if zone.as_iana().is_some() {
                assert_eq!(back.zone_name(), dt.zone_name(), "{context}: {text}");
                assert!(back.equals(&dt), "{context}: {text}");
            }
        }

        // Date and time written apart and joined again.
        let joined = format!("{}T{}", dt.to_iso_date(), dt.to_iso_time());
        assert_eq!(joined, iso, "{context}");

        // The week date names the same day (four-digit years: the writer
        // does not sign longer years, as in Luxon).
        if !(0..=9999).contains(&dt.week_year()) {
            continue;
        }
        let week = dt.to_iso_week_date();
        let back = DateTime::from_iso_with(&week, &in_zone(&TimeZone::UTC))
            .unwrap_or_else(|e| panic!("{context}: {week}: {e}"));
        assert_eq!(
            (back.year(), back.month(), back.day()),
            (dt.year(), dt.month(), dt.day()),
            "{context}: {week}"
        );
    }
}

/// The minimal case of a bug the property above found: in an overlap the
/// offset written next to the bracketed zone was ignored, so the later of
/// the two instants read back as the earlier one.
#[test]
fn iso_with_offset_and_zone_reads_back_in_an_overlap() {
    let _guard = common::fixed_ctx();
    tz_or_skip!();
    let keep = DateTimeOptions::new().set_zone(true);
    // Lord Howe Island, 27 March 2005: 02:00 +11:00 became 01:30 +10:30.
    let later = "2005-03-27T01:49:12.276+10:30[Australia/Lord_Howe]";
    let earlier = "2005-03-27T01:49:12.276+11:00[Australia/Lord_Howe]";
    let options = IsoOptions::new().extended_zone(true);
    for (text, ts) in [(later, 1_111_850_352_276), (earlier, 1_111_848_552_276)] {
        let dt = DateTime::from_iso_with(text, &keep).unwrap();
        assert_eq!(dt.to_millis(), ts, "{text}");
        assert_eq!(dt.to_iso_with(&options).unwrap(), text);
        // Also when the result is moved to another zone.
        let utc = DateTime::from_iso_with(text, &DateTimeOptions::new().zone("utc")).unwrap();
        assert_eq!(utc.to_millis(), ts, "{text}");
    }
    // An offset the zone does not have at that time is an error (RFC
    // 9557). With `strict_offset(false)` it is ignored, as in Luxon: the
    // zone decides, and the earlier instant is taken.
    let wrong = "2005-03-27T01:49:12.276+05:00[Australia/Lord_Howe]";
    let err = DateTime::from_iso_with(wrong, &keep).unwrap_err();
    assert_eq!(err.reason(), "offset mismatch");
    let keep_strict = keep.clone();
    let keep = keep.strict_offset(false);
    for (text, ts) in [(later, 1_111_850_352_276), (earlier, 1_111_848_552_276)] {
        // A right offset picks the instant in the lenient mode too.
        let dt = DateTime::from_iso_with(text, &keep).unwrap();
        assert_eq!(dt.to_millis(), ts, "{text}");
    }
    assert_eq!(
        DateTime::from_iso_with(wrong, &keep).unwrap().to_millis(),
        1_111_848_552_276
    );
    let plain = "2005-03-27T01:49:12.276[Australia/Lord_Howe]";
    assert_eq!(
        DateTime::from_iso_with(plain, &keep).unwrap().to_millis(),
        1_111_848_552_276
    );
    // The policies still apply when the offset does not settle it.
    let reject = keep.clone().disambiguation(Disambiguation::Reject);
    assert!(DateTime::from_iso_with(plain, &reject).is_err());
    assert!(DateTime::from_iso_with(wrong, &reject).is_err());
    assert_eq!(
        DateTime::from_iso_with(later, &reject).unwrap().to_millis(),
        1_111_850_352_276
    );
    let last = keep.clone().disambiguation(Disambiguation::Later);
    assert_eq!(
        DateTime::from_iso_with(earlier, &last).unwrap().to_millis(),
        1_111_848_552_276
    );
    assert_eq!(
        DateTime::from_iso_with(wrong, &last).unwrap().to_millis(),
        1_111_850_352_276
    );
    // Outside an overlap the lenient mode lets the zone win over the
    // offset; the default refuses the text.
    let text = "2016-05-25T09:24:15+05:30[Europe/Paris]";
    let paris = DateTime::from_iso_with(text, &keep).unwrap();
    assert_eq!(paris.to_iso(), "2016-05-25T09:24:15.000+02:00");
    assert!(DateTime::from_iso_with(text, &keep_strict).is_err());
    // `LuxonCompat` without an explicit choice is Luxon's rule: the offset
    // is ignored altogether, also in an overlap.
    let compat = keep_strict.disambiguation(Disambiguation::LuxonCompat);
    assert!(DateTime::from_iso_with(text, &compat).is_ok());
    assert!(DateTime::from_iso_with(wrong, &compat).is_ok());
}

/// Formats that lose nothing for the years 1 to 9999. (`x` and `X` are
/// output-only tokens, as in Luxon.)
const LOSSLESS_FORMATS: &[&str] = &[
    "yyyy-MM-dd'T'HH:mm:ss.SSSZZ",
    "yyyy-MM-dd HH:mm:ss.SSS ZZZ",
    "yyyy/M/d H:m:s.S Z",
    "MMMM d, yyyy h:mm:ss.SSS a ZZ",
    "EEEE, d LLL yyyy HH:mm:ss.SSS ZZ",
    "EEE dd MMM yyyy hh:mm:ss.SSS a ZZZ",
    "kkkk-'W'WW-E HH:mm:ss.SSS ZZ",
    "yyyy-ooo HH:mm:ss.SSS ZZ",
    "yyyy 'day' o 'at' H 'h' m 'm' s 's' S 'ms' ZZ",
    "d.M.yyyy HH.mm.ss,SSS ZZ",
    "yyyyMMdd'T'HHmmss.SSSZZZ",
];

#[test]
fn format_round_trip() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    let keep = DateTimeOptions::new().set_zone(true);
    for i in 0..common::iters() {
        let ts = common_era_ts(&mut rng);
        let zone = rng.pick(&zones);
        let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
        if !whole_minute_offset(&dt) {
            continue;
        }
        let fmt = *rng.pick(LOSSLESS_FORMATS);
        let text = dt.to_format(fmt);
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone} as {fmt:?} = {text:?}");
        let back = DateTime::from_format_with(&text, fmt, &keep)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        assert_eq!(back.to_millis(), ts, "{context}");
        if fmt.contains('Z') {
            assert_eq!(back.offset_seconds(), dt.offset_seconds(), "{context}");
        }
        // A prepared parser gives the same answer.
        if i % 16 == 0 {
            let parser = xtime::TokenParser::new(fmt, &xtime::LocaleOptions::new()).unwrap();
            let again = DateTime::from_format_parser(&text, &parser, &keep).unwrap();
            assert_eq!(again.to_millis(), ts, "{context}");
            let explain = DateTime::from_format_explain(&text, fmt, &keep);
            assert!(explain.error.is_none(), "{context}: {:?}", explain.error);
        }
    }
}

#[test]
fn format_round_trip_with_zone_names() {
    let _guard = common::fixed_ctx();
    tz_or_skip!();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones: Vec<TimeZone> = zones()
        .into_iter()
        .filter(|z| z.as_iana().is_some())
        .collect();
    let keep = DateTimeOptions::new().set_zone(true);
    for i in 0..scaled(2) {
        let ts = common_era_ts(&mut rng);
        let zone = rng.pick(&zones);
        let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
        let fmt = *rng.pick(&[
            "yyyy-MM-dd HH:mm:ss.SSS z",
            "z, d MMMM yyyy, HH:mm:ss.SSS",
            "yyyy-MM-dd'T'HH:mm:ss.SSS'['z']'",
        ]);
        let text = dt.to_format(fmt);
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone} = {text:?}");
        let back = DateTime::from_format_with(&text, fmt, &keep)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        assert_eq!(back.zone_name(), dt.zone_name(), "{context}");
        if unambiguous(&dt) {
            assert_eq!(back.to_millis(), ts, "{context}");
            assert!(back.equals(&dt), "{context}");
        } else {
            // The text does not say which of the two instants it was; the
            // earlier one is chosen.
            let twins: Vec<i64> = dt
                .get_possible_offsets()
                .iter()
                .map(|d| d.to_millis())
                .collect();
            assert_eq!(Some(&back.to_millis()), twins.iter().min(), "{context}");
        }
    }
}

#[test]
fn format_round_trip_in_every_locale_and_numbering_system() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let locales = [
        "en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id",
    ];
    let numberings = [
        NumberingSystem::Latn,
        NumberingSystem::Arab,
        NumberingSystem::Arabext,
        NumberingSystem::Beng,
        NumberingSystem::Deva,
        NumberingSystem::Fullwide,
        NumberingSystem::Hanidec,
        NumberingSystem::Thai,
        NumberingSystem::Tibt,
        NumberingSystem::Mong,
    ];
    let formats = [
        "d MMMM yyyy HH:mm:ss.SSS",
        "d LLLL yyyy HH:mm:ss.SSS",
        "EEEE d MMM yyyy H:m:s.S",
        "cccc d LLL yyyy H:m:s.S",
        "yyyy-MM-dd hh:mm:ss.SSS a",
        "yyyy-MM-dd'T'HH:mm:ss.SSS",
        "kkkk 'W'W E HH:mm:ss.SSS",
        "yyyy o HH mm ss SSS",
    ];
    for i in 0..scaled(2) {
        let ts = rng.range_i64(-2_000_000_000_000, 4_102_444_800_000);
        let tag = *rng.pick(&locales);
        if !xtime::Locale::is_available(tag) {
            continue;
        }
        let mut options = DateTimeOptions::new().zone("utc").locale(tag);
        if rng.coin() {
            options = options.numbering_system(*rng.pick(&numberings));
        }
        let dt = DateTime::from_millis_with(ts, &options).unwrap();
        let fmt = *rng.pick(&formats);
        // Luxon quirk, kept: in Japanese `to_format` writes a month name as
        // the bare number ("8") while the parser expects the name ("8月").
        if tag == "ja" && (fmt.contains("MMM") || fmt.contains("LLL")) {
            continue;
        }
        let text = dt.to_format(fmt);
        let context = format!("seed {seed}, iteration {i}: {ts} in {tag} as {fmt:?} = {text:?}");
        let back = DateTime::from_format_with(&text, fmt, &options)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        assert_eq!(back.to_millis(), ts, "{context}");
    }
}

#[test]
fn rfc2822_http_and_sql_round_trip() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    let keep = DateTimeOptions::new().set_zone(true);
    for i in 0..common::iters() {
        let zone = rng.pick(&zones);
        // The years 1000 to 9999: RFC 2822 and HTTP write four-digit years
        // and read fewer digits as an abbreviated year.
        let ts = match rng.below(4) {
            0 => rng.range_i64(-30_610_224_000_000 + 5 * DAY_MS, YEAR_9999_END - 5 * DAY_MS),
            _ => rng.range_i64(-2_000_000_000_000, 4_102_444_800_000),
        };
        let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
        if !whole_minute_offset(&dt) {
            continue;
        }
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone}");
        let whole_second = ts - ts.rem_euclid(1000);

        let text = dt.to_rfc2822();
        let back = DateTime::from_rfc2822_with(&text, &keep)
            .unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
        assert_eq!(back.to_millis(), whole_second, "{context}: {text}");
        assert_eq!(
            back.offset_seconds(),
            dt.offset_seconds(),
            "{context}: {text}"
        );

        let text = dt.to_http();
        let back = DateTime::from_http_with(&text, &keep)
            .unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
        assert_eq!(back.to_millis(), whole_second, "{context}: {text}");
        assert_eq!(back.offset_seconds(), 0, "{context}: {text}");

        // SQL keeps the milliseconds, and the years 1 to 9999.
        let ts = if rng.coin() {
            ts
        } else {
            common_era_ts(&mut rng)
        };
        let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
        if !whole_minute_offset(&dt) {
            continue;
        }
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone}");
        let text = dt.to_sql();
        let back = DateTime::from_sql_with(&text, &keep)
            .unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
        assert_eq!(back.to_millis(), ts, "{context}: {text}");
        assert_eq!(
            back.offset_seconds(),
            dt.offset_seconds(),
            "{context}: {text}"
        );
        assert_eq!(
            format!("{} {}", dt.to_sql_date(), dt.to_sql_time()),
            text,
            "{context}"
        );

        let no_space = SqlOptions {
            include_offset_space: false,
            ..SqlOptions::default()
        };
        let text = dt.to_sql_with(no_space);
        let back = DateTime::from_sql_with(&text, &keep)
            .unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
        assert_eq!(back.to_millis(), ts, "{context}: {text}");

        // With the zone name: exact when the wall time is not ambiguous.
        // (The SQL grammar reads IANA names only, as in Luxon.)
        if zone.as_iana().is_some() {
            let with_zone = SqlOptions {
                include_zone: true,
                ..SqlOptions::default()
            };
            let text = dt.to_sql_with(with_zone);
            let back = DateTime::from_sql_with(&text, &keep)
                .unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
            if unambiguous(&dt) {
                assert_eq!(back.to_millis(), ts, "{context}: {text}");
            }
            assert_eq!(back.zone_name(), dt.zone_name(), "{context}: {text}");
        }
    }
}

// ---------------------------------------------------------------------
// Zone consistency
// ---------------------------------------------------------------------

/// Checks the promises of a zone around one instant.
fn check_zone_at(zone: &TimeZone, ts: i64, context: &str) {
    let offset = zone.offset_seconds(ts);
    assert!(
        (-MAX_OFFSET_SECS..=MAX_OFFSET_SECS).contains(&offset),
        "{context}: offset {offset}"
    );
    let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
    assert_eq!(dt.to_millis(), ts, "{context}");
    assert_eq!(dt.offset_seconds(), offset, "{context}");

    // The wall time of a real instant always resolves, and to that instant.
    let local = ts + i64::from(offset) * 1000;
    let resolution = zone.resolve_local(local);
    let possible: Vec<(i64, i32)> = dt
        .get_possible_offsets()
        .iter()
        .map(|d| (d.to_millis(), d.offset_seconds()))
        .collect();
    match resolution {
        LocalResolution::Unique {
            ts: found,
            offset: found_offset,
        } => {
            assert_eq!((found, found_offset), (ts, offset), "{context}: unique");
            assert_eq!(possible, vec![(ts, offset)], "{context}: possible offsets");
        }
        LocalResolution::Ambiguous { earlier, later } => {
            assert!(earlier.0 < later.0, "{context}: {resolution:?}");
            assert!(
                earlier.1 > later.1,
                "{context}: the earlier instant has the larger offset"
            );
            assert!(
                (ts, offset) == earlier || (ts, offset) == later,
                "{context}: {resolution:?}"
            );
            assert_eq!(earlier.0 + i64::from(earlier.1) * 1000, local, "{context}");
            assert_eq!(later.0 + i64::from(later.1) * 1000, local, "{context}");
            if ts.abs() < MAX_TS - 400_000_000 {
                assert_eq!(
                    possible,
                    vec![earlier, later],
                    "{context}: possible offsets"
                );
            }
            // Creation follows the policy.
            let fields = dt.to_object();
            for (policy, expected) in [
                (Disambiguation::Earlier, Some(earlier.0)),
                (Disambiguation::Later, Some(later.0)),
                (Disambiguation::Reject, None),
            ] {
                let made =
                    DateTime::from_object_with(fields, &in_zone(zone).disambiguation(policy));
                assert_eq!(
                    made.ok().map(|d| d.to_millis()),
                    expected,
                    "{context}: {policy:?}"
                );
            }
        }
        LocalResolution::Gap { .. } => panic!("{context}: the wall time of an instant is in a gap"),
    }
    assert!(!dt.was_hole(), "{context}");
}

/// Instants where the offset of `zone` changes, between 1850 and 2100,
/// found by scanning and bisection through the public API only.
fn transitions(zone: &TimeZone) -> Vec<i64> {
    let from = -3_786_825_600_000_i64; // 1850
    let to = 4_102_444_800_000_i64; // 2100
    let step = 61 * DAY_MS;
    let mut found = Vec::new();
    let mut at = from;
    let mut offset = zone.offset_seconds(at);
    while at < to {
        let next = at + step;
        let next_offset = zone.offset_seconds(next);
        if next_offset != offset {
            // The last change inside the step.
            let (mut lo, mut hi) = (at, next);
            let lo_offset = offset;
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                if zone.offset_seconds(mid) == lo_offset {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            found.push(hi);
        }
        at = next;
        offset = next_offset;
    }
    found
}

#[cfg(feature = "embedded-tzdb")]
#[test]
fn zone_consistency_over_every_embedded_zone() {
    let _guard = common::fixed_ctx();
    tz_or_skip!();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let blob = zone_support::blob::read();
    let names: BTreeSet<&str> = blob.names.iter().map(|(name, _)| name.as_str()).collect();
    assert!(
        names.len() > 300,
        "the embedded database lists {} names",
        names.len()
    );
    let per_zone = (common::iters() / 400).max(20);
    let mut checked_transitions = 0usize;
    for name in &names {
        let iana = IanaZone::create(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(IanaZone::is_valid_zone(name), "{name}");
        let zone = TimeZone::parse(name).unwrap();
        if zone.as_iana().is_some() {
            assert_eq!(zone.name(), iana.name(), "{name}");
        }
        for i in 0..per_zone {
            let ts = match rng.below(4) {
                0 => rng.range_i64(-MAX_TS, MAX_TS),
                1 => *rng.pick(&[-MAX_TS, MAX_TS, 0, -1]),
                _ => rng.range_i64(-3_000_000_000_000, 4_102_444_800_000),
            };
            check_zone_at(
                &zone,
                ts,
                &format!("seed {seed}, {name}, iteration {i}, ts {ts}"),
            );
        }
        // Around every change of offset: the instants on both sides, and
        // the wall times that are skipped or repeated.
        for t in transitions(&zone) {
            checked_transitions += 1;
            let before = zone.offset_seconds(t - 1);
            let after = zone.offset_seconds(t);
            assert_ne!(before, after, "{name}: {t}");
            for delta in [
                -3_600_001, -1_800_000, -1000, -1, 0, 1, 1000, 1_799_999, 3_600_000,
            ] {
                check_zone_at(
                    &zone,
                    t + delta,
                    &format!("{name}, transition {t}{delta:+}"),
                );
            }
            let jump = i64::from(after - before) * 1000;
            if jump > 0 {
                // A gap: the wall times from `t + before` to `t + after`.
                let local = t + i64::from(before) * 1000 + jump / 2;
                match zone.resolve_local(local) {
                    LocalResolution::Gap {
                        offset_before,
                        offset_after,
                    } => {
                        assert_eq!(
                            (offset_before, offset_after),
                            (before, after),
                            "{name}: gap at {t}"
                        );
                    }
                    // Two changes close together can hide the gap.
                    other => assert!(jump.abs() < 86_400_000, "{name}: {t}: {other:?}"),
                }
                let fields = m::civil_from_local_ms(local);
                let mut obj = DateObject::ymd(fields[0], fields[1], fields[2])
                    .hms(fields[3], fields[4], fields[5]);
                obj.millisecond = Some(fields[6]);
                let made = DateTime::from_object_with(obj, &in_zone(&zone)).unwrap();
                if matches!(zone.resolve_local(local), LocalResolution::Gap { .. }) {
                    assert!(made.was_hole(), "{name}: gap at {t}");
                    // The time moves forward by the size of the gap.
                    assert_eq!(
                        made.to_millis(),
                        local - i64::from(before) * 1000,
                        "{name}: gap at {t}"
                    );
                    assert_eq!(made.offset_seconds(), after, "{name}: gap at {t}");
                    let rejected = DateTime::from_object_with(
                        obj,
                        &in_zone(&zone).disambiguation(Disambiguation::Reject),
                    );
                    assert!(rejected.is_err(), "{name}: gap at {t}");
                }
            }
        }
    }
    assert!(
        checked_transitions > 10_000,
        "only {checked_transitions} transitions found"
    );
}

/// A TZif file carries its rules twice: as a table and as a POSIX TZ
/// footer for the years after the table. The two must agree, also far in
/// the future.
#[cfg(feature = "embedded-tzdb")]
#[test]
fn tzif_table_agrees_with_the_posix_footer() {
    let _guard = common::fixed_ctx();
    tz_or_skip!();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let blob = zone_support::blob::read();
    let mut compared = 0usize;
    for (name, block) in &blob.names {
        let bytes = blob.blocks[*block];
        // The footer is the text between the last two newlines.
        let Some(end) = bytes.iter().rposition(|&b| b == b'\n') else {
            continue;
        };
        let Some(start) = bytes[..end].iter().rposition(|&b| b == b'\n') else {
            continue;
        };
        let Ok(footer) = std::str::from_utf8(&bytes[start + 1..end]) else {
            continue;
        };
        if footer.is_empty() {
            continue;
        }
        let rule = IanaZone::from_posix_tz(footer)
            .unwrap_or_else(|e| panic!("{name}: footer {footer:?}: {e}"));
        let zone = IanaZone::create(name).unwrap();
        for i in 0..20 {
            let ts = match rng.below(3) {
                0 => rng.range_i64(2_240_000_000_000, 16_000_000_000_000), // 2040 to 2477
                1 => rng.range_i64(2_240_000_000_000, MAX_TS),
                _ => MAX_TS - rng.range_i64(0, 800 * DAY_MS),
            };
            assert_eq!(
                zone.offset_seconds(ts),
                rule.offset_seconds(ts),
                "seed {seed}, {name}, iteration {i}: footer {footer:?} at {ts}"
            );
            compared += 1;
        }
    }
    assert!(compared > 5000, "only {compared} comparisons");
}

#[test]
fn posix_rules_are_consistent() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for tz in [
        "EST5EDT,M3.2.0,M11.1.0",
        "<+0330>-3:30<+0430>,J79/24,J263/24",
        "AEST-10AEDT,M10.1.0,M4.1.0/3",
        "<-03>3<-02>,M3.5.0/-2,M10.5.0/-1",
        "<+1030>-10:30<+11>-11,M10.1.0,M4.1.0",
        "IST-2IDT,M3.4.4/26,M10.5.0",
        "NZST-12NZDT,M9.5.0,M4.1.0/3",
        "CET-1CEST,M3.5.0,M10.5.0/3",
        "XXX3",
    ] {
        let zone = TimeZone::custom(std::sync::Arc::new(IanaZone::from_posix_tz(tz).unwrap()));
        for i in 0..scaled(40) {
            let ts = match rng.below(3) {
                0 => rng.range_i64(-MAX_TS, MAX_TS),
                _ => rng.range_i64(0, 4_102_444_800_000),
            };
            check_zone_at(
                &zone,
                ts,
                &format!("seed {seed}, {tz}, iteration {i}, ts {ts}"),
            );
        }
        for t in transitions(&zone).into_iter().take(60) {
            for delta in [-3_600_000, -1, 0, 1, 3_599_999] {
                check_zone_at(&zone, t + delta, &format!("{tz}, transition {t}{delta:+}"));
            }
        }
    }
}

// ---------------------------------------------------------------------
// Calendar math
// ---------------------------------------------------------------------

#[test]
fn plus_then_minus_is_within_one_month_end_clamp() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    for i in 0..common::iters() {
        let ts = rng.range_i64(-60_000_000_000_000, 200_000_000_000_000);
        let zone = rng.pick(&zones);
        let dt = DateTime::from_millis_with(ts, &in_zone(zone)).unwrap();
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone}");

        // Exact units: always an exact inverse.
        let exact = DurationObject::new()
            .hours(rng.range_i64(-100_000, 100_000) as f64)
            .minutes(rng.range_i64(-100_000, 100_000) as f64)
            .seconds(rng.range_i64(-100_000, 100_000) as f64)
            .milliseconds(rng.range_i64(-100_000, 100_000) as f64);
        let there = dt.plus(exact).unwrap();
        assert_eq!(
            there.minus(exact).unwrap().to_millis(),
            ts,
            "{context}: {exact:?}"
        );
        let expected = exact.hours.unwrap() * 3_600_000.0
            + exact.minutes.unwrap() * 60_000.0
            + exact.seconds.unwrap() * 1000.0
            + exact.milliseconds.unwrap();
        assert_eq!(
            there.to_millis() - ts,
            expected as i64,
            "{context}: {exact:?}"
        );

        // Days and weeks in a zone without changes: an exact inverse too.
        let days = rng.range_i64(-5000, 5000);
        let weeks = rng.range_i64(-500, 500);
        let utc = dt.to_utc();
        let moved = utc
            .plus(DurationObject::new().days(days as f64).weeks(weeks as f64))
            .unwrap();
        assert_eq!(
            moved.to_millis(),
            ts + (days + 7 * weeks) * DAY_MS,
            "{context}"
        );
        assert_eq!(
            moved
                .minus(DurationObject::new().days(days as f64).weeks(weeks as f64))
                .unwrap()
                .to_millis(),
            ts
        );

        // Months, quarters and years: back within one month-end clamp (at
        // most three days), plus at most one change of offset.
        let calendar = DurationObject::new()
            .years(rng.range_i64(-300, 300) as f64)
            .quarters(rng.range_i64(-8, 8) as f64)
            .months(rng.range_i64(-40, 40) as f64);
        let there = dt.plus(calendar).unwrap();
        let back = there.minus(calendar).unwrap();
        let slack = 3 * DAY_MS
            + if zone.is_universal() {
                0
            } else {
                2 * 3_600_000
            };
        let delta = ts - back.to_millis();
        assert!(
            (0..=slack).contains(&delta.abs()),
            "{context}: {calendar:?} came back {delta} ms away"
        );
        if zone.is_universal() {
            // The clamp only ever moves the day back, and keeps the time.
            assert!(
                delta >= 0 && delta % DAY_MS == 0,
                "{context}: {calendar:?}: {delta}"
            );
            assert!(there.day() <= dt.day(), "{context}");
            if dt.day() <= 28 {
                assert_eq!(delta, 0, "{context}: {calendar:?}");
                assert_eq!(there.day(), dt.day(), "{context}");
            }
            assert_eq!(
                (
                    there.hour(),
                    there.minute(),
                    there.second(),
                    there.millisecond()
                ),
                (dt.hour(), dt.minute(), dt.second(), dt.millisecond()),
                "{context}"
            );
        }
        // `minus` is `plus` of the negation.
        let d = Duration::from_object(calendar).unwrap();
        assert_eq!(
            dt.minus(&d).unwrap(),
            dt.plus(d.negate()).unwrap(),
            "{context}"
        );
    }
}

#[test]
fn start_of_and_end_of_bracket_the_value() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    let locales = ["en-US", "en-GB", "de", "ar-EG", "he-IL", "pt-BR"];
    for i in 0..common::iters() {
        let ts = match rng.below(8) {
            0 => any_ts(&mut rng).clamp(-MAX_TS + 800 * DAY_MS, MAX_TS - 800 * DAY_MS),
            _ => rng.range_i64(-3_000_000_000_000, 4_102_444_800_000),
        };
        let zone = rng.pick(&zones);
        let dt = DateTime::from_millis_with(ts, &in_zone(zone))
            .unwrap()
            .set_locale(rng.pick::<&str>(&locales));
        let unit = *rng.pick(&Unit::ALL);
        let options = StartOfOptions {
            use_locale_weeks: rng.coin(),
        };
        let context = format!("seed {seed}, iteration {i}: {ts} in {zone}, {unit}, {options:?}");
        let start = dt
            .start_of_with(unit, options)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        let end = dt
            .end_of_with(unit, options)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        assert!(
            start <= dt && dt <= end,
            "{context}: {start} <= {dt} <= {end}"
        );
        // Both are fixed points, and the whole span has the same start and
        // end. (Not where a boundary falls on a repeated wall time: there
        // the offset in force is kept, as in Luxon, so the boundary reached
        // from before and from after the change are two different
        // instants. Newfoundland changed its clocks at 00:01 for years.)
        if unambiguous(&start) && unambiguous(&end) && unambiguous(&end.plus(1).unwrap()) {
            assert_eq!(
                start.start_of_with(unit, options).unwrap(),
                start,
                "{context}"
            );
            assert_eq!(end.end_of_with(unit, options).unwrap(), end, "{context}");
            assert_eq!(
                end.start_of_with(unit, options).unwrap(),
                start,
                "{context}"
            );
            assert_eq!(start.end_of_with(unit, options).unwrap(), end, "{context}");
        }
        assert!(dt.has_same_with(&start, unit, options), "{context}");
        assert!(dt.has_same_with(&end, unit, options), "{context}");
        // One millisecond later a new span starts.
        let next = end.plus(1).unwrap();
        assert_eq!(
            next.start_of_with(unit, options).unwrap(),
            next,
            "{context}: next span"
        );
        assert!(!dt.has_same_with(&next, unit, options), "{context}");
        // The span is never longer than the longest unit of its kind.
        let longest = match unit {
            Unit::Year => 366 * DAY_MS + 2 * 3_600_000,
            Unit::Quarter => 92 * DAY_MS + 2 * 3_600_000,
            Unit::Month => 31 * DAY_MS + 2 * 3_600_000,
            Unit::Week => 7 * DAY_MS + 2 * 3_600_000,
            Unit::Day => DAY_MS + 2 * 3_600_000,
            Unit::Hour => 3_600_000,
            Unit::Minute => 60_000,
            Unit::Second => 1000,
            Unit::Millisecond => 1,
        };
        let length = end.to_millis() - start.to_millis() + 1;
        // Apia skipped a whole day once, and zones change their base
        // offset: allow a day either way for the calendar units.
        // An hour can be two hours long where clocks go back at a time that
        // is not on the hour: in Pacific/Chatham 03:45 becomes 02:45, so
        // the span from the first 02:00 to the second 02:59:59.999 also
        // holds the first 03:00 to 03:45 (found at iteration 54 809 of
        // seed 6840158756911710209; Luxon gives the same span).
        let tolerance = if unit.index_is_calendar() {
            DAY_MS + 3_600_000
        } else if unit == Unit::Hour {
            3_600_000
        } else {
            0
        };
        assert!(
            length <= longest + tolerance,
            "{context}: the span is {length} ms long"
        );
        if zone.is_universal() {
            let fields = start.to_object();
            assert_eq!(
                (
                    fields.hour,
                    fields.minute,
                    fields.second,
                    fields.millisecond
                ),
                match unit {
                    Unit::Hour => (Some(i64::from(dt.hour())), Some(0), Some(0), Some(0)),
                    Unit::Minute => (
                        Some(i64::from(dt.hour())),
                        Some(i64::from(dt.minute())),
                        Some(0),
                        Some(0)
                    ),
                    Unit::Second => (
                        Some(i64::from(dt.hour())),
                        Some(i64::from(dt.minute())),
                        Some(i64::from(dt.second())),
                        Some(0)
                    ),
                    Unit::Millisecond => (
                        Some(i64::from(dt.hour())),
                        Some(i64::from(dt.minute())),
                        Some(i64::from(dt.second())),
                        Some(i64::from(dt.millisecond()))
                    ),
                    _ => (Some(0), Some(0), Some(0), Some(0)),
                },
                "{context}"
            );
        }
    }
}

/// The minimal case of a bug the property above found. Kiritimati moved
/// across the date line by skipping 31 December 1994, so one year after
/// 1993-12-31 does not exist; Luxon's recipe for `endOf` then returned the
/// end of 1994 for a value in 1993.
#[test]
fn end_of_next_to_a_skipped_day() {
    let _guard = common::fixed_ctx();
    tz_or_skip!();
    let zone = DateTimeOptions::new().zone("Pacific/Kiritimati");
    let last_day = DateTime::from_iso_with("1993-12-31T23:59:59.999", &zone).unwrap();
    for unit in [Unit::Year, Unit::Quarter, Unit::Month, Unit::Day] {
        assert_eq!(
            last_day.end_of(unit).unwrap().to_iso(),
            "1993-12-31T23:59:59.999-10:00",
            "{unit}"
        );
    }
    let noon = DateTime::from_iso_with("1993-12-31T12:00:00", &zone).unwrap();
    assert_eq!(noon.end_of(Unit::Year).unwrap(), last_day);
    assert!(noon.has_same(&last_day, Unit::Year));
    // The year with the skipped day ends on the 30th, and the next year
    // starts one millisecond later, fourteen hours ahead of UTC.
    let in_1994 = DateTime::from_iso_with("1994-06-01T00:00:00", &zone).unwrap();
    let end = in_1994.end_of(Unit::Year).unwrap();
    assert_eq!(end.to_iso(), "1994-12-30T23:59:59.999-10:00");
    assert_eq!(end.end_of(Unit::Day).unwrap(), end);
    assert_eq!(end.end_of(Unit::Month).unwrap(), end);
    assert_eq!(
        end.plus(1).unwrap().to_iso(),
        "1995-01-01T00:00:00.000+14:00"
    );
    // Apia skipped 30 December 2011.
    let apia = DateTimeOptions::new().zone("Pacific/Apia");
    let before = DateTime::from_iso_with("2011-12-29T08:00:00", &apia).unwrap();
    assert_eq!(
        before.end_of(Unit::Day).unwrap().to_iso(),
        "2011-12-29T23:59:59.999-10:00"
    );
    assert_eq!(
        before.end_of(Unit::Year).unwrap().to_iso(),
        "2011-12-31T23:59:59.999+14:00"
    );
    let year_before = DateTime::from_iso_with("2010-12-30T08:00:00", &apia).unwrap();
    assert_eq!(
        year_before.end_of(Unit::Year).unwrap().to_iso(),
        "2010-12-31T23:59:59.999-10:00"
    );
}

trait CalendarUnit {
    fn index_is_calendar(&self) -> bool;
}

impl CalendarUnit for Unit {
    fn index_is_calendar(&self) -> bool {
        matches!(
            self,
            Unit::Year | Unit::Quarter | Unit::Month | Unit::Week | Unit::Day
        )
    }
}

#[test]
fn diff_then_plus_returns_the_later_value() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    for i in 0..common::iters() {
        let zone = rng.pick(&zones);
        let a = match rng.below(6) {
            0 => rng.range_i64(-60_000_000_000_000, 200_000_000_000_000),
            _ => rng.range_i64(-3_000_000_000_000, 4_102_444_800_000),
        };
        let b = match rng.below(4) {
            0 => a + rng.range_i64(-400 * DAY_MS, 400 * DAY_MS),
            1 => a + rng.range_i64(-3 * DAY_MS, 3 * DAY_MS),
            2 => rng.range_i64(-60_000_000_000_000, 200_000_000_000_000),
            _ => rng.range_i64(-3_000_000_000_000, 4_102_444_800_000),
        };
        let (earlier, later) = (a.min(b), a.max(b));
        let earlier = DateTime::from_millis_with(earlier, &in_zone(zone)).unwrap();
        let later = DateTime::from_millis_with(later, &in_zone(zone)).unwrap();
        // Any unit set that ends in milliseconds.
        let mut units = UnitSet::from(Unit::Millisecond);
        for unit in Unit::ALL {
            if rng.coin() {
                units = units.with(unit);
            }
        }
        let context = format!(
            "seed {seed}, iteration {i}: {} to {} in {zone}, units {units:?}",
            earlier.to_millis(),
            later.to_millis()
        );
        let d = later
            .diff(&earlier, units)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        for unit in Unit::ALL {
            let v = d.get(unit);
            assert!(
                v >= 0.0 && v.fract() == 0.0,
                "{context}: {unit} = {v} in {d:?}"
            );
            assert_eq!(d.has(unit), units.contains(unit), "{context}: {d:?}");
        }
        let reached = earlier
            .plus(&d)
            .unwrap_or_else(|e| panic!("{context}: {d:?}: {e}"));
        assert_eq!(reached.to_millis(), later.to_millis(), "{context}: {d:?}");
        // The other direction is the negation.
        let reverse = earlier.diff(&later, units).unwrap();
        assert_eq!(reverse, d.negate(), "{context}");
        // In milliseconds alone it is the plain difference.
        assert_eq!(
            later
                .diff(&earlier, Unit::Millisecond)
                .unwrap()
                .milliseconds(),
            (later.to_millis() - earlier.to_millis()) as f64,
            "{context}"
        );
        assert_eq!(
            later.diff_millis(&earlier).to_millis(),
            (later.to_millis() - earlier.to_millis()) as f64
        );
        assert_eq!(
            (&later - &earlier).to_millis(),
            (later.to_millis() - earlier.to_millis()) as f64
        );
    }
}

#[test]
fn set_and_get_agree() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for i in 0..common::iters() {
        let ts = rng.range_i64(-60_000_000_000_000, 200_000_000_000_000);
        let dt = DateTime::from_millis_with(ts, &in_zone(&TimeZone::UTC)).unwrap();
        let context = format!("seed {seed}, iteration {i}: {ts}");
        // Setting what is already there changes nothing.
        assert_eq!(dt.set(dt.to_object()).unwrap(), dt, "{context}");
        assert_eq!(dt.set_checked(dt.to_object()).unwrap(), dt, "{context}");
        let by_week = DateObject::new()
            .week_year(i64::from(dt.week_year()))
            .week_number(i64::from(dt.week_number()))
            .weekday(i64::from(dt.weekday()));
        assert_eq!(dt.set(by_week).unwrap(), dt, "{context}: {by_week:?}");
        let by_ordinal = DateObject::new()
            .year(i64::from(dt.year()))
            .ordinal(i64::from(dt.ordinal()));
        assert_eq!(dt.set(by_ordinal).unwrap(), dt, "{context}: {by_ordinal:?}");
        let by_local_week = DateObject::new()
            .local_week_year(i64::from(dt.local_week_year()))
            .local_week_number(i64::from(dt.local_week_number()))
            .local_weekday(i64::from(dt.local_weekday()));
        assert_eq!(
            dt.set(by_local_week).unwrap(),
            dt,
            "{context}: {by_local_week:?}"
        );
        // The same through the constructors.
        let opts = in_zone(&TimeZone::UTC);
        let mut week_obj = by_week.hms(
            i64::from(dt.hour()),
            i64::from(dt.minute()),
            i64::from(dt.second()),
        );
        week_obj.millisecond = Some(i64::from(dt.millisecond()));
        assert_eq!(
            DateTime::from_object_with(week_obj, &opts).unwrap(),
            dt,
            "{context}"
        );
        // A valid field value is what the getter then returns.
        let month = rng.range_i64(1, 12);
        let hour = rng.range_i64(0, 23);
        let changed = dt.set(DateObject::new().month(month).hour(hour)).unwrap();
        assert_eq!(
            (i64::from(changed.month()), i64::from(changed.hour())),
            (month, hour),
            "{context}"
        );
        assert_eq!(changed.year(), dt.year(), "{context}");
        assert!(changed.day() <= dt.day(), "{context}");
        // Rollover in `set` equals the same amount in `plus`.
        let extra = rng.range_i64(0, 500);
        let rolled = dt
            .set(DateObject::new().hour(i64::from(dt.hour()) + extra))
            .unwrap();
        assert_eq!(
            rolled,
            dt.plus(DurationObject::new().hours(extra as f64)).unwrap(),
            "{context}"
        );
        assert!(
            dt.set_checked(DateObject::new().hour(24 + extra)).is_err(),
            "{context}"
        );
    }
}

// ---------------------------------------------------------------------
// Duration
// ---------------------------------------------------------------------

fn integer_duration(rng: &mut Rng, accuracy: ConversionAccuracy) -> Duration {
    let mut obj = DurationObject::new();
    let v = |rng: &mut Rng, span: i64| -> Option<f64> {
        (rng.below(3) != 0).then(|| rng.range_i64(-span, span) as f64)
    };
    obj.years = v(rng, 500);
    obj.quarters = v(rng, 50);
    obj.months = v(rng, 500);
    obj.weeks = v(rng, 5000);
    obj.days = v(rng, 50_000);
    obj.hours = v(rng, 500_000);
    obj.minutes = v(rng, 5_000_000);
    obj.seconds = v(rng, 50_000_000);
    obj.milliseconds = v(rng, 5_000_000_000);
    Duration::from_object_with(obj, &DurationOptions::new().conversion_accuracy(accuracy)).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn duration_shifts_preserve_the_length() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for i in 0..common::iters() {
        let accuracy = *rng.pick(&[ConversionAccuracy::Casual, ConversionAccuracy::Longterm]);
        // Weeks and smaller: the part of Luxon's tables that is consistent.
        // (A casual year is 365 days but also 52 weeks and 12 months of 30
        // days, so a shift across those units changes the length by
        // design.)
        let whole = integer_duration(&mut rng, accuracy);
        let mut obj = whole.to_object();
        (obj.years, obj.quarters, obj.months) = (None, None, None);
        let options = DurationOptions::new().conversion_accuracy(accuracy);
        let d = Duration::from_object_with(obj, &options).unwrap();
        let millis = d.to_millis();
        let context = format!("seed {seed}, iteration {i}: {d:?}");
        let small = [
            Unit::Week,
            Unit::Day,
            Unit::Hour,
            Unit::Minute,
            Unit::Second,
            Unit::Millisecond,
        ];
        let mut units = UnitSet::EMPTY;
        for unit in small {
            if rng.below(3) == 0 {
                units = units.with(unit);
            }
        }
        if !units.is_empty() {
            let shifted = d.shift_to(units);
            assert!(
                close(shifted.to_millis(), millis),
                "{context}: shift_to({units:?}) = {shifted:?}"
            );
            for unit in Unit::ALL {
                assert_eq!(
                    shifted.has(unit),
                    units.contains(unit),
                    "{context}: {shifted:?}"
                );
            }
        }
        for (name, other) in [
            ("normalize", d.normalize()),
            ("remove_zeros", d.remove_zeros()),
        ] {
            assert!(
                close(other.to_millis(), millis),
                "{context}: {name} = {other:?} is {} ms, not {millis}",
                other.to_millis()
            );
        }
        // With the calendar units too, the result still has the same units
        // and finite values.
        for other in [whole.normalize(), whole.rescale(), whole.shift_to_all()] {
            for unit in Unit::ALL {
                assert!(other.get(unit).is_finite(), "{context}: {other:?}");
            }
        }
        for unit in Unit::ALL {
            assert_eq!(whole.normalize().has(unit), whole.has(unit), "{context}");
        }
        // Normalizing twice changes nothing more.
        let normal = d.normalize();
        assert_eq!(normal.normalize(), normal, "{context}");
        // After normalizing, every unit has the sign of the whole.
        let sign = millis.signum();
        for unit in Unit::ALL {
            let v = normal.get(unit);
            assert!(
                v == 0.0 || v.signum() == sign,
                "{context}: normalize = {normal:?}"
            );
        }
        for unit in small {
            let ratio = d.matrix().ratio(unit, Unit::Millisecond).unwrap_or(1.0);
            assert!(
                close(d.as_unit(unit) * ratio, millis),
                "{context}: as_unit({unit})"
            );
        }
    }
}

#[test]
fn duration_algebra() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for i in 0..common::iters() {
        let d = integer_duration(&mut rng, ConversionAccuracy::Casual);
        let e = integer_duration(&mut rng, ConversionAccuracy::Casual);
        let context = format!("seed {seed}, iteration {i}: {d:?} and {e:?}");
        assert_eq!(d.negate().negate(), d, "{context}");
        assert!(d.negate().negate().equals(&d), "{context}");
        assert_eq!(-(-d.clone()), d, "{context}");
        assert_eq!(d.negate().to_millis(), -d.to_millis(), "{context}");
        let sum = d.plus(&e).unwrap();
        assert_eq!(sum.minus(&e).unwrap(), d, "{context}");
        assert_eq!(sum, e.plus(&d).unwrap(), "{context}");
        assert_eq!((d.clone() + e.clone()).unwrap(), sum, "{context}");
        assert_eq!((sum.clone() - e.clone()).unwrap(), d, "{context}");
        assert_eq!(d.minus(&d).unwrap().to_millis(), 0.0, "{context}");
        assert_eq!(
            Duration::from_object(d.to_object()).unwrap(),
            d,
            "{context}"
        );
        assert!(
            Duration::from_object(d.to_object()).unwrap().equals(&d),
            "{context}"
        );
        assert_eq!(d.map_units(|v, _| v).unwrap(), d, "{context}");
        assert_eq!(d.map_units(|v, _| -v).unwrap(), d.negate(), "{context}");
        assert_eq!(d.set(d.to_object()).unwrap(), d, "{context}");
        for unit in Unit::ALL {
            assert_eq!(
                sum.get(unit),
                d.get(unit) + e.get(unit),
                "{context}: {unit}"
            );
        }
    }
}

#[test]
fn duration_iso_round_trip() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for i in 0..common::iters() {
        // ISO 8601 has no quarters, and one sign for seconds and
        // milliseconds together.
        let mut obj = DurationObject::new();
        let v = |rng: &mut Rng, span: i64| -> Option<f64> {
            (rng.below(3) != 0).then(|| rng.range_i64(-span, span) as f64)
        };
        obj.years = v(&mut rng, 100_000);
        obj.months = v(&mut rng, 100_000);
        obj.weeks = v(&mut rng, 100_000);
        obj.days = v(&mut rng, 1_000_000);
        obj.hours = v(&mut rng, 1_000_000);
        obj.minutes = v(&mut rng, 100_000_000);
        match rng.below(4) {
            0 => {}
            1 => obj.seconds = v(&mut rng, 1_000_000_000),
            2 => obj.milliseconds = Some(rng.range_i64(-999, 999) as f64),
            _ => {
                let sign = if rng.coin() { 1.0 } else { -1.0 };
                obj.seconds = Some(sign * rng.range_i64(0, 1_000_000) as f64);
                obj.milliseconds = Some(sign * rng.range_i64(0, 999) as f64);
            }
        }
        let d = Duration::from_object(obj).unwrap();
        let iso = d.to_iso();
        let context = format!("seed {seed}, iteration {i}: {d:?} = {iso}");
        let back = Duration::from_iso(&iso).unwrap_or_else(|e| panic!("{context}: {e}"));
        assert_eq!(back, d, "{context}");
        assert_eq!(back.to_iso(), iso, "{context}");
        assert_eq!(iso.parse::<Duration>().unwrap(), d, "{context}");
        assert_eq!(d.to_string(), iso);
        assert_eq!(d.to_json(), iso);

        // The time form, for lengths under one day.
        let time = Duration::from_object(
            DurationObject::new()
                .hours(rng.range_i64(0, 23) as f64)
                .minutes(rng.range_i64(0, 59) as f64)
                .seconds(rng.range_i64(0, 59) as f64)
                .milliseconds(rng.range_i64(0, 999) as f64),
        )
        .unwrap();
        let text = time
            .to_iso_time()
            .unwrap_or_else(|| panic!("{context}: {time:?} has no time form"));
        let back =
            Duration::from_iso_time(&text).unwrap_or_else(|e| panic!("{context}: {text}: {e}"));
        assert_eq!(back.to_millis(), time.to_millis(), "{context}: {text}");
    }
}

#[test]
fn duration_format_round_trip() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for i in 0..scaled(2) {
        let ms = rng.range_i64(0, 400 * DAY_MS);
        let d = Duration::from_millis(ms);
        let text = d.to_format("d hh mm ss SSS");
        let parts: Vec<i64> = text.split(' ').map(|p| p.parse().unwrap()).collect();
        let total =
            (((parts[0] * 24 + parts[1]) * 60 + parts[2]) * 60 + parts[3]) * 1000 + parts[4];
        assert_eq!(total, ms, "seed {seed}, iteration {i}: {text}");
        assert!(
            parts[1] < 24 && parts[2] < 60 && parts[3] < 60 && parts[4] < 1000,
            "{text}"
        );
        assert_eq!(d.to_format("S"), ms.to_string());
        // The same through `shift_to`.
        let shifted =
            d.shift_to(Unit::Day | Unit::Hour | Unit::Minute | Unit::Second | Unit::Millisecond);
        assert_eq!(
            [
                shifted.days(),
                shifted.hours(),
                shifted.minutes(),
                shifted.seconds(),
                shifted.milliseconds()
            ],
            [
                parts[0] as f64,
                parts[1] as f64,
                parts[2] as f64,
                parts[3] as f64,
                parts[4] as f64
            ],
            "seed {seed}, iteration {i}"
        );
        // std::time::Duration round trip.
        let std_d = std::time::Duration::from_millis(ms as u64);
        assert_eq!(Duration::from(std_d).to_millis(), ms as f64);
        assert_eq!(std::time::Duration::try_from(&d).unwrap(), std_d);
    }
}

// ---------------------------------------------------------------------
// Ordering, equality, hashing
// ---------------------------------------------------------------------

#[test]
fn ord_eq_and_hash_are_consistent() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = zones();
    let locales = ["en-US", "fr", "ja", "en-GB"];
    let mut pool: Vec<DateTime> = Vec::new();
    for i in 0..common::iters() {
        // A small range of instants, so that equal instants in different
        // zones and locales are common.
        let ts = match rng.below(3) {
            0 => rng.range_i64(-5, 5),
            1 => rng.range_i64(-MAX_TS, MAX_TS),
            _ => 1_600_000_000_000 + rng.range_i64(-3, 3) * 3_600_000,
        };
        let a = DateTime::from_millis_with(ts, &in_zone(rng.pick(&zones)))
            .unwrap()
            .set_locale(rng.pick::<&str>(&locales));
        let other_ts = if rng.coin() {
            ts
        } else {
            ts + rng.range_i64(-2, 2)
        };
        let other_ts = other_ts.clamp(-MAX_TS, MAX_TS);
        let b = DateTime::from_millis_with(other_ts, &in_zone(rng.pick(&zones)))
            .unwrap()
            .set_locale(rng.pick::<&str>(&locales));
        let context = format!("seed {seed}, iteration {i}: {a:?} and {b:?}");
        assert_eq!(a.cmp(&b), ts.cmp(&other_ts), "{context}");
        assert_eq!(a.partial_cmp(&b), Some(ts.cmp(&other_ts)), "{context}");
        assert_eq!(a == b, ts == other_ts, "{context}");
        assert_eq!(a < b, ts < other_ts, "{context}");
        assert_eq!(a >= b, ts >= other_ts, "{context}");
        if a == b {
            assert_eq!(
                hash_of(&a),
                hash_of(&b),
                "{context}: equal values must hash alike"
            );
        }
        // Luxon's strict equality implies `==`, not the other way round.
        if a.equals(&b) {
            assert_eq!(a, b, "{context}");
            assert_eq!(a.zone_name(), b.zone_name(), "{context}");
            assert_eq!(a.locale(), b.locale(), "{context}");
        }
        assert!(a.equals(&a.clone()), "{context}");
        assert_eq!(a.equals(&b), b.equals(&a), "{context}");
        // The operators agree with the instants.
        assert_eq!(
            *DateTime::min(&[a.clone(), b.clone()]).unwrap(),
            if ts <= other_ts { a.clone() } else { b.clone() }
        );
        assert_eq!(
            *DateTime::max(&[a.clone(), b.clone()]).unwrap(),
            if ts >= other_ts { a.clone() } else { b.clone() }
        );
        if pool.len() < 2000 {
            pool.push(a);
            pool.push(b);
        }
    }
    // Sorting orders by instant, and a hash set keeps one value per instant.
    let mut sorted = pool.clone();
    sorted.sort();
    assert!(
        sorted
            .windows(2)
            .all(|w| w[0].to_millis() <= w[1].to_millis())
    );
    let distinct: HashSet<DateTime> = pool.iter().cloned().collect();
    let instants: HashSet<i64> = pool.iter().map(|d| d.to_millis()).collect();
    assert_eq!(distinct.len(), instants.len());
    let ordered: BTreeSet<DateTime> = pool.iter().cloned().collect();
    assert_eq!(ordered.len(), instants.len());
    assert_eq!(
        DateTime::min(&pool).unwrap().to_millis(),
        *instants.iter().min().unwrap()
    );
    assert_eq!(
        DateTime::max(&pool).unwrap().to_millis(),
        *instants.iter().max().unwrap()
    );
}

#[test]
fn duration_and_unit_set_equality() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    for _ in 0..scaled(4) {
        let d = integer_duration(&mut rng, ConversionAccuracy::Casual);
        // `==` treats a missing unit as zero; `equals` is Luxon's check.
        let mut obj = d.to_object();
        let mut padded = false;
        for (slot, _) in [
            (&mut obj.years, 0),
            (&mut obj.quarters, 1),
            (&mut obj.months, 2),
            (&mut obj.weeks, 3),
            (&mut obj.days, 4),
        ] {
            if slot.is_none() {
                *slot = Some(0.0);
                padded = true;
            }
        }
        let with_zeros = Duration::from_object(obj).unwrap();
        assert_eq!(with_zeros, d);
        assert_eq!(with_zeros.to_millis(), d.to_millis());
        if padded {
            assert_eq!(with_zeros.remove_zeros(), d.remove_zeros());
        }
        // Unit sets behave as sets.
        let mut set = UnitSet::EMPTY;
        let mut model = BTreeSet::new();
        for _ in 0..rng.below(12) {
            let unit = *rng.pick(&Unit::ALL);
            set = set | unit;
            model.insert(unit.plural());
        }
        let listed: BTreeSet<&str> = set.iter().map(|u| u.plural()).collect();
        assert_eq!(listed, model);
        assert_eq!(set.is_empty(), model.is_empty());
        assert_eq!(set | set, set);
        assert_eq!(hash_of(&set), hash_of(&(set | UnitSet::EMPTY)));
    }
}
