// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! L228–L271: Interval.

use crate::support::*;
use std::any::Any;
use xtime::{DateTime, ErrorKind, FormatOptions, Interval, IsoOptions, StartOfOptions, Unit};

const A: &str = "2017-01-01T00:00:00.000Z";

/// `[2017-01-01, 2017-01-10)` in UTC.
fn base() -> Interval {
    iv("2017-01-01", "2017-01-10")
}

/// An interval between two New York wall times.
fn ny_iv(a: &str, b: &str) -> Interval {
    Interval::from_date_times(&ny(a), &ny(b)).unwrap()
}

cases! {
    "L228" => from_date_times {
        let i = Interval::from_date_times(&iso("2017-01-01"), &iso("2017-01-10")).unwrap();
        assert_eq!(i.to_iso(), "2017-01-01T00:00:00.000Z/2017-01-10T00:00:00.000Z");
        let e = Interval::from_date_times(&iso("2017-01-02"), &iso("2017-01-01")).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::EndBeforeStart);
        assert_eq!(e.reason(), "end before start");
        assert_eq!(
            e.explanation().as_deref(),
            Some(
                "The end of an interval must be after its start, but you had \
                 start=2017-01-02T00:00:00.000Z and end=2017-01-01T00:00:00.000Z"
            )
        );
        // An empty interval is valid.
        assert!(Interval::from_date_times(&iso("2017-01-01"), &iso("2017-01-01")).is_ok());
    }
    "L229" => after {
        let i = Interval::after(&iso("2017-01-01"), dur().days(2)).unwrap();
        assert_eq!(i.to_iso(), "2017-01-01T00:00:00.000Z/2017-01-03T00:00:00.000Z");
        // R§7.8 row 5.
        assert_eq!(Interval::after(&iso("2017-01-01"), 1000i64).unwrap().length_millis(), 1000);
    }
    "L230" => before {
        let i = Interval::before(&iso("2017-01-01"), dur().days(2)).unwrap();
        assert_eq!(i.to_iso(), "2016-12-30T00:00:00.000Z/2017-01-01T00:00:00.000Z");
    }
    "L231" => from_iso_start_end {
        let i = Interval::from_iso_with("2007-03-01T13:00:00Z/2008-05-11T15:30:00Z", &uo()).unwrap();
        assert_eq!(i.to_iso(), "2007-03-01T13:00:00.000Z/2008-05-11T15:30:00.000Z");
        let parsed: Interval = "2007-03-01T13:00:00Z/2008-05-11T15:30:00Z".parse().unwrap();
        assert_eq!(parsed.length_millis(), i.length_millis());
        invalid(
            Interval::from_iso("garbage"),
            "unparsable",
            Some("the input \"garbage\" can't be parsed as ISO 8601"),
        );
    }
    "L232" => from_iso_start_duration {
        let i = Interval::from_iso_with("2007-03-01T13:00:00Z/P1Y2M10DT2H30M", &uo()).unwrap();
        assert_eq!(i.to_iso(), "2007-03-01T13:00:00.000Z/2008-05-11T15:30:00.000Z");
    }
    "L233" => from_iso_duration_end {
        let i = Interval::from_iso_with("P1Y2M10DT2H30M/2008-05-11T15:30:00Z", &uo()).unwrap();
        assert_eq!(i.to_iso(), "2007-03-01T13:00:00.000Z/2008-05-11T15:30:00.000Z");
    }
    "L234" => invalid_constructor_is_an_error_value {
        fn refuse() -> xtime::Result<Interval> {
            Err(xtime::Error::custom("because", None))
        }
        let e = refuse().unwrap_err();
        assert_eq!((e.kind(), e.reason().as_ref(), e.explanation()), (ErrorKind::Custom, "because", None));
    }
    "L235" => is_interval_is_the_type {
        fn is_interval(value: &dyn Any) -> bool {
            value.is::<Interval>()
        }
        assert!(is_interval(&base()));
        assert!(!is_interval(&iso("2017-01-01")));
    }
    "L236" => merge {
        // R§7.8 row 4.
        let list = [
            iv("2017-02-01", "2017-02-02"),
            iv("2017-01-05", "2017-01-15"),
            iv("2017-01-01", "2017-01-10"),
            iv("2017-01-10", "2017-01-12"),
        ];
        assert_eq!(
            isos(&Interval::merge(&list)),
            [
                "2017-01-01T00:00:00.000Z/2017-01-15T00:00:00.000Z",
                "2017-02-01T00:00:00.000Z/2017-02-02T00:00:00.000Z"
            ]
        );
        assert!(Interval::merge(&[]).is_empty());
    }
    "L237" => xor {
        let list = [iv("2017-01-01", "2017-01-10"), iv("2017-01-05", "2017-01-15")];
        assert_eq!(
            isos(&Interval::xor(&list)),
            [
                "2017-01-01T00:00:00.000Z/2017-01-05T00:00:00.000Z",
                "2017-01-10T00:00:00.000Z/2017-01-15T00:00:00.000Z"
            ]
        );
    }
    "L238" => start {
        assert_eq!(base().start().to_iso(), A);
    }
    "L239" => end {
        assert_eq!(base().end().to_iso(), "2017-01-10T00:00:00.000Z");
    }
    "L240" => last_date_time {
        assert_eq!(base().last_date_time().unwrap().to_iso(), "2017-01-09T23:59:59.999Z");
    }
    "L241" => is_valid_is_result {
        assert!(Interval::from_date_times(&iso("2017-01-01"), &iso("2017-01-02")).is_ok());
        assert!(Interval::from_date_times(&iso("2017-01-02"), &iso("2017-01-01")).is_err());
        assert!(Interval::from_iso("garbage").is_err());
    }
    "L242" => invalid_reason {
        assert_eq!(
            Interval::from_date_times(&iso("2017-01-02"), &iso("2017-01-01")).unwrap_err().reason(),
            "end before start"
        );
        assert_eq!(Interval::from_iso("garbage").unwrap_err().reason(), "unparsable");
    }
    "L243" => invalid_explanation {
        let e = Interval::from_date_times(&ud(2017, 1, 1), &ud(2016, 1, 1)).unwrap_err();
        // R§7.1 row 23: the text Luxon throws with `throwOnInvalid`.
        assert_eq!(
            format!("Invalid Interval: {e}"),
            "Invalid Interval: end before start: The end of an interval must be after its start, \
             but you had start=2017-01-01T00:00:00.000Z and end=2016-01-01T00:00:00.000Z"
        );
    }
    "L244" => length {
        // R§7.4 row 3.
        let i = iv("2017-02-13", "2017-03-13");
        assert_eq!(i.length(Unit::Day).unwrap(), 28.0);
        assert_eq!(i.length(Unit::Month).unwrap(), 1.0);
        assert_eq!(i.length(Unit::Millisecond).unwrap(), 2_419_200_000.0);
        assert_eq!(i.length_millis(), 2_419_200_000);
        assert_eq!(iv("2017-01-01T00:00", "2017-01-01T12:00").length(Unit::Day).unwrap(), 0.5);
    }
    "L245" => count {
        assert_eq!(iv("2017-01-01T23:00", "2017-01-02T01:00").count(Unit::Day).unwrap(), 2);
        assert_eq!(iv("2017-01-01", "2017-01-01").count(Unit::Day).unwrap(), 0);
        assert_eq!(iv("2017-01-01T10:00", "2017-01-01T12:00").count(Unit::Day).unwrap(), 1);
        assert_eq!(iv("2017-01-01", "2017-03-15").count(Unit::Month).unwrap(), 3);
        // R§7.8 row 8: Sunday to Sunday is 2 en-US weeks and 3 ISO weeks.
        let i = iv("2014-08-03", "2014-08-17");
        assert_eq!(i.count(Unit::Week).unwrap(), 3);
        let o = StartOfOptions { use_locale_weeks: true };
        assert_eq!(i.count_with(Unit::Week, o).unwrap(), 2);
    }
    "L246" => has_same {
        assert!(iv("2017-01-01T10:00", "2017-01-01T12:00").has_same(Unit::Day));
        // The end is exclusive: midnight still counts as the same day.
        assert!(iv("2017-01-01T10:00", "2017-01-02T00:00").has_same(Unit::Day));
        assert!(!iv("2017-01-01T10:00", "2017-01-02T00:01").has_same(Unit::Day));
    }
    "L247" => is_empty {
        assert!(iv("2017-01-01", "2017-01-01").is_empty());
        assert!(!iv("2017-01-01", "2017-01-02").is_empty());
    }
    "L248" => is_after {
        let i = iv("2017-01-05", "2017-01-10");
        assert!(i.is_after(&iso("2017-01-04")));
        assert!(!i.is_after(&iso("2017-01-05")));
    }
    "L249" => is_before {
        let i = iv("2017-01-05", "2017-01-10");
        assert!(i.is_before(&iso("2017-01-10")));
        assert!(!i.is_before(&iso("2017-01-09")));
    }
    "L250" => contains {
        let i = iv("2017-01-05", "2017-01-10");
        assert!(i.contains(&iso("2017-01-05")));
        assert!(i.contains(&iso("2017-01-09T23:59:59.999")));
        assert!(!i.contains(&iso("2017-01-10")));
        assert!(!i.contains(&iso("2017-01-04")));
    }
    "L251" => set {
        let i = iv("2017-01-05", "2017-01-10");
        let moved = i.set(Some(&iso("2017-01-01")), None).unwrap();
        assert_eq!(moved.to_iso_date(), "2017-01-01/2017-01-10");
        let ended = i.set(None, Some(&iso("2017-01-20"))).unwrap();
        assert_eq!(ended.to_iso_date(), "2017-01-05/2017-01-20");
        reason(i.set(None, Some(&iso("2017-01-01"))), "end before start");
    }
    "L252" => split_at {
        let parts = base().split_at(&[iso("2017-01-03"), iso("2017-01-07"), iso("2018-01-01")]);
        let dates: Vec<String> = parts.iter().map(Interval::to_iso_date).collect();
        assert_eq!(dates, ["2017-01-01/2017-01-03", "2017-01-03/2017-01-07", "2017-01-07/2017-01-10"]);
    }
    "L253" => split_by {
        let parts: Vec<String> = base().split_by(dur().days(4)).unwrap().map(|i| i.to_iso_date()).collect();
        assert_eq!(parts, ["2017-01-01/2017-01-05", "2017-01-05/2017-01-09", "2017-01-09/2017-01-10"]);
        // R§7.8 row 6.
        assert_eq!(base().split_by(dur().days(0)).unwrap().count(), 0);
    }
    "L254" => divide_equally {
        let parts: Vec<String> = base().divide_equally(3).unwrap().map(|i| i.to_iso_date()).collect();
        assert_eq!(parts, ["2017-01-01/2017-01-04", "2017-01-04/2017-01-07", "2017-01-07/2017-01-10"]);
        let halves: Vec<i64> = iv("2017-01-01T00:00", "2017-01-01T01:00")
            .divide_equally(2)
            .unwrap()
            .map(|i| i.length_millis())
            .collect();
        assert_eq!(halves, [1_800_000, 1_800_000]);
    }
    "L255" => overlaps {
        assert!(base().overlaps(&iv("2017-01-09", "2017-01-12")));
        assert!(!base().overlaps(&iv("2017-01-10", "2017-01-12")));
    }
    "L256" => abuts_start {
        let later = iv("2017-01-10", "2017-01-12");
        assert!(base().abuts_start(&later));
        assert!(!later.abuts_start(&base()));
    }
    "L257" => abuts_end {
        let later = iv("2017-01-10", "2017-01-12");
        assert!(later.abuts_end(&base()));
        assert!(!base().abuts_end(&later));
    }
    "L258" => engulfs {
        assert!(base().engulfs(&iv("2017-01-02", "2017-01-10")));
        assert!(!base().engulfs(&iv("2017-01-02", "2017-01-11")));
    }
    "L259" => equals {
        assert!(base().equals(&iv("2017-01-01", "2017-01-10")));
        assert!(!base().equals(&iv("2017-01-01", "2017-01-11")));
    }
    "L260" => intersection {
        let i = base().intersection(&iv("2017-01-05", "2017-01-12")).unwrap();
        assert_eq!(i.to_iso_date(), "2017-01-05/2017-01-10");
        // R§7.8 row 2: abutting intervals do not intersect.
        assert!(base().intersection(&iv("2017-01-10", "2017-01-12")).is_none());
    }
    "L261" => union {
        // R§7.8 row 3: the gap is filled.
        let u = base().union(&iv("2017-02-01", "2017-02-02"));
        assert_eq!(u.to_iso_date(), "2017-01-01/2017-02-02");
    }
    "L262" => difference {
        let rest = iv("2017-01-01", "2017-01-20")
            .difference(&[iv("2017-01-05", "2017-01-07"), iv("2017-01-10", "2017-01-12")]);
        let dates: Vec<String> = rest.iter().map(Interval::to_iso_date).collect();
        assert_eq!(dates, ["2017-01-01/2017-01-05", "2017-01-07/2017-01-10", "2017-01-12/2017-01-20"]);
    }
    "L263" => to_string {
        assert_eq!(base().to_string(), "[2017-01-01T00:00:00.000Z – 2017-01-10T00:00:00.000Z)");
    }
    "L264" => inspect {
        assert_eq!(
            format!("{:?}", base()),
            "Interval { start: 2017-01-01T00:00:00.000Z, end: 2017-01-10T00:00:00.000Z }"
        );
    }
    "L265" => to_locale_string {
        need_tz!();
        // What matches Luxon (ICU `formatRange`), with ICU's thin spaces
        // around the dash and its narrow no-break space before AM/PM.
        let same_day = ny_iv("2022-11-07T17:00", "2022-11-07T19:00");
        assert_eq!(
            same_day.to_locale_string(FormatOptions::TIME_SIMPLE),
            "5:00\u{2009}–\u{2009}7:00\u{202f}PM"
        );
        assert_eq!(same_day.to_locale_string(FormatOptions::DATE_SHORT), "11/7/2022");
        assert_eq!(
            same_day.to_locale_string(FormatOptions::TIME_24_SIMPLE),
            "17:00\u{2009}–\u{2009}19:00"
        );
        assert_eq!(
            same_day.to_locale_string(FormatOptions::DATETIME_MED),
            "Nov 7, 2022, 5:00\u{2009}–\u{2009}7:00\u{202f}PM"
        );
        assert_eq!(
            ny_iv("2022-11-07T09:00", "2022-11-07T19:00").to_locale_string(FormatOptions::TIME_SIMPLE),
            "9:00\u{202f}AM\u{2009}–\u{2009}7:00\u{202f}PM"
        );
        let two_days = ny_iv("2022-11-07T17:00", "2022-11-09T19:00");
        assert_eq!(
            two_days.to_locale_string(FormatOptions::DATE_SHORT),
            "11/7/2022\u{2009}–\u{2009}11/9/2022"
        );
        assert_eq!(
            two_days.to_locale_string(FormatOptions::DATETIME_MED),
            "Nov 7, 2022, 5:00\u{202f}PM\u{2009}–\u{2009}Nov 9, 2022, 7:00\u{202f}PM"
        );
        let two_years = ny_iv("2022-11-07T17:00", "2023-01-09T19:00");
        assert_eq!(
            two_years.to_locale_string(FormatOptions::DATE_MED),
            "Nov 7, 2022\u{2009}–\u{2009}Jan 9, 2023"
        );
        // Collapsed inside one month, as ICU prints it.
        assert_eq!(
            two_days.to_locale_string(FormatOptions::DATE_MED),
            "Nov 7\u{2009}–\u{2009}9, 2022"
        );
    }
    "L266" => to_iso {
        assert_eq!(base().to_iso(), "2017-01-01T00:00:00.000Z/2017-01-10T00:00:00.000Z");
        let o = IsoOptions::new().suppress_milliseconds(true);
        assert_eq!(base().to_iso_with(&o).unwrap(), "2017-01-01T00:00:00Z/2017-01-10T00:00:00Z");
    }
    "L267" => to_iso_date {
        assert_eq!(base().to_iso_date(), "2017-01-01/2017-01-10");
    }
    "L268" => to_iso_time {
        let i = iv("2017-01-01T09:00", "2017-01-01T17:30");
        assert_eq!(i.to_iso_time(), "09:00:00.000Z/17:30:00.000Z");
        let o = IsoOptions::new().suppress_seconds(true);
        assert_eq!(i.to_iso_time_with(&o).unwrap(), "09:00Z/17:30Z");
    }
    "L269" => to_format {
        assert_eq!(base().to_format("yyyy-MM-dd"), "2017-01-01 – 2017-01-10");
        assert_eq!(base().to_format_with("MM/dd", " to "), "01/01 to 01/10");
    }
    "L270" => to_duration {
        // R§7.4 row 4.
        let d = iv("2017-02-13", "2018-05-25").to_duration([Unit::Year, Unit::Month, Unit::Day]).unwrap();
        assert_eq!(d.to_object(), dur().years(1).months(3).days(12));
        let ms = base().to_duration(Unit::Millisecond).unwrap();
        assert_eq!(ms.to_object(), dur().milliseconds(777_600_000));
    }
    "L271" => map_endpoints {
        let i = base().map_endpoints(|d: &DateTime| d.plus(dur().days(1))).unwrap();
        assert_eq!(i.to_iso_date(), "2017-01-02/2017-01-11");
    }
}
