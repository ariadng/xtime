use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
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

#[test]
fn strict_and_leap() {
    let _g = Settings::scoped(SettingsOverride::new().zone("UTC").unwrap().now(1_700_000_000_000));
    let strict = DateTimeOptions::new().strict_offset(true).set_zone(true);
    let lax = DateTimeOptions::new().set_zone(true);
    for s in [
        "2016-11-06T01:30:00-05:00[America/New_York]",
        "2016-11-06T01:30:00-04:00[America/New_York]",
        "2016-11-06T01:30:00+09:00[America/New_York]",
        "2016-11-06T01:30:00Z[America/New_York]",
        "2016-05-25T09:24+02:00[Europe/Paris]",
        "2016-05-25T09:24+05:00[Europe/Paris]",
        "2016-05-25T09:24+05:00[+05:30]",
        "2016-05-25T09:24+05:30[+05:30]",
    ] {
        let a = DateTime::from_iso_with(s, &lax).map(|d| d.to_iso()).map_err(|e| e.to_string());
        let b = DateTime::from_iso_with(s, &strict).map(|d| d.to_iso()).map_err(|e| e.to_string());
        eprintln!("{s:48} lax={a:?}\n{:48} strict={b:?}", "");
    }
    for p in [LeapSecondPolicy::Reject, LeapSecondPolicy::Clamp] {
        for s in ["2016-12-31T23:59:60Z", "2016-06-15T12:30:60Z", "2016-12-31T23:59:60.999Z", "2016-12-31T23:59:61Z", "2016-12-31T24:00:60Z"] {
            let r = DateTime::from_iso_with(s, &DateTimeOptions::new().leap_seconds(p)).map(|d| d.to_iso()).map_err(|e| e.to_string());
            eprintln!("{p:?} {s} -> {r:?}");
        }
    }
}

#[test]
fn same_name_zones() {
    let real = IanaZone::create("Europe/Paris").unwrap();
    let fake = IanaZone::from_tzif_bytes("Europe/Paris", &simple(-36_000)).unwrap();
    let rt = real.to_zone().unwrap();
    let ft = fake.to_zone().unwrap();
    eprintln!("real == fake: {} (offsets {} vs {})", rt == ft, rt.offset_seconds(0), ft.offset_seconds(0));
    let d = DateTime::from_millis(0).unwrap().set_zone(&rt).unwrap();
    let moved = d.set_zone(&ft).unwrap();
    eprintln!("set_zone(fake) -> {} offset {} (zone data swapped? {})", moved.to_iso(), moved.offset_seconds(), moved.offset_seconds() == -36_000);
    let kept = d.set_zone_keep_local(&ft).unwrap();
    eprintln!("set_zone_keep_local(fake) -> {}", kept.to_iso());
    // posix
    let p = IanaZone::from_posix_tz("UTC0").unwrap().to_zone().unwrap();
    let q = IanaZone::from_tzif_bytes("UTC0", &simple(7200)).unwrap().to_zone().unwrap();
    eprintln!("posix UTC0 == tzif named UTC0: {}", p == q);
}

#[cfg(unix)]
#[test]
fn cache_key_case_confusion() {
    let base = std::env::temp_dir().join(format!("xtime-probe-case-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("Zone")).unwrap();
    fs::write(base.join("Zone/Alpha"), simple(3600)).unwrap();
    fs::write(base.join("Zone/ALPHA"), simple(-3600)).unwrap();
    let _g = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(base.clone())));
    IanaZone::reset_cache();
    let a1 = IanaZone::create("Zone/Alpha").unwrap();
    let b1 = IanaZone::create("Zone/ALPHA").unwrap();
    eprintln!("order 1: Zone/Alpha -> {} {} ; Zone/ALPHA -> {} {}", a1.name(), a1.offset_seconds(0), b1.name(), b1.offset_seconds(0));
    IanaZone::reset_cache();
    let b2 = IanaZone::create("Zone/ALPHA").unwrap();
    let a2 = IanaZone::create("Zone/Alpha").unwrap();
    eprintln!("order 2: Zone/Alpha -> {} {} ; Zone/ALPHA -> {} {}", a2.name(), a2.offset_seconds(0), b2.name(), b2.offset_seconds(0));
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn stale_cache_after_file_change() {
    let base = std::env::temp_dir().join(format!("xtime-probe-stale-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("Zed"), simple(3600)).unwrap();
    let _g = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(base.clone())));
    let a = IanaZone::create("Zed").unwrap().offset_seconds(0);
    fs::write(base.join("Zed"), simple(7200)).unwrap();
    let b = IanaZone::create("Zed").unwrap().offset_seconds(0);
    fs::remove_file(base.join("Zed")).unwrap();
    let c = IanaZone::create("Zed").map(|z| z.offset_seconds(0));
    eprintln!("before {a}, after rewrite {b}, after delete {c:?}");
    let _ = fs::remove_dir_all(&base);
}

fn hostile_locale(tag: &str, f: impl FnOnce(&mut LocaleData)) -> bool {
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = tag.to_string().into();
    f(&mut data);
    match Locale::register(data) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("register {tag}: rejected {e}");
            false
        }
    }
}

fn run_locale(tag: &str) {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let s = Instant::now();
        let dt = DateTime::utc(2020, 9, 6, 15, 4, 5, 6).unwrap().set_locale(tag);
        let mut total = 0usize;
        for f in ["D", "DD", "DDD", "DDDD", "t", "tt", "ttt", "tttt", "f", "ff", "fff", "ffff", "F", "FF", "FFF", "FFFF", "MMMM MMM EEEE EEE a G GG", "ffff ".repeat(200).as_str()] {
            total += dt.to_format(f).len();
            let text = dt.to_format(f);
            let _ = DateTime::from_format_with(&text, f, &DateTimeOptions::new().locale(tag));
            let _ = DateTime::from_format_with("September Sunday PM 2020", "MMMM EEEE a yyyy", &DateTimeOptions::new().locale(tag));
        }
        total += dt.to_locale_string(FormatOptions::default()).len();
        let _ = dt.to_locale_parts(FormatOptions::default());
        total += dt.to_relative().map(|s| s.len()).unwrap_or(0);
        total += dt.to_relative_calendar().map(|s| s.len()).unwrap_or(0);
        let d = xtime::Duration::from_object_with(DurationObject::new().years(1).months(2).days(3).hours(4).seconds(1e21), &DurationOptions::new().locale(tag)).unwrap();
        total += d.to_human().len();
        total += d.to_format("y M d h s").len();
        let iv = Interval::from_date_times(&dt, &dt.plus(DurationObject::new().days(40)).unwrap()).unwrap();
        total += iv.to_locale_string(FormatOptions::default()).len();
        let _ = Info::months(MonthWidth::Long, &LocaleOptions::new().locale(tag));
        let _ = Info::weekdays(TextWidth::Long, &LocaleOptions::new().locale(tag));
        let _ = Info::eras(TextWidth::Long, &LocaleOptions::new().locale(tag));
        let _ = Info::meridiems(&LocaleOptions::new().locale(tag));
        // parsing garbage against the locale's names
        let s2 = Instant::now();
        let fmt = "MMMM".to_string() + &"EEEEMMMM".repeat(120);
        let _ = DateTime::from_format_with(&"a".repeat(2048), &fmt, &DateTimeOptions::new().locale(tag));
        (total, s.elapsed(), s2.elapsed())
    }));
    match r {
        Ok((total, e, e2)) => eprintln!("{tag}: ok, {total} output bytes, {e:?} (parse stress {e2:?})"),
        Err(_) => eprintln!("{tag}: PANIC"),
    }
}

#[test]
fn hostile_locales() {
    if hostile_locale("xa", |d| {
        for m in d.months.format.long.iter_mut().chain(d.months.format.short.iter_mut()).chain(d.months.standalone.long.iter_mut()) {
            *m = "".into();
        }
        for m in d.weekdays.format.long.iter_mut().chain(d.weekdays.standalone.long.iter_mut()) {
            *m = "".into();
        }
        d.meridiems = ["".into(), "".into()];
        d.eras = [["".into(), "".into()], ["".into(), "".into()], ["".into(), "".into()]];
        d.group_separator = "".into();
    }) {
        run_locale("xa");
    }
    if hostile_locale("xb", |d| {
        let big = "{0}{1}'".repeat(BIG);
        d.patterns.date_short = big.clone().into();
        d.patterns.date_full = big.clone().into();
        d.patterns.datetime_join_short = big.clone().into();
        d.patterns.datetime_join_huge = big.clone().into();
        d.patterns.zone_join = big.clone().into();
        d.patterns.range_separator = big.clone().into();
        d.patterns.time_simple = "hhhhhhhhhhhhhhhhhhhhhhhhhh'".repeat(BIG / 10).into();
        for l in d.lists.iter_mut().take(0) {
            l.pair = big.clone().into();
            l.start = big.clone().into();
            l.middle = big.clone().into();
            l.end = big.clone().into();
        }
    }) {
        run_locale("xb");
    }
    if hostile_locale("xc", |d| {
        for m in d.months.format.long.iter_mut() {
            *m = "a".repeat(2000).into();
        }
        for m in d.weekdays.format.long.iter_mut().chain(d.weekdays.standalone.long.iter_mut()) {
            *m = ("a".repeat(1000) + &".".repeat(1000)).into();
        }
        d.decimal_separator = '\u{0}';
        d.group_separator = "\u{202e}".repeat(1000).into();
        d.min_grouping_digits = 0;
        d.plural = PluralRule::Custom(|_| PluralCategory::Zero);
    }) {
        run_locale("xc");
    }
    // tag tricks
    for tag in ["en-US", "EN-us", "en", "xx-u-nu-arab", "a", "", "en_US", "en-US-u-ca-islamic", "x-private", "en-\u{0}", "i-klingon", "zz-Zzzz-ZZ-u-nu-latn-ca-gregory-x-a-b-c-d-e-f-g"] {
        let ok = hostile_locale(tag, |_| {});
        eprintln!("register tag {tag:?}: {ok}; en-US still English? {}", DateTime::utc(2020, 9, 6, 0, 0, 0, 0).unwrap().set_locale("en-US").to_format("MMMM"));
    }
    // override a built-in
    hostile_locale("en-US", |d| {
        for m in d.months.format.long.iter_mut() {
            *m = "PWNED".into();
        }
    });
    eprintln!("after registering en-US override: {} / default locale {}", DateTime::utc(2020, 9, 6, 0, 0, 0, 0).unwrap().set_locale("en-US").to_format("MMMM"), DateTime::utc(2020, 9, 6, 0, 0, 0, 0).unwrap().to_format("MMMM"));
    eprintln!("garbage tag falls back to: {}", DateTime::utc(2020, 9, 6, 0, 0, 0, 0).unwrap().set_locale("!!!").to_format("MMMM"));
    // registry fill
    let s = Instant::now();
    let mut n = 0;
    for a in b'a'..=b'z' {
        for b in b'a'..=b'z' {
            for c in [b'q', b'x'] {
                let tag = String::from_utf8(vec![b'q', a, b, b'-', b'Q', c.to_ascii_uppercase()]).unwrap();
                if hostile_locale_quiet(&tag) {
                    n += 1;
                }
            }
        }
    }
    eprintln!("registered {n} of 1352 extra locales in {:?}", s.elapsed());
}

fn hostile_locale_quiet(tag: &str) -> bool {
    let mut data = Locale::resolve("en-GB").data().clone();
    data.tag = tag.to_string().into();
    Locale::register(data).is_ok()
}
const BIG: usize = 2000;
