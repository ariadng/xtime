// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L050–L114: the 22 format presets and the DateTime getters.

use crate::support::*;
use xtime::{
    Calendar, DateField, DateTime, DateTimeOptions, ErrorKind, FormatOptions, HourCycle,
    LocaleOptions, MonthWidth, NumWidth, NumberingSystem, TextWidth, WeekSettings, Zone, ZoneKind,
    ZoneNameWidth,
};

/// The fields of a preset written the way Luxon declares the `Intl` options.
fn describe(o: FormatOptions) -> String {
    let mut out: Vec<String> = Vec::new();
    let text = |w: TextWidth| match w {
        TextWidth::Narrow => "narrow",
        TextWidth::Short => "short",
        TextWidth::Long => "long",
    };
    let num = |w: NumWidth| match w {
        NumWidth::Numeric => "numeric",
        NumWidth::TwoDigit => "2-digit",
    };
    if let Some(w) = o.year {
        out.push(format!("year:{}", num(w)));
    }
    if let Some(w) = o.month {
        let name = match w {
            MonthWidth::Numeric => "numeric",
            MonthWidth::TwoDigit => "2-digit",
            MonthWidth::Narrow => "narrow",
            MonthWidth::Short => "short",
            MonthWidth::Long => "long",
        };
        out.push(format!("month:{name}"));
    }
    if let Some(w) = o.day {
        out.push(format!("day:{}", num(w)));
    }
    if let Some(w) = o.weekday {
        out.push(format!("weekday:{}", text(w)));
    }
    if let Some(w) = o.hour {
        out.push(format!("hour:{}", num(w)));
    }
    if let Some(w) = o.minute {
        out.push(format!("minute:{}", num(w)));
    }
    if let Some(w) = o.second {
        out.push(format!("second:{}", num(w)));
    }
    if let Some(w) = o.time_zone_name {
        let name = match w {
            ZoneNameWidth::Short => "short",
            ZoneNameWidth::Long => "long",
        };
        out.push(format!("timeZoneName:{name}"));
    }
    if let Some(h) = o.hour_cycle {
        let name = match h {
            HourCycle::H11 => "h11",
            HourCycle::H12 => "h12",
            HourCycle::H23 => "h23",
            HourCycle::H24 => "h24",
        };
        out.push(format!("hourCycle:{name}"));
    }
    assert!(o.era.is_none() && o.hour12.is_none());
    out.join(" ")
}

/// Checks the declaration of a preset (R§1.4) and what Luxon prints with it
/// for 2014-08-06T13:07:04.054 in New York, `en-US`.
fn preset(o: FormatOptions, fields: &str, expected: &str) {
    assert_eq!(describe(o), fields);
    if !tz() {
        return;
    }
    assert_eq!(dt().to_locale_string(o), expected);
}

const DATE: &str = "year:numeric month:numeric day:numeric";
const HM: &str = "hour:numeric minute:numeric";
const HMS: &str = "hour:numeric minute:numeric second:numeric";

cases! {
    "L050" => date_short {
        preset(FormatOptions::DATE_SHORT, DATE, "8/6/2014");
    }
    "L051" => date_med {
        preset(FormatOptions::DATE_MED, "year:numeric month:short day:numeric", "Aug 6, 2014");
    }
    "L052" => date_med_with_weekday {
        preset(
            FormatOptions::DATE_MED_WITH_WEEKDAY,
            "year:numeric month:short day:numeric weekday:short",
            "Wed, Aug 6, 2014",
        );
    }
    "L053" => date_full {
        preset(FormatOptions::DATE_FULL, "year:numeric month:long day:numeric", "August 6, 2014");
    }
    "L054" => date_huge {
        preset(
            FormatOptions::DATE_HUGE,
            "year:numeric month:long day:numeric weekday:long",
            "Wednesday, August 6, 2014",
        );
    }
    "L055" => time_simple {
        preset(FormatOptions::TIME_SIMPLE, HM, "1:07 PM");
    }
    "L056" => time_with_seconds {
        preset(FormatOptions::TIME_WITH_SECONDS, HMS, "1:07:04 PM");
    }
    "L057" => time_with_short_offset {
        preset(
            FormatOptions::TIME_WITH_SHORT_OFFSET,
            &format!("{HMS} timeZoneName:short"),
            "1:07:04 PM EDT",
        );
    }
    "L058" => time_with_long_offset {
        preset(
            FormatOptions::TIME_WITH_LONG_OFFSET,
            &format!("{HMS} timeZoneName:long"),
            "1:07:04 PM Eastern Daylight Time",
        );
    }
    "L059" => time_24_simple {
        preset(FormatOptions::TIME_24_SIMPLE, &format!("{HM} hourCycle:h23"), "13:07");
    }
    "L060" => time_24_with_seconds {
        preset(FormatOptions::TIME_24_WITH_SECONDS, &format!("{HMS} hourCycle:h23"), "13:07:04");
    }
    "L061" => time_24_with_short_offset {
        preset(
            FormatOptions::TIME_24_WITH_SHORT_OFFSET,
            &format!("{HMS} timeZoneName:short hourCycle:h23"),
            "13:07:04 EDT",
        );
    }
    "L062" => time_24_with_long_offset {
        preset(
            FormatOptions::TIME_24_WITH_LONG_OFFSET,
            &format!("{HMS} timeZoneName:long hourCycle:h23"),
            "13:07:04 Eastern Daylight Time",
        );
    }
    "L063" => datetime_short {
        preset(FormatOptions::DATETIME_SHORT, &format!("{DATE} {HM}"), "8/6/2014, 1:07 PM");
    }
    "L064" => datetime_short_with_seconds {
        preset(
            FormatOptions::DATETIME_SHORT_WITH_SECONDS,
            &format!("{DATE} {HMS}"),
            "8/6/2014, 1:07:04 PM",
        );
    }
    "L065" => datetime_med {
        preset(
            FormatOptions::DATETIME_MED,
            &format!("year:numeric month:short day:numeric {HM}"),
            "Aug 6, 2014, 1:07 PM",
        );
    }
    "L066" => datetime_med_with_seconds {
        preset(
            FormatOptions::DATETIME_MED_WITH_SECONDS,
            &format!("year:numeric month:short day:numeric {HMS}"),
            "Aug 6, 2014, 1:07:04 PM",
        );
    }
    "L067" => datetime_med_with_weekday {
        preset(
            FormatOptions::DATETIME_MED_WITH_WEEKDAY,
            &format!("year:numeric month:short day:numeric weekday:short {HM}"),
            "Wed, Aug 6, 2014, 1:07 PM",
        );
    }
    "L068" => datetime_full {
        preset(
            FormatOptions::DATETIME_FULL,
            &format!("year:numeric month:long day:numeric {HM} timeZoneName:short"),
            "August 6, 2014 at 1:07 PM EDT",
        );
    }
    "L069" => datetime_full_with_seconds {
        preset(
            FormatOptions::DATETIME_FULL_WITH_SECONDS,
            &format!("year:numeric month:long day:numeric {HMS} timeZoneName:short"),
            "August 6, 2014 at 1:07:04 PM EDT",
        );
    }
    "L070" => datetime_huge {
        preset(
            FormatOptions::DATETIME_HUGE,
            &format!("year:numeric month:long day:numeric weekday:long {HM} timeZoneName:long"),
            "Wednesday, August 6, 2014 at 1:07 PM Eastern Daylight Time",
        );
    }
    "L071" => datetime_huge_with_seconds {
        preset(
            FormatOptions::DATETIME_HUGE_WITH_SECONDS,
            &format!("year:numeric month:long day:numeric weekday:long {HMS} timeZoneName:long"),
            "Wednesday, August 6, 2014 at 1:07:04 PM Eastern Daylight Time",
        );
    }
    "L072" => get_by_field {
        let d = dtu();
        assert_eq!(d.get(DateField::Year), 2014);
        assert_eq!(d.get(DateField::WeekNumber), 32);
        assert_eq!(d.get(DateField::Ordinal), 218);
        assert_eq!(d.get(DateField::Quarter), 3);
        assert_eq!(d.get(DateField::Millisecond), 54);
        assert_eq!(d.get(DateField::LocalWeekday), 4);
        // Luxon's `get` takes the property name.
        let field: DateField = "weekNumber".parse().unwrap();
        assert_eq!(d.get(field), 32);
        assert_eq!("blorp".parse::<DateField>().unwrap_err().reason(), "Invalid unit blorp");
    }
    "L073" => is_valid_is_result {
        assert!(DateTime::utc_ymd(2017, 2, 28).is_ok());
        assert!(DateTime::utc_ymd(2017, 2, 30).is_err());
        assert!(DateTime::from_iso("nope").is_err());
    }
    "L074" => invalid_reason {
        let e = DateTime::utc_ymd(2017, 2, 30).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::UnitOutOfRange);
        assert_eq!(e.reason(), "unit out of range");
        assert_eq!(DateTime::from_iso("nope").unwrap_err().reason(), "unparsable");
        assert_eq!(dtu().set_zone("America/Blorp").unwrap_err().reason(), "unsupported zone");
    }
    "L075" => invalid_explanation {
        let e = DateTime::utc_ymd(2017, 13, 1).unwrap_err();
        assert_eq!(
            e.explanation().as_deref(),
            Some("you specified 13 (of type number) as a month, which is invalid")
        );
        let e = DateTime::utc(2016, 12, 31, 23, 59, 60, 0).unwrap_err();
        assert_eq!(
            e.explanation().as_deref(),
            Some("you specified 60 (of type number) as a second, which is invalid")
        );
        let e = dtu().set_zone("America/Blorp").unwrap_err();
        assert_eq!(e.explanation().as_deref(), Some("the zone \"America/Blorp\" is not supported"));
    }
    "L076" => locale {
        assert_eq!(dtu().locale(), "en-US");
        assert_eq!(dtu().set_locale("fr").locale(), "fr");
    }
    "L077" => numbering_system {
        assert_eq!(dtu().numbering_system(), None);
        let o = LocaleOptions::new().numbering_system(NumberingSystem::Beng);
        assert_eq!(dtu().reconfigure(&o).unwrap().numbering_system(), Some(NumberingSystem::Beng));
    }
    "L078" => output_calendar {
        assert_eq!(dtu().output_calendar(), None);
        let o = LocaleOptions::new().output_calendar(Calendar::Buddhist);
        assert_eq!(dtu().reconfigure(&o).unwrap().output_calendar(), Some(Calendar::Buddhist));
    }
    "L079" => zone {
        let d = dtu();
        assert_eq!(d.zone().kind(), ZoneKind::Fixed);
        assert_eq!(d.zone().name(), "UTC");
        assert!(d.zone().is_universal());
        need_tz!();
        assert_eq!(dt().zone().kind(), ZoneKind::Iana);
        assert_eq!(dt().zone().offset(dt().to_millis()), -240.0);
    }
    "L080" => zone_name {
        assert_eq!(dtu().zone_name(), "UTC");
        assert_eq!(dtu().to_utc_offset(330).unwrap().zone_name(), "UTC+5:30");
        need_tz!();
        assert_eq!(dt().zone_name(), "America/New_York");
    }
    "L081" => was_hole {
        need_tz!();
        assert!(ny("2017-03-12T02:30").was_hole());
        assert!(!ny("2017-03-12T03:30").was_hole());
        assert!(DateTime::local(2017, 3, 12, 2, 30, 0, 0).unwrap().was_hole());
    }
    "L082" => year {
        assert_eq!(dtu().year(), 2014);
        assert_eq!(ud(-44, 3, 15).year(), -44);
    }
    "L083" => quarter {
        let quarters: Vec<u8> = (1..=12).map(|m| ud(2014, m, 1).quarter()).collect();
        assert_eq!(quarters, [1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4]);
    }
    "L084" => month {
        assert_eq!(dtu().month(), 8);
    }
    "L085" => day {
        assert_eq!(dtu().day(), 6);
    }
    "L086" => hour {
        assert_eq!(dtu().hour(), 13);
    }
    "L087" => minute {
        assert_eq!(dtu().minute(), 7);
    }
    "L088" => second {
        assert_eq!(dtu().second(), 4);
    }
    "L089" => millisecond {
        assert_eq!(dtu().millisecond(), 54);
    }
    "L090" => week_year {
        assert_eq!(dtu().week_year(), 2014);
        assert_eq!(ud(2005, 1, 1).week_year(), 2004);
        assert_eq!(ud(2008, 12, 29).week_year(), 2009);
    }
    "L091" => week_number {
        assert_eq!(dtu().week_number(), 32);
        assert_eq!(ud(2005, 1, 1).week_number(), 53);
        assert_eq!(ud(2008, 12, 29).week_number(), 1);
    }
    "L092" => weekday {
        assert_eq!(dtu().weekday(), 3);
        assert_eq!(ud(2010, 1, 3).weekday(), 7);
        assert_eq!(ud(2008, 12, 29).weekday(), 1);
    }
    "L093" => is_weekend {
        assert!(!dtu().is_weekend());
        assert!(ud(2014, 8, 9).is_weekend());
        assert!(ud(2014, 8, 10).is_weekend());
        assert!(!ud(2014, 8, 8).is_weekend());
    }
    "L094" => local_weekday {
        // en-US weeks start on Sunday: Wednesday is day 4.
        assert_eq!(dtu().local_weekday(), 4);
        assert_eq!(dtu().set_locale("de").local_weekday(), 3);
    }
    "L095" => local_week_number {
        assert_eq!(dtu().local_week_number(), 32);
        assert_eq!(ud(2021, 1, 1).local_week_number(), 1);
        assert_eq!(ud(2021, 1, 1).set_locale("de").local_week_number(), 53);
    }
    "L096" => local_week_year {
        assert_eq!(dtu().local_week_year(), 2014);
        assert_eq!(ud(2021, 1, 1).local_week_year(), 2021);
        assert_eq!(ud(2021, 1, 1).set_locale("de").local_week_year(), 2020);
    }
    "L097" => ordinal {
        assert_eq!(dtu().ordinal(), 218);
        assert_eq!(ud(2016, 12, 31).ordinal(), 366);
        assert_eq!(ud(2017, 12, 31).ordinal(), 365);
    }
    "L098" => month_short {
        assert_eq!(dtu().month_short(), "Aug");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").month_short(), "août");
        assert_eq!(ud(2014, 2, 1).set_locale("fr").month_short(), "févr.");
    }
    "L099" => month_long {
        assert_eq!(dtu().month_long(), "August");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").month_long(), "août");
        assert_eq!(dtu().set_locale("de").month_long(), "August");
        assert_eq!(dtu().set_locale("es").month_long(), "agosto");
    }
    "L100" => weekday_short {
        assert_eq!(dtu().weekday_short(), "Wed");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").weekday_short(), "mer.");
    }
    "L101" => weekday_long {
        assert_eq!(dtu().weekday_long(), "Wednesday");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").weekday_long(), "mercredi");
        assert_eq!(dtu().set_locale("de").weekday_long(), "Mittwoch");
    }
    "L102" => offset {
        assert_eq!(dtu().offset(), 0);
        assert_eq!(dtu().to_utc_offset(-90).unwrap().offset(), -90);
        need_tz!();
        assert_eq!(dt().offset(), -240);
        assert_eq!(dt().offset_seconds(), -14_400);
        assert_eq!(ny("2014-01-06T13:07").offset(), -300);
    }
    "L103" => offset_name_short {
        assert_eq!(dtu().offset_name_short().as_deref(), Some("UTC"));
        assert_eq!(dtu().to_utc_offset(330).unwrap().offset_name_short().as_deref(), Some("UTC+5:30"));
        need_tz!();
        assert_eq!(dt().offset_name_short().as_deref(), Some("EDT"));
        assert_eq!(ny("2014-01-06T13:07").offset_name_short().as_deref(), Some("EST"));
        let la = DateTimeOptions::new().zone("America/Los_Angeles");
        let d = DateTime::from_iso_with("2014-08-06T13:07", &la).unwrap();
        assert_eq!(d.offset_name_short().as_deref(), Some("PDT"));
    }
    "L104" => offset_name_long {
        assert_eq!(dtu().offset_name_long().as_deref(), Some("UTC"));
        need_tz!();
        assert_eq!(dt().offset_name_long().as_deref(), Some("Eastern Daylight Time"));
        assert_eq!(ny("2014-01-06T13:07").offset_name_long().as_deref(), Some("Eastern Standard Time"));
        let zone = |name: &str| {
            let o = DateTimeOptions::new().zone(name);
            DateTime::from_iso_with("2014-08-06T13:07", &o).unwrap().offset_name_long()
        };
        assert_eq!(zone("Europe/Paris").as_deref(), Some("Central European Summer Time"));
        assert_eq!(zone("Asia/Tokyo").as_deref(), Some("Japan Standard Time"));
        assert_eq!(zone("Asia/Kolkata").as_deref(), Some("India Standard Time"));
        assert_eq!(zone("Europe/London").as_deref(), Some("British Summer Time"));
        assert_eq!(zone("Australia/Sydney").as_deref(), Some("Australian Eastern Standard Time"));
    }
    "L105" => is_offset_fixed {
        assert!(dtu().is_offset_fixed());
        assert!(dtu().to_utc_offset(60).unwrap().is_offset_fixed());
        need_tz!();
        assert!(!dt().is_offset_fixed());
    }
    "L106" => is_in_dst {
        assert!(!dtu().is_in_dst());
        need_tz!();
        // R§7.2 row 18.
        assert!(ny("2017-07-01").is_in_dst());
        assert!(!ny("2017-01-01").is_in_dst());
        let sydney = DateTimeOptions::new().zone("Australia/Sydney");
        assert!(DateTime::from_iso_with("2017-01-01", &sydney).unwrap().is_in_dst());
        assert!(!DateTime::from_iso_with("2017-07-01", &sydney).unwrap().is_in_dst());
    }
    "L107" => get_possible_offsets {
        assert_eq!(dtu().get_possible_offsets().len(), 1);
        need_tz!();
        // R§7.2 rows 12–14.
        let both: Vec<String> = ny("2017-11-05T01:30").get_possible_offsets().iter().map(DateTime::to_iso).collect();
        assert_eq!(both, ["2017-11-05T01:30:00.000-04:00", "2017-11-05T01:30:00.000-05:00"]);
        let berlin = DateTimeOptions::new().zone("Europe/Berlin");
        let d = DateTime::from_iso_with("2023-10-29T02:30", &berlin).unwrap();
        let offsets: Vec<i32> = d.get_possible_offsets().iter().map(DateTime::offset).collect();
        assert_eq!(offsets, [120, 60]);
        assert_eq!(dt().get_possible_offsets(), [dt()]);
        assert_eq!(ny("2017-03-12T02:30").get_possible_offsets().len(), 1);
    }
    "L108" => is_in_leap_year {
        assert!(!dtu().is_in_leap_year());
        assert!(ud(2016, 1, 1).is_in_leap_year());
        assert!(ud(2000, 1, 1).is_in_leap_year());
        assert!(!ud(1900, 1, 1).is_in_leap_year());
        assert!(ud(0, 1, 1).is_in_leap_year());
    }
    "L109" => days_in_month {
        assert_eq!(dtu().days_in_month(), 31);
        assert_eq!(ud(2016, 2, 1).days_in_month(), 29);
        assert_eq!(ud(2017, 2, 1).days_in_month(), 28);
        assert_eq!(ud(2017, 4, 1).days_in_month(), 30);
    }
    "L110" => days_in_year {
        assert_eq!(dtu().days_in_year(), 365);
        assert_eq!(ud(2016, 6, 1).days_in_year(), 366);
    }
    "L111" => weeks_in_week_year {
        assert_eq!(dtu().weeks_in_week_year(), 52);
        assert_eq!(ud(2015, 6, 1).weeks_in_week_year(), 53);
        assert_eq!(ud(2004, 6, 1).weeks_in_week_year(), 53);
    }
    "L112" => weeks_in_local_week_year {
        assert_eq!(dtu().weeks_in_local_week_year(), 52);
        assert_eq!(ud(2016, 6, 1).weeks_in_local_week_year(), 53);
        assert_eq!(ud(2022, 6, 1).weeks_in_local_week_year(), 53);
        assert_eq!(ud(2020, 6, 1).set_locale("de").weeks_in_local_week_year(), 53);
        assert_eq!(ud(2021, 6, 1).set_locale("de").weeks_in_local_week_year(), 52);
    }
    "L113" => resolved_locale_options {
        let r = dtu().resolved_locale_options();
        assert_eq!(r.locale, "en-US");
        assert_eq!(r.numbering_system, NumberingSystem::Latn);
        assert_eq!(r.output_calendar, Calendar::Gregory);
        need_locales!();
        let o = LocaleOptions::new()
            .locale("fr")
            .numbering_system(NumberingSystem::Beng)
            .output_calendar(Calendar::Buddhist)
            .week_settings(WeekSettings::new(1, 4, &[6, 7]).unwrap());
        let r = dtu().reconfigure(&o).unwrap().resolved_locale_options();
        assert_eq!(r.locale, "fr");
        assert_eq!(r.numbering_system, NumberingSystem::Beng);
        assert_eq!(r.output_calendar, Calendar::Buddhist);
    }
    "L114" => getters_of_an_invalid_value_do_not_exist {
        // Luxon returns NaN, null or false from the getters of an invalid
        // DateTime. Here an invalid value is an `Err`, so there is nothing to
        // read a field from: the reason travels in its place.
        let year = DateTime::utc_ymd(2017, 2, 30).map(|d| d.year());
        assert_eq!(year.unwrap_err().reason(), "unit out of range");
        let name = DateTime::from_iso("nope").map(|d| d.month_long());
        assert_eq!(name.unwrap_err().reason(), "unparsable");
        let fixed = dtu().set_zone("America/Blorp").map(|d| d.is_offset_fixed());
        assert_eq!(fixed.unwrap_err().reason(), "unsupported zone");
    }
}
