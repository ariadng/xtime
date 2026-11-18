use std::time::Instant;
use xtime::*;

fn t<R>(label: &str, f: impl FnOnce() -> R) -> R {
    let s = Instant::now();
    let r = f();
    eprintln!("{label}: {:?}", s.elapsed());
    r
}

#[test]
fn from_format_dos() {
    let toks = [
        "y", "M", "d", "H", "m", "s", "S", "u", "o", "W", "q", "h", "E", "c", "L",
    ];
    let mut fmt = String::new();
    let mut i = 0;
    while fmt.len() + 2 < 600 {
        fmt.push_str(toks[i % toks.len()]);
        i += 1;
    }
    let text = "1".repeat(2048);
    let _ = t("mixed digits no match", || {
        DateTime::from_format(&text, &fmt).is_ok()
    });
    let text = "1".repeat(900) + "x";
    let _ = t("mixed digits fail at end", || {
        DateTime::from_format(&text, &fmt).is_ok()
    });
    let fmt = "z'/'".repeat(128);
    let text = "a".repeat(2047) + "!";
    let _ = t("z tokens", || DateTime::from_format(&text, &fmt).is_ok());
    let fmt = "z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z z";
    let text = "a/".repeat(1023) + "!";
    let _ = t("z spaced", || DateTime::from_format(&text, fmt).is_ok());
    let fmt = "MMMM".to_string() + &"'x'MMMM".repeat(100);
    let text = "September".repeat(200);
    let _ = t("names", || DateTime::from_format(&text, &fmt).is_ok());
    for m in [
        "D", "DD", "DDD", "DDDD", "t", "tt", "ttt", "tttt", "T", "TT", "TTT", "TTTT", "f", "ff",
        "fff", "ffff", "F", "FF", "FFF", "FFFF",
    ] {
        let fmt = format!("{m} ").repeat(1024 / (m.len() + 1));
        let text = "1 ".repeat(1024);
        let s = Instant::now();
        let r = DateTime::from_format(&text, &fmt);
        let e = s.elapsed();
        eprintln!("macro {m}: {:?} {:?}", e, r.as_ref().err().map(|e| e.kind()));
    }
}

#[test]
fn to_format_blowup() {
    let dt = DateTime::from_millis(0).unwrap();
    for m in [
        "FFFF", "ffff", "DDDD", "TTTT", "ZZZZZ", "EEEE", "MMMM", "z", "ZZZZ",
    ] {
        let fmt = format!("{m} ").repeat(1024 / (m.len() + 1));
        let s = Instant::now();
        let out = dt.to_format(&fmt);
        eprintln!(
            "to_format {m}: in {} out {} bytes {:?}",
            fmt.len(),
            out.len(),
            s.elapsed()
        );
    }
    let fmt = "F".repeat(5000);
    eprintln!("long fmt -> {}", dt.to_format(&fmt).len());
}

#[test]
fn from_format_dos2() {
    for (a, b) in [("u", "y"), ("u", "S"), ("y", "S"), ("u", "o")] {
        for n in [64usize, 128, 255] {
            let mut fmt = String::new();
            for i in 0..n {
                fmt.push_str(if i % 2 == 0 { a } else { b });
            }
            for tl in [600usize, 1200, 2047] {
                let text = "1".repeat(tl) + "x";
                let s = Instant::now();
                let r = DateTime::from_format(&text, &fmt);
                eprintln!("{a}{b} n={n} len={tl}: {:?} {:?}", s.elapsed(), r.err().map(|e| e.to_string()));
            }
        }
    }
    // names with trailing dots / mixed with digits
    let mut fmt = String::new();
    for i in 0..255 {
        fmt.push_str(["u", "MMM", "y", "a"][i % 4]);
    }
    let text = "1".repeat(2047) + "x";
    let s = Instant::now();
    let r = DateTime::from_format(&text, &fmt);
    eprintln!("names+digits: {:?} {:?}", s.elapsed(), r.err().map(|e| e.to_string()));
}
