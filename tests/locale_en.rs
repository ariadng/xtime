// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `en-US` and `en-GB` locale data against the values of the research
//! report (real Luxon master f427515 on ICU 78).
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

mod locale_support;

use locale_support::{ONE_DIGIT, PRESETS, R_5_13, human, list, preset, relative, unit};
use xtime::{HourCycle, Locale, LocaleData, NumberingSystem, PluralRule};

fn en_us() -> LocaleData {
    Locale::resolve("en-US").data().clone()
}

fn en_gb() -> LocaleData {
    Locale::resolve("en-GB").data().clone()
}

fn joined(names: &[std::borrow::Cow<'static, str>]) -> String {
    names.join(" ")
}

#[test]
fn en_us_names() {
    // R§5.13, English tables.
    let d = en_us();
    assert_eq!(d.tag, "en-US");
    for months in [&d.months.format, &d.months.standalone] {
        assert_eq!(
            joined(&months.long),
            "January February March April May June July August September October November December"
        );
        assert_eq!(
            joined(&months.short),
            "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec"
        );
        assert_eq!(joined(&months.narrow), "J F M A M J J A S O N D");
    }
    for weekdays in [&d.weekdays.format, &d.weekdays.standalone] {
        assert_eq!(
            joined(&weekdays.long),
            "Monday Tuesday Wednesday Thursday Friday Saturday Sunday"
        );
        assert_eq!(joined(&weekdays.short), "Mon Tue Wed Thu Fri Sat Sun");
        assert_eq!(joined(&weekdays.narrow), "M T W T F S S");
    }
    assert_eq!(joined(&d.meridiems), "AM PM");
    assert_eq!(joined(&d.eras[0]), "BC AD");
    assert_eq!(joined(&d.eras[1]), "Before Christ Anno Domini");
    assert_eq!(joined(&d.eras[2]), "B A");
}

#[test]
fn en_us_settings() {
    let d = en_us();
    // R§2.5: firstDay 7, minimalDays 1, weekend [6, 7].
    assert_eq!(
        (d.week.first_day(), d.week.minimal_days(), d.week.weekend()),
        (7, 1, vec![6, 7])
    );
    assert_eq!(d.numbering, NumberingSystem::Latn);
    assert_eq!(d.hour_cycle, HourCycle::H12);
    assert_eq!(d.decimal_separator, '.');
    assert_eq!(d.group_separator, ",");
    assert_eq!(d.min_grouping_digits, 1);
    assert!(matches!(d.plural, PluralRule::OneOther));
    // "en" is en-US.
    assert_eq!(Locale::resolve("en").data().tag, "en-US");
}

#[test]
fn en_us_presets_match_r_5_13() {
    let d = en_us();
    let want = [
        ("DATE_SHORT", "10/14/1983"),
        ("DATE_MED", "Oct 14, 1983"),
        ("DATE_MED_WITH_WEEKDAY", "Fri, Oct 14, 1983"),
        ("DATE_FULL", "October 14, 1983"),
        ("DATE_HUGE", "Friday, October 14, 1983"),
        ("TIME_SIMPLE", "1:30 PM"),
        ("TIME_WITH_SECONDS", "1:30:23 PM"),
        ("TIME_WITH_SHORT_OFFSET", "1:30:23 PM EDT"),
        ("TIME_WITH_LONG_OFFSET", "1:30:23 PM Eastern Daylight Time"),
        ("TIME_24_SIMPLE", "13:30"),
        ("TIME_24_WITH_SECONDS", "13:30:23"),
        ("TIME_24_WITH_SHORT_OFFSET", "13:30:23 EDT"),
        ("TIME_24_WITH_LONG_OFFSET", "13:30:23 Eastern Daylight Time"),
        ("DATETIME_SHORT", "10/14/1983, 1:30 PM"),
        ("DATETIME_SHORT_WITH_SECONDS", "10/14/1983, 1:30:23 PM"),
        ("DATETIME_MED", "Oct 14, 1983, 1:30 PM"),
        ("DATETIME_MED_WITH_SECONDS", "Oct 14, 1983, 1:30:23 PM"),
        ("DATETIME_MED_WITH_WEEKDAY", "Fri, Oct 14, 1983, 1:30 PM"),
        ("DATETIME_FULL", "October 14, 1983 at 1:30 PM EDT"),
        (
            "DATETIME_FULL_WITH_SECONDS",
            "October 14, 1983 at 1:30:23 PM EDT",
        ),
        (
            "DATETIME_HUGE",
            "Friday, October 14, 1983 at 1:30 PM Eastern Daylight Time",
        ),
        (
            "DATETIME_HUGE_WITH_SECONDS",
            "Friday, October 14, 1983 at 1:30:23 PM Eastern Daylight Time",
        ),
    ];
    assert_eq!(want.map(|(name, _)| name), PRESETS);
    for (name, text) in want {
        assert_eq!(preset(&d, name, R_5_13), text, "{name}");
    }
}

#[test]
fn en_us_presets_with_one_digit_fields() {
    // Intl.DateTimeFormat("en-US") of ICU 78 for 2009-01-05 03:04:05.
    let d = en_us();
    for (name, text) in [
        ("DATE_SHORT", "1/5/2009"),
        ("DATE_HUGE", "Monday, January 5, 2009"),
        ("TIME_SIMPLE", "3:04 AM"),
        ("TIME_WITH_SECONDS", "3:04:05 AM"),
        ("TIME_24_SIMPLE", "03:04"),
        ("TIME_24_WITH_SECONDS", "03:04:05"),
        ("TIME_24_WITH_SHORT_OFFSET", "03:04:05 EST"),
        ("DATETIME_SHORT", "1/5/2009, 3:04 AM"),
        (
            "DATETIME_FULL_WITH_SECONDS",
            "January 5, 2009 at 3:04:05 AM EST",
        ),
    ] {
        assert_eq!(preset(&d, name, ONE_DIGIT), text, "{name}");
    }
    // Midnight and noon are 12 on the 12-hour clock.
    let mut t = ONE_DIGIT;
    t.hour = 0;
    assert_eq!(preset(&d, "TIME_SIMPLE", t), "12:04 AM");
    t.hour = 12;
    assert_eq!(preset(&d, "TIME_SIMPLE", t), "12:04 PM");
    // hour12 forced, and the range separator with ICU's thin spaces.
    assert_eq!(d.patterns.time_12_simple, d.patterns.time_simple);
    assert_eq!(
        d.patterns.time_12_with_seconds,
        d.patterns.time_with_seconds
    );
    assert_eq!(d.patterns.range_separator, "\u{2009}–\u{2009}");
}

#[test]
fn en_us_relative_always_matches_r_3_11() {
    let d = en_us();
    let rel = |count: f64, unit: &str, style: &str| relative(&d, count, unit, style, false);
    for (count, unit, style, want) in [
        (1.0, "days", "long", "in 1 day"),
        (-2.0, "days", "long", "2 days ago"),
        (-1.0, "days", "long", "1 day ago"),
        (-1.5, "days", "long", "1.5 days ago"),
        (-48.0, "hours", "long", "48 hours ago"),
        (0.0, "seconds", "long", "in 0 seconds"),
        (-0.0, "seconds", "long", "0 seconds ago"),
        (1.0, "years", "long", "in 1 year"),
        (-1.0, "years", "long", "1 year ago"),
        (14.0, "days", "long", "in 14 days"),
        (2.0, "weeks", "long", "in 2 weeks"),
        (4.0, "weeks", "long", "in 4 weeks"),
        (1.0, "days", "short", "in 1 day"),
        (2.0, "days", "narrow", "in 2 days"),
        (2.0, "hours", "short", "in 2 hr."),
        (59.0, "minutes", "long", "in 59 minutes"),
        (1.0, "hours", "long", "in 1 hour"),
        (1.0, "quarters", "long", "in 1 quarter"),
        (-30.0, "seconds", "long", "30 seconds ago"),
        (1.0, "minutes", "long", "in 1 minute"),
        (29.0, "days", "long", "in 29 days"),
        (1.0, "months", "long", "in 1 month"),
        (-3.0, "years", "long", "3 years ago"),
        (30.0, "days", "long", "in 30 days"),
        (3.0, "days", "short", "in 3 days"),
    ] {
        assert_eq!(rel(count, unit, style), want, "{count} {unit} {style}");
    }
}

#[test]
fn en_us_relative_narrow_units_are_luxons() {
    // Luxon `formatRelativeTime`: narrow = style !== "long"; the narrow unit
    // has no plural except for days.
    let d = en_us();
    for style in ["short", "narrow"] {
        let rel = |count: f64, unit: &str| relative(&d, count, unit, style, false);
        assert_eq!(rel(1.0, "years"), "in 1 yr.");
        assert_eq!(rel(2.0, "years"), "in 2 yr.");
        assert_eq!(rel(-2.0, "quarters"), "2 qtr. ago");
        assert_eq!(rel(3.0, "months"), "in 3 mo.");
        assert_eq!(rel(-1.0, "weeks"), "1 wk. ago");
        assert_eq!(rel(1.0, "days"), "in 1 day");
        assert_eq!(rel(-5.0, "days"), "5 days ago");
        assert_eq!(rel(1.0, "hours"), "in 1 hr.");
        assert_eq!(rel(-10.0, "minutes"), "10 min. ago");
        assert_eq!(rel(45.0, "seconds"), "in 45 sec.");
    }
}

#[test]
fn en_us_relative_auto_matches_r_3_11() {
    let d = en_us();
    for style in ["long", "short", "narrow"] {
        let rel = |count: f64, unit: &str| relative(&d, count, unit, style, true);
        assert_eq!(rel(1.0, "days"), "tomorrow");
        assert_eq!(rel(-1.0, "days"), "yesterday");
        assert_eq!(rel(0.0, "days"), "today");
        assert_eq!(rel(-0.0, "days"), "today");
        assert_eq!(rel(-2.0, "days"), "2 days ago");
        assert_eq!(rel(1.0, "months"), "next month");
        assert_eq!(rel(-1.0, "months"), "last month");
        assert_eq!(rel(0.0, "months"), "this month");
        assert_eq!(rel(1.0, "years"), "next year");
        assert_eq!(rel(-1.0, "years"), "last year");
        assert_eq!(rel(0.0, "years"), "this year");
        assert_eq!(rel(1.0, "weeks"), "next week");
        assert_eq!(rel(0.0, "weeks"), "this week");
        assert_eq!(rel(-1.0, "weeks"), "last week");
        assert_eq!(rel(1.0, "quarters"), "next quarter");
        assert_eq!(rel(0.0, "quarters"), "this quarter");
        assert_eq!(rel(-1.0, "quarters"), "last quarter");
    }
    // Hours, minutes and seconds have no words (Luxon's English formatter).
    assert_eq!(relative(&d, 1.0, "hours", "long", true), "in 1 hour");
    assert_eq!(relative(&d, 0.0, "seconds", "long", true), "in 0 seconds");
    assert_eq!(relative(&d, -1.0, "minutes", "long", true), "1 minute ago");
    assert_eq!(relative(&d, -3.0, "years", "long", true), "3 years ago");
    assert_eq!(relative(&d, 3.0, "days", "short", true), "in 3 days");
}

#[test]
fn en_us_to_human_matches_r_4_10() {
    let d = en_us();
    let parts = [
        (1.0, "months"),
        (0.0, "weeks"),
        (5.0, "hours"),
        (6.0, "minutes"),
    ];
    assert_eq!(
        human(&d, &parts, "long", "narrow"),
        "1 month, 0 weeks, 5 hours, 6 minutes"
    );
    assert_eq!(
        human(&d, &parts, "long", "long"),
        "1 month, 0 weeks, 5 hours, and 6 minutes"
    );
    assert_eq!(
        human(&d, &parts, "short", "narrow"),
        "1 mth, 0 wks, 5 hr, 6 min"
    );
    assert_eq!(human(&d, &[(7.0, "months")], "long", "narrow"), "7 months");
    assert_eq!(human(&d, &[], "long", "narrow"), "");
    assert_eq!(unit(&d, 1.5, "seconds", "long"), "1.5 seconds");
    assert_eq!(unit(&d, -2.0, "days", "long"), "-2 days");
}

#[test]
fn en_us_units_match_r_8() {
    // R§8: long `1 year/2 years`; short `1 yr/2 yrs, mth/mths, wk/wks,
    // day/days, hr, min, sec, ms`; narrow `2y, 1m, 2w, 1d, 5h, 6m, 7s, 8ms`.
    let d = en_us();
    let all = |display: &str, n: f64| -> Vec<String> {
        [
            "years",
            "months",
            "weeks",
            "days",
            "hours",
            "minutes",
            "seconds",
            "milliseconds",
        ]
        .iter()
        .map(|u| unit(&d, n, u, display))
        .collect()
    };
    assert_eq!(
        all("long", 1.0),
        [
            "1 year",
            "1 month",
            "1 week",
            "1 day",
            "1 hour",
            "1 minute",
            "1 second",
            "1 millisecond"
        ]
    );
    assert_eq!(
        all("long", 2.0),
        [
            "2 years",
            "2 months",
            "2 weeks",
            "2 days",
            "2 hours",
            "2 minutes",
            "2 seconds",
            "2 milliseconds"
        ]
    );
    assert_eq!(
        all("short", 1.0),
        [
            "1 yr", "1 mth", "1 wk", "1 day", "1 hr", "1 min", "1 sec", "1 ms"
        ]
    );
    assert_eq!(
        all("short", 2.0),
        [
            "2 yrs", "2 mths", "2 wks", "2 days", "2 hr", "2 min", "2 sec", "2 ms"
        ]
    );
    let narrow: Vec<String> = [
        (2.0, "years"),
        (1.0, "months"),
        (2.0, "weeks"),
        (1.0, "days"),
        (5.0, "hours"),
        (6.0, "minutes"),
        (7.0, "seconds"),
        (8.0, "milliseconds"),
    ]
    .iter()
    .map(|(n, u)| unit(&d, *n, u, "narrow"))
    .collect();
    assert_eq!(narrow, ["2y", "1m", "2w", "1d", "5h", "6m", "7s", "8ms"]);
    // The quarter slot is never printed by to_human but is filled in.
    assert_eq!(unit(&d, 1.0, "quarters", "long"), "1 quarter");
    assert_eq!(unit(&d, 2.0, "quarters", "long"), "2 quarters");
}

#[test]
fn en_us_lists_match_r_8() {
    // R§8: narrow `a, b, c`; long `a, b, and c`; short `a, b, & c`.
    let d = en_us();
    let items: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    assert_eq!(list(&d.lists[0], &items), "a, b, and c");
    assert_eq!(list(&d.lists[1], &items), "a, b, & c");
    assert_eq!(list(&d.lists[2], &items), "a, b, c");
    assert_eq!(list(&d.lists[0], &items[..2]), "a and b");
    assert_eq!(list(&d.lists[1], &items[..2]), "a & b");
    assert_eq!(list(&d.lists[2], &items[..2]), "a, b");
    assert_eq!(list(&d.lists[0], &items[..1]), "a");
    let five: Vec<String> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(list(&d.lists[0], &five), "a, b, c, d, and e");
}

#[test]
fn en_gb_data() {
    let d = en_gb();
    assert_eq!(d.tag, "en-GB");
    assert_eq!(joined(&d.meridiems), "am pm");
    assert_eq!(
        joined(&d.months.format.short),
        "Jan Feb Mar Apr May Jun Jul Aug Sept Oct Nov Dec"
    );
    assert_eq!(
        joined(&d.weekdays.format.short),
        "Mon Tue Wed Thu Fri Sat Sun"
    );
    assert_eq!(joined(&d.eras[1]), "Before Christ Anno Domini");
    assert_eq!(d.week, xtime::WeekSettings::ISO);
    assert_eq!(d.hour_cycle, HourCycle::H23);
    assert_eq!(
        (d.decimal_separator, d.group_separator.as_ref()),
        ('.', ",")
    );
    assert!(matches!(d.plural, PluralRule::OneOther));
}

#[test]
fn en_gb_presets() {
    // Intl.DateTimeFormat("en-GB") of ICU 78; R§5.13: default
    // toLocaleString of 2014-08-06 is `06/08/2014`.
    let d = en_gb();
    let mut t = R_5_13;
    t.zone_short = "GMT-4";
    for (name, text) in [
        ("DATE_SHORT", "14/10/1983"),
        ("DATE_MED", "14 Oct 1983"),
        ("DATE_MED_WITH_WEEKDAY", "Fri, 14 Oct 1983"),
        ("DATE_FULL", "14 October 1983"),
        ("DATE_HUGE", "Friday, 14 October 1983"),
        ("TIME_SIMPLE", "13:30"),
        ("TIME_WITH_SECONDS", "13:30:23"),
        ("TIME_WITH_SHORT_OFFSET", "13:30:23 GMT-4"),
        ("TIME_WITH_LONG_OFFSET", "13:30:23 Eastern Daylight Time"),
        ("TIME_24_SIMPLE", "13:30"),
        ("DATETIME_SHORT", "14/10/1983, 13:30"),
        ("DATETIME_MED_WITH_SECONDS", "14 Oct 1983, 13:30:23"),
        ("DATETIME_MED_WITH_WEEKDAY", "Fri, 14 Oct 1983, 13:30"),
        ("DATETIME_FULL", "14 October 1983 at 13:30 GMT-4"),
        (
            "DATETIME_HUGE_WITH_SECONDS",
            "Friday, 14 October 1983 at 13:30:23 Eastern Daylight Time",
        ),
    ] {
        assert_eq!(preset(&d, name, t), text, "{name}");
    }
    let mut t = ONE_DIGIT;
    t.zone_short = "GMT-5";
    for (name, text) in [
        ("DATE_SHORT", "05/01/2009"),
        ("DATE_MED", "5 Jan 2009"),
        ("TIME_SIMPLE", "03:04"),
        ("TIME_WITH_SECONDS", "03:04:05"),
        // ICU drops the leading zero next to a zone name.
        ("TIME_WITH_SHORT_OFFSET", "3:04:05 GMT-5"),
        ("TIME_24_WITH_LONG_OFFSET", "3:04:05 Eastern Standard Time"),
        ("DATETIME_FULL", "5 January 2009 at 03:04 GMT-5"),
        (
            "DATETIME_FULL_WITH_SECONDS",
            "5 January 2009 at 3:04:05 GMT-5",
        ),
    ] {
        assert_eq!(preset(&d, name, t), text, "{name}");
    }
    let august = locale_support::Sample {
        year: 2014,
        month: 8,
        day: 6,
        weekday: 3,
        ..ONE_DIGIT
    };
    assert_eq!(preset(&d, "DATE_SHORT", august), "06/08/2014");
    // hour12 forced.
    assert_eq!(
        locale_support::render(&d, &d.patterns.time_12_simple, R_5_13),
        "1:30 pm"
    );
}

#[test]
fn en_gb_relative_units_and_lists_are_icus() {
    // Intl.RelativeTimeFormat, NumberFormat and ListFormat of en-GB, ICU 78.
    let d = en_gb();
    assert_eq!(relative(&d, 1.0, "days", "long", false), "in 1 day");
    assert_eq!(relative(&d, -2.0, "days", "long", false), "2 days ago");
    assert_eq!(relative(&d, 2.0, "hours", "short", false), "in 2 hr");
    assert_eq!(relative(&d, 1.0, "days", "long", true), "tomorrow");
    assert_eq!(relative(&d, -1.0, "days", "long", true), "yesterday");
    assert_eq!(relative(&d, 1.0, "quarters", "long", true), "next quarter");
    assert_eq!(unit(&d, 2.0, "years", "long"), "2 years");
    let items: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    assert_eq!(list(&d.lists[0], &items), "a, b and c");
    assert_eq!(list(&d.lists[2], &items), "a, b, c");
}
