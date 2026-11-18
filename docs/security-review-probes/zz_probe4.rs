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

/// types: (utoff, isdst, abbr)
fn tzif(times: &[(i64, u8)], types: &[(i32, u8, &str)], footer: &str) -> Vec<u8> {
    let mut out = header(b'2', [0, 0, 0, 0, 1, 1]);
    out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0]);
    let mut abbrevs: Vec<u8> = Vec::new();
    let mut starts = Vec::new();
    for (_, _, name) in types {
        starts.push(abbrevs.len() as u8);
        abbrevs.extend_from_slice(name.as_bytes());
        abbrevs.push(0);
    }
    out.extend_from_slice(&header(
        b'2',
        [
            0,
            0,
            0,
            times.len() as u32,
            types.len() as u32,
            abbrevs.len() as u32,
        ],
    ));
    for (t, _) in times {
        out.extend_from_slice(&t.to_be_bytes());
    }
    for (_, i) in times {
        out.push(*i);
    }
    for ((utoff, isdst, _), start) in types.iter().zip(&starts) {
        out.extend_from_slice(&utoff.to_be_bytes());
        out.push(*isdst);
        out.push(*start);
    }
    out.extend_from_slice(&abbrevs);
    out.push(b'\n');
    out.extend_from_slice(footer.as_bytes());
    out.push(b'\n');
    out
}

/// For every probed instant: the zone's own offset, mapped to local time and back, must give
/// the instant again (as Unique, or as one side of Ambiguous).
fn roundtrip_failures(zone: &IanaZone, from_s: i64, to_s: i64, step: i64) -> (u64, u64, Option<String>) {
    let mut bad = 0u64;
    let mut n = 0u64;
    let mut first = None;
    let mut t = from_s;
    while t < to_s {
        let ts = t * 1000;
        let off = zone.offset_seconds(ts);
        let local = ts + i64::from(off) * 1000;
        let ok = match zone.resolve_local(local) {
            LocalResolution::Unique { ts: r, offset } => r == ts && offset == off,
            LocalResolution::Ambiguous { earlier, later } => {
                (earlier.0 == ts && earlier.1 == off) || (later.0 == ts && later.1 == off)
            }
            LocalResolution::Gap { .. } => false,
        };
        n += 1;
        if !ok {
            bad += 1;
            if first.is_none() {
                first = Some(format!(
                    "ts={ts} off={off} local={local} -> {:?}",
                    zone.resolve_local(local)
                ));
            }
        }
        t += step;
    }
    (bad, n, first)
}

#[test]
fn dense_transitions() {
    // 4096 transitions one second apart, alternating between the extreme offsets.
    let types = [(93_599, 0, "AAA"), (-89_999, 1, "BBB"), (0, 0, "CCC")];
    let base = 1_700_000_000i64;
    let times: Vec<(i64, u8)> = (0..4096).map(|i| (base + i, (i % 2) as u8)).collect();
    let bytes = tzif(&times, &types, "");
    let zone = IanaZone::from_tzif_bytes("Evil/Dense", &bytes).expect("valid per parser");
    let (bad, n, first) = roundtrip_failures(&zone, base - 200_000, base + 200_000, 1);
    eprintln!("dense: {bad}/{n} instants do not round-trip; first: {first:?}");

    // DateTime-level consequences
    let tz = zone.to_zone().unwrap();
    let dt = DateTime::from_millis((base + 1000) * 1000).unwrap().set_zone(&tz).unwrap();
    eprintln!("dt = {} offset={}", dt.to_iso(), dt.offset_seconds());
    let again = dt.set(DateObject::new().millisecond(0)).unwrap();
    eprintln!("dt.set(ms=0) = {} ts delta {}", again.to_iso(), again.to_millis() - dt.to_millis());
    let obj = dt.to_object();
    let rebuilt = DateTime::from_object_with(obj, &DateTimeOptions::new().zone(&tz)).unwrap();
    eprintln!("from_object(to_object) ts delta {} was_hole={}", rebuilt.to_millis() - dt.to_millis(), rebuilt.was_hole());
    let s = Instant::now();
    for i in 0..2000 {
        let d = DateTime::from_millis((base + i) * 1000).unwrap().set_zone(&tz).unwrap();
        let _ = d.plus(DurationObject::new().days(1)).unwrap();
        let _ = d.start_of(Unit::Day).unwrap();
        let _ = d.end_of(Unit::Month).unwrap();
        let _ = d.get_possible_offsets();
    }
    eprintln!("2000 x (plus,start_of,end_of,possible) in dense zone: {:?}", s.elapsed());
    let a = DateTime::from_millis((base - 86_400 * 400) * 1000).unwrap().set_zone(&tz).unwrap();
    let b = DateTime::from_millis((base + 86_400 * 400) * 1000).unwrap().set_zone(&tz).unwrap();
    let s = Instant::now();
    let d = b.diff(&a, UnitSet::default().with(Unit::Year).with(Unit::Month).with(Unit::Day).with(Unit::Hour)).unwrap();
    eprintln!("diff across dense: {} in {:?}", d.to_iso(), s.elapsed());
    let iv = Interval::from_date_times(&a, &b).unwrap();
    let s = Instant::now();
    eprintln!("count days {:?} in {:?}", iv.count(Unit::Day), s.elapsed());
}

#[test]
fn posix_rules() {
    for tz in [
        "EST5EDT,M3.2.0,M11.1.0",
        "AAA-24:59:59BBB24:59:59,J1/-167:59:59,J365/167:59:59",
        "AAA24:59:59BBB-24:59:59,J365/167:59:59,J1/-167:59:59",
        "AAA0BBB,M1.1.0,M1.1.0",
        "AAA0BBB,J1/0,J1/0",
        "AAA0BBB,J1/0,J1/1",
        "AAA0BBB,0/0,365/167",
        "AAA0BBB,365/167,0/-167",
        "AAA0BBB-24,M12.5.0/167,M1.1.0/-167",
        "AAA-24BBB24,M2.5.0/24,M3.1.0/-24",
        "AAA0BBB0,J60,J59",
        "AAA0BBB,0/0,J365/25",
        "<+00>0<-25>24:59:59,0/0,J365/25",
        "AAA5BBB,M3.2.0/-167:59:59,M3.2.0/167:59:59",
        "AAA5BBB,M10.5.0/167:59:59,M10.5.0/-167:59:59",
    ] {
        let zone = match IanaZone::from_posix_tz(tz) {
            Ok(z) => z,
            Err(e) => {
                eprintln!("{tz:55} rejected: {e}");
                continue;
            }
        };
        // 2019-01-01 .. 2023-01-01 at 15 minute steps
        let s = Instant::now();
        let (bad, n, first) = roundtrip_failures(&zone, 1_546_300_800, 1_672_531_200, 900);
        // consistency of offset_at over a transition count
        let mut changes = 0;
        let mut prev = zone.offset_seconds(1_546_300_800_000);
        let mut t = 1_546_300_800i64;
        while t < 1_672_531_200 {
            let o = zone.offset_seconds(t * 1000);
            if o != prev {
                changes += 1;
                prev = o;
            }
            t += 900;
        }
        eprintln!("{tz:55} bad={bad}/{n} changes(4y)={changes} {:?} first={first:?}", s.elapsed());
    }
    // extreme instants
    for tz in ["AAA-24:59:59BBB24:59:59,J1/-167:59:59,J365/167:59:59", "EST5EDT,M3.2.0,M11.1.0"] {
        let zone = IanaZone::from_posix_tz(tz).unwrap();
        for ts in [i64::MIN, i64::MAX, 8_640_000_000_000_000, -8_640_000_000_000_000] {
            let o = zone.offset_seconds(ts);
            let r = zone.resolve_local(ts);
            eprintln!("{tz} ts={ts} off={o} {r:?}");
        }
    }
}

#[test]
fn table_then_footer_edges() {
    // transitions at the i64 extremes; a footer that contradicts the last type
    let types = [(3600, 0, "AAA"), (-3600, 1, "BBB")];
    let bytes = tzif(&[(i64::MIN, 1), (-1, 0), (0, 1), (i64::MAX, 0)], &types, "CCC-25:00");
    match IanaZone::from_tzif_bytes("Evil/Edges", &bytes) {
        Ok(zone) => {
            for ts in [i64::MIN, -1001, -1000, -1, 0, 999, 1000, i64::MAX - 1, i64::MAX, 8_640_000_000_000_000] {
                eprintln!("edges ts={ts} off={} res={:?}", zone.offset_seconds(ts), zone.resolve_local(ts));
            }
            let tz = zone.to_zone().unwrap();
            let d = DateTime::from_millis(8_640_000_000_000_000).unwrap().set_zone(&tz);
            eprintln!("max in zone: {:?}", d.map(|d| d.to_iso()));
        }
        Err(e) => eprintln!("edges rejected: {e}"),
    }
    // footer "CCC-25:00" is 25h: beyond ±24:59:59?
    for f in ["CCC-25", "CCC-24:59:59", "CCC24:59:59", "CCC-24:60", "<->3", "<+-+>3", "AAA3BBB,M3.2.0/167:59:59,M11.1.0/-167:59:59"] {
        let r = IanaZone::from_posix_tz(f);
        eprintln!("posix {f:?} -> {:?}", r.map(|z| z.offset_seconds(0)).map_err(|e| e.to_string()));
    }
}
