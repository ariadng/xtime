// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L176–L227: Duration.

use crate::support::*;
use std::any::Any;
use xtime::{
    ConversionAccuracy, ConversionMatrix, Duration, DurationFormatOptions, DurationObject,
    DurationOptions, ErrorKind, HumanOptions, IntoDuration, IsoFormat, IsoOptions, ListStyle,
    NumberingSystem, SignMode, Unit, UnitDisplay,
};

fn d(o: DurationObject) -> Duration {
    Duration::from_object(o).unwrap()
}

fn longterm(o: DurationObject) -> Duration {
    let opts = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    Duration::from_object_with(o, &opts).unwrap()
}

/// Every unit set, as in the research report's samples.
fn all_units() -> Duration {
    d(dur()
        .years(1)
        .quarters(2)
        .months(3)
        .weeks(4)
        .days(5)
        .hours(6)
        .minutes(7)
        .seconds(8)
        .milliseconds(9))
}

fn fmt(o: DurationObject, f: &str) -> String {
    d(o).to_format(f)
}

fn fmt_sign(o: DurationObject, f: &str, sign_mode: SignMode) -> String {
    let opts = DurationFormatOptions {
        sign_mode,
        ..DurationFormatOptions::default()
    };
    d(o).to_format_with(f, opts)
}

cases! {
    "L176" => from_millis {
        let x = Duration::from_millis(3_600_000);
        assert_eq!(x.to_object(), dur().milliseconds(3_600_000));
        assert_eq!(x.as_unit(Unit::Hour), 1.0);
    }
    "L177" => from_object {
        let x = d(dur().years(1).quarters(2).months(3).weeks(4).days(5).hours(6).minutes(7).seconds(8).milliseconds(9));
        assert_eq!(x.to_iso(), "P1Y9M4W5DT6H7M8.009S");
        // Singular names and any case, through the dynamic path.
        let o = DurationObject::from_pairs(&[("hour", 1.0), ("Minutes", 30.0)]).unwrap();
        assert_eq!(d(o).to_object(), dur().hours(1).minutes(30));
        let e = DurationObject::from_pairs(&[("fortnights", 1.0)]).unwrap_err();
        assert_eq!(e.reason(), "Invalid unit fortnights");
        // Single-unit constructors are shorthands.
        assert_eq!(Duration::from_hours(2).to_object(), dur().hours(2));
    }
    "L178" => option_locale {
        let x = Duration::from_object_with(dur().months(1).days(2), &DurationOptions::new().locale("fr")).unwrap();
        assert_eq!(x.locale(), "fr");
        need_locales!();
        assert_eq!(x.to_human(), "1\u{a0}mois, 2\u{a0}jours");
    }
    "L179" => option_numbering_system {
        let o = DurationOptions::new().numbering_system(NumberingSystem::Beng);
        let x = Duration::from_object_with(dur().hours(3).minutes(5), &o).unwrap();
        assert_eq!(x.numbering_system(), Some(NumberingSystem::Beng));
        assert_eq!(x.to_format("h:mm"), "৩:০৫");
    }
    "L180" => option_conversion_accuracy {
        // R§7.7 row 4.
        assert_eq!(longterm(dur().years(1)).as_unit(Unit::Day), 365.2425);
        assert_eq!(longterm(dur().years(1)).conversion_accuracy(), ConversionAccuracy::Longterm);
        assert_eq!(d(dur().years(1)).as_unit(Unit::Day), 365.0);
    }
    "L181" => option_matrix {
        // A 350-day business year, as a Luxon user passes `matrix`.
        let m = ConversionMatrix::custom(
            ConversionAccuracy::Casual,
            &[(Unit::Year, Unit::Week, 50.0), (Unit::Year, Unit::Day, 350.0)],
        )
        .unwrap();
        let o = DurationOptions::new().matrix(m);
        let x = Duration::from_object_with(dur().years(1), &o).unwrap();
        assert_eq!(x.as_unit(Unit::Day), 350.0);
        assert_eq!(x.as_unit(Unit::Week), 50.0);
        assert_eq!(x.matrix().ratio(Unit::Year, Unit::Day), Some(350.0));
        assert_eq!(x.matrix().ratio(Unit::Day, Unit::Hour), Some(24.0));
    }
    "L182" => from_duration_like {
        let from_number: Duration = 5000i64.into_duration().unwrap();
        assert_eq!(from_number.to_object(), dur().milliseconds(5000));
        let from_object: Duration = dur().hours(1).into_duration().unwrap();
        assert_eq!(from_object.to_object(), dur().hours(1));
        let same: Duration = d(dur().days(2)).into_duration().unwrap();
        assert_eq!(same.to_object(), dur().days(2));
        let std: Duration = std::time::Duration::from_millis(1500).into_duration().unwrap();
        assert_eq!(std.to_millis(), 1500.0);
    }
    "L183" => from_iso {
        assert_eq!(
            Duration::from_iso("P3Y6M1W4DT12H30M5S").unwrap().to_object(),
            dur().years(3).months(6).weeks(1).days(4).hours(12).minutes(30).seconds(5)
        );
        assert_eq!("PT1H30M".parse::<Duration>().unwrap().to_object(), dur().hours(1).minutes(30));
        invalid(
            Duration::from_iso("bad"),
            "unparsable",
            Some("the input \"bad\" can't be parsed as ISO 8601"),
        );
    }
    "L184" => from_iso_time {
        assert_eq!(
            Duration::from_iso_time("11:22:33.444").unwrap().to_object(),
            dur().hours(11).minutes(22).seconds(33).milliseconds(444)
        );
        assert_eq!(
            Duration::from_iso_time("1122").unwrap().to_object(),
            dur().hours(11).minutes(22).seconds(0)
        );
        reason(Duration::from_iso_time("nope"), "unparsable");
    }
    "L185" => invalid_constructor_is_an_error_value {
        fn refuse() -> xtime::Result<Duration> {
            Err(xtime::Error::custom("because", Some("it is".to_string())))
        }
        let e = refuse().unwrap_err();
        assert_eq!((e.kind(), e.reason().as_ref()), (ErrorKind::Custom, "because"));
        assert_eq!(e.explanation().as_deref(), Some("it is"));
    }
    "L186" => normalize_unit {
        assert_eq!("Hour".parse::<Unit>().unwrap(), Unit::Hour);
        assert_eq!("Hour".parse::<Unit>().unwrap().plural(), "hours");
        assert_eq!("quarters".parse::<Unit>().unwrap(), Unit::Quarter);
        assert_eq!("MILLISECONDS".parse::<Unit>().unwrap().singular(), "millisecond");
        let e = "fortnight".parse::<Unit>().unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidUnit);
        assert_eq!(e.reason(), "Invalid unit fortnight");
        assert!("".parse::<Unit>().is_err());
    }
    "L187" => is_duration_is_the_type {
        fn is_duration(value: &dyn Any) -> bool {
            value.is::<Duration>()
        }
        assert!(is_duration(&Duration::from_millis(1)));
        assert!(!is_duration(&ud(2017, 1, 1)));
        assert!(!is_duration(&std::time::Duration::from_millis(1)));
    }
    "L188" => locale {
        assert_eq!(d(dur().hours(1)).locale(), "en-US");
        assert_eq!(d(dur().hours(1)).reconfigure(&DurationOptions::new().locale("fr")).locale(), "fr");
    }
    "L189" => numbering_system {
        assert_eq!(d(dur().hours(1)).numbering_system(), None);
        let o = DurationOptions::new().numbering_system(NumberingSystem::Beng);
        assert_eq!(d(dur().hours(1)).reconfigure(&o).numbering_system(), Some(NumberingSystem::Beng));
    }
    "L190" => conversion_accuracy {
        assert_eq!(d(dur().hours(1)).conversion_accuracy(), ConversionAccuracy::Casual);
        assert_eq!(longterm(dur().hours(1)).conversion_accuracy(), ConversionAccuracy::Longterm);
    }
    "L191" => years {
        assert_eq!(all_units().years(), 1.0);
        assert_eq!(d(dur().hours(1)).years(), 0.0);
    }
    "L192" => quarters {
        assert_eq!(all_units().quarters(), 2.0);
    }
    "L193" => months {
        assert_eq!(all_units().months(), 3.0);
    }
    "L194" => weeks {
        assert_eq!(all_units().weeks(), 4.0);
    }
    "L195" => days {
        assert_eq!(all_units().days(), 5.0);
    }
    "L196" => hours {
        assert_eq!(all_units().hours(), 6.0);
        // R§7.7 row 10.
        assert_eq!(d(dur().hours(0.1)).plus(dur().hours(0.2)).unwrap().hours(), 0.300_000_000_000_000_04);
    }
    "L197" => minutes {
        assert_eq!(all_units().minutes(), 7.0);
    }
    "L198" => seconds {
        assert_eq!(all_units().seconds(), 8.0);
    }
    "L199" => milliseconds {
        assert_eq!(all_units().milliseconds(), 9.0);
    }
    "L200" => is_valid_is_result {
        assert!(Duration::from_iso("PT1H").is_ok());
        assert!(Duration::from_iso("bad").is_err());
        assert!(Duration::from_object(dur().hours(f64::NAN)).is_err());
    }
    "L201" => invalid_reason {
        assert_eq!(Duration::from_iso("bad").unwrap_err().reason(), "unparsable");
        assert_eq!(Duration::from_iso("bad").unwrap_err().kind(), ErrorKind::Unparsable);
    }
    "L202" => invalid_explanation {
        assert_eq!(
            Duration::from_iso("bad").unwrap_err().explanation().as_deref(),
            Some("the input \"bad\" can't be parsed as ISO 8601")
        );
        // R§7.1 row 22: the text Luxon throws with `throwOnInvalid`.
        assert_eq!(
            format!("Invalid Duration: {}", Duration::from_iso("bad").unwrap_err()),
            "Invalid Duration: unparsable: the input \"bad\" can't be parsed as ISO 8601"
        );
    }
    "L203" => get {
        let x = d(dur().hours(1).minutes(30));
        assert_eq!(x.get(Unit::Minute), 30.0);
        assert_eq!(x.get(Unit::Second), 0.0);
        assert_eq!(x.get("minutes".parse().unwrap()), 30.0);
    }
    "L204" => set {
        let x = d(dur().hours(2).minutes(7)).set(dur().minutes(9).seconds(1)).unwrap();
        assert_eq!(x.to_object(), dur().hours(2).minutes(9).seconds(1));
    }
    "L205" => reconfigure {
        let o = DurationOptions::new().locale("fr").numbering_system(NumberingSystem::Beng);
        let x = d(dur().hours(1)).reconfigure(&o);
        assert_eq!((x.locale(), x.numbering_system()), ("fr", Some(NumberingSystem::Beng)));
        assert_eq!(x.to_object(), dur().hours(1));
        let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
        let long = d(dur().years(1)).reconfigure(&o);
        assert_eq!(long.conversion_accuracy(), ConversionAccuracy::Longterm);
        // Quirk 6: the matrix follows the accuracy (Luxon keeps the casual matrix: 365).
        assert_eq!(long.as_unit(Unit::Day), 365.2425);
    }
    "L206" => plus {
        let x = d(dur().hours(2).minutes(7)).plus(dur().minutes(10).seconds(3)).unwrap();
        assert_eq!(x.to_object(), dur().hours(2).minutes(17).seconds(3));
        let y = d(dur().hours(1)).plus(1500i64).unwrap();
        assert_eq!(y.to_object(), dur().hours(1).milliseconds(1500));
        let z = (d(dur().hours(1)) + d(dur().hours(2))).unwrap();
        assert_eq!(z.hours(), 3.0);
    }
    "L207" => minus {
        let x = d(dur().hours(2).minutes(7)).minus(dur().hours(3).days(1)).unwrap();
        assert_eq!(x.to_object(), dur().days(-1).hours(-1).minutes(7));
        assert_eq!(x.to_iso(), "P-1DT-1H7M");
    }
    "L208" => negate {
        let x = d(dur().hours(2).minutes(-7).seconds(0)).negate();
        assert_eq!(x.to_object(), dur().hours(-2).minutes(7).seconds(0));
        // R§7.7 row 8: no negative zero.
        assert!(x.seconds().is_sign_positive());
        assert_eq!((-d(dur().days(1))).days(), -1.0);
    }
    "L209" => map_units {
        let x = d(dur().hours(1).minutes(30)).map_units(|v, _| v * 2.0).unwrap();
        assert_eq!(x.to_object(), dur().hours(2).minutes(60));
        let y = d(dur().hours(1).minutes(30))
            .map_units(|v, u| if u == Unit::Hour { v * 2.0 } else { v })
            .unwrap();
        assert_eq!(y.to_object(), dur().hours(2).minutes(30));
    }
    "L210" => as_unit {
        assert_eq!(d(dur().hours(2).minutes(30)).as_unit(Unit::Minute), 150.0);
        assert_eq!(d(dur().minutes(90)).as_unit(Unit::Hour), 1.5);
        // R§7.7 row 2.
        let x = d(dur().years(1)).shift_to(Unit::Month).shift_to(Unit::Day);
        assert_eq!(x.as_unit(Unit::Year), 0.986_301_369_863_013_6);
    }
    "L211" => shift_to {
        let x = d(dur().hours(2).minutes(90).seconds(7205)).shift_to([Unit::Hour, Unit::Minute, Unit::Second]);
        assert_eq!(x.to_object(), dur().hours(5).minutes(30).seconds(5));
        let y = d(dur().days(1.5)).shift_to([Unit::Day, Unit::Hour]);
        assert_eq!(y.to_object(), dur().days(1).hours(12));
        let z = d(dur().hours(36).months(14)).shift_to([Unit::Year, Unit::Month, Unit::Day, Unit::Hour]);
        assert_eq!(z.to_object(), dur().years(1).months(2).days(1).hours(12));
    }
    "L212" => shift_to_all {
        let x = d(dur().years(2).days(800).seconds(3661.001)).shift_to_all();
        let o = x.to_object();
        assert_eq!(o.get(Unit::Quarter), None);
        assert_eq!(
            (x.years(), x.months(), x.weeks(), x.days(), x.hours(), x.minutes(), x.seconds()),
            (4.0, 2.0, 1.0, 3.0, 1.0, 1.0, 1.0)
        );
        // The float remainder is Luxon's, bit for bit.
        assert_eq!(x.milliseconds(), 1.000_000_000_203_726_8);
    }
    "L213" => normalize {
        let x = d(dur().hours(2).minutes(150).seconds(-30)).normalize();
        assert_eq!(x.to_object(), dur().hours(4).minutes(29).seconds(30));
        let y = d(dur().years(2).seconds(5000)).normalize();
        assert_eq!(y.to_object(), dur().years(2).seconds(5000));
    }
    "L214" => rescale {
        let x = d(dur().milliseconds(90_061_001)).rescale();
        assert_eq!(x.to_object(), dur().days(1).hours(1).minutes(1).seconds(1).milliseconds(1));
    }
    "L215" => remove_zeros {
        let x = d(dur().hours(0).minutes(5).seconds(0)).remove_zeros();
        assert_eq!(x.to_object(), dur().minutes(5));
    }
    "L216" => to_object {
        let o = d(dur().hours(1).minutes(30)).to_object();
        assert_eq!(o, dur().hours(1).minutes(30));
        assert_eq!(o.get(Unit::Hour), Some(1.0));
        assert_eq!(o.get(Unit::Second), None);
    }
    "L217" => to_iso {
        assert_eq!(all_units().to_iso(), "P1Y9M4W5DT6H7M8.009S");
        assert_eq!(d(dur().seconds(1.5).milliseconds(250)).to_iso(), "PT1.75S");
        assert_eq!(d(dur()).to_iso(), "PT0S");
        assert_eq!(d(dur().hours(-2).minutes(5)).to_iso(), "PT-2H5M");
        assert_eq!(d(dur().weeks(2)).to_iso(), "P2W");
    }
    "L218" => to_iso_time {
        let x = d(dur().hours(11).minutes(22).seconds(33).milliseconds(444));
        assert_eq!(x.to_iso_time().as_deref(), Some("11:22:33.444"));
        let eleven = d(dur().hours(11));
        let t = |o: IsoOptions| eleven.to_iso_time_with(&o);
        assert_eq!(t(IsoOptions::new().suppress_seconds(true)).as_deref(), Some("11:00"));
        assert_eq!(t(IsoOptions::new().suppress_milliseconds(true)).as_deref(), Some("11:00:00"));
        assert_eq!(t(IsoOptions::new().include_prefix(true)).as_deref(), Some("T11:00:00.000"));
        let basic = d(dur().hours(11).minutes(5)).to_iso_time_with(&IsoOptions::new().format(IsoFormat::Basic));
        assert_eq!(basic.as_deref(), Some("110500.000"));
        assert_eq!(d(dur().hours(25)).to_iso_time(), None);
        assert_eq!(d(dur().hours(-1)).to_iso_time(), None);
    }
    "L219" => to_json_and_to_string {
        let x = d(dur().hours(1).minutes(30));
        assert_eq!(x.to_json(), "PT1H30M");
        assert_eq!(x.to_string(), "PT1H30M");
    }
    "L220" => to_millis {
        assert_eq!(d(dur().hours(1).minutes(30)).to_millis(), 5_400_000.0);
        assert_eq!(d(dur().years(1)).to_millis(), 31_536_000_000.0);
        let std = std::time::Duration::try_from(&d(dur().seconds(2))).unwrap();
        assert_eq!(std.as_millis(), 2000);
    }
    "L221" => to_format {
        let o = dur().years(1).days(6).seconds(2);
        assert_eq!(fmt(o, "y d s"), "1 6 2");
        assert_eq!(fmt(o, "yy dd sss"), "01 06 002");
        assert_eq!(fmt(o, "M S"), "12 518402000");
        assert_eq!(fmt(dur().hours(1.75), "h:mm"), "1:45");
        assert_eq!(fmt(dur().seconds(3661), "hh:mm:ss"), "01:01:01");
        // R§7.6 rows 12 and 13: floored unless `floor: false`.
        assert_eq!(fmt(dur().hours(1.5), "h"), "1");
        assert_eq!(fmt(dur().hours(-1.5), "h"), "-2");
        let exact = DurationFormatOptions { floor: false, ..DurationFormatOptions::default() };
        assert_eq!(d(dur().hours(1.5)).to_format_with("h", exact), "1.5");
    }
    "L222" => to_format_sign_mode {
        let neg = dur().hours(-1).minutes(-30);
        let pos = dur().hours(1).minutes(30);
        assert_eq!(fmt(neg, "h:mm"), "-1:-30");
        assert_eq!(fmt_sign(neg, "h:mm", SignMode::Negative), "-1:-30");
        assert_eq!(fmt_sign(pos, "h:mm", SignMode::All), "+1:+30");
        assert_eq!(fmt_sign(neg, "h:mm", SignMode::All), "-1:-30");
        assert_eq!(fmt_sign(neg, "h:mm", SignMode::NegativeLargestOnly), "-1:30");
        assert_eq!(fmt_sign(pos, "h:mm", SignMode::NegativeLargestOnly), "1:30");
    }
    "L223" => to_human {
        let x = d(dur().days(1).hours(2).minutes(3));
        assert_eq!(x.to_human(), "1 day, 2 hours, 3 minutes");
        assert_eq!(x.to_human_with(&HumanOptions::new().unit_display(UnitDisplay::Short)), "1 day, 2 hr, 3 min");
        let narrow = HumanOptions::new().unit_display(UnitDisplay::Narrow).list_style(ListStyle::Narrow);
        assert_eq!(x.to_human_with(&narrow), "1d, 2h, 3m");
        assert_eq!(
            x.to_human_with(&HumanOptions::new().list_style(ListStyle::Long)),
            "1 day, 2 hours, and 3 minutes"
        );
        let zeros = d(dur().days(1).hours(0).minutes(3));
        assert_eq!(zeros.to_human_with(&HumanOptions::new().show_zeros(false)), "1 day, 3 minutes");
        assert_eq!(zeros.to_human(), "1 day, 0 hours, 3 minutes");
        assert_eq!(d(dur().hours(1.5)).to_human(), "1.5 hours");
        need_locales!();
        let fr = DurationOptions::new().locale("fr");
        assert_eq!(Duration::from_object_with(dur().months(1).days(2), &fr).unwrap().to_human(), "1\u{a0}mois, 2\u{a0}jours");
        let de = DurationOptions::new().locale("de");
        assert_eq!(
            Duration::from_object_with(dur().hours(3).minutes(5), &de).unwrap().to_human(),
            "3 Stunden und 5 Minuten"
        );
    }
    "L224" => equals {
        // R§7.7 row 11.
        assert!(d(dur().hours(1)).equals(&d(dur().hours(1).minutes(0))));
        assert!(!d(dur().hours(1)).equals(&d(dur().minutes(60))));
        let fr = Duration::from_object_with(dur().hours(1), &DurationOptions::new().locale("fr")).unwrap();
        assert!(!d(dur().hours(1)).equals(&fr));
    }
    "L225" => inspect {
        assert_eq!(
            format!("{:?}", d(dur().hours(1).minutes(30))),
            "Duration { values: {\"hours\":1,\"minutes\":30} }"
        );
        assert_eq!(format!("{:?}", d(dur().seconds(1.5))), "Duration { values: {\"seconds\":1.5} }");
    }
    "L226" => casual_matrix {
        // R§4.2.
        let a = |o: DurationObject, u: Unit| d(o).as_unit(u);
        assert_eq!(a(dur().years(1), Unit::Day), 365.0);
        assert_eq!(a(dur().years(1), Unit::Week), 52.0);
        assert_eq!(a(dur().years(1), Unit::Quarter), 4.0);
        assert_eq!(a(dur().years(1), Unit::Month), 12.0);
        assert_eq!(a(dur().years(1), Unit::Millisecond), 31_536_000_000.0);
        assert_eq!(a(dur().quarters(1), Unit::Day), 91.0);
        assert_eq!(a(dur().months(1), Unit::Day), 30.0);
        assert_eq!(a(dur().months(1), Unit::Week), 4.0);
        assert_eq!(a(dur().weeks(1), Unit::Hour), 168.0);
        assert_eq!(a(dur().days(1), Unit::Second), 86_400.0);
    }
    "L227" => longterm_matrix {
        let a = |o: DurationObject, u: Unit| longterm(o).as_unit(u);
        assert_eq!(a(dur().years(1), Unit::Day), 365.2425);
        assert_eq!(a(dur().years(1), Unit::Hour), 8765.82);
        assert_eq!(a(dur().years(1), Unit::Week), 52.1775);
        assert_eq!(a(dur().years(1), Unit::Millisecond), 31_556_952_000.0);
        assert_eq!(a(dur().quarters(1), Unit::Day), 91.310_625);
        assert_eq!(a(dur().months(1), Unit::Day), 30.436_875);
        assert_eq!(a(dur().months(1), Unit::Week), 4.348_125_000_000_000_5);
        assert_eq!(a(dur().weeks(1), Unit::Hour), 168.0);
    }
}
