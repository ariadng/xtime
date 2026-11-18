use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
use xtime::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() % xs.len() as u64) as usize]
    }
}

const F: &[f64] = &[
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    -0.5,
    1e-320,
    4.9e-324,
    0.1,
    1e15,
    -1e15,
    9.0e15,
    9.007199254740993e15,
    8.64e15,
    -8.64e15,
    1e16,
    1e17,
    1e19,
    -1e19,
    1.8e19,
    9.3e18,
    1e300,
    -1e300,
    f64::MAX,
    f64::MIN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    f64::MIN_POSITIVE,
    2147483648.0,
    -2147483649.0,
    4294967296.0,
    0.999999999999,
    1.0000000000001,
    123456.789,
    1e-7,
    275760.0,
    -271821.0,
    3.0,
    12.0,
    400000.0,
    400001.0,
];
const I: &[i64] = &[
    0,
    1,
    -1,
    2,
    12,
    13,
    28,
    29,
    30,
    31,
    32,
    59,
    60,
    99,
    100,
    365,
    366,
    999,
    1000,
    1970,
    2024,
    9999,
    10000,
    275760,
    275761,
    -271821,
    -271822,
    400000,
    400001,
    -400001,
    1_000_000_000,
    -1_000_000_000,
    1_000_000_001,
    i32::MAX as i64,
    i32::MIN as i64,
    i32::MAX as i64 + 1,
    8_640_000_000_000_000,
    -8_640_000_000_000_000,
    8_640_000_000_000_001,
    i64::MAX,
    i64::MIN,
    i64::MAX - 1,
    i64::MIN + 1,
    i64::MAX / 12,
    i64::MAX / 7,
    i64::MIN / 7,
    i64::MAX / 3,
];
const UNITS: &[Unit] = &[
    Unit::Year,
    Unit::Quarter,
    Unit::Month,
    Unit::Week,
    Unit::Day,
    Unit::Hour,
    Unit::Minute,
    Unit::Second,
    Unit::Millisecond,
];
const TS: &[i64] = &[
    0,
    1,
    -1,
    8_640_000_000_000_000,
    -8_640_000_000_000_000,
    8_639_999_999_999_999,
    -8_639_999_999_999_999,
    8_639_999_640_000_000,
    -8_639_999_640_000_000,
    1_700_000_000_000,
    -62_167_219_200_000,
    -62_167_219_200_001,
    1_457_852_400_000,
    1_478_412_000_000,
    951_782_400_000,
    253_402_300_799_999,
    253_402_300_800_000,
    -62_198_755_200_000,
];
const ZONES: &[&str] = &[
    "UTC",
    "America/New_York",
    "Australia/Lord_Howe",
    "Pacific/Apia",
    "Europe/Dublin",
    "UTC+99:59",
    "UTC-99:59",
    "Asia/Kathmandu",
    "Africa/Casablanca",
    "America/St_Johns",
    "Antarctica/Troll",
    "Pacific/Kiritimati",
];

fn dur(r: &mut Rng) -> DurationObject {
    let mut o = DurationObject::new();
    let n = r.next() % 4 + 1;
    for _ in 0..n {
        let v = r.pick(F);
        o = match r.next() % 9 {
            0 => o.years(v),
            1 => o.quarters(v),
            2 => o.months(v),
            3 => o.weeks(v),
            4 => o.days(v),
            5 => o.hours(v),
            6 => o.minutes(v),
            7 => o.seconds(v),
            _ => o.milliseconds(v),
        };
    }
    o
}

fn dobj(r: &mut Rng) -> DateObject {
    let mut o = DateObject::new();
    let n = r.next() % 5 + 1;
    for _ in 0..n {
        let v = r.pick(I);
        o = match r.next() % 14 {
            0 => o.year(v),
            1 => o.month(v),
            2 => o.day(v),
            3 => o.hour(v),
            4 => o.minute(v),
            5 => o.second(v),
            6 => o.millisecond(v),
            7 => o.ordinal(v),
            8 => o.week_year(v),
            9 => o.week_number(v),
            10 => o.weekday(v),
            11 => o.local_week_year(v),
            12 => o.local_week_number(v),
            _ => o.local_weekday(v),
        };
    }
    o
}

fn dt(r: &mut Rng) -> DateTime {
    let ts = r.pick(TS);
    let z = r.pick(ZONES);
    DateTime::from_millis(ts)
        .unwrap()
        .set_zone(z)
        .unwrap_or_else(|_| DateTime::from_millis(ts).unwrap())
}

fn check(d: &DateTime) {
    let ts = d.to_millis();
    assert!((-8_640_000_000_000_000..=8_640_000_000_000_000).contains(&ts));
    let _ = d.to_iso();
    let _ = d.to_rfc2822();
    let _ = d.to_http();
    let _ = d.to_sql();
    let _ = d.to_format("yyyy-MM-dd'T'HH:mm:ss.SSS ZZZZZ kkkk WW c o q G GG a EEEE MMMM ffff FFFF");
    let _ = d.to_locale_string(FormatOptions::default());
    let _ = d.week_year();
    let _ = d.week_number();
    let _ = d.local_week_number();
    let _ = d.local_week_year();
    let _ = d.weeks_in_week_year();
    let _ = d.weeks_in_local_week_year();
    let _ = d.is_in_dst();
    let _ = d.get_possible_offsets();
    let _ = d.to_object();
    let _ = d.to_relative();
    let _ = d.to_relative_calendar();
    let _ = d.to_system_time();
    let _ = d.to_seconds();
    let _ = format!("{d:?} {d}");
}

#[test]
fn extremes() {
    let mut r = Rng(0x9E3779B97F4A7C15);
    let mut panics = std::collections::BTreeMap::<String, String>::new();
    let start = Instant::now();
    let mut slow = Vec::new();
    for iter in 0..400_000u64 {
        let which = r.next() % 16;
        let a = dt(&mut r);
        let b = dt(&mut r);
        let o = dur(&mut r);
        let fo = dobj(&mut r);
        let u = r.pick(UNITS);
        let u2 = r.pick(UNITS);
        let desc = format!("op={which} a={} b={} dur={o:?} obj={fo:?} u={u:?} u2={u2:?}", a.to_millis(), b.to_millis());
        let s = Instant::now();
        let res = catch_unwind(AssertUnwindSafe(|| {
            match which {
                0 => {
                    if let Ok(x) = a.plus(o) {
                        check(&x)
                    }
                    if let Ok(x) = a.minus(o) {
                        check(&x)
                    }
                }
                1 => {
                    if let Ok(x) = DateTime::from_object(fo) {
                        check(&x)
                    }
                    if let Ok(x) = a.set(fo) {
                        check(&x)
                    }
                    if let Ok(x) = a.set_checked(fo) {
                        check(&x)
                    }
                    let _ = DateTime::local_with(fo, &DateTimeOptions::new());
                    let _ = DateTime::utc_with(fo, &LocaleOptions::new());
                }
                2 => {
                    for x in [a.start_of(u), a.end_of(u)].into_iter().flatten() {
                        check(&x)
                    }
                    let lw = StartOfOptions { use_locale_weeks: true, ..Default::default() };
                    for x in [a.start_of_with(u, lw), a.end_of_with(u, lw)].into_iter().flatten() {
                        check(&x)
                    }
                }
                3 => {
                    let us: UnitSet = UnitSet::default().with(u).with(u2);
                    if let Ok(d) = a.diff(&b, us) {
                        let _ = d.to_iso();
                        let _ = d.to_human();
                        let _ = d.to_format("y M w d h m s S");
                        let _ = d.shift_to_all().normalize().rescale();
                    }
                    let _ = a.diff(&b, u);
                    let _ = a.has_same(&b, u);
                    let _ = a.diff_now(u);
                }
                4 => {
                    if let Ok(d) = Duration::from_object(o) {
                        let _ = d.to_iso();
                        let _ = d.to_iso_time();
                        let _ = d.to_human();
                        let _ = d.to_human_with(&HumanOptions::new().show_zeros(false).maximum_fraction_digits(255));
                        let _ = d.to_format("y M w d h m s S yyyyyyyyyyyy 'x' SSSSSSSSSSSSSSSSSSSSSSSS");
                        let _ = d.to_millis();
                        let _ = d.as_unit(u);
                        let x = d.shift_to(UnitSet::default().with(u).with(u2));
                        let _ = x.to_iso();
                        let _ = d.shift_to_all().to_iso();
                        let _ = d.normalize().to_iso();
                        let _ = d.rescale().to_human();
                        let _ = d.remove_zeros();
                        let _ = d.negate();
                        let _ = d.plus(&d);
                        let _ = d.minus(&d);
                        let _ = d.to_json();
                        let _ = format!("{d:?} {d}");
                        let _ = d.reconfigure(&DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm)).shift_to_all().rescale().to_iso();
                        if let Ok(iv) = Interval::after(&a, &d) {
                            let _ = iv.to_iso();
                            let _ = iv.count(u);
                            let _ = iv.length(u);
                            let _ = iv.to_duration(u);
                            let _ = iv.has_same(u);
                        }
                        let _ = Interval::before(&a, &d);
                    }
                }
                5 => {
                    let (lo, hi) = if a <= b { (&a, &b) } else { (&b, &a) };
                    if let Ok(iv) = Interval::from_date_times(lo, hi) {
                        let _ = iv.count(u);
                        let _ = iv.count_with(u, StartOfOptions { use_locale_weeks: true, ..Default::default() });
                        let _ = iv.length(u);
                        let _ = iv.to_duration(UnitSet::default().with(u).with(u2));
                        let _ = iv.to_iso();
                        let _ = iv.to_iso_date();
                        let _ = iv.to_iso_time();
                        let _ = iv.to_format("yyyy LLL dd");
                        let _ = iv.to_locale_string(FormatOptions::default());
                        let _ = iv.last_date_time();
                        let _ = iv.has_same(u);
                        if let Ok(sp) = iv.split_by(o) {
                            let n = sp.take(50).count();
                            let _ = n;
                        }
                        if let Ok(sp) = iv.divide_equally((r.next() % 5) as u32 * 1_000_000_007) {
                            let _ = sp.take(50).count();
                        }
                        let _ = Interval::merge(&[iv.clone(), iv.clone()]);
                        let _ = Interval::xor(&[iv.clone(), iv.clone()]);
                        let _ = iv.difference(&[iv.clone()]);
                        let _ = format!("{iv:?} {iv}");
                    }
                }
                6 => {
                    let _ = DateTime::from_seconds(r.pick(F));
                    let _ = DateTime::from_millis(r.pick(I));
                    let _ = FixedOffsetZone::instance(r.pick(I) as i32);
                    let _ = a.to_utc_offset(r.pick(I) as i32);
                    let _ = a.to_utc_keep_local(r.pick(I) as i32);
                    let _ = TimeZone::fixed(r.pick(I) as i32);
                    Settings::set_two_digit_cutoff_year(r.pick(I) as i32);
                }
                7 => {
                    let ro = RelativeOptions::new().base(&b).unit(u).padding(r.pick(I));
                    let _ = a.to_relative_with(&ro);
                    let _ = a.to_relative_calendar_with(&ro);
                    let ro = RelativeOptions::new().base(&b).round(false).style(RelativeStyle::Narrow);
                    let _ = a.to_relative_with(&ro);
                }
                8 => {
                    let d = Duration::from_object(o);
                    if let Ok(d) = d {
                        for acc in [ConversionAccuracy::Casual, ConversionAccuracy::Longterm] {
                            let d = d.reconfigure(&DurationOptions::new().conversion_accuracy(acc));
                            let s = d.shift_to(u);
                            let _ = s.get(u);
                            let _ = d.as_unit(u);
                        }
                    }
                }
                9 => {
                    let _ = a.set_zone_keep_local(r.pick(ZONES)).map(|x| check(&x));
                    let _ = a.until(&b);
                    let _ = DateTime::min(&[a.clone(), b.clone()]);
                }
                _ => {
                    let x = DurationObject::from_pairs(&[("years", r.pick(F)), ("month", r.pick(F))]);
                    if let Ok(x) = x {
                        let _ = a.plus(x).map(|x| check(&x));
                    }
                }
            }
        }));
        let el = s.elapsed();
        if el.as_millis() > 50 {
            slow.push((el, desc.clone()));
        }
        if let Err(e) = res {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            panics.entry(msg).or_insert(format!("iter {iter}: {desc}"));
        }
    }
    eprintln!("elapsed {:?}", start.elapsed());
    for (m, d) in &panics {
        eprintln!("PANIC {m}\n   first at {d}");
    }
    slow.sort();
    for (e, d) in slow.iter().rev().take(10) {
        eprintln!("SLOW {e:?} {d}");
    }
    assert!(panics.is_empty());
}
