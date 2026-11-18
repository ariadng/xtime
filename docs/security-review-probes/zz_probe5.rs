use std::fs;
use std::path::PathBuf;
use std::time::Instant;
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

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("xtime-probe-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn try_zone(root: &PathBuf, name: &str) -> String {
    let _g = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(root.clone())));
    IanaZone::reset_cache();
    let s = Instant::now();
    let r = IanaZone::create(name);
    let e = s.elapsed();
    match r {
        Ok(z) => format!("OK name={:?} off={} ({e:?})", z.name(), z.offset_seconds(0)),
        Err(err) => format!("ERR {err} ({e:?})"),
    }
}

#[cfg(unix)]
#[test]
fn dir_source_paths() {
    use std::os::unix::fs::symlink;
    let base = scratch("paths");
    let root = base.join("zoneinfo");
    let outside = base.join("outside");
    fs::create_dir_all(root.join("Europe")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(root.join("Europe/Paris"), simple(3600)).unwrap();
    fs::write(outside.join("Secret"), simple(7200)).unwrap();
    fs::write(base.join("Sibling"), simple(10800)).unwrap();
    // sibling directory whose name has the root as a string prefix
    fs::create_dir_all(base.join("zoneinfo2")).unwrap();
    fs::write(base.join("zoneinfo2/Z"), simple(14400)).unwrap();
    symlink(base.join("zoneinfo2/Z"), root.join("PrefixEscape")).unwrap();
    symlink(outside.join("Secret"), root.join("LinkOut")).unwrap();
    symlink(&outside, root.join("DirOut")).unwrap();
    symlink("../Sibling", root.join("RelOut")).unwrap();
    symlink("Europe/Paris", root.join("LinkIn")).unwrap();
    symlink("Europe", root.join("DirIn")).unwrap();
    symlink("/dev/zero", root.join("Zero")).unwrap();
    symlink("Loop", root.join("Loop")).unwrap();
    fs::create_dir_all(root.join("ADir")).unwrap();
    // FIFO
    let fifo = root.join("Fifo");
    let st = std::process::Command::new("mkfifo").arg(&fifo).status();
    eprintln!("mkfifo: {st:?}");
    // big sparse file
    let big = fs::File::create(root.join("Big")).unwrap();
    big.set_len(8 << 30).unwrap();
    // exactly at limit +1
    fs::write(root.join("Over"), vec![0u8; (1 << 20) + 1]).unwrap();
    // case collisions
    fs::write(root.join("Europe/PARIS"), simple(1)).unwrap();
    fs::write(root.join("Europe/paris"), simple(2)).unwrap();
    fs::write(root.join("abc"), simple(5)).unwrap();
    fs::write(root.join("ABC"), simple(6)).unwrap();
    fs::write(root.join("tzdata.zi"), simple(7)).unwrap();
    fs::write(root.join("-dash"), simple(8)).unwrap();
    fs::write(root.join("sp ace"), simple(9)).unwrap();

    for name in [
        "Europe/Paris", "europe/paris", "EUROPE/PARIS", "Europe/PaRiS", "LinkOut", "DirOut/Secret", "RelOut", "PrefixEscape", "LinkIn", "DirIn/Paris", "Zero",
        "Loop", "ADir", "Fifo", "Big", "Over", "abc", "ABC", "Abc", "tzdata.zi", "-dash", "sp ace", "Europe/Paris/", "Europe//Paris", "/Europe/Paris",
        "Europe/../Europe/Paris", "./Europe/Paris", "Europe/Paris\0", "Europe\\Paris", "..", ".", "", "Europe/.Paris", "Europe/Paris.", "Europe/Paris..",
        "C:/Windows", "CON", "NUL", "Europe/Paris:Zone.Identifier", "Europe/Pariſ", "Ｅurope/Paris", "Europe/Paris\n", " Europe/Paris", "Europe/Paris ",
        "localtime", "posixrules", "posix/Europe/Paris", "right/Europe/Paris", "POSIX/x", "a/b/c/d", "a/b/c/d/e",
    ] {
        eprintln!("{name:32?} -> {}", try_zone(&root, name));
    }
    // root that is itself a symlink
    symlink(&root, base.join("rootlink")).unwrap();
    eprintln!("via rootlink: {}", try_zone(&base.join("rootlink"), "Europe/Paris"));
    // root that is a file / missing / relative
    eprintln!("root is file: {}", try_zone(&root.join("Europe/Paris"), "x"));
    eprintln!("root missing: {}", try_zone(&base.join("nope"), "Europe/Paris"));
    eprintln!("root '/': {}", try_zone(&PathBuf::from("/"), "etc/hostname"));
    eprintln!("root '/': {}", try_zone(&PathBuf::from("/"), "dev/zero"));
    eprintln!("root '/': {}", try_zone(&PathBuf::from("/"), "proc/self/environ"));

    // listing
    let _g = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(root.clone())));
    let s = Instant::now();
    let zones = Info::available_zones();
    eprintln!("available_zones ({:?}): {zones:?}", s.elapsed());
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn failed_lookup_cost() {
    IanaZone::reset_cache();
    let s = Instant::now();
    let n = 2000;
    for i in 0..n {
        let _ = DateTime::from_iso(&format!("2016-05-25T09:24[America/Nope{i}]"));
    }
    eprintln!("{n} failed [zone] lookups, default source: {:?}", s.elapsed());
    let _g = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Embedded));
    let s = Instant::now();
    for i in 0..n {
        let _ = DateTime::from_iso(&format!("2016-05-25T09:24[America/Nope{i}]"));
    }
    eprintln!("{n} failed [zone] lookups, embedded: {:?}", s.elapsed());
    let s = Instant::now();
    for _ in 0..n {
        let _ = DateTime::from_iso("2016-05-25T09:24[America/New_York]");
    }
    eprintln!("{n} cached lookups, embedded: {:?}", s.elapsed());
}

#[test]
fn system_zone_env() {
    eprintln!(
        "TZ={:?} TZDIR={:?} -> system zone {:?} via {:?}; default source",
        std::env::var("TZ").ok(),
        std::env::var("TZDIR").ok(),
        SystemZone::instance().name(),
        SystemZone::detection()
    );
    eprintln!("  offset(0)={} ", SystemZone::instance().offset_seconds(0));
    eprintln!("  Europe/Paris -> {:?}", IanaZone::create("Europe/Paris").map(|z| (z.source(), z.offset_seconds(0))).map_err(|e| e.to_string()));
    let _g = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Embedded));
    eprintln!(
        "  embedded: system zone {:?} via {:?}",
        SystemZone::instance().name(),
        SystemZone::detection()
    );
    eprintln!("  embedded Europe/Paris -> {:?}", IanaZone::create("Europe/Paris").map(|z| (z.source(), z.offset_seconds(0))).map_err(|e| e.to_string()));
}
