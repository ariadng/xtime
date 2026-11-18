use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration as StdDuration, Instant};
use xtime::*;

/// A zone whose answers come from a closure.
struct Evil<F: Fn(i64) -> i32 + Send + Sync>(F, String, AtomicU64);
impl<F: Fn(i64) -> i32 + Send + Sync> std::fmt::Debug for Evil<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Evil")
    }
}
impl<F: Fn(i64) -> i32 + Send + Sync> Zone for Evil<F> {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("evil")
    }
    fn name(&self) -> String {
        self.1.clone()
    }
    fn is_universal(&self) -> bool {
        false
    }
    fn offset_seconds(&self, ts: i64) -> i32 {
        self.2.fetch_add(1, Ordering::Relaxed);
        (self.0)(ts)
    }
    fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
        Some("x\n\u{1b}[31m".repeat(100_000))
    }
}

fn exercise(label: &str, tz: &TimeZone) {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let mut out = Vec::new();
        for ts in [0i64, 1_700_000_000_000, 8_640_000_000_000_000, -8_640_000_000_000_000] {
            let base = DateTime::from_millis(ts).unwrap();
            let d = base.set_zone(tz);
            out.push(format!("set_zone:{}", d.as_ref().map(|d| d.to_iso()).unwrap_or_else(|e| format!("ERR {}", e.kind_str()))));
            let d2 = base.to_zone(tz);
            out.push(format!("to_zone:{}[{}]", d2.to_iso(), d2.zone_name().chars().take(20).collect::<String>()));
            if let Ok(d) = d {
                let _ = d.plus(DurationObject::new().months(1).hours(1)).map(|x| x.to_iso());
                let _ = d.start_of(Unit::Day).map(|x| x.to_iso());
                let _ = d.end_of(Unit::Year).map(|x| x.to_iso());
                let _ = d.set(DateObject::new().hour(3));
                let _ = d.is_in_dst();
                let _ = d.get_possible_offsets();
                let _ = d.to_format("ZZZZ ZZZZZ z Z ZZ ZZZ");
                let _ = d.to_locale_string(FormatOptions::default());
                let _ = d.diff(&base, Unit::Month);
                let _ = d.to_relative();
                let _ = d.offset_name_long().map(|s| s.len());
                let _ = format!("{d:?}").len();
            }
            let o = DateTime::from_object_with(DateObject::new().year(2020).month(3).day(8).hour(2).minute(30), &DateTimeOptions::new().zone(tz));
            out.push(format!("from_object:{}", o.map(|d| d.to_iso()).unwrap_or_else(|e| format!("ERR {}", e.kind_str()))));
            for dis in [Disambiguation::Earlier, Disambiguation::Later, Disambiguation::Reject, Disambiguation::LuxonCompat] {
                let _ = DateTime::from_object_with(DateObject::new().year(2020).month(3).day(8).hour(2).minute(30), &DateTimeOptions::new().zone(tz).disambiguation(dis));
            }
            let _ = DateTime::from_iso_with("2020-03-08T02:30:00", &DateTimeOptions::new().zone(tz));
            let _ = Info::has_dst(tz);
        }
        out
    }));
    match r {
        Ok(out) => eprintln!("{label}: {}", out.join(" | ").chars().take(700).collect::<String>()),
        Err(_) => eprintln!("{label}: PANIC"),
    }
}

trait KindStr {
    fn kind_str(&self) -> String;
}
impl KindStr for Error {
    fn kind_str(&self) -> String {
        format!("{:?}", self.kind())
    }
}

#[test]
fn custom_zones() {
    let counter = Arc::new(AtomicI64::new(0));
    let c2 = counter.clone();
    let zones: Vec<(&str, TimeZone)> = vec![
        ("i32::MAX", TimeZone::custom(Arc::new(Evil(|_| i32::MAX, "max".into(), AtomicU64::new(0))))),
        ("i32::MIN", TimeZone::custom(Arc::new(Evil(|_| i32::MIN, "min".into(), AtomicU64::new(0))))),
        ("359999", TimeZone::custom(Arc::new(Evil(|_| 359_999, "edge".into(), AtomicU64::new(0))))),
        ("-359999", TimeZone::custom(Arc::new(Evil(|_| -359_999, "edge".into(), AtomicU64::new(0))))),
        ("360000", TimeZone::custom(Arc::new(Evil(|_| 360_000, "over".into(), AtomicU64::new(0))))),
        ("alternating", TimeZone::custom(Arc::new(Evil(move |_| if c2.fetch_add(1, Ordering::Relaxed) % 2 == 0 { 3600 } else { -3600 }, "alt".into(), AtomicU64::new(0))))),
        ("ts-dependent", TimeZone::custom(Arc::new(Evil(|ts| (ts.rem_euclid(7_200_000) / 1000) as i32 - 3600, "saw".into(), AtomicU64::new(0))))),
        ("ts-parity", TimeZone::custom(Arc::new(Evil(|ts| if ts.rem_euclid(2000) < 1000 { 359_999 } else { -359_999 }, "par".into(), AtomicU64::new(0))))),
        ("huge name", TimeZone::custom(Arc::new(Evil(|_| 0, "A\n\"\u{202e}".repeat(1_000_000), AtomicU64::new(0))))),
    ];
    for (label, tz) in &zones {
        let s = Instant::now();
        exercise(label, tz);
        eprintln!("   ({:?})", s.elapsed());
    }
    // a zone that calls back into xtime (settings + system zone + parsing) from inside offset_seconds
    let reentrant = TimeZone::custom(Arc::new(Evil(
        |ts| {
            let _ = Settings::now();
            let _ = Settings::default_zone().offset_seconds(ts);
            let _ = DateTime::from_iso("2020-01-01T00:00[Europe/Paris]");
            60
        },
        "reent".into(),
        AtomicU64::new(0),
    )));
    exercise("reentrant", &reentrant);
    // ... and as the default zone
    let (tx, rx) = mpsc::channel();
    let rz = reentrant.clone();
    std::thread::spawn(move || {
        Settings::set_default_zone(&rz).unwrap();
        let d = DateTime::now();
        let s = d.to_iso();
        let l = DateTime::local(2020, 1, 1, 0, 0, 0, 0).map(|d| d.to_iso());
        Settings::reset();
        let _ = tx.send(format!("{s} {l:?}"));
    });
    match rx.recv_timeout(StdDuration::from_secs(10)) {
        Ok(s) => eprintln!("reentrant default zone: {s}"),
        Err(_) => eprintln!("reentrant default zone: DEADLOCK/timeout or panic"),
    }
}

struct CallsBackOnDrop;
impl Drop for CallsBackOnDrop {
    fn drop(&mut self) {
        let _ = Settings::now();
    }
}

#[test]
fn clock_drop_reentrancy() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let guard = CallsBackOnDrop;
        Settings::set_now(move || {
            let _keep = &guard;
            1_000
        });
        let _ = tx.send("installed");
        // Replacing the clock drops the old closure (and `guard`) ...
        Settings::reset_now();
        let _ = tx.send("replaced");
    });
    assert_eq!(rx.recv_timeout(StdDuration::from_secs(5)), Ok("installed"));
    match rx.recv_timeout(StdDuration::from_secs(5)) {
        Ok(s) => eprintln!("clock drop: {s} (no deadlock)"),
        Err(e) => eprintln!("clock drop: DEADLOCK or panic ({e:?}) -- Settings::reset_now() never returned"),
    }
}

#[test]
fn clock_reentrancy() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _g = Settings::scoped(SettingsOverride::new().clock(|| {
            // calls back into xtime
            let _ = Settings::default_zone();
            let _ = DateTime::from_iso("2020-01-01");
            i64::MAX
        }));
        let n = Settings::now();
        let d = DateTime::now();
        let _ = tx.send(format!("now={n} {}", d.to_iso()));
    });
    eprintln!("clock reentrancy: {:?}", rx.recv_timeout(StdDuration::from_secs(5)));
    // recursion: clock that calls Settings::now()
    let (tx, rx) = mpsc::channel();
    let h = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || {
        let _g = Settings::scoped(SettingsOverride::new().clock(|| Settings::now()));
        let _ = tx.send("start");
        let n = Settings::now();
        let _ = tx.send("returned");
        n
    });
    let _ = rx.recv_timeout(StdDuration::from_secs(5));
    eprintln!("self-recursive clock: {:?} (stack overflow aborts the process if it prints nothing)", rx.recv_timeout(StdDuration::from_secs(5)));
    let _ = h;
}

#[test]
fn scope_misuse() {
    let a = Settings::scoped(SettingsOverride::new().now(1));
    let b = Settings::scoped(SettingsOverride::new().now(2));
    drop(a);
    eprintln!("after dropping outer guard first: now={} (b alive, wanted 2)", Settings::now() == 2);
    let c = Settings::scoped(SettingsOverride::new().now(3));
    let d = Settings::scoped(SettingsOverride::new().now(4));
    drop(b);
    eprintln!("after dropping stale guard b: now==4? {} (d alive)", Settings::now() == 4);
    drop(c);
    drop(d);
    // depth cap
    let mut guards = Vec::new();
    for i in 0..1030 {
        guards.push(Settings::scoped(SettingsOverride::new().now(i)));
    }
    eprintln!("depth 1030: now={} (wanted 1029)", Settings::now());
    drop(guards);
    // forget
    std::mem::forget(Settings::scoped(SettingsOverride::new().now(77)));
    eprintln!("after mem::forget(guard): now={}", Settings::now());
}

#[test]
fn format_truncation() {
    let dt = DateTime::utc(2020, 1, 2, 3, 4, 5, 6).unwrap();
    let fmt = format!("{}yyyy-MM-dd", "'x'".repeat(340));
    let out = dt.to_format(&fmt);
    eprintln!("fmt len {} -> out len {} tail {:?}", fmt.len(), out.len(), &out[out.len().saturating_sub(12)..]);
    let fmt = format!("{}é yyyy", "é".repeat(511));
    let out = dt.to_format(&fmt);
    eprintln!("multibyte fmt len {} -> out chars {} ends_with year: {}", fmt.len(), out.chars().count(), out.ends_with("2020"));
    let d = xtime::Duration::from_object(DurationObject::new().hours(5)).unwrap();
    let fmt = format!("{}h", "'x'".repeat(400));
    eprintln!("duration fmt len {} -> {}", fmt.len(), d.to_format(&fmt).len());
    let iv = Interval::from_date_times(&dt, &dt.plus(DurationObject::new().days(1)).unwrap()).unwrap();
    eprintln!("interval to_format_with sep 1MB -> {}", iv.to_format_with("yyyy", &"-".repeat(1 << 20)).len());
}

#[test]
fn matrix() {
    for ov in [
        vec![(Unit::Year, Unit::Month, f64::MIN_POSITIVE)],
        vec![(Unit::Year, Unit::Month, 4.9e-324)],
        vec![(Unit::Year, Unit::Month, f64::MAX)],
        vec![(Unit::Second, Unit::Millisecond, 1e-300), (Unit::Minute, Unit::Second, 1e-300)],
        vec![(Unit::Year, Unit::Quarter, 1e300), (Unit::Quarter, Unit::Month, 1e300)],
        vec![(Unit::Day, Unit::Hour, 1e-200), (Unit::Hour, Unit::Minute, 1e-200)],
    ] {
        match ConversionMatrix::custom(ConversionAccuracy::Casual, &ov) {
            Ok(m) => {
                let o = DurationOptions::new().matrix(m);
                let d = xtime::Duration::from_object_with(DurationObject::new().years(1.5).days(40).seconds(1e9).milliseconds(1), &o).unwrap();
                let s = Instant::now();
                let r = catch_unwind(AssertUnwindSafe(|| {
                    format!(
                        "all={} norm={} resc={} ms={} human={}",
                        d.shift_to_all().to_iso(),
                        d.normalize().to_iso(),
                        d.rescale().to_iso(),
                        d.to_millis(),
                        d.shift_to_all().to_human().len()
                    )
                }));
                eprintln!("{ov:?}: {:?} ({:?})", r.map(|s| s.chars().take(300).collect::<String>()).map_err(|_| "PANIC"), s.elapsed());
                let dt = DateTime::utc(2020, 1, 1, 0, 0, 0, 0).unwrap();
                eprintln!("   plus -> {:?}", dt.plus(&d).map(|x| x.to_iso()).map_err(|e| e.to_string()));
            }
            Err(e) => eprintln!("{ov:?}: rejected {e}"),
        }
    }
}
