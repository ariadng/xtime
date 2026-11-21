// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Indonesian locale (`id`) against real Luxon.
//!
//! Data-driven: `tests/locale_vectors/id.tsv` holds what Luxon gives on
//! ICU 78.3 for the presets, token strings, parts, relative times,
//! `toHuman`, `Info` and the macro-token expansions in `id`, `id-ID` and
//! the old tag `in` (made by `tests/locale_vectors/id_gen.mjs`; see its
//! header for the layout). Every row must match. The spot checks below
//! repeat a few values so that they can be read here.
#![cfg(feature = "locales")]

#[macro_use]
mod common;

use xtime::{
    DateTime, Duration, DurationObject, DurationOptions, FormatOptions, HumanOptions, Info,
    ListStyle, Locale, LocaleOptions, MonthWidth, PartKind, RelativeOptions, RelativeStyle,
    TextWidth, UnitDisplay,
};

const VECTORS: &str = include_str!("locale_vectors/id.tsv");
const SEP: &str = "\u{1f}";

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

fn text_width(name: &str) -> TextWidth {
    match name {
        "narrow" => TextWidth::Narrow,
        "short" => TextWidth::Short,
        _ => TextWidth::Long,
    }
}

fn at(ms: i64, zone: &str, tag: &str) -> DateTime {
    DateTime::from_millis(ms)
        .unwrap()
        .set_zone(zone)
        .unwrap()
        .set_locale(tag)
}

fn info(tag: &str, arg: &str) -> String {
    let o = LocaleOptions::new().locale(tag);
    let (function, length) = arg.split_once(':').unwrap_or((arg, ""));
    let month_width = match length {
        "numeric" => MonthWidth::Numeric,
        "2-digit" => MonthWidth::TwoDigit,
        "narrow" => MonthWidth::Narrow,
        "short" => MonthWidth::Short,
        _ => MonthWidth::Long,
    };
    match function {
        "months" => Info::months(month_width, &o).join(SEP),
        "monthsFormat" => Info::months_format(month_width, &o).join(SEP),
        "weekdays" => Info::weekdays(text_width(length), &o).join(SEP),
        "weekdaysFormat" => Info::weekdays_format(text_width(length), &o).join(SEP),
        "eras" => Info::eras(text_width(length), &o).join(SEP),
        "meridiems" => Info::meridiems(&o).join(SEP),
        "startOfWeek" => Info::get_start_of_week(&o).to_string(),
        "minimumDays" => Info::get_minimum_days_in_first_week(&o).to_string(),
        "weekend" => Info::get_weekend_weekdays(&o)
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(SEP),
        other => panic!("unknown Info function {other}"),
    }
}

fn human(tag: &str, arg: &str) -> String {
    let mut cells = arg.split('|');
    let (spec, list, display) = (
        cells.next().unwrap(),
        cells.next().unwrap(),
        cells.next().unwrap(),
    );
    let mut obj = DurationObject::new();
    for pair in spec.split(',') {
        let (unit, value) = pair.split_once('=').unwrap();
        let value: f64 = value.parse().unwrap();
        match unit {
            "years" => obj.years = Some(value),
            "months" => obj.months = Some(value),
            "weeks" => obj.weeks = Some(value),
            "days" => obj.days = Some(value),
            "hours" => obj.hours = Some(value),
            "minutes" => obj.minutes = Some(value),
            "seconds" => obj.seconds = Some(value),
            "milliseconds" => obj.milliseconds = Some(value),
            other => panic!("unknown unit {other}"),
        }
    }
    let options = HumanOptions::new()
        .list_style(match list {
            "long" => ListStyle::Long,
            "short" => ListStyle::Short,
            _ => ListStyle::Narrow,
        })
        .unit_display(match display {
            "long" => UnitDisplay::Long,
            "short" => UnitDisplay::Short,
            _ => UnitDisplay::Narrow,
        });
    Duration::from_object_with(obj, &DurationOptions::new().locale(tag))
        .unwrap()
        .to_human_with(&options)
}

fn relative(dt: &DateTime, arg: &str, calendar: bool) -> String {
    let cells: Vec<&str> = arg.split('|').collect();
    let base = DateTime::from_millis(cells[0].parse().unwrap())
        .unwrap()
        .to_utc();
    let mut o = RelativeOptions::new().base(&base);
    let unit = if calendar { cells[1] } else { cells[2] };
    if unit != "-" {
        o = o.unit(unit.parse().unwrap());
    }
    if calendar {
        return dt.to_relative_calendar_with(&o).unwrap();
    }
    o = o.style(match cells[1] {
        "short" => RelativeStyle::Short,
        "narrow" => RelativeStyle::Narrow,
        _ => RelativeStyle::Long,
    });
    dt.to_relative_with(&o).unwrap()
}

#[test]
fn every_row_matches_luxon() {
    let _guard = common::zoned_ctx_utc();
    let mut bad = Vec::new();
    let mut checked = 0usize;
    for line in VECTORS.lines().filter(|l| !l.is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let (kind, tag, zone, ms, arg, want) = (
            cols[0],
            cols[1],
            cols[2],
            cols[3].parse::<i64>().unwrap(),
            cols[4],
            cols[5],
        );
        if zone.contains('/') && !common::zones_available() {
            continue;
        }
        let got = match kind {
            "P" => at(ms, zone, tag).to_locale_string(preset(arg)),
            "T" => at(ms, zone, tag).to_format(arg),
            "R" => at(ms, zone, tag)
                .to_locale_parts(preset(arg))
                .iter()
                .map(|p| format!("{}={}", part_kind(p.kind), p.value))
                .collect::<Vec<_>>()
                .join(SEP),
            "REL" => relative(&at(ms, zone, tag), arg, false),
            "CAL" => relative(&at(ms, zone, tag), arg, true),
            "HUM" => human(tag, arg),
            "INF" => info(tag, arg),
            "EXP" => DateTime::expand_format(arg, &LocaleOptions::new().locale(tag)),
            "PFO" => {
                DateTime::parse_format_for_opts(preset(arg), &LocaleOptions::new().locale(tag))
                    .unwrap_or_default()
            }
            other => panic!("unknown kind {other}"),
        };
        checked += 1;
        if got != want {
            bad.push(format!(
                "{kind} {tag} {zone} {ms} [{arg}]: got {got:?}, Luxon gives {want:?}"
            ));
        }
    }
    assert!(checked > 600, "only {checked} rows");
    assert!(
        bad.is_empty(),
        "{} of {checked} rows differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn the_locale_is_built_in_under_its_tags() {
    for tag in ["id", "id-ID", "ID", "in", "in-ID", "id-u-nu-latn"] {
        assert!(Locale::is_available(tag), "{tag}");
        assert_eq!(Locale::resolve(tag).data().tag, "id", "{tag}");
    }
    assert!(Info::available_locales().iter().any(|t| t == "id"));
    // A built-in tag cannot be registered over.
    let mut data = Locale::resolve("en-US").data().clone();
    for tag in ["id", "in", "id-ID"] {
        data.tag = tag.into();
        if tag != "id-ID" {
            assert!(Locale::register(data.clone()).is_err(), "{tag}");
        }
    }
}

#[test]
fn spot_checks() {
    let _guard = common::zoned_ctx_utc();
    // Intl.DateTimeFormat("id") and Luxon 3.7.2 on ICU 78.3.
    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54)
        .unwrap()
        .set_locale("id");
    assert_eq!(dt.to_locale_string(FormatOptions::DATE_SHORT), "6/8/2014");
    assert_eq!(dt.to_locale_string(FormatOptions::DATE_MED), "6 Agu 2014");
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATE_HUGE),
        "Rabu, 6 Agustus 2014"
    );
    assert_eq!(dt.to_locale_string(FormatOptions::TIME_SIMPLE), "13.07");
    assert_eq!(
        dt.to_locale_string(FormatOptions::TIME_WITH_SECONDS),
        "13.07.04"
    );
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATETIME_FULL),
        "6 Agustus 2014 pukul 13.07 UTC"
    );
    assert_eq!(dt.to_format("EEEE, d MMMM yyyy"), "Rabu, 6 Agustus 2014");
    assert_eq!(dt.month_long(), "Agustus");
    assert_eq!(dt.weekday_short(), "Rab");

    // Relative times.
    let base = DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap();
    let rel = |days: f64| {
        let d = base
            .plus(DurationObject::new().days(days))
            .unwrap()
            .set_locale("id");
        (
            d.to_relative_with(&RelativeOptions::new().base(&base))
                .unwrap(),
            d.to_relative_calendar_with(&RelativeOptions::new().base(&base))
                .unwrap(),
        )
    };
    assert_eq!(
        rel(-2.0),
        ("2 hari yang lalu".into(), "kemarin dulu".into())
    );
    assert_eq!(rel(-1.0), ("1 hari yang lalu".into(), "kemarin".into()));
    assert_eq!(rel(1.0), ("dalam 1 hari".into(), "besok".into()));
    assert_eq!(rel(2.0), ("dalam 2 hari".into(), "lusa".into()));
    assert_eq!(rel(0.0).1, "hari ini");

    // Durations: no plural forms, "." groups and "," is the decimal sign.
    let d = Duration::from_object_with(
        DurationObject::new().days(1).hours(5.5).minutes(6),
        &DurationOptions::new().locale("id"),
    )
    .unwrap();
    assert_eq!(d.to_human(), "1 hari, 5,5 jam, 6 menit");
    assert_eq!(
        d.to_human_with(&HumanOptions::new().list_style(ListStyle::Long)),
        "1 hari, 5,5 jam, dan 6 menit"
    );

    // Info: the week starts on Sunday in Indonesia.
    let id = LocaleOptions::new().locale("id");
    assert_eq!(Info::get_start_of_week(&id), 7);
    assert_eq!(Info::get_minimum_days_in_first_week(&id), 1);
    assert_eq!(Info::get_weekend_weekdays(&id), [6, 7]);
    assert_eq!(Info::months(MonthWidth::Long, &id)[7], "Agustus");
    assert_eq!(Info::weekdays(TextWidth::Long, &id)[6], "Minggu");
    assert_eq!(Info::meridiems(&id), ["AM", "PM"]);
    assert_eq!(Info::eras(TextWidth::Short, &id), ["SM", "M"]);
    assert_eq!(
        Info::eras(TextWidth::Long, &id),
        ["Sebelum Masehi", "Masehi"]
    );
    // The old tag `in` is the same locale, also for the week.
    let old = LocaleOptions::new().locale("in");
    assert_eq!(Info::get_start_of_week(&old), 7);
    assert_eq!(Info::months(MonthWidth::Short, &old)[7], "Agu");
}
