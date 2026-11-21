// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Regression test for finding C1 of docs/security-review.md: replacing a
//! process setting must never run user `Drop` code under the settings
//! lock.
//!
//! This file is its own test binary with one test, because it writes the
//! process-wide settings, and because the bug it guards against blocks
//! every thread of the process for good. Each step runs on a worker thread
//! and is awaited with a timeout, so a regression fails the test instead
//! of hanging the suite.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration as StdDuration;
use xtime::{
    DateTime, Locale, OffsetNameFormat, Settings, SettingsOverride, TimeZone, Zone, ZoneKind,
};

const TIMEOUT: StdDuration = StdDuration::from_secs(20);

/// Runs `step` on a new thread; `false` when it did not finish in time.
fn finishes(step: impl FnOnce() + Send + 'static) -> bool {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        step();
        let _ = tx.send(());
    });
    rx.recv_timeout(TIMEOUT).is_ok()
}

static DROPS: AtomicUsize = AtomicUsize::new(0);

/// A value whose `Drop` uses xtime in every way that takes the settings
/// lock: reading, writing, and opening a scope.
struct CallsBackOnDrop;

impl Drop for CallsBackOnDrop {
    fn drop(&mut self) {
        let _ = Settings::now();
        let _ = DateTime::now().to_iso();
        let _ = DateTime::from_iso("2020-01-01T00:00:00Z");
        // A write from inside the drop: fatal if the write lock were held.
        Settings::set_two_digit_cutoff_year(60);
        let scope = Settings::scoped(SettingsOverride::new().now(5));
        assert!(scope.is_active());
        assert_eq!(Settings::now(), 5);
        drop(scope);
        DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Debug)]
struct ZoneWithDrop(#[allow(dead_code)] Arc<Marker>);

struct Marker(#[allow(dead_code)] CallsBackOnDrop);

impl std::fmt::Debug for Marker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Marker")
    }
}

impl Zone for ZoneWithDrop {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("with-drop")
    }
    fn name(&self) -> String {
        "With/Drop".to_string()
    }
    fn is_universal(&self) -> bool {
        true
    }
    fn offset_seconds(&self, _ts: i64) -> i32 {
        0
    }
    fn offset_name(&self, _ts: i64, _f: OffsetNameFormat, _l: &Locale) -> Option<String> {
        None
    }
}

fn clock_with_drop() -> impl Fn() -> i64 + Send + Sync + 'static {
    let payload = CallsBackOnDrop;
    move || {
        let _keep = &payload;
        1_000
    }
}

fn zone_with_drop() -> TimeZone {
    TimeZone::custom(Arc::new(ZoneWithDrop(Arc::new(Marker(CallsBackOnDrop)))))
}

/// After every step: the drop ran, and an unrelated thread can still use
/// the crate.
fn check(step_name: &str, expected_drops: usize) {
    assert_eq!(DROPS.load(Ordering::SeqCst), expected_drops, "{step_name}");
    assert!(
        finishes(|| {
            let _ = DateTime::utc(2020, 1, 1, 0, 0, 0, 0);
            let _ = Settings::default_zone();
        }),
        "{step_name}: other threads are blocked on the settings lock"
    );
}

#[test]
fn replacing_a_setting_drops_user_values_outside_the_lock() {
    // set_now, then reset_now (the reviewer's reproducer).
    assert!(
        finishes(|| {
            Settings::set_now(clock_with_drop());
            assert_eq!(Settings::now(), 1_000);
            Settings::reset_now();
        }),
        "reset_now never returned"
    );
    check("reset_now", 1);

    // set_now replacing a custom clock.
    assert!(
        finishes(|| {
            Settings::set_now(clock_with_drop());
            Settings::set_now(|| 2_000);
            assert_eq!(Settings::now(), 2_000);
            Settings::reset_now();
        }),
        "set_now never returned"
    );
    check("set_now", 2);

    // set_default_zone replacing a custom zone.
    assert!(
        finishes(|| {
            Settings::set_default_zone(zone_with_drop()).unwrap();
            assert_eq!(Settings::default_zone().name(), "With/Drop");
            Settings::set_default_zone("utc").unwrap();
        }),
        "set_default_zone never returned"
    );
    check("set_default_zone", 3);

    // The same, back to the system zone.
    assert!(
        finishes(|| {
            Settings::set_default_zone(zone_with_drop()).unwrap();
            Settings::set_default_zone("system").unwrap();
        }),
        "set_default_zone(system) never returned"
    );
    check("set_default_zone(system)", 4);

    // reset() with a custom clock and a custom zone in place.
    assert!(
        finishes(|| {
            Settings::set_now(clock_with_drop());
            Settings::set_default_zone(zone_with_drop()).unwrap();
            Settings::set_default_locale(Some("en-GB"));
            Settings::reset();
        }),
        "reset never returned"
    );
    check("reset", 6);

    // The other setters, for completeness: none of them may block either.
    assert!(
        finishes(|| {
            Settings::set_default_locale(Some("fr"));
            Settings::set_default_locale(None);
            Settings::set_default_numbering_system(None);
            Settings::set_default_output_calendar(None);
            Settings::set_default_week_settings(None);
            Settings::set_two_digit_cutoff_year(60);
            Settings::set_default_disambiguation(xtime::Disambiguation::Earlier);
            Settings::set_tz_source(xtime::TzSource::Auto);
            Settings::reset_caches();
            Settings::reset();
        }),
        "a plain setter never returned"
    );
    check("plain setters", 6);

    // G7: a process default locale with a calendar xtime does not have
    // must not break every later call.
    Settings::set_default_locale(Some("ja-u-ca-japanese"));
    assert_eq!(Settings::default_locale().as_deref(), Some("ja"));
    assert!(DateTime::from_iso("2020-01-01T00:00:00Z").is_ok());
    assert!(DateTime::utc(2020, 1, 1, 0, 0, 0, 0).is_ok());
    Settings::reset();
    assert_eq!(Settings::default_locale(), None);
}
