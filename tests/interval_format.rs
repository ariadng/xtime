// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `Interval` text output: `Display`, `Debug`, `to_iso*`, `to_format` and
//! `to_locale_string`. Expected values are what real Luxon master f427515 (ICU 78)
//! prints, except where a comment says otherwise.
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

#[macro_use]
mod common;

use xtime::{DateTime, FormatOptions, Interval, IsoFormat, IsoOptions};

fn utc(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8) -> DateTime {
    DateTime::utc(y, mo, d, h, mi, s, 0).unwrap()
}

fn iv(a: &DateTime, b: &DateTime) -> Interval {
    Interval::from_date_times(a, b).unwrap()
}

fn big() -> Interval {
    iv(&utc(2017, 1, 1, 0, 0, 0), &utc(2017, 3, 15, 12, 0, 0))
}

/// An en dash between thin spaces: the range separator of most locales.
const SEP: &str = "\u{2009}\u{2013}\u{2009}";
/// The narrow no-break space ICU puts before AM/PM inside a range.
const NN: &str = "\u{202f}";

#[test]
fn iso_and_std_traits() {
    let _guard = common::zoned_ctx_utc();
    let big = big();
    assert_eq!(
        big.to_string(),
        "[2017-01-01T00:00:00.000Z – 2017-03-15T12:00:00.000Z)"
    );
    assert_eq!(
        format!("{big:?}"),
        "Interval { start: 2017-01-01T00:00:00.000Z, end: 2017-03-15T12:00:00.000Z }"
    );
    assert_eq!(
        big.to_iso(),
        "2017-01-01T00:00:00.000Z/2017-03-15T12:00:00.000Z"
    );
    assert_eq!(big.to_iso_date(), "2017-01-01/2017-03-15");
    assert_eq!(big.to_iso_time(), "00:00:00.000Z/12:00:00.000Z");
    let short = IsoOptions::new()
        .suppress_seconds(true)
        .suppress_milliseconds(true);
    assert_eq!(
        big.to_iso_with(&short).unwrap(),
        "2017-01-01T00:00Z/2017-03-15T12:00Z"
    );
    let bare = IsoOptions::new()
        .suppress_seconds(true)
        .include_offset(false);
    assert_eq!(big.to_iso_time_with(&bare).unwrap(), "00:00/12:00");
    let basic = IsoOptions::new().format(IsoFormat::Basic);
    assert_eq!(
        big.to_iso_with(&basic).unwrap(),
        "20170101T000000.000Z/20170315T120000.000Z"
    );
    // The ISO text reads back.
    let back: Interval = big.to_iso().parse().unwrap();
    assert!(back.equals(&big));
}

#[test]
fn to_format() {
    let _guard = common::zoned_ctx_utc();
    let big = big();
    assert_eq!(big.to_format("yyyy-MM-dd"), "2017-01-01 – 2017-03-15");
    assert_eq!(
        big.to_format_with("EEE, d MMM yyyy HH:mm", " to "),
        "Sun, 1 Jan 2017 00:00 to Wed, 15 Mar 2017 12:00"
    );
    assert_eq!(big.to_format_with("d", ""), "115");
    assert_eq!(big.to_format(""), " – ");
}

fn presets() -> [(&'static str, FormatOptions); 13] {
    [
        ("DATE_SHORT", FormatOptions::DATE_SHORT),
        ("DATE_MED", FormatOptions::DATE_MED),
        ("DATE_FULL", FormatOptions::DATE_FULL),
        ("TIME_SIMPLE", FormatOptions::TIME_SIMPLE),
        ("TIME_WITH_SECONDS", FormatOptions::TIME_WITH_SECONDS),
        ("TIME_24_SIMPLE", FormatOptions::TIME_24_SIMPLE),
        ("TIME_24_WITH_SECONDS", FormatOptions::TIME_24_WITH_SECONDS),
        ("DATETIME_SHORT", FormatOptions::DATETIME_SHORT),
        ("DATETIME_MED", FormatOptions::DATETIME_MED),
        ("DATETIME_FULL", FormatOptions::DATETIME_FULL),
        (
            "DATETIME_SHORT_WITH_SECONDS",
            FormatOptions::DATETIME_SHORT_WITH_SECONDS,
        ),
        (
            "TIME_WITH_SHORT_OFFSET",
            FormatOptions::TIME_WITH_SHORT_OFFSET,
        ),
        ("default", FormatOptions::DATE_SHORT),
    ]
}

/// Compares the 13 formats of one interval with Luxon's output, written
/// with `~` for the range separator and `_` for U+202F.
#[track_caller]
fn check(name: &str, interval: &Interval, expected: [&str; 13]) {
    for ((preset, fmt), want) in presets().into_iter().zip(expected) {
        let want = want.replace('~', SEP).replace('_', NN);
        assert_eq!(interval.to_locale_string(fmt), want, "{name}: {preset}");
    }
}

#[test]
fn locale_string_en_us_matches_intl() {
    let _guard = common::zoned_ctx_utc();
    // Two times of one afternoon: the date once, AM/PM and zone once.
    check(
        "evening",
        &iv(&utc(2022, 11, 7, 17, 0, 0), &utc(2022, 11, 7, 19, 0, 0)),
        [
            "11/7/2022",
            "Nov 7, 2022",
            "November 7, 2022",
            "5:00~7:00_PM",
            "5:00:00_PM~7:00:00_PM",
            "17:00~19:00",
            "17:00:00~19:00:00",
            "11/7/2022, 5:00~7:00_PM",
            "Nov 7, 2022, 5:00~7:00_PM",
            "November 7, 2022, 5:00~7:00_PM UTC",
            "11/7/2022, 5:00:00_PM~7:00:00_PM",
            "5:00:00_PM UTC~7:00:00_PM UTC",
            "11/7/2022",
        ],
    );
    check(
        "morning to evening",
        &iv(&utc(2022, 11, 7, 9, 0, 0), &utc(2022, 11, 7, 19, 0, 0)),
        [
            "11/7/2022",
            "Nov 7, 2022",
            "November 7, 2022",
            "9:00_AM~7:00_PM",
            "9:00:00_AM~7:00:00_PM",
            "09:00~19:00",
            "09:00:00~19:00:00",
            "11/7/2022, 9:00_AM~7:00_PM",
            "Nov 7, 2022, 9:00_AM~7:00_PM",
            "November 7, 2022, 9:00_AM~7:00_PM UTC",
            "11/7/2022, 9:00:00_AM~7:00:00_PM",
            "9:00:00_AM UTC~7:00:00_PM UTC",
            "11/7/2022",
        ],
    );
    // Different years: both endpoints in full; time-only formats gain the
    // numeric date.
    check(
        "years",
        &iv(&utc(2022, 11, 7, 9, 0, 0), &utc(2023, 12, 8, 9, 0, 0)),
        [
            "11/7/2022~12/8/2023",
            "Nov 7, 2022~Dec 8, 2023",
            "November 7, 2022~December 8, 2023",
            "11/7/2022, 9:00_AM~12/8/2023, 9:00_AM",
            "11/7/2022, 9:00:00_AM~12/8/2023, 9:00:00_AM",
            "11/7/2022, 09:00~12/8/2023, 09:00",
            "11/7/2022, 09:00:00~12/8/2023, 09:00:00",
            "11/7/2022, 9:00_AM~12/8/2023, 9:00_AM",
            "Nov 7, 2022, 9:00_AM~Dec 8, 2023, 9:00_AM",
            "November 7, 2022 at 9:00_AM UTC~December 8, 2023 at 9:00_AM UTC",
            "11/7/2022, 9:00:00_AM~12/8/2023, 9:00:00_AM",
            "11/7/2022, 9:00:00_AM UTC~12/8/2023, 9:00:00_AM UTC",
            "11/7/2022~12/8/2023",
        ],
    );
    // Nothing shown differs: one value, with the plain space of a single
    // date.
    check(
        "empty",
        &iv(&utc(2022, 11, 7, 9, 0, 0), &utc(2022, 11, 7, 9, 0, 0)),
        [
            "11/7/2022",
            "Nov 7, 2022",
            "November 7, 2022",
            "9:00 AM",
            "9:00:00 AM",
            "09:00",
            "09:00:00",
            "11/7/2022, 9:00 AM",
            "Nov 7, 2022, 9:00 AM",
            "November 7, 2022 at 9:00 AM UTC",
            "11/7/2022, 9:00:00 AM",
            "9:00:00 AM UTC",
            "11/7/2022",
        ],
    );
    check(
        "thirty seconds",
        &iv(&utc(2022, 11, 7, 9, 0, 0), &utc(2022, 11, 7, 9, 0, 30)),
        [
            "11/7/2022",
            "Nov 7, 2022",
            "November 7, 2022",
            "9:00 AM",
            "9:00:00_AM~9:00:30_AM",
            "09:00",
            "09:00:00~09:00:30",
            "11/7/2022, 9:00 AM",
            "Nov 7, 2022, 9:00 AM",
            "November 7, 2022 at 9:00 AM UTC",
            "11/7/2022, 9:00:00_AM~9:00:30_AM",
            "9:00:00_AM UTC~9:00:30_AM UTC",
            "11/7/2022",
        ],
    );
}

/// Consecutive days of one month. The date-only forms are shortened with
/// the locale's range patterns (`Nov 7 – 8, 2022`), as `Intl` does.
#[test]
fn locale_string_days_of_one_month() {
    let _guard = common::zoned_ctx_utc();
    check(
        "days",
        &iv(&utc(2022, 11, 7, 9, 0, 0), &utc(2022, 11, 8, 9, 0, 0)),
        [
            "11/7/2022~11/8/2022",
            "Nov 7~8, 2022",
            "November 7~8, 2022",
            "11/7/2022, 9:00_AM~11/8/2022, 9:00_AM",
            "11/7/2022, 9:00:00_AM~11/8/2022, 9:00:00_AM",
            "11/7/2022, 09:00~11/8/2022, 09:00",
            "11/7/2022, 09:00:00~11/8/2022, 09:00:00",
            "11/7/2022, 9:00_AM~11/8/2022, 9:00_AM",
            "Nov 7, 2022, 9:00_AM~Nov 8, 2022, 9:00_AM",
            "November 7, 2022 at 9:00_AM UTC~November 8, 2022 at 9:00_AM UTC",
            "11/7/2022, 9:00:00_AM~11/8/2022, 9:00:00_AM",
            "11/7/2022, 9:00:00_AM UTC~11/8/2022, 9:00:00_AM UTC",
            "11/7/2022~11/8/2022",
        ],
    );
}

/// The start's zone and locale are used for both endpoints.
#[test]
fn locale_string_uses_the_zone_of_the_start() {
    zones_or_skip!();
    let _guard = common::zoned_ctx_utc();
    let start = utc(2022, 11, 7, 17, 0, 0)
        .set_zone("America/New_York")
        .unwrap();
    check(
        "new york",
        &iv(&start, &utc(2022, 11, 7, 19, 0, 0)),
        [
            "11/7/2022",
            "Nov 7, 2022",
            "November 7, 2022",
            "12:00~2:00_PM",
            "12:00:00_PM~2:00:00_PM",
            "12:00~14:00",
            "12:00:00~14:00:00",
            "11/7/2022, 12:00~2:00_PM",
            "Nov 7, 2022, 12:00~2:00_PM",
            "November 7, 2022, 12:00~2:00_PM EST",
            "11/7/2022, 12:00:00_PM~2:00:00_PM",
            "12:00:00_PM EST~2:00:00_PM EST",
            "11/7/2022",
        ],
    );
    // 23:00 UTC to 23:00 New York: the end is 04:00 the next day in UTC.
    let late = utc(2017, 1, 1, 23, 0, 0);
    let mixed = iv(
        &late,
        &late.set_zone_keep_local("America/New_York").unwrap(),
    );
    let want = format!("1/1/2017, 11:00{NN}PM{SEP}1/2/2017, 4:00{NN}AM");
    assert_eq!(mixed.to_locale_string(FormatOptions::DATETIME_SHORT), want);
    assert_eq!(mixed.to_locale_string(FormatOptions::TIME_SIMPLE), want);
    assert_eq!(
        mixed.to_locale_string(FormatOptions::DATE_SHORT),
        format!("1/1/2017{SEP}1/2/2017")
    );
}

#[test]
fn locale_string_other_locales() {
    let _guard = common::zoned_ctx_utc();
    let days = |tag: &str| {
        iv(
            &utc(2022, 11, 7, 9, 0, 0).set_locale(tag),
            &utc(2022, 11, 8, 9, 0, 0),
        )
    };
    // en-GB, as Luxon.
    let gb = days("en-GB");
    assert_eq!(
        gb.to_locale_string(FormatOptions::DATE_SHORT),
        format!("07/11/2022{SEP}08/11/2022")
    );
    assert_eq!(
        gb.to_locale_string(FormatOptions::TIME_SIMPLE),
        format!("07/11/2022, 09:00{SEP}08/11/2022, 09:00")
    );
    assert_eq!(
        gb.to_locale_string(FormatOptions::DATETIME_MED),
        format!("7 Nov 2022, 09:00{SEP}8 Nov 2022, 09:00")
    );
    assert_eq!(
        gb.to_locale_string(FormatOptions::DATETIME_FULL),
        format!("7 November 2022 at 09:00 UTC{SEP}8 November 2022 at 09:00 UTC")
    );
    let gb_evening = iv(
        &utc(2022, 11, 7, 17, 0, 0).set_locale("en-GB"),
        &utc(2022, 11, 7, 19, 0, 0),
    );
    assert_eq!(
        gb_evening.to_locale_string(FormatOptions::DATE_FULL),
        "7 November 2022"
    );
    assert_eq!(
        gb_evening.to_locale_string(FormatOptions::TIME_WITH_SECONDS),
        format!("17:00:00{SEP}19:00:00")
    );
    // No spaces in the en-GB hour-minute range pattern (finding 4 of the
    // review: this printed "17:00 – 19:00" before).
    assert_eq!(
        gb_evening.to_locale_string(FormatOptions::TIME_SIMPLE),
        "17:00–19:00"
    );
    assert_eq!(
        gb_evening.to_locale_string(FormatOptions::TIME_24_SIMPLE),
        "17:00–19:00"
    );
    assert_eq!(
        gb_evening.to_locale_string(FormatOptions::DATETIME_MED),
        "7 Nov 2022, 17:00–19:00"
    );

    if xtime::Locale::is_available("de") {
        let de = days("de");
        // As Luxon.
        assert_eq!(
            de.to_locale_string(FormatOptions::DATETIME_SHORT),
            format!("7.11.2022, 09:00{SEP}8.11.2022, 09:00")
        );
        assert_eq!(
            de.to_locale_string(FormatOptions::DATETIME_FULL),
            format!("7. November 2022 um 09:00 UTC{SEP}8. November 2022 um 09:00 UTC")
        );
        assert_eq!(
            de.to_locale_string(FormatOptions::TIME_24_WITH_SECONDS),
            format!("7.11.2022, 09:00:00{SEP}8.11.2022, 09:00:00")
        );
        assert_eq!(
            de.to_locale_string(FormatOptions::DATE_SHORT),
            "07.–08.11.2022"
        );
        let de_evening = iv(
            &utc(2022, 11, 7, 17, 0, 0).set_locale("de"),
            &utc(2022, 11, 7, 19, 0, 0),
        );
        assert_eq!(
            de_evening.to_locale_string(FormatOptions::TIME_24_SIMPLE),
            "17:00–19:00 Uhr"
        );
    }
    if xtime::Locale::is_available("ja") {
        let ja = days("ja");
        // The Japanese range separator is a wave dash. As Luxon.
        assert_eq!(
            ja.to_locale_string(FormatOptions::DATETIME_SHORT),
            "2022/11/7 9:00\u{ff5e}2022/11/8 9:00"
        );
        assert_eq!(
            ja.to_locale_string(FormatOptions::TIME_WITH_SECONDS),
            "2022/11/7 9:00:00\u{ff5e}2022/11/8 9:00:00"
        );
    }
}

// ---------------------------------------------------------------------
// Data-driven ranges: tests/interval_vectors/ranges.tsv (see range_gen.mjs)

const RANGES: &str = include_str!("interval_vectors/ranges.tsv");

fn preset(name: &str) -> FormatOptions {
    match name {
        "DATE_SHORT" => FormatOptions::DATE_SHORT,
        "DATE_MED" => FormatOptions::DATE_MED,
        "DATE_MED_WITH_WEEKDAY" => FormatOptions::DATE_MED_WITH_WEEKDAY,
        "DATE_FULL" => FormatOptions::DATE_FULL,
        "DATE_HUGE" => FormatOptions::DATE_HUGE,
        "TIME_SIMPLE" => FormatOptions::TIME_SIMPLE,
        "TIME_WITH_SECONDS" => FormatOptions::TIME_WITH_SECONDS,
        "TIME_24_SIMPLE" => FormatOptions::TIME_24_SIMPLE,
        "TIME_24_WITH_SECONDS" => FormatOptions::TIME_24_WITH_SECONDS,
        "DATETIME_SHORT" => FormatOptions::DATETIME_SHORT,
        "DATETIME_SHORT_WITH_SECONDS" => FormatOptions::DATETIME_SHORT_WITH_SECONDS,
        "DATETIME_MED" => FormatOptions::DATETIME_MED,
        "DATETIME_MED_WITH_SECONDS" => FormatOptions::DATETIME_MED_WITH_SECONDS,
        "DATETIME_MED_WITH_WEEKDAY" => FormatOptions::DATETIME_MED_WITH_WEEKDAY,
        "DATETIME_FULL" => FormatOptions::DATETIME_FULL,
        "DATETIME_HUGE" => FormatOptions::DATETIME_HUGE,
        other => panic!("unknown preset {other}"),
    }
}

/// Reads the `\u{…}` escapes of the vector files.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("\\u{") {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 3..];
        let end = tail.find('}').expect("closing brace");
        let cp = u32::from_str_radix(&tail[..end], 16).expect("hex");
        out.push(char::from_u32(cp).expect("scalar"));
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    out
}

fn escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if matches!(ch, '\u{2009}' | '\u{202f}' | '\u{a0}' | '\\') {
            out.push_str(&format!("\\u{{{:x}}}", ch as u32));
        } else {
            out.push(ch);
        }
    }
    out
}

struct RangeRow {
    locale: String,
    preset: String,
    start: i64,
    end: i64,
    intl: String,
    xtime: Option<String>,
}

fn range_rows(text: &str) -> Vec<RangeRow> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            RangeRow {
                locale: cols[0].to_string(),
                preset: cols[1].to_string(),
                start: cols[2].parse().unwrap(),
                end: cols[3].parse().unwrap(),
                intl: unescape(cols[4]),
                xtime: cols.get(5).filter(|x| !x.is_empty()).map(|x| unescape(x)),
            }
        })
        .collect()
}

fn render_range(row: &RangeRow) -> String {
    let a = DateTime::from_millis(row.start)
        .unwrap()
        .to_utc()
        .set_locale(&row.locale);
    let b = DateTime::from_millis(row.end).unwrap().to_utc();
    iv(&a, &b).to_locale_string(preset(&row.preset))
}

fn range_available(row: &RangeRow) -> bool {
    cfg!(feature = "locales") || row.locale.starts_with("en")
}

#[test]
fn ranges_that_match_intl() {
    let _guard = common::zoned_ctx_utc();
    let mut bad = Vec::new();
    let mut checked = 0usize;
    for row in range_rows(RANGES).iter().filter(|r| range_available(r)) {
        if row.xtime.is_some() {
            continue;
        }
        checked += 1;
        let got = render_range(row);
        if got != row.intl {
            bad.push(format!(
                "{} {} {} {}: got {got:?}, Intl prints {:?}",
                row.locale, row.preset, row.start, row.end, row.intl
            ));
        }
    }
    assert!(checked > 100, "only {checked} rows");
    assert!(
        bad.is_empty(),
        "{} mismatch(es):\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn ranges_that_differ_are_pinned() {
    let _guard = common::zoned_ctx_utc();
    let mut bad = Vec::new();
    for row in range_rows(RANGES).iter().filter(|r| range_available(r)) {
        let Some(pinned) = &row.xtime else { continue };
        assert_ne!(pinned, &row.intl);
        let got = render_range(row);
        if &got != pinned {
            bad.push(format!(
                "{} {} {} {}: got {got:?}, pinned {pinned:?} (Intl prints {:?})",
                row.locale, row.preset, row.start, row.end, row.intl
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} change(s):\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Development tool: adds the difference column to the output of
/// `range_gen.mjs` and prints the match rate.
#[test]
#[ignore = "development tool; needs XTIME_RANGES_IN and XTIME_RANGES_OUT"]
fn regenerate_ranges() {
    let _guard = common::zoned_ctx_utc();
    let input = std::fs::read_to_string(std::env::var("XTIME_RANGES_IN").unwrap()).unwrap();
    let mut out = String::new();
    let (mut total, mut exact) = (0usize, 0usize);
    for row in range_rows(&input) {
        let got = render_range(&row);
        total += 1;
        let diff = if got == row.intl {
            exact += 1;
            String::new()
        } else {
            escape(&got)
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            row.locale,
            row.preset,
            row.start,
            row.end,
            escape(&row.intl),
            diff
        ));
    }
    std::fs::write(std::env::var("XTIME_RANGES_OUT").unwrap(), out).unwrap();
    println!("MATCH {exact} of {total}");
}
