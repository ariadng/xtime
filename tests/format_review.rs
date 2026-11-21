// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Regression tests for the findings of the formatting and locale review
//! (`docs/review/format-locale.md`). Each test failed before its fix. The
//! expected values are what Luxon prints (Node 22, ICU 78), as quoted in
//! the review.

#[macro_use]
mod common;

use xtime::{
    Calendar, DateTime, Duration, DurationOptions, FormatOptions, FormatOverrides, HourCycle, Info,
    Locale, LocaleOptions, MonthWidth, NumWidth, NumberingSystem, RelativeOptions, Rounding,
    TextWidth, Unit, WeekSettings, ZoneNameWidth,
};

fn sample() -> DateTime {
    DateTime::utc(2014, 8, 6, 13, 7, 4, 54).unwrap()
}

fn has_locales() -> bool {
    cfg!(feature = "locales")
}

/// Finding 1: a difference in (−0.5, 0) units rounds to negative zero and
/// stays in the past (`Math.round(-0.3)` is `-0`).
#[test]
fn f1_negative_zero_under_round_stays_in_the_past() {
    let _guard = common::zoned_ctx_utc();
    let base = DateTime::from_millis(1_594_816_496_789).unwrap();
    let o = RelativeOptions::new()
        .base(&base)
        .unit(Unit::Day)
        .rounding(Rounding::Round);
    let earlier = base.minus(Duration::from_hours(5)).unwrap();
    assert_eq!(earlier.to_relative_with(&o).unwrap(), "0 days ago");
    let later = base.plus(Duration::from_hours(5)).unwrap();
    assert_eq!(later.to_relative_with(&o).unwrap(), "in 0 days");
    // Exactly half a day back rounds toward the future side of zero in
    // JavaScript too (`Math.round(-0.5)` is `-0`): still "ago".
    let half = base.minus(Duration::from_hours(12)).unwrap();
    assert_eq!(half.to_relative_with(&o).unwrap(), "0 days ago");
    if has_locales() {
        let fr = o.clone().locale("fr");
        assert_eq!(earlier.to_relative_with(&fr).unwrap(), "il y a 0 jour");
        let ja = o.clone().locale("ja").unit(Unit::Hour);
        let minutes = base.minus(Duration::from_minutes(20)).unwrap();
        assert_eq!(minutes.to_relative_with(&ja).unwrap(), "0 時間前");
    }
}

/// Finding 2: the week data of a registered locale is used when the tag
/// asked for is exactly its tag, also when that tag has a region.
#[test]
fn f2_registered_week_settings_win_for_an_exact_tag() {
    let _guard = common::zoned_ctx_utc();
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "tlh-QO".into();
    data.week = WeekSettings::new(3, 7, &[1]).unwrap(); // weeks start on Wednesday
    Locale::register(data.clone()).unwrap();
    let wednesday = DateTime::utc_ymd(2014, 8, 6).unwrap();
    assert_eq!(wednesday.set_locale("tlh-QO").local_weekday(), 1);
    assert_eq!(wednesday.set_locale("TLH-qo").local_weekday(), 1);
    let o = LocaleOptions::new().locale("tlh-QO");
    assert_eq!(Info::get_start_of_week(&o), 3);
    assert_eq!(Info::get_weekend_weekdays(&o), [1]);
    // Served by fallback (another region): the region table decides.
    data.tag = "tlq".into();
    Locale::register(data).unwrap();
    assert_eq!(wednesday.set_locale("tlq").local_weekday(), 1);
    assert_eq!(wednesday.set_locale("tlq-US").local_weekday(), 4);
    // An explicit setting still wins.
    let iso = wednesday
        .reconfigure(
            &LocaleOptions::new()
                .locale("tlh-QO")
                .week_settings(WeekSettings::ISO),
        )
        .unwrap();
    assert_eq!(iso.local_weekday(), 3);
}

/// Finding 3: the table of the review, row by row.
#[test]
fn f3_common_bags_print_what_intl_prints() {
    let _guard = common::zoned_ctx_utc();
    let dt = sample();
    let n = NumWidth::Numeric;
    let show = |tag: &str, bag: FormatOptions| dt.set_locale(tag).to_locale_string(bag);
    let day = FormatOptions::new().day(n);
    assert_eq!(show("en-GB", day), "6");
    assert_eq!(show("en-US", day), "6");
    assert_eq!(
        show(
            "en-GB",
            FormatOptions::new().month(MonthWidth::Numeric).day(n)
        ),
        "06/08"
    );
    let wmd = FormatOptions::new()
        .weekday(TextWidth::Short)
        .month(MonthWidth::Short)
        .day(n);
    assert_eq!(show("en-GB", wmd), "Wed 6 Aug");
    assert_eq!(show("en-US", wmd), "Wed, Aug 6");
    let narrow = FormatOptions::new()
        .year(n)
        .month(MonthWidth::Narrow)
        .day(n)
        .hour(n)
        .minute(n);
    let earlier = DateTime::utc(1980, 1, 18, 2, 25, 0, 0).unwrap();
    assert_eq!(earlier.to_locale_string(narrow), "J 18, 1980, 2:25 AM");
    if !has_locales() {
        return;
    }
    for tag in ["fr", "it", "pt-BR", "ru"] {
        assert_eq!(show(tag, day), "6", "{tag}");
    }
    assert_eq!(
        show("de", FormatOptions::new().weekday(TextWidth::Short)),
        "Mi"
    );
    let hour = FormatOptions::new().hour(n);
    assert_eq!(show("de", hour), "13 Uhr");
    assert_eq!(show("fr", hour), "13 h");
    assert_eq!(show("ja", hour), "13時");
    assert_eq!(show("ja", FormatOptions::new().year(n)), "2014年");
    assert_eq!(show("ja", day), "6日");
    assert_eq!(
        show("fr", FormatOptions::new().weekday(TextWidth::Long).day(n)),
        "mercredi 6"
    );
    assert_eq!(
        show("de", FormatOptions::new().month(MonthWidth::Short).year(n)),
        "Aug. 2014"
    );
    assert_eq!(
        show("de", FormatOptions::new().month(MonthWidth::Numeric).day(n)),
        "6.8."
    );
    let era_year = FormatOptions::new().era(TextWidth::Short).year(n);
    assert_eq!(show("ja", era_year), "西暦2014年");
    assert_eq!(show("ru", era_year), "2014 г. н. э.");
    // The hour cycles change the number and the padding.
    let midnight = DateTime::utc(2014, 8, 6, 0, 7, 0, 0)
        .unwrap()
        .set_locale("de");
    let hm = FormatOptions::TIME_SIMPLE;
    assert_eq!(
        midnight.to_locale_string(hm.hour_cycle(HourCycle::H24)),
        "24:07"
    );
    assert_eq!(
        midnight.to_locale_string(hm.hour_cycle(HourCycle::H11)),
        "0:07 AM"
    );
    assert_eq!(
        midnight.to_locale_string(hm.hour_cycle(HourCycle::H12)),
        "12:07 AM"
    );
    assert_eq!(
        midnight.to_locale_string(hm.hour_cycle(HourCycle::H23)),
        "00:07"
    );
    // Spanish day periods hold U+202F in the data; `format` prints a space.
    let es = sample().set_locale("es");
    assert_eq!(es.to_locale_string(hm.hour12(true)), "1:07 p. m.");
    assert_eq!(es.to_format("t a"), "13:07 p.\u{202f}m.");
}

/// Finding 4: year 0 is 1 BC wherever `Intl` decides, and `AD` only in
/// Luxon's English fast path.
#[test]
fn f4_year_zero_is_one_bc() {
    let _guard = common::zoned_ctx_utc();
    let zero = DateTime::utc(0, 6, 15, 12, 0, 0, 0).unwrap();
    let bag = FormatOptions::new()
        .year(NumWidth::Numeric)
        .era(TextWidth::Short);
    assert_eq!(zero.to_locale_string(bag), "1 BC");
    assert_eq!(zero.set_locale("en-GB").to_locale_string(bag), "1 BC");
    let one = DateTime::utc(1, 6, 15, 12, 0, 0, 0).unwrap();
    assert_eq!(one.to_locale_string(bag), "1 AD");
    let minus_one = DateTime::utc(-1, 6, 15, 12, 0, 0, 0).unwrap();
    assert_eq!(minus_one.to_locale_string(bag), "2 BC");
    // `to_format("G")`: Luxon's English tables say AD for year 0; every
    // locale formatted through Intl says BC.
    assert_eq!(zero.to_format("G"), "AD");
    assert_eq!(
        zero.set_locale("en-US").to_format("G GG GGGGG"),
        "AD Anno Domini A"
    );
    assert_eq!(zero.set_locale("en-GB").to_format("G"), "BC");
    assert_eq!(minus_one.to_format("G"), "BC");
    assert_eq!(one.set_locale("en-GB").to_format("G"), "AD");
    // English with other digits is not the fast path either.
    let arab = FormatOverrides::new().numbering_system(NumberingSystem::Arab);
    assert_eq!(zero.to_format_with("G", &arab).unwrap(), "BC");
    if has_locales() {
        assert_eq!(zero.set_locale("fr").to_format("G"), "av. J.-C.");
        assert_eq!(zero.set_locale("ja").to_locale_string(bag), "紀元前1年");
    }
}

/// Finding 5: a value whose locale tag names a calendar xtime does not
/// have keeps working with per-call overrides.
#[test]
fn f5_overrides_do_not_revalidate_the_stored_tag() {
    let _guard = common::zoned_ctx_utc();
    let d = sample().set_locale("en-GB-u-ca-hebrew");
    assert_eq!(d.to_format("yyyy LLL"), "2014 Aug");
    let arab = FormatOverrides::new().numbering_system(NumberingSystem::Arab);
    assert_eq!(d.to_format_with("yyyy", &arab).unwrap(), "٢٠١٤");
    assert_eq!(
        d.to_locale_string_with(FormatOptions::DATE_SHORT, &arab)
            .unwrap(),
        "٠٦/٠٨/٢٠١٤"
    );
    let base = sample().minus(Duration::from_days(3)).unwrap();
    let rel = RelativeOptions::new()
        .base(&base)
        .numbering_system(NumberingSystem::Arab);
    assert_eq!(d.to_relative_with(&rel).unwrap(), "in ٣ days");
    let re = d
        .reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Arab))
        .unwrap();
    assert_eq!(re.to_format("d"), "٦");
    // A tag given in the call itself is still checked.
    let bad = FormatOverrides::new().locale("fr-u-ca-hebrew");
    assert!(d.to_format_with("yyyy", &bad).is_err());
    // An explicit calendar makes it acceptable, as before.
    let ok = bad.output_calendar(Calendar::Gregory);
    assert!(d.to_format_with("yyyy", &ok).is_ok());
}

/// Finding 6: the era of the Buddhist and Minguo calendars sits where the
/// locale puts an era.
#[test]
fn f6_calendar_era_placement_follows_the_locale() {
    let _guard = common::zoned_ctx_utc();
    let dt = sample();
    let buddhist = FormatOverrides::new().output_calendar(Calendar::Buddhist);
    let show = |tag: &str, bag: FormatOptions, o: &FormatOverrides| {
        dt.to_locale_string_with(bag, &o.clone().locale(tag))
            .unwrap()
    };
    assert_eq!(
        show("en-US", FormatOptions::DATE_SHORT, &buddhist),
        "8/6/2557 BE"
    );
    assert_eq!(
        show("en-US", FormatOptions::DATE_FULL, &buddhist),
        "August 6, 2557 BE"
    );
    if !has_locales() {
        return;
    }
    // The era names and patterns are the locale's own for the calendar.
    assert_eq!(
        show("ja", FormatOptions::DATE_FULL, &buddhist),
        "仏暦2557年8月6日"
    );
    assert_eq!(
        show("ja", FormatOptions::DATE_SHORT, &buddhist),
        "BE2557/8/6"
    );
    // Luxon prints the same.
    assert_eq!(
        show("ru", FormatOptions::DATE_FULL, &buddhist),
        "6 августа 2557 г. BE"
    );
    let roc = FormatOverrides::new().output_calendar(Calendar::Roc);
    assert_eq!(
        show("ru", FormatOptions::DATE_FULL, &roc),
        "6 августа 103 г. Minguo"
    );
}

/// Finding 7: the digits of an offset name follow the numbering system in
/// `to_locale_string`.
#[test]
fn f7_zone_name_digits_follow_the_numbering_system() {
    let _guard = common::zoned_ctx_utc();
    let deva = FormatOverrides::new().numbering_system(NumberingSystem::Deva);
    let fixed = DateTime::utc(2014, 8, 6, 2, 8, 50, 0)
        .unwrap()
        .set_zone("UTC-11")
        .unwrap();
    assert_eq!(
        fixed
            .to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &deva)
            .unwrap(),
        "३:०८:५० PM GMT-११"
    );
    let half = DateTime::utc(2014, 8, 6, 2, 8, 50, 0)
        .unwrap()
        .set_zone("UTC+5:30")
        .unwrap();
    assert_eq!(
        half.to_locale_string_with(FormatOptions::TIME_WITH_SHORT_OFFSET, &deva)
            .unwrap(),
        "७:३८:५० AM UTC+५:३०"
    );
    // `to_format` keeps Luxon's plain name.
    assert_eq!(fixed.to_format_with("ZZZZ", &deva).unwrap(), "UTC-11");
    // Latin digits: nothing changes.
    assert_eq!(
        fixed.to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET),
        "3:08:50 PM GMT-11"
    );
}

/// Finding 8: an empty preset pattern of a registered locale falls back
/// to the `en-US` pattern of that slot, not to another slot.
#[test]
fn f8_empty_preset_patterns_fall_back_per_slot() {
    let _guard = common::zoned_ctx_utc();
    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "tlr".into();
    data.patterns.time_with_seconds = "".into();
    data.patterns.date_med = "".into();
    data.date_skeletons = Vec::new().into();
    data.time_skeletons = Vec::new().into();
    data.months.format.short[7] = "Agt".into();
    Locale::register(data).unwrap();
    let dt = DateTime::utc(2014, 8, 6, 12, 4, 9, 0)
        .unwrap()
        .set_locale("tlr");
    // Before: "8/6/2014, 12:04 PM" (seconds and the short month lost).
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATETIME_MED_WITH_SECONDS),
        "Agt 6, 2014, 12:04:09 PM"
    );
    assert_eq!(dt.to_locale_string(FormatOptions::DATE_MED), "Agt 6, 2014");
    assert_eq!(
        dt.to_locale_string(FormatOptions::TIME_WITH_SECONDS),
        "12:04:09 PM"
    );
    assert_eq!(dt.to_locale_string(FormatOptions::DATE_SHORT), "8/6/2014");
}

/// Finding 10: the words for ±2 days and the full-time patterns come from
/// the locale data, so a registered locale of the same language decides
/// for itself.
#[cfg(feature = "locales")]
#[test]
fn f10_language_specifics_live_in_the_locale_data() {
    let _guard = common::zoned_ctx_utc();
    let base = DateTime::utc(2020, 6, 15, 12, 0, 0, 0).unwrap();
    let o = RelativeOptions::new().base(&base);
    let two_back = base.minus(Duration::from_days(2)).unwrap();
    let two_on = base.plus(Duration::from_days(2)).unwrap();
    for (tag, before, after) in [
        ("de", "vorgestern", "übermorgen"),
        ("es", "anteayer", "pasado mañana"),
        ("fr", "avant-hier", "après-demain"),
        ("id", "kemarin dulu", "lusa"),
        ("it", "l’altro ieri", "dopodomani"),
        ("ja", "一昨日", "明後日"),
        ("nl", "eergisteren", "overmorgen"),
        ("pt-BR", "anteontem", "depois de amanhã"),
        ("ru", "позавчера", "послезавтра"),
    ] {
        let o = o.clone().locale(tag);
        assert_eq!(
            two_back.to_relative_calendar_with(&o).unwrap(),
            before,
            "{tag}"
        );
        assert_eq!(
            two_on.to_relative_calendar_with(&o).unwrap(),
            after,
            "{tag}"
        );
    }
    // A registered Austrian German without those words prints numbers.
    let mut at = Locale::resolve("de").data().clone();
    at.tag = "de-AT".into();
    at.two_day_words = Default::default();
    at.time_skeletons = Vec::new().into();
    Locale::register(at).unwrap();
    let o_at = o.clone().locale("de-AT");
    assert_eq!(
        two_back.to_relative_calendar_with(&o_at).unwrap(),
        "vor 2 Tagen"
    );
    assert_eq!(
        two_on.to_relative_calendar_with(&o_at).unwrap(),
        "in 2 Tagen"
    );

    // ICU's full time format: Spanish puts the zone name in parentheses,
    // Japanese writes the units. Both come from `time_skeletons`.
    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 0).unwrap();
    let full = FormatOptions::TIME_WITH_LONG_OFFSET;
    assert_eq!(dt.set_locale("es").to_locale_string(full), "13:07:04 (UTC)");
    assert_eq!(
        dt.set_locale("ja").to_locale_string(full),
        "13時07分04秒 UTC"
    );
    assert_eq!(
        dt.set_locale("es")
            .to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET),
        "13:07:04 UTC"
    );
    // A registered Spanish without the skeleton tables composes the time
    // from its preset patterns: no parentheses.
    let mut mx = Locale::resolve("es").data().clone();
    mx.tag = "es-MX".into();
    mx.time_skeletons = Vec::new().into();
    Locale::register(mx).unwrap();
    assert_eq!(
        dt.set_locale("es-MX").to_locale_string(full),
        "13:07:04 UTC"
    );
}

/// Finding 12: extended-language subtags are accepted, and a locale cannot
/// be registered under a tag with an extension.
#[test]
fn f12_extlang_tags_and_registration_tags() {
    let _guard = common::zoned_ctx_utc();
    assert_eq!(Locale::resolve("zh-yue").tag(), "zh-yue");
    assert_eq!(Locale::resolve("zh-cmn-Hans").tag(), "zh-cmn-Hans");
    assert_eq!(Locale::resolve("zh-cmn-Hans-CN").tag(), "zh-cmn-Hans-CN");
    // The numbering keyword of such a tag is used.
    let dt = sample().set_locale("zh-yue-u-nu-thai");
    assert_eq!(dt.locale(), "zh-yue-u-nu-thai");
    assert_eq!(dt.to_format("d"), "๖");
    // Still refused: four extlang subtags, an extlang after a 4-letter language.
    assert_eq!(Locale::resolve("zh-aaa-bbb-ccc-ddd").tag(), "en-US");

    let mut data = Locale::resolve("en-US").data().clone();
    data.tag = "tlh-ZZ-u-nu-arab".into();
    let err = Locale::register(data.clone()).unwrap_err();
    assert!(err.to_string().contains("extension"), "{err}");
    assert!(!Locale::is_available("tlh-ZZ"));
    assert!(!Info::available_locales().iter().any(|t| t.contains("-u-")));
    data.tag = "tlh-ZZ".into();
    assert!(Locale::register(data).is_ok());
}

/// Finding 11 (documentation): `expand_format` falls back to the default
/// locale where `parse_format_for_opts` returns `None`.
#[test]
fn f11_expand_format_and_parse_format_for_opts_on_a_bad_calendar() {
    let _guard = common::zoned_ctx_utc();
    let hebrew = LocaleOptions::new().locale("en-GB-u-ca-hebrew");
    assert_eq!(DateTime::expand_format("D", &hebrew), "M/d/yyyyy");
    assert_eq!(
        DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &hebrew),
        None
    );
}

/// Suspected finding of the Info review: the padding of numeric "format"
/// months follows the patterns of a registered locale.
#[test]
fn info_month_padding_follows_registered_patterns() {
    let _guard = common::zoned_ctx_utc();
    let mut data = Locale::resolve("en-GB").data().clone();
    data.tag = "tlp".into();
    data.date_skeletons = Vec::new().into();
    data.patterns.date_short = "y-M-d".into();
    Locale::register(data.clone()).unwrap();
    let o = LocaleOptions::new().locale("tlp");
    assert_eq!(Info::months_format(MonthWidth::Numeric, &o)[0], "1");
    assert_eq!(Info::months_format(MonthWidth::TwoDigit, &o)[0], "01");
    data.tag = "tlq-pad".into();
    data.patterns.date_short = "dd.MM.y".into();
    Locale::register(data).unwrap();
    let o = LocaleOptions::new().locale("tlq-pad");
    assert_eq!(Info::months_format(MonthWidth::Numeric, &o)[0], "01");
    // The built-in answers are unchanged.
    let gb = LocaleOptions::new().locale("en-GB");
    assert_eq!(Info::months_format(MonthWidth::Numeric, &gb)[0], "01");
    assert_eq!(Info::months(MonthWidth::Numeric, &gb)[0], "1");
}

/// Duration review, finding 6: `reconfigure` applies what it can.
#[test]
fn duration_reconfigure_applies_the_valid_options() {
    let _guard = common::zoned_ctx_utc();
    let d = Duration::from_hours(1);
    let o = DurationOptions::new()
        .locale("en-GB-u-ca-hebrew")
        .numbering_system(NumberingSystem::Arab);
    let r = d.reconfigure(&o);
    assert_eq!(r.locale(), "en-GB");
    assert_eq!(r.numbering_system(), Some(NumberingSystem::Arab));
    assert_eq!(r.to_format("h"), "١");
}

/// A zone-name bag still works through the preset patterns of a locale
/// that has no skeleton tables.
#[test]
fn registered_locale_without_tables_uses_the_best_fit() {
    let _guard = common::zoned_ctx_utc();
    let mut data = Locale::resolve("en-GB").data().clone();
    data.tag = "tls".into();
    data.date_skeletons = Vec::new().into();
    data.time_skeletons = Vec::new().into();
    data.range_patterns = Vec::new().into();
    Locale::register(data).unwrap();
    let dt = sample().set_locale("tls");
    let n = NumWidth::Numeric;
    // The four cheap rules of finding 3.
    assert_eq!(dt.to_locale_string(FormatOptions::new().day(n)), "6");
    assert_eq!(
        dt.to_locale_string(FormatOptions::new().month(MonthWidth::Numeric).day(n)),
        "06/08"
    );
    assert_eq!(
        dt.to_locale_string(
            FormatOptions::new()
                .weekday(TextWidth::Short)
                .month(MonthWidth::Numeric)
                .day(n)
                .year(n)
        ),
        "Wed, 06/08/2014"
    );
    assert_eq!(
        dt.to_locale_string(
            FormatOptions::new()
                .year(n)
                .month(MonthWidth::Narrow)
                .day(n)
                .hour(n)
                .minute(n)
        ),
        "6 A 2014, 13:07"
    );
    assert_eq!(
        dt.to_locale_string(FormatOptions::TIME_SIMPLE.time_zone_name(ZoneNameWidth::Short)),
        "13:07 UTC"
    );
    // The presets are unchanged.
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATETIME_MED),
        "6 Aug 2014, 13:07"
    );
}
