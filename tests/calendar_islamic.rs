// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Islamic calendars against ICU.
//!
//! Data-driven: `tests/calendar_vectors/days.tsv` and `samples.tsv` hold
//! what `Intl.DateTimeFormat("en-US-u-ca-islamic…")` of ICU 78.3 gives as
//! year, month and day (made by `tests/calendar_vectors/gen.mjs`; see its
//! header for the layout).
//!
//! - `days.tsv`: every day of the Hijri years 1300 to 1600 and 40 days on
//!   either side, for each of the five calendars; the astronomical ones at
//!   three times of day.
//! - `samples.tsv`: the days around the epoch, the limits of the supported
//!   range, and random instants over all of it.
//!
//! Every row must match: there is no list of differences.

use xtime::__internal::{hijri_from_day_number, hijri_to_day_number};
use xtime::Calendar;

const DAYS: &str = include_str!("calendar_vectors/days.tsv");
const SAMPLES: &str = include_str!("calendar_vectors/samples.tsv");
const DAY_MS: i64 = 86_400_000;

fn number(cell: Option<&str>) -> i64 {
    cell.expect("a cell").parse().expect("a number")
}

fn calendar(cell: Option<&str>) -> Calendar {
    cell.expect("a calendar").parse().expect("a known calendar")
}

#[test]
fn every_day_of_1300_to_1600_matches_icu() {
    let mut days = 0u64;
    let mut runs = 0u64;
    for line in DAYS.lines() {
        let mut cells = line.split('\t');
        let cal = calendar(cells.next());
        let time = number(cells.next());
        let first = number(cells.next());
        let year = number(cells.next());
        let month = u8::try_from(number(cells.next())).expect("a month");
        let day = number(cells.next());
        let count = number(cells.next());
        runs += 1;
        for i in 0..count {
            let got = hijri_from_day_number(cal, first + i, (first + i) * DAY_MS + time);
            assert_eq!(
                got,
                (year, month, day + i),
                "{cal} day {} at {time} ms",
                first + i
            );
            days += 1;
        }
        // The first day of the run converts back to its day number.
        assert_eq!(
            hijri_to_day_number(cal, year, month, day),
            Some(first),
            "{cal} {year}-{month}-{day}"
        );
    }
    // 106 746 days, for three tabular calendars at one time of day and
    // two astronomical ones at three.
    assert_eq!(days, 106_746 * 9);
    assert!(runs > 30_000);
}

#[test]
fn the_umm_al_qura_years_are_the_ones_of_the_table() {
    // 301 years of 12 months, each 29 or 30 days long, inside the range.
    let mut months = 0;
    for line in DAYS.lines().filter(|l| l.starts_with("islamic-umalqura\t")) {
        let cells: Vec<i64> = line
            .split('\t')
            .skip(1)
            .map(|c| c.parse().unwrap())
            .collect();
        let (year, first_day, count) = (cells[2], cells[4], cells[5]);
        if (1300..=1600).contains(&year) {
            assert_eq!(first_day, 1, "{line}");
            assert!(count == 29 || count == 30, "{line}");
            months += 1;
        }
    }
    assert_eq!(months, 301 * 12);
}

#[test]
fn sampled_instants_of_the_whole_range_match_icu() {
    let mut rows = 0u64;
    for line in SAMPLES.lines() {
        let mut cells = line.split('\t');
        let cal = calendar(cells.next());
        let ms = number(cells.next());
        let want = (
            number(cells.next()),
            u8::try_from(number(cells.next())).expect("a month"),
            number(cells.next()),
        );
        let got = hijri_from_day_number(cal, ms.div_euclid(DAY_MS), ms);
        assert_eq!(got, want, "{cal} at {ms}");
        rows += 1;
    }
    assert!(rows > 15_000, "{rows} rows");
}

#[test]
fn tabular_dates_convert_back_over_the_whole_range() {
    for cal in [
        Calendar::IslamicCivil,
        Calendar::IslamicTbla,
        Calendar::IslamicUmalqura,
    ] {
        let mut day = -100_000_100i64;
        while day <= 100_000_100 {
            let (year, month, dom) = hijri_from_day_number(cal, day, 0);
            assert!(
                (1..=12).contains(&month) && (1..=30).contains(&dom),
                "{cal} {day}"
            );
            assert_eq!(
                hijri_to_day_number(cal, year, month, dom),
                Some(day),
                "{cal} {day}"
            );
            day += 9_973;
        }
    }
}

#[test]
fn never_panics_on_any_input() {
    let calendars = [
        Calendar::Gregory,
        Calendar::Iso8601,
        Calendar::Buddhist,
        Calendar::Roc,
        Calendar::Islamic,
        Calendar::IslamicCivil,
        Calendar::IslamicTbla,
        Calendar::IslamicUmalqura,
        Calendar::IslamicRgsa,
    ];
    let numbers = [
        i64::MIN,
        i64::MIN + 1,
        -8_640_000_000_000_000,
        -100_000_000,
        -492_149,
        -492_148,
        -1,
        0,
        1,
        74_839,
        100_000_000,
        8_640_000_000_000_000,
        i64::MAX - 1,
        i64::MAX,
    ];
    for cal in calendars {
        for day in numbers {
            for ms in numbers {
                let (_, month, _) = hijri_from_day_number(cal, day, ms);
                assert!((1..=12).contains(&month));
            }
            for month in [0u8, 1, 6, 12, 13, 255] {
                for year in numbers {
                    let _ = hijri_to_day_number(cal, year, month, day);
                }
            }
        }
    }
}
