// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `to_locale_string` with option bags that are not presets.
//!
//! Data-driven: `tests/format_vectors/bags.tsv` holds, for every sampled
//! call, what `Intl.DateTimeFormat` (ICU 78.3, the formatter behind Luxon's
//! `toLocaleString`) prints, and, where xtime prints something else, what
//! xtime prints. The vectors are made by `tests/format_vectors/gen.mjs`
//! (the common single fields, pairs and triples in every locale, the
//! Buddhist, Minguo and Islamic calendars, and a seeded random sample of
//! bags, a third of them in one of those calendars).
//!
//! - [`bags_that_match_intl`] asserts every row without a difference
//!   column: xtime prints exactly what `Intl` prints.
//! - [`bags_that_differ_are_pinned`] asserts every row with one: the
//!   difference is listed and cannot change without this file changing.
//!   `tests/format_differences.rs` explains the classes of difference.
//! - [`match_rate_does_not_drop`] guards the share of exact rows.

#[macro_use]
mod common;

use xtime::{
    Calendar, DateTime, FormatOptions, FormatOverrides, HourCycle, MonthWidth, NumWidth, TextWidth,
    ZoneNameWidth,
};

const VECTORS: &str = include_str!("format_vectors/bags.tsv");

fn text_width(v: &str) -> TextWidth {
    match v {
        "s" => TextWidth::Short,
        "l" => TextWidth::Long,
        _ => TextWidth::Narrow,
    }
}

fn num_width(v: &str) -> NumWidth {
    if v == "2" {
        NumWidth::TwoDigit
    } else {
        NumWidth::Numeric
    }
}

/// The option bag of a `key=value,…` list (see `gen.mjs`).
fn bag(spec: &str) -> FormatOptions {
    let mut f = FormatOptions::default();
    for pair in spec.split(',').filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=').expect("key=value");
        match key {
            "w" => f.weekday = Some(text_width(value)),
            "e" => f.era = Some(text_width(value)),
            "y" => f.year = Some(num_width(value)),
            "M" => {
                f.month = Some(match value {
                    "n" => MonthWidth::Numeric,
                    "2" => MonthWidth::TwoDigit,
                    "s" => MonthWidth::Short,
                    "l" => MonthWidth::Long,
                    _ => MonthWidth::Narrow,
                });
            }
            "d" => f.day = Some(num_width(value)),
            "h" => f.hour = Some(num_width(value)),
            "m" => f.minute = Some(num_width(value)),
            "s" => f.second = Some(num_width(value)),
            "z" => {
                f.time_zone_name = Some(if value == "l" {
                    ZoneNameWidth::Long
                } else {
                    ZoneNameWidth::Short
                });
            }
            "hc" => {
                f.hour_cycle = Some(match value {
                    "h11" => HourCycle::H11,
                    "h12" => HourCycle::H12,
                    "h23" => HourCycle::H23,
                    _ => HourCycle::H24,
                });
            }
            "h12" => f.hour12 = Some(value == "t"),
            other => panic!("unknown bag key {other}"),
        }
    }
    f
}

/// What xtime prints for one row.
fn render(locale: &str, calendar: &str, ms: i64, spec: &str) -> String {
    let dt = DateTime::from_millis(ms).unwrap().to_utc();
    let mut o = FormatOverrides::new().locale(locale);
    if !calendar.is_empty() {
        o = o.output_calendar(calendar.parse::<Calendar>().expect("a calendar"));
    }
    dt.to_locale_string_with(bag(spec), &o).unwrap()
}

struct Row<'a> {
    locale: &'a str,
    calendar: &'a str,
    ms: i64,
    spec: &'a str,
    intl: &'a str,
    xtime: Option<&'a str>,
}

fn rows(text: &str) -> Vec<Row<'_>> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut cols = line.split('\t');
            let mut next = || cols.next().expect("column");
            let (locale, calendar, ms, spec, intl) = (next(), next(), next(), next(), next());
            Row {
                locale,
                calendar,
                ms: ms.parse().expect("milliseconds"),
                spec,
                intl,
                xtime: cols.next().filter(|x| !x.is_empty()),
            }
        })
        .collect()
}

/// `false` for a row of a locale this build does not have.
fn available(row: &Row<'_>) -> bool {
    cfg!(feature = "locales") || row.locale.starts_with("en")
}

#[test]
fn bags_that_match_intl() {
    let _guard = common::zoned_ctx();
    let mut bad = Vec::new();
    let mut checked = 0usize;
    for row in rows(VECTORS)
        .iter()
        .filter(|r| available(r) && r.xtime.is_none())
    {
        checked += 1;
        let got = render(row.locale, row.calendar, row.ms, row.spec);
        if got != row.intl {
            bad.push(format!(
                "{} {} {} [{}]: got {got:?}, Intl prints {:?}",
                row.locale, row.calendar, row.ms, row.spec, row.intl
            ));
        }
    }
    assert!(checked > 300, "only {checked} rows");
    assert!(
        bad.is_empty(),
        "{} mismatch(es):\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn bags_that_differ_are_pinned() {
    let _guard = common::zoned_ctx();
    let mut bad = Vec::new();
    for row in rows(VECTORS).iter().filter(|r| available(r)) {
        let Some(pinned) = row.xtime else { continue };
        assert_ne!(pinned, row.intl, "a pinned difference equals Intl");
        let got = render(row.locale, row.calendar, row.ms, row.spec);
        if got != pinned {
            bad.push(format!(
                "{} {} {} [{}]: got {got:?}, pinned {pinned:?} (Intl prints {:?})",
                row.locale, row.calendar, row.ms, row.spec, row.intl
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

#[cfg(feature = "locales")]
#[test]
fn match_rate_does_not_drop() {
    let all = rows(VECTORS);
    let exact = all.iter().filter(|r| r.xtime.is_none()).count();
    println!(
        "option bags: {exact} of {} rows print what Intl prints",
        all.len()
    );
    // Measured when the vectors were made; see docs/plan/deviations.md.
    assert!(exact * 100 >= all.len() * 90, "{exact} of {}", all.len());
}

/// Development tool: reads the five-column output of `gen.mjs` from
/// `XTIME_BAGS_IN`, writes it to `XTIME_BAGS_OUT` with the difference
/// column, and prints the match rate.
#[test]
#[ignore = "development tool; needs XTIME_BAGS_IN and XTIME_BAGS_OUT"]
fn regenerate() {
    let _guard = common::zoned_ctx();
    let input = std::fs::read_to_string(std::env::var("XTIME_BAGS_IN").unwrap()).unwrap();
    let mut out = String::new();
    let (mut total, mut exact) = (0usize, 0usize);
    for row in rows(&input) {
        let got = render(row.locale, row.calendar, row.ms, row.spec);
        total += 1;
        let diff = if got == row.intl {
            exact += 1;
            ""
        } else {
            got.as_str()
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            row.locale, row.calendar, row.ms, row.spec, row.intl, diff
        ));
    }
    std::fs::write(std::env::var("XTIME_BAGS_OUT").unwrap(), out).unwrap();
    println!("MATCH {exact} of {total}");
}
