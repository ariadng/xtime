//! Formatting output that differs from Luxon master f427515 on purpose, and edge
//! cases the generated `format_luxon_*` tests do not reach.
//!
//! Each test names what Luxon prints for the same call (checked against
//! Luxon master f427515 on Node 22, ICU 78) and why xtime prints something else.
//!
//! "Luxon master f427515" is moment/luxon at that commit: later than the
//! published 3.7.2 release and unreleased (it still reports version
//! 3.7.2). `docs/plan/deviations.md` lists where the two differ.

#[macro_use]
mod common;
mod format_support;

use format_support::*;
use std::sync::Arc;
use xtime::{
    Calendar, DateField, DateTime, ErrorKind, FormatOptions, FormatOverrides, HourCycle,
    IsoOptions, Locale, NumWidth, OffsetNameFormat, PartKind, RelativeOptions, TimeZone, Unit,
    Zone, ZoneKind,
};

/// Offset names (L103, L104, L276, L336, L337 are "partial"): xtime takes
/// short names from the tz database abbreviations and long names from an
/// English table. Luxon takes both from CLDR through `Intl`, which names
/// most zones outside North America by their offset in `en-US` and
/// translates long names.
#[test]
#[rustfmt::skip]
fn offset_names_come_from_tzdata_not_cldr() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let paris = in_zone("Europe/Paris", 2014, 8, 6, 13, 7, 4, 0);
    // Luxon: "GMT+2 | Central European Summer Time"
    eq(paris.to_format("ZZZZ | ZZZZZ"), "CEST | Central European Summer Time");
    // Luxon: "August 6, 2014 at 1:07 PM GMT+2"
    eq(paris.to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:07 PM CEST");
    // The long name is the same as Luxon's.
    eq(paris.to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:07 PM Central European Summer Time");

    let kolkata = in_zone("Asia/Kolkata", 2014, 8, 6, 13, 7, 4, 0);
    // Luxon: "GMT+5:30 | India Standard Time"
    eq(kolkata.to_format("ZZZZ | ZZZZZ"), "IST | India Standard Time");
    let tokyo = in_zone("Asia/Tokyo", 2014, 8, 6, 13, 0, 0, 0);
    // Luxon: "GMT+9 | Japan Standard Time"
    eq(tokyo.to_format("ZZZZ | ZZZZZ"), "JST | Japan Standard Time");
    let london = in_zone("Europe/London", 2014, 1, 6, 13, 7, 4, 0);
    // Same as Luxon.
    eq(london.to_format("ZZZZ | ZZZZZ"), "GMT | Greenwich Mean Time");

    // Local mean time has no name: both print the offset, as Luxon does.
    eq(ny(1800, 1, 1, 0, 0, 0, 0).to_format("ZZZZ | ZZZZZ"), "GMT-4:56:02 | GMT-04:56:02");
    eq(ny(1800, 1, 1, 0, 0, 0, 0).to_locale_string(FormatOptions::DATETIME_FULL), "January 1, 1800 at 12:00 AM GMT-4:56:02");
    done();
}

/// Offset names are English in every locale. Luxon: French
/// `UTC−4 | heure d’été de l’Est nord-américain`, German `GMT-4`.
#[test]
#[cfg(feature = "locales")]
#[rustfmt::skip]
fn offset_names_are_not_translated() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let dt = ny(2014, 8, 6, 13, 7, 4, 0);
    eq(dt.set_locale("fr").to_format("ZZZZ | ZZZZZ"), "EDT | Eastern Daylight Time");
    eq(dt.set_locale("fr").to_locale_string(FormatOptions::DATETIME_HUGE), "mercredi 6 août 2014 à 13:07 Eastern Daylight Time");
    eq(dt.set_locale("de").to_locale_string(FormatOptions::DATETIME_FULL), "6. August 2014 um 13:07 EDT");
    // Whole-hour fixed offsets print ICU's English form everywhere; Luxon
    // has "UTC+3" in French.
    let fixed = in_zone("UTC+3", 2014, 8, 6, 13, 7, 4, 0).set_locale("fr");
    eq(fixed.to_locale_string(FormatOptions::DATETIME_FULL), "6 août 2014 à 13:07 GMT+3");
    done();
}

/// Quirk 24: Luxon prints `[Etc/GMT+4:30]`, a name no database has. xtime
/// prints the RFC 9557 numeric form for offsets that are not whole hours.
#[test]
#[rustfmt::skip]
fn extended_zone_of_a_non_hour_fixed_offset() {
    let _guard = common::zoned_ctx();
    let o = IsoOptions::new().extended_zone(true);
    let dt = in_zone("UTC-4:30", 2016, 5, 25, 9, 24, 15, 123);
    eq(dt.to_iso_with(&o).unwrap(), "2016-05-25T09:24:15.123-04:30[-04:30]");
    eq(dt.to_iso_time_with(&o).unwrap(), "09:24:15.123-04:30[-04:30]");
    let dt = in_zone("UTC+5:30", 2016, 12, 31, 23, 59, 59, 999);
    eq(dt.to_iso_with(&o).unwrap(), "2016-12-31T23:59:59.999+05:30[+05:30]");
    // Whole hours are the same as in Luxon.
    let dt = in_zone("UTC+3", 2016, 5, 25, 9, 24, 15, 0);
    eq(dt.to_iso_with(&o).unwrap(), "2016-05-25T09:24:15.000+03:00[Etc/GMT-3]");
    eq(utc(2016, 5, 25, 0, 0, 0, 0).to_iso_with(&o).unwrap(), "2016-05-25T00:00:00.000+00:00[Etc/UTC]");
    done();
}

/// The first and last instants in zones east and west of UTC: the local
/// time is outside the range of a JavaScript `Date`, so Luxon prints
/// "Invalid DateTime" (`null` from the ISO methods). xtime formats them.
#[test]
#[rustfmt::skip]
fn extreme_instants_outside_utc() {
    let _guard = common::zoned_ctx();
    let last = at_millis(8_640_000_000_000_000, "UTC+14");
    eq(last.to_format("yyyy-MM-dd HH:mm Z"), "275760-09-13 14:00 +14");
    eq(last.to_iso(), "+275760-09-13T14:00:00.000+14:00");
    eq(last.to_sql(), "+275760-09-13 14:00:00.000 +14:00");
    eq(last.to_http(), "Sat, 13 Sep 275760 00:00:00 GMT");
    eq(last.to_locale_string(FormatOptions::DATE_FULL), "September 13, 275760");
    let first = at_millis(-8_640_000_000_000_000, "UTC-12");
    eq(first.to_format("yyyy-MM-dd HH:mm Z"), "-271821-04-19 12:00 -12");
    eq(first.to_iso(), "-271821-04-19T12:00:00.000-12:00");
    eq(first.to_rfc2822(), "Mon, 19 Apr -271821 12:00:00 -1200");
    eq(first.to_iso_week_date(), "-271821-W16-1");
    // Year −271821 is 271822 BC.
    eq(first.to_locale_string(FormatOptions::DATE_FULL), "April 19, 271822");
    done();
}

/// Luxon prints U+202F (narrow no-break space) before AM/PM and in a few
/// other places when it formats through `formatToParts` (UTC, fixed
/// offsets that are not whole hours, `toLocaleParts`), and a plain space
/// when V8's `format()` does the work (IANA zones). xtime prints the plain
/// space everywhere.
#[test]
#[rustfmt::skip]
fn plain_spaces_in_locale_strings() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 13, 7, 4, 0);
    // Luxon: "1:07\u{202f}PM"
    eq(dt.to_locale_string(FormatOptions::TIME_SIMPLE), "1:07 PM");
    let parts = dt.to_locale_parts(FormatOptions::TIME_SIMPLE);
    assert_eq!(parts.get(3).map(|p| (p.kind, p.value.as_str())), Some((PartKind::Literal, " ")));
    // Luxon: "d MMM yyyyy\u{202f}г."
    #[cfg(feature = "locales")]
    eq(DateTime::expand_format("DD", &xtime::LocaleOptions::new().locale("ru")), "d MMM yyyyy г.");
    done();
}

/// Quirk 16: in Luxon the macro tokens of `toFormat` use the locale of the
/// host when the value has none. xtime has no host locale; one locale
/// formats the whole string.
#[test]
#[rustfmt::skip]
fn macro_tokens_use_the_locale_of_the_value() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 13, 7, 4, 0);
    eq(dt.to_format("EEEE D"), "Wednesday 8/6/2014");
    eq(dt.set_locale("en-GB").to_format("EEEE D"), "Wednesday 06/08/2014");
    eq(dt.to_format_with("EEEE D", &FormatOverrides::new().locale("en-GB")).unwrap(), "Wednesday 06/08/2014");
    // A default locale is picked up when the value is created.
    let _fr = xtime::Settings::scoped(xtime::SettingsOverride::new().locale("en-GB"));
    eq(utc(2014, 8, 6, 13, 7, 4, 0).to_format("D"), "06/08/2014");
    done();
}

/// The ISO 8601 calendar is formatted as the Gregorian calendar. ICU has no
/// usable patterns for it: Luxon prints `2014-08-06 null` for
/// `yyyy-MM-dd G` and `2014  6` for `DATE_FULL`.
#[test]
#[rustfmt::skip]
fn iso8601_output_calendar_is_gregorian() {
    let _guard = common::zoned_ctx();
    let o = FormatOverrides::new().output_calendar(Calendar::Iso8601);
    let dt = utc(2014, 8, 6, 13, 7, 4, 0);
    eq(dt.to_format_with("yyyy-MM-dd G", &o).unwrap(), "2014-08-06 AD");
    eq(dt.to_locale_string_with(FormatOptions::DATE_FULL, &o).unwrap(), "August 6, 2014");
    eq(utc(5, 3, 1, 0, 0, 0, 0).to_format_with("yyyy", &o).unwrap(), "0005");
    done();
}

/// Era names of the Buddhist and Minguo calendars are ICU's English names
/// in every locale. Luxon: French `6 août 2557 E. B.`.
#[test]
#[cfg(feature = "locales")]
#[rustfmt::skip]
fn calendar_eras_are_not_translated() {
    let _guard = common::zoned_ctx();
    let o = FormatOverrides::new().locale("fr").output_calendar(Calendar::Buddhist);
    let dt = utc(2014, 8, 6, 13, 7, 4, 0);
    eq(dt.to_format_with("d MMMM y G", &o).unwrap(), "6 août 2557 BE");
    eq(dt.to_locale_string_with(FormatOptions::DATE_FULL, &o).unwrap(), "6 août 2557 BE");
    done();
}

/// A precision that is not one of year … millisecond is an error. Luxon
/// prints a broken string (`2014-08-0613:07:04.000-04:00`).
#[test]
fn iso_precision_must_be_a_calendar_or_time_unit() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 13, 7, 4, 0);
    for field in [
        DateField::Quarter,
        DateField::Weekday,
        DateField::WeekNumber,
        DateField::WeekYear,
        DateField::Ordinal,
        DateField::LocalWeekday,
        DateField::LocalWeekNumber,
        DateField::LocalWeekYear,
    ] {
        let o = IsoOptions::new().precision(field);
        for result in [
            dt.to_iso_with(&o),
            dt.to_iso_date_with(&o),
            dt.to_iso_time_with(&o),
        ] {
            assert_eq!(
                result.unwrap_err().kind(),
                ErrorKind::InvalidUnit,
                "{field:?}"
            );
        }
    }
}

/// Relative time in milliseconds is an error. Luxon's English text prints
/// `2 milliseconds ago` by accident and throws for exactly one millisecond;
/// `Intl.RelativeTimeFormat` throws for the unit.
#[test]
fn relative_time_has_no_millisecond_unit() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 13, 7, 4, 0);
    let o = RelativeOptions::new().unit(Unit::Millisecond);
    assert_eq!(
        dt.to_relative_with(&o).unwrap_err().kind(),
        ErrorKind::InvalidUnit
    );
    assert_eq!(
        dt.to_relative_calendar_with(&o).unwrap_err().kind(),
        ErrorKind::InvalidUnit
    );
    // In a list the unit is only an error when it is the one chosen.
    let listed = RelativeOptions::new()
        .base(&dt)
        .units(Unit::Hour | Unit::Millisecond);
    let later = dt.plus(xtime::Duration::from_hours(3)).unwrap();
    assert_eq!(later.to_relative_with(&listed).unwrap(), "in 3 hours");
    assert!(dt.to_relative_with(&listed).is_err());
}

/// `Intl.RelativeTimeFormat` has words for "this hour", "this minute" and
/// "now" (`numeric: "auto"`); the locale data has words for years to days
/// only, so the smaller units are numeric. Luxon in `en-GB`: `this hour`.
#[test]
#[rustfmt::skip]
fn relative_calendar_words_stop_at_days() {
    let _guard = common::zoned_ctx();
    let now = DateTime::utc_now().set_locale("en-GB");
    eq(now.to_relative_calendar_with(&RelativeOptions::new().unit(Unit::Hour)).unwrap(), "in 0 hours");
    eq(now.to_relative_calendar_with(&RelativeOptions::new().unit(Unit::Day)).unwrap(), "today");
    done();
}

/// A locale that is not built in falls back along its tag: `en-AU` is
/// served by `en-US` data. Luxon asks ICU: `06/08/2014`, `in 1,461 days`.
#[test]
#[rustfmt::skip]
fn unknown_locales_fall_back() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 0, 0, 0, 0).set_locale("en-AU");
    assert_eq!(dt.locale(), "en-AU");
    eq(dt.to_locale_string(FormatOptions::DATE_SHORT), "8/6/2014");
    let base = utc(2010, 8, 6, 0, 0, 0, 0);
    eq(dt.to_relative_with(&RelativeOptions::new().base(&base).unit(Unit::Day)).unwrap(), "in 1461 days");
    // A numbering system in the tag still applies. (Luxon prints the
    // Buddhist year ๒๕๕๗ for th-TH; Thai is not built in.)
    eq(dt.set_locale("th-TH-u-nu-thai").to_format("yyyy"), "๒๐๑๔");
    done();
}

/// A custom zone prints its own offset name, as in Luxon
/// (`August 6, 2014 at 1:00 PM MYZ`).
#[derive(Debug)]
struct MyZone;

impl Zone for MyZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("my")
    }
    fn name(&self) -> String {
        "My/Zone".to_string()
    }
    fn is_universal(&self) -> bool {
        true
    }
    fn offset_seconds(&self, _ts: i64) -> i32 {
        -4 * 3600
    }
    fn offset_name(&self, _ts: i64, format: OffsetNameFormat, _l: &Locale) -> Option<String> {
        Some(match format {
            OffsetNameFormat::Short => "MYZ".to_string(),
            OffsetNameFormat::Long => "My Zone Time".to_string(),
        })
    }
}

/// A custom zone without names.
#[derive(Debug)]
struct Nameless;

impl Zone for Nameless {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("nameless")
    }
    fn name(&self) -> String {
        "Nameless".to_string()
    }
    fn is_universal(&self) -> bool {
        true
    }
    fn offset_seconds(&self, _ts: i64) -> i32 {
        0
    }
    fn offset_name(&self, _ts: i64, _f: OffsetNameFormat, _l: &Locale) -> Option<String> {
        None
    }
}

#[test]
#[rustfmt::skip]
fn custom_zones() {
    let _guard = common::zoned_ctx();
    let zone = TimeZone::custom(Arc::new(MyZone));
    let dt = utc(2014, 8, 6, 17, 0, 0, 0).to_zone(&zone);
    eq(dt.to_locale_string(FormatOptions::DATETIME_FULL), "August 6, 2014 at 1:00 PM MYZ");
    eq(dt.to_locale_string(FormatOptions::DATETIME_HUGE), "Wednesday, August 6, 2014 at 1:00 PM My Zone Time");
    eq(dt.to_format("Z ZZ ZZZ ZZZZ ZZZZZ z"), "-4 -04:00 -0400 MYZ My Zone Time My/Zone");
    eq(dt.to_iso(), "2014-08-06T13:00:00.000-04:00");
    eq(dt.to_iso_with(&IsoOptions::new().extended_zone(true)).unwrap(), "2014-08-06T13:00:00.000-04:00[My/Zone]");
    eq(dt.to_sql(), "2014-08-06 13:00:00.000 -04:00");
    eq(format!("{dt:?}"), "DateTime { ts: 2014-08-06T13:00:00.000-04:00, zone: My/Zone, locale: en-US }");

    // A universal custom zone at offset zero prints `Z`, like UTC.
    let nameless = utc(2014, 8, 6, 17, 0, 0, 0).to_zone(&TimeZone::custom(Arc::new(Nameless)));
    eq(nameless.to_iso(), "2014-08-06T17:00:00.000Z");
    eq(nameless.to_sql_time(), "17:00:00.000 Z");
    // A zone without offset names prints nothing for them.
    eq(nameless.to_format("ZZZZ|ZZZZZ|z"), "||Nameless");
    eq(nameless.to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET), "5:00:00 PM ");
    done();
}

/// Hour cycles: `h11` counts 0–11 and `h24` counts 1–24, as in `Intl`.
#[test]
#[rustfmt::skip]
fn hour_cycles() {
    let _guard = common::zoned_ctx();
    let midnight = utc(2014, 8, 6, 0, 4, 5, 0);
    let noon = utc(2014, 8, 6, 12, 4, 5, 0);
    let time = |dt: &DateTime, cycle: HourCycle| {
        dt.to_locale_string(bag(|f| {
            f.hour = Some(NumWidth::Numeric);
            f.minute = Some(NumWidth::Numeric);
            f.hour_cycle = Some(cycle);
        }))
    };
    // Intl: "0:04 AM", "12:04 AM", "00:04", "24:04"
    eq(time(&midnight, HourCycle::H11), "0:04 AM");
    eq(time(&midnight, HourCycle::H12), "12:04 AM");
    eq(time(&midnight, HourCycle::H23), "00:04");
    eq(time(&midnight, HourCycle::H24), "24:04");
    eq(time(&noon, HourCycle::H11), "0:04 PM");
    eq(time(&noon, HourCycle::H12), "12:04 PM");
    eq(time(&noon, HourCycle::H23), "12:04");
    eq(time(&noon, HourCycle::H24), "12:04");
    // `hour12` wins over the hour cycle.
    let forced = bag(|f| {
        f.hour = Some(NumWidth::Numeric);
        f.minute = Some(NumWidth::Numeric);
        f.hour_cycle = Some(HourCycle::H24);
        f.hour12 = Some(true);
    });
    eq(midnight.to_locale_string(forced), "12:04 AM");
    done();
}

// ---------------------------------------------------------------------
// Option bags that are not presets (review finding 3 and 6)

/// The differing bags, by class.
///
/// `tests/format_vectors/bags.tsv` samples 4 000 calls of
/// `to_locale_string` with option bags that are not presets (the common
/// single fields, pairs and triples in every locale, the Buddhist and
/// Minguo calendars, and 1 500 random bags; made by
/// `tests/format_vectors/gen.mjs`). Every row where xtime does not print
/// what Luxon prints carries xtime's output and is asserted by
/// `bags_that_differ_are_pinned` in `tests/format_luxon_bags.rs`.
///
/// This test pins what kind of rows those are: all of them have a
/// Buddhist or Minguo output calendar. With the Gregorian calendar (or
/// none) the sample has no difference at all, in any locale.
#[test]
fn every_differing_bag_has_a_non_gregorian_calendar() {
    let vectors = include_str!("format_vectors/bags.tsv");
    let (mut gregorian, mut other, mut differing) = (0usize, 0usize, 0usize);
    for line in vectors.lines().filter(|l| !l.is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let (calendar, pinned) = (cols[1], cols.get(5).copied().unwrap_or(""));
        if calendar.is_empty() {
            gregorian += 1;
            assert!(pinned.is_empty(), "a Gregorian bag differs: {line}");
        } else {
            other += 1;
            if !pinned.is_empty() {
                differing += 1;
            }
        }
    }
    assert_eq!((gregorian, other), (3720, 280));
    // 127 of the 280 calendar rows differ: the era names (below), and the
    // patterns of ICU's generic calendar where they are not the Gregorian
    // ones with an era added.
    assert_eq!(differing, 127);
}

/// Review finding 6, what is left after the era was put where the locale
/// puts it.
///
/// - Era names are English in every locale (`BE`, `Minguo`, `B.R.O.C.`).
///   Luxon: French `E. B.` and `RdC`, Japanese `仏暦` and `民国`, German
///   `BROC`, Dutch `voor R.O.C.`.
/// - ICU has separate patterns for the non-Gregorian calendars. xtime uses
///   the locale's Gregorian pattern with an era, which is the same in most
///   cases and not in these: German and Italian numeric dates are not
///   padded there (`6.8.2557 BE`, here `06.08.2557 BE`), Dutch uses `-`
///   (`6-8-2557 BE`, here `6/8/2557 BE`), and `en-GB` pads the hour of a
///   time next to such a date and the month number of the token `L`.
/// - Before 1582-10-15 ICU's Buddhist and Minguo calendars follow the
///   Julian calendar, so Luxon's day, month and year differ from the
///   Gregorian ones. xtime is proleptic Gregorian in every calendar: only
///   the year number and the era change.
#[test]
#[cfg(feature = "locales")]
#[rustfmt::skip]
fn calendar_patterns_and_names_beyond_the_era_position() {
    let _guard = common::zoned_ctx();
    let dt = utc(2014, 8, 6, 13, 7, 4, 0);
    let buddhist = |tag: &str| FormatOverrides::new().locale(tag).output_calendar(Calendar::Buddhist);
    let roc = |tag: &str| FormatOverrides::new().locale(tag).output_calendar(Calendar::Roc);
    // The era is where the locale puts an era (this was `2557 BE年8月6日`).
    // Luxon: "仏暦2557年8月6日"
    eq(dt.to_locale_string_with(FormatOptions::DATE_FULL, &buddhist("ja")).unwrap(), "BE2557年8月6日");
    // Luxon: "BE2557/8/6"
    eq(dt.to_locale_string_with(FormatOptions::DATE_SHORT, &buddhist("ja")).unwrap(), "BE2557/8/6");
    // Luxon: "6 августа 2557 г. BE" (this was "6 августа 2557 BE г.")
    eq(dt.to_locale_string_with(FormatOptions::DATE_FULL, &buddhist("ru")).unwrap(), "6 августа 2557 г. BE");
    // Luxon: "6.8.2557 BE"
    eq(dt.to_locale_string_with(FormatOptions::DATE_SHORT, &buddhist("de")).unwrap(), "06.08.2557 BE");
    // Luxon: "6-8-2557 BE"
    eq(dt.to_locale_string_with(FormatOptions::DATE_SHORT, &buddhist("nl")).unwrap(), "6/8/2557 BE");
    // Luxon: "6 août 103 RdC"
    eq(dt.to_locale_string_with(FormatOptions::DATE_FULL, &roc("fr")).unwrap(), "6 août 103 Minguo");
    // Julian before 1582-10-15 in ICU: Luxon prints the 4th of October
    // 2125 BE as "24/09/2125 BE" (ten days earlier).
    let old = utc(1582, 10, 4, 12, 0, 0, 0);
    eq(old.to_locale_string_with(FormatOptions::DATE_SHORT, &buddhist("en-GB")).unwrap(), "04/10/2125 BE");
    eq(old.to_format_with("d L y G", &buddhist("en-GB")).unwrap(), "4 10 2125 BE");
    done();
}

/// A registered locale without skeleton tables gets the best fit of
/// `to_locale_string`: the closest preset pattern with the fields that
/// were not asked for removed. That is an approximation; the built-in
/// locales do not use it for any combination `Intl` answers plainly.
#[test]
#[rustfmt::skip]
fn best_fit_without_skeleton_tables() {
    let _guard = common::zoned_ctx();
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "tlb".into();
    data.date_skeletons = Vec::new().into();
    data.time_skeletons = Vec::new().into();
    Locale::register(data).unwrap();
    let dt = utc(2014, 8, 6, 13, 7, 4, 0).set_locale("tlb");
    let n = NumWidth::Numeric;
    // Intl (en-US): "Wed 1:07 PM"; the best fit glues with the date-time join.
    eq(dt.to_locale_string(FormatOptions::TIME_SIMPLE.weekday(xtime::TextWidth::Short)), "Wed, 1:07 PM");
    // Intl (en-US): "2014 (day: 6)"; the best fit keeps both fields.
    eq(dt.to_locale_string(FormatOptions::new().year(n).day(n)), "6/2014");
    // Intl (en-US): "1 PM (second: 4)".
    eq(dt.to_locale_string(FormatOptions::new().hour(n).second(n)), "1:4 PM");
    // The same calls with the built-in data print what Intl prints.
    let en = utc(2014, 8, 6, 13, 7, 4, 0);
    eq(en.to_locale_string(FormatOptions::TIME_SIMPLE.weekday(xtime::TextWidth::Short)), "Wed 1:07 PM");
    eq(en.to_locale_string(FormatOptions::new().year(n).day(n)), "2014 (day: 6)");
    eq(en.to_locale_string(FormatOptions::new().hour(n).second(n)), "1 PM (second: 4)");
    done();
}
