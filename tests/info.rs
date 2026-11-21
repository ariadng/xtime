// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `Info`: zone checks, week queries, name lists and features (R 1.17,
//! R 6.2). `tests/info_vectors/luxon.tsv` holds the lists real Luxon master f427515
//! (ICU 78) returns for the built-in locales; it was produced at
//! development time with `tests/info_vectors/gen.mjs`.
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

#[macro_use]
mod common;

use xtime::{
    Calendar, ErrorKind, FixedOffsetZone, Info, Locale, LocaleOptions, MonthWidth, NumberingSystem,
    Settings, SettingsOverride, TextWidth, TimeZone, WeekSettings, Zone, ZoneKind,
};

fn loc(tag: &str) -> LocaleOptions {
    LocaleOptions::new().locale(tag)
}

fn month_width(name: &str) -> MonthWidth {
    match name {
        "numeric" => MonthWidth::Numeric,
        "2-digit" => MonthWidth::TwoDigit,
        "narrow" => MonthWidth::Narrow,
        "short" => MonthWidth::Short,
        "long" => MonthWidth::Long,
        other => panic!("unknown length {other:?}"),
    }
}

fn text_width(name: &str) -> TextWidth {
    match name {
        "narrow" => TextWidth::Narrow,
        "short" => TextWidth::Short,
        "long" => TextWidth::Long,
        other => panic!("unknown length {other:?}"),
    }
}

#[test]
fn luxon_vectors() {
    let _guard = common::zoned_ctx_utc();
    let mut ran = 0usize;
    let mut failures: Vec<String> = Vec::new();
    for line in include_str!("info_vectors/luxon.tsv").lines() {
        let cells: Vec<&str> = line.split('\t').collect();
        let [function, tag, numbering, length, expected @ ..] = &cells[..] else {
            panic!("malformed vector line: {line:?}");
        };
        if !Locale::is_available(tag) {
            continue;
        }
        let mut opts = loc(tag);
        match *numbering {
            "-" => {}
            "arab" => opts = opts.numbering_system(NumberingSystem::Arab),
            "hanidec" => opts = opts.numbering_system(NumberingSystem::Hanidec),
            other => panic!("unknown numbering system {other:?}"),
        }
        let numbers = |list: Vec<u8>| list.iter().map(u8::to_string).collect::<Vec<_>>();
        let actual: Vec<String> = match *function {
            "months" => Info::months(month_width(length), &opts),
            "monthsFormat" => Info::months_format(month_width(length), &opts),
            "weekdays" => Info::weekdays(text_width(length), &opts),
            "weekdaysFormat" => Info::weekdays_format(text_width(length), &opts),
            "eras" => Info::eras(text_width(length), &opts),
            "meridiems" => Info::meridiems(&opts),
            "startOfWeek" => numbers(vec![Info::get_start_of_week(&opts)]),
            "minimumDays" => numbers(vec![Info::get_minimum_days_in_first_week(&opts)]),
            "weekend" => numbers(Info::get_weekend_weekdays(&opts)),
            other => panic!("unknown function {other:?}"),
        };
        ran += 1;
        if actual != *expected {
            failures.push(format!(
                "{function} {tag} {numbering} {length}\n   luxon: {expected:?}\n   xtime: {actual:?}"
            ));
        }
    }
    assert!(ran >= 100, "only {ran} vectors ran");
    assert!(
        failures.is_empty(),
        "{} of {ran} vectors differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn english_lists() {
    let _guard = common::zoned_ctx_utc();
    let en = LocaleOptions::new();
    assert_eq!(
        Info::months(MonthWidth::Long, &en),
        [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December"
        ]
    );
    assert_eq!(
        Info::months(MonthWidth::Short, &en),
        [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"
        ]
    );
    assert_eq!(
        Info::months(MonthWidth::Narrow, &en),
        ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"]
    );
    assert_eq!(
        Info::months(MonthWidth::Numeric, &en),
        [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"
        ]
    );
    assert_eq!(
        Info::months(MonthWidth::TwoDigit, &en),
        [
            "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"
        ]
    );
    assert_eq!(
        Info::months_format(MonthWidth::Long, &en),
        Info::months(MonthWidth::Long, &en)
    );
    assert_eq!(
        Info::weekdays(TextWidth::Long, &en),
        [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday"
        ]
    );
    assert_eq!(
        Info::weekdays(TextWidth::Short, &en),
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    );
    assert_eq!(
        Info::weekdays(TextWidth::Narrow, &en),
        ["M", "T", "W", "T", "F", "S", "S"]
    );
    assert_eq!(
        Info::weekdays_format(TextWidth::Short, &en),
        Info::weekdays(TextWidth::Short, &en)
    );
    assert_eq!(Info::meridiems(&en), ["AM", "PM"]);
    assert_eq!(Info::eras(TextWidth::Short, &en), ["BC", "AD"]);
    assert_eq!(
        Info::eras(TextWidth::Long, &en),
        ["Before Christ", "Anno Domini"]
    );
    assert_eq!(Info::eras(TextWidth::Narrow, &en), ["B", "A"]);
}

#[test]
fn options() {
    let _guard = common::zoned_ctx_utc();
    // Numbering system: numbers change, names do not.
    let arab = loc("en-US").numbering_system(NumberingSystem::Arab);
    assert_eq!(Info::months(MonthWidth::Numeric, &arab)[9], "١٠");
    assert_eq!(Info::months(MonthWidth::TwoDigit, &arab)[0], "٠١");
    assert_eq!(Info::months(MonthWidth::Short, &arab)[0], "Jan");
    assert_eq!(Info::weekdays(TextWidth::Short, &arab)[0], "Mon");
    assert_eq!(Info::eras(TextWidth::Short, &arab), ["BC", "AD"]);
    // Output calendar: the calendars xtime has keep the Gregorian months
    // and `Info.eras` is always Gregorian (Luxon).
    for cal in [Calendar::Gregory, Calendar::Buddhist, Calendar::Roc] {
        let opts = loc("en-US").output_calendar(cal);
        assert_eq!(Info::months(MonthWidth::Long, &opts)[0], "January");
        assert_eq!(Info::months(MonthWidth::Numeric, &opts)[1], "2");
        assert_eq!(Info::eras(TextWidth::Short, &opts), ["BC", "AD"]);
    }
    // Explicit week settings win over the locale's.
    let iso = loc("en-US").week_settings(WeekSettings::ISO);
    assert_eq!(Info::get_start_of_week(&iso), 1);
    assert_eq!(Info::get_minimum_days_in_first_week(&iso), 4);
    assert_eq!(Info::get_weekend_weekdays(&iso), [6, 7]);
    let custom = loc("en-GB").week_settings(WeekSettings::new(6, 1, &[5, 6]).unwrap());
    assert_eq!(Info::get_start_of_week(&custom), 6);
    assert_eq!(Info::get_weekend_weekdays(&custom), [5, 6]);

    // R 2.5 values.
    assert_eq!(Info::get_start_of_week(&loc("en-US")), 7);
    assert_eq!(Info::get_minimum_days_in_first_week(&loc("en-US")), 1);
    assert_eq!(Info::get_weekend_weekdays(&loc("en-US")), [6, 7]);
    assert_eq!(Info::get_start_of_week(&loc("en-GB")), 1);
    assert_eq!(Info::get_minimum_days_in_first_week(&loc("en-GB")), 4);

    // Hostile tags fall back to en-US; nothing panics.
    let long = "x".repeat(5000);
    for tag in ["", "!!", "en_US", "\u{1f600}", long.as_str(), "zz-ZZ"] {
        let opts = loc(tag);
        assert_eq!(Info::months(MonthWidth::Long, &opts).len(), 12);
        assert_eq!(Info::weekdays(TextWidth::Long, &opts).len(), 7);
        assert_eq!(Info::meridiems(&opts).len(), 2);
        assert_eq!(Info::eras(TextWidth::Long, &opts).len(), 2);
        assert!((1..=7).contains(&Info::get_start_of_week(&opts)));
    }
    // A tag that asks for a calendar xtime does not have: the defaults.
    let hebrew = loc("en-u-ca-hebrew");
    assert_eq!(Info::months(MonthWidth::Long, &hebrew)[0], "January");
    // A calendar it has: the month names of that calendar.
    let islamic = loc("en-u-ca-islamic");
    assert_eq!(Info::months(MonthWidth::Long, &islamic)[0], "Muharram");
}

#[test]
fn settings_defaults_apply() {
    let _guard = Settings::scoped(
        SettingsOverride::builtin()
            .locale("en-GB")
            .numbering_system(NumberingSystem::Arab),
    );
    let none = LocaleOptions::new();
    assert_eq!(Info::get_start_of_week(&none), 1);
    assert_eq!(Info::months(MonthWidth::Numeric, &none)[0], "١");
    // An explicit option wins.
    assert_eq!(Info::get_start_of_week(&loc("en-US")), 7);
}

#[test]
fn localized_lists() {
    let _guard = common::zoned_ctx_utc();
    if Locale::is_available("fr") {
        // R 6.2.
        assert_eq!(
            Info::eras(TextWidth::Long, &loc("fr")),
            ["avant Jésus-Christ", "après Jésus-Christ"]
        );
        assert_eq!(Info::months(MonthWidth::Short, &loc("fr-CA"))[0], "janv.");
        assert_eq!(Info::weekdays(TextWidth::Short, &loc("fr-CA"))[0], "lun.");
    }
    if Locale::is_available("ru") {
        // Standalone and format forms differ.
        assert_eq!(Info::months(MonthWidth::Long, &loc("ru"))[0], "январь");
        assert_eq!(
            Info::months_format(MonthWidth::Long, &loc("ru"))[0],
            "января"
        );
    }
    if Locale::is_available("de") {
        assert_eq!(Info::meridiems(&loc("de")), ["AM", "PM"]);
    }
}

#[test]
fn features_and_lists() {
    let f = Info::features();
    assert!(f.relative);
    assert!(f.locale_week);
    assert_eq!(f.embedded_tzdb, cfg!(feature = "embedded-tzdb"));
    // `system_tzdb` depends on the machine; it only has to answer.
    let _ = f.system_tzdb;

    let locales = Info::available_locales();
    assert!(locales.iter().any(|t| t == "en-US"));
    assert!(locales.iter().any(|t| t == "en-GB"));

    let _guard = common::zoned_ctx_utc();
    let zones = Info::available_zones();
    assert!(zones.len() <= 2048);
    assert!(
        zones.windows(2).all(|w| w[0] < w[1]),
        "sorted, no duplicates"
    );
    if common::zones_available() {
        assert!(zones.iter().any(|z| z == "America/New_York"));
        assert!(zones.iter().any(|z| z == "Europe/Paris"));
        assert!(zones.iter().all(|z| Info::is_valid_iana_zone(z)));
    } else {
        assert!(zones.is_empty());
    }
}

#[test]
fn zones_without_data() {
    let _guard = common::zoned_ctx_utc();
    // R 6.2 and quirk 19: names are accepted on purpose.
    assert!(!Info::has_dst("utc").unwrap());
    assert!(!Info::has_dst("UTC+5").unwrap());
    assert!(!Info::has_dst(TimeZone::UTC).unwrap());
    assert!(!Info::has_dst(FixedOffsetZone::instance(-300).unwrap()).unwrap());
    common::assert_err_kind(Info::has_dst("Fantasia/Castle"), ErrorKind::UnsupportedZone);

    assert!(!Info::is_valid_iana_zone("Fantasia/Castle"));
    assert!(!Info::is_valid_iana_zone("UTC+5"));
    assert!(!Info::is_valid_iana_zone(""));
    assert!(!Info::is_valid_iana_zone("local"));
    assert!(!Info::is_valid_iana_zone("system"));
    assert!(!Info::is_valid_iana_zone("America/New_York "));
    assert!(!Info::is_valid_iana_zone("../../etc/passwd"));
    assert!(!Info::is_valid_iana_zone(&"A/".repeat(4000)));

    let utc = Info::normalize_zone("utc").unwrap();
    assert_eq!(
        (utc.kind(), utc.name()),
        (ZoneKind::Fixed, "UTC".to_string())
    );
    let gmt = Info::normalize_zone("gmt").unwrap();
    assert_eq!(gmt.name(), "UTC");
    let fixed = Info::normalize_zone("UTC+5:30").unwrap();
    assert_eq!(
        (fixed.kind(), fixed.name()),
        (ZoneKind::Fixed, "UTC+5:30".to_string())
    );
    assert_eq!(
        Info::normalize_zone("system").unwrap().kind(),
        ZoneKind::System
    );
    assert_eq!(
        Info::normalize_zone("local").unwrap().kind(),
        ZoneKind::System
    );
    assert_eq!(Info::normalize_zone("default").unwrap().name(), "UTC");
    assert_eq!(
        Info::normalize_zone(FixedOffsetZone::instance(60).unwrap())
            .unwrap()
            .name(),
        "UTC+1"
    );
    assert!(Info::normalize_zone(TimeZone::UTC).unwrap() == TimeZone::UTC);
    // Luxon returns an invalid zone for these.
    common::assert_err_kind(
        Info::normalize_zone("Fantasia/Castle"),
        ErrorKind::UnsupportedZone,
    );
    common::assert_err_kind(Info::normalize_zone("Z"), ErrorKind::UnsupportedZone);
}

#[test]
fn zones_with_data() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    // R 6.2: New York true, Tokyo false, UTC false.
    for (zone, dst) in [
        ("America/New_York", true),
        ("Asia/Tokyo", false),
        ("Europe/London", true),
        ("Australia/Sydney", true),
        ("Europe/Dublin", true),
        // June and December 2020 are both at +01:00.
        ("Africa/Casablanca", false),
        ("America/Sao_Paulo", false),
        ("Etc/GMT+5", false),
    ] {
        assert_eq!(Info::has_dst(zone).unwrap(), dst, "{zone}");
    }
    assert!(Info::has_dst(TimeZone::iana("Europe/Paris").unwrap()).unwrap());
    // The default zone of the scope is New York.
    assert!(Info::has_dst("default").unwrap());

    // Case-insensitive, like Luxon.
    for name in [
        "america/new_york",
        "America/New_York",
        "UTC",
        "utc",
        "Etc/GMT+5",
        "EST",
        "GMT",
        "Europe/Kyiv",
    ] {
        assert!(Info::is_valid_iana_zone(name), "{name}");
    }

    let ny = Info::normalize_zone("america/new_york").unwrap();
    assert_eq!(
        (ny.kind(), ny.name()),
        (ZoneKind::Iana, "America/New_York".to_string())
    );
    assert_eq!(
        Info::normalize_zone("default").unwrap().name(),
        "America/New_York"
    );
}

/// `has_dst` looks at the year of "now".
#[test]
fn has_dst_follows_the_clock() {
    zones_or_skip!();
    let at = |ms: i64, zone: &str| {
        let _guard = Settings::scoped(
            SettingsOverride::builtin()
                .now(ms)
                .tz_source(common::test_tz_source()),
        );
        Info::has_dst(zone).unwrap()
    };
    // Brazil dropped daylight saving time after the 2018/19 summer.
    let mid_2017 = 1_500_000_000_000;
    let mid_2020 = common::FIXED_NOW;
    assert!(at(mid_2017, "America/Sao_Paulo"));
    assert!(!at(mid_2020, "America/Sao_Paulo"));
    assert!(at(mid_2017, "America/New_York"));
}
