// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The gaps the missing-items check found (`docs/research/missing-items-coverage.md`):
//! options of `diff` and `Interval::to_duration`, the `-u-fw-` keyword,
//! the units of a `TokenParser`, and the documented deviations that the
//! check asked to be written down.
//!
//! The expected values are those of Luxon master f427515 on Node 22
//! (ICU 78.3), run for the same calls.

#[macro_use]
mod common;

use xtime::{
    ConversionAccuracy, ConversionMatrix, DateObject, DateTime, DateTimeOptions, DiffOptions,
    Duration, DurationObject, Info, Interval, LocaleOptions, NumberingSystem, Settings,
    SettingsOverride, TokenParser, Unit, WeekSettings,
};

fn utc(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8) -> DateTime {
    DateTime::utc(y, mo, d, h, mi, s, 0).unwrap()
}

/// A casual matrix whose hours have 50 minutes.
fn lessons() -> ConversionMatrix {
    ConversionMatrix::custom(
        ConversionAccuracy::Casual,
        &[
            (Unit::Hour, Unit::Minute, 50.0),
            (Unit::Hour, Unit::Second, 3000.0),
            (Unit::Hour, Unit::Millisecond, 3_000_000.0),
        ],
    )
    .unwrap()
}

// ----------------------------------------------------- 1.11: diff options

#[test]
fn diff_takes_the_locale_and_numbering_system_of_its_options() {
    let _guard = common::zoned_ctx_utc();
    let (a, b) = (utc(2017, 2, 13, 8, 0, 0), utc(2017, 2, 13, 10, 30, 0));
    // Without options: the locale of the value `diff` is called on.
    let fr = b.set_locale("fr").diff(&a, Unit::Hour).unwrap();
    assert_eq!((fr.locale(), fr.numbering_system()), ("fr", None));
    // Luxon: b.setLocale("fr").diff(a, "hours", {locale: "de", numberingSystem: "arab"})
    let opts = DiffOptions::new()
        .locale("de")
        .numbering_system(NumberingSystem::Arab);
    let d = b.set_locale("fr").diff_with(&a, Unit::Hour, &opts).unwrap();
    assert_eq!(
        (d.locale(), d.numbering_system()),
        ("de", Some(NumberingSystem::Arab))
    );
    assert_eq!(d.hours(), 2.5);
    // Only the numbering system: the locale stays the value's.
    let arab = DiffOptions::new().numbering_system(NumberingSystem::Arab);
    let d = b.diff_with(&a, Unit::Hour, &arab).unwrap();
    assert_eq!(d.locale(), "en-US");
    assert_eq!(d.to_human(), "٢٫٥ hours");
    // The value's own numbering system is kept when the options have none.
    let beng = b
        .reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Beng))
        .unwrap();
    let d = beng
        .diff_with(&a, Unit::Hour, &DiffOptions::new().locale("fr"))
        .unwrap();
    assert_eq!(
        (d.locale(), d.numbering_system()),
        ("fr", Some(NumberingSystem::Beng))
    );
    // A tag that asks for a calendar xtime does not have is refused when
    // it is given in the call.
    let bad = DiffOptions::new().locale("en-u-ca-hebrew");
    assert!(b.diff_with(&a, Unit::Hour, &bad).is_err());
    // An Islamic calendar in the tag is fine (and does nothing to a duration).
    let ok = DiffOptions::new().locale("en-u-ca-islamic");
    assert_eq!(b.diff_with(&a, Unit::Hour, &ok).unwrap().hours(), 2.5);
}

#[test]
fn diff_spreads_the_time_units_with_a_custom_matrix() {
    let _guard = common::zoned_ctx_utc();
    let a = utc(2017, 2, 13, 8, 0, 0);
    let b = utc(2017, 2, 13, 10, 30, 0);
    let c = utc(2017, 3, 15, 10, 45, 30);
    let opts = DiffOptions::new().matrix(lessons());
    let values = |d: &Duration| d.to_object();
    // Luxon: {"hours":3,"minutes":0}; without the matrix {"hours":2,"minutes":30}.
    let d = b.diff_with(&a, Unit::Hour | Unit::Minute, &opts).unwrap();
    assert_eq!(values(&d), DurationObject::new().hours(3).minutes(0));
    let plain = b.diff(&a, Unit::Hour | Unit::Minute).unwrap();
    assert_eq!(values(&plain), DurationObject::new().hours(2).minutes(30));
    // Luxon: {"months":1,"days":2,"hours":3,"minutes":15,"seconds":30}: the
    // calendar units are counted on the calendar, the rest with the matrix.
    let units = Unit::Month | Unit::Day | Unit::Hour | Unit::Minute | Unit::Second;
    let d = c.diff_with(&a, units, &opts).unwrap();
    assert_eq!(
        values(&d),
        DurationObject::new()
            .months(1)
            .days(2)
            .hours(3)
            .minutes(15)
            .seconds(30)
    );
    // Luxon: {"days":30,"hours":3.31}
    let d = c.diff_with(&a, Unit::Day | Unit::Hour, &opts).unwrap();
    assert_eq!(values(&d), DurationObject::new().days(30).hours(3.31));
    // Luxon: {"hours":-867,"minutes":-15.5}
    let d = a.diff_with(&c, Unit::Hour | Unit::Minute, &opts).unwrap();
    assert_eq!(values(&d), DurationObject::new().hours(-867).minutes(-15.5));
    // The result keeps the matrix: a later shift uses it too.
    let d = b.diff_with(&a, Unit::Hour, &opts).unwrap();
    assert_eq!(d.hours(), 3.0);
    assert_eq!(d.shift_to(Unit::Minute).minutes(), 150.0);
}

#[test]
fn diff_now_and_interval_to_duration_take_the_same_options() {
    let _guard = Settings::scoped(SettingsOverride::builtin().now(0).zone("utc").unwrap());
    let opts = DiffOptions::new()
        .locale("de")
        .numbering_system(NumberingSystem::Arab)
        .conversion_accuracy(ConversionAccuracy::Longterm);
    let dt = DateTime::utc_ymd(1970, 1, 3).unwrap();
    let d = dt.diff_now_with(Unit::Day, &opts).unwrap();
    assert_eq!(d.days(), 2.0);
    assert_eq!(
        (d.locale(), d.numbering_system(), d.conversion_accuracy()),
        (
            "de",
            Some(NumberingSystem::Arab),
            ConversionAccuracy::Longterm
        )
    );
    assert_eq!(dt.diff_now(Unit::Day).unwrap().locale(), "en-US");

    // Luxon: i.toDuration("hours", {locale: "de", numberingSystem: "arab",
    // conversionAccuracy: "longterm"}) is de, arab, longterm, 722.7583333333333.
    let a = utc(2017, 2, 13, 8, 0, 0);
    let c = utc(2017, 3, 15, 10, 45, 30);
    let i = Interval::from_date_times(&a, &c).unwrap();
    let d = i.to_duration_with(Unit::Hour, &opts).unwrap();
    assert_eq!(d.hours(), 722.758_333_333_333_3);
    assert_eq!(
        (d.locale(), d.numbering_system(), d.conversion_accuracy()),
        (
            "de",
            Some(NumberingSystem::Arab),
            ConversionAccuracy::Longterm
        )
    );
    // Luxon: i.toDuration(["hours", "minutes"], {matrix}) is {hours: 867, minutes: 15.5}.
    let d = i
        .to_duration_with(
            Unit::Hour | Unit::Minute,
            &DiffOptions::new().matrix(lessons()),
        )
        .unwrap();
    assert_eq!(
        d.to_object(),
        DurationObject::new().hours(867).minutes(15.5)
    );
    // Without options it is `to_duration`.
    assert_eq!(
        i.to_duration_with(Unit::Hour, &DiffOptions::new())
            .unwrap()
            .to_object(),
        i.to_duration(Unit::Hour).unwrap().to_object()
    );
}

// ------------------------------------------------- 4.14: the fw keyword

#[test]
fn the_fw_keyword_sets_the_first_day_of_the_week() {
    let _guard = common::zoned_ctx_utc();
    // Luxon: Info.getStartOfWeek, getMinimumDaysInFirstWeek and
    // getWeekendWeekdays, and localWeekday / localWeekNumber of
    // Sunday 2021-01-03.
    let sunday = DateTime::utc_ymd(2021, 1, 3).unwrap();
    for (tag, first, minimal, local_weekday, local_week) in [
        ("en-US-u-fw-mon", 1, 1, 7, 1),
        ("en-US-u-fw-fri", 5, 1, 3, 1),
        ("en-US-u-fw-sun", 7, 1, 1, 2),
        ("en-US-u-fw-thu", 4, 1, 4, 1),
        ("de-u-fw-sat", 6, 4, 2, 1),
        ("en-GB-u-fw-tue-nu-arab", 2, 4, 6, 1),
        ("fr-u-ca-buddhist-fw-wed", 3, 4, 5, 1),
        // An unknown day is ignored.
        ("en-US-u-fw-xyz", 7, 1, 1, 2),
        // No keyword: the region decides, as before.
        ("en-US", 7, 1, 1, 2),
        ("en-US-u-nu-arab", 7, 1, 1, 2),
    ] {
        let o = LocaleOptions::new().locale(tag);
        assert_eq!(Info::get_start_of_week(&o), first, "{tag}");
        assert_eq!(Info::get_minimum_days_in_first_week(&o), minimal, "{tag}");
        assert_eq!(Info::get_weekend_weekdays(&o), [6, 7], "{tag}");
        let dt = sunday.set_locale(tag);
        assert_eq!(dt.local_weekday(), local_weekday, "{tag}");
        assert_eq!(dt.local_week_number(), local_week, "{tag}");
    }
    // The keyword is read in any letter case, like the rest of the tag
    // (deviation M-7: Luxon looks for a lower-case `-u-` only, so there
    // `en-US-U-nu-arab` prints `Wednesday 15 July 2020`).
    let upper = LocaleOptions::new().locale("EN-us-U-FW-MON");
    assert_eq!(Info::get_start_of_week(&upper), 1);
    let digits = DateTime::from_iso_with(
        "2020-07-15T12:00:00Z",
        &DateTimeOptions::new().locale("en-US-U-nu-arab"),
    )
    .unwrap();
    assert_eq!(
        digits.to_format("cccc d LLLL yyyy"),
        "Wednesday ١٥ July ٢٠٢٠"
    );
    // Explicit week settings win over the keyword.
    let explicit = LocaleOptions::new()
        .locale("en-US-u-fw-mon")
        .week_settings(WeekSettings::new(3, 2, &[1]).unwrap());
    assert_eq!(Info::get_start_of_week(&explicit), 3);
    // The default locale of the settings carries it as well.
    let _fw = Settings::scoped(SettingsOverride::new().locale("en-US-u-fw-fri"));
    assert_eq!(Info::get_start_of_week(&LocaleOptions::new()), 5);
}

// ----------------------------------------------- 5.1: TokenParser units

#[test]
fn a_token_parser_lists_its_units() {
    // Luxon: DateTime.buildFormatParser("d/M 'at' HH").units, as
    // [token.val, token.literal, regex].
    let parser = TokenParser::new("d/M 'at' HH", &LocaleOptions::new()).unwrap();
    let units = parser.units();
    let shape: Vec<(&str, bool, &str)> = units
        .iter()
        .map(|u| (u.token.val.as_str(), u.token.literal, u.pattern))
        .collect();
    assert_eq!(
        shape,
        [
            ("d", false, r"\d{1,2}"),
            // JavaScript prints this source as `\/`; it is the same pattern.
            ("/", false, "/"),
            ("M", false, r"\d{1,2}"),
            (" ", true, r"\ "),
            ("at", true, "at"),
            (" ", true, r"\ "),
            ("HH", false, r"\d{2}"),
        ]
    );
    // What the format can set: the keys of `Explain::matches`.
    let keys: Vec<char> = units.iter().filter_map(|u| u.key).collect();
    assert_eq!(keys, ['d', 'M', 'H']);
    let explain =
        DateTime::from_format_explain("6/8 at 13", "d/M 'at' HH", &DateTimeOptions::new());
    let matched: Vec<char> = explain.matches.iter().map(|(key, _)| *key).collect();
    assert_eq!(matched, keys);
    // One unit per token, and the pattern is the units joined.
    assert_eq!(units.len(), parser.tokens().len());
    let joined: String = units.iter().map(|u| format!("({})", u.pattern)).collect();
    assert_eq!(parser.pattern(), format!("^{joined}$"));
    // A macro token is expanded first.
    let macro_parser = TokenParser::new("D", &LocaleOptions::new()).unwrap();
    let keys: String = macro_parser.units().iter().filter_map(|u| u.key).collect();
    assert_eq!(keys, "Mdy");
    assert!(
        TokenParser::new("", &LocaleOptions::new())
            .unwrap()
            .units()
            .is_empty()
    );
}

// ------------------------------------- 1.1: whole-millisecond timestamps

#[test]
fn timestamps_are_whole_milliseconds() {
    let _guard = common::zoned_ctx_utc();
    // Luxon keeps 1000.5 ms; xtime cuts the fraction (documented deviation).
    assert_eq!(DateTime::from_seconds(1.0005).unwrap().to_millis(), 1000);
    assert_eq!(DateTime::from_seconds(-1.9999).unwrap().to_millis(), -1999);
    let base = DateTime::from_millis(1_577_836_800_000).unwrap();
    let plus = |ms: f64| {
        base.plus(DurationObject::new().milliseconds(ms))
            .unwrap()
            .to_millis()
            - base.to_millis()
    };
    assert_eq!([plus(0.5), plus(1.5), plus(2.7), plus(-0.5)], [0, 1, 2, -1]);
}

// --------------------------- Other notes: typed integers in `set`

#[test]
fn set_takes_whole_numbers() {
    let _guard = common::zoned_ctx_utc();
    // Luxon truncates `set({day: 1.5})` to the 1st. The fields of
    // `DateObject` are integers, so the fraction cannot be written: the
    // caller rounds, in the direction it wants.
    let dt = DateTime::utc_ymd(2020, 7, 15).unwrap();
    let day = 1.5_f64;
    let set = dt.set(DateObject::new().day(day.trunc() as i64)).unwrap();
    assert_eq!(set.day(), 1);
}
