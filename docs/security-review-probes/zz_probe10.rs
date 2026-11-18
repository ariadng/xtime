use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration as StdDuration, Instant, SystemTime, UNIX_EPOCH};
use xtime::__internal as int;
use xtime::*;

const I: &[i64] = &[
    i64::MIN,
    i64::MIN + 1,
    -400_001,
    -400_000,
    -1,
    0,
    1,
    2,
    7,
    12,
    13,
    53,
    366,
    400_000,
    400_001,
    146_999_999,
    147_000_001,
    8_640_000_000_000_000,
    i64::MAX - 1,
    i64::MAX,
];
const B: &[u8] = &[0, 1, 2, 6, 7, 8, 12, 13, 28, 31, 32, 127, 128, 254, 255];

#[test]
fn internal_total() {
    let mut panics = 0;
    let mut first = String::new();
    let mut run = |label: String, f: &mut dyn FnMut()| {
        if catch_unwind(AssertUnwindSafe(|| f())).is_err() {
            panics += 1;
            if first.is_empty() {
                first = label;
            }
        }
    };
    for &y in I {
        run(format!("is_leap_year {y}"), &mut || {
            let _ = int::is_leap_year(y);
            let _ = int::days_in_year(y);
            let _ = int::civil_from_days(y);
            let _ = int::civil_from_local_ms(y);
        });
        for &m in I {
            run(format!("days_in_month {y} {m}"), &mut || {
                let _ = int::days_in_month(y, m);
                let _ = int::validate_ordinal(y, m);
            });
            for &d in I {
                run(format!("validate {y} {m} {d}"), &mut || {
                    let _ = int::validate_gregorian(y, m, d);
                    let _ = int::validate_time(y, m, d, y);
                    let _ = int::local_ms_from_raw([y, m, d, y, m, d, y]);
                    let _ = int::local_ms_from_raw([d, y, m, m, y, d, m]);
                });
                for &a in &[0u8, 1, 4, 7, 8, 255] {
                    for &b in &[0u8, 1, 7, 8, 255] {
                        run(format!("week ({y},{m},{d}) {a} {b}"), &mut || {
                            let _ = int::week_to_year_ordinal((y, m, d), a, b);
                            let _ = int::validate_week((y, m, d), a, b);
                        });
                    }
                }
            }
        }
        for &m in B {
            for &d in B {
                run(format!("days_from_civil {y} {m} {d}"), &mut || {
                    let _ = int::days_from_civil(y, m, d);
                    let _ = int::day_of_week(y, m, d);
                    let _ = int::ordinal(y, m, d);
                    let _ = int::weeks_in_week_year(y, m, d);
                    for &a in &[0u8, 1, 7, 255] {
                        for &b in &[0u8, 1, 7, 255] {
                            let _ = int::gregorian_to_week(y, m, d, a, b);
                        }
                    }
                });
            }
        }
        for o in [0u16, 1, 59, 60, 365, 366, 367, u16::MAX] {
            run(format!("month_day_from_ordinal {y} {o}"), &mut || {
                let _ = int::month_day_from_ordinal(y, o);
            });
        }
    }
    for v in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::MIN_POSITIVE, 4.9e-324, f64::MAX, 1e21, 1e-7, 123456789012345680000.0] {
        run(format!("js_number_to_string {v}"), &mut || {
            let _ = int::js_number_to_string(v);
        });
    }
    let s = Instant::now();
    let n = int::tokenize(&"y'".repeat(2_000_000)).len();
    eprintln!("tokenize(4 MB) -> {n} tokens in {:?} (no cap on the hidden wrapper)", s.elapsed());
    eprintln!("internal: {panics} panics; first: {first}");
    assert_eq!(panics, 0);
}

#[test]
fn misc_entry_points() {
    let _g = Settings::scoped(SettingsOverride::new().zone("UTC").unwrap().now(1_700_000_000_000));
    for t in [
        UNIX_EPOCH.checked_add(StdDuration::from_secs(u64::MAX / 4)),
        UNIX_EPOCH.checked_sub(StdDuration::from_secs(u64::MAX / 4)),
        UNIX_EPOCH.checked_add(StdDuration::new(8_640_000_000_000, 999_999)),
        UNIX_EPOCH.checked_add(StdDuration::new(8_640_000_000_000, 1_000_000)),
        UNIX_EPOCH.checked_sub(StdDuration::new(8_640_000_000_000, 1)),
        UNIX_EPOCH.checked_sub(StdDuration::new(0, 1)),
        UNIX_EPOCH.checked_sub(StdDuration::new(0, 999_999)),
        UNIX_EPOCH.checked_sub(StdDuration::new(0, 1_000_001)),
    ] {
        match t {
            Some(t) => eprintln!("from_system_time({:?}) -> {:?}", t.duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as i128).unwrap_or_else(|e| -(e.duration().as_nanos() as i128)), DateTime::from_system_time(t).map(|d| d.to_millis()).map_err(|e| e.to_string())),
            None => eprintln!("(not representable)"),
        }
    }
    let _ = SystemTime::now();
    for s in [-0.0005, -0.0004, 0.0005, 1.9999, 1e-320, 8.64e12, 8.640000000000001e12, -8.64e12, 1.7e308, f64::NAN] {
        eprintln!("from_seconds({s}) -> {:?}", DateTime::from_seconds(s).map(|d| d.to_millis()).map_err(|e| e.to_string()));
    }
    for s in [
        "P", "PT", "-P", "P1Y", "P-1Y", "-P-1Y", "P1.5Y", "P1,5Y", "P1Y2M3W4DT5H6M7.008S", "PT1.-5S", "PT-0.5S", "PT0.0009S", "PT1.9999S", "P99999999999999999999Y", "P999999999999999999999Y",
        "P1e5Y", "PT1H1H", "P1M1Y", "P1Y ", " P1Y", "p1y", "P1YT", "PT1S1M", "P+1Y", "PT.5S", "PT5.S", "P0.00000000000000000001Y", "P1W1D", "PT36H", "P1DT-1H", "P1Y\0",
    ] {
        eprintln!("Duration::from_iso({s:?}) -> {:?}", xtime::Duration::from_iso(s).map(|d| d.to_iso()).map_err(|e| e.kind()));
    }
    for s in ["11:22:33.444", "T11:22", "1122", "112233", "99:99:99", "11:22:33.4445", "11", "1", "11:2", "24:00", "T", "11:22:33,5", "-11:22"] {
        eprintln!("Duration::from_iso_time({s:?}) -> {:?}", xtime::Duration::from_iso_time(s).map(|d| d.to_iso()).map_err(|e| e.kind()));
    }
    for s in [
        "2016-05-25/2016-05-26", "2016-05-26/2016-05-25", "2016-05-25/26", "2016-05-25T09:00/10:00", "2016-05-25/P1D", "P1D/2016-05-25", "P1D/P1D", "2016-05-25/", "/2016-05-25", "2016-05-25",
        "2016-05-25/2016-05-26/2016-05-27", "2016-05-25T09:00[Europe/Paris]/2016-05-26T09:00[America/New_York]", "2016-05-25T09:00[a/b]/2016-05-26", "2016-05-25/P99999999999Y", "-271821-04-20/+275760-09-13",
        "2016-05-25/PT0S", "2016-05-25/P-1D", "2016-05-25T09:00+01:00/10:00", "2016-05-25T23:00/01:00", "2016-W21-3/5", "2016-05-25T24:00/2016-05-25T24:00",
    ] {
        eprintln!("Interval::from_iso({s:?}) -> {:?}", Interval::from_iso(s).map(|i| i.to_iso()).map_err(|e| e.to_string().chars().take(90).collect::<String>()));
    }
    let long = "e\n\u{1b}[31m\"".repeat(10_000);
    let errs = [
        long.parse::<Unit>().err().map(|e| e.to_string()),
        DurationObject::from_pairs(&[(long.as_str(), 1.0)]).err().map(|e| e.to_string()),
        DateObject::from_pairs(&[(long.as_str(), 1.0)]).err().map(|e| e.to_string()),
        long.parse::<NumberingSystem>().err().map(|e| e.to_string()),
        long.parse::<TimeZone>().err().map(|e| e.to_string()),
        TimeZone::parse(&long[..1000]).err().map(|e| e.to_string()),
        DateTime::from_iso(&long[..1000]).err().map(|e| e.to_string()),
        DateTime::from_format(&long[..1000], &long[..1000]).err().map(|e| e.to_string()),
        DateTime::from_format("x", &long[..1000]).err().map(|e| format!("{e:?}")),
        xtime::Duration::from_iso(&long[..1000]).err().map(|e| e.to_string()),
        Interval::from_iso(&long[..1000]).err().map(|e| e.to_string()),
        IanaZone::from_posix_tz(&long[..200]).err().map(|e| e.to_string()),
        IanaZone::from_tzif_bytes(&long[..200], b"").err().map(|e| e.to_string()),
        None,
        DateTime::now().reconfigure(&LocaleOptions::new().locale("en-u-ca-\u{1b}xx")).err().map(|e| e.to_string()),
        DateTime::now().reconfigure(&LocaleOptions::new().locale("en-u-ca-islamic")).err().map(|e| e.to_string()),
        Locale::register({ let mut d = Locale::resolve("en").data().clone(); d.tag = long.clone().into(); d }).err().map(|e| e.to_string()),
    ];
    for (i, e) in errs.iter().enumerate() {
        match e {
            Some(e) => eprintln!("err[{i}] len={} ctrl={} : {}", e.len(), e.chars().any(|c| c.is_control()), e.chars().take(150).collect::<String>()),
            None => eprintln!("err[{i}] none"),
        }
    }
    let explain = DateTime::from_format_explain(&long[..1000], "yyyy", &DateTimeOptions::new());
    let dbg = format!("{explain:?}");
    eprintln!("explain debug len={} ctrl={}", dbg.len(), dbg.chars().any(|c| c.is_control()));
}
