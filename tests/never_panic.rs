// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Never-panic tests (proposal section 9.5).
//!
//! Every public text and numeric entry point is driven with generated
//! input from the fixed-seed generator: random Unicode text, mutations of
//! valid samples, grammar-aware strings with extreme numbers, and inputs
//! at, below and above each cap of `src/limits.rs`.
//!
//! The only assertions are facts that hold for any input: the call
//! returns, and a value that was built upholds the invariants of the
//! crate (the instant and the offset are in range, `to_iso` reads back).
//!
//! `XTIME_TEST_ITERS` scales the loops and `XTIME_TEST_SEED` changes the
//! seed; a failure prints both with the input that caused it.

#[macro_use]
mod common;
mod zone_support;

use common::Rng;
use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration as StdDuration, Instant, SystemTime, UNIX_EPOCH};
use xtime::{
    Calendar, ConversionAccuracy, ConversionMatrix, DateField, DateObject, DateTime,
    DateTimeOptions, DiffOptions, Disambiguation, Duration, DurationFormatOptions, DurationObject,
    DurationOptions, FixedOffsetZone, FormatOptions, FormatOverrides, HourCycle, HumanOptions,
    IanaZone, Info, Interval, IsoFormat, IsoOptions, LeapSecondPolicy, ListStyle, Locale,
    LocaleOptions, MonthWidth, NumWidth, NumberingSystem, OffsetNameFormat, OffsetStyle,
    PluralCategory, PluralRule, RelativeOptions, RelativeStyle, Rounding, Settings,
    SettingsOverride, SignMode, SqlOptions, StartOfOptions, TextWidth, TimeZone, TokenParser,
    TzSource, Unit, UnitDisplay, UnitSet, WeekSettings, Zone, ZoneKind, ZoneNameWidth,
};

// The caps of `src/limits.rs`, repeated here on purpose: a silent change of
// a cap must be noticed by a test.
const MAX_TS: i64 = 8_640_000_000_000_000;
const MAX_OFFSET_SECS: i32 = 100 * 3600 - 1;
const MAX_TEXT_INPUT: usize = 1024;
const MAX_INTERVAL_INPUT: usize = 2 * MAX_TEXT_INPUT + 1;
const MAX_FORMAT_INPUT: usize = 2048;
const MAX_FORMAT_STRING: usize = 1024;
const MAX_PARSE_TOKENS: usize = 256;
const MAX_ZONE_NAME: usize = 255;
const MAX_LOCALE_TAG: usize = 64;
const MAX_TZIF_FILE: usize = 1 << 20;
const MAX_ERROR_ECHO: usize = 120;

// ---------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------

/// Runs one call. A panic is reported with the seed, the iteration and the
/// input, so that it can be replayed.
#[track_caller]
fn run<T>(what: &str, seed: u64, iteration: usize, input: &dyn Debug, f: impl FnOnce() -> T) -> T {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(value) => value,
        Err(payload) => {
            let message = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_else(|| "<no message>".to_string());
            panic!("{what} panicked (seed {seed}, iteration {iteration}) for {input:?}: {message}");
        }
    }
}

/// Marks a panic that a test raises on purpose inside user code (a clock,
/// a zone, a callback).
const EXPECTED: &str = "expected-panic";

/// Keeps the test output readable: panics raised on purpose are not
/// printed. Installed once; every other panic goes to the default hook.
fn quiet_expected_panics() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let payload = info.payload();
            let message = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("");
            if !message.contains(EXPECTED) {
                default(info);
            }
        }));
    });
}

fn scaled(divisor: usize) -> usize {
    (common::iters() / divisor).max(20)
}

/// The invariants of every `DateTime` that exists.
#[track_caller]
fn check_dt(dt: &DateTime) {
    let ts = dt.to_millis();
    assert!(
        (-MAX_TS..=MAX_TS).contains(&ts),
        "instant {ts} out of range"
    );
    let offset = dt.offset_seconds();
    assert!(
        (-MAX_OFFSET_SECS..=MAX_OFFSET_SECS).contains(&offset),
        "offset {offset} out of range"
    );
    assert!((i64::from(dt.offset()) * 60 - i64::from(offset)).abs() < 60);
    assert!((1..=12).contains(&dt.month()), "month {}", dt.month());
    assert!((1..=31).contains(&dt.day()), "day {}", dt.day());
    assert!(dt.hour() < 24 && dt.minute() < 60 && dt.second() < 60);
    assert!(dt.millisecond() < 1000);
    assert!((1..=7).contains(&dt.weekday()));
    assert!((1..=366).contains(&dt.ordinal()));
    assert!((1..=53).contains(&dt.week_number()));
    assert!((1..=4).contains(&dt.quarter()));

    // `to_iso` reads back. The text carries the offset in whole minutes, so
    // a zone with seconds in its offset comes back within one minute, and
    // such a value may leave the range at the two ends of the time line.
    let iso = dt.to_iso();
    // The locale is given so that a default locale with an unsupported
    // calendar (which makes every parser fail by design) does not matter.
    let read_options = DateTimeOptions::new().set_zone(true).locale("en-US");
    let back = DateTime::from_iso_with(&iso, &read_options);
    let whole_minutes = offset % 60 == 0;
    match back {
        Ok(back) => {
            let delta = (back.to_millis() - ts).abs();
            let limit = if whole_minutes { 0 } else { 59_999 };
            assert!(
                delta <= limit,
                "{iso} read back {delta} ms away (ts {ts}, offset {offset})"
            );
        }
        Err(e) => {
            assert!(
                !whole_minutes && ts.abs() > MAX_TS - 60_000,
                "{iso} does not read back: {e} (ts {ts}, offset {offset})"
            );
        }
    }
}

#[track_caller]
fn check_result(r: &xtime::Result<DateTime>) {
    match r {
        Ok(dt) => check_dt(dt),
        Err(e) => check_error(e),
    }
}

/// An error never repeats more than a bounded piece of the input and never
/// carries a raw control character.
#[track_caller]
fn check_error(e: &xtime::Error) {
    let text = e.to_string();
    let _ = e.kind();
    let reason = e.reason().into_owned();
    let explanation = e.explanation().unwrap_or_default();
    for s in [&text, &reason, &explanation] {
        // Two echoes of 120 characters, each character at most 10 bytes
        // when escaped, plus fixed wording.
        assert!(s.len() <= 4 * 10 * MAX_ERROR_ECHO + 512, "error too long");
        assert!(
            !s.chars().any(|c| c.is_control()),
            "control character in the error {s:?}"
        );
    }
}

fn check_duration(d: &Duration) {
    for unit in Unit::ALL {
        assert!(d.get(unit).is_finite(), "{unit} is not finite in {d:?}");
    }
}

fn check_interval(i: &Interval) {
    check_dt(i.start());
    check_dt(i.end());
    assert!(i.start() <= i.end(), "interval ends before it starts");
}

// ---------------------------------------------------------------------
// Generators
// ---------------------------------------------------------------------

/// Characters that parsers tend to get wrong.
const NASTY: &[char] = &[
    '\0',
    '\u{1}',
    '\t',
    '\n',
    '\r',
    ' ',
    '\u{7f}',
    '\u{85}',
    '\u{a0}',
    '\u{301}',    // combining acute
    '\u{308}',    // combining diaeresis
    '\u{200b}',   // zero width space
    '\u{200d}',   // zero width joiner
    '\u{200e}',   // left-to-right mark
    '\u{200f}',   // right-to-left mark
    '\u{202e}',   // right-to-left override
    '\u{202f}',   // narrow no-break space
    '\u{2028}',   // line separator
    '\u{2212}',   // minus sign
    '\u{61c}',    // Arabic letter mark
    '\u{feff}',   // byte order mark
    '\u{fffd}',   // replacement character
    '\u{10ffff}', // last code point
    '\u{1f600}',  // an emoji
    '\u{1d7d8}',  // mathematical double-struck zero
    '٣',
    '۴',
    '५',
    '７',
    '三',
    '〇',
    '๔',
    '᠕',
    'İ',
    'ı',
    'ß',
    'ǆ',
    'K', // Kelvin sign: lower-cases to an ASCII k
    'ſ',
    'é',
    'я',
    '月',
    '午',
];

const ASCII: &str =
    "0123456789 :-+.,/TZWPtzw[]()'\"{}_YMDHSyMdLEcaqokxXZzuSGhHmsntTfFDWeEiI\\%$#@!~*?=<>|&;^`";

fn alphabet() -> Vec<char> {
    ASCII.chars().chain(NASTY.iter().copied()).collect()
}

const DIGIT_SETS: [&str; 6] = [
    "0123456789",
    "٠١٢٣٤٥٦٧٨٩",
    "०१२३४५६७८९",
    "０１２３４５６７８９",
    "〇一二三四五六七八九",
    "๐๑๒๓๔๕๖๗๘๙",
];

/// Valid samples of every text grammar of the crate.
const SAMPLES: &[&str] = &[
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
    "P1Y2M3W4DT5H6M7.008S",
    "P-1Y-2M",
    "-P3DT4H",
    "PT0.000001S",
    "P5W",
    "PT36H",
    "T12:30:45.123",
    "12:30",
    "-01:02:03,5",
    "2007-03-01T13:00:00Z/2008-05-11T15:30:00Z",
    "2007-03-01T13:00:00Z/P1Y2M10DT2H30M",
    "P1Y2M10DT2H30M/2008-05-11T15:30:00Z",
    "2007-03-01/15",
    "America/New_York",
    "Europe/Paris",
    "UTC+5:30",
    "utc-12",
    "local",
    "system",
    "default",
    "Etc/GMT+12",
    "EST5EDT,M3.2.0,M11.1.0",
    "<+0330>-3:30<+0430>,J79/24,J263/24",
    "AEST-10AEDT,M10.1.0,M4.1.0/3",
    "<-03>3<-02>,M3.5.0/-2,M10.5.0/-1",
    "CET-1CEST,M3.5.0,M10.5.0/3",
    "en-US",
    "en-GB-u-ca-buddhist-nu-thai",
    "ja-JP-u-ca-japanese",
    "de-x-private",
    "zh-Hant-TW",
    "milliseconds",
    "year",
    "weekNumber",
    "localWeekYear",
    "",
    " ",
];

const FORMATS: &[&str] = &[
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
    "ZZZH",
    "z z z",
    "D",
    "DD",
    "DDD",
    "DDDD",
    "t",
    "tt",
    "ttt",
    "tttt",
    "T",
    "TT",
    "TTT",
    "TTTT",
    "f",
    "ff",
    "fff",
    "ffff",
    "F",
    "FF",
    "FFF",
    "FFFF",
    "x X",
    "iiii n c",
    "ZZZZ ZZZZZ",
    "'unterminated",
    "''''",
    "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy",
    "d d d d d d d d d d d d d d d d",
    "[yyyy] \\d {0} %Y",
    "y-M-d h:m:s.S a Z z G q W o E c L k i n x X u",
    "hh 'h' mm 'm' ss 's'",
    "d 'days' hh:mm:ss.SSS",
    "y M w d h m s S",
    "yy MM ww dd hh mm ss SSS",
    "",
];

fn random_text(rng: &mut Rng, alphabet: &[char], max_len: usize) -> String {
    let len = rng.below(max_len + 1);
    rng.string_from(alphabet, len)
}

fn mutated(rng: &mut Rng, sample: &str, alphabet: &[char]) -> String {
    let mut chars: Vec<char> = sample.chars().collect();
    for _ in 0..1 + rng.below(4) {
        let at = if chars.is_empty() {
            0
        } else {
            rng.below(chars.len())
        };
        match rng.below(8) {
            0 if !chars.is_empty() => {
                chars.remove(at);
            }
            1 if !chars.is_empty() => {
                let c = chars[at];
                chars.insert(at, c);
            }
            2 if chars.len() > 1 => {
                let other = rng.below(chars.len());
                chars.swap(at, other);
            }
            3 => chars.insert(at, *rng.pick(alphabet)),
            4 if !chars.is_empty() => chars[at] = *rng.pick(alphabet),
            5 => chars.truncate(at),
            6 if !chars.is_empty() => {
                // Replace an ASCII digit by the same digit of another script.
                if let Some(d) = chars[at].to_digit(10) {
                    let set: Vec<char> = rng.pick(&DIGIT_SETS).chars().collect();
                    chars[at] = set[d as usize];
                }
            }
            _ => {
                // Repeat a piece many times.
                let piece: Vec<char> = chars
                    .iter()
                    .skip(at)
                    .take(1 + rng.below(4))
                    .copied()
                    .collect();
                for _ in 0..rng.below(40) {
                    for (k, c) in piece.iter().enumerate() {
                        chars.insert(at + k, *c);
                    }
                }
            }
        }
    }
    chars.into_iter().collect()
}

fn mutated_pick(rng: &mut Rng, samples: &[&str], alphabet: &[char]) -> String {
    let sample = *rng.pick(samples);
    mutated(rng, sample, alphabet)
}

const EXTREME_NUMBERS: &[&str] = &[
    "0",
    "00",
    "-0",
    "+0",
    "9",
    "99",
    "999",
    "9999",
    "99999",
    "999999",
    "9999999",
    "275760",
    "275761",
    "-271821",
    "-271822",
    "2147483647",
    "2147483648",
    "4294967295",
    "4294967296",
    "8640000000000000",
    "8640000000000001",
    "9007199254740993",
    "9223372036854775807",
    "9223372036854775808",
    "18446744073709551615",
    "18446744073709551616",
    "99999999999999999999",
    "340282366920938463463374607431768211456",
    "000000000000000000000000000000000000001",
    "1e308",
    "1E400",
    "0.000000000000000000000000000001",
    "123456789012345678901234567890.123456789012345678901234567890",
    ".5",
    "5.",
    "0x10",
    "NaN",
    "Infinity",
    "-Infinity",
    "٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩٩",
    "９９９９９９９９９９９９９９９９９９９９",
];

/// A string shaped like one of the grammars, with extreme numbers in the
/// number positions.
fn grammar_aware(rng: &mut Rng) -> String {
    let n = |rng: &mut Rng| rng.pick(EXTREME_NUMBERS).to_string();
    let long_zone = || "A".repeat(256);
    match rng.below(22) {
        0 => format!(
            "{}-{}-{}T{}:{}:{}.{}Z",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        1 => format!(
            "{}-W{}-{}T{}:{}+{}:{}",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        2 => format!("{}-{}T{}{}{}", n(rng), n(rng), n(rng), n(rng), n(rng)),
        3 => format!("2016-05-25T09:24:15.{}[{}]", n(rng), long_zone()),
        4 => format!(
            "2016-05-25T09:24:15+{}:{}[UTC+{}:{}]",
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        5 => format!(
            "P{}Y{}M{}W{}DT{}H{}M{}.{}S",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        6 => format!("-P{}Y-{}M+{}DT-{}H", n(rng), n(rng), n(rng), n(rng)),
        7 => format!("{}:{}:{}.{}", n(rng), n(rng), n(rng), n(rng)),
        8 => format!(
            "Mon, {} Nov {} {}:{}:{} +{}",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        9 => format!(
            "Monday, {}-Nov-{} {}:{}:{} GMT",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        10 => format!(
            "Mon Nov {} {}:{}:{} {}",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        11 => format!(
            "{}-{}-{} {}:{}:{}.{} {}",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            long_zone()
        ),
        12 => format!("UTC+{}:{}", n(rng), n(rng)),
        13 => format!("utc-{}", n(rng)),
        14 => format!("Etc/GMT+{}", n(rng)),
        15 => format!(
            "<{}>{}:{}:{}<{}>{},M{}.{}.{}/{},M{}.{}.{}/{}",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        16 => format!(
            "EST{}EDT{},J{}/{},{}/{}",
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        17 => format!(
            "{}/{}",
            grammar_aware_simple(rng),
            grammar_aware_simple(rng)
        ),
        18 => format!("en-u-nu-{}-ca-{}", n(rng), n(rng)),
        19 => format!(
            "{}/{}/{}/{}/{}",
            long_zone(),
            n(rng),
            n(rng),
            n(rng),
            n(rng)
        ),
        20 => format!(
            "Mon, 25 Nov 2016 13:23:12 {}",
            "(".repeat(1 + rng.below(600))
        ),
        _ => format!("{}{}", n(rng), n(rng)),
    }
}

fn grammar_aware_simple(rng: &mut Rng) -> String {
    let n = |rng: &mut Rng| rng.pick(EXTREME_NUMBERS).to_string();
    match rng.below(4) {
        0 => format!("{}-{}-{}T{}:{}Z", n(rng), n(rng), n(rng), n(rng), n(rng)),
        1 => format!("P{}Y{}DT{}S", n(rng), n(rng), n(rng)),
        2 => rng.pick(SAMPLES).to_string(),
        _ => n(rng),
    }
}

/// A string whose byte length is exactly `len`, built from `unit`
/// (padded with spaces when the length is not a multiple).
fn of_len(unit: &str, len: usize) -> String {
    let mut s = String::with_capacity(len);
    while s.len() + unit.len() <= len {
        s.push_str(unit);
    }
    while s.len() < len {
        s.push(' ');
    }
    s
}

/// Inputs around a cap: one below, at, one above, and far above, in ASCII
/// and in multi-byte text.
fn around_cap(cap: usize) -> Vec<String> {
    let mut out = Vec::new();
    for len in [cap - 1, cap, cap + 1, 2 * cap + 3, 16 * cap] {
        for unit in [
            "1",
            "a",
            " ",
            "9",
            "-",
            "(",
            "é",
            "月",
            "\u{1f600}",
            "\u{301}",
            "٣",
            "1:",
            "P1Y",
            "Z",
        ] {
            out.push(of_len(unit, len));
        }
    }
    out
}

fn any_text(rng: &mut Rng, alphabet: &[char]) -> String {
    match rng.below(10) {
        0..=2 => random_text(rng, alphabet, 48),
        3..=6 => {
            let sample = *rng.pick(SAMPLES);
            mutated(rng, sample, alphabet)
        }
        7 | 8 => grammar_aware(rng),
        _ => {
            let digits: Vec<char> = rng.pick(&DIGIT_SETS).chars().collect();
            let mut set: Vec<char> = digits;
            set.extend(":-T. /".chars());
            random_text(rng, &set, 40)
        }
    }
}

fn any_format(rng: &mut Rng, alphabet: &[char]) -> String {
    match rng.below(6) {
        0 | 1 => {
            let sample = *rng.pick(FORMATS);
            mutated(rng, sample, alphabet)
        }
        2 => random_text(rng, alphabet, 40),
        3 => {
            let letters: Vec<char> = "yMdLEcaqokxXZzuSGhHmsntTfFDWi' -:/.".chars().collect();
            random_text(rng, &letters, 60)
        }
        _ => rng.pick(FORMATS).to_string(),
    }
}

const I64_EXTREMES: &[i64] = &[
    i64::MIN,
    i64::MIN + 1,
    i64::MAX,
    i64::MAX - 1,
    -MAX_TS - 1,
    -MAX_TS,
    -MAX_TS + 1,
    MAX_TS - 1,
    MAX_TS,
    MAX_TS + 1,
    MAX_TS + 360_000_000,
    -MAX_TS - 360_000_000,
    MAX_TS - 360_000_000,
    -MAX_TS + 360_000_000,
    0,
    1,
    -1,
    999,
    -999,
    1000,
    59_999,
    86_399_999,
    86_400_000,
    -86_400_001,
    i32::MAX as i64,
    i32::MIN as i64,
    u32::MAX as i64,
    253_402_300_800_000, // year 10000
    -62_135_596_800_000, // year 1
    -62_167_219_200_000, // year 0
    -62_198_755_200_000, // year -1
    1_594_816_496_789,
    9_007_199_254_740_992,
    -9_007_199_254_740_992,
    9_000_000_000_000_000,
    -9_000_000_000_000_001,
];

const F64_EXTREMES: &[f64] = &[
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::MAX,
    f64::MIN,
    f64::MIN_POSITIVE,
    5e-324,
    -5e-324,
    2.225073858507201e-308,
    0.0,
    -0.0,
    1e308,
    -1e308,
    1e300,
    1e19,
    -1e19,
    9.223372036854776e18,
    -9.223372036854776e18,
    9.0e15,
    -9.0e15,
    9.000000000000002e15,
    9.007199254740992e15,
    9.007199254740993e15,
    8.64e15,
    8.640000000000001e15,
    -8.64e15,
    -8.640000000000001e15,
    8.64e12,
    8.640000000000001e12,
    -8.64e12,
    4294967296.0,
    2147483648.0,
    -2147483649.0,
    0.5,
    -0.5,
    1.5,
    0.1,
    1e-7,
    0.9999999999999999,
    1.0000000000000002,
    1.0,
    -1.0,
    12.0,
    60.0,
    1e-300,
    123456.789,
];

fn any_i64(rng: &mut Rng) -> i64 {
    match rng.below(8) {
        0 | 1 => *rng.pick(I64_EXTREMES),
        2 => rng.any_i64(),
        3 => rng.range_i64(-MAX_TS, MAX_TS),
        4 => rng.range_i64(-400_000, 400_000),
        5 => rng.range_i64(-70, 70),
        6 => rng.pick(I64_EXTREMES).saturating_add(rng.range_i64(-2, 2)),
        _ => rng.range_i64(-4_000_000_000_000, 4_000_000_000_000),
    }
}

fn any_f64(rng: &mut Rng) -> f64 {
    match rng.below(8) {
        0 | 1 => *rng.pick(F64_EXTREMES),
        2 => f64::from_bits(rng.next_u64()),
        3 => rng.any_i64() as f64,
        4 => rng.range_i64(-1000, 1000) as f64,
        5 => rng.range_i64(-100_000, 100_000) as f64 / 64.0,
        6 => (rng.unit_f64() - 0.5) * 1.8e16,
        _ => (rng.unit_f64() - 0.5) * 2e3,
    }
}

fn any_ts(rng: &mut Rng) -> i64 {
    match rng.below(8) {
        0 => *rng.pick(&[-MAX_TS, MAX_TS, -MAX_TS + 1, MAX_TS - 1, 0, -1]),
        1 => rng.range_i64(-MAX_TS, MAX_TS),
        2 => MAX_TS - rng.range_i64(0, 800_000_000),
        3 => -MAX_TS + rng.range_i64(0, 800_000_000),
        4 => rng.range_i64(-62_300_000_000_000, -62_000_000_000_000), // around year 0
        5 => rng.range_i64(-2_300_000_000_000, -2_100_000_000_000),   // around 1900
        _ => rng.range_i64(0, 4_102_444_800_000),                     // 1970 to 2100
    }
}

// ---------------------------------------------------------------------
// Zones, including zones that misbehave
// ---------------------------------------------------------------------

/// What a hostile custom zone answers.
#[derive(Debug, Clone, Copy)]
enum Nonsense {
    /// Always the same value, in or out of range.
    Constant(i32),
    /// A different pseudo-random value for every instant.
    Hash,
    /// A different value on every call, whatever the instant.
    Counter,
    /// In range, but changing every millisecond.
    Jitter,
    /// In range, a huge jump every hour.
    Sawtooth,
}

#[derive(Debug)]
struct Hostile {
    mode: Nonsense,
    calls: AtomicU64,
}

fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Zone for Hostile {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("hostile")
    }
    fn name(&self) -> String {
        // A name with characters that must never reach a terminal raw, and
        // long enough to need truncation.
        format!(
            "Evil\n\u{1b}[31m\"zone\"\0\u{202e}{}",
            "\u{301}".repeat(300)
        )
    }
    fn iana_name(&self) -> String {
        "../../etc/passwd".to_string()
    }
    fn is_universal(&self) -> bool {
        self.calls.load(Ordering::Relaxed) % 2 == 0
    }
    fn offset_seconds(&self, ts: i64) -> i32 {
        let n = self.calls.fetch_add(1, Ordering::Relaxed);
        match self.mode {
            Nonsense::Constant(v) => v,
            Nonsense::Hash => mix(ts as u64) as i32,
            Nonsense::Counter => mix(n) as i32,
            Nonsense::Jitter => (mix(ts as u64) % 720_000) as i32 - 360_000,
            Nonsense::Sawtooth => ((ts.div_euclid(3_600_000) % 199) * 3600) as i32,
        }
    }
    fn offset_name(&self, ts: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
        match ts.rem_euclid(3) {
            0 => None,
            1 => Some(String::new()),
            _ => Some("\0\n'{0}'yyyy".repeat(50)),
        }
    }
}

fn hostile(mode: Nonsense) -> TimeZone {
    TimeZone::custom(Arc::new(Hostile {
        mode,
        calls: AtomicU64::new(0),
    }))
}

fn hostile_zones() -> Vec<TimeZone> {
    let mut zones = Vec::new();
    for v in [
        i32::MIN,
        i32::MIN + 1,
        i32::MAX,
        -360_001,
        -360_000,
        -359_999,
        359_999,
        360_000,
        360_001,
        1,
        -1,
        59,
        0,
    ] {
        zones.push(hostile(Nonsense::Constant(v)));
    }
    zones.push(hostile(Nonsense::Hash));
    zones.push(hostile(Nonsense::Counter));
    zones.push(hostile(Nonsense::Jitter));
    zones.push(hostile(Nonsense::Sawtooth));
    zones
}

const ZONE_SPECS: &[&str] = &[
    "utc",
    "UTC+99:59",
    "UTC-99:59",
    "UTC+5:30",
    "UTC-0:01",
    "America/New_York",
    "Australia/Lord_Howe",
    "Pacific/Apia",
    "Pacific/Kiritimati",
    "Europe/Dublin",
    "Africa/Monrovia",
    "Africa/Casablanca",
    "Asia/Kathmandu",
    "America/St_Johns",
    "Antarctica/Troll",
    "America/Sao_Paulo",
    "Asia/Tehran",
    "Etc/GMT+12",
    "Etc/GMT-14",
];

const POSIX_ZONES: &[&str] = &[
    "EST5EDT,M3.2.0,M11.1.0",
    "<+0330>-3:30<+0430>,J79/24,J263/24",
    "AEST-10AEDT,M10.1.0,M4.1.0/3",
    "<-03>3<-02>,M3.5.0/-2,M10.5.0/-1",
    "XXX-24:59:59YYY-24:59:58,0/0,J365/25",
    "AAA24:59:59BBB-24:59:59,0/-167,365/167",
    "AAA0BBB,J1/0,J365/167",
    "AAA-12BBB12,M1.1.0/-167,M12.5.6/167",
    "IST-2IDT,M3.4.4/26,M10.5.0",
    "WGT3WGST,M3.5.0/-2,M10.5.0/-1",
];

/// Every zone the tests run in: fixed, IANA (when the data is there), POSIX
/// rules at the edge of the grammar, and hostile custom zones.
fn all_zones() -> Vec<TimeZone> {
    let mut zones: Vec<TimeZone> = Vec::new();
    for spec in ZONE_SPECS {
        if let Ok(zone) = TimeZone::parse(spec) {
            zones.push(zone);
        }
    }
    for tz in POSIX_ZONES {
        if let Ok(zone) = IanaZone::from_posix_tz(tz) {
            zones.push(TimeZone::custom(Arc::new(zone)));
        }
    }
    zones.push(TimeZone::system());
    zones.extend(hostile_zones());
    zones
}

/// Zones that behave (used where the result must uphold the invariants of
/// a real zone).
fn sane_zones() -> Vec<TimeZone> {
    ZONE_SPECS
        .iter()
        .filter_map(|spec| TimeZone::parse(spec).ok())
        .collect()
}

// ---------------------------------------------------------------------
// Option generators
// ---------------------------------------------------------------------

const NUMBERINGS: [NumberingSystem; 21] = [
    NumberingSystem::Latn,
    NumberingSystem::Arab,
    NumberingSystem::Arabext,
    NumberingSystem::Bali,
    NumberingSystem::Beng,
    NumberingSystem::Deva,
    NumberingSystem::Fullwide,
    NumberingSystem::Gujr,
    NumberingSystem::Hanidec,
    NumberingSystem::Khmr,
    NumberingSystem::Knda,
    NumberingSystem::Laoo,
    NumberingSystem::Limb,
    NumberingSystem::Mlym,
    NumberingSystem::Mong,
    NumberingSystem::Mymr,
    NumberingSystem::Orya,
    NumberingSystem::Tamldec,
    NumberingSystem::Telu,
    NumberingSystem::Thai,
    NumberingSystem::Tibt,
];

const CALENDARS: [Calendar; 9] = [
    Calendar::Gregory,
    Calendar::Iso8601,
    Calendar::Buddhist,
    Calendar::Roc,
    Calendar::Islamic,
    Calendar::IslamicCivil,
    Calendar::IslamicTbla,
    Calendar::IslamicUmalqura,
    Calendar::IslamicRgsa,
];

const LOCALES: &[&str] = &[
    "en-US",
    "en-GB",
    "de",
    "fr",
    "es",
    "it",
    "pt-BR",
    "nl",
    "ru",
    "ja",
    "id",
    "in",
    "id-u-ca-islamic-umalqura",
    "en-u-ca-islamic-nu-arab",
    "ar-EG",
    "he-IL",
    "th-TH-u-ca-buddhist",
    "zh-TW-u-ca-roc-nu-hanidec",
    "en-u-ca-japanese",
    "tlh",
    "zxx",
    "und",
    "",
    "not a tag",
    "en_US",
    "EN-us",
    "x-private",
    "en-US-u-nu-arab-ca-buddhist-hc-h23-fw-sun",
];

const FIELDS: [DateField; 15] = [
    DateField::Year,
    DateField::Quarter,
    DateField::Month,
    DateField::Day,
    DateField::Hour,
    DateField::Minute,
    DateField::Second,
    DateField::Millisecond,
    DateField::Weekday,
    DateField::WeekNumber,
    DateField::WeekYear,
    DateField::Ordinal,
    DateField::LocalWeekday,
    DateField::LocalWeekNumber,
    DateField::LocalWeekYear,
];

const DISAMBIGUATIONS: [Disambiguation; 4] = [
    Disambiguation::Earlier,
    Disambiguation::Later,
    Disambiguation::Reject,
    Disambiguation::LuxonCompat,
];

fn any_week_settings(rng: &mut Rng) -> Option<WeekSettings> {
    let weekend: Vec<u8> = (0..rng.below(9)).map(|_| rng.below(10) as u8).collect();
    WeekSettings::new(rng.below(10) as u8, rng.below(10) as u8, &weekend)
        .ok()
        .or_else(|| WeekSettings::new(1 + rng.below(7) as u8, 1 + rng.below(7) as u8, &[6, 7]).ok())
}

fn any_locale_options(rng: &mut Rng) -> LocaleOptions {
    let mut o = LocaleOptions::new();
    if rng.coin() {
        o = o.locale(rng.pick::<&str>(LOCALES));
    }
    if rng.below(4) == 0 {
        o = o.numbering_system(*rng.pick(&NUMBERINGS));
    }
    if rng.below(4) == 0 {
        o = o.output_calendar(*rng.pick(&CALENDARS));
    }
    if rng.below(4) == 0 {
        if let Some(ws) = any_week_settings(rng) {
            o = o.week_settings(ws);
        }
    }
    o
}

fn any_dt_options(rng: &mut Rng, zones: &[TimeZone]) -> DateTimeOptions {
    let mut o = DateTimeOptions::new();
    if rng.below(3) != 0 {
        o = o.zone(rng.pick(zones));
    }
    if rng.below(8) == 0 {
        o = o.zone(*rng.pick(&["Nope/Nowhere", "../../etc/passwd", "UTC+99:99", ""]));
    }
    if rng.coin() {
        o = o.set_zone(rng.coin());
    }
    if rng.below(3) == 0 {
        o = o.locale(rng.pick::<&str>(LOCALES));
    }
    if rng.below(4) == 0 {
        o = o.numbering_system(*rng.pick(&NUMBERINGS));
    }
    if rng.below(4) == 0 {
        o = o.output_calendar(*rng.pick(&CALENDARS));
    }
    if rng.below(6) == 0 {
        if let Some(ws) = any_week_settings(rng) {
            o = o.week_settings(ws);
        }
    }
    if rng.coin() {
        o = o.disambiguation(*rng.pick(&DISAMBIGUATIONS));
    }
    if rng.below(4) == 0 {
        o = o.leap_seconds(*rng.pick(&[LeapSecondPolicy::Reject, LeapSecondPolicy::Clamp]));
    }
    if rng.below(4) == 0 {
        o = o.strict_offset(rng.coin());
    }
    o
}

fn any_iso_options(rng: &mut Rng) -> IsoOptions {
    IsoOptions::new()
        .format(*rng.pick(&[IsoFormat::Extended, IsoFormat::Basic]))
        .suppress_seconds(rng.coin())
        .suppress_milliseconds(rng.coin())
        .include_offset(rng.coin())
        .extended_zone(rng.coin())
        .precision(*rng.pick(&FIELDS))
        .include_prefix(rng.coin())
}

fn any_date_object(rng: &mut Rng) -> DateObject {
    let mut o = DateObject::new();
    let v = |rng: &mut Rng, plausible: (i64, i64)| -> Option<i64> {
        match rng.below(6) {
            0 | 1 => None,
            2 | 3 => Some(rng.range_i64(plausible.0, plausible.1)),
            4 => Some(rng.range_i64(plausible.0 - 3, plausible.1 + 3)),
            _ => Some(any_i64(rng)),
        }
    };
    o.year = v(rng, (-271_821, 275_760));
    o.month = v(rng, (1, 12));
    o.day = v(rng, (1, 31));
    o.hour = v(rng, (0, 24));
    o.minute = v(rng, (0, 59));
    o.second = v(rng, (0, 59));
    o.millisecond = v(rng, (0, 999));
    if rng.below(4) == 0 {
        o.ordinal = v(rng, (1, 366));
    }
    if rng.below(4) == 0 {
        o.week_year = v(rng, (-271_821, 275_760));
        o.week_number = v(rng, (1, 53));
        o.weekday = v(rng, (1, 7));
    }
    if rng.below(6) == 0 {
        o.local_week_year = v(rng, (-271_821, 275_760));
        o.local_week_number = v(rng, (1, 53));
        o.local_weekday = v(rng, (1, 7));
    }
    o
}

fn any_duration_object(rng: &mut Rng) -> DurationObject {
    let mut o = DurationObject::new();
    let v = |rng: &mut Rng| -> Option<f64> {
        match rng.below(4) {
            0 | 1 => None,
            2 => Some(rng.range_i64(-400, 400) as f64),
            _ => Some(any_f64(rng)),
        }
    };
    o.years = v(rng);
    o.quarters = v(rng);
    o.months = v(rng);
    o.weeks = v(rng);
    o.days = v(rng);
    o.hours = v(rng);
    o.minutes = v(rng);
    o.seconds = v(rng);
    o.milliseconds = v(rng);
    o
}

fn any_duration_options(rng: &mut Rng) -> DurationOptions {
    let mut o = DurationOptions::new();
    if rng.below(3) == 0 {
        o = o.locale(rng.pick::<&str>(LOCALES));
    }
    if rng.below(3) == 0 {
        o = o.numbering_system(*rng.pick(&NUMBERINGS));
    }
    if rng.coin() {
        o = o.conversion_accuracy(
            *rng.pick(&[ConversionAccuracy::Casual, ConversionAccuracy::Longterm]),
        );
    }
    if rng.below(4) == 0 {
        if let Some(m) = any_matrix(rng) {
            o = o.matrix(m);
        }
    }
    o
}

fn any_matrix(rng: &mut Rng) -> Option<ConversionMatrix> {
    let count = rng.below(6);
    let overrides: Vec<(Unit, Unit, f64)> = (0..count)
        .map(|_| (*rng.pick(&Unit::ALL), *rng.pick(&Unit::ALL), any_f64(rng)))
        .collect();
    let base = *rng.pick(&[ConversionAccuracy::Casual, ConversionAccuracy::Longterm]);
    ConversionMatrix::custom(base, &overrides).ok()
}

/// A duration with hostile but accepted values.
fn any_duration(rng: &mut Rng) -> Duration {
    loop {
        let o = any_duration_object(rng);
        let opts = any_duration_options(rng);
        if let Ok(d) = Duration::from_object_with(o, &opts) {
            return d;
        }
    }
}

fn any_unit_set(rng: &mut Rng) -> UnitSet {
    let mut set = UnitSet::EMPTY;
    for unit in Unit::ALL {
        if rng.below(3) == 0 {
            set = set.with(unit);
        }
    }
    set
}

fn any_format_options(rng: &mut Rng) -> FormatOptions {
    const PRESETS: [FormatOptions; 22] = [
        FormatOptions::DATE_SHORT,
        FormatOptions::DATE_MED,
        FormatOptions::DATE_MED_WITH_WEEKDAY,
        FormatOptions::DATE_FULL,
        FormatOptions::DATE_HUGE,
        FormatOptions::TIME_SIMPLE,
        FormatOptions::TIME_WITH_SECONDS,
        FormatOptions::TIME_WITH_SHORT_OFFSET,
        FormatOptions::TIME_WITH_LONG_OFFSET,
        FormatOptions::TIME_24_SIMPLE,
        FormatOptions::TIME_24_WITH_SECONDS,
        FormatOptions::TIME_24_WITH_SHORT_OFFSET,
        FormatOptions::TIME_24_WITH_LONG_OFFSET,
        FormatOptions::DATETIME_SHORT,
        FormatOptions::DATETIME_SHORT_WITH_SECONDS,
        FormatOptions::DATETIME_MED,
        FormatOptions::DATETIME_MED_WITH_SECONDS,
        FormatOptions::DATETIME_MED_WITH_WEEKDAY,
        FormatOptions::DATETIME_FULL,
        FormatOptions::DATETIME_FULL_WITH_SECONDS,
        FormatOptions::DATETIME_HUGE,
        FormatOptions::DATETIME_HUGE_WITH_SECONDS,
    ];
    if rng.coin() {
        return *rng.pick(&PRESETS);
    }
    let text = [TextWidth::Narrow, TextWidth::Short, TextWidth::Long];
    let num = [NumWidth::Numeric, NumWidth::TwoDigit];
    let month = [
        MonthWidth::Numeric,
        MonthWidth::TwoDigit,
        MonthWidth::Narrow,
        MonthWidth::Short,
        MonthWidth::Long,
    ];
    let mut f = FormatOptions::default();
    let on = |rng: &mut Rng| rng.below(3) != 0;
    f.weekday = on(rng).then(|| *rng.pick(&text));
    f.era = on(rng).then(|| *rng.pick(&text));
    f.year = on(rng).then(|| *rng.pick(&num));
    f.month = on(rng).then(|| *rng.pick(&month));
    f.day = on(rng).then(|| *rng.pick(&num));
    f.hour = on(rng).then(|| *rng.pick(&num));
    f.minute = on(rng).then(|| *rng.pick(&num));
    f.second = on(rng).then(|| *rng.pick(&num));
    f.time_zone_name = on(rng).then(|| *rng.pick(&[ZoneNameWidth::Short, ZoneNameWidth::Long]));
    f.hour_cycle = on(rng).then(|| {
        *rng.pick(&[
            HourCycle::H11,
            HourCycle::H12,
            HourCycle::H23,
            HourCycle::H24,
        ])
    });
    f
}

fn any_relative_options(rng: &mut Rng, base: Option<&DateTime>) -> RelativeOptions {
    let mut o = RelativeOptions::new();
    if let Some(base) = base {
        if rng.coin() {
            o = o.base(base);
        }
    }
    o = o.style(*rng.pick(&[
        RelativeStyle::Long,
        RelativeStyle::Short,
        RelativeStyle::Narrow,
    ]));
    if rng.below(3) == 0 {
        o = o.unit(*rng.pick(&Unit::ALL));
    }
    if rng.below(3) == 0 {
        o = o.units(any_unit_set(rng));
    }
    o = o.round(rng.coin());
    o = o.rounding(*rng.pick(&[
        Rounding::Trunc,
        Rounding::Expand,
        Rounding::Round,
        Rounding::Floor,
        Rounding::Ceil,
    ]));
    if rng.below(3) == 0 {
        o = o.padding(any_i64(rng));
    }
    if rng.below(3) == 0 {
        o = o.locale(rng.pick::<&str>(LOCALES));
    }
    if rng.below(3) == 0 {
        o = o.numbering_system(*rng.pick(&NUMBERINGS));
    }
    o
}

/// A valid value in a random zone, sane or hostile. `None` when the zone
/// refuses the instant (a hostile zone usually does).
fn any_dt(rng: &mut Rng, zones: &[TimeZone]) -> Option<DateTime> {
    let ts = any_ts(rng);
    let opts = DateTimeOptions::new().zone(rng.pick(zones));
    let dt = DateTime::from_millis_with(ts, &opts).ok()?;
    Some(if rng.below(4) == 0 {
        dt.reconfigure(&any_locale_options(rng)).unwrap_or(dt)
    } else {
        dt
    })
}

fn some_dt(rng: &mut Rng, zones: &[TimeZone]) -> DateTime {
    for _ in 0..50 {
        if let Some(dt) = any_dt(rng, zones) {
            return dt;
        }
    }
    DateTime::from_millis_with(any_ts(rng), &DateTimeOptions::new().zone("utc")).unwrap()
}

// ---------------------------------------------------------------------
// Everything that can be asked of a value
// ---------------------------------------------------------------------

/// Calls every getter and every writer of a `DateTime`.
fn exercise_outputs(rng: &mut Rng, dt: &DateTime) {
    check_dt(dt);
    for field in FIELDS {
        let _ = dt.get(field);
    }
    let _ = (
        dt.year(),
        dt.week_year(),
        dt.is_weekend(),
        dt.local_weekday(),
    );
    let _ = (dt.local_week_number(), dt.local_week_year());
    let _ = (
        dt.month_short(),
        dt.month_long(),
        dt.weekday_short(),
        dt.weekday_long(),
    );
    let _ = (
        dt.locale().len(),
        dt.numbering_system(),
        dt.output_calendar(),
    );
    let _ = (
        dt.zone().name(),
        dt.zone_name(),
        dt.offset(),
        dt.offset_seconds(),
    );
    let _ = (dt.offset_name_short(), dt.offset_name_long());
    let _ = (dt.is_offset_fixed(), dt.is_in_dst(), dt.was_hole());
    for other in dt.get_possible_offsets() {
        check_dt(&other);
    }
    let _ = (dt.is_in_leap_year(), dt.days_in_month(), dt.days_in_year());
    let _ = (dt.weeks_in_week_year(), dt.weeks_in_local_week_year());
    let _ = dt.resolved_locale_options();
    let _ = (
        dt.to_millis(),
        dt.to_seconds(),
        dt.to_unix_integer(),
        dt.to_object(),
    );
    let _ = dt.to_system_time();
    let _ = SystemTime::try_from(dt);

    let _ = (
        dt.to_iso(),
        dt.to_iso_date(),
        dt.to_iso_week_date(),
        dt.to_iso_time(),
    );
    let iso = any_iso_options(rng);
    let _ = (
        dt.to_iso_with(&iso),
        dt.to_iso_date_with(&iso),
        dt.to_iso_time_with(&iso),
    );
    let _ = (
        dt.to_rfc2822(),
        dt.to_http(),
        dt.to_sql_date(),
        dt.to_sql_time(),
        dt.to_sql(),
    );
    let sql = SqlOptions {
        include_offset: rng.coin(),
        include_zone: rng.coin(),
        include_offset_space: rng.coin(),
    };
    let _ = (dt.to_sql_with(sql), dt.to_sql_time_with(sql), dt.to_json());
    let _ = (
        format!("{dt}"),
        format!("{dt:?}"),
        format!("{dt:#?}"),
        format!("{dt:>40}"),
    );

    let fmt = *rng.pick(FORMATS);
    let _ = dt.to_format(fmt);
    let overrides = FormatOverrides::new()
        .locale(rng.pick::<&str>(LOCALES))
        .numbering_system(*rng.pick(&NUMBERINGS))
        .output_calendar(*rng.pick(&CALENDARS));
    let _ = dt.to_format_with(fmt, &overrides);
    let options = any_format_options(rng);
    let _ = dt.to_locale_string(options);
    let _ = dt.to_locale_string_with(options, &overrides);
    let _ = dt.to_locale_parts(options);

    let _ = (dt.to_relative(), dt.to_relative_calendar());
    let rel = any_relative_options(rng, Some(dt));
    let _ = (
        dt.to_relative_with(&rel),
        dt.to_relative_calendar_with(&rel),
    );
}

/// Calls every reader and writer of a `Duration`.
fn exercise_duration(rng: &mut Rng, d: &Duration) {
    check_duration(d);
    let _ = (
        d.locale().len(),
        d.numbering_system(),
        d.conversion_accuracy(),
    );
    let _ = d
        .matrix()
        .ratio(*rng.pick(&Unit::ALL), *rng.pick(&Unit::ALL));
    for unit in Unit::ALL {
        let _ = (d.get(unit), d.has(unit), d.as_unit(unit));
    }
    let _ = (d.years(), d.quarters(), d.months(), d.weeks(), d.days());
    let _ = (d.hours(), d.minutes(), d.seconds(), d.milliseconds());
    let _ = (
        d.to_millis(),
        d.to_object(),
        d.to_iso(),
        d.to_iso_time(),
        d.to_json(),
    );
    let _ = d.to_iso_time_with(&any_iso_options(rng));
    let _ = (format!("{d}"), format!("{d:?}"), d.to_human());
    let human = HumanOptions::new()
        .list_style(*rng.pick(&[ListStyle::Long, ListStyle::Short, ListStyle::Narrow]))
        .list_type(*rng.pick(&[
            xtime::ListType::Conjunction,
            xtime::ListType::Disjunction,
            xtime::ListType::Unit,
        ]))
        .unit_display(*rng.pick(&[UnitDisplay::Long, UnitDisplay::Short, UnitDisplay::Narrow]))
        .show_zeros(rng.coin())
        .use_grouping(rng.coin())
        .minimum_fraction_digits(rng.below(256) as u8)
        .sign_display(*rng.pick(&[
            xtime::SignDisplay::Auto,
            xtime::SignDisplay::Always,
            xtime::SignDisplay::Never,
            xtime::SignDisplay::ExceptZero,
            xtime::SignDisplay::Negative,
        ]))
        .maximum_fraction_digits(rng.below(256) as u8);
    let _ = d.to_human_with(&human);
    let fmt = *rng.pick(FORMATS);
    let _ = d.to_format(fmt);
    let fo = DurationFormatOptions {
        floor: rng.coin(),
        sign_mode: *rng.pick(&[
            SignMode::Negative,
            SignMode::All,
            SignMode::NegativeLargestOnly,
        ]),
    };
    let _ = d.to_format_with(fmt, fo);
    for shifted in [
        d.shift_to(any_unit_set(rng)),
        d.shift_to_all(),
        d.normalize(),
        d.rescale(),
        d.remove_zeros(),
        d.negate(),
        -d.clone(),
        d.reconfigure(&any_duration_options(rng)),
    ] {
        check_duration(&shifted);
    }
    let _ = d.equals(d);
    let _ = *d == d.clone();
    let _ = StdDuration::try_from(d);
}

// ---------------------------------------------------------------------
// Tests: numeric entry points
// ---------------------------------------------------------------------

#[test]
fn numeric_constructors() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = all_zones();

    for (i, &ms) in I64_EXTREMES.iter().enumerate() {
        let r = run("from_millis", seed, i, &ms, || DateTime::from_millis(ms));
        check_result(&r);
        assert_eq!(
            r.is_ok(),
            (-MAX_TS..=MAX_TS).contains(&ms),
            "from_millis({ms})"
        );
        for zone in &zones {
            let opts = DateTimeOptions::new().zone(zone);
            let r = run("from_millis_with", seed, i, &(ms, zone), || {
                DateTime::from_millis_with(ms, &opts)
            });
            check_result(&r);
            if let Ok(dt) = &r {
                run("outputs", seed, i, &(ms, zone), || {
                    exercise_outputs(&mut rng, dt)
                });
            }
        }
    }
    for (i, &s) in F64_EXTREMES.iter().enumerate() {
        let r = run("from_seconds", seed, i, &s, || DateTime::from_seconds(s));
        check_result(&r);
        for v in [s, s / 1000.0, s * 1000.0, -s] {
            for zone in &zones {
                let opts = DateTimeOptions::new().zone(zone);
                check_result(&run("from_seconds_with", seed, i, &(v, zone), || {
                    DateTime::from_seconds_with(v, &opts)
                }));
            }
        }
    }

    for i in 0..scaled(4) {
        let ms = any_i64(&mut rng);
        let opts = any_dt_options(&mut rng, &zones);
        check_result(&run("from_millis_with", seed, i, &(ms, &opts), || {
            DateTime::from_millis_with(ms, &opts)
        }));
        let s = any_f64(&mut rng);
        check_result(&run("from_seconds_with", seed, i, &(s, &opts), || {
            DateTime::from_seconds_with(s, &opts)
        }));

        // The plain field constructors with every byte value.
        let y = *rng.pick(&[
            i32::MIN,
            i32::MAX,
            -271_822,
            -271_821,
            275_760,
            275_761,
            0,
            -1,
            1,
            1970,
            2020,
        ]);
        let y = if rng.coin() {
            y
        } else {
            rng.range_i64(-280_000, 280_000) as i32
        };
        let b = |rng: &mut Rng| -> u8 {
            if rng.coin() {
                rng.below(256) as u8
            } else {
                rng.below(32) as u8
            }
        };
        let (mo, d, h, mi, sec) = (
            b(&mut rng),
            b(&mut rng),
            b(&mut rng),
            b(&mut rng),
            b(&mut rng),
        );
        let milli = if rng.coin() {
            rng.below(65_536) as u16
        } else {
            rng.below(1000) as u16
        };
        let input = (y, mo, d, h, mi, sec, milli);
        check_result(&run("local", seed, i, &input, || {
            DateTime::local(y, mo, d, h, mi, sec, milli)
        }));
        check_result(&run("utc", seed, i, &input, || {
            DateTime::utc(y, mo, d, h, mi, sec, milli)
        }));
        check_result(&run("local_ymd", seed, i, &input, || {
            DateTime::local_ymd(y, mo, d)
        }));
        check_result(&run("utc_ymd", seed, i, &input, || {
            DateTime::utc_ymd(y, mo, d)
        }));

        // Field objects.
        let obj = any_date_object(&mut rng);
        check_result(&run("from_object_with", seed, i, &(obj, &opts), || {
            DateTime::from_object_with(obj, &opts)
        }));
        check_result(&run("local_with", seed, i, &(obj, &opts), || {
            DateTime::local_with(obj, &opts)
        }));
        let loc = any_locale_options(&mut rng);
        check_result(&run("utc_with", seed, i, &(obj, &loc), || {
            DateTime::utc_with(obj, &loc)
        }));
        if i % 16 == 0 {
            check_result(&run("from_object", seed, i, &obj, || {
                DateTime::from_object(obj)
            }));
        }
    }
}

#[test]
fn system_time_conversions() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = all_zones();
    let mut times: Vec<SystemTime> = vec![UNIX_EPOCH, SystemTime::now()];
    for secs in [
        0u64,
        1,
        8_640_000_000_000,
        8_640_000_000_001,
        8_640_000_000_000_000,
        u64::MAX / 4,
        u64::MAX,
    ] {
        for nanos in [0u32, 1, 999_999, 1_000_000, 999_999_999] {
            let d = StdDuration::new(secs, nanos);
            times.extend(UNIX_EPOCH.checked_add(d));
            times.extend(UNIX_EPOCH.checked_sub(d));
        }
    }
    for (i, t) in times.iter().enumerate() {
        check_result(&run("from_system_time", seed, i, t, || {
            DateTime::from_system_time(*t)
        }));
        check_result(&run("try_from", seed, i, t, || DateTime::try_from(*t)));
        let opts = any_dt_options(&mut rng, &zones);
        check_result(&run("from_system_time_with", seed, i, &(t, &opts), || {
            DateTime::from_system_time_with(*t, &opts)
        }));
    }
    for &ms in &[-MAX_TS, MAX_TS, 0, -1, 1] {
        let dt = DateTime::from_millis(ms).unwrap();
        // The platform may not represent the instant; it must not panic.
        if let Ok(t) = dt.to_system_time() {
            assert_eq!(DateTime::from_system_time(t).unwrap().to_millis(), ms);
        }
    }
}

#[test]
fn object_pairs_and_names() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    const KEYS: &[&str] = &[
        "year",
        "years",
        "quarter",
        "quarters",
        "month",
        "months",
        "week",
        "weeks",
        "day",
        "days",
        "hour",
        "hours",
        "minute",
        "minutes",
        "second",
        "seconds",
        "millisecond",
        "milliseconds",
        "weekday",
        "weekdays",
        "weekNumber",
        "weekNumbers",
        "weekYear",
        "weekYears",
        "ordinal",
        "localWeekday",
        "localWeekNumber",
        "localWeekYear",
        "Year",
        "YEAR",
        "week_number",
        "",
        "zone",
        "locale",
        "__proto__",
        "constructor",
        "toString",
    ];
    for i in 0..scaled(2) {
        let count = rng.below(6);
        let owned: Vec<(String, f64)> = (0..count)
            .map(|_| {
                let key = match rng.below(4) {
                    0 => any_text(&mut rng, &alphabet),
                    1 => mutated_pick(&mut rng, KEYS, &alphabet),
                    _ => rng.pick(KEYS).to_string(),
                };
                (key, any_f64(&mut rng))
            })
            .collect();
        let pairs: Vec<(&str, f64)> = owned.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        match run("DateObject::from_pairs", seed, i, &pairs, || {
            DateObject::from_pairs(&pairs)
        }) {
            Ok(obj) => {
                let _ = obj.is_empty();
                for field in FIELDS {
                    let _ = obj.get(field);
                }
                check_result(&run("from_object", seed, i, &obj, || {
                    DateTime::from_object(obj)
                }));
            }
            Err(e) => check_error(&e),
        }
        match run("DurationObject::from_pairs", seed, i, &pairs, || {
            DurationObject::from_pairs(&pairs)
        }) {
            Ok(obj) => {
                for unit in Unit::ALL {
                    let _ = obj.get(unit);
                }
                match run("Duration::from_object", seed, i, &obj, || {
                    Duration::from_object(obj)
                }) {
                    Ok(d) => check_duration(&d),
                    Err(e) => check_error(&e),
                }
            }
            Err(e) => check_error(&e),
        }

        let text = match rng.below(3) {
            0 => rng.pick(KEYS).to_string(),
            1 => mutated_pick(&mut rng, KEYS, &alphabet),
            _ => any_text(&mut rng, &alphabet),
        };
        if let Err(e) = run("Unit::from_str", seed, i, &text, || Unit::from_str(&text)) {
            check_error(&e);
        }
        if let Err(e) = run("DateField::from_str", seed, i, &text, || {
            DateField::from_str(&text)
        }) {
            check_error(&e);
        }
        if let Err(e) = run("Calendar::from_str", seed, i, &text, || {
            Calendar::from_str(&text)
        }) {
            check_error(&e);
        }
        if let Err(e) = run("NumberingSystem::from_str", seed, i, &text, || {
            NumberingSystem::from_str(&text)
        }) {
            check_error(&e);
        }
    }
    for unit in Unit::ALL {
        assert_eq!(Unit::from_str(unit.singular()).unwrap(), unit);
        assert_eq!(Unit::from_str(unit.plural()).unwrap(), unit);
        let _ = unit.to_string();
    }
}

#[test]
fn fixed_zones_and_week_settings() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let minutes: Vec<i32> = vec![
        i32::MIN,
        i32::MIN + 1,
        i32::MAX,
        -6000,
        -5999,
        5999,
        6000,
        6001,
        -1,
        0,
        1,
        330,
        840,
        -720,
        35_791_394,
        35_791_395,
        -35_791_394,
        -35_791_395,
    ];
    let dt = DateTime::from_millis(common::FIXED_NOW).unwrap();
    for (i, &m) in minutes.iter().enumerate() {
        let r = run("FixedOffsetZone::instance", seed, i, &m, || {
            FixedOffsetZone::instance(m)
        });
        assert_eq!(r.is_ok(), (-5999..=5999).contains(&m), "instance({m})");
        if let Ok(zone) = r {
            assert_eq!(zone.offset_minutes(), m);
            let _ = (
                zone.name(),
                zone.iana_name(),
                zone.kind(),
                zone.is_universal(),
            );
            for ts in I64_EXTREMES {
                assert_eq!(zone.offset_seconds(*ts), m * 60);
                let _ = zone.offset(*ts);
                let _ = zone.offset_name(*ts, OffsetNameFormat::Short, &Locale::resolve("en"));
                for style in [OffsetStyle::Narrow, OffsetStyle::Short, OffsetStyle::Techie] {
                    let _ = zone.format_offset(*ts, style);
                }
                let _ = zone.resolve_local(*ts);
            }
        }
        let _ = run("TimeZone::fixed", seed, i, &m, || TimeZone::fixed(m));
        check_result(&run("to_utc_offset", seed, i, &m, || dt.to_utc_offset(m)));
        check_result(&run("to_utc_keep_local", seed, i, &m, || {
            dt.to_utc_keep_local(m)
        }));
        check_result(&run("set_zone(i32)", seed, i, &m, || dt.set_zone(m)));
        let _ = run("override zone", seed, i, &m, || {
            SettingsOverride::new().zone(m).is_ok()
        });
        let _ = DateTimeOptions::new().zone(m);
    }
    for i in 0..scaled(20) {
        let m = rng.any_i64() as i32;
        let _ = run("FixedOffsetZone::instance", seed, i, &m, || {
            FixedOffsetZone::instance(m)
        });
        let weekend: Vec<u8> = (0..rng.below(12)).map(|_| rng.next_u64() as u8).collect();
        let (first, minimal) = (rng.next_u64() as u8, rng.next_u64() as u8);
        if let Ok(ws) = run(
            "WeekSettings::new",
            seed,
            i,
            &(first, minimal, &weekend),
            || WeekSettings::new(first, minimal, &weekend),
        ) {
            assert!((1..=7).contains(&ws.first_day()) && (1..=7).contains(&ws.minimal_days()));
            assert!(ws.weekend().iter().all(|d| (1..=7).contains(d)));
        }
    }
    for year in [
        i32::MIN,
        i32::MIN + 1,
        -101,
        -100,
        -1,
        0,
        1,
        60,
        99,
        100,
        1950,
        2050,
        i32::MAX,
    ] {
        let _scope = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(year));
        assert!(Settings::two_digit_cutoff_year() < 100);
        check_result(&DateTime::from_format("31/12/68", "dd/MM/yy"));
    }
}

// ---------------------------------------------------------------------
// Tests: math at the limits
// ---------------------------------------------------------------------

#[test]
fn datetime_math_at_the_limits() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = all_zones();
    let start_of_options = [
        StartOfOptions {
            use_locale_weeks: false,
        },
        StartOfOptions {
            use_locale_weeks: true,
        },
    ];

    for i in 0..scaled(8) {
        let dt = some_dt(&mut rng, &zones);
        let other = some_dt(&mut rng, &zones);

        let obj = any_date_object(&mut rng);
        check_result(&run("set", seed, i, &(&dt, obj), || dt.set(obj)));
        check_result(&run("set_checked", seed, i, &(&dt, obj), || {
            dt.set_checked(obj)
        }));

        let d = any_duration(&mut rng);
        let plus = run("plus", seed, i, &(&dt, &d), || dt.plus(&d));
        check_result(&plus);
        let minus = run("minus", seed, i, &(&dt, &d), || dt.minus(&d));
        check_result(&minus);
        check_result(&run("add", seed, i, &(&dt, &d), || &dt + &d));
        check_result(&run("sub", seed, i, &(&dt, &d), || &dt - &d));
        check_result(&run("add owned", seed, i, &(&dt, &d), || {
            dt.clone() + d.clone()
        }));
        check_result(&run("sub owned", seed, i, &(&dt, &d), || {
            dt.clone() - d.clone()
        }));
        let obj_d = any_duration_object(&mut rng);
        check_result(&run("plus object", seed, i, &(&dt, obj_d), || {
            dt.plus(obj_d)
        }));
        check_result(&run("minus object", seed, i, &(&dt, obj_d), || {
            dt.minus(obj_d)
        }));
        let ms = any_i64(&mut rng);
        check_result(&run("plus i64", seed, i, &(&dt, ms), || dt.plus(ms)));
        check_result(&run("minus i64", seed, i, &(&dt, ms), || dt.minus(ms)));
        let std_d = StdDuration::new(
            rng.next_u64() >> rng.below(64),
            rng.below(1_000_000_000) as u32,
        );
        check_result(&run("plus std", seed, i, &(&dt, std_d), || dt.plus(std_d)));
        check_result(&run("minus std", seed, i, &(&dt, std_d), || {
            dt.minus(std_d)
        }));

        for unit in Unit::ALL {
            for o in start_of_options {
                let start = run("start_of", seed, i, &(&dt, unit, o), || {
                    dt.start_of_with(unit, o)
                });
                let end = run("end_of", seed, i, &(&dt, unit, o), || {
                    dt.end_of_with(unit, o)
                });
                check_result(&start);
                check_result(&end);
                let _ = run("has_same", seed, i, &(&dt, &other, unit), || {
                    dt.has_same_with(&other, unit, o)
                });
            }
            let _ = run("has_same", seed, i, &(&dt, &other, unit), || {
                dt.has_same(&other, unit)
            });
            check_result(&dt.start_of(unit));
            check_result(&dt.end_of(unit));
        }

        let units = any_unit_set(&mut rng);
        let mut diff_options = DiffOptions::new().conversion_accuracy(
            *rng.pick(&[ConversionAccuracy::Casual, ConversionAccuracy::Longterm]),
        );
        if rng.coin() {
            diff_options = diff_options.locale(rng.pick::<&str>(LOCALES));
        }
        if rng.coin() {
            diff_options = diff_options.numbering_system(*rng.pick(&NUMBERINGS));
        }
        if let Some(matrix) = any_matrix(&mut rng).filter(|_| rng.coin()) {
            diff_options = diff_options.matrix(matrix);
        }
        for (a, b) in [(&dt, &other), (&other, &dt), (&dt, &dt)] {
            match run("diff", seed, i, &(a, b, units), || a.diff(b, units)) {
                Ok(d) => check_duration(&d),
                Err(e) => check_error(&e),
            }
            match run("diff_with", seed, i, &(a, b, units), || {
                a.diff_with(b, units, &diff_options)
            }) {
                Ok(d) => check_duration(&d),
                Err(e) => check_error(&e),
            }
            check_duration(&run("diff_millis", seed, i, &(a, b), || a.diff_millis(b)));
            check_duration(&run("sub dt", seed, i, &(a, b), || a - b));
            match run("until", seed, i, &(a, b), || a.until(b)) {
                Ok(interval) => check_interval(&interval),
                Err(e) => check_error(&e),
            }
            let _ = (a.equals(b), a == b, a < b, a.cmp(b));
        }
        for unit in Unit::ALL {
            match run("diff one unit", seed, i, &(&dt, &other, unit), || {
                dt.diff(&other, unit)
            }) {
                Ok(d) => check_duration(&d),
                Err(e) => check_error(&e),
            }
        }
        match run("diff_now", seed, i, &(&dt, units), || dt.diff_now(units)) {
            Ok(d) => check_duration(&d),
            Err(e) => check_error(&e),
        }
        match run("diff_now_with", seed, i, &(&dt, units), || {
            dt.diff_now_with(units, &diff_options)
        }) {
            Ok(d) => check_duration(&d),
            Err(e) => check_error(&e),
        }
        if let Ok(interval) = dt.until(&other) {
            match run("to_duration_with", seed, i, &(&interval, units), || {
                interval.to_duration_with(units, &diff_options)
            }) {
                Ok(d) => check_duration(&d),
                Err(e) => check_error(&e),
            }
        }
        let both = [dt.clone(), other.clone()];
        assert!(DateTime::min(&both).is_some() && DateTime::max(&both).is_some());
        assert!(DateTime::min(&[]).is_none() && DateTime::max(&[]).is_none());

        // Zone changes.
        let zone = rng.pick(&zones);
        check_dt(&run("to_utc", seed, i, &dt, || dt.to_utc()));
        check_dt(&run("to_local", seed, i, &dt, || dt.to_local()));
        check_result(&run("set_zone", seed, i, &(&dt, zone), || {
            dt.set_zone(zone)
        }));
        check_result(&run("set_zone_keep_local", seed, i, &(&dt, zone), || {
            dt.set_zone_keep_local(zone)
        }));
        let m = rng.range_i64(-6100, 6100) as i32;
        check_result(&run("to_utc_offset", seed, i, &(&dt, m), || {
            dt.to_utc_offset(m)
        }));
        check_result(&run("to_utc_keep_local", seed, i, &(&dt, m), || {
            dt.to_utc_keep_local(m)
        }));
        let loc = any_locale_options(&mut rng);
        check_result(&run("reconfigure", seed, i, &(&dt, &loc), || {
            dt.reconfigure(&loc)
        }));
        check_dt(&run("set_locale", seed, i, &dt, || {
            dt.set_locale(rng.clone().pick::<&str>(LOCALES))
        }));

        if i % 4 == 0 {
            run("outputs", seed, i, &dt, || exercise_outputs(&mut rng, &dt));
        }
    }
}

/// `to_zone` takes any zone without a `Result`, so a zone that answers
/// nonsense must still give a value that upholds the invariants.
#[test]
fn to_zone_with_a_hostile_zone() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = hostile_zones();
    let sane = sane_zones();
    for i in 0..scaled(20) {
        let dt = some_dt(&mut rng, &sane);
        let zone = rng.pick(&zones);
        let moved = run("to_zone", seed, i, &(&dt, zone), || dt.to_zone(zone));
        assert_eq!(moved.to_millis(), dt.to_millis());
        let offset = moved.offset_seconds();
        assert!(
            (-MAX_OFFSET_SECS..=MAX_OFFSET_SECS).contains(&offset),
            "offset {offset}"
        );
        run("outputs", seed, i, &(&dt, zone), || {
            let mut r = rng.clone();
            // Everything except the ISO read-back, which needs a real zone.
            let _ = (
                moved.to_iso(),
                moved.to_sql(),
                moved.to_rfc2822(),
                moved.to_http(),
            );
            let _ = (
                moved.to_format("yyyy-MM-dd HH:mm:ss ZZZ z ZZZZ ZZZZZ"),
                format!("{moved:?}"),
            );
            let _ = (
                moved.to_object(),
                moved.is_in_dst(),
                moved.get_possible_offsets().len(),
            );
            let _ = moved.to_locale_string(any_format_options(&mut r));
            let _ = (moved.to_relative(), moved.to_relative_calendar());
            for unit in Unit::ALL {
                let _ = (
                    moved.start_of(unit),
                    moved.end_of(unit),
                    moved.has_same(&dt, unit),
                );
            }
            let _ = moved.plus(any_duration(&mut r));
            let _ = moved.set(any_date_object(&mut r));
            let _ = moved.diff(&dt, any_unit_set(&mut r));
        });
    }
}

/// The `Zone` trait is public, so its methods are called directly too, with
/// any instant.
#[test]
fn zone_trait_methods_with_any_instant() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = all_zones();
    let locale = Locale::resolve("en-US");
    for i in 0..scaled(10) {
        let zone = rng.pick(&zones);
        let ts = any_i64(&mut rng);
        run("zone methods", seed, i, &(zone, ts), || {
            let _ = (zone.kind().as_str().len(), zone.name(), zone.iana_name());
            let _ = (zone.is_universal(), zone.is_valid(), zone.to_string());
            let _ = (zone.offset_seconds(ts), zone.offset(ts));
            let _ = zone.offset_name(ts, OffsetNameFormat::Short, &locale);
            let _ = zone.offset_name(ts, OffsetNameFormat::Long, &locale);
            for style in [OffsetStyle::Narrow, OffsetStyle::Short, OffsetStyle::Techie] {
                let _ = zone.format_offset(ts, style);
            }
            let _ = zone.resolve_local(ts);
            let _ = zone.equals(&TimeZone::UTC);
            let _ = (
                zone == zone,
                zone.as_fixed(),
                zone.as_iana().map(|z| z.source()),
            );
            let _ = format!("{zone:?}");
        });
    }
}

#[test]
fn sane_zones_keep_their_promises() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let mut zones = sane_zones();
    for tz in POSIX_ZONES {
        zones.push(TimeZone::custom(Arc::new(
            IanaZone::from_posix_tz(tz).unwrap(),
        )));
    }
    for i in 0..scaled(4) {
        let zone = rng.pick(&zones);
        let ts = any_i64(&mut rng);
        let offset = run("offset_seconds", seed, i, &(zone, ts), || {
            zone.offset_seconds(ts)
        });
        assert!(
            (-MAX_OFFSET_SECS..=MAX_OFFSET_SECS).contains(&offset),
            "{zone} gives {offset} at {ts}"
        );
        match run("resolve_local", seed, i, &(zone, ts), || {
            zone.resolve_local(ts)
        }) {
            xtime::LocalResolution::Unique { offset, .. } => {
                assert!(offset.abs() <= MAX_OFFSET_SECS);
            }
            xtime::LocalResolution::Ambiguous { earlier, later } => {
                assert!(earlier.1.abs() <= MAX_OFFSET_SECS && later.1.abs() <= MAX_OFFSET_SECS);
                assert!(earlier.0 <= later.0);
            }
            xtime::LocalResolution::Gap {
                offset_before,
                offset_after,
            } => {
                assert!(
                    offset_before.abs() <= MAX_OFFSET_SECS && offset_after.abs() <= MAX_OFFSET_SECS
                );
            }
        }
    }
}

#[test]
fn relative_time_at_the_limits() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = sane_zones();
    let ends = [
        -MAX_TS,
        -MAX_TS + 1,
        MAX_TS - 1,
        MAX_TS,
        0,
        common::FIXED_NOW,
    ];
    for (i, &a) in ends.iter().enumerate() {
        for &b in &ends {
            for zone in &zones {
                let opts = DateTimeOptions::new().zone(zone);
                let dt = DateTime::from_millis_with(a, &opts).unwrap();
                let base = DateTime::from_millis_with(b, &opts).unwrap();
                for unit in Unit::ALL {
                    for padding in [0, i64::MIN, i64::MAX, MAX_TS, -MAX_TS] {
                        let o = RelativeOptions::new()
                            .base(&base)
                            .unit(unit)
                            .padding(padding);
                        let _ = run("to_relative", seed, i, &(a, b, unit, padding), || {
                            (dt.to_relative_with(&o), dt.to_relative_calendar_with(&o))
                        });
                    }
                }
                let _ = (dt.to_relative(), dt.to_relative_calendar());
            }
        }
    }
    for i in 0..scaled(10) {
        let dt = some_dt(&mut rng, &zones);
        let base = some_dt(&mut rng, &zones);
        let o = any_relative_options(&mut rng, Some(&base));
        for r in run("to_relative", seed, i, &(&dt, &o), || {
            [dt.to_relative_with(&o), dt.to_relative_calendar_with(&o)]
        }) {
            if let Err(e) = r {
                check_error(&e);
            }
        }
        // A pinned clock at the limits.
        let now = *rng.pick(&[i64::MIN, i64::MAX, -MAX_TS, MAX_TS, 0]);
        let _scope = Settings::scoped(SettingsOverride::new().now(now));
        assert!((-MAX_TS..=MAX_TS).contains(&Settings::now()));
        let _ = run("to_relative at a far clock", seed, i, &(&dt, now), || {
            (
                dt.to_relative(),
                dt.to_relative_calendar(),
                dt.diff_now(Unit::Year),
            )
        });
        check_dt(&DateTime::now());
        check_dt(&DateTime::utc_now());
    }
}

// ---------------------------------------------------------------------
// Tests: durations
// ---------------------------------------------------------------------

#[test]
fn duration_values_at_the_limits() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    for (i, &v) in I64_EXTREMES.iter().enumerate() {
        for d in [
            Duration::from_years(v),
            Duration::from_quarters(v),
            Duration::from_months(v),
            Duration::from_weeks(v),
            Duration::from_days(v),
            Duration::from_hours(v),
            Duration::from_minutes(v),
            Duration::from_seconds(v),
            Duration::from_millis(v),
        ] {
            run("duration", seed, i, &d, || exercise_duration(&mut rng, &d));
        }
    }
    for (i, &v) in F64_EXTREMES.iter().enumerate() {
        for unit in Unit::ALL {
            let pairs = [(unit.plural(), v)];
            let Ok(obj) = DurationObject::from_pairs(&pairs) else {
                continue;
            };
            match Duration::from_object(obj) {
                Ok(d) => {
                    assert!(v.is_finite());
                    run("duration", seed, i, &d, || exercise_duration(&mut rng, &d));
                }
                Err(e) => {
                    assert!(!v.is_finite(), "{v} refused: {e}");
                    check_error(&e);
                }
            }
        }
    }
    for i in 0..scaled(4) {
        let d = any_duration(&mut rng);
        let e = any_duration(&mut rng);
        run("duration", seed, i, &d, || exercise_duration(&mut rng, &d));
        for r in run("duration math", seed, i, &(&d, &e), || {
            [
                d.plus(&e),
                d.minus(&e),
                d.clone() + e.clone(),
                d.clone() - e.clone(),
            ]
        }) {
            match r {
                Ok(sum) => check_duration(&sum),
                Err(err) => check_error(&err),
            }
        }
        let obj = any_duration_object(&mut rng);
        for r in [
            d.set(obj),
            d.plus(obj),
            d.minus(obj),
            d.plus(any_i64(&mut rng)),
        ] {
            match r {
                Ok(v) => check_duration(&v),
                Err(err) => check_error(&err),
            }
        }
        // A callback that answers nonsense.
        let answers = [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1e308,
            -0.0,
            5e-324,
        ];
        let mut k = rng.below(answers.len());
        let mapped = run("map_units", seed, i, &d, || {
            d.map_units(|v, _| {
                k = (k + 1) % answers.len();
                if k % 2 == 0 {
                    v * answers[k]
                } else {
                    answers[k]
                }
            })
        });
        match mapped {
            Ok(v) => check_duration(&v),
            Err(err) => check_error(&err),
        }
        match d.map_units(|v, _| v * 1e300) {
            Ok(v) => check_duration(&v),
            Err(err) => check_error(&err),
        }
        let std_d = StdDuration::new(
            rng.next_u64() >> rng.below(64),
            rng.below(1_000_000_000) as u32,
        );
        check_duration(&Duration::from(std_d));
        let _ = Duration::from(StdDuration::MAX).to_millis();
    }
    for i in 0..scaled(20) {
        let count = rng.below(12);
        let overrides: Vec<(Unit, Unit, f64)> = (0..count)
            .map(|_| {
                (
                    *rng.pick(&Unit::ALL),
                    *rng.pick(&Unit::ALL),
                    any_f64(&mut rng),
                )
            })
            .collect();
        for base in [ConversionAccuracy::Casual, ConversionAccuracy::Longterm] {
            match run("ConversionMatrix::custom", seed, i, &overrides, || {
                ConversionMatrix::custom(base, &overrides)
            }) {
                Ok(m) => {
                    for a in Unit::ALL {
                        for b in Unit::ALL {
                            if let Some(r) = m.ratio(a, b) {
                                assert!(r.is_finite(), "ratio {a}/{b} = {r}");
                            }
                        }
                    }
                    let opts = DurationOptions::new().matrix(m);
                    let d = Duration::from_object_with(any_duration_object(&mut rng), &opts);
                    if let Ok(d) = d {
                        run("duration with matrix", seed, i, &(&d, &overrides), || {
                            exercise_duration(&mut rng, &d)
                        });
                        let dt = DateTime::from_millis(common::FIXED_NOW).unwrap();
                        check_result(&dt.plus(&d));
                    }
                }
                Err(e) => check_error(&e),
            }
        }
    }
}

#[test]
fn duration_text_never_panics() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let mut inputs: Vec<String> = SAMPLES.iter().map(|s| s.to_string()).collect();
    inputs.extend(around_cap(MAX_TEXT_INPUT));
    for n in EXTREME_NUMBERS {
        for shape in [
            "P{}Y",
            "P{}M",
            "P{}W",
            "P{}D",
            "PT{}H",
            "PT{}M",
            "PT{}S",
            "PT0.{}S",
            "-P{}D",
            "P-{}D",
            "{}:00",
            "00:{}",
            "00:00:{}",
            "00:00:00.{}",
            "T{}",
            "PT{}.{}S",
        ] {
            inputs.push(shape.replace("{}", n));
        }
    }
    let total = inputs.len() + scaled(1);
    for i in 0..total {
        let text = match inputs.get(i) {
            Some(text) => text.clone(),
            None => any_text(&mut rng, &alphabet),
        };
        let opts = any_duration_options(&mut rng);
        for r in run("Duration text", seed, i, &text, || {
            [
                Duration::from_iso(&text),
                Duration::from_iso_with(&text, &opts),
                Duration::from_iso_time(&text),
                Duration::from_iso_time_with(&text, &opts),
                text.parse::<Duration>(),
            ]
        }) {
            match r {
                Ok(d) => {
                    assert!(
                        text.len() <= MAX_TEXT_INPUT,
                        "accepted {} bytes",
                        text.len()
                    );
                    check_duration(&d);
                    let _ = (d.to_iso(), d.to_iso_time(), d.to_millis(), d.to_human());
                }
                Err(e) => check_error(&e),
            }
        }
    }
}

#[test]
fn format_strings_never_panic() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let zones = sane_zones();
    let mut formats: Vec<String> = FORMATS.iter().map(|s| s.to_string()).collect();
    formats.extend(around_cap(MAX_FORMAT_STRING));
    for len in [
        MAX_FORMAT_STRING - 1,
        MAX_FORMAT_STRING,
        MAX_FORMAT_STRING + 1,
        70_000,
    ] {
        for unit in [
            "y", "ZZZZZ ", "FFFF ", "z ", "'", "''", "'a", "EEEE", "MMMM ", "X ", "ffff", "S",
            "é'", "月",
        ] {
            formats.push(of_len(unit, len));
        }
    }
    let total = formats.len() + scaled(2);
    for i in 0..total {
        let fmt = match formats.get(i) {
            Some(fmt) => fmt.clone(),
            None => any_format(&mut rng, &alphabet),
        };
        let dt = some_dt(&mut rng, &zones);
        let overrides = FormatOverrides::new().locale(rng.pick::<&str>(LOCALES));
        let out = run("to_format", seed, i, &(&fmt, &dt), || dt.to_format(&fmt));
        // Linear in the format: no token writes more than a locale name, a
        // zone name or a full preset.
        assert!(
            out.len() <= 200 * fmt.len().min(MAX_FORMAT_STRING) + 200,
            "to_format wrote {} bytes for a format of {}",
            out.len(),
            fmt.len()
        );
        let _ = run("to_format_with", seed, i, &(&fmt, &dt), || {
            dt.to_format_with(&fmt, &overrides)
        });
        let loc = any_locale_options(&mut rng);
        let expanded = run("expand_format", seed, i, &fmt, || {
            DateTime::expand_format(&fmt, &loc)
        });
        assert!(expanded.len() <= 200 * fmt.len().min(MAX_FORMAT_STRING) + 200);
        let _ = run("parse_format_for_opts", seed, i, &loc, || {
            DateTime::parse_format_for_opts(any_format_options(&mut rng.clone()), &loc)
        });

        let d = any_duration(&mut rng);
        // A value prints at most the 309 digits of the largest float, in a
        // numbering system whose digits take up to four bytes.
        let out = run("Duration::to_format", seed, i, &(&fmt, &d), || {
            d.to_format(&fmt)
        });
        assert!(
            out.len() <= 1300 * fmt.len().min(MAX_FORMAT_STRING) + 1300,
            "Duration::to_format wrote {} bytes for a format of {}",
            out.len(),
            fmt.len()
        );
        for floor in [false, true] {
            for sign_mode in [
                SignMode::Negative,
                SignMode::All,
                SignMode::NegativeLargestOnly,
            ] {
                let o = DurationFormatOptions { floor, sign_mode };
                let _ = run("Duration::to_format_with", seed, i, &(&fmt, &d, o), || {
                    d.to_format_with(&fmt, o)
                });
            }
        }

        if i < formats.len() || i % 4 == 0 {
            let interval = Interval::from_date_times(&dt, &dt);
            if let Ok(interval) = interval {
                let _ = run("Interval::to_format", seed, i, &fmt, || {
                    (
                        interval.to_format(&fmt),
                        interval.to_format_with(&fmt, &fmt),
                    )
                });
            }
        }
    }
}

// ---------------------------------------------------------------------
// Tests: text entry points
// ---------------------------------------------------------------------

#[test]
fn datetime_text_never_panics() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let zones = all_zones();
    let mut inputs: Vec<String> = SAMPLES.iter().map(|s| s.to_string()).collect();
    inputs.extend(around_cap(MAX_TEXT_INPUT));
    // Truncation at every character boundary of every sample.
    for sample in SAMPLES {
        for (at, _) in sample.char_indices() {
            inputs.push(sample[..at].to_string());
        }
    }
    let total = inputs.len() + scaled(1);
    for i in 0..total {
        let text = match inputs.get(i) {
            Some(text) => text.clone(),
            None => any_text(&mut rng, &alphabet),
        };
        let opts = any_dt_options(&mut rng, &zones);
        let results = run("DateTime text", seed, i, &(&text, &opts), || {
            [
                DateTime::from_iso(&text),
                DateTime::from_iso_with(&text, &opts),
                DateTime::from_rfc2822(&text),
                DateTime::from_rfc2822_with(&text, &opts),
                DateTime::from_http(&text),
                DateTime::from_http_with(&text, &opts),
                DateTime::from_sql(&text),
                DateTime::from_sql_with(&text, &opts),
                text.parse::<DateTime>(),
            ]
        });
        for r in &results {
            if r.is_ok() {
                assert!(
                    text.len() <= MAX_TEXT_INPUT,
                    "accepted {} bytes",
                    text.len()
                );
            }
            check_result(r);
        }
    }
}

#[test]
fn from_format_never_panics() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let zones = all_zones();
    let sane = sane_zones();
    let mut cases: Vec<(String, String)> = Vec::new();
    for text in around_cap(MAX_FORMAT_INPUT).into_iter().step_by(3) {
        cases.push((text, "yyyy".to_string()));
    }
    for fmt in around_cap(MAX_FORMAT_STRING).into_iter().step_by(3) {
        cases.push(("2020".to_string(), fmt));
    }
    // Around the token cap: `d` tokens separated by a literal.
    for tokens in [
        MAX_PARSE_TOKENS / 2 - 1,
        MAX_PARSE_TOKENS / 2,
        MAX_PARSE_TOKENS / 2 + 1,
        MAX_PARSE_TOKENS,
    ] {
        cases.push(("1 ".repeat(tokens), "d ".repeat(tokens)));
        cases.push(("1".repeat(tokens), "dM".repeat(tokens / 2)));
    }
    let total = cases.len() + scaled(2);
    for i in 0..total {
        let (text, fmt) = match cases.get(i) {
            Some(case) => case.clone(),
            None => {
                let fmt = any_format(&mut rng, &alphabet);
                let text = match rng.below(4) {
                    // A text that the format itself wrote, then damaged.
                    0 | 1 => {
                        let written = some_dt(&mut rng, &sane).to_format(&fmt);
                        if rng.coin() {
                            written
                        } else {
                            mutated(&mut rng, &written, &alphabet)
                        }
                    }
                    _ => any_text(&mut rng, &alphabet),
                };
                (text, fmt)
            }
        };
        let opts = any_dt_options(&mut rng, &zones);
        let r = run("from_format", seed, i, &(&text, &fmt, &opts), || {
            DateTime::from_format_with(&text, &fmt, &opts)
        });
        if r.is_ok() {
            assert!(text.len() <= MAX_FORMAT_INPUT && fmt.len() <= MAX_FORMAT_STRING);
        }
        check_result(&r);
        if i % 8 == 0 {
            check_result(&run("from_format", seed, i, &(&text, &fmt), || {
                DateTime::from_format(&text, &fmt)
            }));
        }
        let explain = run(
            "from_format_explain",
            seed,
            i,
            &(&text, &fmt, &opts),
            || DateTime::from_format_explain(&text, &fmt, &opts),
        );
        if let Some(e) = &explain.error {
            check_error(e);
        }
        let _ = format!("{explain:?}").len();
        assert!(explain.tokens.len() <= MAX_FORMAT_STRING + 1);

        let loc = any_locale_options(&mut rng);
        match run("TokenParser::new", seed, i, &(&fmt, &loc), || {
            TokenParser::new(&fmt, &loc)
        }) {
            Ok(parser) => {
                assert!(fmt.len() <= MAX_FORMAT_STRING);
                let _ = (
                    parser.format().len(),
                    parser.locale().len(),
                    parser.tokens().len(),
                );
                let _ = parser.pattern().len();
                let _ = format!("{parser:?}").len();
                check_result(&run("from_format_parser", seed, i, &(&text, &fmt), || {
                    DateTime::from_format_parser(&text, &parser, &opts)
                }));
            }
            Err(e) => check_error(&e),
        }
    }
}

#[test]
fn zone_text_never_panics() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let dt = DateTime::from_millis(common::FIXED_NOW).unwrap();
    let mut inputs: Vec<String> = SAMPLES.iter().map(|s| s.to_string()).collect();
    inputs.extend(around_cap(MAX_ZONE_NAME));
    inputs.extend(around_cap(MAX_TEXT_INPUT).into_iter().step_by(5));
    for name in [
        "../../etc/passwd",
        "/etc/passwd",
        "America/../../etc/shadow",
        "America/New_York\0",
        "America\\New_York",
        "C:\\Windows\\System32",
        "C:/zoneinfo/UTC",
        "localtime",
        "posix/America/New_York",
        "right/UTC",
        "posixrules",
        "zone.tab",
        "tzdata.zi",
        "+VERSION",
        ".",
        "..",
        "./UTC",
        "America//New_York",
        "America/New_York/",
        "/",
        "//",
        "a/b/c/d/e",
        "America/New York",
        "america/new_york",
        "AMERICA/NEW_YORK",
        "Ａmerica/New_York",
        "America/New_York\u{301}",
        "UTC+",
        "UTC+:",
        "UTC+1:",
        "UTC+1:60",
        "UTC+100",
        "UTC+99:59",
        "UTC+99:60",
        "UTC-99:59:59",
        "utc+٣",
        "GMT+5",
        "Z",
        "z",
        "+05:30",
        "-0530",
        "+24",
        "EST",
        "EST5EDT",
        "nul",
        "CON",
        "COM1",
    ] {
        inputs.push(name.to_string());
        inputs.push(format!("{name}{}", "/x".repeat(140)));
    }
    let total = inputs.len() + scaled(1);
    for i in 0..total {
        let text = match inputs.get(i) {
            Some(text) => text.clone(),
            None => any_text(&mut rng, &alphabet),
        };
        run("zone text", seed, i, &text, || {
            for r in [
                TimeZone::parse(&text),
                TimeZone::iana(&text),
                text.parse::<TimeZone>(),
            ] {
                match r {
                    Ok(zone) => {
                        assert!(text.len() <= MAX_TEXT_INPUT);
                        let offset = zone.offset_seconds(common::FIXED_NOW);
                        assert!(offset.abs() <= MAX_OFFSET_SECS);
                    }
                    Err(e) => check_error(&e),
                }
            }
            match IanaZone::create(&text) {
                Ok(zone) => {
                    assert!(text.len() <= MAX_ZONE_NAME, "accepted the name {text:?}");
                    assert!(!text.contains("..") && !text.starts_with('/') && !text.contains('\0'));
                    assert!(zone.offset_seconds(common::FIXED_NOW).abs() <= MAX_OFFSET_SECS);
                }
                Err(e) => check_error(&e),
            }
            let valid = IanaZone::is_valid_zone(&text);
            let normalized = IanaZone::normalize_zone(&text);
            assert_eq!(
                valid,
                normalized.is_some(),
                "is_valid_zone and normalize_zone disagree"
            );
            let _ = Info::is_valid_iana_zone(&text);
            let _ = Info::normalize_zone(text.as_str());
            let _ = Info::has_dst(text.as_str());
            match IanaZone::from_posix_tz(&text) {
                Ok(zone) => {
                    for ts in I64_EXTREMES {
                        assert!(zone.offset_seconds(*ts).abs() <= MAX_OFFSET_SECS);
                        let _ = zone.resolve_local(*ts);
                    }
                    let _ = (zone.name(), zone.source());
                    check_result(&dt.set_zone(&zone));
                }
                Err(e) => check_error(&e),
            }
            match IanaZone::from_tzif_bytes(&text, text.as_bytes()) {
                Ok(_) => {}
                Err(e) => check_error(&e),
            }
            let _ = FixedOffsetZone::parse_specifier(&text);
            check_result(&dt.set_zone(text.as_str()));
            check_result(&dt.set_zone_keep_local(text.as_str()));
            check_result(&dt.set_zone(text.clone()));
            let _ = DateTimeOptions::new().zone(text.as_str());
            match SettingsOverride::new().zone(text.as_str()) {
                Ok(o) => {
                    let _scope = Settings::scoped(o);
                    check_dt(&DateTime::now());
                }
                Err(e) => check_error(&e),
            }
        });
    }
}

#[test]
fn locale_text_never_panics() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let dt = DateTime::from_millis(common::FIXED_NOW).unwrap();
    let mut inputs: Vec<String> = LOCALES.iter().map(|s| s.to_string()).collect();
    inputs.extend(SAMPLES.iter().map(|s| s.to_string()));
    inputs.extend(around_cap(MAX_LOCALE_TAG));
    for len in [MAX_LOCALE_TAG - 1, MAX_LOCALE_TAG, MAX_LOCALE_TAG + 1, 5000] {
        for unit in ["en-", "a-", "-u-nu-arab", "x-", "ab-cd-", "-"] {
            inputs.push(of_len(unit, len).trim_end().to_string());
        }
    }
    let total = inputs.len() + scaled(1);
    for i in 0..total {
        let tag = match inputs.get(i) {
            Some(tag) => tag.clone(),
            None => match rng.below(3) {
                0 => mutated_pick(&mut rng, LOCALES, &alphabet),
                1 => {
                    let set: Vec<char> = "abcdeuxnEN-_019".chars().collect();
                    random_text(&mut rng, &set, 30)
                }
                _ => any_text(&mut rng, &alphabet),
            },
        };
        run("locale text", seed, i, &tag, || {
            let locale = Locale::resolve(&tag);
            assert!(
                locale.tag().len() <= MAX_LOCALE_TAG,
                "tag {:?}",
                locale.tag()
            );
            assert!(!locale.data().tag.is_empty());
            let _ = Locale::is_available(&tag);
            let moved = dt.set_locale(&tag);
            assert!(moved.locale().len() <= MAX_LOCALE_TAG);
            let _ = (
                moved.to_format("DDDD tttt"),
                moved.to_locale_string(FormatOptions::DATETIME_HUGE),
            );
            let _ = (
                moved.to_relative(),
                moved.month_long(),
                moved.local_week_number(),
            );
            let loc = LocaleOptions::new().locale(&tag);
            check_result(&dt.reconfigure(&loc));
            let _ = DateTime::expand_format("D t", &loc);
            let _ = TokenParser::new("DDD", &loc);
            let _ = (
                Info::months(MonthWidth::Long, &loc),
                Info::get_start_of_week(&loc),
            );
            let _ = Duration::from_object_with(
                DurationObject::new().hours(1),
                &DurationOptions::new().locale(&tag),
            )
            .map(|d| d.to_human());
            let _ = RelativeOptions::new().locale(&tag);
            let _ = FormatOverrides::new().locale(&tag);
            let _scope = Settings::scoped(SettingsOverride::new().locale(&tag));
            let now = DateTime::now();
            assert!(now.locale().len() <= MAX_LOCALE_TAG);
            let _ = (
                now.to_locale_string(FormatOptions::DATE_FULL),
                Settings::default_locale(),
            );
        });
    }
}

// ---------------------------------------------------------------------
// Tests: TZif bytes
// ---------------------------------------------------------------------

fn tzif_samples() -> Vec<Vec<u8>> {
    let mut out = vec![zone_support::Raw::sample().build()];
    let mut v1 = zone_support::Raw::sample();
    v1.version = 0;
    v1.times = vec![-1_000_000, 1_583_650_800, 1_604_210_400];
    out.push(v1.build());
    #[cfg(feature = "embedded-tzdb")]
    {
        let blob = zone_support::blob::read();
        for name in [
            "America/New_York",
            "Australia/Lord_Howe",
            "Africa/Casablanca",
            "Etc/UTC",
            "Asia/Tehran",
        ] {
            out.push(blob.tzif(name).to_vec());
        }
    }
    out
}

#[test]
fn tzif_bytes_never_panic() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let samples = tzif_samples();
    let dt = DateTime::from_millis(common::FIXED_NOW).unwrap();
    let mut inputs: Vec<Vec<u8>> = vec![
        Vec::new(),
        b"TZif".to_vec(),
        vec![0; 44],
        vec![0xff; 4096],
        vec![0; MAX_TZIF_FILE - 1],
        vec![0; MAX_TZIF_FILE],
        vec![0; MAX_TZIF_FILE + 1],
    ];
    for extra in [MAX_TZIF_FILE - 1, MAX_TZIF_FILE, MAX_TZIF_FILE + 1] {
        // A valid file padded to the cap.
        let mut bytes = samples[0].clone();
        bytes.resize(extra, b'\n');
        inputs.push(bytes);
    }
    let total = inputs.len() + scaled(4);
    for i in 0..total {
        let bytes = match inputs.get(i) {
            Some(bytes) => bytes.clone(),
            None => {
                let mut bytes = rng.pick(&samples).clone();
                match rng.below(6) {
                    0 => bytes = (0..rng.below(300)).map(|_| rng.next_u64() as u8).collect(),
                    1 => bytes.truncate(rng.below(bytes.len() + 1)),
                    _ => {
                        for _ in 0..1 + rng.below(6) {
                            let at = rng.below(bytes.len());
                            match rng.below(5) {
                                0 => bytes[at] = rng.next_u64() as u8,
                                1 => bytes[at] ^= 1 << rng.below(8),
                                2 => bytes[at] = *rng.pick(&[0, 1, 0x7f, 0x80, 0xff]),
                                3 => {
                                    // Overwrite four bytes with an extreme number.
                                    let v = *rng.pick(&[
                                        0u32,
                                        1,
                                        255,
                                        256,
                                        4096,
                                        4097,
                                        0x7fff_ffff,
                                        0x8000_0000,
                                        u32::MAX,
                                    ]);
                                    for (k, b) in v.to_be_bytes().iter().enumerate() {
                                        if let Some(slot) = bytes.get_mut(at + k) {
                                            *slot = *b;
                                        }
                                    }
                                }
                                _ => {
                                    bytes.insert(at, rng.next_u64() as u8);
                                }
                            }
                        }
                    }
                }
                bytes
            }
        };
        let name = if rng.below(8) == 0 {
            "../x"
        } else {
            "Fuzz/Zone"
        };
        let label = (
            bytes.len(),
            bytes.iter().take(64).copied().collect::<Vec<u8>>(),
        );
        match run("from_tzif_bytes", seed, i, &label, || {
            IanaZone::from_tzif_bytes(name, &bytes)
        }) {
            Ok(zone) => {
                assert!(
                    bytes.len() <= MAX_TZIF_FILE,
                    "accepted {} bytes",
                    bytes.len()
                );
                run("tzif zone lookups", seed, i, &label, || {
                    for _ in 0..40 {
                        let ts = any_i64(&mut rng);
                        let offset = zone.offset_seconds(ts);
                        assert!(offset.abs() <= MAX_OFFSET_SECS, "offset {offset} at {ts}");
                        let _ = zone.resolve_local(ts);
                        let _ =
                            zone.offset_name(ts, OffsetNameFormat::Short, &Locale::resolve("en"));
                    }
                    let moved = dt.set_zone(&zone);
                    check_result(&moved);
                    if let Ok(moved) = moved {
                        for unit in Unit::ALL {
                            check_result(&moved.start_of(unit));
                        }
                        check_result(&moved.plus(any_duration(&mut rng)));
                        let _ = moved.to_format("ZZZZ ZZZZZ z");
                    }
                });
            }
            Err(e) => check_error(&e),
        }
    }
}

// ---------------------------------------------------------------------
// Tests: intervals (tolerant of the "not implemented" stub)
// ---------------------------------------------------------------------

fn exercise_interval(rng: &mut Rng, interval: &Interval, other: &Interval, probe: &DateTime) {
    let _ = (interval.start().to_millis(), interval.end().to_millis());
    let _ = (
        interval.last_date_time(),
        interval.length_millis(),
        interval.is_empty(),
    );
    for unit in Unit::ALL {
        let _ = (
            interval.length(unit),
            interval.count(unit),
            interval.has_same(unit),
        );
        let _ = interval.count_with(
            unit,
            StartOfOptions {
                use_locale_weeks: true,
            },
        );
    }
    let _ = (
        interval.is_after(probe),
        interval.is_before(probe),
        interval.contains(probe),
    );
    let _ = interval.set(Some(probe), None);
    let _ = interval.set(None, Some(probe));
    let _ = interval.set(None, None);
    let _ = (
        interval.overlaps(other),
        interval.abuts_start(other),
        interval.abuts_end(other),
    );
    let _ = (
        interval.engulfs(other),
        interval.equals(other),
        interval == other,
    );
    let _ = (interval.intersection(other), interval.union(other));
    let both = [interval.clone(), other.clone(), interval.clone()];
    let _ = (
        interval.difference(&both),
        Interval::merge(&both),
        Interval::xor(&both),
    );
    let _ = interval.split_at(&[probe.clone(), probe.clone(), other.start().clone()]);
    let _ = interval.to_duration(any_unit_set(rng));
    let _ = interval.map_endpoints(|dt| dt.plus(any_duration(&mut rng.clone())));
    let _ = interval.map_endpoints(|_| Err(xtime::Error::custom("no", None)));
    let _ = (
        interval.to_iso(),
        interval.to_iso_date(),
        interval.to_iso_time(),
    );
    let iso = any_iso_options(rng);
    let _ = (interval.to_iso_with(&iso), interval.to_iso_time_with(&iso));
    let _ = (format!("{interval}"), format!("{interval:?}"));
    let _ = interval.to_locale_string(any_format_options(rng));
    let _ = interval.to_format(rng.pick::<&str>(FORMATS));

    // Splitting is lazy: a huge count must not allocate, and a step that
    // does not advance must end.
    for parts in [0, 1, 2, 7, u32::MAX] {
        if let Ok(pieces) = interval.divide_equally(parts) {
            assert!(pieces.take(2000).count() <= 2000);
        }
    }
    let steps = [
        Duration::from_millis(0),
        Duration::from_millis(1),
        Duration::from_millis(-1),
        Duration::from_days(1),
        Duration::from_years(-1),
        Duration::from_years(i64::MAX),
        any_duration(rng),
    ];
    for step in steps {
        if let Ok(pieces) = interval.split_by(&step) {
            let mut last_end = None;
            for piece in pieces.take(2000) {
                assert!(piece.start() <= piece.end());
                if let Some(last) = last_end {
                    assert!(piece.end().to_millis() > last, "split_by does not advance");
                }
                last_end = Some(piece.end().to_millis());
            }
        }
    }
}

#[test]
fn interval_entry_points_never_panic() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let zones = all_zones();
    let mut inputs: Vec<String> = SAMPLES.iter().map(|s| s.to_string()).collect();
    inputs.extend(around_cap(MAX_INTERVAL_INPUT).into_iter().step_by(2));
    inputs.extend(around_cap(MAX_TEXT_INPUT).into_iter().step_by(4));
    for len in [MAX_TEXT_INPUT - 1, MAX_TEXT_INPUT, MAX_TEXT_INPUT + 1] {
        // Each half around its own cap.
        inputs.push(format!("{}/{}", of_len("1", len), of_len("1", len)));
        inputs.push(format!("2007-03-01T13:00:00Z/{}", of_len("P1Y", len)));
        inputs.push(format!("{}/2007-03-01T13:00:00Z", of_len("P1Y", len)));
    }
    inputs.push("/".repeat(3000));
    let total = inputs.len() + scaled(2);
    for i in 0..total {
        let text = match inputs.get(i) {
            Some(text) => text.clone(),
            None => match rng.below(3) {
                0 => format!(
                    "{}/{}",
                    any_text(&mut rng, &alphabet),
                    any_text(&mut rng, &alphabet)
                ),
                _ => any_text(&mut rng, &alphabet),
            },
        };
        let opts = any_dt_options(&mut rng, &zones);
        for r in run("Interval text", seed, i, &(&text, &opts), || {
            [
                Interval::from_iso(&text),
                Interval::from_iso_with(&text, &opts),
                text.parse::<Interval>(),
            ]
        }) {
            match r {
                Ok(interval) => {
                    assert!(
                        text.len() <= MAX_INTERVAL_INPUT,
                        "accepted {} bytes",
                        text.len()
                    );
                    check_interval(&interval);
                }
                Err(e) => check_error(&e),
            }
        }
    }
    for i in 0..scaled(20) {
        let a = some_dt(&mut rng, &zones);
        let b = some_dt(&mut rng, &zones);
        let d = any_duration(&mut rng);
        let built = run("Interval constructors", seed, i, &(&a, &b, &d), || {
            [
                Interval::from_date_times(&a, &b),
                Interval::from_date_times(&b, &a),
                Interval::from_date_times(&a, &a),
                Interval::after(&a, &d),
                Interval::before(&a, &d),
                Interval::after(&a, any_duration_object(&mut rng)),
                Interval::before(&a, any_i64(&mut rng)),
                a.until(&b),
            ]
        });
        let intervals: Vec<Interval> = built
            .into_iter()
            .filter_map(|r| match r {
                Ok(interval) => {
                    check_interval(&interval);
                    Some(interval)
                }
                Err(e) => {
                    check_error(&e);
                    None
                }
            })
            .collect();
        for interval in &intervals {
            let other = rng.pick(&intervals).clone();
            run("Interval methods", seed, i, &(interval, &other), || {
                exercise_interval(&mut rng, interval, &other, &b)
            });
        }
    }
}

// ---------------------------------------------------------------------
// Tests: hostile embedder (locale data, clock, scopes)
// ---------------------------------------------------------------------

fn many(n: f64) -> PluralCategory {
    // An answer that depends on the bits, so every category is returned.
    match n.to_bits() % 6 {
        0 => PluralCategory::Zero,
        1 => PluralCategory::One,
        2 => PluralCategory::Two,
        3 => PluralCategory::Few,
        4 => PluralCategory::Many,
        _ => PluralCategory::Other,
    }
}

/// Registers locale data under `tag`: every name is `text`, every preset
/// and join pattern is `pattern`, every unit and relative-time pattern is
/// `unit`, every list pattern is `list`. Returns what `Locale::register`
/// said.
fn register_hostile_locale(
    tag: &'static str,
    text: &str,
    pattern: &str,
    unit: &str,
    list: &str,
) -> Result<(), xtime::Error> {
    let mut data = Locale::resolve("en-US").data().clone();
    let s = || std::borrow::Cow::Owned(text.to_string());
    let p = || std::borrow::Cow::Owned(pattern.to_string());
    let u = || std::borrow::Cow::Owned(unit.to_string());
    let l = || std::borrow::Cow::Owned(list.to_string());
    data.tag = tag.into();
    for widths in [&mut data.months.format, &mut data.months.standalone] {
        for names in [&mut widths.long, &mut widths.short, &mut widths.narrow] {
            for name in names.iter_mut() {
                *name = s();
            }
        }
    }
    for widths in [&mut data.weekdays.format, &mut data.weekdays.standalone] {
        for names in [&mut widths.long, &mut widths.short, &mut widths.narrow] {
            for name in names.iter_mut() {
                *name = s();
            }
        }
    }
    data.meridiems = [s(), s()];
    for era in data.eras.iter_mut() {
        *era = [s(), s()];
    }
    data.decimal_separator = text.chars().next().unwrap_or('.');
    data.group_separator = s();
    data.min_grouping_digits = if text.len() % 2 == 0 { 0 } else { 255 };
    data.plural = PluralRule::Custom(many);
    let pt = &mut data.patterns;
    for slot in [
        &mut pt.date_short,
        &mut pt.date_med,
        &mut pt.date_med_with_weekday,
        &mut pt.date_full,
        &mut pt.date_huge,
        &mut pt.time_simple,
        &mut pt.time_with_seconds,
        &mut pt.time_24_simple,
        &mut pt.time_24_with_seconds,
        &mut pt.time_12_simple,
        &mut pt.time_12_with_seconds,
        &mut pt.time_with_seconds_zoned,
        &mut pt.time_24_with_seconds_zoned,
        &mut pt.zone_join,
        &mut pt.datetime_join_short,
        &mut pt.datetime_join_med,
        &mut pt.datetime_join_full,
        &mut pt.datetime_join_huge,
        &mut pt.datetime_med_with_weekday,
        &mut pt.range_separator,
    ] {
        *slot = p();
    }
    let forms = |forms: &mut xtime::PluralForms| {
        forms.zero = Some(u());
        forms.one = None;
        forms.two = Some(u());
        forms.few = Some(u());
        forms.many = None;
        forms.other = u();
    };
    for per_unit in data
        .relative
        .future
        .iter_mut()
        .chain(data.relative.past.iter_mut())
    {
        for f in per_unit.iter_mut() {
            forms(f);
        }
    }
    for per_unit in data.relative.auto.iter_mut() {
        for per_width in per_unit.iter_mut() {
            for word in per_width.iter_mut() {
                *word = Some(s());
            }
        }
    }
    for per_unit in data.units.units.iter_mut() {
        for f in per_unit.iter_mut() {
            forms(f);
        }
    }
    for list in data.lists.iter_mut() {
        list.pair = l();
        list.start = l();
        list.middle = l();
        list.end = l();
    }
    Locale::register(data)
}

#[test]
fn hostile_locale_data() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let zones = sane_zones();
    // Private-use language subtags: no other test resolves these.
    let big = "y".repeat(20_000);
    // One byte over the per-string cap.
    let wide = "y".repeat(257);
    // As long as the total cap allows for a locale filled with one string.
    let full = "é".repeat(40);
    // (tag, names, preset and join patterns, unit patterns, list patterns,
    // accepted by `Locale::register`).
    let cases: [(&'static str, &str, &str, &str, &str, bool); 16] = [
        ("qaa", "", "", "", "{0}{1}", true),
        ("qab", "x", "{0}", "{0}", "{1}{0}", true),
        (
            "qad",
            "yyyy MMMM",
            "D DD DDD DDDD t tt ttt tttt T TT TTT TTTT f ff fff ffff F FF FFF FFFF",
            "{0} D DD yyyy",
            "{0} yyyy {1}",
            true,
        ),
        (
            "qae",
            "'",
            "'{0}' ''' {1} 'yyyy",
            "'{0}",
            "'{0}' ''' {1} '",
            true,
        ),
        (
            "qag",
            "٣",
            "yyyy{0}MM{1}dd HH:mm:ss.SSS ZZZZZ z a G EEEE {2} {00} {0",
            "٣{0}٣",
            "{1}٣{0}",
            true,
        ),
        (
            "qai",
            "0123456789",
            "0123456789 {0} h hh H HH a",
            "0",
            "{0}{1}",
            true,
        ),
        ("qaj", &full, &full, &full, "{0}{1}", true),
        (
            "qak",
            "\u{202e}\u{301}\u{200f}",
            "\u{202e}{1}\u{301}{0}",
            "\u{202e}{0}",
            "{1}\u{202e}{0}",
            true,
        ),
        // Refused: repeated or malformed placeholders (C3), control
        // characters, strings over the caps.
        (
            "qac",
            "1",
            "{0}{1}{0}{1}{0}{1}{0}{1}",
            "{0}",
            "{0}{1}",
            false,
        ),
        (
            "qal",
            "1",
            "{0} {1}",
            "{0}",
            "{0} {1}{1}{1}{1}{1}{1}{1}",
            false,
        ),
        ("qam", "1", "{0} {1}", "{0}{0}", "{0} {1}", false),
        ("qan", "1", "{0} {1}", "{0}", "{0} {1} {2}", false),
        (
            "qaf",
            "\0\n\u{202e}\u{301}",
            "{0}\0{1}\u{301}{{{0}}}{9}{-1}{",
            "{0}",
            "{0}{1}",
            false,
        ),
        ("qah", &big, &big, "{0}", "{0}{1}", false),
        ("qao", &wide, "{0} {1}", "{0}", "{0}{1}", false),
        ("qap", "x", "y", "{0}", "", false),
    ];
    let mut tags: Vec<&str> = Vec::new();
    for (tag, text, pattern, unit, list, accepted) in cases {
        let outcome = register_hostile_locale(tag, text, pattern, unit, list);
        if let Err(e) = &outcome {
            check_error(e);
        }
        assert_eq!(outcome.is_ok(), accepted, "{tag}: {outcome:?}");
        assert_eq!(Locale::is_available(tag), accepted, "{tag}");
        if accepted {
            tags.push(tag);
        }
    }
    let mut spent = vec![StdDuration::ZERO; tags.len()];
    for i in 0..scaled(200) {
        let which = i % tags.len();
        let tag = tags[which];
        let started = Instant::now();
        let dt = some_dt(&mut rng, &zones).set_locale(tag);
        let base = some_dt(&mut rng, &zones);
        run("hostile locale", seed, i, &(tag, &dt), || {
            let mut r = rng.clone();
            for fmt in FORMATS.iter().skip(i % 5).step_by(5) {
                let written = dt.to_format(fmt);
                let opts = DateTimeOptions::new().locale(tag);
                check_result(&DateTime::from_format_with(&written, fmt, &opts));
                check_result(&DateTime::from_format_with("2020-01-01 x 1 '", fmt, &opts));
                let _ = DateTime::from_format_explain(&written, fmt, &opts);
                let loc = LocaleOptions::new().locale(tag);
                let _ = DateTime::expand_format(fmt, &loc);
                let _ = TokenParser::new(fmt, &loc).map(|p| (p.pattern(), p.units().len()));
            }
            for _ in 0..4 {
                let options = any_format_options(&mut r);
                let _ = (dt.to_locale_string(options), dt.to_locale_parts(options));
                let loc = LocaleOptions::new().locale(tag);
                let _ = DateTime::parse_format_for_opts(options, &loc);
                let rel = any_relative_options(&mut r, Some(&base)).locale(tag);
                let _ = (
                    dt.to_relative_with(&rel),
                    dt.to_relative_calendar_with(&rel),
                );
            }
            let _ = (
                dt.month_long(),
                dt.weekday_short(),
                dt.to_relative(),
                dt.to_relative_calendar(),
            );
            let _ = (
                dt.local_week_number(),
                dt.is_weekend(),
                dt.resolved_locale_options(),
            );
            let d = Duration::from_object_with(
                any_duration_object(&mut r),
                &DurationOptions::new().locale(tag),
            );
            if let Ok(d) = d {
                let _ = (d.to_human(), d.to_format("y M d h m s S"), d.to_iso());
                let human = HumanOptions::new()
                    .show_zeros(true)
                    .maximum_fraction_digits(100);
                let _ = d.to_human_with(&human);
            }
            let loc = LocaleOptions::new().locale(tag);
            let _ = (
                Info::months(MonthWidth::Long, &loc),
                Info::weekdays(TextWidth::Short, &loc),
            );
            let _ = (Info::meridiems(&loc), Info::eras(TextWidth::Long, &loc));
            if let Ok(interval) = Interval::from_date_times(&dt, &dt) {
                let _ = interval.to_locale_string(FormatOptions::DATETIME_FULL);
            }
        });
        spent[which] += started.elapsed();
    }
    println!(
        "time per hostile locale: {:?}",
        tags.iter().zip(&spent).collect::<Vec<_>>()
    );
}

#[test]
fn locale_registration_never_panics() {
    let _guard = common::fixed_ctx();
    let mut rng = Rng::from_env();
    let seed = rng.seed();
    let alphabet = alphabet();
    let base = Locale::resolve("en-US").data().clone();
    for i in 0..scaled(20) {
        let mut data = base.clone();
        // Tags in the private-use range `qb?`, or junk that must be refused.
        let tag = match rng.below(4) {
            0 => format!("qb{}", (b'a' + rng.below(26) as u8) as char),
            1 => format!(
                "qb{}-{}",
                (b'a' + rng.below(26) as u8) as char,
                any_text(&mut rng, &alphabet)
            ),
            _ => any_text(&mut rng, &alphabet),
        };
        data.tag = tag.clone().into();
        match run("Locale::register", seed, i, &tag, || Locale::register(data)) {
            Ok(()) => {
                assert!(tag.len() <= MAX_LOCALE_TAG);
                let _ = Locale::resolve(&tag);
            }
            Err(e) => check_error(&e),
        }
    }
    for len in [MAX_LOCALE_TAG - 1, MAX_LOCALE_TAG, MAX_LOCALE_TAG + 1] {
        let mut data = base.clone();
        data.tag = of_len("qbz-abcd-", len)
            .trim_end_matches(['-', ' '])
            .to_string()
            .into();
        let _ = Locale::register(data);
    }
}

#[test]
fn clocks_that_misbehave() {
    let _guard = common::fixed_ctx();
    let dt = DateTime::from_millis(common::FIXED_NOW).unwrap();

    // Every value a clock can return is clamped.
    for &v in I64_EXTREMES {
        let _scope = Settings::scoped(SettingsOverride::new().clock(move || v));
        let now = Settings::now();
        assert_eq!(now, v.clamp(-MAX_TS, MAX_TS));
        check_dt(&DateTime::now());
        check_dt(&DateTime::utc_now());
        let _ = (
            dt.to_relative(),
            dt.to_relative_calendar(),
            dt.diff_now(Unit::Day),
        );
        check_result(&DateTime::from_object(DateObject::new()));
        check_result(&DateTime::from_object(DateObject::new().hour(3)));
        check_result(&DateTime::from_iso("12:00"));
        check_result(&DateTime::from_format("12", "HH"));
    }

    // A clock that reads the settings and builds values (re-entrant): no
    // lock is held while it runs, so it cannot deadlock.
    {
        let _scope = Settings::scoped(SettingsOverride::new().clock(|| {
            let zone = Settings::default_zone();
            let _ = (
                Settings::default_locale(),
                Settings::tz_source(),
                Settings::two_digit_cutoff_year(),
            );
            let inner = Settings::scoped(SettingsOverride::new().now(1_000));
            let _ = inner.is_active();
            let now = DateTime::now().to_millis();
            drop(inner);
            let _ = IanaZone::create("Europe/Paris");
            let _ = Locale::resolve("de");
            let _ = DateTime::from_iso("2020-01-01T00:00:00Z").map(|d| d.to_iso());
            now + i64::from(zone.offset_seconds(0))
        }));
        check_dt(&DateTime::now());
        let _ = dt.to_relative();
    }

    // A clock that panics: the panic reaches the caller (it is the caller's
    // code), and nothing is left locked or poisoned afterwards.
    {
        let _scope =
            Settings::scoped(SettingsOverride::new().clock(|| panic!("{EXPECTED}: clock")));
        quiet_expected_panics();
        let results = [
            catch_unwind(Settings::now).is_err(),
            catch_unwind(|| DateTime::now().to_millis()).is_err(),
            catch_unwind(AssertUnwindSafe(|| dt.to_relative().is_ok())).is_err(),
        ];
        assert_eq!(results, [true, true, true]);
        // Values that do not need the clock still work inside the scope.
        assert!(DateTime::from_millis(0).is_ok());
        check_duration(&Duration::from_iso("P1D").unwrap());
        assert!(TimeZone::parse("Europe/Paris").is_ok() || !common::tz_available());
    }
    assert_eq!(Settings::now(), common::FIXED_NOW);
    check_dt(&DateTime::now());
    assert!(IanaZone::is_valid_zone("Europe/Paris") || !common::tz_available());
    assert!(Locale::is_available("en-GB"));
}

#[test]
fn panics_in_user_code_do_not_poison_the_crate() {
    #[derive(Debug)]
    struct Panicky;
    impl Zone for Panicky {
        fn kind(&self) -> ZoneKind {
            ZoneKind::Custom("panicky")
        }
        fn name(&self) -> String {
            "Panicky".to_string()
        }
        fn is_universal(&self) -> bool {
            false
        }
        fn offset_seconds(&self, _: i64) -> i32 {
            panic!("{EXPECTED}: zone")
        }
        fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
            panic!("{EXPECTED}: zone")
        }
    }
    let _guard = common::fixed_ctx();
    let zone = TimeZone::custom(Arc::new(Panicky));
    quiet_expected_panics();
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let zone = zone.clone();
            std::thread::spawn(move || {
                let _guard = common::fixed_ctx();
                for _ in 0..50 {
                    let z = zone.clone();
                    assert!(
                        catch_unwind(AssertUnwindSafe(
                            || DateTime::from_millis(0).map(|d| d.set_zone(z))
                        ))
                        .is_err()
                    );
                    let z = zone.clone();
                    assert!(
                        catch_unwind(AssertUnwindSafe(|| SettingsOverride::new()
                            .zone(z)
                            .map(Settings::scoped)))
                        .is_ok()
                    );
                    assert!(
                        catch_unwind(|| {
                            let _scope = Settings::scoped(
                                SettingsOverride::new().clock(|| panic!("{EXPECTED}: clock")),
                            );
                            DateTime::now()
                        })
                        .is_err()
                    );
                    assert!(
                        catch_unwind(|| {
                            let d = Duration::from_days(1);
                            d.map_units(|_, _| panic!("{EXPECTED}: callback"))
                        })
                        .is_err()
                    );
                }
            })
        })
        .collect();
    for t in threads {
        t.join().expect("the worker itself does not panic");
    }
    // The process-wide state still answers.
    let _ = (
        Settings::default_zone(),
        Settings::default_locale(),
        Settings::tz_source(),
    );
    check_dt(&DateTime::now());
    assert!(Locale::is_available("en"));
    let _ = IanaZone::create("America/New_York");
    let _ = Locale::register(Locale::resolve("en-US").data().clone());
}

#[test]
fn settings_scopes_nest_and_unwind_in_any_order() {
    let _guard = common::fixed_ctx();
    // Far deeper than the scope cap: the extra scopes are ignored, and
    // every guard still drops cleanly.
    let mut guards = Vec::new();
    for depth in 0..3000_i64 {
        guards.push(Settings::scoped(SettingsOverride::new().now(depth)));
    }
    let now = Settings::now();
    assert!((0..3000).contains(&now));
    // Dropped out of order.
    let mut rng = Rng::from_env();
    while !guards.is_empty() {
        let at = rng.below(guards.len());
        drop(guards.swap_remove(at));
        check_dt(&DateTime::now());
    }
    assert_eq!(Settings::now(), common::FIXED_NOW);

    // Overrides built from every option, with hostile text.
    for i in 0..scaled(40) {
        let mut o = if rng.coin() {
            SettingsOverride::new()
        } else {
            SettingsOverride::builtin()
        };
        if rng.coin() {
            o = o.now(any_i64(&mut rng));
        }
        if rng.coin() {
            o = o.locale(rng.pick::<&str>(LOCALES));
        }
        if rng.coin() {
            o = o.numbering_system(*rng.pick(&NUMBERINGS));
        }
        if rng.coin() {
            o = o.output_calendar(*rng.pick(&CALENDARS));
        }
        if let (true, Some(ws)) = (rng.coin(), any_week_settings(&mut rng)) {
            o = o.week_settings(ws);
        }
        if rng.coin() {
            o = o.two_digit_cutoff_year(rng.any_i64() as i32);
        }
        if rng.coin() {
            o = o.disambiguation(*rng.pick(&DISAMBIGUATIONS));
        }
        if rng.coin() {
            o = o.tz_source(match rng.below(5) {
                0 => TzSource::Auto,
                1 => TzSource::System,
                2 => TzSource::Embedded,
                3 => TzSource::Dir(std::path::PathBuf::from("/nonexistent/\0/zoneinfo")),
                _ => TzSource::Dir(std::path::PathBuf::from("relative/../..")),
            });
        }
        if rng.coin() {
            match o.clone().zone(*rng.pick(ZONE_SPECS)) {
                Ok(with_zone) => o = with_zone,
                Err(e) => check_error(&e),
            }
        }
        let _ = format!("{o:?}");
        let scope = Settings::scoped(o);
        let _ = format!("{scope:?}");
        run("under a random scope", rng.seed(), i, &"scope", || {
            check_dt(&DateTime::now());
            check_result(&DateTime::local_ymd(2020, 3, 8));
            check_result(&DateTime::from_iso("2020-11-01T01:30:00"));
            check_result(&DateTime::from_format("1/2/68 1:30 AM", "M/d/yy h:mm a"));
            check_result(&DateTime::from_sql("2020-03-08 02:30:00 Europe/Paris"));
            let _ = IanaZone::create("Asia/Tokyo");
            let _ = Info::features();
            let _ = (
                Settings::default_zone().name(),
                Settings::default_numbering_system(),
            );
            let _ = (
                Settings::default_output_calendar(),
                Settings::default_week_settings(),
            );
            let _ = (
                Settings::default_disambiguation(),
                Settings::throw_on_invalid(),
            );
        });
    }
}

// ---------------------------------------------------------------------
// Tests: worst-case time
// ---------------------------------------------------------------------

/// The worst inputs for the `from_format` search finish within a generous
/// bound: the search is memoized and has a step budget, so its cost is
/// bounded by tokens x input, not exponential.
#[test]
fn worst_case_from_format_is_bounded() {
    let _guard = common::fixed_ctx();
    let digits_2048 = "1".repeat(MAX_FORMAT_INPUT);
    let spaced = "1 ".repeat(MAX_FORMAT_INPUT / 2);
    let mut cases: Vec<(String, String)> = Vec::new();
    // 256 tokens that each match one or two digits (or one to six), against
    // digits that cannot be divided to fit.
    for pair in ["dM", "yM", "hm", "Sd", "yd", "Wd", "uS", "qd", "od", "ky"] {
        let fmt = pair.repeat(MAX_PARSE_TOKENS / 2);
        cases.push((digits_2048.clone(), fmt.clone()));
        for len in [128, 255, 256, 257, 300, 384, 511, 512, 513, 767, 1024] {
            cases.push(("1".repeat(len), fmt.clone()));
            cases.push((format!("{}x", "1".repeat(len)), fmt.clone()));
        }
    }
    // Tokens that match text of any length.
    for token in [
        "z ", "ZZZZ ", "ZZZZZ ", "MMMM ", "EEEE ", "a ", "G ", "z", "MMMMEEEE",
    ] {
        let fmt = of_len(token, MAX_FORMAT_STRING).trim_end().to_string();
        cases.push((digits_2048.clone(), fmt.clone()));
        cases.push((spaced.clone(), fmt.clone()));
        cases.push((of_len("May ", MAX_FORMAT_INPUT), fmt.clone()));
        cases.push((of_len("America/New_York ", MAX_FORMAT_INPUT), fmt.clone()));
        cases.push((of_len("a/", MAX_FORMAT_INPUT), fmt.clone()));
        cases.push((of_len("Monday Mon M ", MAX_FORMAT_INPUT), fmt));
    }
    // Macro tokens, which expand.
    for token in ["FFFF ", "ffff ", "DDDD ", "tttt ", "F", "D"] {
        let fmt = of_len(token, MAX_FORMAT_STRING).trim_end().to_string();
        cases.push((spaced.clone(), fmt.clone()));
        cases.push((
            of_len(
                "Monday, January 1, 2020 at 1:00:00 AM Eastern Standard Time ",
                MAX_FORMAT_INPUT,
            ),
            fmt,
        ));
    }
    let mut worst = (StdDuration::ZERO, 0usize);
    for (i, (text, fmt)) in cases.iter().enumerate() {
        for tag in ["en-US", "ja", "ru"] {
            let opts = DateTimeOptions::new().locale(tag).zone("utc");
            let started = Instant::now();
            let r = DateTime::from_format_with(text, fmt, &opts);
            let explain = DateTime::from_format_explain(text, fmt, &opts);
            let took = started.elapsed();
            check_result(&r);
            drop(explain);
            if took > worst.0 {
                worst = (took, i);
            }
            assert!(
                took < StdDuration::from_secs(10),
                "case {i}: a text of {} bytes with a format of {} bytes ({:?}...) took {took:?}",
                text.len(),
                fmt.len(),
                fmt.chars().take(12).collect::<String>()
            );
        }
    }
    println!("worst from_format case: #{} in {:?}", worst.1, worst.0);
}

/// The other text entry points are linear: the longest accepted input of
/// the most repetitive shapes finishes quickly.
#[test]
fn worst_case_fixed_grammars_are_bounded() {
    let _guard = common::fixed_ctx();
    let started = Instant::now();
    for unit in [
        "(", "((", "()", "1", " ", "-", ":", ".", "P", "T", "/", "[", "]", "Z", "\\", "(\\", "+0",
        "W",
    ] {
        for len in [MAX_TEXT_INPUT, MAX_INTERVAL_INPUT] {
            let text = of_len(unit, len);
            for prefix in [
                "",
                "Mon, 25 Nov 2016 13:23:12 +0000 ",
                "2016-05-25T09:24:15",
                "P1Y",
                "2016-05-25 ",
            ] {
                let mut text = format!("{prefix}{text}");
                while text.len() > len {
                    text.pop();
                }
                let _ = DateTime::from_iso(&text);
                let _ = DateTime::from_rfc2822(&text);
                let _ = DateTime::from_http(&text);
                let _ = DateTime::from_sql(&text);
                let _ = Duration::from_iso(&text);
                let _ = Duration::from_iso_time(&text);
                let _ = Interval::from_iso(&text);
                let _ = TimeZone::parse(&text);
                let _ = IanaZone::from_posix_tz(&text);
                let _ = Locale::resolve(&text);
            }
        }
    }
    let took = started.elapsed();
    assert!(
        took < StdDuration::from_secs(20),
        "the fixed grammars took {took:?}"
    );
}
