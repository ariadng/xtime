// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Sanity checks for every shipped locale, and spot checks of the generated
//! locales against `Intl` of ICU 78 (research report R§3.11, R§4.10, R§6.2).

#[macro_use]
mod common;
mod locale_support;

use locale_support::{KNOWN_TOKENS, PRESETS, R_5_13, preset, preset_pattern};
use xtime::__internal::tokenize;
use xtime::{Locale, LocaleData, PluralForms, PluralRule};

fn shipped() -> Vec<&'static str> {
    let mut tags = vec!["en-US", "en-GB"];
    if cfg!(feature = "locales") {
        tags.extend(["de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id"]);
    }
    tags
}

fn data(tag: &str) -> LocaleData {
    let locale = Locale::resolve(tag);
    assert_eq!(locale.data().tag, tag, "{tag} is built in");
    locale.data().clone()
}

fn count(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}

fn check_forms(tag: &str, what: &str, forms: &PluralForms, rule: PluralRule) {
    let all = [
        Some(&forms.other),
        forms.zero.as_ref(),
        forms.one.as_ref(),
        forms.two.as_ref(),
        forms.few.as_ref(),
        forms.many.as_ref(),
    ];
    for pattern in all.into_iter().flatten() {
        assert_eq!(count(pattern, "{0}"), 1, "{tag} {what}: {pattern:?}");
        assert_eq!(count(pattern, "{"), 1, "{tag} {what}: {pattern:?}");
        assert_eq!(count(pattern, "}"), 1, "{tag} {what}: {pattern:?}");
        assert!(!pattern.trim().is_empty());
    }
    // No pattern for a category the rule never produces.
    let allowed: &[bool; 5] = match rule {
        PluralRule::OneOther | PluralRule::OneIsOne | PluralRule::ZeroOneIsOne => {
            &[false, true, false, false, false]
        }
        PluralRule::Slavic => &[false, true, false, true, true],
        PluralRule::NoPlural => &[false; 5],
        _ => &[true; 5],
    };
    let present = [
        forms.zero.is_some(),
        forms.one.is_some(),
        forms.two.is_some(),
        forms.few.is_some(),
        forms.many.is_some(),
    ];
    for (has, ok) in present.iter().zip(allowed) {
        assert!(!has || *ok, "{tag} {what}: unreachable plural form");
    }
}

#[test]
fn every_locale_resolves() {
    for tag in shipped() {
        assert!(Locale::is_available(tag), "{tag}");
        assert_eq!(Locale::resolve(&tag.to_ascii_uppercase()).data().tag, tag);
    }
    if cfg!(feature = "locales") {
        assert_eq!(Locale::resolve("de-AT").data().tag, "de");
        assert_eq!(Locale::resolve("pt").data().tag, "pt-BR");
        assert_eq!(Locale::resolve("pt-PT").data().tag, "pt-BR");
        assert_eq!(Locale::resolve("fr-CA").data().tag, "fr");
        assert_eq!(Locale::resolve("ja-JP-u-ca-japanese").data().tag, "ja");
    } else {
        assert!(!Locale::is_available("de"));
        assert_eq!(Locale::resolve("fr").data().tag, "en-US");
    }
}

#[test]
fn names_are_complete() {
    for tag in shipped() {
        let d = data(tag);
        for (what, widths) in [
            ("format", &d.months.format),
            ("standalone", &d.months.standalone),
        ] {
            for names in [&widths.long, &widths.short, &widths.narrow] {
                assert!(
                    names.iter().all(|n| !n.trim().is_empty()),
                    "{tag} months {what}"
                );
            }
            // Long and short month names are all different.
            for names in [&widths.long, &widths.short] {
                let mut sorted: Vec<_> = names.iter().collect();
                sorted.sort();
                sorted.dedup();
                assert_eq!(sorted.len(), 12, "{tag} months {what}");
            }
        }
        for (what, widths) in [
            ("format", &d.weekdays.format),
            ("standalone", &d.weekdays.standalone),
        ] {
            for names in [&widths.long, &widths.short, &widths.narrow] {
                assert!(
                    names.iter().all(|n| !n.trim().is_empty()),
                    "{tag} weekdays {what}"
                );
            }
            for names in [&widths.long, &widths.short] {
                let mut sorted: Vec<_> = names.iter().collect();
                sorted.sort();
                sorted.dedup();
                assert_eq!(sorted.len(), 7, "{tag} weekdays {what}");
            }
        }
        assert!(d.meridiems.iter().all(|m| !m.trim().is_empty()), "{tag}");
        assert_ne!(d.meridiems[0], d.meridiems[1], "{tag}");
        for pair in &d.eras {
            assert!(pair.iter().all(|e| !e.trim().is_empty()), "{tag}");
            assert_ne!(pair[0], pair[1], "{tag}");
        }
    }
}

#[test]
fn settings_are_valid() {
    for tag in shipped() {
        let d = data(tag);
        assert!((1..=7).contains(&d.week.first_day()), "{tag}");
        assert!((1..=7).contains(&d.week.minimal_days()), "{tag}");
        assert!(!d.week.weekend().is_empty(), "{tag}");
        assert!(
            matches!(d.hour_cycle, xtime::HourCycle::H12 | xtime::HourCycle::H23),
            "{tag}"
        );
        assert_eq!(d.numbering, xtime::NumberingSystem::Latn, "{tag}");
        assert!(matches!(d.decimal_separator, '.' | ','), "{tag}");
        assert_eq!(d.group_separator.chars().count(), 1, "{tag}");
        assert_ne!(d.group_separator, d.decimal_separator.to_string(), "{tag}");
        assert!(matches!(d.min_grouping_digits, 1 | 2), "{tag}");
    }
}

#[test]
fn patterns_are_well_formed() {
    for tag in shipped() {
        let d = data(tag);
        let p = &d.patterns;
        let plain = [
            ("date_short", &p.date_short),
            ("date_med", &p.date_med),
            ("date_med_with_weekday", &p.date_med_with_weekday),
            ("date_full", &p.date_full),
            ("date_huge", &p.date_huge),
            ("time_simple", &p.time_simple),
            ("time_with_seconds", &p.time_with_seconds),
            ("time_24_simple", &p.time_24_simple),
            ("time_24_with_seconds", &p.time_24_with_seconds),
            ("time_12_simple", &p.time_12_simple),
            ("time_12_with_seconds", &p.time_12_with_seconds),
            ("time_with_seconds_zoned", &p.time_with_seconds_zoned),
            ("time_24_with_seconds_zoned", &p.time_24_with_seconds_zoned),
            ("datetime_med_with_weekday", &p.datetime_med_with_weekday),
        ];
        for (name, pattern) in plain {
            assert!(!pattern.is_empty(), "{tag} {name}");
            assert!(!pattern.contains(['{', '}']), "{tag} {name}");
            assert_eq!(count(pattern, "'") % 2, 0, "{tag} {name}: {pattern}");
            let tokens = tokenize(pattern);
            assert!(tokens.iter().any(|t| !t.literal), "{tag} {name}");
            for token in tokens.iter().filter(|t| !t.literal) {
                let known = KNOWN_TOKENS.contains(&token.val.as_str());
                let punctuation = !token.val.chars().any(char::is_alphanumeric);
                assert!(known || punctuation, "{tag} {name}: token {:?}", token.val);
                assert!(
                    !token.val.starts_with('Z'),
                    "{tag} {name}: zone token in a stored pattern"
                );
            }
            let has = |set: &[&str]| {
                tokens
                    .iter()
                    .any(|t| !t.literal && set.contains(&t.val.as_str()))
            };
            let is_time = name.starts_with("time");
            assert_eq!(has(&["h", "hh", "H", "HH"]), is_time, "{tag} {name}");
            assert_eq!(has(&["m", "mm"]), is_time, "{tag} {name}");
            assert_eq!(has(&["y", "yy"]), !is_time, "{tag} {name}");
            assert_eq!(has(&["d", "dd"]), !is_time, "{tag} {name}");
            assert_eq!(has(&["s", "ss"]), name.contains("seconds"), "{tag} {name}");
            if name.contains("24") {
                assert!(has(&["H", "HH"]) && !has(&["a"]), "{tag} {name}");
            }
            if name.contains("12") {
                assert!(has(&["h", "hh"]) && has(&["a"]), "{tag} {name}");
            }
            if name.contains("weekday") || name == "date_huge" {
                assert!(has(&["EEE", "EEEE", "ccc", "cccc"]), "{tag} {name}");
            }
        }
        for (name, join) in [
            ("zone_join", &p.zone_join),
            ("datetime_join_short", &p.datetime_join_short),
            ("datetime_join_med", &p.datetime_join_med),
            ("datetime_join_full", &p.datetime_join_full),
            ("datetime_join_huge", &p.datetime_join_huge),
        ] {
            assert_eq!(count(join, "{0}"), 1, "{tag} {name}: {join}");
            assert_eq!(count(join, "{1}"), 1, "{tag} {name}: {join}");
            assert_eq!(count(join, "{"), 2, "{tag} {name}: {join}");
            assert_eq!(count(join, "'") % 2, 0, "{tag} {name}: {join}");
        }
        assert!(p.range_separator.contains(['–', '～', '-']), "{tag}");
    }
}

#[test]
fn every_preset_composes_and_renders() {
    for tag in shipped() {
        let d = data(tag);
        for name in PRESETS {
            let pattern = preset_pattern(&d, name);
            assert!(!pattern.contains(['{', '}']), "{tag} {name}: {pattern}");
            let text = preset(&d, name, R_5_13);
            assert!(
                !text.is_empty() && !text.contains('\''),
                "{tag} {name}: {text}"
            );
            let has_date = text.contains("1983") && text.contains("14");
            let has_time = text.contains("30");
            assert_eq!(has_date, !name.starts_with("TIME"), "{tag} {name}: {text}");
            assert_eq!(has_time, !name.starts_with("DATE_"), "{tag} {name}: {text}");
            assert_eq!(
                text.contains("23"),
                name.contains("SECONDS") || name.contains("OFFSET"),
                "{tag} {name}: {text}"
            );
            assert_eq!(
                text.contains("EDT"),
                name.contains("SHORT_OFFSET") || name.starts_with("DATETIME_FULL"),
                "{tag} {name}: {text}"
            );
            assert_eq!(
                text.contains("Eastern Daylight Time"),
                name.contains("LONG_OFFSET") || name.starts_with("DATETIME_HUGE"),
                "{tag} {name}: {text}"
            );
        }
    }
}

/// The 22 presets through the library formatter (`to_locale_string`), not
/// through the reference composition of `locale_support`: this is the
/// test of `format::presets::pattern_items`, the function that turns an
/// option bag into fields.
///
/// - The shape checks of `every_preset_composes_and_renders` hold for the
///   library output.
/// - The library output equals the reference composition, except for the
///   presets the generated locale files list as composed differently
///   (the long-zone times of Spanish and Japanese), where the library
///   follows the skeleton table, as `Intl` does.
/// - The token pattern of every stored preset is all the library needs:
///   formatting the stored pattern with `to_format` gives the same text
///   as the preset (zone names apart).
#[test]
fn every_preset_through_the_library_formatter() {
    use xtime::{DateTime, DateTimeOptions, FormatOptions, IanaZone, Settings, SettingsOverride};
    let _scope = Settings::scoped(SettingsOverride::builtin().tz_source(common::test_tz_source()));
    if !IanaZone::is_valid_zone("America/New_York") {
        println!("skipped: no tzdb");
        return;
    }
    let constant = |name: &str| -> FormatOptions {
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
    };
    let ny = DateTimeOptions::new().zone("America/New_York");
    let mut compared = 0;
    for tag in shipped() {
        let d = data(tag);
        for sample in [R_5_13, locale_support::ONE_DIGIT] {
            let dt = DateTime::from_object_with(
                xtime::DateObject::ymd(
                    i64::from(sample.year),
                    sample.month as i64,
                    i64::from(sample.day),
                )
                .hms(
                    i64::from(sample.hour),
                    i64::from(sample.minute),
                    i64::from(sample.second),
                ),
                &ny,
            )
            .unwrap()
            .set_locale(tag);
            for name in PRESETS {
                let text = dt.to_locale_string(constant(name));
                assert!(
                    !text.is_empty() && !text.contains('\''),
                    "{tag} {name}: {text}"
                );
                if sample.year == 1983 {
                    let has_date = text.contains("1983") && text.contains("14");
                    assert_eq!(has_date, !name.starts_with("TIME"), "{tag} {name}: {text}");
                    assert_eq!(
                        text.contains("30"),
                        !name.starts_with("DATE_"),
                        "{tag} {name}: {text}"
                    );
                    assert_eq!(
                        text.contains("23"),
                        name.contains("SECONDS") || name.contains("OFFSET"),
                        "{tag} {name}: {text}"
                    );
                    assert_eq!(
                        text.contains("EDT"),
                        name.contains("SHORT_OFFSET") || name.starts_with("DATETIME_FULL"),
                        "{tag} {name}: {text}"
                    );
                    assert_eq!(
                        text.contains("Eastern Daylight Time"),
                        name.contains("LONG_OFFSET") || name.starts_with("DATETIME_HUGE"),
                        "{tag} {name}: {text}"
                    );
                }
                // The reference composition prints the stored meridiems
                // as they are; `to_locale_string` writes U+202F as a space.
                let reference = preset(&d, name, sample).replace('\u{202f}', " ");
                let full_time =
                    name.contains("LONG_OFFSET") || name == "DATETIME_HUGE_WITH_SECONDS";
                if full_time && matches!(tag, "es" | "ja") {
                    assert_ne!(text, reference, "{tag} {name}");
                } else {
                    assert_eq!(text, reference, "{tag} {name}");
                }
                compared += 1;
            }
        }
    }
    assert_eq!(compared, shipped().len() * PRESETS.len() * 2);
}

#[test]
fn relative_unit_and_list_patterns_are_well_formed() {
    for tag in shipped() {
        let d = data(tag);
        for (direction, table) in [("future", &d.relative.future), ("past", &d.relative.past)] {
            for (unit, widths) in table.iter().enumerate() {
                for forms in widths {
                    check_forms(
                        tag,
                        &format!("relative {direction} {unit}"),
                        forms,
                        d.plural,
                    );
                }
            }
        }
        for (unit, widths) in d.relative.auto.iter().enumerate() {
            for words in widths {
                for word in words.iter().flatten() {
                    assert!(
                        !word.trim().is_empty() && !word.contains(['{', '}']),
                        "{tag} auto {unit}"
                    );
                }
            }
            // The long style has a word for every one of -1, 0, +1.
            assert!(widths[0].iter().all(Option::is_some), "{tag} auto {unit}");
        }
        for (unit, widths) in d.units.units.iter().enumerate() {
            for forms in widths {
                check_forms(tag, &format!("unit {unit}"), forms, d.plural);
                // Every unit but the unused quarter slot has text.
                if unit != 1 {
                    assert!(forms.other.len() > "{0}".len(), "{tag} unit {unit}");
                }
            }
        }
        for pattern in &d.lists {
            for text in [&pattern.pair, &pattern.start, &pattern.middle, &pattern.end] {
                assert!(
                    text.starts_with("{0}") && text.ends_with("{1}"),
                    "{tag}: {text}"
                );
                assert_eq!(count(text, "{"), 2, "{tag}: {text}");
                assert!(text.len() > "{0}{1}".len(), "{tag}: {text}");
            }
        }
    }
}

#[cfg(feature = "locales")]
mod generated {
    use super::data;
    use super::locale_support::{ONE_DIGIT, R_5_13, human, list, preset, relative, unit};
    use xtime::{HourCycle, PluralRule};

    #[test]
    fn names() {
        // R§5.2, R§6.2.
        let fr = data("fr");
        assert_eq!(fr.weekdays.format.long[2], "mercredi");
        assert_eq!(fr.months.format.long[7], "août");
        assert_eq!(fr.months.standalone.short[7], "août");
        assert_eq!(fr.months.standalone.short[0], "janv.");
        assert_eq!(fr.weekdays.standalone.short[0], "lun.");
        assert_eq!(fr.eras[0][1], "ap. J.-C.");
        assert_eq!(fr.eras[1], ["avant Jésus-Christ", "après Jésus-Christ"]);
        assert_eq!(fr.meridiems, ["AM", "PM"]);
        // Format and standalone forms differ in Russian.
        let ru = data("ru");
        assert_eq!(ru.months.standalone.long[0], "январь");
        assert_eq!(ru.months.format.long[0], "января");
        assert_eq!(ru.months.standalone.long[7], "август");
        assert_eq!(ru.months.format.long[7], "августа");
        assert_eq!(data("de").meridiems, ["AM", "PM"]);
        assert_eq!(data("de").months.format.long[2], "März");
        assert_eq!(data("es").weekdays.format.long[0], "lunes");
        assert_eq!(data("it").months.format.long[0], "gennaio");
        assert_eq!(data("nl").weekdays.format.short[0], "ma");
        assert_eq!(data("pt-BR").months.format.long[0], "janeiro");
        let ja = data("ja");
        assert_eq!(ja.months.format.long[0], "1月");
        assert_eq!(ja.months.format.long[11], "12月");
        let id = data("id");
        assert_eq!(id.months.format.long[7], "Agustus");
        assert_eq!(id.months.format.short[7], "Agu");
        assert_eq!(id.weekdays.format.long[2], "Rabu");
        assert_eq!(id.weekdays.format.long[6], "Minggu");
        assert_eq!(id.meridiems, ["AM", "PM"]);
        assert_eq!(id.eras[0], ["SM", "M"]);
        assert_eq!(id.eras[1], ["Sebelum Masehi", "Masehi"]);
        assert_eq!(
            (id.decimal_separator, id.group_separator.as_ref()),
            (',', ".")
        );
        // The names the Islamic calendars use, and the day Indonesian
        // names differently next to them.
        let islamic = id.calendars.islamic.as_deref().unwrap();
        assert_eq!(islamic.months.format.long[8], "Ramadan");
        assert_eq!(islamic.months.format.long[9], "Syawal");
        assert_eq!(islamic.eras[0][1], "H");
        assert_eq!(islamic.weekdays.format.long[6], "Ahad");
        assert_eq!(ja.weekdays.format.long[4], "金曜日");
        assert_eq!(ja.meridiems, ["午前", "午後"]);
    }

    #[test]
    fn settings() {
        for (tag, first, min, cycle) in [
            ("de", 1, 4, HourCycle::H23),
            ("fr", 1, 4, HourCycle::H23),
            ("es", 1, 4, HourCycle::H23),
            ("it", 1, 4, HourCycle::H23),
            ("pt-BR", 7, 1, HourCycle::H23),
            ("nl", 1, 4, HourCycle::H23),
            ("ru", 1, 4, HourCycle::H23),
            ("ja", 7, 1, HourCycle::H23),
            ("id", 7, 1, HourCycle::H23),
        ] {
            let d = data(tag);
            assert_eq!(
                (d.week.first_day(), d.week.minimal_days()),
                (first, min),
                "{tag}"
            );
            assert_eq!(d.week.weekend(), vec![6, 7], "{tag}");
            assert_eq!(d.hour_cycle, cycle, "{tag}");
        }
        assert!(matches!(data("de").plural, PluralRule::OneOther));
        assert!(matches!(data("fr").plural, PluralRule::ZeroOneIsOne));
        assert!(matches!(data("pt-BR").plural, PluralRule::ZeroOneIsOne));
        assert!(matches!(data("ru").plural, PluralRule::Slavic));
        assert!(matches!(data("ja").plural, PluralRule::NoPlural));
        assert_eq!(
            (
                data("de").decimal_separator,
                data("de").group_separator.as_ref()
            ),
            (',', ".")
        );
        assert_eq!(data("fr").group_separator, "\u{202f}");
        assert_eq!(data("ru").group_separator, "\u{a0}");
        assert_eq!(data("es").min_grouping_digits, 2);
        assert_eq!(data("de").min_grouping_digits, 1);
    }

    #[test]
    fn presets() {
        // Intl.DateTimeFormat of ICU 78 for 1983-10-14 13:30:23 (the zone
        // name is the sample's).
        let cases: [(&str, [&str; 9]); 9] = [
            (
                "de",
                [
                    "14.10.1983",
                    "14. Okt. 1983",
                    "Fr., 14. Okt. 1983",
                    "14. Oktober 1983",
                    "Freitag, 14. Oktober 1983",
                    "13:30",
                    "14.10.1983, 13:30",
                    "14. Okt. 1983, 13:30:23",
                    "14. Oktober 1983 um 13:30 EDT",
                ],
            ),
            (
                "fr",
                [
                    "14/10/1983",
                    "14 oct. 1983",
                    "ven. 14 oct. 1983",
                    "14 octobre 1983",
                    "vendredi 14 octobre 1983",
                    "13:30",
                    "14/10/1983 13:30",
                    "14 oct. 1983, 13:30:23",
                    "14 octobre 1983 à 13:30 EDT",
                ],
            ),
            (
                "es",
                [
                    "14/10/1983",
                    "14 oct 1983",
                    "vie, 14 oct 1983",
                    "14 de octubre de 1983",
                    "viernes, 14 de octubre de 1983",
                    "13:30",
                    "14/10/1983, 13:30",
                    "14 oct 1983, 13:30:23",
                    "14 de octubre de 1983 a las 13:30 EDT",
                ],
            ),
            (
                "it",
                [
                    "14/10/1983",
                    "14 ott 1983",
                    "ven 14 ott 1983",
                    "14 ottobre 1983",
                    "venerdì 14 ottobre 1983",
                    "13:30",
                    "14/10/1983, 13:30",
                    "14 ott 1983, 13:30:23",
                    "14 ottobre 1983 alle ore 13:30 EDT",
                ],
            ),
            (
                "pt-BR",
                [
                    "14/10/1983",
                    "14 de out. de 1983",
                    "sex., 14 de out. de 1983",
                    "14 de outubro de 1983",
                    "sexta-feira, 14 de outubro de 1983",
                    "13:30",
                    "14/10/1983, 13:30",
                    "14 de out. de 1983, 13:30:23",
                    "14 de outubro de 1983 às 13:30 EDT",
                ],
            ),
            (
                "nl",
                [
                    "14-10-1983",
                    "14 okt 1983",
                    "vr 14 okt 1983",
                    "14 oktober 1983",
                    "vrijdag 14 oktober 1983",
                    "13:30",
                    "14-10-1983, 13:30",
                    "14 okt 1983, 13:30:23",
                    "14 oktober 1983 om 13:30 EDT",
                ],
            ),
            (
                "ru",
                [
                    "14.10.1983",
                    "14 окт. 1983 г.",
                    "пт, 14 окт. 1983 г.",
                    "14 октября 1983 г.",
                    "пятница, 14 октября 1983 г.",
                    "13:30",
                    "14.10.1983, 13:30",
                    "14 окт. 1983 г., 13:30:23",
                    "14 октября 1983 г. в 13:30 EDT",
                ],
            ),
            (
                "ja",
                [
                    "1983/10/14",
                    "1983年10月14日",
                    "1983年10月14日(金)",
                    "1983年10月14日",
                    "1983年10月14日金曜日",
                    "13:30",
                    "1983/10/14 13:30",
                    "1983年10月14日 13:30:23",
                    "1983年10月14日 13:30 EDT",
                ],
            ),
            (
                "id",
                [
                    "14/10/1983",
                    "14 Okt 1983",
                    "Jum, 14 Okt 1983",
                    "14 Oktober 1983",
                    "Jumat, 14 Oktober 1983",
                    "13.30",
                    "14/10/1983, 13.30",
                    "14 Okt 1983, 13.30.23",
                    "14 Oktober 1983 pukul 13.30 EDT",
                ],
            ),
        ];
        let names = [
            "DATE_SHORT",
            "DATE_MED",
            "DATE_MED_WITH_WEEKDAY",
            "DATE_FULL",
            "DATE_HUGE",
            "TIME_SIMPLE",
            "DATETIME_SHORT",
            "DATETIME_MED_WITH_SECONDS",
            "DATETIME_FULL",
        ];
        for (tag, want) in cases {
            let d = data(tag);
            for (name, text) in names.iter().zip(want) {
                assert_eq!(preset(&d, name, R_5_13), text, "{tag} {name}");
            }
        }
        // One-digit fields: padding differs between locales.
        for (tag, date, time, zoned) in [
            ("de", "5.1.2009", "03:04", "3:04:05 EST"),
            ("fr", "05/01/2009", "03:04", "3:04:05 EST"),
            ("es", "5/1/2009", "3:04", "3:04:05 EST"),
            ("nl", "5-1-2009", "03:04", "3:04:05 EST"),
            ("ru", "05.01.2009", "03:04", "3:04:05 EST"),
            ("ja", "2009/1/5", "3:04", "3:04:05 EST"),
            ("id", "5/1/2009", "03.04", "3.04.05 EST"),
        ] {
            let d = data(tag);
            assert_eq!(preset(&d, "DATE_SHORT", ONE_DIGIT), date, "{tag}");
            assert_eq!(preset(&d, "TIME_SIMPLE", ONE_DIGIT), time, "{tag}");
            assert_eq!(
                preset(&d, "TIME_WITH_SHORT_OFFSET", ONE_DIGIT),
                zoned,
                "{tag}"
            );
        }
        assert_eq!(
            super::locale_support::render(&data("ja"), &data("ja").patterns.time_12_simple, R_5_13),
            "午後1:30"
        );
        assert_eq!(
            super::locale_support::render(&data("es"), &data("es").patterns.time_12_simple, R_5_13),
            "1:30 p.\u{202f}m."
        );
    }

    #[test]
    fn relative_time() {
        // R§3.11: es "dentro de 1 día", fr "dans 1 jour", de −2d "vor 2
        // Tagen", fr short "dans 1\u{a0}j"; es "mañana", fr "demain".
        assert_eq!(
            relative(&data("es"), 1.0, "days", "long", false),
            "dentro de 1 día"
        );
        assert_eq!(
            relative(&data("fr"), 1.0, "days", "long", false),
            "dans 1 jour"
        );
        assert_eq!(
            relative(&data("de"), -2.0, "days", "long", false),
            "vor 2 Tagen"
        );
        assert_eq!(
            relative(&data("fr"), 1.0, "days", "short", false),
            "dans 1\u{a0}j"
        );
        assert_eq!(relative(&data("es"), 1.0, "days", "long", true), "mañana");
        assert_eq!(relative(&data("fr"), 1.0, "days", "long", true), "demain");
        // Intl.RelativeTimeFormat of ICU 78.
        assert_eq!(
            relative(&data("fr"), 0.0, "days", "long", false),
            "dans 0 jour"
        );
        assert_eq!(
            relative(&data("fr"), 2.0, "days", "long", false),
            "dans 2 jours"
        );
        assert_eq!(relative(&data("de"), -1.0, "days", "long", true), "gestern");
        assert_eq!(relative(&data("de"), 0.0, "days", "long", true), "heute");
        assert_eq!(
            relative(&data("de"), 1.0, "quarters", "long", true),
            "nächstes Quartal"
        );
        assert_eq!(relative(&data("it"), -1.0, "days", "long", true), "ieri");
        assert_eq!(relative(&data("nl"), 1.0, "days", "long", true), "morgen");
        assert_eq!(
            relative(&data("pt-BR"), 1.0, "days", "long", true),
            "amanhã"
        );
        assert_eq!(relative(&data("ja"), 1.0, "days", "long", true), "明日");
        let id = data("id");
        assert_eq!(relative(&id, 1.0, "days", "long", true), "besok");
        assert_eq!(relative(&id, -1.0, "days", "long", true), "kemarin");
        assert_eq!(relative(&id, 2.0, "days", "long", false), "dalam 2 hari");
        assert_eq!(
            relative(&id, -2.0, "days", "long", false),
            "2 hari yang lalu"
        );
        assert_eq!(
            relative(&id, -5.0, "years", "long", false),
            "5 tahun yang lalu"
        );
        assert_eq!(relative(&id, 3.0, "hours", "short", false), "dalam 3 jam");
        assert_eq!(
            relative(&id, 1.0, "quarters", "long", true),
            "kuartal berikutnya"
        );
        // "The day before yesterday" and "the day after tomorrow".
        assert_eq!(id.two_day_words[0][0].as_deref(), Some("kemarin dulu"));
        assert_eq!(id.two_day_words[0][1].as_deref(), Some("lusa"));
        let ru = data("ru");
        assert_eq!(relative(&ru, 1.0, "days", "long", false), "через 1 день");
        assert_eq!(relative(&ru, 2.0, "days", "long", false), "через 2 дня");
        assert_eq!(relative(&ru, 5.0, "days", "long", false), "через 5 дней");
        assert_eq!(relative(&ru, 21.0, "days", "long", false), "через 21 день");
        assert_eq!(relative(&ru, 11.0, "days", "long", false), "через 11 дней");
        assert_eq!(relative(&ru, 1.5, "days", "long", false), "через 1,5 дня");
        assert_eq!(relative(&ru, -5.0, "years", "long", false), "5 лет назад");
        assert_eq!(relative(&ru, -1.0, "days", "long", true), "вчера");
    }

    #[test]
    fn units_and_lists() {
        // R§4.10: fr {hours: 1, minutes: 2} → "1\u{a0}heure, 2 minutes".
        let fr = data("fr");
        assert_eq!(
            human(&fr, &[(1.0, "hours"), (2.0, "minutes")], "long", "narrow"),
            "1\u{a0}heure, 2 minutes"
        );
        assert_eq!(unit(&fr, 1.5, "hours", "long"), "1,5\u{a0}heure");
        assert_eq!(unit(&fr, 0.0, "hours", "long"), "0\u{a0}heure");
        assert_eq!(unit(&data("de"), 2.0, "days", "long"), "2 Tage");
        assert_eq!(unit(&data("de"), 1.0, "days", "long"), "1 Tag");
        assert_eq!(unit(&data("es"), 3.0, "months", "long"), "3 meses");
        assert_eq!(unit(&data("ja"), 3.0, "hours", "long"), "3 時間");
        assert_eq!(unit(&data("id"), 3.0, "hours", "long"), "3 jam");
        assert_eq!(unit(&data("id"), 1.5, "months", "short"), "1,5 bln");
        assert!(matches!(data("id").plural, PluralRule::NoPlural));
        let ru = data("ru");
        assert_eq!(unit(&ru, 1.0, "hours", "long"), "1 час");
        assert_eq!(unit(&ru, 3.0, "hours", "long"), "3 часа");
        assert_eq!(unit(&ru, 12.0, "hours", "long"), "12 часов");
        let items: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(list(&data("de").lists[0], &items), "a, b und c");
        assert_eq!(list(&fr.lists[0], &items), "a, b et c");
        assert_eq!(list(&data("es").lists[0], &items), "a, b y c");
        assert_eq!(list(&data("ja").lists[0], &items), "a、b、c");
        assert_eq!(list(&data("id").lists[0], &items), "a, b, dan c");
        assert_eq!(list(&ru.lists[2], &items), "a, b, c");
    }
}
