// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Where the Luxon build xtime follows differs from the published release.
//!
//! xtime follows moment/luxon **master at commit f427515** (later than the
//! published 3.7.2 release, tag commit 4262a38, and unreleased; both report
//! `VERSION = "3.7.2"`). `docs/research/luxon-research-audit.md` section 1
//! lists the nineteen behavioural differences D1–D19 between the two
//! builds. This file is the evidence for the "3.7.2" column of
//! `docs/parity.md` and for the fourth score of `tests/parity.rs`:
//!
//! - class `c` (class `b` before the setting existed): for input both
//!   builds accept, xtime returns master's
//!   answer by default and the published release returns another valid
//!   answer. Each assertion below is master's value under the default
//!   reference; the comment gives the release's, which xtime returns
//!   under `LuxonReference::Release372` (asserted in
//!   `tests/parity/release372.rs` and `tests/release372.rs`).
//! - class `a`: xtime returns the release's answer wherever the release
//!   has one, and only adds behaviour where the release throws, returns
//!   an invalid object, prints text that cannot be read back (D12), or
//!   has no such API.
//!
//! The values of both builds were produced with Node 22 (ICU 78.3,
//! tzdata 2026e), now = 2020-07-15T12:34:56.789Z, default zone
//! America/New_York (the audit's harness).

#[macro_use]
mod common;

use xtime::{
    ConversionAccuracy, DateTime, DateTimeOptions, Duration, DurationFormatOptions, DurationObject,
    DurationOptions, FixedOffsetZone, IanaZone, Interval, IsoFormat, IsoOptions, LocaleOptions,
    SignMode, StartOfOptions, Unit, WeekSettings, Zone,
};

fn utc() -> DateTimeOptions {
    DateTimeOptions::new().zone("utc")
}

fn u(text: &str) -> DateTime {
    DateTime::from_iso_with(text, &utc()).unwrap()
}

fn dur(o: DurationObject) -> Duration {
    Duration::from_object(o).unwrap()
}

// ------------------------------------------------------------- class c

/// D2 (L141, L142, L151, L266, L268): basic-format ISO offsets have no
/// colon on master; the release prints `-04:00`.
#[test]
fn d2_basic_format_offsets() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    let ny = DateTime::from_iso_with(
        "2016-05-25T09:08:07",
        &DateTimeOptions::new().zone("America/New_York"),
    )
    .unwrap();
    let basic = IsoOptions::new().format(IsoFormat::Basic);
    // 3.7.2: "20160525T090807.000-04:00".
    assert_eq!(ny.to_iso_with(&basic).unwrap(), "20160525T090807.000-0400");
    // 3.7.2: "090807.000-04:00".
    assert_eq!(ny.to_iso_time_with(&basic).unwrap(), "090807.000-0400");
    let later = ny.plus(Duration::from_hours(1)).unwrap();
    let i = Interval::from_date_times(&ny, &later).unwrap();
    // 3.7.2: both ends with "-04:00".
    assert_eq!(
        i.to_iso_with(&basic).unwrap(),
        "20160525T090807.000-0400/20160525T100807.000-0400"
    );
    assert_eq!(
        i.to_iso_time_with(&basic).unwrap(),
        "090807.000-0400/100807.000-0400"
    );
    // Unaffected on both: the extended format and `Z`.
    assert_eq!(ny.to_iso(), "2016-05-25T09:08:07.000-04:00");
    assert_eq!(
        ny.to_utc().to_iso_with(&basic).unwrap(),
        "20160525T130807.000Z"
    );
}

/// D3 (L121): `reconfigure` takes week settings on master; the release
/// ignores them silently (and answers 2014-08-03 below).
#[test]
fn d3_reconfigure_week_settings() {
    let _guard = common::zoned_ctx();
    let weeks = WeekSettings::new(3, 1, &[1, 2]).unwrap();
    let dt = u("2014-08-06")
        .reconfigure(&LocaleOptions::new().week_settings(weeks))
        .unwrap();
    let start = dt
        .start_of_with(
            Unit::Week,
            StartOfOptions {
                use_locale_weeks: true,
            },
        )
        .unwrap();
    assert_eq!(start.to_iso_date(), "2014-08-06");
}

/// D5 (L231, L409): the end of an ISO interval is read relative to the
/// start on master; the release reads it on its own, with "now" for the
/// missing parts.
#[test]
fn d5_interval_end_inherits_from_the_start() {
    let _guard = common::zoned_ctx();
    let i = |text: &str| Interval::from_iso_with(text, &utc()).map(|i| i.to_iso());
    // 3.7.2: 2008-02-15T00:00:00.000Z/2020-07-14T17:00:00.000Z.
    assert_eq!(
        i("2008-02-15/03-14").unwrap(),
        "2008-02-15T00:00:00.000Z/2008-03-14T00:00:00.000Z"
    );
    // 3.7.2: …/2020-07-15T15:30:00.000Z.
    assert_eq!(
        i("2007-12-14T13:30/15:30").unwrap(),
        "2007-12-14T13:30:00.000Z/2007-12-14T15:30:00.000Z"
    );
    // 3.7.2: the end is read in the zone option: …/2007-11-13T12:00:00.000Z.
    assert_eq!(
        i("2007-11-13T09:00+05:00/2007-11-13T12:00").unwrap(),
        "2007-11-13T04:00:00.000Z/2007-11-13T07:00:00.000Z"
    );
    // 3.7.2: valid (the end is 02:00 today).
    let e = Interval::from_iso_with("2017-01-31T00:00/02", &utc()).unwrap_err();
    assert_eq!(e.reason(), "end before start");
    // Class a within the same rows: the release cannot parse these at all.
    assert!(i("2009-W01-1/W01-7").is_ok());
    assert!(i("2009-001/100").is_ok());
    assert!(i("2017-01-01T10:00/T12").is_ok());
}

/// D6 (L246): `hasSame` on an empty interval compares the endpoints on
/// master; the release always answers `true`.
#[test]
fn d6_has_same_on_an_empty_interval() {
    let _guard = common::zoned_ctx();
    let at = |zone: &str| {
        DateTime::from_iso_with(
            "2023-01-01T10:15:00.000+00:00",
            &DateTimeOptions::new().zone(zone),
        )
        .unwrap()
    };
    let i = Interval::from_date_times(&at("UTC+2"), &at("UTC+1")).unwrap();
    assert!(!i.has_same(Unit::Hour)); // 3.7.2: true
}

/// D7, D8, D11 (L210, L211, L221, L394, L170, L270): `shiftTo` and what is
/// built on it.
#[test]
fn d7_d8_d11_shift_to_and_its_consumers() {
    let _guard = common::zoned_ctx();
    let o = DurationObject::new;
    let ymh = Unit::Year | Unit::Month | Unit::Hour;
    // 3.7.2: {years: 1, months: 1, hours: 144}.
    assert_eq!(
        dur(o().days(396)).shift_to(ymh).to_object(),
        o().years(1).months(1).hours(24)
    );
    let ymd = Unit::Year | Unit::Month | Unit::Day;
    // 3.7.2: {years: 1, months: 0, days: 5}.
    assert_eq!(
        Duration::from_millis(365 * 86_400_000)
            .shift_to(ymd)
            .to_object(),
        o().years(1).months(0).days(0)
    );
    // 3.7.2: {years: 3, months: 0, days: 10}.
    assert_eq!(
        dur(o().months(12).days(730)).shift_to(ymd).to_object(),
        o().years(3).months(0).days(0)
    );
    // 3.7.2: {months: 1, days: 5}.
    assert_eq!(
        dur(o().weeks(5))
            .shift_to(Unit::Month | Unit::Day)
            .to_object(),
        o().months(1).days(7)
    );
    // 3.7.2: {hours: 0, minutes: 59.983333333333334}.
    let s = dur(o().hours(1).seconds(-1)).shift_to(Unit::Hour | Unit::Minute);
    assert_eq!((s.hours(), s.minutes()), (1.0, -0.016666666666666666));
    // 3.7.2: 2.4000000000000004.
    assert_eq!(
        dur(o().days(1.1)).shift_to(Unit::Day | Unit::Hour).hours(),
        2.400000000000002
    );
    // toFormat (L221, L394). 3.7.2: "1:10:12" and "1 1 10".
    assert_eq!(dur(o().hours(1.17)).to_format("h:mm:ss"), "1:10:11");
    assert_eq!(dur(o().days(400)).to_format("y M d"), "1 1 5");
    // diff (L170). 3.7.2: minutes 7.152049999999974.
    let d = u("2017-03-01T05:07:09.123")
        .diff(
            &u("2017-01-01T00:00"),
            Unit::Month | Unit::Hour | Unit::Minute,
        )
        .unwrap();
    assert_eq!((d.months(), d.hours(), d.minutes()), (2.0, 5.0, 7.15205));
    // Interval::to_duration (L270) is the same diff.
    let i =
        Interval::from_date_times(&u("2017-01-01T00:00"), &u("2017-03-01T05:07:09.123")).unwrap();
    let d = i
        .to_duration(Unit::Month | Unit::Hour | Unit::Minute)
        .unwrap();
    assert_eq!(d.minutes(), 7.15205);
    // D8: shiftTo() without units. 3.7.2: unchanged ({years: 0, days: 367}).
    assert_eq!(
        dur(o().years(0).days(367))
            .shift_to(xtime::UnitSet::EMPTY)
            .to_object(),
        o().years(1).days(2)
    );
    // D11 (L210): near-integers are snapped. 3.7.2: 31556951999.999996.
    let long = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    let year = Duration::from_object_with(o().years(1), &long).unwrap();
    assert_eq!(year.as_unit(Unit::Millisecond), 31_556_952_000.0);
    // 3.7.2: 4.348125000000001.
    let month = Duration::from_object_with(o().months(1), &long).unwrap();
    assert_eq!(month.as_unit(Unit::Week), 4.3481250000000005);
}

/// D9 (L213) and D10 (L214): `normalize` and `rescale`.
#[test]
fn d9_d10_normalize_and_rescale() {
    let _guard = common::zoned_ctx();
    let o = DurationObject::new;
    // 3.7.2: {minutes: 0, seconds: 59.5}.
    let n = dur(o().minutes(1).seconds(-0.5)).normalize();
    assert_eq!((n.minutes(), n.seconds()), (1.0, -0.5));
    // 3.7.2: {years: 1, months: 2, weeks: 1, days: 1}.
    assert_eq!(
        dur(o().days(400)).rescale().to_object(),
        o().years(1).months(1).days(5)
    );
}

/// D12 (L217, L219): numbers in ISO durations are never in exponent form
/// on master; the release prints `String(v)`.
#[test]
fn d12_iso_duration_numbers() {
    let _guard = common::zoned_ctx();
    let o = DurationObject::new;
    // 3.7.2: "P1e-7Y".
    assert_eq!(dur(o().years(1e-7)).to_iso(), "P0.0000001Y");
    assert_eq!(dur(o().years(1e-7)).to_string(), "P0.0000001Y");
    // 3.7.2: "PT2.7777777777777776e-7H".
    assert_eq!(
        dur(o().milliseconds(1)).shift_to(Unit::Hour).to_iso(),
        "PT0.00000027777777777778H"
    );
    // 3.7.2: "P1e-21Y".
    assert_eq!(dur(o().years(1e-21)).to_iso(), "P0Y");
}

/// D13 (L222): `negativeLargestOnly` keeps the sign on a largest unit that
/// is zero; the release prints `0:30`.
#[test]
fn d13_negative_largest_only_on_zero() {
    let _guard = common::zoned_ctx();
    let o = DurationFormatOptions::new().sign_mode(SignMode::NegativeLargestOnly);
    assert_eq!(
        dur(DurationObject::new().seconds(-30)).to_format_with("m:ss", o),
        "-0:30"
    );
}

/// D15 (L372): `h` with `a` is checked against 1–12 on master; the release
/// accepts `13 PM` (as 13:00) and `00 AM`.
#[test]
fn d15_twelve_hour_validation() {
    let _guard = common::zoned_ctx();
    let e = DateTime::from_format_with("13:07 PM", "h:mm a", &utc()).unwrap_err();
    assert_eq!(
        e.reason(),
        "the 12-hour value \"13\" is not in the [1, 12] range"
    );
    assert!(DateTime::from_format_with("00 AM", "hh a", &utc()).is_err());
    // Unaffected on both.
    let ok = DateTime::from_format_with("1:07 PM", "h:mm a", &utc()).unwrap();
    assert_eq!(ok.hour(), 13);
}

/// D18 (L174, L282, L287, L294): an IANA name in another case is stored in
/// its canonical spelling on master; the release keeps the input, so two
/// spellings of one zone are different zones there.
#[test]
fn d18_iana_names_are_canonical() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    let lower = IanaZone::create("america/new_york").unwrap();
    // 3.7.2: "america/new_york".
    assert_eq!(lower.name(), "America/New_York");
    let canonical = IanaZone::create("America/New_York").unwrap();
    // 3.7.2: false.
    assert!(lower.equals(&canonical));
    let a = u("2020-01-01T00:00").set_zone("america/new_york").unwrap();
    let b = u("2020-01-01T00:00").set_zone("America/New_York").unwrap();
    // 3.7.2: false.
    assert!(a.equals(&b));
    assert_eq!(a.zone_name(), "America/New_York");
}

// ------------------------------------------------------------- class a

/// D1 (L081, L410): `wasHole` exists on master only; the value of the
/// DateTime is the same on both.
#[test]
fn d1_was_hole_is_an_addition() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    let gap = DateTime::local(2017, 3, 12, 2, 30, 0, 0).unwrap();
    assert_eq!(gap.to_iso(), "2017-03-12T03:30:00.000-04:00"); // both builds
    assert!(gap.was_hole()); // 3.7.2: no such getter
}

/// D4 (L031): the release prints `[object Object]` in the explanation.
#[test]
fn d4_http_explanation() {
    let _guard = common::zoned_ctx();
    let e = DateTime::from_http("garbage").unwrap_err();
    assert_eq!(
        e.explanation().as_deref(),
        Some("the input \"garbage\" can't be parsed as HTTP")
    );
}

/// D14 (L223): quarters in `toHuman` throw a `RangeError` on the release.
#[test]
fn d14_to_human_with_quarters() {
    let _guard = common::zoned_ctx();
    assert_eq!(
        dur(DurationObject::new().quarters(1)).to_human(),
        "3 months"
    );
    // Without quarters the two builds agree.
    assert_eq!(dur(DurationObject::new().months(3)).to_human(), "3 months");
}

/// D16 (L374, L375, L379): any white space inside a localized name matches
/// on master; the release takes only a space or U+00A0 and calls the rest
/// unparsable.
#[test]
fn d16_white_space_inside_names() {
    let _guard = common::zoned_ctx();
    for text in [
        "Anno Domini 2014",
        "Anno\tDomini 2014",
        "Anno\u{a0}Domini 2014",
    ] {
        let dt = DateTime::from_format_with(text, "GG yyyy", &utc());
        assert_eq!(dt.map(|d| d.year()).ok(), Some(2014), "{text:?}");
    }
}

/// D17 (L030, L402): the obsolete zone `UT` is invalid on the release.
#[test]
fn d17_rfc2822_ut() {
    let _guard = common::zoned_ctx();
    let dt = DateTime::from_rfc2822_with("Tue, 01 Nov 2016 13:23:12 UT", &utc()).unwrap();
    assert_eq!(dt.to_iso(), "2016-11-01T13:23:12.000Z");
    // `GMT` works on both.
    let dt = DateTime::from_rfc2822_with("Tue, 01 Nov 2016 13:23:12 GMT", &utc()).unwrap();
    assert_eq!(dt.to_iso(), "2016-11-01T13:23:12.000Z");
}

/// D18 (L285): `IANAZone.normalizeZone` does not exist on the release.
#[test]
fn d18_normalize_zone_is_an_addition() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    assert_eq!(
        IanaZone::normalize_zone("america/new_york").as_deref(),
        Some("America/New_York")
    );
}

/// D19 (L115, L289, L291, L294): a fixed offset that is not a whole number
/// of minutes is valid on the release and invalid on master. xtime's
/// offsets are integers by type, so the question does not arise; whole
/// minutes behave the same on both builds.
#[test]
fn d19_fixed_offsets_are_whole_minutes() {
    let _guard = common::zoned_ctx();
    let zone = FixedOffsetZone::instance(330).unwrap();
    assert_eq!(zone.name(), "UTC+5:30");
    let dt = DateTime::utc(2020, 1, 1, 12, 0, 0, 0)
        .unwrap()
        .to_utc_offset(330)
        .unwrap();
    assert_eq!(dt.to_iso(), "2020-01-01T17:30:00.000+05:30");
}
