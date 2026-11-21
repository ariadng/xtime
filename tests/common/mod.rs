// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Shared helpers for the integration tests.
//!
//! Use from a test file with:
//!
//! ```ignore
//! #[macro_use]
//! mod common;
//! ```
//!
//! - [`zoned_ctx`] pins the clock, the default zone, the locale and the tz
//!   source for the current thread, so tests are deterministic and still
//!   run in parallel.
//! - [`zones_or_skip!`] returns early from a test when no IANA zone data
//!   is available at all: built without `embedded-tzdb` on a machine that
//!   has no system zoneinfo directory either.
//! - [`test_tz_source`] is the source both of them use: the embedded
//!   database, or the system files when nothing is embedded. So a build
//!   without `embedded-tzdb` still runs the real-zone tests wherever
//!   tzdata is installed, through the system-file path of the library.
//! - [`fixed_ctx`] and [`tz_or_skip!`] are the older, embedded-only pair:
//!   `TzSource::Embedded` always, and a skip whenever the database is not
//!   compiled in. Tests that pin `TzSource::Embedded` themselves, or that
//!   need the old alias names only the embedded database is sure to have,
//!   use these.
//! - [`Rng`] is a fixed-seed SplitMix64 generator for property tests.
#![allow(dead_code, unused_macros)]

use xtime::{
    Error, ErrorKind, IanaZone, Settings, SettingsGuard, SettingsOverride, TzDataSource, TzSource,
};

/// The pinned "now" of the research report: 2020-07-15T12:34:56.789Z.
pub const FIXED_NOW: i64 = 1_594_816_496_789;

/// The pinned default zone.
pub const DEFAULT_ZONE: &str = "America/New_York";

/// Default seed of [`Rng::from_env`].
pub const DEFAULT_SEED: u64 = 0x5EED_2026_1100_0001;

/// Default number of iterations of a property test.
pub const DEFAULT_ITERS: usize = 20_000;

/// `true` when the default test zone resolves from `source`.
fn resolves_in(source: TzSource) -> bool {
    let _scope = Settings::scoped(SettingsOverride::new().tz_source(source));
    IanaZone::is_valid_zone(DEFAULT_ZONE)
}

/// The tz source the tests run against: `TzSource::Embedded` when the
/// embedded database is compiled in; otherwise `TzSource::System` when the
/// machine has zone files; otherwise `TzSource::Embedded` again (which
/// then has no zones, and `tz_or_skip!` skips).
///
/// The embedded source stays the first choice because it is hermetic: the
/// expected values of the tests belong to one tzdata version.
pub fn test_tz_source() -> TzSource {
    if !resolves_in(TzSource::Embedded) && resolves_in(TzSource::System) {
        TzSource::System
    } else {
        TzSource::Embedded
    }
}

/// Where the zones of [`test_tz_source`] come from, as
/// `IanaZone::source` reports it.
pub fn test_tz_data_source() -> TzDataSource {
    match test_tz_source() {
        TzSource::System => TzDataSource::System,
        _ => TzDataSource::Embedded,
    }
}

/// `true` when the old spellings of the database (`Asia/Calcutta`,
/// `US/Eastern`, `Zulu`) resolve from [`test_tz_source`]. The embedded
/// database always has them; a system may install them separately
/// (`tzdata-legacy`) or not at all.
pub fn backward_names_available() -> bool {
    let _scope = Settings::scoped(SettingsOverride::new().tz_source(test_tz_source()));
    ["Asia/Calcutta", "US/Eastern", "Zulu"]
        .iter()
        .all(|name| IanaZone::is_valid_zone(name))
}

/// Pins, for the current thread and until the guard drops:
/// clock = [`FIXED_NOW`], default zone = `America/New_York`, locale =
/// `en-US` (no default locale), the tz source of [`test_tz_source`], and
/// every other setting at its built-in default.
///
/// When no IANA zone data is available the default zone is UTC instead;
/// tests that need New York start with `zones_or_skip!()`.
pub fn zoned_ctx() -> SettingsGuard {
    pinned_ctx(test_tz_source())
}

/// `true` when IANA zones resolve from [`test_tz_source`]: from the
/// embedded database, or else from the system files.
pub fn zones_available() -> bool {
    resolves_in(test_tz_source())
}

/// Returns from the current test, printing `skipped: no zone data`, when
/// IANA zones resolve neither from the embedded database nor from the
/// system files.
macro_rules! zones_or_skip {
    () => {
        if !$crate::common::zones_available() {
            println!("skipped: no zone data");
            return;
        }
    };
}

/// Like [`zoned_ctx`] with `TzSource::Embedded` whatever is installed.
///
/// When the embedded database is not compiled in the default zone is UTC
/// instead; tests that need New York start with `tz_or_skip!()`.
pub fn fixed_ctx() -> SettingsGuard {
    pinned_ctx(TzSource::Embedded)
}

fn pinned_ctx(source: TzSource) -> SettingsGuard {
    let base = SettingsOverride::builtin().now(FIXED_NOW).tz_source(source);
    let overrides = match base.clone().zone(DEFAULT_ZONE) {
        Ok(with_zone) => with_zone,
        Err(_) => base.zone("utc").expect("UTC always resolves"),
    };
    Settings::scoped(overrides)
}

/// Like [`fixed_ctx`] with UTC as the default zone. Needs no zone data.
pub fn fixed_ctx_utc() -> SettingsGuard {
    pinned_ctx_utc(TzSource::Embedded)
}

/// Like [`zoned_ctx`] with UTC as the default zone. Needs no zone data;
/// named zones resolve from [`test_tz_source`].
pub fn zoned_ctx_utc() -> SettingsGuard {
    pinned_ctx_utc(test_tz_source())
}

fn pinned_ctx_utc(source: TzSource) -> SettingsGuard {
    let overrides = SettingsOverride::builtin()
        .now(FIXED_NOW)
        .tz_source(source)
        .zone("utc")
        .expect("UTC always resolves");
    Settings::scoped(overrides)
}

/// `true` when IANA zones resolve from the embedded database.
pub fn tz_available() -> bool {
    resolves_in(TzSource::Embedded)
}

/// Returns from the current test, printing `skipped: no tzdb`, when the
/// embedded database is not compiled in. Prefer [`zones_or_skip!`], which
/// also runs on the system files.
macro_rules! tz_or_skip {
    () => {
        if !$crate::common::tz_available() {
            println!("skipped: no tzdb");
            return;
        }
    };
}

/// SplitMix64: small, fast, good enough for test input generation.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
    seed: u64,
}

impl Rng {
    /// A generator with the given seed.
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed, seed }
    }

    /// A generator seeded from `XTIME_TEST_SEED`, or [`DEFAULT_SEED`].
    pub fn from_env() -> Rng {
        let seed = std::env::var("XTIME_TEST_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(DEFAULT_SEED);
        Rng::new(seed)
    }

    /// The seed, for failure messages.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Any `i64`.
    pub fn any_i64(&mut self) -> i64 {
        self.next_u64() as i64
    }

    /// A value in `lo..=hi`.
    pub fn range_i64(&mut self, lo: i64, hi: i64) -> i64 {
        assert!(lo <= hi);
        let span = (hi as i128 - lo as i128 + 1) as u128;
        let r = ((self.next_u64() as u128) << 64 | self.next_u64() as u128) % span;
        (lo as i128 + r as i128) as i64
    }

    /// A value in `0..n` (`n > 0`).
    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0);
        (self.next_u64() % n as u64) as usize
    }

    /// A float in `[0, 1)`.
    pub fn unit_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// `true` or `false`.
    pub fn coin(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }

    /// One element of a non-empty slice.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// A string of `len` characters drawn from `alphabet`.
    pub fn string_from(&mut self, alphabet: &[char], len: usize) -> String {
        (0..len).map(|_| *self.pick(alphabet)).collect()
    }
}

/// Number of iterations for a property test: `XTIME_TEST_ITERS`, or
/// [`DEFAULT_ITERS`].
pub fn iters() -> usize {
    std::env::var("XTIME_TEST_ITERS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_ITERS)
}

/// Asserts that `result` is an error of the given kind and returns it.
#[track_caller]
pub fn assert_err_kind<T: std::fmt::Debug>(result: Result<T, Error>, kind: ErrorKind) -> Error {
    match result {
        Ok(value) => panic!("expected {kind:?}, got Ok({value:?})"),
        Err(e) => {
            assert_eq!(e.kind(), kind, "unexpected error: {e}");
            e
        }
    }
}

/// Asserts Luxon's exact `invalidReason` and `invalidExplanation` strings.
#[track_caller]
pub fn assert_invalid<T: std::fmt::Debug>(
    result: Result<T, Error>,
    reason: &str,
    explanation: Option<&str>,
) {
    match result {
        Ok(value) => panic!("expected the error {reason:?}, got Ok({value:?})"),
        Err(e) => {
            assert_eq!(e.reason(), reason, "reason of {e:?}");
            assert_eq!(
                e.explanation().as_deref(),
                explanation,
                "explanation of {e:?}"
            );
        }
    }
}

/// Asserts that two floats differ by at most `eps`.
#[track_caller]
pub fn assert_close(actual: f64, expected: f64, eps: f64) {
    assert!(
        (actual - expected).abs() <= eps,
        "expected {expected} within {eps}, got {actual}"
    );
}
