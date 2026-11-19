//! Formatting in the Islamic, Buddhist and Minguo output calendars against
//! real Luxon.
//!
//! Data-driven: `tests/calendar_vectors/format.tsv` holds what Luxon 3.7.2
//! gives on ICU 78.3 for `toLocaleString` with the 22 presets, `toFormat`
//! token strings, `toLocaleParts`, `Info.months` / `Info.monthsFormat` and
//! the `monthShort` / `monthLong` getters, in every shipped locale and each
//! of the seven calendars, with and without a numbering system (made by
//! `tests/calendar_vectors/format_gen.mjs`; see its header for the
//! layout). The last column is what xtime gives where that differs.
//!
//! - [`rows_that_match_luxon`] asserts every row without a difference.
//! - [`rows_that_differ_are_pinned`] asserts every row with one;
//!   `tests/format_differences.rs` explains the classes of difference.
//! - [`match_rates`] prints the share of exact rows per kind and guards it.

#[macro_use]
mod common;

use xtime::{DateTime, FormatOptions, FormatPart, Info, LocaleOptions, MonthWidth, PartKind};

const VECTORS: &str = include_str!("calendar_vectors/format.tsv");
const SEP: char = '\u{1f}';

struct Row<'a> {
    kind: &'a str,
    locale: &'a str,
    calendar: &'a str,
    numbering: &'a str,
    zone: &'a str,
    ms: i64,
    arg: &'a str,
    luxon: &'a str,
    xtime: Option<&'a str>,
}

fn rows(text: &str) -> Vec<Row<'_>> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut cols = line.split('\t');
            let mut next = || cols.next().expect("column");
            let (kind, locale, calendar, numbering, zone, ms, arg, luxon) = (
                next(),
                next(),
                next(),
                next(),
                next(),
                next(),
                next(),
                next(),
            );
            Row {
                kind,
                locale,
                calendar,
                numbering,
                zone,
                ms: ms.parse().expect("milliseconds"),
                arg,
                luxon,
                xtime: cols.next().filter(|x| !x.is_empty()),
            }
        })
        .collect()
}

fn preset(name: &str) -> FormatOptions {
    match name {
        "DATE_SHORT" => FormatOptions::DATE_SHORT,
        "DATE_MED" => FormatOptions::DATE_MED,
        "DATE_MED_WITH_WEEKDAY" => FormatOptions::DATE_MED_WITH_WEEKDAY,
        "DATE_FULL" => FormatOptions::DATE_FULL,
        "DATE_HUGE" => FormatOptions::DATE_HUGE,
        "TIME_SIMPLE" => FormatOptions::TIME_SIMPLE,
        "TIME_WITH_SECONDS" => FormatOptions::TIME_WITH_SECONDS,
        "TIME_WITH_SHORT_OFFSET" => FormatOptions::TIME_WITH_SHORT_OFFSET,
        "TIME_WITH_LONG_OFFSET" => FormatOptions::TIME_WITH_LONG_OFFSET,
        "TIME_24_SIMPLE" => FormatOptions::TIME_24_SIMPLE,
        "TIME_24_WITH_SECONDS" => FormatOptions::TIME_24_WITH_SECONDS,
        "TIME_24_WITH_SHORT_OFFSET" => FormatOptions::TIME_24_WITH_SHORT_OFFSET,
        "TIME_24_WITH_LONG_OFFSET" => FormatOptions::TIME_24_WITH_LONG_OFFSET,
        "DATETIME_SHORT" => FormatOptions::DATETIME_SHORT,
        "DATETIME_SHORT_WITH_SECONDS" => FormatOptions::DATETIME_SHORT_WITH_SECONDS,
        "DATETIME_MED" => FormatOptions::DATETIME_MED,
        "DATETIME_MED_WITH_SECONDS" => FormatOptions::DATETIME_MED_WITH_SECONDS,
        "DATETIME_MED_WITH_WEEKDAY" => FormatOptions::DATETIME_MED_WITH_WEEKDAY,
        "DATETIME_FULL" => FormatOptions::DATETIME_FULL,
        "DATETIME_FULL_WITH_SECONDS" => FormatOptions::DATETIME_FULL_WITH_SECONDS,
        "DATETIME_HUGE" => FormatOptions::DATETIME_HUGE,
        "DATETIME_HUGE_WITH_SECONDS" => FormatOptions::DATETIME_HUGE_WITH_SECONDS,
        other => panic!("unknown preset {other}"),
    }
}

fn part_kind(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Literal => "literal",
        PartKind::Era => "era",
        PartKind::Year => "year",
        PartKind::Month => "month",
        PartKind::Day => "day",
        PartKind::Weekday => "weekday",
        PartKind::Hour => "hour",
        PartKind::Minute => "minute",
        PartKind::Second => "second",
        PartKind::DayPeriod => "dayPeriod",
        PartKind::TimeZoneName => "timeZoneName",
        _ => "other",
    }
}

/// The locale options of a row: the calendar as an option, or inside the
/// tag when the row says `tag:`.
fn options(row: &Row<'_>) -> LocaleOptions {
    let mut o = match row.calendar.strip_prefix("tag:") {
        Some(name) => LocaleOptions::new().locale(&format!("{}-u-ca-{name}", row.locale)),
        None => LocaleOptions::new()
            .locale(row.locale)
            .output_calendar(row.calendar.parse().expect("a calendar")),
    };
    if row.numbering != "-" {
        o = o.numbering_system(row.numbering.parse().expect("a numbering system"));
    }
    o
}

/// What xtime gives for one row.
fn render(row: &Row<'_>) -> String {
    let o = options(row);
    if row.kind == "I" {
        let (function, length) = row.arg.split_once(':').expect("function:length");
        let length = match length {
            "numeric" => MonthWidth::Numeric,
            "2-digit" => MonthWidth::TwoDigit,
            "narrow" => MonthWidth::Narrow,
            "short" => MonthWidth::Short,
            _ => MonthWidth::Long,
        };
        let list = if function == "months" {
            Info::months(length, &o)
        } else {
            Info::months_format(length, &o)
        };
        return list.join(&SEP.to_string());
    }
    let dt = DateTime::from_millis(row.ms)
        .unwrap()
        .set_zone(row.zone)
        .unwrap()
        .reconfigure(&o)
        .unwrap();
    match row.kind {
        "P" => dt.to_locale_string(preset(row.arg)),
        "T" => dt.to_format(row.arg),
        "R" => dt
            .to_locale_parts(preset(row.arg))
            .iter()
            .map(|FormatPart { kind, value, .. }| format!("{}={value}", part_kind(*kind)))
            .collect::<Vec<_>>()
            .join(&SEP.to_string()),
        "G" if row.arg == "monthShort" => dt.month_short(),
        "G" => dt.month_long(),
        other => panic!("unknown kind {other}"),
    }
}

/// `false` for a row this build cannot answer: a locale of the `locales`
/// feature, or a zone that needs the time zone database.
fn available(row: &Row<'_>) -> bool {
    (cfg!(feature = "locales") || row.locale.starts_with("en"))
        && (common::zones_available() || !row.zone.contains('/'))
}

fn describe(row: &Row<'_>) -> String {
    format!(
        "{} {} {} {} {} {} [{}]",
        row.kind, row.locale, row.calendar, row.numbering, row.zone, row.ms, row.arg
    )
}

#[test]
fn rows_that_match_luxon() {
    let _guard = common::zoned_ctx_utc();
    let mut bad = Vec::new();
    let mut checked = 0usize;
    for row in rows(VECTORS)
        .iter()
        .filter(|r| available(r) && r.xtime.is_none())
    {
        checked += 1;
        let got = render(row);
        if got != row.luxon {
            bad.push(format!(
                "{}: got {got:?}, Luxon gives {:?}",
                describe(row),
                row.luxon
            ));
        }
    }
    assert!(checked > 1000, "only {checked} rows");
    assert!(
        bad.is_empty(),
        "{} mismatch(es):\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn rows_that_differ_are_pinned() {
    let _guard = common::zoned_ctx_utc();
    let mut bad = Vec::new();
    for row in rows(VECTORS).iter().filter(|r| available(r)) {
        let Some(pinned) = row.xtime else { continue };
        assert_ne!(pinned, row.luxon, "a pinned difference equals Luxon");
        let got = render(row);
        if got != pinned {
            bad.push(format!(
                "{}: got {got:?}, pinned {pinned:?} (Luxon gives {:?})",
                describe(row),
                row.luxon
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

/// `(exact, all)` rows of a kind for calendars whose name passes `family`.
fn rate(all: &[Row<'_>], kind: &str, family: impl Fn(&str) -> bool) -> (usize, usize) {
    let of_kind: Vec<&Row<'_>> = all
        .iter()
        .filter(|r| r.kind == kind && family(r.calendar.trim_start_matches("tag:")))
        .collect();
    (
        of_kind.iter().filter(|r| r.xtime.is_none()).count(),
        of_kind.len(),
    )
}

#[cfg(feature = "locales")]
#[test]
fn match_rates() {
    let all = rows(VECTORS);
    let islamic = |name: &str| name.starts_with("islamic");
    let other = |name: &str| !name.starts_with("islamic");
    for (kind, label) in [
        ("P", "presets"),
        ("T", "token strings"),
        ("R", "parts"),
        ("I", "Info lists"),
        ("G", "month getters"),
    ] {
        let (exact, total) = rate(&all, kind, islamic);
        let (exact_other, total_other) = rate(&all, kind, other);
        println!(
            "calendars, {label}: Islamic {exact} of {total}, Buddhist and Minguo {exact_other} of {total_other} rows match Luxon"
        );
        // Measured when the vectors were made; see docs/plan/deviations.md.
        assert!(exact * 100 >= total * 97, "{label}: {exact} of {total}");
        assert!(
            exact_other * 100 >= total_other * 97,
            "{label}: {exact_other} of {total_other}"
        );
    }
}

/// Development tool: reads the output of `format_gen.mjs` from
/// `XTIME_CAL_IN`, writes it to `XTIME_CAL_OUT` with the difference
/// column, and prints the match rate.
#[test]
#[ignore = "development tool; needs XTIME_CAL_IN and XTIME_CAL_OUT"]
fn regenerate() {
    let _guard = common::zoned_ctx_utc();
    let input = std::fs::read_to_string(std::env::var("XTIME_CAL_IN").unwrap()).unwrap();
    let mut out = String::new();
    let (mut total, mut exact) = (0usize, 0usize);
    for row in rows(&input) {
        let got = render(&row);
        total += 1;
        let diff = if got == row.luxon {
            exact += 1;
            ""
        } else {
            got.as_str()
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.kind,
            row.locale,
            row.calendar,
            row.numbering,
            row.zone,
            row.ms,
            row.arg,
            row.luxon,
            diff
        ));
    }
    std::fs::write(std::env::var("XTIME_CAL_OUT").unwrap(), out).unwrap();
    println!("MATCH {exact} of {total}");
}
