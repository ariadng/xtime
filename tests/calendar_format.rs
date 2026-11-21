// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Formatting in the Islamic, Buddhist and Minguo output calendars against
//! real Luxon.
//!
//! Data-driven: `tests/calendar_vectors/format.tsv` holds what Luxon 3.7.2
//! gives on ICU 78.3 for `toLocaleString` with the 22 presets, `toFormat`
//! token strings, `toLocaleParts`, `Info.months` / `Info.monthsFormat`,
//! the `monthShort` / `monthLong` getters and `Interval#toLocaleString`, in
//! every shipped locale and each of the seven calendars, with and without
//! a numbering system (made by `tests/calendar_vectors/format_gen.mjs`;
//! see its header for the layout). The last column is what xtime gives
//! where that differs.
//!
//! - [`rows_that_match_luxon`] asserts every row without a difference.
//! - [`rows_that_differ_are_pinned`] asserts every row with one. When the
//!   vectors were made that was 5 of 11 352 rows, all of them Russian
//!   ranges whose two ends are printed in full: `formatRange` puts a
//!   narrow no-break space before `г.` there, xtime the plain space of a
//!   single date (`tests/format_differences.rs`,
//!   `calendar_ranges_in_full_keep_plain_spaces`).
//! - [`match_rates`] prints the share of exact rows per kind and guards
//!   it: presets, token strings, parts, Info lists and getters are exact.

#[macro_use]
mod common;

use xtime::{
    Calendar, DateTime, FormatOptions, FormatPart, Info, Interval, Locale, LocaleOptions,
    MonthWidth, NumberingSystem, PartKind,
};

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
        "V" => {
            let (name, end) = row.arg.split_once('|').expect("preset|end");
            let end = DateTime::from_millis(end.parse().expect("milliseconds"))
                .unwrap()
                .to_utc();
            let text = Interval::from_date_times(&dt, &end)
                .unwrap()
                .to_locale_string(preset(name));
            // The vectors write the special spaces as escapes.
            text.chars()
                .map(|c| match c {
                    '\u{2009}' | '\u{202f}' | '\u{a0}' => format!("\\u{{{:x}}}", u32::from(c)),
                    c => c.to_string(),
                })
                .collect()
        }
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
#[cfg(feature = "locales")]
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
        ("V", "ranges"),
    ] {
        let (exact, total) = rate(&all, kind, islamic);
        let (exact_other, total_other) = rate(&all, kind, other);
        println!(
            "calendars, {label}: Islamic {exact} of {total}, Buddhist and Minguo {exact_other} of {total_other} rows match Luxon"
        );
        // Measured when the vectors were made; see docs/plan/deviations.md.
        // Ranges are a model of `formatRange` (as for the Gregorian
        // calendar); everything else is exact.
        let floor = if kind == "V" { 90 } else { 100 };
        assert!(exact * 100 >= total * floor, "{label}: {exact} of {total}");
        assert!(
            exact_other * 100 >= total_other * floor,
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

// ---------------------------------------------------------------------
// Spot checks: values of Luxon on ICU 78.3, written out so that they can
// be read here.

fn sample() -> DateTime {
    DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap()
}

fn with(dt: &DateTime, locale: &str, calendar: Calendar) -> DateTime {
    dt.reconfigure(
        &LocaleOptions::new()
            .locale(locale)
            .output_calendar(calendar),
    )
    .unwrap()
}

#[test]
fn the_five_islamic_calendars_in_english() {
    let _guard = common::zoned_ctx_utc();
    let dt = sample();
    let med = |cal| with(&dt, "en-US", cal).to_locale_string(FormatOptions::DATE_MED);
    // Intl.DateTimeFormat("en-US-u-ca-…", DATE_MED) for 2014-08-06.
    assert_eq!(med(Calendar::Islamic), "Shaw. 11, 1435 AH");
    assert_eq!(med(Calendar::IslamicRgsa), "Shaw. 11, 1435 AH");
    assert_eq!(med(Calendar::IslamicUmalqura), "Shaw. 10, 1435 AH");
    assert_eq!(med(Calendar::IslamicTbla), "Shaw. 10, 1435 AH");
    assert_eq!(med(Calendar::IslamicCivil), "Shaw. 9, 1435 AH");
    let civil = with(&dt, "en-US", Calendar::IslamicCivil);
    // The date tokens follow the calendar; ordinal, quarter and the week
    // tokens stay Gregorian, as in Luxon.
    assert_eq!(
        civil.to_format("yyyy-MM-dd | y M d | LLL LLLL | G GG GGGGG | o q W kkkk E"),
        "1435-10-09 | 1435 10 9 | Shaw. Shawwal | AH Anno Hegirae AH | 218 3 32 2014 3"
    );
    // The fields of the value stay Gregorian too.
    assert_eq!((civil.year(), civil.month(), civil.day()), (2014, 8, 6));
    assert_eq!(civil.output_calendar(), Some(Calendar::IslamicCivil));
    // Luxon's getters index the calendar's month list with the Gregorian
    // month number: the eighth name for August.
    assert_eq!(civil.month_long(), "Shaʻban");
    assert_eq!(civil.month_short(), "Sha.");
    assert_eq!(civil.weekday_long(), "Wednesday");
}

#[test]
fn islamic_calendars_in_other_locales_and_numbering_systems() {
    let _guard = common::zoned_ctx_utc();
    if !cfg!(feature = "locales") {
        return;
    }
    let dt = sample();
    assert_eq!(
        with(&dt, "id", Calendar::IslamicCivil).to_locale_string(FormatOptions::DATE_HUGE),
        "Rabu, 9 Syawal 1435 H"
    );
    assert_eq!(
        with(&dt, "id", Calendar::IslamicUmalqura).to_locale_string(FormatOptions::DATETIME_FULL),
        "10 Syawal 1435 H pukul 13.07 UTC"
    );
    assert_eq!(
        with(&dt, "fr", Calendar::IslamicTbla).to_locale_string(FormatOptions::DATE_SHORT),
        "10/10/1435 H"
    );
    assert_eq!(
        with(&dt, "ja", Calendar::Islamic).to_locale_string(FormatOptions::DATE_FULL),
        "AH1435年10月11日"
    );
    // A numbering system together with the calendar, as options and
    // inside the tag.
    let arab = dt
        .reconfigure(
            &LocaleOptions::new()
                .output_calendar(Calendar::IslamicUmalqura)
                .numbering_system(NumberingSystem::Arab),
        )
        .unwrap();
    assert_eq!(
        arab.to_locale_string(FormatOptions::DATE_FULL),
        "Shawwal ١٠, ١٤٣٥ AH"
    );
    let tagged = dt.set_locale("en-US-u-ca-islamic-umalqura-nu-arab");
    assert_eq!(tagged.output_calendar(), Some(Calendar::IslamicUmalqura));
    assert_eq!(tagged.to_format("d MMMM y G"), "١٠ Shawwal ١٤٣٥ AH");
    // The old identifier.
    assert_eq!(
        dt.set_locale("en-u-ca-islamicc").output_calendar(),
        Some(Calendar::IslamicCivil)
    );
}

#[test]
fn years_before_the_hijra_and_the_limits_of_the_range() {
    let _guard = common::zoned_ctx_utc();
    let early = DateTime::utc_ymd(600, 1, 1).unwrap();
    let civil = with(&early, "en-US", Calendar::IslamicCivil);
    // One era: the years count down through zero.
    assert_eq!(
        civil.to_locale_string(FormatOptions::DATE_FULL),
        "Shawwal 6, -23 AH"
    );
    assert_eq!(civil.to_format("y yy G"), "-23 -23 AH");
    let at = |ms: i64, cal| with(&DateTime::from_millis(ms).unwrap().to_utc(), "en-US", cal);
    let (first, last) = (-8_640_000_000_000_000, 8_640_000_000_000_000);
    assert_eq!(
        at(last, Calendar::Islamic).to_locale_string(FormatOptions::DATE_FULL),
        "Safar 1, 283583 AH"
    );
    assert_eq!(
        at(first, Calendar::IslamicRgsa).to_locale_string(FormatOptions::DATE_FULL),
        "Rajab 16, -280804 AH"
    );
    assert_eq!(
        at(last, Calendar::IslamicUmalqura).to_locale_string(FormatOptions::DATE_FULL),
        "Jumada I 23, 283583 AH"
    );
    assert_eq!(
        at(first, Calendar::IslamicTbla).to_locale_string(FormatOptions::DATE_SHORT),
        "3/23/-280804 AH"
    );
    // The Buddhist and Minguo calendars are Julian before 15 October 1582.
    assert_eq!(
        at(first, Calendar::Buddhist).to_locale_string(FormatOptions::DATE_SHORT),
        "11/20/-271273 BE"
    );
    assert_eq!(
        at(last, Calendar::Roc).to_locale_string(FormatOptions::DATE_SHORT),
        "9/13/273849 Minguo"
    );
}

#[test]
fn formatting_never_panics_at_the_limits() {
    let _guard = common::zoned_ctx_utc();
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
    let locales: &[&str] = if cfg!(feature = "locales") {
        &[
            "en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id", "tlh",
        ]
    } else {
        &["en-US", "en-GB", "tlh"]
    };
    let limit = 8_640_000_000_000_000_i64;
    let day = 86_400_000_i64;
    let instants = [
        -limit,
        -limit + 1,
        -limit + day,
        -42_521_587_200_000 - day,
        -42_521_587_200_000,
        -12_219_292_800_000 - 1,
        -12_219_292_800_000,
        -1,
        0,
        limit - day,
        limit - 1,
        limit,
    ];
    let presets = [
        FormatOptions::DATE_SHORT,
        FormatOptions::DATE_HUGE,
        FormatOptions::DATETIME_FULL_WITH_SECONDS,
        FormatOptions::DATETIME_HUGE_WITH_SECONDS,
        FormatOptions::new(),
    ];
    for cal in calendars {
        for locale in locales {
            for zone in ["utc", "UTC+14", "UTC-12"] {
                for ms in instants {
                    let dt = with(
                        &DateTime::from_millis(ms).unwrap().set_zone(zone).unwrap(),
                        locale,
                        cal,
                    );
                    for preset in presets {
                        assert!(!dt.to_locale_string(preset).is_empty());
                        assert!(!dt.to_locale_parts(preset).is_empty());
                    }
                    assert!(
                        !dt.to_format("y yy yyyy M MM MMM MMMM L LL LLL d dd G GG GGGGG D DDDD ff")
                            .is_empty()
                    );
                    let _ = (dt.month_long(), dt.month_short(), dt.weekday_long());
                    let other = with(&DateTime::from_millis(0).unwrap().to_utc(), locale, cal);
                    let (a, b) = if ms < 0 { (&dt, &other) } else { (&other, &dt) };
                    if let Ok(interval) = Interval::from_date_times(a, b) {
                        assert!(
                            !interval
                                .to_locale_string(FormatOptions::DATE_MED)
                                .is_empty()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn ranges_use_the_fields_of_the_calendar() {
    let _guard = common::zoned_ctx_utc();
    let start = with(&sample(), "en-US", Calendar::IslamicCivil);
    let range = |end: DateTime, preset| {
        Interval::from_date_times(&start, &end)
            .unwrap()
            .to_locale_string(preset)
    };
    let plus = |o: xtime::DurationObject| sample().plus(o).unwrap();
    let days = |n: i32| plus(xtime::DurationObject::new().days(n));
    // Intl.DateTimeFormat#formatRange through Luxon's Interval#toLocaleString.
    assert_eq!(
        range(days(3), FormatOptions::DATE_MED),
        "Shaw. 9\u{2009}–\u{2009}12, 1435 AH"
    );
    // 25 days later is another Islamic month (and the same Gregorian one
    // would not be: 6 to 31 August).
    assert_eq!(
        range(days(25), FormatOptions::DATE_MED),
        "Shaw. 9\u{2009}–\u{2009}Dhuʻl-Q. 5, 1435 AH"
    );
    assert_eq!(
        range(
            plus(xtime::DurationObject::new().months(4)),
            FormatOptions::DATE_FULL
        ),
        "Shawwal 9, 1435\u{2009}–\u{2009}Safar 13, 1436 AH"
    );
    assert_eq!(
        range(
            plus(xtime::DurationObject::new().hours(3)),
            FormatOptions::DATETIME_MED
        ),
        "Shaw. 9, 1435 AH, 1:07\u{2009}–\u{2009}4:07\u{202f}PM"
    );
    assert_eq!(
        range(days(3), FormatOptions::DATE_SHORT),
        "10/9/1435\u{2009}–\u{2009}10/12/1435 AH"
    );
    if cfg!(feature = "locales") {
        let id = with(&sample(), "id", Calendar::IslamicUmalqura);
        assert_eq!(
            Interval::from_date_times(&id, &days(3))
                .unwrap()
                .to_locale_string(FormatOptions::DATE_FULL),
            "10\u{2009}–\u{2009}13 Syawal 1435 H"
        );
        let fr = with(&sample(), "fr", Calendar::Buddhist);
        assert_eq!(
            Interval::from_date_times(&fr, &days(3))
                .unwrap()
                .to_locale_string(FormatOptions::DATE_FULL),
            "6–9\u{a0}août\u{a0}2557\u{a0}E. B."
        );
    }
}

#[test]
fn info_and_the_parse_helpers_with_a_calendar() {
    let _guard = common::zoned_ctx_utc();
    let tagged = LocaleOptions::new().locale("en-u-ca-islamic-civil");
    let option = LocaleOptions::new()
        .locale("en-US")
        .output_calendar(Calendar::Islamic);
    assert_eq!(
        Info::months(MonthWidth::Short, &tagged),
        [
            "Muh.",
            "Saf.",
            "Rab. I",
            "Rab. II",
            "Jum. I",
            "Jum. II",
            "Raj.",
            "Sha.",
            "Ram.",
            "Shaw.",
            "Dhuʻl-Q.",
            "Dhuʻl-H."
        ]
    );
    assert_eq!(Info::months(MonthWidth::Long, &option)[8], "Ramadan");
    // A calendar in the tag also gives its eras; the option does not
    // (Luxon's `Info.eras` has no `outputCalendar`).
    assert_eq!(
        Info::eras(xtime::TextWidth::Long, &tagged),
        ["Anno Hegirae", "Anno Hegirae"]
    );
    assert_eq!(Info::eras(xtime::TextWidth::Short, &option), ["BC", "AD"]);
    let roc = LocaleOptions::new().locale("en-u-ca-roc");
    assert_eq!(
        Info::eras(xtime::TextWidth::Short, &roc),
        ["B.R.O.C.", "Minguo"]
    );
    // An era cannot be parsed, so Luxon leaves the macro token as it is
    // and `parseFormatForOpts` drops the era.
    assert_eq!(DateTime::expand_format("D", &option), "D");
    assert_eq!(
        DateTime::parse_format_for_opts(FormatOptions::DATE_FULL, &option).as_deref(),
        Some("MMMM d, yyyyy ")
    );
    if cfg!(feature = "locales") {
        let id = LocaleOptions::new()
            .locale("id")
            .output_calendar(Calendar::Islamic);
        assert_eq!(
            Info::months(MonthWidth::Long, &id),
            [
                "Muharam",
                "Safar",
                "Rabiulawal",
                "Rabiulakhir",
                "Jumadilawal",
                "Jumadilakhir",
                "Rajab",
                "Syakban",
                "Ramadan",
                "Syawal",
                "Zulkaidah",
                "Zulhijah"
            ]
        );
    }
}

#[test]
fn a_registered_locale_without_calendar_tables() {
    let _guard = common::zoned_ctx_utc();
    // The English names of the calendar, the locale's own Gregorian
    // patterns, and the era after the year.
    let mut data = Locale::resolve("en-GB").data().clone();
    data.tag = "tlc".into();
    data.calendars.islamic = None;
    data.calendars.buddhist = None;
    data.calendars.roc = None;
    Locale::register(data).unwrap();
    let dt = with(&sample(), "tlc", Calendar::IslamicCivil);
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATE_FULL),
        "9 Shawwal 1435 AH"
    );
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATE_SHORT),
        "09/10/1435 AH"
    );
    assert_eq!(dt.to_format("d MMM y G"), "9 Shaw. 1435 AH");
    let buddhist = with(&sample(), "tlc", Calendar::Buddhist);
    assert_eq!(
        buddhist.to_locale_string(FormatOptions::DATE_FULL),
        "6 August 2557 BE"
    );
    // Its own tables are used when it has them.
    let mut data = Locale::resolve("en-GB").data().clone();
    data.tag = "tld".into();
    let mut islamic = data.calendars.islamic.clone().unwrap().into_owned();
    islamic.months.format.long[9] = "Tenth".into();
    islamic.eras[0][1] = "A.H.".into();
    data.calendars.islamic = Some(std::borrow::Cow::Owned(islamic));
    Locale::register(data).unwrap();
    let dt = with(&sample(), "tld", Calendar::IslamicCivil);
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATE_FULL),
        "9 Tenth 1435 A.H."
    );
}
