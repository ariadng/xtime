// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! DST behaviour against custom zones that model real rules, and the same
//! expectations against the real IANA zones (skipped when neither the
//! embedded database nor system zone files are available).
//!
//! Luxon values quoted here are those of the project's reference, Luxon
//! `master` at commit f427515 (later than the 3.7.2 release, unreleased).

#[macro_use]
mod common;
mod datetime_support;

use datetime_support::*;
use std::sync::Arc;
use xtime::{
    DateObject, DateTime, DateTimeOptions, Disambiguation, ErrorKind, TimeZone, Unit, Zone,
};

#[test]
fn model_new_york() {
    let _guard = common::zoned_ctx_utc();
    new_york_rows(&us_eastern());
}

#[test]
fn real_new_york() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    new_york_rows(&TimeZone::iana("America/New_York").unwrap());
}

/// A 30-minute shift (Lord Howe Island).
fn lord_howe_rows(zone: &TimeZone) {
    let gap = make(zone, DateObject::ymd(2021, 10, 3).hour(2).minute(15));
    assert_eq!(iso(&gap), "2021-10-03T02:45:00.000+11:00");
    assert_eq!(gap.to_millis(), 1_633_189_500_000);
    assert!(gap.was_hole());
    let stepped = at(zone, 2021, 10, 3, 1, 45)
        .plus(dur().minutes(30))
        .unwrap();
    assert_eq!(iso(&stepped), "2021-10-03T02:45:00.000+11:00");
    assert!(!stepped.was_hole());
    let both = at(zone, 2021, 4, 4, 1, 45).get_possible_offsets();
    assert_eq!(
        both.iter().map(iso).collect::<Vec<_>>(),
        [
            "2021-04-04T01:45:00.000+11:00",
            "2021-04-04T01:45:00.000+10:30"
        ]
    );
    let kept = at(zone, 2021, 4, 3, 1, 45).plus(dur().days(1)).unwrap();
    assert_eq!(iso(&kept), "2021-04-04T01:45:00.000+11:00");
    assert_eq!(kept.to_millis(), 1_617_461_100_000);
    assert!(at(zone, 2021, 1, 3, 0, 0).is_in_dst());
    assert!(!at(zone, 2021, 7, 3, 0, 0).is_in_dst());
    // The day of the fall-back is 24.5 hours long.
    let day = at(zone, 2021, 4, 4, 12, 0);
    let length = day
        .end_of(Unit::Day)
        .unwrap()
        .diff_millis(&day.start_of(Unit::Day).unwrap());
    assert_eq!(length.milliseconds(), 24.5 * 3_600_000.0 - 1.0);
}

#[test]
fn model_lord_howe() {
    let _guard = common::zoned_ctx_utc();
    lord_howe_rows(&lord_howe_2021());
}

#[test]
fn real_lord_howe() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    lord_howe_rows(&TimeZone::iana("Australia/Lord_Howe").unwrap());
}

/// A skipped whole day (Samoa crossing the date line).
fn apia_rows(zone: &TimeZone) {
    let skipped = make(zone, DateObject::ymd(2011, 12, 30));
    assert_eq!(iso(&skipped), "2011-12-31T00:00:00.000+14:00");
    assert_eq!(skipped.to_millis(), 1_325_239_200_000);
    assert!(skipped.was_hole());
    let noon = at(zone, 2011, 12, 30, 12, 0);
    assert_eq!(iso(&noon), "2011-12-31T12:00:00.000+14:00");
    assert!(noon.was_hole());
    let before = at(zone, 2011, 12, 29, 12, 0);
    assert_eq!(iso(&before), "2011-12-29T12:00:00.000-10:00");
    let next = before.plus(dur().days(1)).unwrap();
    assert_eq!(iso(&next), "2011-12-31T12:00:00.000+14:00");
    assert!(next.was_hole());
    assert_eq!(
        iso_r(at(zone, 2011, 12, 29, 23, 30).plus(dur().hours(1))),
        "2011-12-31T00:30:00.000+14:00"
    );
    let after = at(zone, 2011, 12, 31, 12, 0);
    let start = after.start_of(Unit::Day).unwrap();
    assert_eq!(iso(&start), "2011-12-31T00:00:00.000+14:00");
    assert!(!start.was_hole());
    assert_eq!(
        iso_r(before.end_of(Unit::Day)),
        "2011-12-29T23:59:59.999-10:00"
    );
    let d = after.diff(&before, Unit::Day | Unit::Hour).unwrap();
    assert_eq!((d.days(), d.hours()), (2.0, 0.0));
    assert_eq!(after.diff_millis(&before).milliseconds(), 86_400_000.0);
    let e = DateTime::from_object_with(
        DateObject::ymd(2011, 12, 30).hour(12),
        &in_zone(zone).disambiguation(Disambiguation::Reject),
    )
    .unwrap_err();
    assert_eq!(e.kind(), ErrorKind::NonexistentTime);
}

#[test]
fn model_apia() {
    let _guard = common::zoned_ctx_utc();
    apia_rows(&apia_2011());
}

#[test]
fn real_apia() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    apia_rows(&TimeZone::iana("Pacific/Apia").unwrap());
}

/// A gap at midnight: the day starts at 01:00 (R§7.2 row 17).
fn sao_paulo_rows(zone: &TimeZone) {
    let day = make(zone, DateObject::ymd(2017, 10, 15));
    assert_eq!(iso(&day), "2017-10-15T01:00:00.000-02:00");
    assert_eq!(day.to_millis(), 1_508_036_400_000);
    assert!(day.was_hole());
    let start = at(zone, 2017, 10, 15, 5, 0).start_of(Unit::Day).unwrap();
    assert_eq!(iso(&start), "2017-10-15T01:00:00.000-02:00");
    assert!(start.was_hole());
    assert_eq!(
        iso_r(at(zone, 2017, 10, 14, 0, 0).plus(dur().days(1))),
        "2017-10-15T01:00:00.000-02:00"
    );
}

#[test]
fn model_sao_paulo() {
    let _guard = common::zoned_ctx_utc();
    sao_paulo_rows(&sao_paulo_2017());
}

#[test]
fn real_sao_paulo() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    sao_paulo_rows(&TimeZone::iana("America/Sao_Paulo").unwrap());
}

#[test]
fn real_zones_misc() {
    let _guard = common::zoned_ctx();
    zones_or_skip!();
    let ny = TimeZone::iana("America/New_York").unwrap();
    let paris = TimeZone::iana("Europe/Paris").unwrap();
    let berlin = TimeZone::iana("Europe/Berlin").unwrap();
    let sydney = TimeZone::iana("Australia/Sydney").unwrap();
    let tokyo = TimeZone::iana("Asia/Tokyo").unwrap();
    let kolkata = TimeZone::iana("Asia/Kolkata").unwrap();

    // The default zone of the fixed context is New York.
    let local = DateTime::local(2017, 3, 12, 2, 30, 0, 0).unwrap();
    assert_eq!(iso(&local), "2017-03-12T03:30:00.000-04:00");
    assert_eq!(local.zone_name(), "America/New_York");
    assert_eq!(iso(&DateTime::now()), "2020-07-15T08:34:56.789-04:00");
    assert_eq!(
        iso(&DateTime::from_object(obj().hour(10)).unwrap()),
        "2020-07-15T10:00:00.000-04:00"
    );

    // R§7.2 row 13.
    let both = at(&berlin, 2023, 10, 29, 2, 30).get_possible_offsets();
    assert_eq!(
        both.iter().map(iso).collect::<Vec<_>>(),
        [
            "2023-10-29T02:30:00.000+02:00",
            "2023-10-29T02:30:00.000+01:00"
        ]
    );
    assert_eq!(
        both.iter().map(DateTime::to_millis).collect::<Vec<_>>(),
        [1_698_539_400_000, 1_698_543_000_000]
    );
    // Row 18.
    assert!(at(&sydney, 2017, 1, 1, 0, 0).is_in_dst());
    assert!(!at(&sydney, 2017, 7, 1, 0, 0).is_in_dst());
    assert!(!at(&tokyo, 2017, 7, 1, 0, 0).is_in_dst());
    let india = at(&kolkata, 2017, 5, 15, 9, 0);
    assert_eq!(iso(&india), "2017-05-15T09:00:00.000+05:30");
    assert!(!india.is_in_dst() && !india.is_offset_fixed());

    // Paris.
    let gap = at(&paris, 2017, 3, 26, 2, 30);
    assert_eq!(iso(&gap), "2017-03-26T03:30:00.000+02:00");
    assert!(gap.was_hole());
    assert_eq!(gap.to_millis(), 1_490_491_800_000);
    assert_eq!(
        iso_r(at(&paris, 2017, 3, 25, 2, 30).plus(dur().days(1))),
        "2017-03-26T03:30:00.000+02:00"
    );
    let last = make(
        &paris,
        DateObject::ymd(2017, 3, 26).hms(1, 59, 59).millisecond(999),
    );
    assert_eq!(iso_r(last.plus(1i64)), "2017-03-26T03:00:00.000+02:00");
    let long_day = at(&paris, 2017, 10, 29, 12, 0);
    let start = long_day.start_of(Unit::Day).unwrap();
    let end = long_day.end_of(Unit::Day).unwrap();
    assert_eq!(iso(&start), "2017-10-29T00:00:00.000+02:00");
    assert_eq!(iso(&end), "2017-10-29T23:59:59.999+01:00");
    assert_eq!(
        end.diff(&start, Unit::Hour).unwrap().hours(),
        24.99999972222222
    );

    // R§3.13: zone changes.
    let morning = make(&ny, DateObject::ymd(2017, 5, 15).hms(9, 10, 23));
    assert_eq!(
        iso_r(morning.set_zone_keep_local("Europe/Paris")),
        "2017-05-15T09:10:23.000+02:00"
    );
    let in_paris = morning.set_zone("Europe/Paris").unwrap();
    assert_eq!(iso(&in_paris), "2017-05-15T15:10:23.000+02:00");
    assert_eq!(iso(&in_paris.to_local()), "2017-05-15T09:10:23.000-04:00");
    assert_eq!(in_paris.zone_name(), "Europe/Paris");
    // R§3.9: has_same compares local calendar fields.
    let ny_night = at(&ny, 2017, 5, 15, 23, 0);
    assert!(ny_night.has_same(&at(&tokyo, 2017, 5, 15, 23, 0), Unit::Day));
    assert!(!ny_night.has_same(&at(&tokyo, 2017, 5, 16, 1, 0), Unit::Day));
    // R§3.8: diff across zones.
    let madrid = at(&TimeZone::iana("Europe/Madrid").unwrap(), 2022, 5, 10, 0, 0);
    let utc = DateTime::utc(2022, 5, 5, 23, 0, 0, 0).unwrap();
    let d = madrid
        .diff(&utc, Unit::Day | Unit::Hour | Unit::Minute)
        .unwrap();
    assert_eq!((d.days(), d.hours(), d.minutes()), (3.0, 23.0, 0.0));
    assert_eq!(
        madrid.diff(&utc, Unit::Day).unwrap().days(),
        3.9583333333333335
    );

    // Limits and local mean time (R§3.3, R§3.12).
    let max = DateTime::from_millis_with(MAX_TS, &in_zone(&ny)).unwrap();
    assert_eq!(iso(&max), "+275760-09-12T20:00:00.000-04:00");
    let lmt = make(&ny, obj().year(1800));
    assert_eq!(iso(&lmt), "1800-01-01T00:00:00.000-04:56");
    assert_eq!(lmt.offset_seconds(), -17_762);
    assert_eq!(lmt.offset(), -296);
    assert_eq!(lmt.to_millis(), -5_364_644_638_000);

    // R§7.1 rows 5 and 6.
    common::assert_invalid(
        DateTime::local_with(
            DateObject::ymd(2017, 1, 1),
            &DateTimeOptions::new().zone("bogus"),
        ),
        "unsupported zone",
        Some("the zone \"bogus\" is not supported"),
    );
    assert_eq!(
        DateTime::now()
            .set_zone("America/Blorp")
            .unwrap_err()
            .reason(),
        "unsupported zone"
    );
}

#[test]
fn nonsense_zones_never_panic() {
    let _guard = common::zoned_ctx_utc();
    let base = DateTime::utc(2017, 5, 15, 9, 10, 23, 0).unwrap();
    for seed in [0, 1, 7, 3600, 360_000, i32::MAX, i32::MIN, -1] {
        let zone = TimeZone::custom(Arc::new(Garbage(seed)));
        let opts = in_zone(&zone);
        // Every entry point returns a value or an error.
        let _ = DateTime::from_millis_with(0, &opts);
        let _ = DateTime::from_millis_with(MAX_TS, &opts);
        let _ = DateTime::from_object_with(DateObject::ymd(2017, 3, 12).hour(2), &opts);
        let _ = DateTime::from_object_with(obj(), &opts);
        let _ = DateTime::local_with(DateObject::ymd(2017, 3, 12), &opts);
        let _ = base.set_zone(&zone);
        let _ = base.set_zone_keep_local(&zone);
        let moved = base.to_zone(&zone);
        let _ = moved.plus(dur().days(1).hours(1));
        let _ = moved.set(obj().hour(3));
        let _ = moved.start_of(Unit::Day);
        let _ = moved.end_of(Unit::Month);
        let _ = moved.is_in_dst();
        let _ = moved.get_possible_offsets();
        let _ = moved.diff(&base, Unit::Month | Unit::Hour);
        let _ = moved.has_same(&base, Unit::Day);
        let _ = base.has_same(&moved, Unit::Day);
        for policy in [
            Disambiguation::Earlier,
            Disambiguation::Later,
            Disambiguation::Reject,
            Disambiguation::LuxonCompat,
        ] {
            let _ = DateTime::from_object_with(
                DateObject::ymd(2017, 3, 12),
                &in_zone(&zone).disambiguation(policy),
            );
        }
    }
    // An offset beyond ±100 hours is an error, not a value.
    let zone = TimeZone::custom(Arc::new(TableZone {
        name: "Test/TooFar",
        initial: 400_000,
        transitions: vec![],
    }));
    let e = DateTime::from_millis_with(0, &in_zone(&zone)).unwrap_err();
    assert_eq!(e.kind(), ErrorKind::InvalidZoneOffset);
    assert_eq!(zone.offset_seconds(0), 400_000);
    assert_eq!(
        base.to_zone(&zone).zone_name(),
        "UTC",
        "unusable zone is ignored"
    );
    assert_eq!(
        base.set_zone(&zone).unwrap_err().kind(),
        ErrorKind::InvalidZoneOffset
    );
    // Just inside the limit works.
    let edge = TimeZone::custom(Arc::new(TableZone {
        name: "Test/Edge",
        initial: 359_999,
        transitions: vec![],
    }));
    let far = DateTime::from_millis_with(MAX_TS, &in_zone(&edge)).unwrap();
    assert_eq!((far.year(), far.month(), far.day()), (275_760, 9, 17));
    assert_eq!(far.plus(1i64).unwrap_err().kind(), ErrorKind::InvalidInput);
    assert_eq!(iso_r(far.start_of(Unit::Day)).len(), 32);
}
