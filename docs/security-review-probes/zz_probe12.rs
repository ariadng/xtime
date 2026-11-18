#![cfg(unix)]
use std::fs;
use std::os::unix::fs::symlink;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration as StdDuration, Instant};
use xtime::*;

fn header(version: u8, counts: [u32; 6]) -> Vec<u8> {
    let mut out = b"TZif".to_vec();
    out.push(version);
    out.extend_from_slice(&[0; 15]);
    for c in counts {
        out.extend_from_slice(&c.to_be_bytes());
    }
    out
}

fn simple(utoff: i32) -> Vec<u8> {
    let mut out = header(b'2', [0, 0, 0, 0, 1, 1]);
    out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0]);
    out.extend_from_slice(&header(b'2', [0, 0, 0, 0, 1, 4]));
    out.extend_from_slice(&utoff.to_be_bytes());
    out.push(0);
    out.push(0);
    out.extend_from_slice(b"XXX\0");
    out.extend_from_slice(b"\n\n");
    out
}

#[test]
fn symlink_swap_race() {
    let base = std::env::temp_dir().join(format!("xtime-probe-race-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let root = base.join("zoneinfo");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(base.join("outside")).unwrap();
    // "Secret" lives outside the root; offset 7777 marks it.
    fs::write(base.join("outside/Secret"), simple(7777)).unwrap();
    fs::write(root.join("Race"), simple(1111)).unwrap();
    fs::write(root.join("good.tmp"), simple(1111)).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let s2 = stop.clone();
    let (r2, b2) = (root.clone(), base.clone());
    let swapper = std::thread::spawn(move || {
        let mut n = 0u64;
        while !s2.load(Ordering::Relaxed) {
            // regular file -> symlink that leaves the root -> regular file ...
            let _ = symlink(b2.join("outside/Secret"), r2.join("link.tmp"));
            let _ = fs::rename(r2.join("link.tmp"), r2.join("Race"));
            let _ = fs::write(r2.join("good.tmp"), simple(1111));
            let _ = fs::rename(r2.join("good.tmp"), r2.join("Race"));
            n += 1;
        }
        n
    });
    let _g = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(root.clone())));
    let start = Instant::now();
    let (mut inside, mut refused, mut escaped, mut other) = (0u64, 0u64, 0u64, 0u64);
    while start.elapsed() < StdDuration::from_secs(8) && escaped < 5 {
        IanaZone::reset_cache();
        match IanaZone::create("Race") {
            Ok(z) if z.offset_seconds(0) == 1111 => inside += 1,
            Ok(z) if z.offset_seconds(0) == 7777 => escaped += 1,
            Ok(_) => other += 1,
            Err(_) => refused += 1,
        }
    }
    stop.store(true, Ordering::Relaxed);
    let swaps = swapper.join().unwrap();
    eprintln!("swaps={swaps} loads: inside={inside} refused={refused} other={other} ESCAPED (file outside the root was read)={escaped}");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn listing_cost() {
    let s = Instant::now();
    let n = Info::available_zones().len();
    eprintln!("Info::available_zones() default source: {n} zones in {:?}", s.elapsed());
    let s = Instant::now();
    let n = Info::available_zones().len();
    eprintln!("Info::available_zones() again: {n} zones in {:?}", s.elapsed());
    let s = Instant::now();
    for _ in 0..1000 {
        let _ = SystemZone::instance().offset_seconds(0);
    }
    eprintln!("1000 x SystemZone offset: {:?}", s.elapsed());
    let d = DateTime::now();
    let s = Instant::now();
    for _ in 0..1000 {
        let _ = d.plus(DurationObject::new().days(1)).unwrap();
    }
    eprintln!("1000 x now().plus(1 day) in system zone: {:?}", s.elapsed());
}
