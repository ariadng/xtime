// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L272–L323: zones, Settings, Info and the error classes.

use crate::common::FIXED_NOW;
use crate::support::*;
use std::sync::Arc;
use xtime::{
    Calendar, DateTime, DateTimeOptions, Duration, Error, ErrorKind, FixedOffsetZone, IanaZone,
    Info, Interval, Locale, LocaleOptions, MonthWidth, NumberingSystem, OffsetNameFormat,
    OffsetStyle, Settings, SettingsOverride, SystemZone, TextWidth, TimeZone, ToZone, Unit,
    WeekSettings, Zone, ZoneKind,
};

/// The sample instant: 2014-08-06T17:07:04.054Z.
const TS: i64 = 1_407_344_824_054;
/// 2014-01-01T00:00:00Z.
const WINTER: i64 = 1_388_534_400_000;

fn ny_zone() -> TimeZone {
    TimeZone::iana("America/New_York").unwrap()
}

fn en() -> Locale {
    Locale::resolve("en-US")
}

/// Runs `f` on a new thread, which has no scoped settings, so that the
/// process-wide setters and getters can be observed. The process settings
/// are restored afterwards.
fn with_process_settings<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::spawn(move || {
        Settings::reset();
        let out = f();
        Settings::reset();
        out
    })
    .join()
    .unwrap()
}

/// A custom zone that relies on every provided method of the trait.
#[derive(Debug)]
struct Minimal;

impl Zone for Minimal {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("minimal")
    }
    fn name(&self) -> String {
        "Minimal".to_string()
    }
    fn is_universal(&self) -> bool {
        false
    }
    fn offset_seconds(&self, ts: i64) -> i32 {
        // One hour ahead before 2000, two hours after: a zone with one transition.
        if ts < 946_684_800_000 { 3600 } else { 7200 }
    }
    fn offset_name(&self, _ts: i64, _format: OffsetNameFormat, _l: &Locale) -> Option<String> {
        None
    }
}

fn minimal() -> TimeZone {
    TimeZone::custom(Arc::new(Minimal))
}

fn join(list: Vec<String>) -> String {
    list.join(",")
}

cases! {
    "L272" => zone_type {
        assert_eq!(TimeZone::UTC.kind().as_str(), "fixed");
        assert_eq!(TimeZone::system().kind().as_str(), "system");
        assert_eq!(minimal().kind(), ZoneKind::Custom("minimal"));
        need_tz!();
        assert_eq!(ny_zone().kind().as_str(), "iana");
    }
    "L273" => zone_name {
        assert_eq!(TimeZone::UTC.name(), "UTC");
        assert_eq!(TimeZone::fixed(330).unwrap().name(), "UTC+5:30");
        assert_eq!(minimal().name(), "Minimal");
        need_tz!();
        assert_eq!(ny_zone().name(), "America/New_York");
    }
    "L274" => zone_iana_name {
        assert_eq!(TimeZone::UTC.iana_name(), "Etc/UTC");
        // The default is the name.
        assert_eq!(minimal().iana_name(), "Minimal");
        need_tz!();
        assert_eq!(ny_zone().iana_name(), "America/New_York");
    }
    "L275" => zone_is_universal {
        assert!(TimeZone::UTC.is_universal());
        assert!(TimeZone::fixed(-300).unwrap().is_universal());
        assert!(!TimeZone::system().is_universal());
        need_tz!();
        assert!(!ny_zone().is_universal());
    }
    "L276" => zone_offset_name {
        let fixed = TimeZone::fixed(330).unwrap();
        assert_eq!(fixed.offset_name(TS, OffsetNameFormat::Short, &en()).as_deref(), Some("UTC+5:30"));
        assert_eq!(fixed.offset_name(TS, OffsetNameFormat::Long, &en()).as_deref(), Some("UTC+5:30"));
        need_tz!();
        let z = ny_zone();
        assert_eq!(z.offset_name(TS, OffsetNameFormat::Short, &en()).as_deref(), Some("EDT"));
        assert_eq!(z.offset_name(TS, OffsetNameFormat::Long, &en()).as_deref(), Some("Eastern Daylight Time"));
        assert_eq!(z.offset_name(WINTER, OffsetNameFormat::Short, &en()).as_deref(), Some("EST"));
        assert_eq!(z.offset_name(WINTER, OffsetNameFormat::Long, &en()).as_deref(), Some("Eastern Standard Time"));
        let la = TimeZone::iana("America/Los_Angeles").unwrap();
        assert_eq!(la.offset_name(TS, OffsetNameFormat::Short, &en()).as_deref(), Some("PDT"));
        let paris = TimeZone::iana("Europe/Paris").unwrap();
        assert_eq!(
            paris.offset_name(TS, OffsetNameFormat::Long, &en()).as_deref(),
            Some("Central European Summer Time")
        );
    }
    "L277" => zone_format_offset {
        let fixed = TimeZone::fixed(330).unwrap();
        assert_eq!(fixed.format_offset(TS, OffsetStyle::Narrow), "+5:30");
        assert_eq!(fixed.format_offset(TS, OffsetStyle::Short), "+05:30");
        assert_eq!(fixed.format_offset(TS, OffsetStyle::Techie), "+0530");
        assert_eq!(TimeZone::UTC.format_offset(TS, OffsetStyle::Narrow), "+0");
        need_tz!();
        let z = ny_zone();
        assert_eq!(z.format_offset(TS, OffsetStyle::Narrow), "-4");
        assert_eq!(z.format_offset(TS, OffsetStyle::Short), "-04:00");
        assert_eq!(z.format_offset(TS, OffsetStyle::Techie), "-0400");
    }
    "L278" => zone_offset {
        assert_eq!(TimeZone::fixed(330).unwrap().offset(TS), 330.0);
        assert_eq!(minimal().offset(TS), 120.0);
        assert_eq!(minimal().offset(0), 60.0);
        need_tz!();
        assert_eq!(ny_zone().offset(TS), -240.0);
        assert_eq!(ny_zone().offset(WINTER), -300.0);
        // R§3.3: local mean time has seconds (-4:56:02).
        assert_eq!(ny_zone().offset_seconds(-5_364_662_400_000), -17_762);
        assert_eq!(ny_zone().offset(-5_364_662_400_000), -296.033_333_333_333_36);
    }
    "L279" => zone_equals {
        assert!(TimeZone::fixed(60).unwrap().equals(&TimeZone::fixed(60).unwrap()));
        assert!(!TimeZone::fixed(60).unwrap().equals(&TimeZone::fixed(120).unwrap()));
        assert!(minimal().equals(&minimal()));
        assert!(!minimal().equals(&TimeZone::UTC));
        need_tz!();
        assert!(ny_zone().equals(&ny_zone()));
        assert!(!ny_zone().equals(&TimeZone::iana("Europe/Paris").unwrap()));
        assert!(!TimeZone::UTC.equals(&TimeZone::iana("UTC").unwrap()));
    }
    "L280" => zone_is_valid {
        assert!(TimeZone::UTC.is_valid());
        assert!(minimal().is_valid());
        assert!(FixedOffsetZone::instance(330).unwrap().is_valid());
        need_tz!();
        assert!(ny_zone().is_valid());
    }
    "L281" => custom_zones_everywhere {
        let d = DateTime::from_millis_with(TS, &DateTimeOptions::new().zone(minimal())).unwrap();
        assert_eq!(d.to_iso(), "2014-08-06T19:07:04.054+02:00");
        assert_eq!(d.zone_name(), "Minimal");
        assert!(!d.is_offset_fixed());
        let moved = DateTime::from_millis(TS).unwrap().set_zone(minimal()).unwrap();
        assert_eq!(moved.hour(), 19);
        let parsed = DateTime::from_iso_with("1999-06-01T12:00", &DateTimeOptions::new().zone(minimal())).unwrap();
        assert_eq!(parsed.to_iso(), "1999-06-01T12:00:00.000+01:00");
        // As the default zone.
        let _g = Settings::scoped(SettingsOverride::new().zone(minimal()).unwrap());
        assert_eq!(DateTime::now().to_iso(), "2020-07-15T14:34:56.789+02:00");
        assert_eq!(DateTime::local_ymd(2017, 5, 25).unwrap().offset(), 120);
    }
    "L282" => iana_zone_create {
        need_tz!();
        let z = IanaZone::create("america/new_york").unwrap();
        assert_eq!(z.name(), "America/New_York");
        assert_eq!(z.offset(TS), -240.0);
        reason(IanaZone::create("Fantasia/Castle"), "unsupported zone");
    }
    "L283" => iana_zone_is_valid_zone {
        assert!(!IanaZone::is_valid_zone("Fantasia/Castle"));
        assert!(!IanaZone::is_valid_zone("Sport~~blorp"));
        need_tz!();
        assert!(IanaZone::is_valid_zone("America/New_York"));
        assert!(IanaZone::is_valid_zone("Europe/Paris"));
    }
    "L285" => iana_zone_normalize_zone {
        assert_eq!(IanaZone::normalize_zone("Blorp"), None);
        need_tz!();
        assert_eq!(IanaZone::normalize_zone("america/NEW_york").as_deref(), Some("America/New_York"));
    }
    "L286" => iana_zone_reset_cache {
        need_tz!();
        let before = IanaZone::create("Asia/Tokyo").unwrap().offset(TS);
        IanaZone::reset_cache();
        assert_eq!(IanaZone::create("Asia/Tokyo").unwrap().offset(TS), before);
        assert_eq!(before, 540.0);
    }
    "L287" => iana_zone_properties {
        need_tz!();
        let z = IanaZone::create("America/New_York").unwrap();
        assert_eq!(z.kind(), ZoneKind::Iana);
        assert!(!z.is_universal());
        assert!(z.is_valid());
        assert!(z.equals(&IanaZone::create("America/New_York").unwrap()));
        assert!(!z.equals(&IanaZone::create("America/Chicago").unwrap()));
        assert_eq!(z.offset_name(TS, OffsetNameFormat::Short, &en()).as_deref(), Some("EDT"));
    }
    "L288" => fixed_offset_utc_instance {
        let z = FixedOffsetZone::UTC;
        assert_eq!((z.name().as_str(), z.offset_minutes()), ("UTC", 0));
        assert_eq!(z.offset(TS), 0.0);
        assert!(z.equals(&FixedOffsetZone::instance(0).unwrap()));
    }
    "L289" => fixed_offset_instance {
        let z = FixedOffsetZone::instance(-300).unwrap();
        assert_eq!(z.name(), "UTC-5");
        assert_eq!(z.offset(TS), -300.0);
        assert_eq!(z.kind().as_str(), "fixed");
        let d = DateTime::from_millis_with(TS, &DateTimeOptions::new().zone(z)).unwrap();
        assert_eq!(d.to_iso(), "2014-08-06T12:07:04.054-05:00");
    }
    "L290" => fixed_offset_parse_specifier {
        assert_eq!(FixedOffsetZone::parse_specifier("UTC+6").unwrap().name(), "UTC+6");
        assert_eq!(FixedOffsetZone::parse_specifier("UTC-5:30").unwrap().offset_minutes(), -330);
        assert_eq!(FixedOffsetZone::parse_specifier("utc+06:00").unwrap().name(), "UTC+6");
        assert!(FixedOffsetZone::parse_specifier("blorp").is_none());
    }
    "L291" => fixed_offset_naming {
        let z = FixedOffsetZone::instance(330).unwrap();
        assert_eq!(z.name(), "UTC+5:30");
        assert_eq!(z.offset_name(TS, OffsetNameFormat::Short, &en()).as_deref(), Some("UTC+5:30"));
        assert!(z.is_universal());
        assert!(z.is_valid());
        assert_eq!(z.format_offset(0, OffsetStyle::Short), "+05:30");
        assert_eq!(FixedOffsetZone::UTC.iana_name(), "Etc/UTC");
        assert_eq!(FixedOffsetZone::instance(-180).unwrap().iana_name(), "Etc/GMT+3");
        assert_eq!(FixedOffsetZone::instance(180).unwrap().iana_name(), "Etc/GMT-3");
        // Quirk 24: Luxon invents "Etc/GMT-5:30", a name no database has.
        assert_eq!(z.iana_name(), "+05:30");
    }
    "L292" => system_zone {
        let z = SystemZone::instance();
        assert_eq!(z.kind(), ZoneKind::System);
        assert!(!z.is_universal());
        assert!(z.is_valid());
        assert!(!z.name().is_empty());
        let offset = z.offset_seconds(TS);
        assert!((-86_400..=86_400).contains(&offset));
        assert_eq!(z.offset(TS), f64::from(offset) / 60.0);
        assert!(z.equals(&SystemZone::instance()));
        let d = DateTime::from_millis_with(TS, &DateTimeOptions::new().zone(z)).unwrap();
        assert_eq!(d.offset_seconds(), offset);
    }
    "L293" => invalid_zone_is_an_error {
        for bad in ["bogus", "America/Blorp", "UTC+25:99x"] {
            let e = bad.to_zone().unwrap_err();
            assert_eq!(e.kind(), ErrorKind::UnsupportedZone, "{bad}");
            assert_eq!(e.reason(), "unsupported zone");
            assert_eq!(e.explanation(), Some(format!("the zone \"{bad}\" is not supported")));
        }
        reason(DateTime::from_millis_with(0, &DateTimeOptions::new().zone("bogus")), "unsupported zone");
    }
    "L294" => zone_specifiers {
        // R§6.1.
        assert_eq!(TimeZone::parse("utc").unwrap().name(), "UTC");
        assert_eq!(TimeZone::parse("GMT").unwrap().name(), "UTC");
        assert_eq!(TimeZone::parse("UTC+3").unwrap().name(), "UTC+3");
        assert_eq!(TimeZone::parse("utc-5:30").unwrap().offset(0), -330.0);
        assert_eq!(120.to_zone().unwrap().name(), "UTC+2");
        assert_eq!(TimeZone::parse("local").unwrap().kind(), ZoneKind::System);
        assert_eq!(TimeZone::parse("system").unwrap().kind(), ZoneKind::System);
        assert!(TimeZone::parse("default").unwrap().equals(&Settings::default_zone()));
        assert_eq!("UTC+3".parse::<TimeZone>().unwrap().name(), "UTC+3");
        assert!(TimeZone::parse("blorp").is_err());
        assert!(TimeZone::UTC.to_zone().unwrap().equals(&TimeZone::UTC));
        need_tz!();
        assert_eq!(TimeZone::parse("Europe/Paris").unwrap().kind(), ZoneKind::Iana);
        assert_eq!(TimeZone::parse("default").unwrap().name(), "America/New_York");
        assert_eq!(TimeZone::parse("europe/paris").unwrap().name(), "Europe/Paris");
    }
    "L295" => settings_now {
        assert_eq!(Settings::now(), FIXED_NOW);
        {
            let _g = Settings::scoped(SettingsOverride::new().clock(|| 1000));
            assert_eq!(Settings::now(), 1000);
            assert_eq!(DateTime::now().to_millis(), 1000);
        }
        let seen = with_process_settings(|| {
            Settings::set_now(|| 86_400_000);
            let pinned = (Settings::now(), DateTime::utc_now().to_iso());
            Settings::reset_now();
            (pinned, Settings::now())
        });
        assert_eq!(seen.0, (86_400_000, "1970-01-02T00:00:00.000Z".to_string()));
        // Back on the system clock: some time after this test was written.
        assert!(seen.1 > 1_700_000_000_000);
    }
    "L296" => settings_default_zone {
        {
            let _g = Settings::scoped(SettingsOverride::new().zone("UTC+3").unwrap());
            assert_eq!(Settings::default_zone().name(), "UTC+3");
            assert_eq!(DateTime::local_ymd(2017, 5, 25).unwrap().to_iso(), "2017-05-25T00:00:00.000+03:00");
        }
        let seen = with_process_settings(|| {
            let initial = Settings::default_zone().kind();
            Settings::set_default_zone("UTC-5").unwrap();
            let set = Settings::default_zone().name();
            let local = DateTime::local_ymd(2017, 5, 25).unwrap().to_iso();
            let bad = Settings::set_default_zone("bogus").is_err();
            Settings::set_default_zone("system").unwrap();
            (initial, set, local, bad, Settings::default_zone().kind())
        });
        assert_eq!(
            seen,
            (
                ZoneKind::System,
                "UTC-5".to_string(),
                "2017-05-25T00:00:00.000-05:00".to_string(),
                true,
                ZoneKind::System
            )
        );
    }
    "L297" => settings_default_locale {
        assert_eq!(Settings::default_locale(), None);
        {
            let _g = Settings::scoped(SettingsOverride::new().locale("en-GB"));
            assert_eq!(Settings::default_locale().as_deref(), Some("en-GB"));
            assert_eq!(dtu().locale(), "en-GB");
            assert_eq!(dtu().to_locale_string(xtime::FormatOptions::DATE_SHORT), "06/08/2014");
        }
        let seen = with_process_settings(|| {
            Settings::set_default_locale(Some("en-GB"));
            let d = DateTime::utc_ymd(2014, 8, 6).unwrap();
            let set = (Settings::default_locale(), d.to_locale_string(xtime::FormatOptions::DATE_MED));
            Settings::set_default_locale(None);
            (set, Settings::default_locale())
        });
        assert_eq!(seen, ((Some("en-GB".to_string()), "6 Aug 2014".to_string()), None));
        need_locales!();
        let _g = Settings::scoped(SettingsOverride::new().locale("fr"));
        assert_eq!(dtu().to_format("LLLL"), "août");
    }
    "L298" => settings_default_numbering_system {
        assert_eq!(Settings::default_numbering_system(), None);
        {
            let _g = Settings::scoped(SettingsOverride::new().numbering_system(NumberingSystem::Arab));
            assert_eq!(Settings::default_numbering_system(), Some(NumberingSystem::Arab));
            assert_eq!(dtu().to_format("yyyy-MM-dd"), "٢٠١٤-٠٨-٠٦");
        }
        let seen = with_process_settings(|| {
            Settings::set_default_numbering_system(Some(NumberingSystem::Beng));
            let set = DateTime::utc_ymd(2014, 8, 6).unwrap().to_format("d");
            Settings::set_default_numbering_system(None);
            (set, Settings::default_numbering_system())
        });
        assert_eq!(seen, ("৬".to_string(), None));
    }
    "L299" => settings_default_output_calendar {
        assert_eq!(Settings::default_output_calendar(), None);
        {
            let _g = Settings::scoped(SettingsOverride::new().output_calendar(Calendar::Buddhist));
            assert_eq!(Settings::default_output_calendar(), Some(Calendar::Buddhist));
            assert_eq!(dtu().to_format("yyyy"), "2557");
        }
        let seen = with_process_settings(|| {
            Settings::set_default_output_calendar(Some(Calendar::Roc));
            let set = DateTime::utc_ymd(2014, 8, 6).unwrap().to_format("y");
            Settings::set_default_output_calendar(None);
            (set, Settings::default_output_calendar())
        });
        assert_eq!(seen, ("103".to_string(), None));
    }
    "L300" => settings_default_week_settings {
        assert_eq!(Settings::default_week_settings(), None);
        let ws = WeekSettings::new(3, 1, &[3]).unwrap();
        assert_eq!((ws.first_day(), ws.minimal_days(), ws.weekend()), (3, 1, vec![3]));
        {
            let _g = Settings::scoped(SettingsOverride::new().week_settings(ws));
            assert_eq!(Settings::default_week_settings(), Some(ws));
            // Wednesday becomes the first day of the week and the weekend.
            assert_eq!(dtu().local_weekday(), 1);
            assert!(dtu().is_weekend());
        }
        // Validation (R§2.5).
        for bad in [WeekSettings::new(0, 4, &[6, 7]), WeekSettings::new(1, 8, &[6, 7]), WeekSettings::new(1, 4, &[9])] {
            let e = bad.unwrap_err();
            assert_eq!((e.kind(), e.reason().as_ref()), (ErrorKind::InvalidArgument, "Invalid week settings"));
        }
        let seen = with_process_settings(move || {
            Settings::set_default_week_settings(Some(ws));
            let set = DateTime::utc_ymd(2014, 8, 6).unwrap().local_weekday();
            Settings::set_default_week_settings(None);
            (set, DateTime::utc_ymd(2014, 8, 6).unwrap().local_weekday())
        });
        assert_eq!(seen, (1, 4));
    }
    "L301" => settings_two_digit_cutoff_year {
        assert_eq!(Settings::two_digit_cutoff_year(), 60);
        {
            // Stored modulo 100 (R§7.5 row 23).
            let _g = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(2050));
            assert_eq!(Settings::two_digit_cutoff_year(), 50);
            assert_eq!(ff("50", "yy").year(), 2050);
            assert_eq!(ff("51", "yy").year(), 1951);
        }
        let seen = with_process_settings(|| {
            Settings::set_two_digit_cutoff_year(2030);
            let set = Settings::two_digit_cutoff_year();
            Settings::reset();
            (set, Settings::two_digit_cutoff_year())
        });
        assert_eq!(seen, (30, 60));
    }
    "L302" => settings_throw_on_invalid {
        // Always on: an invalid value is an `Err`, never a silently invalid object.
        assert!(Settings::throw_on_invalid());
        let e = DateTime::from_object_with(dobj().month(13), &uo()).unwrap_err();
        assert_eq!(
            format!("Invalid DateTime: {e}"),
            "Invalid DateTime: unit out of range: you specified 13 (of type number) as a month, which is invalid"
        );
    }
    "L303" => settings_reset_caches {
        need_tz!();
        let before = ny("2017-03-12T02:30").to_iso();
        Settings::reset_caches();
        assert_eq!(ny("2017-03-12T02:30").to_iso(), before);
        assert_eq!(before, "2017-03-12T03:30:00.000-04:00");
        assert_eq!(dtu().set_locale("en-GB").to_locale_string(xtime::FormatOptions::DATE_MED), "6 Aug 2014");
    }
    "L304" => info_has_dst {
        assert!(!Info::has_dst("utc").unwrap());
        assert!(!Info::has_dst(TimeZone::fixed(60).unwrap()).unwrap());
        reason(Info::has_dst("bogus"), "unsupported zone");
        need_tz!();
        // R§7.2 row 19.
        assert!(Info::has_dst("America/New_York").unwrap());
        assert!(!Info::has_dst("Asia/Tokyo").unwrap());
        assert!(Info::has_dst("Australia/Sydney").unwrap());
    }
    "L305" => info_is_valid_iana_zone {
        assert!(!Info::is_valid_iana_zone("Blorp/Blah"));
        assert!(!Info::is_valid_iana_zone(""));
        need_tz!();
        assert!(Info::is_valid_iana_zone("Europe/Paris"));
        assert!(Info::is_valid_iana_zone("America/New_York"));
    }
    "L306" => info_normalize_zone {
        assert_eq!(Info::normalize_zone("utc").unwrap().name(), "UTC");
        assert_eq!(Info::normalize_zone("UTC+3").unwrap().name(), "UTC+3");
        assert_eq!(Info::normalize_zone(120).unwrap().name(), "UTC+2");
        assert_eq!(Info::normalize_zone("local").unwrap().kind(), ZoneKind::System);
        assert_eq!(Info::normalize_zone(FixedOffsetZone::UTC).unwrap().name(), "UTC");
        reason(Info::normalize_zone("blorp"), "unsupported zone");
        need_tz!();
        assert_eq!(Info::normalize_zone("Europe/Paris").unwrap().kind(), ZoneKind::Iana);
        assert_eq!(Info::normalize_zone("default").unwrap().name(), "America/New_York");
    }
    "L307" => info_get_start_of_week {
        let s = |tag: &str| Info::get_start_of_week(&loc(tag));
        assert_eq!(Info::get_start_of_week(&LocaleOptions::new()), 7);
        assert_eq!((s("en-US"), s("de"), s("fr"), s("en-GB")), (7, 1, 1, 1));
        assert_eq!((s("pt-BR"), s("ja"), s("ar-EG")), (7, 7, 6));
        let ws = WeekSettings::new(3, 1, &[3]).unwrap();
        assert_eq!(Info::get_start_of_week(&LocaleOptions::new().week_settings(ws)), 3);
    }
    "L308" => info_get_minimum_days_in_first_week {
        let m = |tag: &str| Info::get_minimum_days_in_first_week(&loc(tag));
        assert_eq!((m("en-US"), m("de"), m("fr"), m("en-GB")), (1, 4, 4, 4));
    }
    "L309" => info_get_weekend_weekdays {
        let w = |tag: &str| Info::get_weekend_weekdays(&loc(tag));
        assert_eq!(w("en-US"), [6, 7]);
        assert_eq!(w("de"), [6, 7]);
        assert_eq!(w("he"), [5, 6]);
        assert_eq!(w("ar-EG"), [5, 6]);
    }
    "L310" => info_months {
        let en = loc("en-US");
        assert_eq!(
            join(Info::months(MonthWidth::Long, &en)),
            "January,February,March,April,May,June,July,August,September,October,November,December"
        );
        assert_eq!(join(Info::months(MonthWidth::Short, &en)), "Jan,Feb,Mar,Apr,May,Jun,Jul,Aug,Sep,Oct,Nov,Dec");
        assert_eq!(join(Info::months(MonthWidth::Narrow, &en)), "J,F,M,A,M,J,J,A,S,O,N,D");
        assert_eq!(join(Info::months(MonthWidth::Numeric, &en)), "1,2,3,4,5,6,7,8,9,10,11,12");
        assert_eq!(join(Info::months(MonthWidth::TwoDigit, &en)), "01,02,03,04,05,06,07,08,09,10,11,12");
        need_locales!();
        assert_eq!(
            join(Info::months(MonthWidth::Long, &loc("fr"))),
            "janvier,février,mars,avril,mai,juin,juillet,août,septembre,octobre,novembre,décembre"
        );
        assert_eq!(
            join(Info::months(MonthWidth::Short, &loc("de"))),
            "Jan,Feb,Mär,Apr,Mai,Jun,Jul,Aug,Sep,Okt,Nov,Dez"
        );
        assert_eq!(Info::months(MonthWidth::Long, &loc("ru"))[..3], ["январь", "февраль", "март"]);
    }
    "L311" => info_months_format {
        assert_eq!(Info::months_format(MonthWidth::Long, &loc("en-US"))[7], "August");
        assert_eq!(Info::months_format(MonthWidth::Short, &loc("en-GB"))[8], "Sept");
        need_locales!();
        assert_eq!(Info::months_format(MonthWidth::Long, &loc("ru"))[..3], ["января", "февраля", "марта"]);
        assert_eq!(Info::months_format(MonthWidth::Short, &loc("fr"))[1], "févr.");
    }
    "L312" => info_weekdays {
        let en = loc("en-US");
        assert_eq!(
            join(Info::weekdays(TextWidth::Long, &en)),
            "Monday,Tuesday,Wednesday,Thursday,Friday,Saturday,Sunday"
        );
        assert_eq!(join(Info::weekdays(TextWidth::Short, &en)), "Mon,Tue,Wed,Thu,Fri,Sat,Sun");
        assert_eq!(join(Info::weekdays(TextWidth::Narrow, &en)), "M,T,W,T,F,S,S");
        need_locales!();
        assert_eq!(
            join(Info::weekdays(TextWidth::Long, &loc("fr"))),
            "lundi,mardi,mercredi,jeudi,vendredi,samedi,dimanche"
        );
    }
    "L313" => info_weekdays_format {
        assert_eq!(Info::weekdays_format(TextWidth::Long, &loc("en-US"))[2], "Wednesday");
        assert_eq!(join(Info::weekdays_format(TextWidth::Short, &loc("en-US"))), "Mon,Tue,Wed,Thu,Fri,Sat,Sun");
        need_locales!();
        assert_eq!(join(Info::weekdays_format(TextWidth::Short, &loc("es"))), "lun,mar,mié,jue,vie,sáb,dom");
    }
    "L314" => info_meridiems {
        assert_eq!(Info::meridiems(&loc("en-US")), ["AM", "PM"]);
        need_locales!();
        assert_eq!(Info::meridiems(&loc("ja")), ["午前", "午後"]);
    }
    "L315" => info_eras {
        let en = loc("en-US");
        assert_eq!(Info::eras(TextWidth::Short, &en), ["BC", "AD"]);
        assert_eq!(Info::eras(TextWidth::Long, &en), ["Before Christ", "Anno Domini"]);
        assert_eq!(Info::eras(TextWidth::Narrow, &en), ["B", "A"]);
        need_locales!();
        assert_eq!(Info::eras(TextWidth::Long, &loc("fr")), ["avant Jésus-Christ", "après Jésus-Christ"]);
    }
    "L316" => info_features {
        let f = Info::features();
        assert!(f.relative);
        assert!(f.locale_week);
        assert_eq!(f.embedded_tzdb, xtime::TZDB_VERSION.is_some());
    }
    "L317" => invalid_date_time_error {
        let e: Error = DateTime::from_object_with(dobj().month(13), &uo()).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::UnitOutOfRange);
        assert_eq!(
            e.to_string(),
            "unit out of range: you specified 13 (of type number) as a month, which is invalid"
        );
        let boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(e);
        assert!(boxed.to_string().starts_with("unit out of range"));
    }
    "L318" => invalid_interval_error {
        let e = Interval::from_date_times(&ud(2017, 1, 1), &ud(2016, 1, 1)).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::EndBeforeStart);
        assert_eq!(
            e.to_string(),
            "end before start: The end of an interval must be after its start, \
             but you had start=2017-01-01T00:00:00.000Z and end=2016-01-01T00:00:00.000Z"
        );
    }
    "L319" => invalid_duration_error {
        let e = Duration::from_iso("bad").unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Unparsable);
        assert_eq!(e.to_string(), "unparsable: the input \"bad\" can't be parsed as ISO 8601");
    }
    "L320" => conflicting_specification_error {
        let e = DateTime::from_format_with("13:07 PM", "H:mm a", &uo()).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::ConflictingSpecification);
        assert_eq!(e.to_string(), "Can't include meridiem when specifying 24-hour format");
        let e = DateTime::from_object_with(dobj().ordinal(5).month(3), &uo()).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::ConflictingSpecification);
    }
    "L321" => invalid_unit_error {
        let e = "fortnight".parse::<Unit>().unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidUnit);
        assert_eq!(e.to_string(), "Invalid unit fortnight");
        assert_eq!(e, Error::InvalidUnit("fortnight".to_string()));
    }
    "L322" => invalid_argument_error {
        let e = xtime::DurationObject::from_pairs(&[("hours", f64::INFINITY)]).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidArgument);
        assert_eq!(e.to_string(), "Invalid unit value Infinity");
        let e = WeekSettings::new(9, 1, &[]).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidArgument);
    }
    "L323" => zone_is_abstract {
        // Luxon's base class throws `ZoneIsAbstractError` from every member
        // a subclass forgot. A Rust `impl Zone` cannot forget the required
        // members, and the provided ones work from them.
        let z = Minimal;
        assert_eq!(z.iana_name(), "Minimal");
        assert_eq!(z.offset(0), 60.0);
        assert_eq!(z.format_offset(TS, OffsetStyle::Short), "+02:00");
        assert_eq!(z.format_offset(0, OffsetStyle::Techie), "+0100");
        assert!(z.is_valid());
        assert!(z.equals(&Minimal));
        // The provided local-time resolution finds the transition at 2000-01-01T00:00Z.
        let d = DateTime::from_iso_with("2000-01-01T01:30", &DateTimeOptions::new().zone(minimal())).unwrap();
        assert!(d.was_hole());
        assert_eq!(d.to_iso(), "2000-01-01T02:30:00.000+02:00");
    }
}
