// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L395–L422: the technical parsing grammars and the behavioural rules.

use crate::support::*;
use xtime::{
    Calendar, DateTime, DateTimeOptions, Disambiguation, Duration, ErrorKind, FormatOptions, Info,
    Interval, LocaleOptions, MonthWidth, NumberingSystem, Settings, SettingsOverride, TextWidth,
    Unit, WeekSettings,
};

/// `fromISO(text, {zone: "utc"}).toISO()`.
fn i(text: &str) -> String {
    iso(text).to_iso()
}

fn rfc(text: &str) -> String {
    DateTime::from_rfc2822_with(text, &uo()).unwrap().to_iso()
}

fn sq(text: &str) -> String {
    DateTime::from_sql_with(text, &uo()).unwrap().to_iso()
}

fn interval(text: &str) -> String {
    Interval::from_iso_with(text, &uo()).unwrap().to_iso()
}

fn keep_zone() -> DateTimeOptions {
    DateTimeOptions::new().set_zone(true)
}

cases! {
    "L395" => iso_calendar_date {
        assert_eq!(i("2016"), "2016-01-01T00:00:00.000Z");
        assert_eq!(i("2016-05"), "2016-05-01T00:00:00.000Z");
        assert_eq!(i("201605"), "2016-05-01T00:00:00.000Z");
        assert_eq!(i("2016-05-25"), "2016-05-25T00:00:00.000Z");
        assert_eq!(i("20160525"), "2016-05-25T00:00:00.000Z");
        assert_eq!(i("+002016-05-25"), "2016-05-25T00:00:00.000Z");
        assert_eq!(i("-000044-03-15"), "-000044-03-15T00:00:00.000Z");
        // R§7.5 row 1.
        assert_eq!(i("0924"), "0924-01-01T00:00:00.000Z");
        reason(DateTime::from_iso("2016-13-01"), "unit out of range");
    }
    "L396" => iso_week_date {
        assert_eq!(i("2016-W21"), "2016-05-23T00:00:00.000Z");
        assert_eq!(i("2016-W21-3"), "2016-05-25T00:00:00.000Z");
        assert_eq!(i("2016W213"), "2016-05-25T00:00:00.000Z");
        // R§7.5 row 5.
        invalid(
            DateTime::from_iso("2016-W53-1"),
            "unit out of range",
            Some("you specified 53 (of type number) as a week, which is invalid"),
        );
    }
    "L397" => iso_ordinal_date {
        assert_eq!(i("2016-200"), "2016-07-18T00:00:00.000Z");
        assert_eq!(i("2016200"), "2016-07-18T00:00:00.000Z");
        assert_eq!(i("2000-366"), "2000-12-31T00:00:00.000Z");
        reason(DateTime::from_iso("2001-366"), "unit out of range");
    }
    "L398" => iso_time {
        assert_eq!(i("2016-05-25T09"), "2016-05-25T09:00:00.000Z");
        assert_eq!(i("2016-05-25T09:24"), "2016-05-25T09:24:00.000Z");
        assert_eq!(i("2016-05-25T0924"), "2016-05-25T09:24:00.000Z");
        assert_eq!(i("2016-05-25T09:24:15"), "2016-05-25T09:24:15.000Z");
        assert_eq!(i("2016-05-25T092415"), "2016-05-25T09:24:15.000Z");
        assert_eq!(i("2016-05-25T09:24:15.123"), "2016-05-25T09:24:15.123Z");
        assert_eq!(i("2016-05-25T09:24:15,123456789"), "2016-05-25T09:24:15.123Z");
        assert_eq!(i("2016-05-25t09:24:15.1"), "2016-05-25T09:24:15.100Z");
        // Time only: today's date.
        assert_eq!(i("09:24:15"), "2020-07-15T09:24:15.000Z");
        // R§7.5 rows 2 and 3.
        reason(DateTime::from_iso("T09:24"), "unparsable");
        reason(DateTime::from_iso("2016-05-25 09:24"), "unparsable");
    }
    "L399" => iso_offset {
        assert_eq!(i("2016-05-25T09:24:15Z"), "2016-05-25T09:24:15.000Z");
        assert_eq!(i("2016-05-25T09:24:15z"), "2016-05-25T09:24:15.000Z");
        assert_eq!(i("2016-05-25T09:24:15+06"), "2016-05-25T03:24:15.000Z");
        assert_eq!(i("2016-05-25T09:24:15-06:30"), "2016-05-25T15:54:15.000Z");
        assert_eq!(i("2016-05-25T09:24:15+0630"), "2016-05-25T02:54:15.000Z");
        let kept = DateTime::from_iso_with("2016-05-25T09:24:15-06:30", &keep_zone()).unwrap();
        assert_eq!(kept.to_iso(), "2016-05-25T09:24:15.000-06:30");
    }
    "L400" => iso_zone_extension {
        need_tz!();
        let d = DateTime::from_iso_with("2016-05-25T09:24:15[Europe/Paris]", &keep_zone()).unwrap();
        assert_eq!(d.to_iso(), "2016-05-25T09:24:15.000+02:00");
        assert_eq!(d.zone_name(), "Europe/Paris");
        let d = DateTime::from_iso_with("2016-05-25T09:24:15+02:00[Europe/Paris]", &keep_zone()).unwrap();
        assert_eq!(d.zone_name(), "Europe/Paris");
        assert_eq!(i("2016-05-25T09:24:15[Europe/Paris]"), "2016-05-25T07:24:15.000Z");
        // Quirk 23: in Luxon the bracketed zone wins over a numeric offset
        // that disagrees. xtime gives that reading with `strict_offset(false)`
        // (or `Disambiguation::LuxonCompat`); by default it follows RFC 9557
        // and refuses the text.
        let text = "2016-05-25T09:24:15+09:00[Europe/Paris]";
        let lenient = keep_zone().strict_offset(false);
        let odd = DateTime::from_iso_with(text, &lenient).unwrap();
        assert_eq!(odd.to_iso(), "2016-05-25T09:24:15.000+02:00");
        let compat = keep_zone().disambiguation(xtime::Disambiguation::LuxonCompat);
        let odd = DateTime::from_iso_with(text, &compat).unwrap();
        assert_eq!(odd.to_iso(), "2016-05-25T09:24:15.000+02:00");
        reason(DateTime::from_iso_with(text, &keep_zone()), "offset mismatch");
        assert!(DateTime::from_iso_with("2016-05-25T09:24:15+02:00[Europe/Paris]", &keep_zone()).is_ok());
    }
    "L401" => iso_end_of_day {
        // R§7.5 row 4.
        assert_eq!(i("2016-05-25T24:00"), "2016-05-26T00:00:00.000Z");
        assert_eq!(i("2016-05-25T24:00:00.000"), "2016-05-26T00:00:00.000Z");
        invalid(
            DateTime::from_iso("2016-05-25T24:01"),
            "unit out of range",
            Some("you specified 24 (of type number) as a hour, which is invalid"),
        );
    }
    "L402" => rfc2822 {
        assert_eq!(rfc("Tue, 01 Nov 2016 13:23:12 +0630"), "2016-11-01T06:53:12.000Z");
        assert_eq!(rfc("01 Nov 2016 13:23 Z"), "2016-11-01T13:23:00.000Z");
        // R§7.5 row 24.
        assert_eq!(rfc("1 Nov 16 13:23:12 PST"), "2016-11-01T21:23:12.000Z");
        assert_eq!(rfc("Tue, 1 Nov 2016 13:23:12 EDT"), "2016-11-01T17:23:12.000Z");
        assert_eq!(rfc("Tue, 1 Nov 2016 (a comment) 13:23:12 GMT"), "2016-11-01T13:23:12.000Z");
        assert_eq!(rfc("Tue, 01 Nov 2016\r\n 13:23:12 UT"), "2016-11-01T13:23:12.000Z");
        assert_eq!(rfc("Tue, 01 Nov 2016 13:23:12 MST"), "2016-11-01T20:23:12.000Z");
        assert_eq!(rfc("Tue, 01 Nov 2016 13:23:12 CDT"), "2016-11-01T18:23:12.000Z");
        invalid(
            DateTime::from_rfc2822_with("Wed, 01 Nov 2016 13:23:12 +0000", &uo()),
            "mismatched weekday",
            Some("you can't specify both a weekday of 3 and a date of 2016-11-01T13:23:12.000Z"),
        );
    }
    "L403" => http_rfc1123 {
        let d = DateTime::from_http("Sun, 06 Nov 1994 08:49:37 GMT").unwrap();
        assert_eq!(d.to_utc().to_iso(), "1994-11-06T08:49:37.000Z");
        let kept = DateTime::from_http_with("Sun, 06 Nov 1994 08:49:37 GMT", &keep_zone()).unwrap();
        assert_eq!(kept.zone_name(), "UTC");
        assert_eq!(kept.to_http(), "Sun, 06 Nov 1994 08:49:37 GMT");
    }
    "L404" => http_rfc850 {
        let d = DateTime::from_http_with("Sunday, 06-Nov-94 08:49:37 GMT", &uo()).unwrap();
        assert_eq!(d.to_iso(), "1994-11-06T08:49:37.000Z");
    }
    "L405" => http_asctime {
        let d = DateTime::from_http_with("Sun Nov  6 08:49:37 1994", &uo()).unwrap();
        assert_eq!(d.to_iso(), "1994-11-06T08:49:37.000Z");
    }
    "L406" => sql {
        assert_eq!(sq("2017-05-15"), "2017-05-15T00:00:00.000Z");
        assert_eq!(sq("2017-05-15 09:24:15"), "2017-05-15T09:24:15.000Z");
        assert_eq!(sq("2017-05-15 09:24"), "2017-05-15T09:24:00.000Z");
        assert_eq!(sq("2017-05-15 09:24:15.123"), "2017-05-15T09:24:15.123Z");
        assert_eq!(sq("2017-05-15 09:24:15 +05:00"), "2017-05-15T04:24:15.000Z");
        assert_eq!(sq("2017-05-15 09:24:15Z"), "2017-05-15T09:24:15.000Z");
        assert_eq!(sq("09:24:15.123"), "2020-07-15T09:24:15.123Z");
        need_tz!();
        assert_eq!(sq("2017-05-15 09:24:15 Europe/Paris"), "2017-05-15T07:24:15.000Z");
    }
    "L407" => iso_duration {
        let o = |text: &str| Duration::from_iso(text).unwrap().to_object();
        assert_eq!(
            o("P1Y2M3W4DT5H6M7.008S"),
            dur().years(1).months(2).weeks(3).days(4).hours(5).minutes(6).seconds(7).milliseconds(8)
        );
        assert_eq!(o("P1.5DT1.5H"), dur().days(1.5).hours(1.5));
        assert_eq!(o("P1.5Y"), dur().years(1.5));
        assert_eq!(o("PT-1.5S"), dur().seconds(-1).milliseconds(-500));
        assert_eq!(o("-P1DT2H"), dur().days(-1).hours(-2));
        assert_eq!(o("-P1Y-2M"), dur().years(-1).months(2));
        assert_eq!(o("PT0.0005S"), dur().seconds(0).milliseconds(0));
        assert_eq!(o("P"), dur());
        reason(Duration::from_iso("1Y"), "unparsable");
    }
    "L408" => iso_time_as_duration {
        let ms = |text: &str| Duration::from_iso_time(text).unwrap().to_millis();
        assert_eq!(ms("11:22"), 40_920_000.0);
        assert_eq!(ms("T11:22:33,5"), 40_953_500.0);
        assert_eq!(ms("11"), 39_600_000.0);
        assert_eq!(ms("112233.4"), 40_953_400.0);
        assert_eq!(
            Duration::from_iso_time("11:22:33.444").unwrap().to_object(),
            dur().hours(11).minutes(22).seconds(33).milliseconds(444)
        );
    }
    "L409" => iso_interval_abbreviations {
        assert_eq!(interval("2007-12-14T13:30/15:30"), "2007-12-14T13:30:00.000Z/2007-12-14T15:30:00.000Z");
        assert_eq!(interval("2008-02-15/03-14"), "2008-02-15T00:00:00.000Z/2008-03-14T00:00:00.000Z");
        assert_eq!(interval("2009-W01-1/7"), "2008-12-29T00:00:00.000Z/2009-01-04T00:00:00.000Z");
        assert_eq!(interval("2007-11-13/15"), "2007-11-13T00:00:00.000Z/2007-11-15T00:00:00.000Z");
        assert_eq!(interval("2007-11-13T09:00/15T17:00"), "2007-11-13T09:00:00.000Z/2007-11-15T17:00:00.000Z");
        need_tz!();
        // Quirk 11 (R§7.5 row 25): Luxon splits on the "/" inside the zone name.
        assert_eq!(
            interval("2007-11-13T09:00[Europe/Paris]/12:00"),
            "2007-11-13T08:00:00.000Z/2007-11-13T11:00:00.000Z"
        );
    }
    "L410" => dst_gap {
        need_tz!();
        // R§7.2 rows 1–5, 14 and 20.
        let d = DateTime::local(2017, 3, 12, 2, 30, 0, 0).unwrap();
        assert_eq!(d.to_iso(), "2017-03-12T03:30:00.000-04:00");
        assert!(d.was_hole());
        assert_eq!(ny("2017-03-12T02:30").to_iso(), "2017-03-12T03:30:00.000-04:00");
        let set = ny("2017-03-12T01:30").set(dobj().hour(2)).unwrap();
        assert_eq!(set.to_iso(), "2017-03-12T03:30:00.000-04:00");
        assert!(set.was_hole());
        assert_eq!(ny("2017-03-11T02:30").plus(dur().days(1)).unwrap().to_iso(), "2017-03-12T03:30:00.000-04:00");
        assert_eq!(ny("2017-03-13T02:30").minus(dur().days(1)).unwrap().to_iso(), "2017-03-12T03:30:00.000-04:00");
        assert!(!d.plus(dur().hours(1)).unwrap().was_hole());
        assert!(d.set_locale("fr").was_hole());
        assert!(!d.set_zone("utc").unwrap().was_hole());
        assert!(d.set(dobj().hour(2)).unwrap().was_hole());
        assert!(!d.set(dobj().hour(5)).unwrap().was_hole());
        // The stricter choice is an extension.
        let strict = nyo().disambiguation(Disambiguation::Reject);
        reason(DateTime::from_iso_with("2017-03-12T02:30", &strict), "nonexistent time");
    }
    "L411" => dst_overlap {
        need_tz!();
        // R§7.2 row 9: Luxon picks the offset in force "now". That rule is
        // `Disambiguation::LuxonCompat`.
        let compat = nyo().disambiguation(Disambiguation::LuxonCompat);
        let summer = DateTime::from_iso_with("2017-11-05T01:30", &compat).unwrap();
        assert_eq!(summer.to_iso(), "2017-11-05T01:30:00.000-04:00");
        {
            let _winter = Settings::scoped(SettingsOverride::new().now(1_579_046_400_000));
            let d = DateTime::from_iso_with("2017-11-05T01:30", &compat).unwrap();
            assert_eq!(d.to_iso(), "2017-11-05T01:30:00.000-05:00");
            // The default does not depend on the clock: the earlier instant.
            assert_eq!(ny("2017-11-05T01:30").to_iso(), "2017-11-05T01:30:00.000-04:00");
        }
        let later = nyo().disambiguation(Disambiguation::Later);
        assert_eq!(
            DateTime::from_iso_with("2017-11-05T01:30", &later).unwrap().to_iso(),
            "2017-11-05T01:30:00.000-05:00"
        );
        // `set` and `plus` keep the current offset when it is still valid (R§3.2).
        assert_eq!(ny("2017-11-05T00:30").set(dobj().hour(1)).unwrap().offset(), -240);
        assert_eq!(ny("2017-11-05T03:30").set(dobj().hour(1)).unwrap().offset(), -300);
        assert_eq!(ny("2017-11-04T01:30").plus(dur().days(1)).unwrap().offset(), -240);
        assert_eq!(ny("2017-11-06T01:30").minus(dur().days(1)).unwrap().offset(), -300);
        // R§7.2 rows 7 and 8.
        let three = ny("2017-11-05T03:00");
        let back2 = three.minus(dur().hours(2)).unwrap();
        assert_eq!((back2.hour(), back2.offset()), (1, -300));
        let back3 = back2.minus(dur().hours(1)).unwrap();
        assert_eq!((back3.hour(), back3.offset()), (1, -240));
    }
    "L412" => plus_applies_higher_units_first {
        // R§7.3 rows 7–10.
        let d = ud(2017, 4, 30);
        assert_eq!(d.plus(dur().months(1).days(1)).unwrap().to_iso_date(), "2017-05-31");
        assert_eq!(
            d.plus(dur().days(1)).unwrap().plus(dur().months(1)).unwrap().to_iso_date(),
            "2017-06-01"
        );
        assert_eq!(ud(2017, 5, 15).plus(dur().months(2).days(6)).unwrap().to_iso_date(), "2017-07-21");
        assert_eq!(ud(2017, 1, 31).plus(dur().months(1).days(1)).unwrap().to_iso_date(), "2017-03-01");
        assert_eq!(ud(2017, 1, 31).plus(dur().months(1).days(-1)).unwrap().to_iso_date(), "2017-02-27");
        let mixed = ud(2017, 1, 1).plus(dur().hours(25).days(-1)).unwrap();
        assert_eq!(mixed.to_iso(), "2017-01-01T01:00:00.000Z");
    }
    "L413" => month_end_clamping {
        assert_eq!(ud(2017, 1, 31).plus(dur().months(1)).unwrap().to_iso_date(), "2017-02-28");
        assert_eq!(ud(2017, 3, 31).minus(dur().months(1)).unwrap().to_iso_date(), "2017-02-28");
        assert_eq!(ud(2016, 2, 29).plus(dur().years(1)).unwrap().to_iso_date(), "2017-02-28");
        // R§7.3 rows 20 and 21: `set` clamps only when the day is not given.
        assert_eq!(ud(2017, 1, 31).set(dobj().month(2)).unwrap().to_iso_date(), "2017-02-28");
        assert_eq!(ud(2017, 1, 31).set(dobj().month(2).day(31)).unwrap().to_iso_date(), "2017-03-03");
    }
    "L414" => diff_algorithm {
        // R§3.8: whole higher units, then a fractional lowest unit.
        let d = iso("2018-05-25").diff(&iso("2017-02-13"), [Unit::Year, Unit::Month, Unit::Day]).unwrap();
        assert_eq!(d.to_object(), dur().years(1).months(3).days(12));
        let d = iso("2017-01-01T00:00").diff(&iso("2016-12-25T12:00"), Unit::Day).unwrap();
        assert_eq!(d.days(), 6.5);
        // Month ends: Jan 31 plus one month is clamped to Feb 28, so this is a whole month.
        let d = iso("2017-02-28").diff(&iso("2017-01-31"), [Unit::Month, Unit::Day]).unwrap();
        assert_eq!(d.to_object(), dur().months(1).days(0));
        // R§7.4 row 5.
        let same = iso("2017-01-01").diff(&iso("2017-01-01"), [Unit::Year, Unit::Day]).unwrap();
        assert_eq!(same.to_object(), dur().years(0).days(0));
        let neg = iso("2017-02-13").diff(&iso("2018-05-25"), [Unit::Year, Unit::Month, Unit::Day]).unwrap();
        assert_eq!(neg.to_object(), dur().years(-1).months(-3).days(-12));
        need_tz!();
        // Calendar days across the spring-forward change are whole.
        assert_eq!(ny("2017-03-13").diff(&ny("2017-03-12"), Unit::Day).unwrap().days(), 1.0);
        assert_eq!(ny("2017-03-13").diff(&ny("2017-03-12"), Unit::Hour).unwrap().hours(), 23.0);
    }
    "L415" => week_numbering {
        // R§3.10.
        let w = |y, m, d| ud(y, m, d).to_iso_week_date();
        assert_eq!(w(2005, 1, 1), "2004-W53-6");
        assert_eq!(w(2008, 12, 29), "2009-W01-1");
        assert_eq!(w(2010, 1, 3), "2009-W53-7");
        assert_eq!(w(2014, 8, 6), "2014-W32-3");
        // Locale weeks: en-US starts on Sunday with 1 minimal day; de is ISO.
        let us = ud(2021, 1, 1);
        assert_eq!((us.local_week_year(), us.local_week_number(), us.local_weekday()), (2021, 1, 6));
        let de = us.set_locale("de");
        assert_eq!((de.local_week_year(), de.local_week_number(), de.local_weekday()), (2020, 53, 5));
        let ws = WeekSettings::new(6, 7, &[5, 6]).unwrap();
        let custom = us.reconfigure(&LocaleOptions::new().week_settings(ws)).unwrap();
        assert_eq!(custom.local_weekday(), 7);
    }
    "L416" => proleptic_gregorian_range {
        // R§7.3 rows 15–18, R§7.1 rows 13–16.
        assert_eq!(ud(0, 2, 29).to_millis(), -62_162_121_600_000);
        assert_eq!(ud(-1, 12, 31).plus(dur().days(1)).unwrap().to_iso(), "0000-01-01T00:00:00.000Z");
        assert_eq!(ud(99, 12, 31).plus(dur().days(1)).unwrap().to_iso(), "0100-01-01T00:00:00.000Z");
        assert_eq!(ud(99, 2, 28).plus(dur().days(1)).unwrap().to_iso_date(), "0099-03-01");
        assert_eq!(ud(100, 2, 28).plus(dur().days(1)).unwrap().to_iso_date(), "0100-03-01");
        assert_eq!(ud(5, 6, 15).to_millis(), -61_995_110_400_000);
        let max = DateTime::from_millis_with(8_640_000_000_000_000, &uo()).unwrap();
        assert_eq!((max.year(), max.month(), max.day()), (275_760, 9, 13));
        let min = DateTime::from_millis_with(-8_640_000_000_000_000, &uo()).unwrap();
        assert_eq!((min.year(), min.month(), min.day()), (-271_821, 4, 20));
        assert!(DateTime::from_millis(-8_640_000_000_000_001).is_err());
        reason(DateTime::utc_ymd(275_760, 9, 14), "invalid input");
    }
    "L417" => validity_model {
        // Luxon returns an invalid object that propagates; here the error
        // propagates through `?` and carries the same reason.
        fn chain() -> xtime::Result<String> {
            let d = DateTime::utc_ymd(2017, 2, 30)?;
            Ok(d.plus(xtime::DurationObject::new().days(1))?.to_iso())
        }
        let e = chain().unwrap_err();
        assert_eq!(e.kind(), ErrorKind::UnitOutOfRange);
        assert_eq!(e.reason(), "unit out of range");
        assert_eq!(
            e.explanation().as_deref(),
            Some("you specified 30 (of type number) as a day, which is invalid")
        );
        assert_eq!(DateTime::from_iso("nope").unwrap_err().reason(), "unparsable");
        assert_eq!(Duration::from_iso("nope").unwrap_err().reason(), "unparsable");
        assert_eq!(Interval::from_iso("nope").unwrap_err().reason(), "unparsable");
    }
    "L418" => throw_on_invalid {
        // R§7.1 rows 21–23: the messages Luxon throws are `Invalid <Type>: <error>`.
        assert!(Settings::throw_on_invalid());
        let e = DateTime::from_object_with(dobj().month(13), &uo()).unwrap_err();
        assert_eq!(
            e.to_string(),
            "unit out of range: you specified 13 (of type number) as a month, which is invalid"
        );
        let e = Duration::from_iso("bad").unwrap_err();
        assert_eq!(e.to_string(), "unparsable: the input \"bad\" can't be parsed as ISO 8601");
    }
    "L419" => locale_weekend_and_week_settings {
        assert!(ud(2014, 8, 9).is_weekend());
        assert!(!ud(2014, 8, 8).is_weekend());
        let ws = WeekSettings::new(3, 1, &[3]).unwrap();
        let d = ud(2014, 8, 6).reconfigure(&LocaleOptions::new().week_settings(ws)).unwrap();
        assert!(d.is_weekend());
        assert_eq!(d.local_weekday(), 1);
        assert!(!ud(2014, 8, 9).reconfigure(&LocaleOptions::new().week_settings(ws)).unwrap().is_weekend());
        // Friday and Saturday are the weekend in Israel.
        let he = LocaleOptions::new().locale("he");
        assert_eq!(Info::get_weekend_weekdays(&he), [5, 6]);
        assert!(ud(2014, 8, 8).reconfigure(&he).unwrap().is_weekend());
        assert!(!ud(2014, 8, 10).reconfigure(&he).unwrap().is_weekend());
    }
    "L420" => output_calendars {
        // Intl.DateTimeFormat of ICU 78.3 for 2014-08-06 in each calendar.
        let cal = |c: Calendar| dtu().reconfigure(&LocaleOptions::new().output_calendar(c)).unwrap();
        let buddhist = cal(Calendar::Buddhist);
        assert_eq!(buddhist.to_format("yyyy MM dd G"), "2557 08 06 BE");
        assert_eq!(buddhist.to_locale_string(FormatOptions::DATE_FULL), "August 6, 2557 BE");
        let roc = cal(Calendar::Roc);
        assert_eq!(roc.to_format("y G"), "103 Minguo");
        assert_eq!(roc.to_locale_string(FormatOptions::DATE_FULL), "August 6, 103 Minguo");
        // Formatting only: the fields stay Gregorian.
        assert_eq!(buddhist.year(), 2014);
        assert_eq!("buddhist".parse::<Calendar>().unwrap(), Calendar::Buddhist);
        // The five Islamic calendars of ICU (Luxon: `1435 10 11 AH`).
        let islamic = cal(Calendar::Islamic);
        assert_eq!(islamic.to_format("y M d G"), "1435 10 11 AH");
        assert_eq!(islamic.to_locale_string(FormatOptions::DATE_FULL), "Shawwal 11, 1435 AH");
        let civil = cal(Calendar::IslamicCivil);
        assert_eq!(civil.to_locale_string(FormatOptions::DATE_MED), "Shaw. 9, 1435 AH");
        let umalqura = dtu().set_locale("en-GB-u-ca-islamic-umalqura");
        assert_eq!(umalqura.output_calendar(), Some(Calendar::IslamicUmalqura));
        assert_eq!(umalqura.to_locale_string(FormatOptions::DATE_HUGE), "Wednesday, 10 Shawwal 1435 AH");
        assert_eq!(cal(Calendar::IslamicTbla).to_format("d MMMM y"), "10 Shawwal 1435");
        assert_eq!(cal(Calendar::IslamicRgsa).to_format("d MMMM y"), "11 Shawwal 1435");
        assert_eq!(islamic.year(), 2014);
        // Not available: Luxon prints `5774 Av 10` for hebrew.
        for name in ["hebrew", "japanese", "persian", "chinese", "coptic", "ethiopic", "indian"] {
            let e = name.parse::<Calendar>().unwrap_err();
            assert_eq!(e.kind(), ErrorKind::UnsupportedCalendar, "{name}");
        }
    }
    "L421" => numbering_systems {
        // R§7.6 row 7.
        let arab = dtu().reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Arab)).unwrap();
        assert_eq!(arab.to_format("yyyy-MM-dd"), "٢٠١٤-٠٨-٠٦");
        let beng = dtu().reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Beng)).unwrap();
        assert_eq!(beng.to_locale_string(FormatOptions::DATE_SHORT), "৮/৬/২০১৪");
        // A `-u-nu-` extension in the locale tag selects the system.
        let tagged = dtu().set_locale("en-US-u-nu-thai");
        assert_eq!(tagged.numbering_system(), Some(NumberingSystem::Thai));
        assert_eq!(tagged.to_format("yyyy"), "๒๐๑๔");
        // Luxon's `toFormat("yyyy")` for 1982 in each of its 21 systems.
        let expected = [
            ("arab", "١٩٨٢"), ("arabext", "۱۹۸۲"), ("bali", "᭑᭙᭘᭒"), ("beng", "১৯৮২"),
            ("deva", "१९८२"), ("fullwide", "１９８２"), ("gujr", "૧૯૮૨"), ("hanidec", "一九八二"),
            ("khmr", "១៩៨២"), ("knda", "೧೯೮೨"), ("laoo", "໑໙໘໒"), ("limb", "᥇᥏᥎᥈"),
            ("mlym", "൧൯൮൨"), ("mong", "᠑᠙᠘᠒"), ("mymr", "၁၉၈၂"), ("orya", "୧୯୮୨"),
            ("tamldec", "௧௯௮௨"), ("telu", "౧౯౮౨"), ("thai", "๑๙๘๒"), ("tibt", "༡༩༨༢"),
            ("latn", "1982"),
        ];
        for (name, text) in expected {
            let ns: NumberingSystem = name.parse().unwrap();
            let d = ud(1982, 5, 25).reconfigure(&LocaleOptions::new().numbering_system(ns)).unwrap();
            assert_eq!(d.to_format("yyyy"), text, "{name}");
            assert_eq!(ns.name(), name);
        }
    }
    "L422" => english_built_ins {
        let en = loc("en");
        assert_eq!(Info::months(MonthWidth::Long, &en)[0], "January");
        assert_eq!(Info::months(MonthWidth::Short, &en)[8], "Sep");
        assert_eq!(Info::weekdays(TextWidth::Long, &en)[6], "Sunday");
        assert_eq!(Info::meridiems(&en), ["AM", "PM"]);
        assert_eq!(Info::eras(TextWidth::Long, &en), ["Before Christ", "Anno Domini"]);
        let d = dtu().set_locale("en");
        assert_eq!(d.to_format("EEEE, MMMM d, yyyy G a"), "Wednesday, August 6, 2014 AD PM");
        // Luxon's own English relative-time text (not ICU's).
        let now = DateTime::now();
        assert_eq!(now.plus(dur().hours(2)).unwrap().to_relative().unwrap(), "in 2 hours");
        assert_eq!(now.minus(dur().years(1)).unwrap().to_relative().unwrap(), "1 year ago");
        assert_eq!(now.plus(dur().days(1)).unwrap().to_relative_calendar().unwrap(), "tomorrow");
        let short = xtime::RelativeOptions::new().style(xtime::RelativeStyle::Short);
        assert_eq!(now.plus(dur().hours(2)).unwrap().to_relative_with(&short).unwrap(), "in 2 hr.");
    }
}
