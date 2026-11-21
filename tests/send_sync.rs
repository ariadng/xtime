// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Compile-time checks of the thread-safety promises (proposal section
//! 9.8): the value types are `Clone + Send + Sync`, and so is everything a
//! caller may want to share between threads. If a type loses one of these
//! traits this file stops compiling.

use std::sync::Arc;
use xtime::*;

fn value<T: Clone + Send + Sync + 'static>() {}
fn shared<T: Send + Sync + 'static>() {}
fn copyable<T: Copy + Send + Sync + 'static>() {}

#[test]
fn value_types_are_clone_send_sync() {
    value::<DateTime>();
    value::<Duration>();
    value::<Interval>();
    value::<SplitBy>();
    value::<TimeZone>();
    value::<IanaZone>();
    value::<Locale>();
    value::<LocaleData>();
    value::<ConversionMatrix>();
    value::<TokenParser>();
    value::<Error>();
    value::<TzDataError>();
    value::<FormatToken>();
    value::<FormatPart>();
    value::<MatchValue>();
    value::<SettingsOverride>();
    value::<TzSource>();
    value::<ZoneKind>();
    value::<ResolvedLocaleOptions>();

    // Option structs.
    value::<DateTimeOptions>();
    value::<LocaleOptions>();
    value::<DurationOptions>();
    value::<DiffOptions>();
    value::<FormatOverrides>();
    value::<RelativeOptions>();
    value::<HumanOptions>();

    // Locale data pieces.
    value::<NameForms<12>>();
    value::<NameForms<7>>();
    value::<Widths<12>>();
    value::<Widths<7>>();
    value::<PresetPatterns>();
    value::<PluralForms>();
    value::<RelativeData>();
    value::<UnitData>();
    value::<ListPattern>();
    value::<CalendarData>();
    value::<CalendarTables>();
    value::<ParserUnit<'static>>();
}

#[test]
fn small_types_are_copy() {
    copyable::<Unit>();
    copyable::<UnitSet>();
    copyable::<DateField>();
    copyable::<DateObject>();
    copyable::<DurationObject>();
    copyable::<FixedOffsetZone>();
    copyable::<SystemZone>();
    copyable::<LocalResolution>();
    copyable::<TzDataSource>();
    copyable::<SystemZoneDetection>();
    copyable::<WeekSettings>();
    copyable::<NumberingSystem>();
    copyable::<Calendar>();
    copyable::<PluralCategory>();
    copyable::<PluralRule>();
    copyable::<ErrorKind>();
    copyable::<Features>();
    copyable::<ConversionAccuracy>();
    copyable::<DurationFormatOptions>();
    copyable::<SignMode>();
    copyable::<ListStyle>();
    copyable::<ListType>();
    copyable::<SignDisplay>();
    copyable::<ParserUnit<'static>>();
    copyable::<UnitDisplay>();
    copyable::<IsoOptions>();
    copyable::<IsoFormat>();
    copyable::<SqlOptions>();
    copyable::<StartOfOptions>();
    copyable::<FormatOptions>();
    copyable::<Disambiguation>();
    copyable::<LuxonReference>();
    copyable::<LeapSecondPolicy>();
    copyable::<HourCycle>();
    copyable::<MonthWidth>();
    copyable::<NumWidth>();
    copyable::<TextWidth>();
    copyable::<ZoneNameWidth>();
    copyable::<PartKind>();
    copyable::<RelativeStyle>();
    copyable::<Rounding>();
    copyable::<OffsetNameFormat>();
    copyable::<OffsetStyle>();
}

#[test]
fn everything_else_can_cross_threads() {
    shared::<Explain>();
    shared::<Settings>();
    shared::<Info>();
    shared::<Arc<dyn Zone>>();
    shared::<Box<dyn Zone>>();
    shared::<xtime::Result<DateTime>>();
}

/// The scope guard belongs to the thread that made it: it is deliberately
/// neither `Send` nor `Sync`. Checked with the usual trick: if
/// `SettingsGuard` implemented the trait, the call would be ambiguous.
#[test]
fn the_settings_guard_stays_on_its_thread() {
    trait AmbiguousIfSend<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSend<()> for T {}
    impl<T: ?Sized + Send> AmbiguousIfSend<u8> for T {}
    <SettingsGuard as AmbiguousIfSend<_>>::check();

    trait AmbiguousIfSync<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfSync<()> for T {}
    impl<T: ?Sized + Sync> AmbiguousIfSync<u8> for T {}
    <SettingsGuard as AmbiguousIfSync<_>>::check();
}

/// Values really are usable from several threads at once.
#[test]
fn values_are_shared_between_threads() {
    let dt = Arc::new(DateTime::from_millis(1_594_816_496_789).unwrap().to_utc());
    let d = Arc::new(Duration::from_hours(36));
    let zone = Arc::new(TimeZone::fixed(330).unwrap());
    let workers: Vec<_> = (0..8)
        .map(|n| {
            let (dt, d, zone) = (dt.clone(), d.clone(), zone.clone());
            std::thread::spawn(move || {
                let moved = dt.plus(&*d).unwrap().to_zone(&zone);
                (n, moved.to_iso(), d.to_iso())
            })
        })
        .collect();
    for worker in workers {
        let (_, iso, duration) = worker.join().unwrap();
        assert_eq!(iso, "2020-07-17T06:04:56.789+05:30");
        assert_eq!(duration, "PT36H");
    }
}
