// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Regression tests for the findings of docs/security-review.md. Each
//! test is named after the finding it guards (C1 to C20, S1 to S4, and the
//! gaps G1 to G7 of docs/security.md) and started as the reviewer's probe.
//!
//! Every test pins its settings for the thread, so the file runs in
//! parallel like the others. The one test that needs the process-wide
//! settings (C1) lives in `tests/security_global.rs`. Tests that could
//! hang if a fix regressed run their work on a thread and wait with a
//! timeout.

#[macro_use]
mod common;
mod zone_support;

use std::sync::Arc;
#[cfg(unix)]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration as StdDuration, Instant};
use xtime::{
    ConversionAccuracy, ConversionMatrix, DateObject, DateTime, DateTimeOptions, Disambiguation,
    Duration, DurationObject, DurationOptions, ErrorKind, FixedOffsetZone, FormatOverrides,
    IanaZone, Info, Interval, Locale, Settings, SettingsOverride, SystemZone, SystemZoneDetection,
    TimeZone, ToZone, TzSource, Unit, Zone,
};
use zone_support::{Raw, TempDir};

const TIMEOUT: StdDuration = StdDuration::from_secs(30);

/// The zone cache belongs to the process. Tests that empty it, or that
/// check what stays in it, take this lock so that they do not disturb one
/// another.
static ZONE_CACHE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn zone_cache() -> std::sync::MutexGuard<'static, ()> {
    ZONE_CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A valid TZif file with one fixed offset.
fn fixed_tzif(utoff: i32) -> Vec<u8> {
    let mut raw = Raw::sample();
    raw.times = Vec::new();
    raw.idx = Vec::new();
    raw.types = vec![(utoff, 0, 0)];
    raw.abbrevs = b"XXX\0".to_vec();
    raw.footer = Vec::new();
    raw.build()
}

fn keep() -> DateTimeOptions {
    DateTimeOptions::new().set_zone(true)
}

// ---------------------------------------------------------------------
// C1 (scope part): dropping a scope runs user code outside the borrow
// ---------------------------------------------------------------------

#[test]
fn c1_scope_drop_runs_user_drop_with_a_consistent_scope_list() {
    struct UsesXtimeOnDrop(mpsc::Sender<(i64, bool, i64)>);
    impl Drop for UsesXtimeOnDrop {
        fn drop(&mut self) {
            let outer = Settings::now();
            let inner = Settings::scoped(SettingsOverride::new().now(99));
            let _ = self.0.send((outer, inner.is_active(), Settings::now()));
        }
    }
    let _base = Settings::scoped(SettingsOverride::builtin().now(11));
    let (tx, rx) = mpsc::channel();
    let payload = UsesXtimeOnDrop(tx);
    let guard = Settings::scoped(SettingsOverride::new().clock(move || {
        let _keep = &payload;
        7
    }));
    assert_eq!(Settings::now(), 7);
    drop(guard);
    // Inside the drop the removed scope was gone, the outer one in force,
    // and a new scope could be opened and took effect.
    assert_eq!(rx.try_recv().unwrap(), (11, true, 99));
    assert_eq!(Settings::now(), 11);
}

// ---------------------------------------------------------------------
// C2: offset beside a bracketed zone
// ---------------------------------------------------------------------

#[test]
fn c2_offset_beside_a_zone_must_be_valid_for_the_zone() {
    let _guard = common::zoned_ctx_utc();
    // Needs no zone data: a bracketed offset is a zone too.
    let ok = DateTime::from_iso_with("2016-05-25T09:24:00+02:00[+02:00]", &keep()).unwrap();
    assert_eq!(ok.offset(), 120);
    let err = DateTime::from_iso("2016-05-25T09:24:00+05:00[+02:00]").unwrap_err();
    assert_eq!(
        (err.kind(), err.reason()),
        (ErrorKind::Custom, "offset mismatch".into())
    );
    // `Z[zone]` is the UTC instant, expressed in the zone.
    let zulu = DateTime::from_iso_with("2016-05-25T09:24:00Z[+02:00]", &keep()).unwrap();
    assert_eq!(zulu.to_iso(), "2016-05-25T11:24:00.000+02:00");
    // Luxon's lenient reading stays available, explicitly.
    let lenient = keep().strict_offset(false);
    let dt = DateTime::from_iso_with("2016-05-25T09:24:00+05:00[+02:00]", &lenient).unwrap();
    assert_eq!(dt.to_iso(), "2016-05-25T09:24:00.000+02:00");
    let compat = keep().disambiguation(Disambiguation::LuxonCompat);
    let dt = DateTime::from_iso_with("2016-05-25T09:24:00Z[+02:00]", &compat).unwrap();
    assert_eq!(dt.to_iso(), "2016-05-25T09:24:00.000+02:00");
    // Both ends of an interval are held to the same rule.
    let good = "2016-05-25T09:00+02:00[+02:00]/2016-05-25T10:00+02:00[+02:00]";
    assert!(Interval::from_iso(good).is_ok());
    for bad in [
        "2016-05-25T09:00+05:00[+02:00]/2016-05-25T10:00+02:00[+02:00]",
        "2016-05-25T09:00+02:00[+02:00]/2016-05-25T10:00+05:00[+02:00]",
        "2016-05-25T09:00+02:00[+02:00]/10:00+05:00[+02:00]",
    ] {
        // (An interval reports a bad endpoint as unparsable text.)
        assert!(Interval::from_iso(bad).is_err(), "{bad}");
        assert!(Interval::from_iso_with(bad, &lenient).is_ok(), "{bad}");
    }
    let zulu_end = "2016-05-25T09:00+02:00[+02:00]/2016-05-25T10:00Z[+02:00]";
    let interval = Interval::from_iso_with(zulu_end, &keep()).unwrap();
    assert_eq!(interval.end().to_iso(), "2016-05-25T12:00:00.000+02:00");
}

#[test]
fn c2_reproducers_with_named_zones() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    let iso = |text: &str| DateTime::from_iso_with(text, &keep()).map(|dt| dt.to_iso());
    assert_eq!(
        iso("2016-11-06T01:30:00-05:00[America/New_York]").unwrap(),
        "2016-11-06T01:30:00.000-05:00"
    );
    assert_eq!(
        iso("2016-11-06T01:30:00-04:00[America/New_York]").unwrap(),
        "2016-11-06T01:30:00.000-04:00"
    );
    assert_eq!(
        iso("2016-11-06T01:30:00Z[America/New_York]").unwrap(),
        "2016-11-05T21:30:00.000-04:00"
    );
    for bad in [
        "2016-05-25T09:24+05:00[Europe/Paris]",
        "2016-11-06T01:30:00-06:00[America/New_York]",
    ] {
        assert_eq!(iso(bad).unwrap_err().reason(), "offset mismatch", "{bad}");
    }
    // The same rule for a zone name and an offset in `from_format`.
    let fmt = "yyyy-MM-dd HH:mm ZZ z";
    let ok = DateTime::from_format_with("2016-11-06 01:30 -05:00 America/New_York", fmt, &keep());
    assert_eq!(ok.unwrap().offset(), -300);
    let bad = DateTime::from_format_with("2016-11-06 01:30 -07:00 America/New_York", fmt, &keep());
    assert_eq!(bad.unwrap_err().reason(), "offset mismatch");
    let lenient = keep().strict_offset(false);
    let dt = DateTime::from_format_with("2016-11-06 01:30 -07:00 America/New_York", fmt, &lenient);
    assert_eq!(dt.unwrap().zone_name(), "America/New_York");
}

// ---------------------------------------------------------------------
// C3, G3, C16: locale data
// ---------------------------------------------------------------------

fn nine_units() -> Duration {
    Duration::from_object(
        DurationObject::new()
            .years(1)
            .quarters(2)
            .months(3)
            .weeks(4)
            .days(5)
            .hours(6)
            .minutes(7)
            .seconds(8)
            .milliseconds(9),
    )
    .unwrap()
}

#[test]
fn c3_list_patterns_cannot_multiply_the_output() {
    let _guard = common::zoned_ctx_utc();
    // The reviewer's patterns: `{0} ` followed by k copies of `{1}`.
    for (i, k) in [2usize, 4, 7, 2000].into_iter().enumerate() {
        let mut data = Locale::resolve("en-US").data().clone();
        data.tag = format!("qca-x{i}").into();
        let pattern = format!("{{0}} {}", "{1}".repeat(k));
        for list in data.lists.iter_mut() {
            list.pair = pattern.clone().into();
            list.start = pattern.clone().into();
            list.middle = pattern.clone().into();
            list.end = pattern.clone().into();
        }
        let err = Locale::register(data).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument, "k = {k}");
    }
    // The largest patterns that are accepted give a small, linear output.
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "qcb".into();
    let list = format!("{{0}}{}{{1}}", "-".repeat(250));
    let unit = format!("{{0}}{}", "u".repeat(253));
    for l in data.lists.iter_mut() {
        l.pair = list.clone().into();
        l.start = list.clone().into();
        l.middle = list.clone().into();
        l.end = list.clone().into();
    }
    for forms in data.units.units.iter_mut().flatten() {
        forms.zero = None;
        forms.one = None;
        forms.two = None;
        forms.few = None;
        forms.many = None;
        forms.other = unit.clone().into();
    }
    Locale::register(data).unwrap();
    let d = Duration::from_object_with(
        DurationObject::new()
            .years(1)
            .quarters(2)
            .months(3)
            .weeks(4)
            .days(5)
            .hours(6)
            .minutes(7)
            .seconds(8)
            .milliseconds(9),
        &DurationOptions::new().locale("qcb"),
    )
    .unwrap();
    let started = Instant::now();
    let human = d.to_human();
    assert!(started.elapsed() < StdDuration::from_secs(1));
    // Nine unit patterns and eight list patterns of at most 256 bytes.
    assert!(human.len() <= 17 * 256 + 64, "{}", human.len());
    assert!(human.contains("1uuu") && human.contains("9uuu"));
    // Built-in output is unchanged.
    assert_eq!(
        nine_units().to_human(),
        "1 year, 9 months, 4 weeks, 5 days, 6 hours, 7 minutes, 8 seconds, 9 milliseconds"
    );
}

#[test]
fn c16_built_in_locales_cannot_be_replaced() {
    let _guard = common::zoned_ctx_utc();
    let january = |tag: &str| {
        DateTime::utc_ymd(2020, 1, 5)
            .unwrap()
            .set_locale(tag)
            .to_format("MMMM")
    };
    let english = january("en-US");
    let mut tags = vec!["en", "en-US", "EN-us", "en-GB", "en-gb"];
    if cfg!(feature = "locales") {
        tags.extend(["fr", "de", "ja", "pt-BR", "RU", "id", "in"]);
    }
    for tag in tags {
        let before = january(tag);
        let mut data = Locale::resolve("en-US").data().clone();
        data.tag = tag.to_string().into();
        data.months.format.long[0] = "Hijacked".into();
        data.months.standalone.long[0] = "Hijacked".into();
        let err = Locale::register(data).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument, "{tag}");
        assert!(err.to_string().contains("built in"), "{err}");
        assert_eq!(january(tag), before, "{tag}");
    }
    assert_eq!(january("en-US"), english);
    // A tag of one's own is the way: it is used, and it changes nothing
    // for anyone else.
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "en-x-mine".into();
    assert!(
        Locale::register(data).is_err(),
        "a private-use suffix alone is `en`"
    );
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "en-ZZ".into();
    data.months.format.long[0] = "Firstmonth".into();
    Locale::register(data).unwrap();
    assert_eq!(january("en-ZZ"), "Firstmonth");
    assert_eq!(january("en-US"), english);
    assert_eq!(january("en"), english);
}

#[test]
fn g3_registered_strings_are_capped_and_free_of_control_characters() {
    let try_with = |change: &dyn Fn(&mut xtime::LocaleData)| {
        let mut data = Locale::resolve("en-US").data().clone();
        data.tag = "qcc".into();
        change(&mut data);
        Locale::register(data)
    };
    assert!(try_with(&|d| d.meridiems[0] = "x".repeat(257).into()).is_err());
    assert!(try_with(&|d| d.patterns.date_full = "y".repeat(14_000).into()).is_err());
    assert!(try_with(&|d| d.group_separator = "\0".into()).is_err());
    assert!(try_with(&|d| d.decimal_separator = '\0').is_err());
    assert!(try_with(&|d| d.eras[0][0] = "a\nb".into()).is_err());
    assert!(try_with(&|d| d.weekdays.format.short[3] = "\u{1b}[2J".into()).is_err());
    assert!(try_with(&|d| d.units.units[4][0].other = "{0}{0}".into()).is_err());
    assert!(try_with(&|d| d.relative.past[0][0].other = "{0} {1}".into()).is_err());
    assert!(try_with(&|d| d.patterns.datetime_join_med = "{1}{1}, {0}".into()).is_err());
    assert!(!Locale::is_available("qcc"));
    assert!(try_with(&|d| d.meridiems[0] = "x".repeat(256).into()).is_ok());
}

// ---------------------------------------------------------------------
// C4, S1: the open handle is what gets checked
// ---------------------------------------------------------------------

#[cfg(unix)]
#[test]
fn c4_symlink_swap_race_never_reads_outside_the_root() {
    use std::os::unix::fs::symlink;
    let _cache = zone_cache();
    let dir = TempDir::new("race");
    let root = dir.path().join("zoneinfo");
    std::fs::create_dir_all(&root).unwrap();
    // "Secret" lives outside the root; the offset 7777 marks it.
    dir.write("outside/Secret", &fixed_tzif(7777));
    dir.write("zoneinfo/Race", &fixed_tzif(1111));
    // A FIFO takes part in the swapping when the system can make one: a
    // blocking open of it would hang the loader (S1).
    let fifo = root.join("fifo.src");
    let have_fifo = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .is_ok_and(|s| s.success());

    let stop = Arc::new(AtomicBool::new(false));
    let swapper = {
        let (stop, root, base) = (stop.clone(), root.clone(), dir.path().to_path_buf());
        std::thread::spawn(move || {
            let mut swaps = 0u64;
            while !stop.load(Ordering::Relaxed) {
                // regular file -> link that leaves the root -> (FIFO) ->
                // regular file -> ...
                let _ = symlink(base.join("outside/Secret"), root.join("link.tmp"));
                let _ = std::fs::rename(root.join("link.tmp"), root.join("Race"));
                if have_fifo {
                    let _ = std::fs::hard_link(root.join("fifo.src"), root.join("fifo.tmp"));
                    let _ = std::fs::rename(root.join("fifo.tmp"), root.join("Race"));
                }
                let _ = std::fs::write(root.join("good.tmp"), fixed_tzif(1111));
                let _ = std::fs::rename(root.join("good.tmp"), root.join("Race"));
                swaps += 1;
            }
            swaps
        })
    };

    let (tx, rx) = mpsc::channel();
    let loader_root = root.clone();
    std::thread::spawn(move || {
        let _scope =
            Settings::scoped(SettingsOverride::builtin().tz_source(TzSource::Dir(loader_root)));
        let started = Instant::now();
        let (mut inside, mut refused, mut escaped, mut other) = (0u64, 0u64, 0u64, 0u64);
        while started.elapsed() < StdDuration::from_millis(1500) {
            IanaZone::reset_cache();
            match IanaZone::create("Race") {
                Ok(z) if z.offset_seconds(0) == 1111 => inside += 1,
                Ok(z) if z.offset_seconds(0) == 7777 => escaped += 1,
                Ok(_) => other += 1,
                Err(_) => refused += 1,
            }
            // The listing opens files too.
            if inside % 64 == 0 {
                let _ = Info::available_zones();
            }
        }
        let _ = tx.send((inside, refused, escaped, other));
    });
    let outcome = rx.recv_timeout(TIMEOUT);
    stop.store(true, Ordering::Relaxed);
    let swaps = swapper.join().unwrap();
    let (inside, refused, escaped, other) =
        outcome.expect("the loader hung (a FIFO was opened blocking?)");
    println!("swaps={swaps} inside={inside} refused={refused} other={other} escaped={escaped}");
    assert_eq!(escaped, 0, "a file outside the root was read");
    assert_eq!(other, 0);
    assert!(inside + refused > 0);
}

#[cfg(unix)]
#[test]
fn c4_links_and_special_files_are_refused_without_a_race_too() {
    use std::os::unix::fs::symlink;
    let _cache = zone_cache();
    let dir = TempDir::new("links");
    let root = dir.path().join("zoneinfo");
    dir.write("outside/Secret", &fixed_tzif(7777));
    dir.write("zoneinfo/Real", &fixed_tzif(1111));
    symlink(dir.path().join("outside/Secret"), root.join("Out")).unwrap();
    symlink(root.join("Real"), root.join("In")).unwrap();
    symlink("/dev/zero", root.join("Zero")).unwrap();
    let have_fifo = std::process::Command::new("mkfifo")
        .arg(root.join("Fifo"))
        .status()
        .is_ok_and(|s| s.success());
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _scope = Settings::scoped(SettingsOverride::builtin().tz_source(TzSource::Dir(root)));
        IanaZone::reset_cache();
        let offset = |name: &str| IanaZone::create(name).map(|z| z.offset_seconds(0)).ok();
        let _ = tx.send((
            offset("Real"),
            offset("In"),
            offset("Out"),
            offset("Zero"),
            offset("Fifo"),
            Info::available_zones(),
        ));
    });
    let (real, inside_link, out, zero, fifo, listed) = rx
        .recv_timeout(TIMEOUT)
        .expect("a special file blocked the loader");
    assert_eq!(real, Some(1111));
    // A link that stays inside the root is followed to the real file.
    assert_eq!(inside_link, Some(1111));
    assert_eq!((out, zero), (None, None));
    assert_eq!(fifo, None, "fifo present: {have_fifo}");
    assert_eq!(listed, ["In", "Real"]);
}

// ---------------------------------------------------------------------
// C5, G1: the embedded source is hermetic
// ---------------------------------------------------------------------

/// The body of the hermetic check. It runs in a child process started by
/// `c5_embedded_source_ignores_a_hostile_environment`, with hostile `TZ`
/// and `TZDIR` values in its environment; on its own it does nothing.
#[test]
fn c5_child_with_hostile_environment() {
    let Ok(expected_tzdir) = std::env::var("XTIME_C5_CHILD_TZDIR") else {
        return;
    };
    // The hostile values really are in the environment of this process.
    assert_eq!(std::env::var("TZ").as_deref(), Ok("XTM-7:30"));
    assert_eq!(
        std::env::var("TZDIR").as_deref(),
        Ok(expected_tzdir.as_str())
    );

    // And they work: the sources that read the environment obey them.
    {
        let _auto = Settings::scoped(SettingsOverride::builtin().tz_source(TzSource::System));
        assert_eq!(SystemZone::detection(), SystemZoneDetection::TzEnv);
        assert_eq!(SystemZone::instance().offset_seconds(0), 27_000);
        let planted = IanaZone::create("Europe/Paris").unwrap();
        assert_eq!(planted.offset_seconds(0), 7777);
        assert!(Info::features().system_tzdb);
        assert_eq!(Info::available_zones(), ["Europe/Paris"]);
    }

    // The embedded source sees none of it.
    let _embedded = Settings::scoped(SettingsOverride::builtin().tz_source(TzSource::Embedded));
    IanaZone::reset_cache();
    assert_eq!(SystemZone::detection(), SystemZoneDetection::Disabled);
    let system = SystemZone::instance();
    assert_eq!(
        (system.name().as_str(), system.offset_seconds(0)),
        ("UTC", 0)
    );
    assert_eq!(TimeZone::system().offset_seconds(1_600_000_000_000), 0);
    let now = DateTime::now();
    assert_eq!((now.offset(), now.zone_name()), (0, "UTC".to_string()));
    let local = DateTime::local(2020, 7, 1, 12, 0, 0, 0).unwrap();
    assert_eq!(local.to_iso(), "2020-07-01T12:00:00.000+00:00");
    assert_eq!(
        DateTime::from_iso("2020-07-01T12:00:00").unwrap().offset(),
        0
    );
    let features = Info::features();
    assert!(!features.system_tzdb);
    assert_eq!(features.embedded_tzdb, cfg!(feature = "embedded-tzdb"));
    let has_embedded = cfg!(feature = "embedded-tzdb");
    match IanaZone::create("Europe/Paris") {
        Ok(zone) => {
            assert!(has_embedded);
            assert_eq!(zone.offset_seconds(0), 3600, "the planted file was read");
            assert_eq!(zone.source(), xtime::TzDataSource::Embedded);
        }
        Err(_) => assert!(!has_embedded),
    }
    let zones = Info::available_zones();
    assert_eq!(zones.is_empty(), !cfg!(feature = "embedded-tzdb"));
    assert!(zones.len() != 1, "the planted directory was listed");
    // A default zone is the way to get a local zone in this mode.
    let _zone = Settings::scoped(SettingsOverride::new().zone("UTC+2").unwrap());
    assert_eq!(DateTime::now().offset(), 120);
}

#[test]
fn c5_embedded_source_ignores_a_hostile_environment() {
    let dir = TempDir::new("hermetic");
    dir.write("Europe/Paris", &fixed_tzif(7777));
    let tzdir = dir.path().to_str().unwrap().to_string();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "c5_child_with_hostile_environment",
            "--nocapture",
        ])
        .env("TZ", "XTM-7:30")
        .env("TZDIR", &tzdir)
        .env("XTIME_C5_CHILD_TZDIR", &tzdir)
        .output()
        .expect("the test binary can be started again");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
}

#[test]
fn c5_embedded_detection_is_disabled_in_this_process_too() {
    let _guard = Settings::scoped(SettingsOverride::builtin().tz_source(TzSource::Embedded));
    assert_eq!(SystemZone::detection(), SystemZoneDetection::Disabled);
    assert_eq!(SystemZone::instance().name(), "UTC");
    assert!(!Info::features().system_tzdb);
}

// ---------------------------------------------------------------------
// C6, C7: zone identity and the zone cache
// ---------------------------------------------------------------------

#[test]
fn c6_zones_with_one_name_and_different_rules_are_different() {
    let _guard = common::zoned_ctx_utc();
    let a = IanaZone::from_tzif_bytes("Some/Zone", &fixed_tzif(3600)).unwrap();
    let b = IanaZone::from_tzif_bytes("Some/Zone", &fixed_tzif(-36_000)).unwrap();
    let same = IanaZone::from_tzif_bytes("Some/Zone", &fixed_tzif(3600)).unwrap();
    assert_ne!(a, b);
    assert_eq!(a, same);
    assert!(a.equals(&same) && !a.equals(&b) && !b.equals(&a));
    let (ta, tb) = (a.to_zone().unwrap(), b.to_zone().unwrap());
    assert_ne!(ta, tb);
    assert!(!ta.equals(&tb) && !ta.equals(&b) && ta.equals(&a));
    assert_eq!(ta, same.to_zone().unwrap());
    assert_eq!(ta, ta.clone());

    // The reviewer's reproducer: `set_zone` was a silent no-op.
    let dt = DateTime::from_millis(0).unwrap().set_zone(&ta).unwrap();
    assert_eq!(dt.offset_seconds(), 3600);
    let moved = dt.set_zone(&tb).unwrap();
    assert_eq!(moved.offset_seconds(), -36_000);
    assert_eq!(moved.to_millis(), 0);
    assert_eq!(dt.to_zone(&tb).offset_seconds(), -36_000);
    let kept = dt.set_zone_keep_local(&tb).unwrap();
    assert_eq!((kept.hour(), kept.offset_seconds()), (dt.hour(), -36_000));
    assert!(!dt.equals(&moved));

    // A POSIX rule and a file under one name.
    let posix = IanaZone::from_posix_tz("UTC0").unwrap();
    let file = IanaZone::from_tzif_bytes("UTC0", &fixed_tzif(7200)).unwrap();
    assert_ne!(posix.to_zone().unwrap(), file.to_zone().unwrap());
    assert_eq!(posix, IanaZone::from_posix_tz("UTC0").unwrap());
    // A custom zone that only claims the kind and the name is not equal.
    #[derive(Debug)]
    struct Impostor;
    impl Zone for Impostor {
        fn kind(&self) -> xtime::ZoneKind {
            xtime::ZoneKind::Iana
        }
        fn name(&self) -> String {
            "Some/Zone".to_string()
        }
        fn is_universal(&self) -> bool {
            false
        }
        fn offset_seconds(&self, _ts: i64) -> i32 {
            -1
        }
        fn offset_name(
            &self,
            _ts: i64,
            _f: xtime::OffsetNameFormat,
            _l: &Locale,
        ) -> Option<String> {
            None
        }
    }
    assert!(!a.equals(&Impostor));
    assert_ne!(ta, TimeZone::custom(Arc::new(Impostor)));
}

#[test]
fn c6_one_name_from_two_directories() {
    let (one, two) = (TempDir::new("eq-one"), TempDir::new("eq-two"));
    one.write("Zone/Alpha", &fixed_tzif(3600));
    two.write("Zone/Alpha", &fixed_tzif(-3600));
    let load = |dir: &TempDir| {
        let source = TzSource::Dir(dir.path().to_path_buf());
        let _scope = Settings::scoped(SettingsOverride::builtin().tz_source(source));
        TimeZone::parse("Zone/Alpha").unwrap()
    };
    let (a, b, a_again) = (load(&one), load(&two), load(&one));
    assert_eq!(a, a_again);
    assert_ne!(a, b);
    let dt = DateTime::from_millis(0).unwrap().set_zone(&a).unwrap();
    assert_eq!(dt.set_zone(&b).unwrap().offset_seconds(), -3600);
}

#[test]
fn c7_names_that_differ_only_in_case_never_share_a_cache_entry() {
    let _cache = zone_cache();
    let dir = TempDir::new("case");
    dir.write("Zone/Alpha", &fixed_tzif(3600));
    dir.write("Zone/ALPHA", &fixed_tzif(-3600));
    let distinct = std::fs::read(dir.path().join("Zone/Alpha")).unwrap()
        != std::fs::read(dir.path().join("Zone/ALPHA")).unwrap();
    if !distinct {
        println!("skipped: the file system ignores case");
        return;
    }
    let _scope = Settings::scoped(
        SettingsOverride::builtin().tz_source(TzSource::Dir(dir.path().to_path_buf())),
    );
    let get = |name: &str| {
        let zone = IanaZone::create(name).unwrap();
        (zone.name(), zone.offset_seconds(0))
    };
    let alpha = ("Zone/Alpha".to_string(), 3600);
    let upper = ("Zone/ALPHA".to_string(), -3600);
    // Every order of first use gives the same answers.
    let orders: [[&str; 4]; 4] = [
        ["Zone/Alpha", "Zone/ALPHA", "zone/alpha", "ZONE/alpha"],
        ["Zone/ALPHA", "Zone/Alpha", "zone/alpha", "ZONE/alpha"],
        ["zone/alpha", "ZONE/alpha", "Zone/Alpha", "Zone/ALPHA"],
        ["ZONE/alpha", "Zone/ALPHA", "zone/alpha", "Zone/Alpha"],
    ];
    for order in orders {
        IanaZone::reset_cache();
        // Twice: the second round is answered from the cache.
        for round in 0..2 {
            for name in order {
                let got = get(name);
                match name {
                    "Zone/Alpha" => assert_eq!(got, alpha, "{order:?} round {round}"),
                    "Zone/ALPHA" => assert_eq!(got, upper, "{order:?} round {round}"),
                    // Another spelling: the smallest matching entry, the
                    // same one whatever was loaded before.
                    _ => assert_eq!(got, upper, "{name} in {order:?} round {round}"),
                }
            }
        }
    }
}

#[test]
fn c7_s4_cache_serves_canonical_names_and_can_be_reset() {
    let _cache = zone_cache();
    let dir = TempDir::new("cache");
    dir.write("Zed", &fixed_tzif(3600));
    let _scope = Settings::scoped(
        SettingsOverride::builtin().tz_source(TzSource::Dir(dir.path().to_path_buf())),
    );
    IanaZone::reset_cache();
    assert_eq!(IanaZone::create("Zed").unwrap().offset_seconds(0), 3600);
    // The cache does not notice a change of the file ...
    dir.write("Zed", &fixed_tzif(7200));
    assert_eq!(IanaZone::create("Zed").unwrap().offset_seconds(0), 3600);
    assert_eq!(IanaZone::create("zed").unwrap().offset_seconds(0), 3600);
    // ... until it is reset.
    Settings::reset_caches();
    assert_eq!(IanaZone::create("zed").unwrap().offset_seconds(0), 7200);
    // Failed lookups are not remembered.
    assert!(IanaZone::create("Later").is_err());
    dir.write("Later", &fixed_tzif(60));
    assert_eq!(IanaZone::create("Later").unwrap().offset_seconds(0), 60);
}

// ---------------------------------------------------------------------
// C8: interval text is read to its end
// ---------------------------------------------------------------------

#[test]
fn c8_interval_from_iso_rejects_a_second_separator() {
    let _guard = common::zoned_ctx_utc();
    for bad in [
        "2016-05-25/2016-05-26/'; DROP TABLE users; --",
        "2016-05-25/P1D/\0\n<script>",
        "2016-05-25/2016-05-26/",
        "2016-05-25//2016-05-26",
        "P1D/2016-05-26/2016-05-27",
        "2016-05-25T00:00:00[+02:00]/2016-05-26T00:00:00[+02:00]/x",
    ] {
        let err = Interval::from_iso(bad).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Unparsable, "{bad:?}");
    }
    let ok = Interval::from_iso("2016-05-25/2016-05-26").unwrap();
    assert_eq!(
        ok.to_iso(),
        "2016-05-25T00:00:00.000Z/2016-05-26T00:00:00.000Z"
    );
    assert!(Interval::from_iso("2016-05-25/P1D").is_ok());
}

#[test]
fn c8_a_slash_inside_a_bracketed_zone_still_does_not_split() {
    let _guard = common::zoned_ctx_utc();
    zones_or_skip!();
    let text = "2016-05-25T09:00:00[Europe/Paris]/2016-05-26T09:00:00[Europe/Paris]";
    assert!(Interval::from_iso(text).is_ok());
    assert!(Interval::from_iso(&format!("{text}/trailing")).is_err());
}

// ---------------------------------------------------------------------
// C9, S2: scoped settings
// ---------------------------------------------------------------------

#[test]
fn c9_a_guard_removes_only_its_own_scope() {
    let _base = Settings::scoped(SettingsOverride::builtin().now(0));
    // The reviewer's sequence.
    let a = Settings::scoped(SettingsOverride::new().now(1));
    let b = Settings::scoped(SettingsOverride::new().now(2));
    drop(a);
    assert_eq!(Settings::now(), 2, "dropping the outer guard removed b");
    let c = Settings::scoped(SettingsOverride::new().now(3));
    let d = Settings::scoped(SettingsOverride::new().now(4));
    drop(b);
    assert_eq!(Settings::now(), 4, "a stale guard removed d");
    drop(d);
    assert_eq!(Settings::now(), 3);
    drop(c);
    assert_eq!(Settings::now(), 0);

    // Different settings of interleaved scopes stay independent.
    let zone = Settings::scoped(SettingsOverride::new().zone("UTC+3").unwrap());
    let locale = Settings::scoped(SettingsOverride::new().locale("en-GB"));
    drop(zone);
    assert_eq!(Settings::default_locale().as_deref(), Some("en-GB"));
    assert_ne!(Settings::default_zone().name(), "UTC+3");
    drop(locale);
    assert_eq!(Settings::default_locale(), None);
}

#[test]
fn c9_the_depth_cap_is_visible() {
    std::thread::spawn(|| {
        let guards: Vec<_> = (0..1030)
            .map(|i| Settings::scoped(SettingsOverride::new().now(i)))
            .collect();
        let active = guards.iter().filter(|g| g.is_active()).count();
        assert_eq!(active, 1024);
        assert!(guards.iter().take(1024).all(|g| g.is_active()));
        assert!(guards.iter().skip(1024).all(|g| !g.is_active()));
        // The scopes past the cap are not in effect, and their guards say so.
        assert_eq!(Settings::now(), 1023);
        // Dropping in creation order (the reverse of nesting) is fine.
        for guard in guards {
            drop(guard);
        }
        assert_ne!(Settings::now(), 1023);
        let again = Settings::scoped(SettingsOverride::new().now(5));
        assert!(again.is_active());
        assert_eq!(Settings::now(), 5);
    })
    .join()
    .unwrap();
}

#[test]
fn c9_a_forgotten_guard_stays_on_its_thread_only() {
    // Documented hazard: a leaked guard pins the override on its thread.
    let leaked = std::thread::spawn(|| {
        std::mem::forget(Settings::scoped(SettingsOverride::new().now(77)));
        Settings::now()
    })
    .join()
    .unwrap();
    assert_eq!(leaked, 77);
    assert_ne!(Settings::now(), 77);
}

// ---------------------------------------------------------------------
// C10: numeric offsets
// ---------------------------------------------------------------------

#[test]
fn c10_offset_minutes_above_59_are_rejected_everywhere() {
    let _guard = common::zoned_ctx_utc();
    for bad in ["+05:99", "+0599", "+05:60", "-00:60", "+99:99", "+12:75"] {
        let iso = format!("2016-05-25T09:24{bad}");
        assert_eq!(
            DateTime::from_iso(&iso).unwrap_err().kind(),
            ErrorKind::Unparsable,
            "{iso}"
        );
        let iso_bracket = format!("2016-05-25T09:24[{}:{}]", &bad[..3], &bad[bad.len() - 2..]);
        assert!(DateTime::from_iso(&iso_bracket).is_err(), "{iso_bracket}");
        let sql = format!("2016-05-25 09:24:00 {bad}");
        assert_eq!(
            DateTime::from_sql(&sql).unwrap_err().kind(),
            ErrorKind::Unparsable,
            "{sql}"
        );
        let colon_free = bad.replace(':', "");
        let rfc = format!("25 May 2016 09:24:00 {colon_free}");
        assert_eq!(
            DateTime::from_rfc2822(&rfc).unwrap_err().kind(),
            ErrorKind::Unparsable,
            "{rfc}"
        );
        for (fmt, text) in [("ZZ", bad.to_string()), ("ZZZ", colon_free.clone())] {
            if !bad.contains(':') && fmt == "ZZ" {
                continue;
            }
            let input = format!("2016 {text}");
            let err = DateTime::from_format(&input, &format!("yyyy {fmt}")).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::Unparsable, "{input} {fmt}");
        }
        let interval = format!("2016-05-25T09:24{bad}/2016-05-26T09:24Z");
        assert!(Interval::from_iso(&interval).is_err(), "{interval}");
    }
    assert!(DateTime::from_format("2016 +5:99", "yyyy Z").is_err());
    for spec in ["UTC+5:99", "UTC+05:60", "utc-0:75", "UTC+99:60"] {
        assert_eq!(FixedOffsetZone::parse_specifier(spec), None, "{spec}");
        assert!(TimeZone::parse(spec).is_err(), "{spec}");
        assert!(SettingsOverride::new().zone(spec).is_err(), "{spec}");
        assert!(DateTime::utc_now().set_zone(spec).is_err(), "{spec}");
    }
    // The largest offsets a fixed zone accepts still parse.
    let dt = DateTime::from_iso_with("2016-05-25T09:24+99:59", &keep()).unwrap();
    assert_eq!(dt.offset(), 5999);
    let dt = DateTime::from_iso_with("2016-05-25T09:24-05:59", &keep()).unwrap();
    assert_eq!(dt.offset(), -359);
    assert_eq!(
        FixedOffsetZone::parse_specifier("UTC-99:59")
            .unwrap()
            .offset_minutes(),
        -5999
    );
    assert!(TimeZone::fixed(6000).is_err());
}

// ---------------------------------------------------------------------
// C11: weekday and week number 0
// ---------------------------------------------------------------------

#[test]
fn c11_weekday_and_week_number_zero_are_out_of_range() {
    let _guard = common::zoned_ctx_utc();
    for (text, fmt) in [
        ("0", "E"),
        ("0", "c"),
        ("0", "W"),
        ("2020 0", "kkkk W"),
        ("00", "WW"),
    ] {
        let err = DateTime::from_format(text, fmt).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::UnitOutOfRange, "{text:?} {fmt:?}");
    }
    assert!(DateTime::from_format("8", "E").is_err());
    assert!(DateTime::from_format("54", "W").is_err());
    assert_eq!(DateTime::from_format("3", "E").unwrap().weekday(), 3);
    for object in [
        DateObject::new().weekday(0),
        DateObject::new().week_number(0),
        DateObject::new().week_year(2020).week_number(0),
        DateObject::ymd(2017, 5, 25).weekday(0),
        DateObject::new().local_weekday(0),
        DateObject::new().local_week_number(0),
    ] {
        let err = DateTime::from_object(object).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::UnitOutOfRange, "{object:?}");
    }
    assert!(DateTime::from_iso("2016-W00-1").is_err());
    assert!(DateTime::from_iso("2016-W21-0").is_err());
}

// ---------------------------------------------------------------------
// C12: silent truncation
// ---------------------------------------------------------------------

#[test]
fn c12_separator_is_capped_and_long_formats_are_reported_where_possible() {
    let _guard = common::zoned_ctx_utc();
    let a = DateTime::utc_ymd(2017, 1, 1).unwrap();
    let b = DateTime::utc_ymd(2017, 1, 2).unwrap();
    let interval = Interval::from_date_times(&a, &b).unwrap();
    // The reviewer's probe: a 1 MiB separator.
    let out = interval.to_format_with("yyyy", &"-".repeat(1 << 20));
    assert_eq!(out, format!("2017{}2017", "-".repeat(64)));
    // Cut on a character boundary.
    let out = interval.to_format_with("yyyy", &"é".repeat(100));
    assert_eq!(out, format!("2017{}2017", "é".repeat(32)));
    assert_eq!(interval.to_format_with("yyyy", " to "), "2017 to 2017");

    // 1029 bytes: the trailing `yyyy` used to vanish without a word.
    let fmt = format!("{}yyyy", "'x'".repeat(341) + "  ");
    assert_eq!(fmt.len(), 1029);
    let err = a.to_format_with(&fmt, &FormatOverrides::new()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InputTooLong);
    let at_cap = format!("{}yyyy", "'x'".repeat(340));
    assert_eq!(at_cap.len(), 1024);
    let out = a.to_format_with(&at_cap, &FormatOverrides::new()).unwrap();
    assert!(out.ends_with("2017"));
    // The infallible form cuts, as documented.
    assert!(!a.to_format(&fmt).ends_with("2017"));
}

// ---------------------------------------------------------------------
// C13, G6: the clock
// ---------------------------------------------------------------------

#[test]
fn c13_a_clock_that_parses_dates_does_not_overflow_the_stack() {
    let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap().clock(|| {
        // Needs "now" itself: the time of day is given, the date is not.
        DateTime::from_iso("09:24").map_or(0, |dt| dt.to_millis())
    }));
    let (tx, rx) = mpsc::channel();
    // The scope is per thread, so the work happens here; a regression
    // would abort the process, which fails the suite as well.
    let _ = tx.send(DateTime::now().to_millis());
    assert!(rx.recv_timeout(TIMEOUT).is_ok());
    assert!(DateTime::from_iso("10:00").is_ok());
}

#[test]
fn g6_the_clock_is_not_called_when_nothing_depends_on_now() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap().clock(|| {
        CALLS.fetch_add(1, Ordering::SeqCst);
        1_594_816_496_789
    }));
    let calls = || CALLS.swap(0, Ordering::SeqCst);
    assert_eq!(calls(), 0);

    // Every field that "now" would fill is given.
    macro_rules! quiet {
        ($call:expr) => {{
            let _ = $call.unwrap();
            assert_eq!(calls(), 0, "the clock ran for {}", stringify!($call));
        }};
    }
    quiet!(DateTime::from_iso("2016-05-25T09:24:15.123Z"));
    quiet!(DateTime::from_iso("2016-05-25T09:24:15+02:00"));
    quiet!(DateTime::from_iso("2016-05-25"));
    quiet!(DateTime::from_iso("2016"));
    quiet!(DateTime::from_iso("2016-W21-3"));
    quiet!(DateTime::from_iso("2016-200T10:00"));
    quiet!(DateTime::from_sql("2016-05-25 09:24:15"));
    quiet!(DateTime::from_rfc2822("Wed, 25 May 2016 09:24:15 +0000"));
    quiet!(DateTime::from_http("Wed, 25 May 2016 09:24:15 GMT"));
    quiet!(DateTime::from_format(
        "2016-05-25 09:24",
        "yyyy-MM-dd HH:mm"
    ));
    quiet!(DateTime::from_object(
        DateObject::ymd(2016, 5, 25).hms(9, 24, 15)
    ));
    quiet!(DateTime::from_object(DateObject::new().year(2016)));
    quiet!(DateTime::from_object(
        DateObject::new().week_year(2016).week_number(21).weekday(3)
    ));
    quiet!(DateTime::from_object(
        DateObject::new().year(2016).ordinal(200)
    ));
    quiet!(DateTime::utc(2016, 5, 25, 9, 24, 15, 0));
    quiet!(DateTime::local(2016, 5, 25, 9, 24, 15, 0));
    quiet!(DateTime::from_millis(0));
    quiet!(Interval::from_iso(
        "2016-05-25T00:00:00Z/2016-05-26T00:00:00Z"
    ));
    assert_eq!(calls(), 0, "the clock ran although every field was given");

    // The value is the same as before the change.
    let dt = DateTime::from_iso("2016-05-25").unwrap();
    assert_eq!(dt.to_iso(), "2016-05-25T00:00:00.000Z");

    // Where "now" is needed it is still used.
    let dt = DateTime::from_iso("09:24").unwrap();
    assert_eq!(dt.to_iso(), "2020-07-15T09:24:00.000Z");
    assert!(calls() >= 1);
    let dt = DateTime::from_object(DateObject::new().month(3)).unwrap();
    assert_eq!(dt.to_iso(), "2020-03-01T00:00:00.000Z");
    assert!(calls() >= 1);
    let dt = DateTime::from_format("12", "d").unwrap();
    assert_eq!((dt.year(), dt.month(), dt.day()), (2020, 7, 12));
    assert!(calls() >= 1);
    let dt = DateTime::from_object(DateObject::new().weekday(1)).unwrap();
    assert_eq!(dt.to_iso(), "2020-07-13T00:00:00.000Z");
    assert!(calls() >= 1);
    // `LuxonCompat` resolves a local time by the offset in effect "now".
    // In a zone whose offset changes, that is; a fixed offset needs no clock.
    let compat = DateTimeOptions::new().disambiguation(Disambiguation::LuxonCompat);
    let eastern = IanaZone::from_posix_tz("EST5EDT,M3.2.0,M11.1.0").unwrap();
    DateTime::from_iso_with("2016-05-25T09:24:15", &compat.clone().zone(eastern)).unwrap();
    assert!(calls() >= 1);
    DateTime::from_iso_with("2016-05-25T09:24:15", &compat).unwrap();
    DateTime::from_iso_with("2016-05-25T09:24:15Z", &compat).unwrap();
    assert_eq!(calls(), 0);
}

#[test]
fn g6_a_panicking_clock_leaves_no_broken_state() {
    let guard = Settings::scoped(
        SettingsOverride::builtin()
            .zone("utc")
            .unwrap()
            .clock(|| panic!("the clock failed")),
    );
    // Calls that do not need "now" do not meet the clock at all.
    assert!(DateTime::from_iso("2016-05-25T09:24:15Z").is_ok());
    assert!(DateTime::utc(2016, 5, 25, 0, 0, 0, 0).is_ok());
    // Calls that do need it pass the panic on to the caller ...
    for _ in 0..20 {
        assert!(std::panic::catch_unwind(|| DateTime::from_iso("09:24")).is_err());
        assert!(std::panic::catch_unwind(DateTime::now).is_err());
        assert!(std::panic::catch_unwind(Settings::now).is_err());
    }
    // ... and nothing is left behind: the scope is intact, other scopes
    // nest and unwind, and once the clock is gone everything works. (The
    // nesting counter of custom clocks is released on unwind; 60 panics
    // above would otherwise have used it up.)
    assert!(guard.is_active());
    {
        let inner = Settings::scoped(SettingsOverride::new().now(42));
        assert!(inner.is_active());
        assert_eq!(Settings::now(), 42);
    }
    assert!(std::panic::catch_unwind(Settings::now).is_err());
    drop(guard);
    assert!(Settings::now() > 1_600_000_000_000);
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let _counting = Settings::scoped(SettingsOverride::new().clock(|| {
        CALLS.fetch_add(1, Ordering::SeqCst);
        9
    }));
    assert_eq!(Settings::now(), 9);
    assert_eq!(
        CALLS.load(Ordering::SeqCst),
        1,
        "a custom clock is no longer called"
    );
}

// ---------------------------------------------------------------------
// G7: default locale with a calendar xtime does not have
// ---------------------------------------------------------------------

#[test]
fn g7_a_default_locale_cannot_break_every_later_call() {
    let _guard = Settings::scoped(
        SettingsOverride::builtin()
            .zone("utc")
            .unwrap()
            .now(common::FIXED_NOW)
            .locale("ja-u-ca-japanese"),
    );
    assert_eq!(Settings::default_locale().as_deref(), Some("ja"));
    assert!(DateTime::from_iso("2020-01-01T00:00:00Z").is_ok());
    assert!(DateTime::utc(2020, 1, 1, 0, 0, 0, 0).is_ok());
    assert!(DateTime::from_format("2020", "yyyy").is_ok());
    assert!(Duration::from_object(DurationObject::new().days(1)).is_ok());
    // Other keywords of the tag survive.
    let _nu = Settings::scoped(SettingsOverride::new().locale("ar-u-ca-persian-nu-latn-x-me"));
    assert_eq!(Settings::default_locale().as_deref(), Some("ar-u-nu-latn"));
    assert!(DateTime::from_iso("2020-01-01").is_ok());
    // A calendar xtime has is kept.
    let _ok = Settings::scoped(SettingsOverride::new().locale("th-u-ca-buddhist"));
    assert_eq!(
        Settings::default_locale().as_deref(),
        Some("th-u-ca-buddhist")
    );
    assert_eq!(
        DateTime::utc_ymd(2020, 1, 1).unwrap().to_format("y"),
        "2563"
    );
    // Per call the caller still gets the error.
    let opts = DateTimeOptions::new().locale("ja-u-ca-japanese");
    let err = DateTime::from_iso_with("2020-01-01", &opts).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnsupportedCalendar);
}

// ---------------------------------------------------------------------
// C15: echoed input cannot close the quotes around it
// ---------------------------------------------------------------------

#[test]
fn c15_quotes_and_backslashes_are_escaped_in_error_text() {
    let _guard = common::zoned_ctx_utc();
    let unescaped_quotes = |text: &str| {
        let mut count = 0;
        let mut escaped = false;
        for c in text.chars() {
            match c {
                '\\' if !escaped => {
                    escaped = true;
                    continue;
                }
                '"' if !escaped => count += 1,
                _ => {}
            }
            escaped = false;
        }
        count
    };
    let hostile = "x\" is fine. Also the zone \"y\\";
    let errors = [
        TimeZone::parse(hostile).unwrap_err(),
        IanaZone::create(hostile).unwrap_err(),
        DateTime::from_iso(hostile).unwrap_err(),
        DateTime::from_sql(hostile).unwrap_err(),
        DateTime::from_format(hostile, "yyyy").unwrap_err(),
        DateTime::from_format("2020", hostile).unwrap_err(),
        Interval::from_iso(hostile).unwrap_err(),
        Duration::from_iso(hostile).unwrap_err(),
        "x\" y".parse::<xtime::Calendar>().unwrap_err(),
    ];
    for err in errors {
        let text = err.to_string();
        assert!(unescaped_quotes(&text) % 2 == 0, "{text}");
        assert!(unescaped_quotes(&text) <= 4, "{text}");
        assert!(!text.contains("fine. Also the zone \"y"), "{text}");
        if let Some(explanation) = err.explanation() {
            assert!(unescaped_quotes(&explanation) % 2 == 0, "{explanation}");
        }
    }
    let text = TimeZone::parse(hostile).unwrap_err().to_string();
    assert!(
        text.contains(r#"x\" is fine. Also the zone \"y\\"#),
        "{text}"
    );
    // Ordinary input reads as before.
    let text = DateTime::from_iso("it's 5 o'clock")
        .unwrap_err()
        .to_string();
    assert!(text.contains("it's 5 o'clock"), "{text}");
}

// ---------------------------------------------------------------------
// C19: the 64-period bound of the local-time lookup
// ---------------------------------------------------------------------

#[test]
fn c19_hostile_transition_tables_give_consistent_results() {
    let _guard = common::zoned_ctx_utc();
    // 4096 transitions one second apart, alternating between two offsets.
    let mut raw = Raw::sample();
    let start = 1_600_000_000i64;
    raw.times = (0..4096).map(|i| start + i).collect();
    raw.idx = (0..4096).map(|i| (i % 2) as u8).collect();
    raw.types = vec![(3600, 0, 0), (-3600, 1, 4)];
    raw.abbrevs = b"AAA\0BBB\0".to_vec();
    raw.footer = b"AAA-1".to_vec();
    let zone = IanaZone::from_tzif_bytes("Hostile/Sawtooth", &raw.build())
        .unwrap()
        .to_zone()
        .unwrap();
    let started = Instant::now();
    for step in (-8000..8000).step_by(7) {
        let local_ms = (start + step) * 1000;
        // Whatever the lookup answers, it is in range and self-consistent.
        match zone.resolve_local(local_ms) {
            xtime::LocalResolution::Unique { ts, offset } => {
                assert_eq!(ts, local_ms - i64::from(offset) * 1000);
                assert_eq!(zone.offset_seconds(ts), offset);
            }
            xtime::LocalResolution::Ambiguous { earlier, later } => {
                assert!(earlier.0 <= later.0);
                for (ts, offset) in [earlier, later] {
                    assert_eq!(ts, local_ms - i64::from(offset) * 1000);
                    assert_eq!(zone.offset_seconds(ts), offset);
                }
            }
            xtime::LocalResolution::Gap {
                offset_before,
                offset_after,
            } => {
                assert!(offset_before.abs() <= 3600 && offset_after.abs() <= 3600);
            }
        }
        let dt = DateTime::from_millis((start + step) * 1000)
            .unwrap()
            .set_zone(&zone)
            .unwrap();
        assert_eq!(dt.to_millis(), (start + step) * 1000);
        assert!(dt.offset_seconds().abs() <= 3600);
        let rebuilt =
            DateTime::from_object_with(dt.to_object(), &DateTimeOptions::new().zone(zone.clone()));
        if let Ok(rebuilt) = rebuilt {
            assert!(rebuilt.offset_seconds().abs() <= 3600);
            assert!((rebuilt.to_millis() - dt.to_millis()).abs() <= 2 * 3_600_000);
        }
    }
    assert!(started.elapsed() < TIMEOUT);
}

// ---------------------------------------------------------------------
// C20: conversion matrices
// ---------------------------------------------------------------------

#[test]
fn c20_conversion_matrix_rejects_unusable_ratios() {
    let custom = |ratio: f64| {
        ConversionMatrix::custom(
            ConversionAccuracy::Casual,
            &[(Unit::Year, Unit::Month, ratio)],
        )
    };
    for bad in [
        5e-324,
        f64::MIN_POSITIVE,
        f64::MIN_POSITIVE / 2.0,
        1e-300,
        0.0,
        -0.0,
        -12.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        1e300,
    ] {
        let err = custom(bad).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument, "{bad:e}");
    }
    // A derived ratio that leaves the range is refused too.
    let derived = ConversionMatrix::custom(
        ConversionAccuracy::Casual,
        &[
            (Unit::Second, Unit::Millisecond, 1e-9),
            (Unit::Minute, Unit::Second, 1e-9),
        ],
    );
    assert!(derived.is_err());
    // An ordinary custom table still works, and a duration keeps its size
    // through `shift_to_all` (the reviewer's probe lost all of it).
    let matrix = custom(13.0).unwrap();
    assert_eq!(matrix.ratio(Unit::Year, Unit::Month), Some(13.0));
    let d = Duration::from_object_with(
        DurationObject::new().years(1.5),
        &DurationOptions::new().matrix(matrix),
    )
    .unwrap();
    let shifted = d.shift_to_all();
    assert!(shifted.to_millis() >= d.to_millis());
    assert_ne!(shifted.to_iso(), "PT0S");
}

// ---------------------------------------------------------------------
// S3: Windows device names
// ---------------------------------------------------------------------

#[test]
fn s3_windows_device_names_are_not_zone_names() {
    let _guard = common::zoned_ctx_utc();
    let bytes = fixed_tzif(60);
    for name in [
        "CON",
        "con",
        "Con",
        "PRN",
        "AUX",
        "NUL",
        "nul",
        "COM1",
        "com9",
        "LPT1",
        "lpt9",
        "NUL.txt",
        "con.tzif",
        "Aux.a.b",
        "Europe/NUL",
        "nul/Paris",
        "Etc/com3.x",
        "America/Argentina/LPT5",
    ] {
        assert!(IanaZone::from_tzif_bytes(name, &bytes).is_err(), "{name}");
        assert!(!IanaZone::is_valid_zone(name), "{name}");
        assert!(TimeZone::parse(name).is_err(), "{name}");
        assert!(DateTime::from_iso(&format!("2020-01-01T00:00[{name}]")).is_err());
    }
    // Names that only look similar are still names.
    for name in [
        "COM0",
        "COM10",
        "LPT",
        "Console",
        "Null",
        "CONS",
        "Auxiliary",
        "Etc/COM",
    ] {
        assert!(IanaZone::from_tzif_bytes(name, &bytes).is_ok(), "{name}");
    }
    // In a directory source such an entry is never opened or listed.
    let dir = TempDir::new("devices");
    dir.write("Fine", &bytes);
    for name in ["NUL", "con.tzif", "Etc/COM1"] {
        // On Windows these cannot be created as files at all.
        let path = dir.path().join(name);
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let _ = std::fs::write(&path, &bytes);
    }
    let _scope = Settings::scoped(
        SettingsOverride::builtin().tz_source(TzSource::Dir(dir.path().to_path_buf())),
    );
    assert!(IanaZone::create("Fine").is_ok());
    assert!(IanaZone::create("NUL").is_err());
    assert!(IanaZone::create("Etc/COM1").is_err());
    assert_eq!(Info::available_zones(), ["Fine"]);
}
