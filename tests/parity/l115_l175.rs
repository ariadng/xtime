// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L115–L175: DateTime transformations, output and comparison.

use crate::support::*;
use std::time::{Duration as StdDuration, SystemTime, UNIX_EPOCH};
use xtime::{
    Calendar, ConversionAccuracy, DateField, DateObject, DateTime, DateTimeOptions, DiffOptions,
    Duration, FormatOptions, FormatOverrides, HourCycle, IsoFormat, IsoOptions, LocaleOptions,
    MonthWidth, NumWidth, NumberingSystem, PartKind, RelativeOptions, RelativeStyle, Rounding,
    Settings, SqlOptions, StartOfOptions, TextWidth, Unit, Zone, ZoneNameWidth,
};

fn now() -> DateTime {
    DateTime::now()
}

fn rel(d: &DateTime, o: RelativeOptions) -> String {
    d.to_relative_with(&o).unwrap()
}

fn iso_with(d: &DateTime, o: IsoOptions) -> String {
    d.to_iso_with(&o).unwrap()
}

fn time_with(d: &DateTime, o: IsoOptions) -> String {
    d.to_iso_time_with(&o).unwrap()
}

const LOCALE_WEEKS: StartOfOptions = StartOfOptions {
    use_locale_weeks: true,
};

cases! {
    "L115" => to_utc {
        let d = DateTime::from_iso_with("2014-08-06T13:07:04.054-04:00", &DateTimeOptions::new().set_zone(true)).unwrap();
        assert_eq!(d.to_utc().to_iso(), "2014-08-06T17:07:04.054Z");
        assert_eq!(d.to_utc().zone_name(), "UTC");
        assert_eq!(d.to_utc_offset(60).unwrap().to_iso(), "2014-08-06T18:07:04.054+01:00");
        assert_eq!(d.to_utc_keep_local(0).unwrap().to_iso(), "2014-08-06T13:07:04.054Z");
    }
    "L116" => to_local {
        need_tz!();
        let d = DateTime::utc(2017, 5, 15, 12, 0, 0, 0).unwrap().to_local();
        assert_eq!(d.to_iso(), "2017-05-15T08:00:00.000-04:00");
        assert_eq!(d.zone_name(), "America/New_York");
        assert!(d.zone().equals(&Settings::default_zone()));
    }
    "L117" => set_zone {
        let d = dtu().set_zone("UTC+9").unwrap();
        assert_eq!(d.to_iso(), "2014-08-06T22:07:04.054+09:00");
        assert_eq!(d.to_millis(), dtu().to_millis());
        need_tz!();
        let tokyo = dt().set_zone("Asia/Tokyo").unwrap();
        assert_eq!(tokyo.to_iso(), "2014-08-07T02:07:04.054+09:00");
        assert_eq!(tokyo.to_millis(), dt().to_millis());
        assert_eq!(tokyo.zone_name(), "Asia/Tokyo");
    }
    "L118" => set_zone_keep_local_time {
        let d = dtu().set_zone_keep_local("UTC+9").unwrap();
        assert_eq!(d.to_iso(), "2014-08-06T13:07:04.054+09:00");
        need_tz!();
        let tokyo = dt().set_zone_keep_local("Asia/Tokyo").unwrap();
        assert_eq!(tokyo.to_iso(), "2014-08-06T13:07:04.054+09:00");
        // Into a gap: shifted forward like every other wall-time conversion.
        let gap = DateTime::utc(2017, 3, 12, 2, 30, 0, 0).unwrap();
        let moved = gap.set_zone_keep_local("America/New_York").unwrap();
        assert_eq!(moved.to_iso(), "2017-03-12T03:30:00.000-04:00");
        assert!(moved.was_hole());
    }
    "L119" => set_zone_keep_calendar_time {
        // `keepCalendarTime` is another name for `keepLocalTime`; there is one method.
        let d = ud(2017, 5, 15).set_zone_keep_local(-300).unwrap();
        assert_eq!(d.to_iso(), "2017-05-15T00:00:00.000-05:00");
        assert_eq!(d.to_millis() - ud(2017, 5, 15).to_millis(), 5 * 3_600_000);
    }
    "L120" => set_zone_invalid_and_same {
        invalid(
            dtu().set_zone("America/Blorp"),
            "unsupported zone",
            Some("the zone \"America/Blorp\" is not supported"),
        );
        let same = dtu().set_zone("utc").unwrap();
        assert_eq!(same, dtu());
        assert!(same.equals(&dtu()));
    }
    "L121" => reconfigure {
        let cal = dtu().reconfigure(&LocaleOptions::new().output_calendar(Calendar::Buddhist)).unwrap();
        assert_eq!(cal.to_format("yyyy"), "2557");
        assert_eq!(cal.locale(), "en-US");
        let gb = dtu().reconfigure(&LocaleOptions::new().locale("en-GB")).unwrap();
        assert_eq!(gb.to_locale_string(FormatOptions::DATE_SHORT), "06/08/2014");
        let o = LocaleOptions::new().locale("fr").numbering_system(NumberingSystem::Beng);
        let d = dtu().reconfigure(&o).unwrap();
        assert_eq!(d.to_millis(), dtu().to_millis());
        assert_eq!((d.locale(), d.numbering_system()), ("fr", Some(NumberingSystem::Beng)));
        need_locales!();
        assert_eq!(d.to_format("d LLLL"), "৬ août");
    }
    "L122" => set_locale {
        let d = dtu().set_locale("fr");
        assert_eq!(d.locale(), "fr");
        need_locales!();
        assert_eq!(d.to_format("cccc d LLLL"), "mercredi 6 août");
        assert_eq!(d.to_millis(), dtu().to_millis());
    }
    "L123" => set_gregorian {
        let d = dtu().set(dobj().year(2017).month(5).day(25).hour(9)).unwrap();
        assert_eq!(d.to_iso(), "2017-05-25T09:07:04.054Z");
        // Day clamping when the day is not given (R§3.5).
        assert_eq!(ud(2017, 1, 31).set(dobj().month(2)).unwrap().to_iso_date(), "2017-02-28");
        assert_eq!(ud(2016, 2, 29).set(dobj().year(2017)).unwrap().to_iso_date(), "2017-02-28");
        assert_eq!(dtu().set(dobj().second(0).millisecond(0)).unwrap().to_iso(), "2014-08-06T13:07:00.000Z");
    }
    "L124" => set_iso_week {
        let d = dtu().set(dobj().week_year(2016).week_number(2).weekday(3)).unwrap();
        assert_eq!(d.to_iso(), "2016-01-13T13:07:04.054Z");
        let thu = ud(2017, 5, 25);
        assert_eq!(thu.set(dobj().weekday(7)).unwrap().to_iso_date(), "2017-05-28");
        assert_eq!(thu.set(dobj().week_number(1)).unwrap().to_iso_date(), "2017-01-05");
        assert_eq!(thu.set(dobj().week_year(2016)).unwrap().to_iso_date(), "2016-05-26");
    }
    "L125" => set_ordinal {
        assert_eq!(dtu().set(dobj().ordinal(200)).unwrap().to_iso(), "2014-07-19T13:07:04.054Z");
        assert_eq!(dtu().set(dobj().ordinal(1)).unwrap().to_iso_date(), "2014-01-01");
    }
    "L126" => set_locale_week {
        // en-US: weeks start on Sunday, week 1 contains January 1.
        assert_eq!(dtu().set(dobj().local_weekday(1)).unwrap().to_iso_date(), "2014-08-03");
        assert_eq!(dtu().set(dobj().local_week_number(1)).unwrap().to_iso_date(), "2014-01-01");
        assert_eq!(ud(2017, 5, 25).set(dobj().local_weekday(1)).unwrap().to_iso_date(), "2017-05-21");
    }
    "L127" => set_rolls_over {
        // R§3.5: no range validation.
        let d = DateTime::utc(2017, 5, 25, 0, 0, 0, 0).unwrap();
        let s = |o: DateObject| d.set(o).unwrap().to_iso();
        assert_eq!(s(dobj().hour(25)), "2017-05-26T01:00:00.000Z");
        assert_eq!(s(dobj().hour(24)), "2017-05-26T00:00:00.000Z");
        assert_eq!(s(dobj().month(13)), "2018-01-25T00:00:00.000Z");
        assert_eq!(s(dobj().day(0)), "2017-04-30T00:00:00.000Z");
        assert_eq!(s(dobj().minute(75)), "2017-05-25T01:15:00.000Z");
        assert_eq!(s(dobj().millisecond(-1)), "2017-05-24T23:59:59.999Z");
        assert_eq!(ud(2017, 1, 31).set(dobj().month(2).day(31)).unwrap().to_iso_date(), "2017-03-03");
        // The validating variant is an extension.
        assert!(d.set_checked(dobj().hour(25)).is_err());
    }
    "L128" => plus {
        let d = dtu();
        assert_eq!(d.plus(dur().days(1).hours(2)).unwrap().to_iso(), "2014-08-07T15:07:04.054Z");
        assert_eq!(d.plus(Duration::from_millis(1000)).unwrap().to_iso(), "2014-08-06T13:07:05.054Z");
        assert_eq!(d.plus(1000i64).unwrap().to_iso(), "2014-08-06T13:07:05.054Z");
        assert_eq!((d.clone() + Duration::from_hours(1)).unwrap().hour(), 14);
        // R§7.1 row 15.
        let last = DateTime::from_millis(8_640_000_000_000_000).unwrap();
        invalid(last.plus(dur().days(1)), "invalid input", None);
    }
    "L129" => minus {
        let d = dtu();
        assert_eq!(d.minus(dur().days(1).hours(2)).unwrap().to_iso(), "2014-08-05T11:07:04.054Z");
        assert_eq!(d.minus(1000i64).unwrap().to_iso(), "2014-08-06T13:07:03.054Z");
        assert_eq!(ud(2017, 3, 31).minus(dur().months(1)).unwrap().to_iso_date(), "2017-02-28");
        assert_eq!(ud(100, 1, 1).minus(dur().days(1)).unwrap().to_iso(), "0099-12-31T00:00:00.000Z");
    }
    "L130" => plus_calendar_units {
        assert_eq!(ud(2017, 2, 13).plus(dur().months(1)).unwrap().to_iso_date(), "2017-03-13");
        assert_eq!(ud(2017, 2, 13).plus(dur().days(30)).unwrap().to_iso_date(), "2017-03-15");
        assert_eq!(ud(2017, 5, 15).plus(dur().years(1).quarters(1).weeks(1)).unwrap().to_iso_date(), "2018-08-22");
        need_tz!();
        // R§7.2 rows 4, 10, 15: the wall time is kept across a DST change.
        assert_eq!(ny("2017-03-11T10:00").plus(dur().days(1)).unwrap().to_iso(), "2017-03-12T10:00:00.000-04:00");
        assert_eq!(ny("2017-03-11T02:30").plus(dur().days(1)).unwrap().to_iso(), "2017-03-12T03:30:00.000-04:00");
        assert_eq!(ny("2017-11-04T01:30").plus(dur().days(1)).unwrap().to_iso(), "2017-11-05T01:30:00.000-04:00");
        assert_eq!(ny("2017-11-06T01:30").minus(dur().days(1)).unwrap().to_iso(), "2017-11-05T01:30:00.000-05:00");
    }
    "L131" => plus_time_units {
        assert_eq!(
            dtu().plus(dur().hours(1).minutes(2).seconds(3).milliseconds(4)).unwrap().to_iso(),
            "2014-08-06T14:09:07.058Z"
        );
        need_tz!();
        // R§3.6: exact milliseconds across DST changes.
        assert_eq!(ny("2017-03-11T10:00").plus(dur().hours(24)).unwrap().to_iso(), "2017-03-12T11:00:00.000-04:00");
        let midnight = ny("2017-11-05T00:00");
        assert_eq!(midnight.plus(dur().hours(1)).unwrap().to_iso(), "2017-11-05T01:00:00.000-04:00");
        assert_eq!(midnight.plus(dur().hours(2)).unwrap().to_iso(), "2017-11-05T01:00:00.000-05:00");
        assert_eq!(midnight.plus(dur().hours(3)).unwrap().to_iso(), "2017-11-05T02:00:00.000-05:00");
    }
    "L132" => plus_month_end_clamping {
        // R§7.3 rows 2–6 and 11.
        let p = |y, m, d, o: xtime::DurationObject| ud(y, m, d).plus(o).unwrap().to_iso_date();
        assert_eq!(p(2017, 1, 31, dur().months(1)), "2017-02-28");
        assert_eq!(p(2016, 1, 31, dur().months(1)), "2016-02-29");
        assert_eq!(p(2017, 1, 31, dur().months(13)), "2018-02-28");
        assert_eq!(p(2016, 2, 29, dur().years(1)), "2017-02-28");
        assert_eq!(p(2016, 2, 29, dur().years(4)), "2020-02-29");
        assert_eq!(p(2017, 5, 31, dur().quarters(1)), "2017-08-31");
    }
    "L133" => plus_fractional_units {
        let start = DateTime::utc(2017, 1, 1, 0, 0, 0, 0).unwrap();
        assert_eq!(start.plus(dur().days(1.5)).unwrap().to_iso(), "2017-01-02T12:00:00.000Z");
        assert_eq!(start.plus(dur().weeks(1.5)).unwrap().to_iso(), "2017-01-11T12:00:00.000Z");
        assert_eq!(start.plus(dur().days(-1.5)).unwrap().to_iso(), "2016-12-30T12:00:00.000Z");
        need_tz!();
        // R§7.3 rows 12–14.
        let start = ny("2017-01-01T00:00");
        assert_eq!(start.plus(dur().days(1.5)).unwrap().to_iso(), "2017-01-02T12:00:00.000-05:00");
        assert_eq!(start.plus(dur().months(1.5)).unwrap().to_iso(), "2017-02-16T00:00:00.000-05:00");
        assert_eq!(start.plus(dur().years(0.5)).unwrap().to_iso(), "2017-07-02T13:00:00.000-04:00");
    }
    "L134" => start_of {
        let s = |u: Unit| dtu().start_of(u).unwrap().to_iso();
        assert_eq!(s(Unit::Year), "2014-01-01T00:00:00.000Z");
        assert_eq!(s(Unit::Quarter), "2014-07-01T00:00:00.000Z");
        assert_eq!(s(Unit::Month), "2014-08-01T00:00:00.000Z");
        assert_eq!(s(Unit::Week), "2014-08-04T00:00:00.000Z");
        assert_eq!(s(Unit::Day), "2014-08-06T00:00:00.000Z");
        assert_eq!(s(Unit::Hour), "2014-08-06T13:00:00.000Z");
        assert_eq!(s(Unit::Minute), "2014-08-06T13:07:00.000Z");
        assert_eq!(s(Unit::Second), "2014-08-06T13:07:04.000Z");
        assert_eq!(s(Unit::Millisecond), "2014-08-06T13:07:04.054Z");
        // R§7.3 row 23: Sunday belongs to the ISO week that started on Monday.
        assert_eq!(ud(2014, 8, 3).start_of(Unit::Week).unwrap().to_iso_date(), "2014-07-28");
        need_tz!();
        let millis: Vec<i64> = [Unit::Year, Unit::Quarter, Unit::Month, Unit::Week, Unit::Day, Unit::Hour]
            .iter()
            .map(|u| dt().start_of(*u).unwrap().to_millis())
            .collect();
        assert_eq!(
            millis,
            [1_388_552_400_000, 1_404_187_200_000, 1_406_865_600_000, 1_407_124_800_000, 1_407_297_600_000, 1_407_344_400_000]
        );
        // R§7.2 row 17: the day starts at 01:00 when midnight does not exist.
        let sp = DateTimeOptions::new().zone("America/Sao_Paulo");
        let d = DateTime::from_iso_with("2017-10-15T12:00", &sp).unwrap();
        assert_eq!(d.start_of(Unit::Day).unwrap().to_iso(), "2017-10-15T01:00:00.000-02:00");
    }
    "L135" => start_of_locale_week {
        let d = dtu();
        assert_eq!(d.start_of_with(Unit::Week, LOCALE_WEEKS).unwrap().to_iso(), "2014-08-03T00:00:00.000Z");
        assert_eq!(d.end_of_with(Unit::Week, LOCALE_WEEKS).unwrap().to_iso(), "2014-08-09T23:59:59.999Z");
        // A Sunday starts its own en-US week.
        assert_eq!(ud(2014, 8, 3).start_of_with(Unit::Week, LOCALE_WEEKS).unwrap().to_iso_date(), "2014-08-03");
        let de = d.set_locale("de");
        assert_eq!(de.start_of_with(Unit::Week, LOCALE_WEEKS).unwrap().to_iso_date(), "2014-08-04");
    }
    "L136" => end_of {
        let e = |u: Unit| dtu().end_of(u).unwrap().to_iso();
        assert_eq!(e(Unit::Year), "2014-12-31T23:59:59.999Z");
        assert_eq!(e(Unit::Quarter), "2014-09-30T23:59:59.999Z");
        assert_eq!(e(Unit::Month), "2014-08-31T23:59:59.999Z");
        assert_eq!(e(Unit::Week), "2014-08-10T23:59:59.999Z");
        assert_eq!(e(Unit::Day), "2014-08-06T23:59:59.999Z");
        assert_eq!(e(Unit::Hour), "2014-08-06T13:59:59.999Z");
        assert_eq!(e(Unit::Minute), "2014-08-06T13:07:59.999Z");
        assert_eq!(e(Unit::Second), "2014-08-06T13:07:04.999Z");
        need_tz!();
        // R§7.3 row 24.
        assert_eq!(
            ny("2014-11-06T12:00").end_of(Unit::Quarter).unwrap().to_iso(),
            "2014-12-31T23:59:59.999-05:00"
        );
        assert_eq!(dt().end_of(Unit::Month).unwrap().to_millis(), 1_409_543_999_999);
    }
    "L137" => to_format {
        let d = dtu();
        assert_eq!(d.to_format("yyyy LLL dd"), "2014 Aug 06");
        assert_eq!(d.to_format("yyyy-MM-dd'T'HH:mm:ss.SSS"), "2014-08-06T13:07:04.054");
        assert_eq!(d.to_format("EEEE, MMMM d, yyyy 'at' h:mm a"), "Wednesday, August 6, 2014 at 1:07 PM");
        need_locales!();
        let fr = FormatOverrides::new().locale("fr");
        assert_eq!(d.to_format_with("cccc d LLLL yyyy", &fr).unwrap(), "mercredi 6 août 2014");
        let beng = FormatOverrides::new().numbering_system(NumberingSystem::Beng);
        assert_eq!(d.to_format_with("d/M", &beng).unwrap(), "৬/৮");
    }
    "L138" => to_format_quoting {
        let d = dtu();
        assert_eq!(d.to_format("MMM d ''yy"), "Aug 6 '14");
        assert_eq!(d.to_format("'it''s' yyyy"), "its 2014");
        assert_eq!(d.to_format("HH 'hours and' mm 'minutes'"), "13 hours and 07 minutes");
    }
    "L139" => to_locale_string {
        need_tz!();
        let d = dt();
        assert_eq!(d.to_locale_string(FormatOptions::DATE_SHORT), "8/6/2014");
        assert_eq!(d.to_locale_string(FormatOptions::default()), "8/6/2014");
        // Raw `Intl` option bags.
        let mut o = FormatOptions::default();
        o.hour = Some(NumWidth::TwoDigit);
        o.minute = Some(NumWidth::TwoDigit);
        o.hour_cycle = Some(HourCycle::H23);
        assert_eq!(d.to_locale_string(o), "13:07");
        let mut o = FormatOptions::default();
        o.month = Some(MonthWidth::Long);
        o.year = Some(NumWidth::Numeric);
        o.era = Some(TextWidth::Short);
        assert_eq!(d.to_locale_string(o), "August 2014 AD");
        let mut o = FormatOptions::default();
        o.hour = Some(NumWidth::Numeric);
        o.minute = Some(NumWidth::TwoDigit);
        o.time_zone_name = Some(ZoneNameWidth::Short);
        assert_eq!(d.to_locale_string(o), "1:07 PM EDT");
        let mut o = FormatOptions::default();
        o.year = Some(NumWidth::TwoDigit);
        o.month = Some(MonthWidth::TwoDigit);
        o.day = Some(NumWidth::TwoDigit);
        assert_eq!(d.to_locale_string(o), "08/06/14");
        let mut o = FormatOptions::default();
        o.year = Some(NumWidth::Numeric);
        o.month = Some(MonthWidth::Long);
        assert_eq!(d.to_locale_string(o), "August 2014");
        let mut o = FormatOptions::default();
        o.weekday = Some(TextWidth::Long);
        o.month = Some(MonthWidth::Long);
        o.day = Some(NumWidth::Numeric);
        assert_eq!(d.to_locale_string(o), "Wednesday, August 6");
        let mut o = FormatOptions::default();
        o.month = Some(MonthWidth::Numeric);
        o.day = Some(NumWidth::Numeric);
        assert_eq!(d.to_locale_string(o), "8/6");
        let mut o = FormatOptions::default();
        o.hour = Some(NumWidth::Numeric);
        assert_eq!(d.to_locale_string(o), "1 PM");
        let mut o = FormatOptions::default();
        o.month = Some(MonthWidth::Short);
        o.day = Some(NumWidth::Numeric);
        o.hour = Some(NumWidth::Numeric);
        o.minute = Some(NumWidth::TwoDigit);
        assert_eq!(d.to_locale_string(o), "Aug 6, 1:07 PM");
        let mut o = FormatOptions::default();
        o.month = Some(MonthWidth::Short);
        o.day = Some(NumWidth::Numeric);
        o.hour = Some(NumWidth::Numeric);
        o.hour12 = Some(false);
        assert_eq!(d.to_locale_string(o), "Aug 6, 13");
        need_locales!();
        let fr = FormatOverrides::new().locale("fr");
        assert_eq!(d.to_locale_string_with(FormatOptions::DATE_FULL, &fr).unwrap(), "6 août 2014");
    }
    "L140" => to_locale_parts {
        let parts = dtu().to_locale_parts(FormatOptions::DATETIME_MED);
        let got: Vec<(PartKind, &str)> = parts.iter().map(|p| (p.kind, p.value.as_str())).collect();
        assert_eq!(
            got,
            [
                (PartKind::Month, "Aug"),
                (PartKind::Literal, " "),
                (PartKind::Day, "6"),
                (PartKind::Literal, ", "),
                (PartKind::Year, "2014"),
                (PartKind::Literal, ", "),
                (PartKind::Hour, "1"),
                (PartKind::Literal, ":"),
                (PartKind::Minute, "07"),
                (PartKind::Literal, " "),
                (PartKind::DayPeriod, "PM"),
            ]
        );
        let parts = dtu().to_locale_parts(FormatOptions::DATE_SHORT);
        let got: Vec<(PartKind, &str)> = parts.iter().map(|p| (p.kind, p.value.as_str())).collect();
        assert_eq!(
            got,
            [
                (PartKind::Month, "8"),
                (PartKind::Literal, "/"),
                (PartKind::Day, "6"),
                (PartKind::Literal, "/"),
                (PartKind::Year, "2014"),
            ]
        );
    }
    "L141" => to_iso {
        assert_eq!(dtu().to_iso(), "2014-08-06T13:07:04.054Z");
        assert_eq!(dtu().to_utc_offset(-270).unwrap().to_iso(), "2014-08-06T08:37:04.054-04:30");
        need_tz!();
        assert_eq!(dt().to_iso(), "2014-08-06T13:07:04.054-04:00");
    }
    "L142" => to_iso_format {
        let d = dtu().to_utc_offset(-240).unwrap();
        assert_eq!(iso_with(&d, IsoOptions::new().format(IsoFormat::Basic)), "20140806T090704.054-0400");
        assert_eq!(iso_with(&d, IsoOptions::new().format(IsoFormat::Extended)), "2014-08-06T09:07:04.054-04:00");
        assert_eq!(iso_with(&dtu(), IsoOptions::new().format(IsoFormat::Basic)), "20140806T130704.054Z");
    }
    "L143" => to_iso_suppress_seconds {
        let o = IsoOptions::new().suppress_seconds(true);
        // Only when seconds and milliseconds are both zero.
        assert_eq!(iso_with(&dtu(), o), "2014-08-06T13:07:04.054Z");
        assert_eq!(iso_with(&dtu().start_of(Unit::Minute).unwrap(), o), "2014-08-06T13:07Z");
    }
    "L144" => to_iso_suppress_milliseconds {
        let o = IsoOptions::new().suppress_milliseconds(true);
        assert_eq!(iso_with(&dtu(), o), "2014-08-06T13:07:04.054Z");
        assert_eq!(iso_with(&dtu().start_of(Unit::Second).unwrap(), o), "2014-08-06T13:07:04Z");
    }
    "L145" => to_iso_include_offset {
        let o = IsoOptions::new().include_offset(false);
        assert_eq!(iso_with(&dtu(), o), "2014-08-06T13:07:04.054");
        assert_eq!(iso_with(&dtu().to_utc_offset(60).unwrap(), o), "2014-08-06T14:07:04.054");
    }
    "L146" => to_iso_extended_zone {
        let o = IsoOptions::new().extended_zone(true);
        assert_eq!(iso_with(&dtu(), o), "2014-08-06T13:07:04.054+00:00[Etc/UTC]");
        assert_eq!(
            iso_with(&dtu().to_utc_offset(-180).unwrap(), o),
            "2014-08-06T10:07:04.054-03:00[Etc/GMT+3]"
        );
        // Quirk 24: Luxon prints "[Etc/GMT-5:30]" here.
        assert_eq!(
            iso_with(&dtu().to_utc_offset(330).unwrap(), o),
            "2014-08-06T18:37:04.054+05:30[+05:30]"
        );
        need_tz!();
        assert_eq!(iso_with(&dt(), o), "2014-08-06T13:07:04.054-04:00[America/New_York]");
    }
    "L147" => to_iso_precision {
        let d = dtu().to_utc_offset(-240).unwrap();
        let p = |f: DateField| iso_with(&d, IsoOptions::new().precision(f));
        assert_eq!(p(DateField::Millisecond), "2014-08-06T09:07:04.054-04:00");
        assert_eq!(p(DateField::Second), "2014-08-06T09:07:04-04:00");
        assert_eq!(p(DateField::Minute), "2014-08-06T09:07-04:00");
        assert_eq!(p(DateField::Hour), "2014-08-06T09-04:00");
        // Luxon appends the offset to a date-only string as well (quirk 18).
        assert_eq!(p(DateField::Day), "2014-08-06-04:00");
        assert_eq!(p(DateField::Month), "2014-08-04:00");
        assert_eq!(p(DateField::Year), "2014-04:00");
    }
    "L148" => to_iso_extended_years {
        assert_eq!(ud(10000, 1, 1).to_iso(), "+010000-01-01T00:00:00.000Z");
        assert_eq!(ud(-1, 1, 1).to_iso(), "-000001-01-01T00:00:00.000Z");
        assert_eq!(ud(0, 1, 1).to_iso(), "0000-01-01T00:00:00.000Z");
        assert_eq!(ud(99, 1, 1).to_iso(), "0099-01-01T00:00:00.000Z");
        assert_eq!(ud(9999, 12, 31).to_iso_date(), "9999-12-31");
    }
    "L149" => to_iso_date {
        let d = dtu();
        assert_eq!(d.to_iso_date(), "2014-08-06");
        assert_eq!(d.to_iso_date_with(&IsoOptions::new().format(IsoFormat::Basic)).unwrap(), "20140806");
        assert_eq!(d.to_iso_date_with(&IsoOptions::new().precision(DateField::Month)).unwrap(), "2014-08");
        assert_eq!(d.to_iso_date_with(&IsoOptions::new().precision(DateField::Year)).unwrap(), "2014");
    }
    "L150" => to_iso_week_date {
        assert_eq!(dtu().to_iso_week_date(), "2014-W32-3");
        assert_eq!(ud(2005, 1, 1).to_iso_week_date(), "2004-W53-6");
        assert_eq!(ud(2008, 12, 29).to_iso_week_date(), "2009-W01-1");
        assert_eq!(ud(2010, 1, 3).to_iso_week_date(), "2009-W53-7");
    }
    "L151" => to_iso_time {
        let d = dtu().to_utc_offset(-240).unwrap();
        assert_eq!(d.to_iso_time(), "09:07:04.054-04:00");
        assert_eq!(time_with(&d, IsoOptions::new().suppress_milliseconds(true)), "09:07:04.054-04:00");
        assert_eq!(
            time_with(&d.start_of(Unit::Second).unwrap(), IsoOptions::new().suppress_milliseconds(true)),
            "09:07:04-04:00"
        );
        assert_eq!(
            time_with(&d.start_of(Unit::Minute).unwrap(), IsoOptions::new().suppress_seconds(true)),
            "09:07-04:00"
        );
        assert_eq!(time_with(&d, IsoOptions::new().include_offset(false)), "09:07:04.054");
        assert_eq!(time_with(&d, IsoOptions::new().include_prefix(true)), "T09:07:04.054-04:00");
        assert_eq!(time_with(&d, IsoOptions::new().format(IsoFormat::Basic)), "090704.054-0400");
        assert_eq!(time_with(&d, IsoOptions::new().precision(DateField::Minute)), "09:07-04:00");
        need_tz!();
        assert_eq!(
            time_with(&dt(), IsoOptions::new().extended_zone(true)),
            "13:07:04.054-04:00[America/New_York]"
        );
    }
    "L152" => to_rfc2822 {
        assert_eq!(dtu().to_rfc2822(), "Wed, 06 Aug 2014 13:07:04 +0000");
        assert_eq!(dtu().to_utc_offset(-240).unwrap().to_rfc2822(), "Wed, 06 Aug 2014 09:07:04 -0400");
    }
    "L153" => to_http {
        assert_eq!(dtu().to_http(), "Wed, 06 Aug 2014 13:07:04 GMT");
        assert_eq!(dtu().to_utc_offset(-240).unwrap().to_http(), "Wed, 06 Aug 2014 13:07:04 GMT");
    }
    "L154" => to_sql_date {
        assert_eq!(dtu().to_sql_date(), "2014-08-06");
        assert_eq!(ud(-44, 3, 15).to_sql_date(), "-000044-03-15");
    }
    "L155" => to_sql_time {
        let d = dtu().to_utc_offset(-240).unwrap();
        assert_eq!(d.to_sql_time(), "09:07:04.054 -04:00");
        let o = SqlOptions { include_offset: false, ..SqlOptions::default() };
        assert_eq!(d.to_sql_time_with(o), "09:07:04.054");
        let o = SqlOptions { include_offset_space: false, ..SqlOptions::default() };
        assert_eq!(d.to_sql_time_with(o), "09:07:04.054-04:00");
        need_tz!();
        let o = SqlOptions { include_zone: true, ..SqlOptions::default() };
        assert_eq!(dt().to_sql_time_with(o), "13:07:04.054 America/New_York");
    }
    "L156" => to_sql {
        let d = dtu().to_utc_offset(-240).unwrap();
        assert_eq!(d.to_sql(), "2014-08-06 09:07:04.054 -04:00");
        assert_eq!(dtu().to_sql(), "2014-08-06 13:07:04.054 Z");
        let o = SqlOptions { include_offset: false, ..SqlOptions::default() };
        assert_eq!(d.to_sql_with(o), "2014-08-06 09:07:04.054");
        need_tz!();
        let o = SqlOptions { include_zone: true, ..SqlOptions::default() };
        assert_eq!(dt().to_sql_with(o), "2014-08-06 13:07:04.054 America/New_York");
    }
    "L157" => to_string {
        assert_eq!(dtu().to_string(), "2014-08-06T13:07:04.054Z");
        assert_eq!(format!("{}", dtu().to_utc_offset(60).unwrap()), "2014-08-06T14:07:04.054+01:00");
    }
    "L158" => inspect {
        assert_eq!(
            format!("{:?}", dtu()),
            "DateTime { ts: 2014-08-06T13:07:04.054Z, zone: UTC, locale: en-US }"
        );
        need_tz!();
        assert_eq!(
            format!("{:?}", dt()),
            "DateTime { ts: 2014-08-06T13:07:04.054-04:00, zone: America/New_York, locale: en-US }"
        );
    }
    "L159" => value_of_is_ordering {
        let a = dtu();
        let b = a.plus(1i64).unwrap();
        assert!(a < b);
        assert!(b > a);
        assert!(a <= a.clone());
        // `valueOf` compares instants only: another zone does not change the order.
        assert_eq!(a.cmp(&a.to_utc_offset(300).unwrap()), std::cmp::Ordering::Equal);
        assert_eq!(b.to_millis() - a.to_millis(), 1);
    }
    "L160" => to_millis {
        assert_eq!(dtu().to_utc_offset(-240).unwrap().to_millis(), 1_407_330_424_054);
        assert_eq!(ud(5, 6, 15).to_millis(), -61_995_110_400_000);
    }
    "L161" => to_seconds {
        assert_eq!(dtu().to_seconds(), 1_407_330_424.054);
    }
    "L162" => to_unix_integer {
        assert_eq!(dtu().to_unix_integer(), 1_407_330_424);
        assert_eq!(DateTime::from_millis(-1).unwrap().to_unix_integer(), -1);
    }
    "L163" => to_json {
        assert_eq!(dtu().to_json(), "2014-08-06T13:07:04.054Z");
        assert_eq!(dtu().to_utc_offset(60).unwrap().to_json(), "2014-08-06T14:07:04.054+01:00");
    }
    "L164" => to_bson_is_system_time {
        let t: SystemTime = SystemTime::try_from(&dtu()).unwrap();
        assert_eq!(t, UNIX_EPOCH + StdDuration::from_millis(1_407_330_424_054));
    }
    "L165" => to_object {
        let d = dtu();
        assert_eq!(d.to_object(), DateObject::ymd(2014, 8, 6).hms(13, 7, 4).millisecond(54));
        assert_eq!(d.to_object().get(DateField::Ordinal), None);
        // `includeConfig` adds outputCalendar, numberingSystem and locale.
        assert_eq!((d.output_calendar(), d.numbering_system(), d.locale()), (None, None, "en-US"));
    }
    "L166" => to_js_date_is_system_time {
        let t = dtu().to_system_time().unwrap();
        assert_eq!(t.duration_since(UNIX_EPOCH).unwrap().as_millis(), 1_407_330_424_054);
        let before = DateTime::from_millis(-1500).unwrap().to_system_time().unwrap();
        assert_eq!(UNIX_EPOCH.duration_since(before).unwrap().as_millis(), 1500);
    }
    "L167" => to_relative {
        let n = now();
        assert_eq!(n.plus(dur().days(1)).unwrap().to_relative().unwrap(), "in 1 day");
        assert_eq!(n.minus(dur().hours(3).minutes(5)).unwrap().to_relative().unwrap(), "3 hours ago");
        assert_eq!(n.to_relative().unwrap(), "in 0 seconds");
        let later = n.plus(dur().days(1).hours(12)).unwrap();
        assert_eq!(rel(&later, RelativeOptions::new().unit(Unit::Hour)), "in 36 hours");
        assert_eq!(rel(&later, RelativeOptions::new().round(false)), "in 1.5 days");
        assert_eq!(
            rel(&n.plus(dur().months(2)).unwrap(), RelativeOptions::new().style(RelativeStyle::Short)),
            "in 2 mo."
        );
        need_locales!();
        assert_eq!(
            rel(&n.minus(dur().days(45)).unwrap(), RelativeOptions::new().locale("fr")),
            "il y a 1 mois"
        );
        let base = ud(2020, 7, 1);
        assert_eq!(rel(&ud(2020, 7, 4), RelativeOptions::new().base(&base)), "in 3 days");
        assert_eq!(
            rel(&n.plus(dur().days(3)).unwrap(), RelativeOptions::new().numbering_system(NumberingSystem::Beng)),
            "in 3 days"
        );
    }
    "L168" => to_relative_rounding {
        let later = now().plus(dur().minutes(90)).unwrap();
        let r = |d: &DateTime, r: Rounding| rel(d, RelativeOptions::new().rounding(r));
        assert_eq!(r(&later, Rounding::Trunc), "in 1 hour");
        assert_eq!(later.to_relative().unwrap(), "in 1 hour");
        assert_eq!(r(&later, Rounding::Expand), "in 2 hours");
        assert_eq!(r(&later, Rounding::Round), "in 2 hours");
        assert_eq!(r(&later, Rounding::Ceil), "in 2 hours");
        let earlier = now().minus(dur().minutes(100)).unwrap();
        assert_eq!(r(&earlier, Rounding::Floor), "2 hours ago");
        assert_eq!(r(&earlier, Rounding::Ceil), "1 hour ago");
    }
    "L169" => to_relative_calendar {
        let n = now();
        let c = |d: DateTime| d.to_relative_calendar().unwrap();
        assert_eq!(c(n.plus(dur().days(1)).unwrap()), "tomorrow");
        assert_eq!(c(n.minus(dur().days(1)).unwrap()), "yesterday");
        assert_eq!(c(n.clone()), "today");
        assert_eq!(c(n.plus(dur().months(1)).unwrap()), "next month");
        assert_eq!(c(n.minus(dur().years(1)).unwrap()), "last year");
        assert_eq!(c(n.plus(dur().days(3)).unwrap()), "in 3 days");
        let tomorrow = n.plus(dur().days(1)).unwrap();
        assert_eq!(
            tomorrow.to_relative_calendar_with(&RelativeOptions::new().unit(Unit::Hour)).unwrap(),
            "in 24 hours"
        );
        need_locales!();
        assert_eq!(
            tomorrow.to_relative_calendar_with(&RelativeOptions::new().locale("es")).unwrap(),
            "mañana"
        );
    }
    "L170" => diff {
        // R§7.4 row 4 and R§3.8.
        let d = iso("2018-05-25").diff(&iso("2017-02-13"), [Unit::Year, Unit::Month, Unit::Day]).unwrap();
        assert_eq!(d.to_object(), dur().years(1).months(3).days(12));
        let half = iso("2017-01-01T00:00").diff(&iso("2016-12-25T12:00"), Unit::Day).unwrap();
        assert_eq!(half.to_object(), dur().days(6.5));
        let ms = iso("2017-01-02").diff_millis(&iso("2017-01-01"));
        assert_eq!(ms.to_object(), dur().milliseconds(86_400_000));
        let neg = iso("2017-01-01").diff(&iso("2017-01-02"), Unit::Hour).unwrap();
        assert_eq!(neg.hours(), -24.0);
        // R§7.4 row 8.
        let o = DiffOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
        let long = iso("2018-01-01").diff_with(&iso("2017-01-01"), Unit::Day, &o).unwrap();
        assert_eq!(long.conversion_accuracy(), ConversionAccuracy::Longterm);
        assert_eq!(long.days(), 365.0);
        need_tz!();
        // R§7.2 row 16 and R§7.4 row 1.
        assert_eq!(ny("2017-03-13").diff(&ny("2017-03-12"), Unit::Hour).unwrap().hours(), 23.0);
        assert_eq!(ny("2017-03-13").diff(&ny("2017-03-12"), Unit::Day).unwrap().days(), 1.0);
        assert_eq!(ny("2017-03-13").diff_millis(&ny("2017-02-13")).milliseconds(), 2_415_600_000.0);
        let d = ny("2017-03-13").diff(&ny("2017-02-13"), [Unit::Month, Unit::Day, Unit::Hour]).unwrap();
        assert_eq!(d.to_object(), dur().months(1).days(0).hours(0));
    }
    "L171" => diff_now {
        let d = iso("2020-07-16").diff_now(Unit::Hour).unwrap();
        assert_eq!(d.hours(), 11.417_558_611_111_112);
        assert_eq!(DateTime::now().diff_now(Unit::Millisecond).unwrap().milliseconds(), 0.0);
    }
    "L172" => until {
        let i = iso("2017-01-01").until(&iso("2017-01-02")).unwrap();
        assert_eq!(i.to_iso(), "2017-01-01T00:00:00.000Z/2017-01-02T00:00:00.000Z");
        reason(iso("2017-01-02").until(&iso("2017-01-01")), "end before start");
    }
    "L173" => has_same {
        let d = dtu();
        assert!(d.has_same(&d.plus(dur().hours(5)).unwrap(), Unit::Day));
        assert!(!d.has_same(&d.plus(dur().hours(12)).unwrap(), Unit::Day));
        assert!(d.has_same(&d.plus(dur().hours(12)).unwrap(), Unit::Month));
        // Sunday 2014-08-03 is in the previous ISO week and in the same en-US week.
        let sunday = d.minus(dur().days(3)).unwrap();
        assert!(!d.has_same(&sunday, Unit::Week));
        assert!(d.has_same_with(&sunday, Unit::Week, LOCALE_WEEKS));
    }
    "L174" => equals {
        let d = dtu();
        assert!(d.equals(&DateTime::from_millis_with(d.to_millis(), &uo()).unwrap()));
        assert!(!d.equals(&d.set_locale("fr")));
        assert!(!d.equals(&d.to_utc_offset(60).unwrap()));
        assert!(!d.equals(&d.plus(1i64).unwrap()));
        let beng = LocaleOptions::new().numbering_system(NumberingSystem::Beng);
        assert!(!d.equals(&d.reconfigure(&beng).unwrap()));
    }
    "L175" => ordering {
        let mut list = [ud(2017, 1, 1), ud(2016, 1, 1), ud(2018, 1, 1)];
        list.sort();
        let years: Vec<i32> = list.iter().map(DateTime::year).collect();
        assert_eq!(years, [2016, 2017, 2018]);
        assert!(ud(2016, 1, 1) < ud(2017, 1, 1));
        assert_eq!(ud(2016, 1, 1).max(ud(2017, 1, 1)).year(), 2017);
    }
}
