// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L324–L394: `toFormat` tokens, `fromFormat` tokens and Duration tokens.
//!
//! The sample value is 2014-08-06T13:07:04.054 (a Wednesday). Expected
//! strings are Luxon's for the same call.

use crate::support::*;
use xtime::{
    DateTime, DateTimeOptions, Duration, DurationObject, ErrorKind, NumberingSystem, Settings,
    SettingsOverride,
};

/// `dtu().toFormat(fmt)`.
fn f(fmt: &str) -> String {
    dtu().to_format(fmt)
}

/// The sample at a fixed offset of `minutes`, formatted.
fn at(minutes: i32, fmt: &str) -> String {
    dtu().set_zone_keep_local(minutes).unwrap().to_format(fmt)
}

/// The sample in an IANA zone (same wall time), formatted.
fn zoned(zone: &str, fmt: &str) -> String {
    dtu().set_zone_keep_local(zone).unwrap().to_format(fmt)
}

/// `fromFormat(text, fmt, {zone: "utc"}).toISO()`.
fn p(text: &str, fmt: &str) -> String {
    ff(text, fmt).to_iso()
}

/// `fromFormat(text, fmt, {setZone: true})`.
fn keep(text: &str, fmt: &str) -> DateTime {
    DateTime::from_format_with(text, fmt, &DateTimeOptions::new().set_zone(true)).unwrap()
}

fn unparsable(text: &str, fmt: &str) {
    invalid(
        DateTime::from_format_with(text, fmt, &uo()),
        "unparsable",
        Some(&format!(
            "the input \"{text}\" can't be parsed as format {fmt}"
        )),
    );
}

fn df(o: DurationObject, fmt: &str) -> String {
    Duration::from_object(o).unwrap().to_format(fmt)
}

const TODAY: &str = "2020-07-15";

cases! {
    // ---- toFormat -------------------------------------------------------
    "L324" => fmt_millisecond {
        assert_eq!(f("S"), "54");
        assert_eq!(ud(2014, 8, 6).to_format("S"), "0");
    }
    "L325" => fmt_millisecond_padded {
        assert_eq!(f("SSS"), "054");
    }
    "L326" => fmt_fraction {
        assert_eq!(f("u"), "054");
    }
    "L327" => fmt_hundredths {
        assert_eq!(f("uu"), "05");
    }
    "L328" => fmt_tenths {
        assert_eq!(f("uuu"), "0");
        assert_eq!(dtu().set(dobj().millisecond(954)).unwrap().to_format("uuu"), "9");
    }
    "L329" => fmt_second {
        assert_eq!(f("s ss"), "4 04");
    }
    "L330" => fmt_minute {
        assert_eq!(f("m mm"), "7 07");
    }
    "L331" => fmt_hour_12 {
        assert_eq!(f("h hh"), "1 01");
        let morning = dtu().set(dobj().hour(3)).unwrap();
        assert_eq!(morning.to_format("h hh"), "3 03");
        assert_eq!(dtu().set(dobj().hour(0)).unwrap().to_format("h hh"), "12 12");
        assert_eq!(dtu().set(dobj().hour(12)).unwrap().to_format("h"), "12");
    }
    "L332" => fmt_hour_24 {
        assert_eq!(f("H HH"), "13 13");
        assert_eq!(dtu().set(dobj().hour(3)).unwrap().to_format("H HH"), "3 03");
        assert_eq!(dtu().set(dobj().hour(0)).unwrap().to_format("H HH"), "0 00");
    }
    "L333" => fmt_offset_narrow {
        assert_eq!(at(-240, "Z"), "-4");
        assert_eq!(at(330, "Z"), "+5:30");
        assert_eq!(f("Z"), "+0");
    }
    "L334" => fmt_offset_short {
        assert_eq!(at(-240, "ZZ"), "-04:00");
        assert_eq!(at(330, "ZZ"), "+05:30");
        assert_eq!(f("ZZ"), "+00:00");
    }
    "L335" => fmt_offset_techie {
        assert_eq!(at(-240, "ZZZ"), "-0400");
        assert_eq!(at(330, "ZZZ"), "+0530");
        assert_eq!(f("ZZZ"), "+0000");
    }
    "L336" => fmt_offset_name_short {
        assert_eq!(f("ZZZZ"), "UTC");
        assert_eq!(at(330, "ZZZZ"), "UTC+5:30");
        need_tz!();
        assert_eq!(zoned("America/New_York", "ZZZZ"), "EDT");
        assert_eq!(zoned("America/Los_Angeles", "ZZZZ"), "PDT");
        assert_eq!(ny("2014-01-06T13:07").to_format("ZZZZ"), "EST");
    }
    "L337" => fmt_offset_name_long {
        assert_eq!(f("ZZZZZ"), "UTC");
        assert_eq!(at(330, "ZZZZZ"), "UTC+5:30");
        need_tz!();
        assert_eq!(zoned("America/New_York", "ZZZZZ"), "Eastern Daylight Time");
        assert_eq!(zoned("Asia/Kolkata", "ZZZZZ"), "India Standard Time");
        let paris = DateTimeOptions::new().zone("Europe/Paris");
        let winter = DateTime::from_iso_with("2014-01-01T03:07", &paris).unwrap();
        assert_eq!(winter.to_format("ZZZZZ"), "Central European Standard Time");
    }
    "L338" => fmt_zone_name {
        assert_eq!(f("z"), "UTC");
        assert_eq!(at(330, "z"), "UTC+5:30");
        need_tz!();
        assert_eq!(zoned("America/New_York", "z"), "America/New_York");
        assert_eq!(zoned("Asia/Kolkata", "z"), "Asia/Kolkata");
    }
    "L339" => fmt_meridiem {
        assert_eq!(f("a"), "PM");
        assert_eq!(dtu().set(dobj().hour(3)).unwrap().to_format("a"), "AM");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("a"), "PM");
        assert_eq!(dtu().set_locale("ja").to_format("a"), "午後");
    }
    "L340" => fmt_day {
        assert_eq!(f("d dd"), "6 06");
        assert_eq!(ud(2014, 8, 25).to_format("d dd"), "25 25");
    }
    "L341" => fmt_weekday_number {
        assert_eq!(f("c E"), "3 3");
        assert_eq!(ud(2014, 8, 10).to_format("c E"), "7 7");
    }
    "L342" => fmt_weekday_short {
        assert_eq!(f("ccc EEE"), "Wed Wed");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("ccc EEE"), "mer. mer.");
    }
    "L343" => fmt_weekday_long {
        assert_eq!(f("cccc EEEE"), "Wednesday Wednesday");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("cccc EEEE"), "mercredi mercredi");
    }
    "L344" => fmt_weekday_narrow {
        assert_eq!(f("ccccc EEEEE"), "W W");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("ccccc EEEEE"), "M M");
    }
    "L345" => fmt_month_number {
        assert_eq!(f("L M"), "8 8");
        assert_eq!(ud(2014, 12, 1).to_format("L M"), "12 12");
    }
    "L346" => fmt_month_padded {
        assert_eq!(f("LL MM"), "08 08");
    }
    "L347" => fmt_month_short {
        assert_eq!(f("LLL MMM"), "Aug Aug");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("LLL MMM"), "août août");
        assert_eq!(dtu().set_locale("de").to_format("LLL MMM"), "Aug Aug.");
    }
    "L348" => fmt_month_long {
        assert_eq!(f("LLLL MMMM"), "August August");
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("LLLL MMMM"), "août août");
        // R§7.6 row 6: standalone and format (genitive) forms differ.
        assert_eq!(dtu().set_locale("ru").to_format("LLLL | MMMM"), "август | августа");
    }
    "L349" => fmt_month_narrow {
        assert_eq!(f("LLLLL MMMMM"), "A A");
    }
    "L350" => fmt_year {
        assert_eq!(f("y"), "2014");
        assert_eq!(ud(-44, 3, 15).to_format("y"), "-44");
        assert_eq!(ud(5, 3, 15).to_format("y"), "5");
    }
    "L351" => fmt_year_two_digits {
        assert_eq!(f("yy"), "14");
        assert_eq!(ud(-44, 3, 15).to_format("yy"), "44");
        assert_eq!(ud(5, 3, 15).to_format("yy"), "05");
    }
    "L352" => fmt_year_four_digits {
        assert_eq!(f("yyyy"), "2014");
        assert_eq!(ud(-44, 3, 15).to_format("yyyy"), "-0044");
        assert_eq!(ud(5, 3, 15).to_format("yyyy"), "0005");
    }
    "L353" => fmt_year_six_digits {
        assert_eq!(f("yyyyyy"), "002014");
        assert_eq!(ud(-44, 3, 15).to_format("yyyyyy"), "-000044");
    }
    "L354" => fmt_era {
        assert_eq!(f("G GG GGGGG"), "AD Anno Domini A");
        // R§7.6 row 2.
        assert_eq!(ud(-44, 3, 15).to_format("G GG GGGGG"), "BC Before Christ B");
        need_locales!();
        assert_eq!(ud(-44, 3, 15).set_locale("fr").to_format("GG"), "avant Jésus-Christ");
    }
    "L355" => fmt_week_year {
        assert_eq!(f("kk kkkk"), "14 2014");
        assert_eq!(ud(2005, 1, 1).to_format("kk kkkk"), "04 2004");
    }
    "L356" => fmt_week_number {
        assert_eq!(f("W WW"), "32 32");
        assert_eq!(ud(2005, 1, 1).to_format("W WW"), "53 53");
        assert_eq!(ud(2009, 1, 1).to_format("W WW"), "1 01");
    }
    "L357" => fmt_local_week_year {
        assert_eq!(f("ii iiii"), "14 2014");
        assert_eq!(ud(2005, 1, 1).to_format("ii iiii"), "05 2005");
        assert_eq!(ud(2021, 1, 1).set_locale("de").to_format("iiii"), "2020");
    }
    "L358" => fmt_local_week_number {
        assert_eq!(f("n nn"), "32 32");
        assert_eq!(ud(2005, 1, 1).to_format("n nn"), "1 01");
        assert_eq!(ud(2021, 1, 1).set_locale("de").to_format("n"), "53");
    }
    "L359" => fmt_ordinal {
        assert_eq!(f("o ooo"), "218 218");
        assert_eq!(ud(2016, 1, 3).to_format("o ooo"), "3 003");
    }
    "L360" => fmt_quarter {
        assert_eq!(f("q qq"), "3 03");
        assert_eq!(ud(2016, 1, 3).to_format("q qq"), "1 01");
    }
    "L361" => fmt_unix_seconds {
        assert_eq!(at(-240, "X"), "1407344824");
        assert_eq!(f("X"), "1407330424");
    }
    "L362" => fmt_unix_millis {
        assert_eq!(at(-240, "x"), "1407344824054");
        assert_eq!(f("x"), "1407330424054");
    }
    "L363" => fmt_macro_date {
        assert_eq!(f("D"), "8/6/2014");
        assert_eq!(f("DD"), "Aug 6, 2014");
        assert_eq!(f("DDD"), "August 6, 2014");
        assert_eq!(f("DDDD"), "Wednesday, August 6, 2014");
        need_locales!();
        let fr = dtu().set_locale("fr");
        assert_eq!(fr.to_format("D | DD | DDD | DDDD"), "06/08/2014 | 6 août 2014 | 6 août 2014 | mercredi 6 août 2014");
        let de = dtu().set_locale("de");
        assert_eq!(de.to_format("D | DD | DDD | DDDD"), "6.8.2014 | 6. Aug. 2014 | 6. August 2014 | Mittwoch, 6. August 2014");
    }
    "L364" => fmt_macro_time {
        // en-GB uses the 24-hour clock.
        assert_eq!(dtu().set_locale("en-GB").to_format("t | tt"), "13:07 | 13:07:04");
        if tz() {
            let d = dt();
            assert_eq!(d.to_format("t"), "1:07 PM");
            assert_eq!(d.to_format("tt"), "1:07:04 PM");
            assert_eq!(d.to_format("ttt"), "1:07:04 PM EDT");
            assert_eq!(d.to_format("tttt"), "1:07:04 PM Eastern Daylight Time");
        }
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("t | tt"), "13:07 | 13:07:04");
        assert_eq!(dtu().set_locale("de").to_format("t | tt"), "13:07 | 13:07:04");
    }
    "L365" => fmt_macro_time_24 {
        assert_eq!(f("T"), "13:07");
        assert_eq!(f("TT"), "13:07:04");
        assert_eq!(f("TTT"), "13:07:04 UTC");
        assert_eq!(dtu().set_locale("de").to_format("T | TT"), "13:07 | 13:07:04");
        need_tz!();
        assert_eq!(dt().to_format("TTT"), "13:07:04 EDT");
        assert_eq!(dt().to_format("TTTT"), "13:07:04 Eastern Daylight Time");
    }
    "L366" => fmt_macro_date_time {
        assert_eq!(dtu().set_locale("en-GB").to_format("f | ff"), "06/08/2014, 13:07 | 6 Aug 2014, 13:07");
        if tz() {
            let d = dt();
            assert_eq!(d.to_format("f"), "8/6/2014, 1:07 PM");
            assert_eq!(d.to_format("ff"), "Aug 6, 2014, 1:07 PM");
            assert_eq!(d.to_format("fff"), "August 6, 2014 at 1:07 PM EDT");
            assert_eq!(d.to_format("ffff"), "Wednesday, August 6, 2014 at 1:07 PM Eastern Daylight Time");
        }
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("f | ff"), "06/08/2014 13:07 | 6 août 2014, 13:07");
        assert_eq!(dtu().set_locale("de").to_format("f | ff"), "6.8.2014, 13:07 | 6. Aug. 2014, 13:07");
    }
    "L367" => fmt_macro_date_time_seconds {
        assert_eq!(dtu().set_locale("en-GB").to_format("F | FF"), "06/08/2014, 13:07:04 | 6 Aug 2014, 13:07:04");
        if tz() {
            let d = dt();
            assert_eq!(d.to_format("F"), "8/6/2014, 1:07:04 PM");
            assert_eq!(d.to_format("FF"), "Aug 6, 2014, 1:07:04 PM");
            assert_eq!(d.to_format("FFF"), "August 6, 2014 at 1:07:04 PM EDT");
            assert_eq!(d.to_format("FFFF"), "Wednesday, August 6, 2014 at 1:07:04 PM Eastern Daylight Time");
        }
        need_locales!();
        assert_eq!(dtu().set_locale("fr").to_format("F"), "06/08/2014 13:07:04");
        assert_eq!(dtu().set_locale("de").to_format("F | FF"), "6.8.2014, 13:07:04 | 6. Aug. 2014, 13:07:04");
    }
    "L368" => fmt_unknown_tokens_verbatim {
        // R§7.6 row 1.
        assert_eq!(f("yyyyy"), "yyyyy");
        assert_eq!(f("Q"), "Q");
        assert_eq!(f("yyyy-QQ!"), "2014-QQ!");
    }

    // ---- fromFormat -----------------------------------------------------
    "L369" => parse_milliseconds {
        assert_eq!(ff("123", "S").millisecond(), 123);
        assert_eq!(ff("5", "S").millisecond(), 5);
        assert_eq!(ff("054", "SSS").millisecond(), 54);
        // R§7.5 row 12: `S` is an integer.
        assert_eq!(ff("04.5", "ss.S").millisecond(), 5);
    }
    "L370" => parse_fraction {
        assert_eq!(ff("04.5", "ss.u").millisecond(), 500);
        assert_eq!(ff("04.54", "ss.uu").millisecond(), 540);
        assert_eq!(ff("04.5", "ss.uuu").millisecond(), 500);
        assert_eq!(ff("04.123456", "ss.u").millisecond(), 123);
    }
    "L371" => parse_time_fields {
        assert_eq!(p("5 6 7", "H m s"), format!("{TODAY}T05:06:07.000Z"));
        assert_eq!(p("05:06:07", "HH:mm:ss"), format!("{TODAY}T05:06:07.000Z"));
        assert_eq!(p("05:06:07 PM", "hh:mm:ss a"), format!("{TODAY}T17:06:07.000Z"));
        // R§7.5 row 22.
        assert_eq!(p("24:00", "HH:mm"), "2020-07-16T00:00:00.000Z");
    }
    "L372" => parse_meridiem {
        assert_eq!(p("1 pm", "h a"), format!("{TODAY}T13:00:00.000Z"));
        assert_eq!(p("12 AM", "h a"), format!("{TODAY}T00:00:00.000Z"));
        assert_eq!(p("12 PM", "h a"), format!("{TODAY}T12:00:00.000Z"));
        // R§7.5 rows 6 and 7.
        invalid(
            DateTime::from_format_with("13:07 PM", "h:mm a", &uo()),
            "the 12-hour value \"13\" is not in the [1, 12] range",
            None,
        );
        let e = DateTime::from_format_with("13:07 PM", "H:mm a", &uo()).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::ConflictingSpecification);
        assert_eq!(e.reason(), "Can't include meridiem when specifying 24-hour format");
    }
    "L373" => parse_day_and_ordinal {
        assert_eq!(p("2014 6 8", "yyyy d M"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("2014 06 08", "yyyy dd MM"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("2014 218", "yyyy ooo"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("2014 5", "yyyy o"), "2014-01-05T00:00:00.000Z");
        let e = DateTime::from_format_with("6 218 2014", "d o y", &uo()).unwrap_err();
        assert_eq!(e.reason(), "Can't mix ordinal dates with month/day");
    }
    "L374" => parse_month {
        for (text, fmt) in [
            ("8 2014", "M yyyy"),
            ("08 2014", "MM yyyy"),
            ("8 2014", "L yyyy"),
            ("08 2014", "LL yyyy"),
            ("Aug 2014", "MMM yyyy"),
            ("August 2014", "MMMM yyyy"),
            ("Aug 2014", "LLL yyyy"),
            ("august 2014", "LLLL yyyy"),
        ] {
            assert_eq!(p(text, fmt), "2014-08-01T00:00:00.000Z", "{text} / {fmt}");
        }
        // R§7.5 row 19.
        need_locales!();
        let fr = uo().locale("fr");
        let d = DateTime::from_format_with("25 mai 1982", "dd MMMM yyyy", &fr).unwrap();
        assert_eq!(d.to_iso(), "1982-05-25T00:00:00.000Z");
        let d = DateTime::from_format_with("6 août 2014", "d MMM yyyy", &fr).unwrap();
        assert_eq!(d.to_iso_date(), "2014-08-06");
        unparsable("Agu 2014", "MMM yyyy");
    }
    "L375" => parse_weekday {
        assert_eq!(p("3 2014-W32", "E kkkk-'W'W"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("Wed 2014-08-06", "EEE yyyy-MM-dd"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("Wednesday 2014-08-06", "cccc yyyy-MM-dd"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("3 2014-08-06", "c yyyy-MM-dd"), "2014-08-06T00:00:00.000Z");
        // R§7.5 rows 8 and 9.
        invalid(
            DateTime::from_format_with("Thu 2014-08-06", "EEE yyyy-MM-dd", &uo()),
            "mismatched weekday",
            Some("you can't specify both a weekday of 4 and a date of 2014-08-06T00:00:00.000Z"),
        );
        assert_eq!(p("Mon", "EEE"), "2020-07-13T00:00:00.000Z");
        need_locales!();
        let fr = uo().locale("fr");
        let d = DateTime::from_format_with("mercredi 2014-08-06", "EEEE yyyy-MM-dd", &fr).unwrap();
        assert_eq!(d.to_iso_date(), "2014-08-06");
    }
    "L376" => parse_year {
        assert_eq!(p("1", "y"), "0001-01-01T00:00:00.000Z");
        assert_eq!(ff("123456", "y").year(), 123_456);
        assert_eq!(ff("14", "yy").year(), 2014);
        assert_eq!(ff("1982", "yy").year(), 1982);
        assert_eq!(ff("2014", "yyyy").year(), 2014);
        assert_eq!(ff("12014", "yyyyy").year(), 12_014);
        assert_eq!(ff("002014", "yyyyyy").year(), 2014);
        unparsable("14", "yyyy");
        unparsable("2014", "yyyyyy");
    }
    "L377" => parse_week_year_and_number {
        assert_eq!(p("14 32", "kk W"), "2014-08-04T00:00:00.000Z");
        assert_eq!(p("2014 05 3", "kkkk WW E"), "2014-01-29T00:00:00.000Z");
    }
    "L378" => parse_quarter {
        // R§7.5 row 10.
        assert_eq!(p("Q3 2014", "'Q'q yyyy"), "2014-07-01T00:00:00.000Z");
        assert_eq!(p("04 2014", "qq yyyy"), "2014-10-01T00:00:00.000Z");
        assert_eq!(p("1 2014", "q yyyy"), "2014-01-01T00:00:00.000Z");
    }
    "L379" => parse_era {
        // R§7.5 row 11.
        assert_eq!(p("BC 44", "G y"), "-000044-01-01T00:00:00.000Z");
        assert_eq!(p("44 AD", "y G"), "0044-01-01T00:00:00.000Z");
        assert_eq!(p("44 Before Christ", "y GG"), "-000044-01-01T00:00:00.000Z");
        assert_eq!(p("2014 Anno Domini", "y GG"), "2014-01-01T00:00:00.000Z");
    }
    "L380" => parse_offset {
        let d = keep("2014-08-06 13:07 +5", "yyyy-MM-dd HH:mm Z");
        assert_eq!(d.to_iso(), "2014-08-06T13:07:00.000+05:00");
        let d = keep("2014-08-06 13:07 -05:30", "yyyy-MM-dd HH:mm ZZ");
        assert_eq!(d.to_iso(), "2014-08-06T13:07:00.000-05:30");
        // R§7.5 row 21.
        let d = keep("2014-08-06 13:07 +0530", "yyyy-MM-dd HH:mm ZZZ");
        assert_eq!(d.to_iso(), "2014-08-06T13:07:00.000+05:30");
        assert_eq!(d.zone_name(), "UTC+5:30");
        // Without `setZone` the instant is converted to the target zone.
        assert_eq!(p("2014-08-06 13:07 +0530", "yyyy-MM-dd HH:mm ZZZ"), "2014-08-06T07:37:00.000Z");
    }
    "L381" => parse_zone_name {
        need_tz!();
        // R§7.5 row 20.
        let d = keep("2014-08-06 13:07 Europe/Paris", "yyyy-MM-dd HH:mm z");
        assert_eq!(d.to_iso(), "2014-08-06T13:07:00.000+02:00");
        assert_eq!(d.zone_name(), "Europe/Paris");
        assert_eq!(p("2014-08-06 13:07 Europe/Paris", "yyyy-MM-dd HH:mm z"), "2014-08-06T11:07:00.000Z");
        // Quirk 13: a zone name with digits, which Luxon's `z` does not match.
        let d = keep("2014-08-06 13:07 Etc/GMT+5", "yyyy-MM-dd HH:mm z");
        assert_eq!(d.to_iso(), "2014-08-06T13:07:00.000-05:00");
    }
    "L382" => parse_macro_tokens {
        assert_eq!(p("8/6/2014", "D"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("Aug 6, 2014", "DD"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("August 6, 2014", "DDD"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("Wednesday, August 6, 2014", "DDDD"), "2014-08-06T00:00:00.000Z");
        assert_eq!(p("1:07 PM", "t"), format!("{TODAY}T13:07:00.000Z"));
        assert_eq!(p("1:07:04 PM", "tt"), format!("{TODAY}T13:07:04.000Z"));
        assert_eq!(p("13:07", "T"), format!("{TODAY}T13:07:00.000Z"));
        assert_eq!(p("13:07:04", "TT"), format!("{TODAY}T13:07:04.000Z"));
        // R§7.5 rows 16 and 17.
        assert_eq!(p("8/6/2014, 1:07 PM", "f"), "2014-08-06T13:07:00.000Z");
        assert_eq!(p("Aug 6, 2014, 1:07 PM", "ff"), "2014-08-06T13:07:00.000Z");
        assert_eq!(p("8/6/2014, 1:07:04 PM", "F"), "2014-08-06T13:07:04.000Z");
        assert_eq!(p("Aug 6, 2014, 1:07:04 PM", "FF"), "2014-08-06T13:07:04.000Z");
        unparsable("August 6, 2014 at 1:07 PM EDT", "fff");
        need_locales!();
        let fr = uo().locale("fr");
        let d = DateTime::from_format_with("06/08/2014 13:07", "f", &fr).unwrap();
        assert_eq!(d.to_iso(), "2014-08-06T13:07:00.000Z");
    }
    "L383" => parse_literals {
        // R§7.5 rows 13 and 14.
        assert_eq!(p("HELLO 2014", "'hello' yyyy"), "2014-01-01T00:00:00.000Z");
        assert_eq!(p("2014T08", "yyyy'T'MM"), "2014-08-01T00:00:00.000Z");
        assert_eq!(p("2014-08/06", "yyyy-MM/dd"), "2014-08-06T00:00:00.000Z");
        unparsable("2014  08", "yyyy MM");
        unparsable("2014x08", "yyyy-MM");
    }
    "L384" => parse_numbering_systems {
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
            let d = DateTime::from_format_with(text, "yyyy", &uo().numbering_system(ns)).unwrap();
            assert_eq!(d.to_iso(), "1982-01-01T00:00:00.000Z", "{name}");
        }
        let thai = uo().numbering_system(NumberingSystem::Thai);
        let d = DateTime::from_format_with("๑๙๘๒-๐๕", "yyyy-MM", &thai).unwrap();
        assert_eq!(d.to_iso_date(), "1982-05-01");
    }
    "L385" => parse_two_digit_cutoff {
        // R§7.5 row 23.
        assert_eq!(ff("60", "yy").year(), 2060);
        assert_eq!(ff("61", "yy").year(), 1961);
        assert_eq!(ff("14 32", "kk W").week_year(), 2014);
        let _g = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(2050));
        assert_eq!(ff("50", "yy").year(), 2050);
        assert_eq!(ff("51", "yy").year(), 1951);
    }

    // ---- Duration toFormat ---------------------------------------------
    "L386" => dur_milliseconds {
        assert_eq!(df(dur().seconds(2).milliseconds(7), "S"), "2007");
        assert_eq!(df(dur().milliseconds(7), "SSS"), "007");
    }
    "L387" => dur_seconds {
        assert_eq!(df(dur().minutes(1).seconds(5), "s"), "65");
        assert_eq!(df(dur().seconds(5), "ss"), "05");
    }
    "L388" => dur_minutes {
        assert_eq!(df(dur().hours(1).minutes(30), "m"), "90");
        assert_eq!(df(dur().hours(1.75), "h:mm"), "1:45");
    }
    "L389" => dur_hours {
        assert_eq!(df(dur().days(1).hours(2), "h"), "26");
        assert_eq!(df(dur().seconds(3661), "hh:mm:ss"), "01:01:01");
    }
    "L390" => dur_days {
        assert_eq!(df(dur().weeks(1).days(2), "d"), "9");
        assert_eq!(df(dur().hours(36), "d h"), "1 12");
    }
    "L391" => dur_weeks {
        assert_eq!(df(dur().days(15), "w"), "2");
        assert_eq!(df(dur().days(15), "w d"), "2 1");
    }
    "L392" => dur_months {
        assert_eq!(df(dur().years(1).months(2), "M"), "14");
        assert_eq!(df(dur().years(1).days(6).seconds(2), "M S"), "12 518402000");
    }
    "L393" => dur_years {
        assert_eq!(df(dur().months(30), "y"), "2");
        assert_eq!(df(dur().months(30), "y M"), "2 6");
    }
    "L394" => dur_padding_quotes_and_shift {
        let all = dur().years(1).months(2).weeks(1).days(3).hours(4).minutes(5).seconds(6).milliseconds(7);
        assert_eq!(df(all, "y M w d h m s S"), "1 2 1 3 4 5 6 7");
        assert_eq!(df(dur().years(1).days(6).seconds(2), "yy dd sss"), "01 06 002");
        assert_eq!(df(dur().days(15), "w 'weeks' d 'days'"), "2 weeks 1 days");
        assert_eq!(df(dur().hours(1).minutes(5), "h 'h' m''"), "1 h 5'");
    }
}
