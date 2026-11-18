use std::time::Instant;
use xtime::*;

#[test]
fn list_pattern_blowup() {
    for k in [1usize, 2, 3, 4, 5, 6, 7] {
        let tag = format!("yl-Q{}", (b'A' + k as u8) as char);
        let mut data = Locale::resolve("en-US").data().clone();
        data.tag = tag.clone().into();
        let pat = format!("{{0}} {}", "{1}".repeat(k));
        for l in data.lists.iter_mut() {
            l.start = pat.clone().into();
            l.middle = pat.clone().into();
            l.end = pat.clone().into();
        }
        Locale::register(data).unwrap();
        let d = xtime::Duration::from_object_with(
            DurationObject::new()
                .years(1)
                .quarters(1)
                .months(1)
                .weeks(1)
                .days(1)
                .hours(1)
                .minutes(1)
                .seconds(1)
                .milliseconds(1),
            &DurationOptions::new().locale(&tag),
        )
        .unwrap();
        let s = Instant::now();
        let out = d.to_human();
        eprintln!(
            "list pattern {pat:?} ({} bytes): to_human() output {} bytes in {:?}",
            pat.len(),
            out.len(),
            s.elapsed()
        );
    }
}
