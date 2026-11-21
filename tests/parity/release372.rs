// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Cases that run under `LuxonReference::Release372`.
//!
//! One or more for every row of `docs/parity.md` whose "3.7.2" mark is `c`
//! ("both available"): the driver runs each inside a scope with the
//! published release as the reference, and the row keeps its full score in
//! the readings against the release only when such a case ran and passed.
//!
//! The expected values are the answers of the published Luxon 3.7.2 (tag
//! commit 4262a38; Node 22, ICU 78, tzdata 2026e) for the same call, with
//! the clock pinned to 2020-07-15T12:34:56.789Z and the default zone
//! America/New_York. The answers of master for the same calls are asserted
//! by the ordinary cases and by `tests/parity_published.rs`; thousands of
//! random calls are in `tests/release372.rs`.

use crate::support::*;
use xtime::{
    ConversionAccuracy, DateTime, DateTimeOptions, Duration, DurationFormatOptions, DurationObject,
    DurationOptions, IanaZone, Interval, IsoFormat, IsoOptions, LocaleOptions, LuxonReference,
    Settings, SignMode, StartOfOptions, TimeZone, Unit, UnitSet, WeekSettings, Zone,
};

fn d(o: DurationObject) -> Duration {
    Duration::from_object(o).unwrap()
}

fn longterm(o: DurationObject) -> Duration {
    let opts = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    Duration::from_object_with(o, &opts).unwrap()
}

fn basic() -> IsoOptions {
    IsoOptions::new().format(IsoFormat::Basic)
}

fn interval(text: &str, o: &DateTimeOptions) -> String {
    match Interval::from_iso_with(text, o) {
        Ok(i) => i.to_iso(),
        Err(e) => format!("INVALID({})", e.reason()),
    }
}

fn hms() -> UnitSet {
    Unit::Month | Unit::Hour | Unit::Minute
}

release_cases! {
    "L041" => set_zone_in_interval_text {
        need_tz!();
        assert_eq!(Settings::luxon_reference(), LuxonReference::Release372);
        // The end has no offset: the release reads it in the zone option
        // (here the default zone), not in the start's offset.
        let keep = DateTimeOptions::new().set_zone(true);
        assert_eq!(
            interval("2007-11-13T09:00+05:00/2007-11-13T12:00", &keep),
            "2007-11-13T09:00:00.000+05:00/2007-11-13T12:00:00.000-05:00"
        );
        // `DateTime.fromISO` with `setZone` is the same on both builds.
        let dt = DateTime::from_iso_with("2007-11-13T09:00+05:00", &keep).unwrap();
        assert_eq!(dt.to_iso(), "2007-11-13T09:00:00.000+05:00");
    }
    "L121" => reconfigure_ignores_week_settings {
        let weeks = WeekSettings::new(3, 1, &[1, 2]).unwrap();
        let dt = iso("2014-08-06")
            .reconfigure(&LocaleOptions::new().week_settings(weeks))
            .unwrap();
        let start = dt
            .start_of_with(Unit::Week, StartOfOptions { use_locale_weeks: true })
            .unwrap();
        assert_eq!(start.to_iso_date(), "2014-08-03");
        // The locale and the numbering system are still applied.
        let fr = dt.reconfigure(&LocaleOptions::new().locale("en-GB")).unwrap();
        assert_eq!(fr.locale(), "en-GB");
    }
    "L141" => to_iso_basic_offset {
        need_tz!();
        let dt = ny("2016-05-25T09:08:07");
        assert_eq!(dt.to_iso_with(&basic()).unwrap(), "20160525T090807.000-04:00");
        assert_eq!(dt.to_iso(), "2016-05-25T09:08:07.000-04:00");
    }
    "L142" => iso_format_option {
        need_tz!();
        let dt = ny("2016-05-25T09:08:07");
        assert_eq!(dt.to_iso_with(&basic()).unwrap(), "20160525T090807.000-04:00");
        let extended = IsoOptions::new().format(IsoFormat::Extended);
        assert_eq!(dt.to_iso_with(&extended).unwrap(), "2016-05-25T09:08:07.000-04:00");
        assert_eq!(dt.to_utc().to_iso_with(&basic()).unwrap(), "20160525T130807.000Z");
    }
    "L151" => to_iso_time_basic_offset {
        need_tz!();
        let dt = ny("2016-05-25T09:08:07");
        assert_eq!(dt.to_iso_time_with(&basic()).unwrap(), "090807.000-04:00");
    }
    "L170" => diff_float_digits {
        let x = iso("2017-03-01T05:07:09.123")
            .diff(&iso("2017-01-01T00:00"), hms())
            .unwrap();
        assert_eq!((x.months(), x.hours(), x.minutes()), (2.0, 5.0, 7.152049999999974));
        // The example of the "Luxon reference version" section.
        let x = DateTime::from_millis(3_661_001)
            .unwrap()
            .diff(&DateTime::from_millis(0).unwrap(), Unit::Hour | Unit::Minute)
            .unwrap();
        assert_eq!((x.hours(), x.minutes()), (1.0, 1.016683333333333));
    }
    "L174" => equals_two_spellings {
        need_tz!();
        let a = iso("2020-01-01T00:00").set_zone("america/new_york").unwrap();
        let b = iso("2020-01-01T00:00").set_zone("America/New_York").unwrap();
        assert!(!a.equals(&b));
        assert!(a == b, "the same instant all the same");
        assert!(a.equals(&a.clone()));
    }
    "L210" => as_unit_without_snapping {
        assert_eq!(
            longterm(dur().years(1)).as_unit(Unit::Millisecond),
            31_556_951_999.999_996
        );
        assert_eq!(longterm(dur().months(1)).as_unit(Unit::Week), 4.348125000000001);
        assert_eq!(d(dur().hours(60)).as_unit(Unit::Day), 2.5);
    }
    "L211" => shift_to_old_algorithm {
        let ymh = Unit::Year | Unit::Month | Unit::Hour;
        assert_eq!(
            d(dur().days(396)).shift_to(ymh).to_object(),
            dur().years(1).months(1).hours(144)
        );
        let ymd = Unit::Year | Unit::Month | Unit::Day;
        assert_eq!(
            Duration::from_millis(365 * 86_400_000).shift_to(ymd).to_object(),
            dur().years(1).months(0).days(5)
        );
        assert_eq!(
            d(dur().months(12).days(730)).shift_to(ymd).to_object(),
            dur().years(3).months(0).days(10)
        );
        assert_eq!(
            d(dur().weeks(5)).shift_to(Unit::Month | Unit::Day).to_object(),
            dur().months(1).days(5)
        );
        let s = d(dur().hours(1).seconds(-1)).shift_to(Unit::Hour | Unit::Minute);
        assert_eq!((s.hours(), s.minutes()), (0.0, 59.983333333333334));
        assert_eq!(
            d(dur().days(1.1)).shift_to(Unit::Day | Unit::Hour).hours(),
            2.4000000000000004
        );
        assert_eq!(
            d(dur().weeks(66)).shift_to(Unit::Year | Unit::Second).to_object(),
            dur().years(1).seconds(8_380_800)
        );
        // `shiftTo()` without units returns the duration.
        assert_eq!(
            d(dur().years(0).days(367)).shift_to(UnitSet::EMPTY).to_object(),
            dur().years(0).days(367)
        );
    }
    "L213" => normalize_old_algorithm {
        let n = d(dur().minutes(1).seconds(-0.5)).normalize();
        assert_eq!((n.minutes(), n.seconds()), (0.0, 59.5));
        // The examples of the release's documentation.
        assert_eq!(
            d(dur().years(2).days(5000)).normalize().to_object(),
            dur().years(15).days(255)
        );
        assert_eq!(
            d(dur().hours(12).minutes(-45)).normalize().to_object(),
            dur().hours(11).minutes(15)
        );
        assert_eq!(
            d(dur().years(2.5).days(0).hours(0)).normalize().to_object(),
            dur().years(2).days(182).hours(12)
        );
    }
    "L214" => rescale_normalizes_first {
        assert_eq!(
            d(dur().days(400)).rescale().to_object(),
            dur().years(1).months(2).weeks(1).days(1)
        );
        assert_eq!(
            Duration::from_millis(90_000).rescale().to_object(),
            dur().minutes(1).seconds(30)
        );
    }
    "L221" => to_format_values {
        assert_eq!(d(dur().hours(1.17)).to_format("h:mm:ss"), "1:10:12");
    }
    "L222" => negative_largest_only_on_zero {
        let o = DurationFormatOptions::new().sign_mode(SignMode::NegativeLargestOnly);
        assert_eq!(d(dur().seconds(-30)).to_format_with("m:ss", o), "0:30");
        assert_eq!(d(dur().hours(0).minutes(-30)).to_format_with("h:mm", o), "0:30");
        // A largest unit that is not zero keeps its sign on both builds.
        assert_eq!(d(dur().minutes(-90)).to_format_with("hh:mm", o), "-01:30");
    }
    "L231" => interval_halves_read_alone {
        assert_eq!(
            interval("2007-12-14T13:30/15:30", &uo()),
            "2007-12-14T13:30:00.000Z/2020-07-15T15:30:00.000Z"
        );
        assert_eq!(
            interval("2007-11-13T09:00+05:00/2007-11-13T12:00", &uo()),
            "2007-11-13T04:00:00.000Z/2007-11-13T12:00:00.000Z"
        );
        // Valid in the release (the end is 02:00 today); master says
        // "end before start".
        assert_eq!(
            interval("2017-01-31T00:00/02", &uo()),
            "2017-01-31T00:00:00.000Z/2020-07-15T02:00:00.000Z"
        );
        // Full forms and durations are the same on both builds.
        assert_eq!(
            interval("2007-03-01T13:00:00Z/P1Y2M10DT2H30M", &uo()),
            "2007-03-01T13:00:00.000Z/2008-05-11T15:30:00.000Z"
        );
    }
    "L246" => has_same_on_an_empty_interval {
        let at = |zone: &str| {
            DateTime::from_iso_with(
                "2023-01-01T10:15:00.000+00:00",
                &DateTimeOptions::new().zone(zone),
            )
            .unwrap()
        };
        let i = Interval::from_date_times(&at("UTC+2"), &at("UTC+1")).unwrap();
        assert!(i.has_same(Unit::Hour));
        // Not empty: the same rule on both builds.
        assert!(!iv("2017-01-01T00:00", "2017-01-02T00:00:00.001").has_same(Unit::Day));
    }
    "L266" => interval_to_iso_basic {
        need_tz!();
        let i = Interval::from_date_times(&ny("2017-03-11T09:05"), &iso("2017-03-12T13:30:15.120"))
            .unwrap();
        assert_eq!(
            i.to_iso_with(&basic()).unwrap(),
            "20170311T090500.000-05:00/20170312T133015.120Z"
        );
    }
    "L268" => interval_to_iso_time_basic {
        need_tz!();
        let i = Interval::from_date_times(&ny("2017-03-11T09:05"), &iso("2017-03-12T13:30:15.120"))
            .unwrap();
        assert_eq!(
            i.to_iso_time_with(&basic()).unwrap(),
            "090500.000-05:00/133015.120Z"
        );
    }
    "L270" => interval_to_duration_digits {
        let x = iv("2017-01-01T00:00", "2017-03-01T05:07:09.123")
            .to_duration(hms())
            .unwrap();
        assert_eq!(x.minutes(), 7.152049999999974);
    }
    "L282" => iana_name_as_typed {
        need_tz!();
        assert_eq!(IanaZone::create("america/new_york").unwrap().name(), "america/new_york");
        assert_eq!(IanaZone::create("America/New_York").unwrap().name(), "America/New_York");
        assert!(IanaZone::create("Fantasia/Castle").is_err());
    }
    "L287" => iana_equals_by_typed_name {
        need_tz!();
        let lower = IanaZone::create("america/new_york").unwrap();
        let canonical = IanaZone::create("America/New_York").unwrap();
        assert!(!lower.equals(&canonical));
        assert!(lower.equals(&IanaZone::create("america/new_york").unwrap()));
        assert_eq!(lower.offset(1_593_561_600_000), -240.0);
    }
    "L294" => zone_specifier_keeps_the_input {
        need_tz!();
        assert_eq!(TimeZone::parse("europe/paris").unwrap().name(), "europe/paris");
        assert!(
            !TimeZone::parse("EUROPE/PARIS")
                .unwrap()
                .equals(&TimeZone::parse("Europe/Paris").unwrap())
        );
        let dt = DateTime::from_iso_with("2020-01-01T00:00", &DateTimeOptions::new().zone("america/new_york"))
            .unwrap();
        assert_eq!(dt.zone_name(), "america/new_york");
        assert_eq!(
            dt.to_iso_with(&IsoOptions::new().extended_zone(true)).unwrap(),
            "2020-01-01T00:00:00.000-05:00[america/new_york]"
        );
        // Unchanged on both: the universal names.
        assert_eq!(TimeZone::parse("utc").unwrap().name(), "UTC");
    }
    "L372" => twelve_hour_values_are_not_checked {
        assert_eq!(ff("13:07 PM", "h:mm a").to_iso(), "2020-07-15T13:07:00.000Z");
        assert_eq!(ff("00 AM", "hh a").to_iso(), "2020-07-15T00:00:00.000Z");
        assert_eq!(ff("1:07 PM", "h:mm a").hour(), 13);
        assert_eq!(ff("12 AM", "h a").hour(), 0);
        // Only a space and U+00A0 are interchangeable inside a name.
        assert_eq!(ff("Anno Domini 2014", "GG yyyy").year(), 2014);
        assert_eq!(ff("Anno\u{a0}Domini 2014", "GG yyyy").year(), 2014);
        reason(DateTime::from_format_with("Anno\tDomini 2014", "GG yyyy", &uo()), "unparsable");
        reason(
            DateTime::from_format_with("Anno\u{202f}Domini 2014", "GG yyyy", &uo()),
            "unparsable",
        );
    }
    "L394" => to_format_shifts_with_the_old_algorithm {
        assert_eq!(d(dur().days(400)).to_format("y M d"), "1 1 10");
    }
    "L409" => abbreviated_ends_are_not_read {
        assert_eq!(
            interval("2008-02-15/03-14", &uo()),
            "2008-02-15T00:00:00.000Z/2020-07-14T17:00:00.000Z"
        );
        for text in [
            "2009-W01-1/W01-7",
            "2009-001/100",
            "2007-11-13T09:00+05:00/11-15T12:00",
            "2025-W20-1T09/W21-3T15:30",
            "2017-W01-1/0",
            "2017-01-01T10:00/T12",
        ] {
            assert_eq!(interval(text, &uo()), "INVALID(unparsable)", "{text}");
        }
    }
}
