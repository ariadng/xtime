// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The calendar layer against the research report's value lists (R§3.1,
//! R§3.10, R§3.12) and at the extremes of the supported range.

#[macro_use]
mod common;

use common::{Rng, assert_invalid, iters};
use xtime::__internal as m;

const MAX_TS: i64 = 8_640_000_000_000_000;
const MAX_LOCAL_MS: i64 = MAX_TS + 100 * 3_600_000;
const MS_PER_DAY: i64 = 86_400_000;
const MIN_YEAR: i64 = -271_821;
const MAX_YEAR: i64 = 275_760;

#[test]
fn leap_years_and_lengths() {
    // R§3.1
    assert!(
        m::is_leap_year(2016) && m::is_leap_year(2000) && m::is_leap_year(0) && m::is_leap_year(-4)
    );
    assert!(
        !m::is_leap_year(1900)
            && !m::is_leap_year(2017)
            && !m::is_leap_year(2100)
            && !m::is_leap_year(-1)
    );
    assert_eq!(m::days_in_year(2016), 366);
    assert_eq!(m::days_in_year(1900), 365);
    assert_eq!(m::days_in_month(2016, 2), Some(29));
    assert_eq!(m::days_in_month(2017, 2), Some(28));
    assert_eq!(m::days_in_month(2017, 13), Some(31)); // January 2018
    assert_eq!(m::days_in_month(2017, 14), Some(28)); // February 2018
    assert_eq!(m::days_in_month(2017, 0), Some(31)); // December 2016
    assert_eq!(m::days_in_month(2016, -9), Some(31)); // March 2015
    assert_eq!(m::days_in_month(2015, 14), Some(29)); // February 2016
}

#[test]
fn date_utc_rollover() {
    // R§3.1: month 13 is next year, day 0 is the last day of the previous
    // month, minute 75 is +1 h 15 min.
    let ms = |f: [i64; 7]| m::local_ms_from_raw(f).unwrap();
    assert_eq!(ms([1970, 1, 1, 0, 0, 0, 0]), 0);
    assert_eq!(ms([2016, 13, 1, 0, 0, 0, 0]), ms([2017, 1, 1, 0, 0, 0, 0]));
    assert_eq!(ms([2017, 3, 0, 0, 0, 0, 0]), ms([2017, 2, 28, 0, 0, 0, 0]));
    assert_eq!(ms([2016, 3, 0, 0, 0, 0, 0]), ms([2016, 2, 29, 0, 0, 0, 0]));
    assert_eq!(ms([2017, 1, 1, 0, 75, 0, 0]), ms([2017, 1, 1, 1, 15, 0, 0]));
    assert_eq!(ms([2017, 1, 1, 25, 0, 0, 0]), ms([2017, 1, 2, 1, 0, 0, 0]));
    assert_eq!(
        ms([2017, 1, 1, 0, 0, 0, -1]),
        ms([2016, 12, 31, 23, 59, 59, 999])
    );
    // set({month: 2, day: 31}) is March 3 (quirk 1).
    assert_eq!(ms([2017, 2, 31, 0, 0, 0, 0]), ms([2017, 3, 3, 0, 0, 0, 0]));
    // Ordinals through "January + ordinal" (R§3.1).
    assert_eq!(
        m::civil_from_local_ms(ms([2016, 1, 200, 0, 0, 0, 0]))[..3],
        [2016, 7, 18]
    );
    assert_eq!(
        m::civil_from_local_ms(ms([2000, 1, 366, 0, 0, 0, 0]))[..3],
        [2000, 12, 31]
    );
    assert_eq!(
        m::civil_from_local_ms(ms([2005, 1, 234, 0, 0, 0, 0]))[..3],
        [2005, 8, 22]
    );
    // Years 0..=99 are themselves, not 1900..=1999.
    assert_eq!(m::civil_from_local_ms(ms([0, 1, 1, 0, 0, 0, 0]))[0], 0);
    assert_eq!(m::civil_from_local_ms(ms([99, 12, 31, 0, 0, 0, 0]))[0], 99);
    // 2017-05-15T09:10:23Z
    assert_eq!(ms([2017, 5, 15, 9, 10, 23, 0]), 1_494_839_423_000);
    assert_eq!(
        m::civil_from_local_ms(1_494_839_423_000),
        [2017, 5, 15, 9, 10, 23, 0]
    );
}

#[test]
fn ordinals() {
    // R§3.1
    assert_eq!(m::month_day_from_ordinal(2016, 200), (7, 18));
    assert_eq!(m::month_day_from_ordinal(2000, 366), (12, 31));
    assert_eq!(m::month_day_from_ordinal(2005, 234), (8, 22));
    assert_eq!(m::ordinal(2016, 7, 18), 200);
    assert_eq!(m::ordinal(2000, 12, 31), 366);
    assert_eq!(m::ordinal(2005, 8, 22), 234);
    assert_eq!(m::ordinal(2017, 3, 1), 60);
    assert_eq!(m::ordinal(2016, 3, 1), 61);
}

#[test]
fn weekdays() {
    assert_eq!(m::day_of_week(2017, 5, 25), 4); // R§7.1 row 7: a Thursday
    assert_eq!(m::day_of_week(1983, 10, 14), 5); // Friday (R§5.13)
    assert_eq!(m::day_of_week(2014, 8, 6), 3); // Wednesday (R§5.2)
    assert_eq!(m::day_of_week(2016, 11, 14), 1); // Monday (R§5.13)
    assert_eq!(m::day_of_week(2020, 7, 15), 3); // the pinned "now"
    assert_eq!(m::day_of_week(1970, 1, 1), 4);
    assert_eq!(m::day_of_week(0, 1, 1), 6);
    assert_eq!(m::day_of_week(-1, 12, 31), 5);
}

#[test]
fn iso_week_dates() {
    // R§3.10, verified list.
    type Date = (i64, u8, u8);
    type Week = (i64, i64, i64);
    let cases: &[(Date, Week)] = &[
        ((2005, 1, 1), (2004, 53, 6)),
        ((2005, 1, 2), (2004, 53, 7)),
        ((2007, 1, 1), (2007, 1, 1)),
        ((2007, 12, 31), (2008, 1, 1)),
        ((2008, 12, 29), (2009, 1, 1)),
        ((2009, 12, 31), (2009, 53, 4)),
        ((2010, 1, 3), (2009, 53, 7)),
        ((2010, 1, 4), (2010, 1, 1)),
        ((2014, 12, 31), (2015, 1, 3)),
        ((2020, 12, 31), (2020, 53, 4)),
        ((2021, 1, 3), (2020, 53, 7)),
    ];
    for ((y, mo, d), week) in cases {
        assert_eq!(
            m::gregorian_to_week(*y, *mo, *d, 4, 1),
            *week,
            "{y}-{mo}-{d}"
        );
        let (yy, ord) = m::week_to_year_ordinal(*week, 4, 1).unwrap();
        assert_eq!(
            (yy, ord),
            (*y, i64::from(m::ordinal(*y, *mo, *d))),
            "{week:?}"
        );
    }
    for (year, weeks) in [(2004, 53), (2013, 52), (2009, 53), (2015, 53), (2020, 53)] {
        assert_eq!(m::weeks_in_week_year(year, 4, 1), weeks, "{year}");
    }
    // fromObject({weekYear: 2016, weekNumber: 2, weekday: 3}) is 2016-01-13.
    let (y, ord) = m::week_to_year_ordinal((2016, 2, 3), 4, 1).unwrap();
    assert_eq!(
        (y, m::month_day_from_ordinal(y, ord as u16)),
        (2016, (1, 13))
    );
    // {weekYear: 2009, weekNumber: 53, weekday: 7} is 2010-01-03.
    let (y, ord) = m::week_to_year_ordinal((2009, 53, 7), 4, 1).unwrap();
    assert_eq!(
        (y, m::month_day_from_ordinal(y, ord as u16)),
        (2010, (1, 3))
    );
}

#[test]
fn locale_week_dates() {
    // R§3.10: en-US weeks start on Sunday (ISO weekday 7), minimal days 1.
    assert_eq!(m::gregorian_to_week(2022, 1, 1, 1, 7), (2022, 1, 7));
    assert_eq!(m::gregorian_to_week(2022, 1, 1, 4, 1), (2021, 52, 6));
    assert_eq!(m::gregorian_to_week(2005, 1, 2, 1, 7), (2005, 2, 1));
    assert_eq!(m::gregorian_to_week(2007, 12, 30, 1, 7), (2008, 1, 1));
    // fromObject({localWeekYear: 2022, localWeekNumber: 1, localWeekday: 1}) is 2021-12-26.
    let (y, ord) = m::week_to_year_ordinal((2022, 1, 1), 1, 7).unwrap();
    assert_eq!(
        (y, m::month_day_from_ordinal(y, ord as u16)),
        (2021, (12, 26))
    );
    // weeksInLocalWeekYear for 2020: en-US 52, de-DE 53.
    assert_eq!(m::weeks_in_week_year(2020, 1, 7), 52);
    assert_eq!(m::weeks_in_week_year(2020, 4, 1), 53);
    // de-DE 2014-12-31 is 2015/1/3.
    assert_eq!(m::gregorian_to_week(2014, 12, 31, 4, 1), (2015, 1, 3));
}

#[test]
fn validity_rules() {
    // R§3.12 and R§7.1 rows 1, 2, 3, 4.
    assert_invalid(
        m::validate_gregorian(2020, 6, 400),
        "unit out of range",
        Some("you specified 400 (of type number) as a day, which is invalid"),
    );
    assert_invalid(
        m::validate_gregorian(2017, 2, 30),
        "unit out of range",
        Some("you specified 30 (of type number) as a day, which is invalid"),
    );
    assert_invalid(
        m::validate_gregorian(2017, 13, 1),
        "unit out of range",
        Some("you specified 13 (of type number) as a month, which is invalid"),
    );
    assert_invalid(
        m::validate_time(23, 59, 60, 0),
        "unit out of range",
        Some("you specified 60 (of type number) as a second, which is invalid"),
    );
    assert_invalid(
        m::validate_ordinal(2017, 366),
        "unit out of range",
        Some("you specified 366 (of type number) as a ordinal, which is invalid"),
    );
    assert_invalid(
        m::validate_week((2013, 53, 1), 4, 1),
        "unit out of range",
        Some("you specified 53 (of type number) as a week, which is invalid"),
    );
    assert_invalid(
        m::validate_week((2013, 1, 0), 4, 1),
        "unit out of range",
        Some("you specified 0 (of type number) as a weekday, which is invalid"),
    );
    assert!(m::validate_gregorian(2016, 2, 29).is_ok());
    assert!(m::validate_gregorian(1900, 2, 29).is_err());
    assert!(m::validate_ordinal(2016, 366).is_ok());
    assert!(m::validate_week((2009, 53, 7), 4, 1).is_ok());
    // Hour 24 only as 24:00:00.000 (R§7.1 row 8).
    assert!(m::validate_time(24, 0, 0, 0).is_ok());
    assert!(m::validate_time(24, 0, 0, 1).is_err());
    assert!(m::validate_time(24, 1, 0, 0).is_err());
    assert!(m::validate_time(23, 59, 59, 999).is_ok());
    assert!(m::validate_time(0, 0, 0, 1000).is_err());
    assert!(m::validate_time(0, 60, 0, 0).is_err());
}

#[test]
fn extremes_of_the_supported_range() {
    // R§3.12, R§7.1 row 13: ±8.64e15 ms are -271821-04-20 and +275760-09-13.
    assert_eq!(
        m::civil_from_local_ms(MAX_TS),
        [MAX_YEAR, 9, 13, 0, 0, 0, 0]
    );
    assert_eq!(
        m::civil_from_local_ms(-MAX_TS),
        [MIN_YEAR, 4, 20, 0, 0, 0, 0]
    );
    assert_eq!(
        m::local_ms_from_raw([MAX_YEAR, 9, 13, 0, 0, 0, 0]),
        Some(MAX_TS)
    );
    assert_eq!(
        m::local_ms_from_raw([MIN_YEAR, 4, 20, 0, 0, 0, 0]),
        Some(-MAX_TS)
    );
    assert_eq!(m::days_from_civil(MAX_YEAR, 9, 13), 100_000_000);
    assert_eq!(m::days_from_civil(MIN_YEAR, 4, 20), -100_000_000);
    assert_eq!(m::civil_from_days(100_000_000), (MAX_YEAR, 9, 13));
    assert_eq!(m::civil_from_days(-100_000_000), (MIN_YEAR, 4, 20));
    // One millisecond inside and outside the local range (±100 h around it).
    assert_eq!(
        m::civil_from_local_ms(MAX_TS - 1),
        [MAX_YEAR, 9, 12, 23, 59, 59, 999]
    );
    assert_eq!(
        m::civil_from_local_ms(-MAX_TS + 1),
        [MIN_YEAR, 4, 20, 0, 0, 0, 1]
    );
    // New York at the maximum instant (R§3.12): +275760-09-12T20:00.
    assert_eq!(
        m::civil_from_local_ms(MAX_TS - 4 * 3_600_000)[..4],
        [MAX_YEAR, 9, 12, 20]
    );
    assert_eq!(
        m::local_ms_from_raw([MAX_YEAR, 9, 17, 4, 0, 0, 0]),
        Some(MAX_LOCAL_MS)
    );
    assert_eq!(m::local_ms_from_raw([MAX_YEAR, 9, 17, 4, 0, 0, 1]), None);
    assert_eq!(
        m::local_ms_from_raw([MIN_YEAR, 4, 15, 20, 0, 0, 0]),
        Some(-MAX_LOCAL_MS)
    );
    assert_eq!(
        m::local_ms_from_raw([MIN_YEAR, 4, 15, 19, 59, 59, 999]),
        None
    );
    // Weeks and weekdays at the ends.
    assert_eq!(m::day_of_week(MAX_YEAR, 9, 13), 6);
    assert_eq!(m::day_of_week(MIN_YEAR, 4, 20), 2);
    let w = m::gregorian_to_week(MAX_YEAR, 9, 13, 4, 1);
    assert_eq!(
        m::week_to_year_ordinal(w, 4, 1),
        Some((MAX_YEAR, i64::from(m::ordinal(MAX_YEAR, 9, 13))))
    );
    let w = m::gregorian_to_week(MIN_YEAR, 4, 20, 4, 1);
    assert_eq!(
        m::week_to_year_ordinal(w, 4, 1),
        Some((MIN_YEAR, i64::from(m::ordinal(MIN_YEAR, 4, 20))))
    );
    assert!(m::validate_gregorian(MAX_YEAR, 9, 13).is_ok());
    assert!(m::validate_gregorian(MIN_YEAR, 4, 20).is_ok());
}

#[test]
fn hostile_numbers_never_overflow() {
    let extremes = [
        i64::MIN,
        i64::MIN + 1,
        -MAX_TS - 1,
        -1,
        0,
        1,
        MAX_TS + 1,
        i64::MAX - 1,
        i64::MAX,
    ];
    for &a in &extremes {
        let _ = m::is_leap_year(a);
        let _ = m::days_in_year(a);
        let _ = m::civil_from_days(a);
        let _ = m::civil_from_local_ms(a);
        let _ = m::days_from_civil(a, 255, 255);
        let _ = m::day_of_week(a, 0, 0);
        let _ = m::ordinal(a, 255, 255);
        let _ = m::month_day_from_ordinal(a, u16::MAX);
        let _ = m::weeks_in_week_year(a, 0, 255);
        let _ = m::gregorian_to_week(a, 255, 255, 255, 255);
        let _ = m::validate_ordinal(a, a);
        for &b in &extremes {
            let _ = m::days_in_month(a, b);
            let _ = m::validate_gregorian(a, b, a);
            let _ = m::validate_time(a, b, a, b);
            let _ = m::week_to_year_ordinal((a, b, a), 4, 1);
            let _ = m::validate_week((a, b, b), 1, 7);
            let _ = m::local_ms_from_raw([a, b, a, b, a, b, a]);
            let _ = m::local_ms_from_raw([b, a, a, a, a, a, a]);
        }
    }
    let mut rng = Rng::from_env();
    for i in 0..iters() {
        let f = [
            rng.any_i64(),
            rng.any_i64(),
            rng.any_i64(),
            rng.any_i64(),
            rng.any_i64(),
            rng.any_i64(),
            rng.any_i64(),
        ];
        if let Some(ms) = m::local_ms_from_raw(f) {
            assert!(
                ms.abs() <= MAX_LOCAL_MS,
                "seed {} iteration {i}: {f:?}",
                rng.seed()
            );
        }
        let _ = m::week_to_year_ordinal((rng.any_i64(), rng.any_i64(), rng.any_i64()), 4, 1);
        let _ = m::days_in_month(rng.any_i64(), rng.any_i64());
    }
}

#[test]
fn property_civil_round_trip_over_the_full_range() {
    // P§9.4: civil_from_days(days_from_civil(y, m, d)) == (y, m, d) over the
    // full year range; consecutive days differ by one.
    let mut rng = Rng::from_env();
    for i in 0..iters() {
        let days = rng.range_i64(-100_000_000, 100_000_000);
        let (y, mo, d) = m::civil_from_days(days);
        let ctx = format!("seed {} iteration {i}: day {days}", rng.seed());
        assert!((MIN_YEAR..=MAX_YEAR).contains(&y), "{ctx}");
        assert!((1..=12).contains(&mo), "{ctx}");
        assert!(
            i64::from(d) >= 1 && i64::from(d) <= m::days_in_month(y, i64::from(mo)).unwrap(),
            "{ctx}"
        );
        assert_eq!(m::days_from_civil(y, mo, d), days, "{ctx}");
        assert!(
            m::validate_gregorian(y, i64::from(mo), i64::from(d)).is_ok(),
            "{ctx}"
        );
        // The next day is the next date.
        let (y2, mo2, d2) = m::civil_from_days(days + 1);
        let expected = if i64::from(d) < m::days_in_month(y, i64::from(mo)).unwrap() {
            (y, mo, d + 1)
        } else if mo < 12 {
            (y, mo + 1, 1)
        } else {
            (y + 1, 1, 1)
        };
        assert_eq!((y2, mo2, d2), expected, "{ctx}");
        // Weekdays advance by one, modulo 7.
        let wd = m::day_of_week(y, mo, d);
        let wd2 = m::day_of_week(y2, mo2, d2);
        assert_eq!(wd2, wd % 7 + 1, "{ctx}");
        assert_eq!(i64::from(wd), (days + 3).rem_euclid(7) + 1, "{ctx}");
        // Ordinal round trip.
        let ord = m::ordinal(y, mo, d);
        assert_eq!(m::month_day_from_ordinal(y, ord), (mo, d), "{ctx}");
        assert!(m::validate_ordinal(y, i64::from(ord)).is_ok(), "{ctx}");
    }
}

#[test]
fn property_local_ms_round_trip() {
    let mut rng = Rng::from_env();
    for i in 0..iters() {
        let ms = rng.range_i64(-MAX_LOCAL_MS, MAX_LOCAL_MS);
        let c = m::civil_from_local_ms(ms);
        let ctx = format!("seed {} iteration {i}: {ms}", rng.seed());
        assert_eq!(m::local_ms_from_raw(c), Some(ms), "{ctx}");
        assert!(m::validate_time(c[3], c[4], c[5], c[6]).is_ok(), "{ctx}");
        assert_eq!(
            m::days_from_civil(c[0], c[1] as u8, c[2] as u8),
            ms.div_euclid(MS_PER_DAY),
            "{ctx}"
        );
        // Rollover: shifting whole units between fields does not change the value.
        let k = rng.range_i64(-1000, 1000);
        let mut shifted = c;
        shifted[1] += 12 * k;
        shifted[0] -= k;
        shifted[3] += 24 * k;
        shifted[2] -= k;
        shifted[5] += 60 * k;
        shifted[4] -= k;
        shifted[6] += 1000 * k;
        shifted[5] -= k;
        assert_eq!(m::local_ms_from_raw(shifted), Some(ms), "{ctx} k {k}");
    }
}

#[test]
fn property_week_round_trip() {
    let mut rng = Rng::from_env();
    let settings: [(u8, u8); 6] = [(4, 1), (1, 7), (1, 6), (7, 1), (4, 7), (1, 1)];
    for i in 0..iters() {
        let days = rng.range_i64(-100_000_000 + 400, 100_000_000 - 400);
        let (y, mo, d) = m::civil_from_days(days);
        let (min_days, sow) = *rng.pick(&settings);
        let ctx = format!(
            "seed {} iteration {i}: {y}-{mo}-{d} ({min_days}, {sow})",
            rng.seed()
        );
        let week = m::gregorian_to_week(y, mo, d, min_days, sow);
        assert!((y - 1..=y + 1).contains(&week.0), "{ctx}");
        assert!(
            m::validate_week(week, min_days, sow).is_ok(),
            "{ctx} {week:?}"
        );
        assert!(
            week.1 <= i64::from(m::weeks_in_week_year(week.0, min_days, sow)),
            "{ctx}"
        );
        let back = m::week_to_year_ordinal(week, min_days, sow);
        assert_eq!(
            back,
            Some((y, i64::from(m::ordinal(y, mo, d)))),
            "{ctx} {week:?}"
        );
        // The local weekday agrees with the ISO weekday and the start of week.
        let iso = i64::from(m::day_of_week(y, mo, d));
        assert_eq!(week.2, (iso - i64::from(sow)).rem_euclid(7) + 1, "{ctx}");
    }
}

#[test]
fn every_day_of_boundary_years() {
    for year in [
        MIN_YEAR + 1,
        -400,
        -1,
        0,
        1,
        4,
        99,
        100,
        400,
        1582,
        1899,
        1900,
        1970,
        2000,
        2038,
        2100,
        MAX_YEAR - 1,
    ] {
        let start = m::days_from_civil(year, 1, 1);
        let len = m::days_in_year(year);
        assert_eq!(m::days_from_civil(year + 1, 1, 1) - start, len, "{year}");
        let mut month_total = 0;
        for month in 1..=12 {
            month_total += m::days_in_month(year, month).unwrap();
        }
        assert_eq!(month_total, len, "{year}");
        for n in 0..len {
            let (y, mo, d) = m::civil_from_days(start + n);
            assert_eq!(y, year);
            assert_eq!(i64::from(m::ordinal(y, mo, d)), n + 1);
        }
    }
}

#[test]
fn rng_is_deterministic() {
    let mut a = Rng::new(42);
    let mut b = Rng::new(42);
    let xs: Vec<u64> = (0..5).map(|_| a.next_u64()).collect();
    let ys: Vec<u64> = (0..5).map(|_| b.next_u64()).collect();
    assert_eq!(xs, ys);
    // SplitMix64 reference values for seed 0.
    let mut z = Rng::new(0);
    assert_eq!(z.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(z.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    for _ in 0..1000 {
        let v = a.range_i64(-5, 5);
        assert!((-5..=5).contains(&v));
        assert!(a.below(3) < 3);
        let f = a.unit_f64();
        assert!((0.0..1.0).contains(&f));
    }
    assert_eq!(a.range_i64(i64::MIN, i64::MIN), i64::MIN);
    let _ = a.range_i64(i64::MIN, i64::MAX);
}

#[test]
fn fixed_ctx_pins_the_settings() {
    use xtime::{Settings, TzSource, Zone};
    {
        let _guard = common::fixed_ctx();
        assert_eq!(Settings::now(), common::FIXED_NOW);
        assert_eq!(Settings::tz_source(), TzSource::Embedded);
        assert_eq!(Settings::default_locale(), None);
        assert_eq!(Settings::two_digit_cutoff_year(), 60);
        let zone = Settings::default_zone().name();
        if common::tz_available() {
            assert_eq!(zone, common::DEFAULT_ZONE);
        } else {
            assert_eq!(zone, "UTC");
        }
    }
    {
        let _guard = common::fixed_ctx_utc();
        assert_eq!(Settings::default_zone().name(), "UTC");
    }
    assert_ne!(Settings::now(), common::FIXED_NOW);
}

#[test]
fn zoned_ctx_falls_back_to_the_system_files() {
    use xtime::{IanaZone, Settings, TzSource, Zone};
    let source = common::test_tz_source();
    {
        let _guard = common::zoned_ctx();
        assert_eq!(Settings::now(), common::FIXED_NOW);
        assert_eq!(Settings::tz_source(), source);
        let zone = Settings::default_zone().name();
        if common::zones_available() {
            assert_eq!(zone, common::DEFAULT_ZONE);
            let ny = IanaZone::create(common::DEFAULT_ZONE).unwrap();
            assert_eq!(ny.source(), common::test_tz_data_source());
        } else {
            assert_eq!(zone, "UTC");
        }
    }
    {
        let _guard = common::zoned_ctx_utc();
        assert_eq!(Settings::default_zone().name(), "UTC");
        assert_eq!(Settings::tz_source(), source);
    }
    // The embedded database is the first choice; the system files are
    // used only when it is not compiled in.
    if common::tz_available() {
        assert_eq!(source, TzSource::Embedded);
    }
    if source == TzSource::System {
        assert!(!common::tz_available() && common::zones_available());
    }
    // Wherever the old helpers see zones, the new ones do too.
    assert!(common::zones_available() || !common::tz_available());
}

#[test]
fn zones_or_skip_returns_early_without_zone_data() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    assert!(xtime::IanaZone::is_valid_zone("America/New_York"));
}

#[test]
fn tz_or_skip_returns_early_without_zone_data() {
    let _guard = common::fixed_ctx();
    tz_or_skip!();
    // Only reached when IANA zone data is available.
    assert!(xtime::IanaZone::is_valid_zone("America/New_York"));
}
