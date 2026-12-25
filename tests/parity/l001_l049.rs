// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L001–L049: module exports, DateTime constructors and static utilities.

use crate::common::FIXED_NOW;
use crate::support::*;
use std::any::Any;
use std::sync::Arc;
use std::time::{Duration as StdDuration, SystemTime, UNIX_EPOCH};
use xtime::{
    Calendar, DateField, DateObject, DateTime, DateTimeOptions, Duration, ErrorKind,
    FixedOffsetZone, FormatOptions, IanaZone, Info, Interval, Locale, LocaleOptions, MatchValue,
    NumberingSystem, OffsetNameFormat, Settings, SettingsOverride, SystemZone, TimeZone,
    TokenParser, WeekSettings, Zone, ZoneKind,
};

/// A user-defined zone: UTC+01:23, the way a Luxon user subclasses `Zone`.
#[derive(Debug)]
struct OddZone;

impl Zone for OddZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("odd")
    }
    fn name(&self) -> String {
        "Odd/Zone".to_string()
    }
    fn is_universal(&self) -> bool {
        true
    }
    fn offset_seconds(&self, _ts: i64) -> i32 {
        83 * 60
    }
    fn offset_name(&self, _ts: i64, _format: OffsetNameFormat, _l: &Locale) -> Option<String> {
        Some("ODD".to_string())
    }
}

cases! {
    "L001" => version {
        assert_eq!(xtime::LUXON_PARITY_VERSION, "3.7.2");
        assert_eq!(xtime::VERSION, "2026.12.0");
    }
    "L002" => export_datetime {
        let d: DateTime = DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap();
        assert_eq!(d.to_iso(), "2017-05-25T09:10:11.012Z");
    }
    "L003" => export_duration {
        let d: Duration = Duration::from_millis(5_400_000);
        assert_eq!(d.shift_to([xtime::Unit::Hour, xtime::Unit::Minute]).to_iso(), "PT1H30M");
    }
    "L004" => export_interval {
        let i: Interval = iv("2017-01-01", "2017-01-10");
        assert_eq!(i.to_iso_date(), "2017-01-01/2017-01-10");
    }
    "L005" => export_info {
        assert_eq!(Info::months(xtime::MonthWidth::Short, &loc("en-US"))[7], "Aug");
    }
    "L006" => export_settings {
        assert_eq!(Settings::now(), FIXED_NOW);
        assert_eq!(Settings::two_digit_cutoff_year(), 60);
    }
    "L007" => export_zone_trait {
        let zone = TimeZone::custom(Arc::new(OddZone));
        let d = DateTime::from_millis_with(0, &DateTimeOptions::new().zone(zone)).unwrap();
        assert_eq!(d.to_iso(), "1970-01-01T01:23:00.000+01:23");
        assert_eq!(d.zone_name(), "Odd/Zone");
        assert_eq!(d.offset(), 83);
    }
    "L008" => export_fixed_offset_zone {
        let z = FixedOffsetZone::instance(330).unwrap();
        assert_eq!(z.name(), "UTC+5:30");
        assert_eq!(z.offset(0), 330.0);
    }
    "L009" => export_iana_zone {
        need_tz!();
        let z = IanaZone::create("America/New_York").unwrap();
        assert_eq!(z.name(), "America/New_York");
        assert_eq!(z.offset(1_407_344_824_054), -240.0);
    }
    "L010" => invalid_zone_is_an_error {
        let e = TimeZone::parse("bogus").unwrap_err();
        assert_eq!(e.kind(), ErrorKind::UnsupportedZone);
        assert_eq!(e.reason(), "unsupported zone");
        assert_eq!(e.explanation().as_deref(), Some("the zone \"bogus\" is not supported"));
    }
    "L011" => export_system_zone {
        let z = SystemZone::instance();
        assert_eq!(z.kind(), ZoneKind::System);
        assert_eq!(z.kind().as_str(), "system");
        assert!(!z.is_universal());
        assert!(!z.name().is_empty());
    }
    "L012" => now {
        let d = DateTime::now();
        assert_eq!(d.to_millis(), FIXED_NOW);
        assert!(d.zone().equals(&Settings::default_zone()));
        assert_eq!(d.locale(), "en-US");
        need_tz!();
        assert_eq!(d.to_iso(), "2020-07-15T08:34:56.789-04:00");
        assert_eq!(d.zone_name(), "America/New_York");
    }
    "L013" => local_without_arguments_is_now {
        let _g = Settings::scoped(SettingsOverride::new().zone("UTC+3").unwrap());
        assert_eq!(DateTime::now().to_iso(), "2020-07-15T15:34:56.789+03:00");
    }
    "L014" => local_components {
        need_tz!();
        assert_eq!(
            DateTime::local(2017, 5, 25, 9, 10, 11, 12).unwrap().to_iso(),
            "2017-05-25T09:10:11.012-04:00"
        );
        assert_eq!(DateTime::local_ymd(2017, 1, 5).unwrap().to_iso(), "2017-01-05T00:00:00.000-05:00");
        // Missing lower units default to their minimum.
        let d = DateTime::local_with(dobj().year(2017), &DateTimeOptions::new()).unwrap();
        assert_eq!(d.to_iso(), "2017-01-01T00:00:00.000-05:00");
        invalid(
            DateTime::local_ymd(2017, 2, 30),
            "unit out of range",
            Some("you specified 30 (of type number) as a day, which is invalid"),
        );
    }
    "L015" => local_with_options {
        need_tz!();
        let o = DateTimeOptions::new().zone("Europe/Paris").locale("fr");
        let d = DateTime::local_with(DateObject::ymd(2017, 5, 25), &o).unwrap();
        assert_eq!(d.to_iso(), "2017-05-25T00:00:00.000+02:00");
        assert_eq!(d.locale(), "fr");
        invalid(
            DateTime::local_with(DateObject::ymd(2017, 1, 1), &DateTimeOptions::new().zone("bogus")),
            "unsupported zone",
            Some("the zone \"bogus\" is not supported"),
        );
    }
    "L016" => utc_now {
        let d = DateTime::utc_now();
        assert_eq!(d.to_iso(), "2020-07-15T12:34:56.789Z");
        assert_eq!(d.zone_name(), "UTC");
    }
    "L017" => utc_components {
        let d = DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap();
        assert_eq!(d.to_millis(), 1_495_703_411_012);
        assert_eq!(d.zone_name(), "UTC");
        // R§7.1 row 26: utc(2017, undefined, 5).
        let d = DateTime::utc_with(dobj().year(2017).day(5), &LocaleOptions::new()).unwrap();
        assert_eq!(d.to_iso(), "2017-01-05T00:00:00.000Z");
        invalid(
            DateTime::utc_ymd(2017, 13, 1),
            "unit out of range",
            Some("you specified 13 (of type number) as a month, which is invalid"),
        );
        let fr = DateTime::utc_with(DateObject::ymd(2017, 1, 1), &loc("fr")).unwrap();
        assert_eq!(fr.locale(), "fr");
    }
    "L018" => from_system_time {
        let t = UNIX_EPOCH + StdDuration::from_millis(1_407_344_824_054);
        let d = DateTime::from_system_time_with(t, &uo()).unwrap();
        assert_eq!(d.to_iso(), "2014-08-06T17:07:04.054Z");
        let before = UNIX_EPOCH - StdDuration::from_millis(1);
        assert_eq!(DateTime::from_system_time(before).unwrap().to_millis(), -1);
        let converted: DateTime = DateTime::try_from(t).unwrap();
        assert_eq!(converted.to_millis(), 1_407_344_824_054);
        // Luxon: an invalid Date is "invalid input"; here an instant outside the range.
        // (Where `SystemTime` itself ends earlier, as on Windows, there is no such value.)
        let far = SystemTime::UNIX_EPOCH.checked_add(StdDuration::from_secs(8_640_000_000_001));
        if let Some(far) = far {
            assert!(DateTime::from_system_time(far).is_err());
        }
    }
    "L019" => from_millis {
        let o = uo();
        assert_eq!(
            DateTime::from_millis_with(8_640_000_000_000_000, &o).unwrap().to_iso(),
            "+275760-09-13T00:00:00.000Z"
        );
        assert_eq!(
            DateTime::from_millis_with(-8_640_000_000_000_000, &o).unwrap().to_iso(),
            "-271821-04-20T00:00:00.000Z"
        );
        invalid(DateTime::from_millis(8_640_000_000_000_001), "Timestamp out of range", None);
        assert_eq!(DateTime::from_millis(1_407_344_824_054).unwrap().to_millis(), 1_407_344_824_054);
    }
    "L020" => from_seconds {
        let d = DateTime::from_seconds_with(1.5, &uo()).unwrap();
        assert_eq!(d.to_iso(), "1970-01-01T00:00:01.500Z");
        assert_eq!(DateTime::from_seconds(1_407_344_824.054).unwrap().to_millis(), 1_407_344_824_054);
        assert!(DateTime::from_seconds(f64::NAN).is_err());
    }
    "L021" => from_object_gregorian {
        let d = DateTime::from_object_with(
            DateObject::ymd(2017, 5, 25).hms(9, 10, 11).millisecond(12),
            &uo(),
        )
        .unwrap();
        assert_eq!(d.to_iso(), "2017-05-25T09:10:11.012Z");
        // R§7.1 rows 1 and 8.
        invalid(
            DateTime::from_object_with(dobj().month(6).day(400), &uo()),
            "unit out of range",
            Some("you specified 400 (of type number) as a day, which is invalid"),
        );
        let midnight = DateTime::from_object_with(dobj().year(2017).hour(24), &uo()).unwrap();
        assert_eq!(midnight.to_iso(), "2017-01-02T00:00:00.000Z");
    }
    "L022" => from_object_iso_week {
        let d = DateTime::from_object_with(dobj().week_year(2016).week_number(2).weekday(3), &uo());
        assert_eq!(d.unwrap().to_iso(), "2016-01-13T00:00:00.000Z");
        invalid(
            DateTime::from_object_with(dobj().week_year(2016).week_number(53), &uo()),
            "unit out of range",
            Some("you specified 53 (of type number) as a week, which is invalid"),
        );
    }
    "L023" => from_object_ordinal {
        let d = DateTime::from_object_with(dobj().year(2005).ordinal(234), &uo()).unwrap();
        assert_eq!(d.to_iso(), "2005-08-22T00:00:00.000Z");
        let leap = DateTime::from_object_with(dobj().year(2000).ordinal(366), &uo()).unwrap();
        assert_eq!(leap.to_iso(), "2000-12-31T00:00:00.000Z");
        assert!(DateTime::from_object_with(dobj().year(2001).ordinal(366), &uo()).is_err());
    }
    "L024" => from_object_locale_week {
        let o = uo().locale("en-US");
        let d = DateTime::from_object_with(
            dobj().local_week_year(2022).local_week_number(1).local_weekday(1),
            &o,
        )
        .unwrap();
        assert_eq!(d.to_iso(), "2021-12-26T00:00:00.000Z");
    }
    "L025" => from_object_fill_rule {
        // R§3.4 step 9, now = 2020-07-15T12:34:56.789Z.
        let o = uo();
        let f = |obj: DateObject| DateTime::from_object_with(obj, &o).unwrap().to_iso();
        assert_eq!(f(dobj().hour(10)), "2020-07-15T10:00:00.000Z");
        assert_eq!(f(dobj().day(3)), "2020-07-03T00:00:00.000Z");
        assert_eq!(f(dobj().month(2)), "2020-02-01T00:00:00.000Z");
        assert_eq!(f(dobj().minute(5).millisecond(1)), "2020-07-15T12:05:00.001Z");
        assert_eq!(f(dobj()), "2020-07-15T12:34:56.789Z");
        assert_eq!(f(dobj().weekday(1)), "2020-07-13T00:00:00.000Z");
        assert_eq!(f(dobj().week_number(5)), "2020-01-27T00:00:00.000Z");
        assert_eq!(f(dobj().ordinal(5)), "2020-01-05T00:00:00.000Z");
    }
    "L026" => from_object_weekday_validates {
        let o = uo();
        invalid(
            DateTime::from_object_with(DateObject::ymd(2017, 5, 25).weekday(3), &o),
            "mismatched weekday",
            Some("you can't specify both a weekday of 3 and a date of 2017-05-25T00:00:00.000Z"),
        );
        let ok = DateTime::from_object_with(DateObject::ymd(2017, 5, 25).weekday(4), &o).unwrap();
        assert_eq!(ok.to_iso(), "2017-05-25T00:00:00.000Z");
    }
    "L027" => from_object_unit_names_and_values {
        let obj = DateObject::from_pairs(&[("weekNumbers", 7.0), ("WeekYears", 2016.0)]).unwrap();
        assert_eq!(obj.get(DateField::WeekNumber), Some(7));
        assert_eq!(obj.get(DateField::WeekYear), Some(2016));
        let obj = DateObject::from_pairs(&[("Years", 2017.0), ("MONTHS", 5.0)]).unwrap();
        let d = DateTime::from_object_with(obj, &uo()).unwrap();
        assert_eq!(d.to_iso(), "2017-05-01T00:00:00.000Z");
        // R§7.1 row 12 and row 11 (a value that is not a finite number).
        let e = DateObject::from_pairs(&[("blorp", 7.0)]).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidUnit);
        assert_eq!(e.reason(), "Invalid unit blorp");
        let e = DateObject::from_pairs(&[("hours", f64::NAN)]).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidArgument);
        assert_eq!(e.reason(), "Invalid unit value NaN");
        // R§7.1 row 9.
        invalid(
            DateObject::from_pairs(&[("year", 2017.0), ("day", 1.5)]),
            "unit out of range",
            Some("you specified 1.5 (of type number) as a day, which is invalid"),
        );
    }
    "L028" => from_object_conflicts {
        let o = uo();
        let e = DateTime::from_object_with(dobj().week_year(2016).year(2017), &o).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::ConflictingSpecification);
        assert_eq!(e.reason(), "Can't mix weekYear/weekNumber units with year/month/day or ordinals");
        let e = DateTime::from_object_with(dobj().ordinal(5).month(3), &o).unwrap_err();
        assert_eq!(e.reason(), "Can't mix ordinal dates with month/day");
        let e = DateTime::from_object_with(dobj().week_number(5).local_week_number(3), &o).unwrap_err();
        assert_eq!(e.reason(), "Cannot mix locale-based week fields with ISO-based week fields");
    }
    "L029" => from_iso {
        assert_eq!(iso("2016-05-25T09:08:34.123").to_iso(), "2016-05-25T09:08:34.123Z");
        assert_eq!(iso("2016-05-25T09:08:34.123+06:00").to_iso(), "2016-05-25T03:08:34.123Z");
        assert_eq!("2016-05-25T09:08:34.123Z".parse::<DateTime>().unwrap().to_millis(), 1_464_167_314_123);
        invalid(
            DateTime::from_iso("2016-05-25 09:24"),
            "unparsable",
            Some("the input \"2016-05-25 09:24\" can't be parsed as ISO 8601"),
        );
    }
    "L030" => from_rfc2822 {
        let d = DateTime::from_rfc2822_with("Tue, 01 Nov 2016 13:23:12 +0630", &uo()).unwrap();
        assert_eq!(d.to_iso(), "2016-11-01T06:53:12.000Z");
        invalid(
            DateTime::from_rfc2822("nope"),
            "unparsable",
            Some("the input \"nope\" can't be parsed as RFC 2822"),
        );
    }
    "L031" => from_http {
        for text in [
            "Sun, 06 Nov 1994 08:49:37 GMT",
            "Sunday, 06-Nov-94 08:49:37 GMT",
            "Sun Nov  6 08:49:37 1994",
        ] {
            let d = DateTime::from_http_with(text, &uo()).unwrap();
            assert_eq!(d.to_iso(), "1994-11-06T08:49:37.000Z", "{text}");
        }
        invalid(
            DateTime::from_http("nope"),
            "unparsable",
            Some("the input \"nope\" can't be parsed as HTTP"),
        );
    }
    "L032" => from_sql {
        let d = DateTime::from_sql_with("2017-05-15 09:24:15.123", &uo()).unwrap();
        assert_eq!(d.to_iso(), "2017-05-15T09:24:15.123Z");
        let d = DateTime::from_sql_with("2017-05-15 09:24:15 +05:30", &uo()).unwrap();
        assert_eq!(d.to_iso(), "2017-05-15T03:54:15.000Z");
        invalid(
            DateTime::from_sql("nope"),
            "unparsable",
            Some("the input \"nope\" can't be parsed as SQL"),
        );
    }
    "L033" => from_format {
        let d = DateTime::from_format_with("May 25 1982", "LLLL dd yyyy", &uo()).unwrap();
        assert_eq!(d.to_iso(), "1982-05-25T00:00:00.000Z");
        invalid(
            DateTime::from_format_with("2014  08", "yyyy MM", &uo()),
            "unparsable",
            Some("the input \"2014  08\" can't be parsed as format yyyy MM"),
        );
    }
    "L035" => from_format_explain {
        let x = DateTime::from_format_explain("May 25 1982", "LLLL dd yyyy", &uo());
        assert_eq!(x.input, "May 25 1982");
        let tokens: Vec<(bool, &str)> = x.tokens.iter().map(|t| (t.literal, t.val.as_str())).collect();
        assert_eq!(
            tokens,
            [(false, "LLLL"), (true, " "), (false, "dd"), (true, " "), (false, "yyyy")]
        );
        assert_eq!(
            x.raw_matches.as_deref(),
            Some(&["May".to_string(), " ".into(), "25".into(), " ".into(), "1982".into()][..])
        );
        assert_eq!(
            x.matches,
            [
                ('L', MatchValue::Number(5)),
                ('d', MatchValue::Number(25)),
                ('y', MatchValue::Number(1982))
            ]
        );
        assert_eq!(x.result, dobj().month(5).day(25).year(1982));
        assert!(x.zone.is_none());
        assert!(x.specific_offset.is_none());
        assert!(x.error.is_none());
        assert!(!x.pattern.is_empty());
        let bad = DateTime::from_format_explain("13:07 PM", "h:mm a", &uo());
        assert_eq!(
            bad.error.unwrap().reason(),
            "the 12-hour value \"13\" is not in the [1, 12] range"
        );
    }
    "L037" => build_format_parser {
        let p = TokenParser::new("yyyy-MM-dd HH:mm", &LocaleOptions::new()).unwrap();
        assert_eq!(p.format(), "yyyy-MM-dd HH:mm");
        assert_eq!(p.locale(), "en-US");
        let vals: Vec<&str> = p.tokens().iter().map(|t| t.val.as_str()).collect();
        assert_eq!(vals, ["yyyy", "-", "MM", "-", "dd", " ", "HH", ":", "mm"]);
        // As in Luxon, a conflicting format builds; using it reports the conflict.
        let conflicting = TokenParser::new("H:mm a", &LocaleOptions::new()).unwrap();
        let e = DateTime::from_format_parser("13:07 PM", &conflicting, &uo()).unwrap_err();
        assert_eq!(e.reason(), "Can't include meridiem when specifying 24-hour format");
        let fr = TokenParser::new("d MMMM yyyy", &loc("fr")).unwrap();
        assert_eq!(fr.locale(), "fr");
    }
    "L038" => from_format_parser {
        let p = TokenParser::new("yyyy-MM-dd HH:mm", &LocaleOptions::new()).unwrap();
        let d = DateTime::from_format_parser("2014-08-06 13:07", &p, &uo()).unwrap();
        assert_eq!(d.to_iso(), "2014-08-06T13:07:00.000Z");
        let again = DateTime::from_format_parser("1982-05-25 00:00", &p, &uo()).unwrap();
        assert_eq!(again.to_iso(), "1982-05-25T00:00:00.000Z");
        // R§7.5 row 26.
        let fr = TokenParser::new("yyyy", &loc("fr")).unwrap();
        let e = DateTime::from_format_parser("1982", &fr, &uo()).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidArgument);
        assert_eq!(
            e.reason(),
            "fromFormatParser called with a locale of Locale(en-US, null, null), \
             but the format parser was created for Locale(fr, null, null)"
        );
    }
    "L039" => invalid_constructor_is_an_error_value {
        let e = xtime::Error::custom("because", Some("it is".to_string()));
        assert_eq!(e.kind(), ErrorKind::Custom);
        assert_eq!(e.reason(), "because");
        assert_eq!(e.explanation().as_deref(), Some("it is"));
        // What Luxon's `DateTime.invalid(reason, explanation)` becomes: an `Err`.
        fn refuse() -> xtime::Result<DateTime> {
            Err(xtime::Error::custom("because", Some("it is".to_string())))
        }
        assert_eq!(refuse().unwrap_err(), e);
        assert_eq!(refuse().unwrap_err().to_string(), "because: it is");
    }
    "L040" => parse_option_zone {
        need_tz!();
        let tokyo = DateTimeOptions::new().zone("Asia/Tokyo");
        // No offset in the text: the zone interprets it.
        let d = DateTime::from_iso_with("2016-05-25T09:08:34.123", &tokyo).unwrap();
        assert_eq!(d.to_iso(), "2016-05-25T09:08:34.123+09:00");
        // An offset in the text: the instant is kept and shown in the zone.
        let d = DateTime::from_iso_with("2016-05-25T09:08:34.123+06:00", &tokyo).unwrap();
        assert_eq!(d.to_iso(), "2016-05-25T12:08:34.123+09:00");
        assert_eq!(d.zone_name(), "Asia/Tokyo");
    }
    "L041" => parse_option_set_zone {
        let keep = DateTimeOptions::new().set_zone(true);
        let d = DateTime::from_iso_with("2016-05-25T09:08:34.123+06:00", &keep).unwrap();
        assert_eq!(d.to_iso(), "2016-05-25T09:08:34.123+06:00");
        assert_eq!(d.zone_name(), "UTC+6");
        let d = DateTime::from_rfc2822_with("Tue, 01 Nov 2016 13:23:12 +0630", &keep).unwrap();
        assert_eq!(d.to_iso(), "2016-11-01T13:23:12.000+06:30");
        need_tz!();
        let d = DateTime::from_sql_with("2017-05-15 09:24:15 America/Los_Angeles", &keep).unwrap();
        assert_eq!(d.to_iso(), "2017-05-15T09:24:15.000-07:00");
        assert_eq!(d.zone_name(), "America/Los_Angeles");
    }
    "L042" => creation_locale_options {
        let ws = WeekSettings::new(3, 1, &[3]).unwrap();
        let o = uo()
            .locale("fr")
            .numbering_system(NumberingSystem::Beng)
            .output_calendar(Calendar::Buddhist)
            .week_settings(ws);
        let d = DateTime::from_iso_with("2014-08-06", &o).unwrap();
        assert_eq!(d.locale(), "fr");
        assert_eq!(d.numbering_system(), Some(NumberingSystem::Beng));
        assert_eq!(d.output_calendar(), Some(Calendar::Buddhist));
        // 2014-08-06 is a Wednesday: first day of the week and the weekend.
        assert_eq!(d.local_weekday(), 1);
        assert!(d.is_weekend());
        let m = DateTime::from_millis_with(0, &uo().locale("de")).unwrap();
        assert_eq!(m.locale(), "de");
        need_locales!();
        let f = DateTime::from_format_with("mai 25 1982", "LLLL dd yyyy", &uo().locale("fr")).unwrap();
        assert_eq!((f.locale(), f.month()), ("fr", 5));
    }
    "L043" => from_format_defaults_to_en_us {
        let d = DateTime::from_format_with("August 6 2014", "MMMM d yyyy", &uo()).unwrap();
        assert_eq!(d.locale(), "en-US");
        assert_eq!(d.month(), 8);
        let s = DateTime::from_sql_with("2017-05-15", &uo()).unwrap();
        assert_eq!(s.locale(), "en-US");
        // A default locale takes over, as `Settings.defaultLocale` does.
        need_locales!();
        let _g = Settings::scoped(SettingsOverride::new().locale("fr"));
        let d = DateTime::from_format_with("août 6 2014", "MMMM d yyyy", &uo()).unwrap();
        assert_eq!((d.locale(), d.month()), ("fr", 8));
        assert!(DateTime::from_format_with("August 6 2014", "MMMM d yyyy", &uo()).is_err());
    }
    "L044" => is_date_time_is_the_type {
        fn is_date_time(value: &dyn Any) -> bool {
            value.is::<DateTime>()
        }
        assert!(is_date_time(&ud(2017, 1, 1)));
        assert!(!is_date_time(&Duration::from_millis(1)));
        assert!(!is_date_time(&"2017-01-01"));
    }
    "L045" => min {
        let list = [ud(2017, 1, 1), ud(2016, 1, 1), ud(2018, 1, 1)];
        assert_eq!(DateTime::min(&list).unwrap().year(), 2016);
        assert!(DateTime::min(&[]).is_none());
    }
    "L046" => max {
        let list = [ud(2017, 1, 1), ud(2016, 1, 1), ud(2018, 1, 1)];
        assert_eq!(DateTime::max(&list).unwrap().year(), 2018);
        assert!(DateTime::max(&[]).is_none());
    }
    "L047" => parse_format_for_opts {
        let en = LocaleOptions::new();
        let f = |o: FormatOptions| DateTime::parse_format_for_opts(o, &en);
        assert_eq!(f(FormatOptions::DATE_SHORT).as_deref(), Some("M/d/yyyyy"));
        assert_eq!(f(FormatOptions::DATE_HUGE).as_deref(), Some("EEEE, MMMM d, yyyyy"));
        assert_eq!(
            f(FormatOptions::DATETIME_FULL).as_deref(),
            Some("MMMM d, yyyyy at h:m a ZZZ")
        );
    }
    "L048" => expand_format {
        let en = LocaleOptions::new();
        assert_eq!(DateTime::expand_format("D t", &en), "M/d/yyyyy h:m a");
        assert_eq!(DateTime::expand_format("ff", &en), "MMM d, yyyyy, h:m a");
        assert_eq!(DateTime::expand_format("DDDD", &en), "EEEE, MMMM d, yyyyy");
        assert_eq!(DateTime::expand_format("yyyy-MM-dd", &en), "yyyy-MM-dd");
    }
    "L049" => reset_cache {
        need_tz!();
        let before = IanaZone::create("Europe/Paris").unwrap().offset(1_407_344_824_054);
        DateTime::reset_cache();
        let after = IanaZone::create("Europe/Paris").unwrap().offset(1_407_344_824_054);
        assert_eq!((before, after), (120.0, 120.0));
        assert_eq!(DateTime::local_ymd(2017, 5, 25).unwrap().offset(), -240);
    }
}
