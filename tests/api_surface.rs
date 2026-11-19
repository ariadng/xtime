//! One use of every public item of the crate (proposal section 9.8), so
//! that a removed or renamed item fails to compile, plus the examples of
//! `README.md`, so that the README cannot drift from the code.
//!
//! `Interval` and `Info` items are named in a function that is compiled
//! but not run: this file only pins their names and signatures, their
//! behaviour is tested with the interval and info tests.

#[macro_use]
mod common;

use std::str::FromStr;
use std::sync::Arc;
use std::time::{Duration as StdDuration, SystemTime, UNIX_EPOCH};
use xtime::{
    Calendar, ConversionAccuracy, ConversionMatrix, DateField, DateObject, DateTime,
    DateTimeOptions, DiffOptions, Disambiguation, Duration, DurationFormatOptions, DurationObject,
    DurationOptions, Error, ErrorKind, Explain, Features, FixedOffsetZone, FormatOptions,
    FormatOverrides, FormatPart, FormatToken, HourCycle, HumanOptions, IanaZone, Info, Interval,
    IntoDuration, IsoFormat, IsoOptions, LeapSecondPolicy, ListPattern, ListStyle, LocalResolution,
    Locale, LocaleData, LocaleOptions, MatchValue, MonthWidth, NameForms, NumWidth,
    NumberingSystem, OffsetNameFormat, OffsetStyle, PartKind, PluralCategory, PluralForms,
    PluralRule, PresetPatterns, RelativeData, RelativeOptions, RelativeStyle,
    ResolvedLocaleOptions, Rounding, Settings, SettingsGuard, SettingsOverride, SignMode, SplitBy,
    SqlOptions, StartOfOptions, SystemZone, SystemZoneDetection, TextWidth, TimeZone, ToZone,
    TokenParser, TzDataError, TzDataSource, TzSource, Unit, UnitData, UnitDisplay, UnitSet,
    WeekSettings, Widths, Zone, ZoneKind, ZoneNameWidth,
};

type R = Result<(), Error>;

// ---------------------------------------------------------------------
// README examples
// ---------------------------------------------------------------------

#[test]
fn readme_quick_start() -> R {
    // README: "Quick start".
    let dt = DateTime::from_iso("2017-05-15T09:10:23+02:00")?
        .set_zone("Europe/Paris")
        .or_else(|_| DateTime::from_iso("2017-05-15T09:10:23+02:00")?.set_zone("UTC+2"))?
        .plus(Duration::from_months(1))?
        .start_of(Unit::Day)?;
    assert_eq!(dt.to_format("yyyy LLL dd"), "2017 Jun 15");
    assert_eq!(dt.to_iso(), "2017-06-15T00:00:00.000+02:00");

    let new_year = DateTime::utc_ymd(2016, 1, 1)?;
    let diff = dt.diff(&new_year, Unit::Year | Unit::Month | Unit::Day)?;
    assert_eq!((diff.years(), diff.months()), (1.0, 5.0));
    Ok(())
}

#[test]
fn readme_creating() -> R {
    let _guard = common::fixed_ctx();
    // README: "Creating values".
    let utc = DateTimeOptions::new().zone("utc");
    let a = DateTime::utc(2024, 2, 29, 12, 30, 0, 0)?;
    let b = DateTime::from_millis_with(1_709_209_800_000, &utc)?;
    let c = DateTime::from_object_with(DateObject::ymd(2024, 2, 29).hms(12, 30, 0), &utc)?;
    let d = DateTime::from_format_with("29/02/2024 12:30", "dd/MM/yyyy HH:mm", &utc)?;
    let e = DateTime::from_sql_with("2024-02-29 12:30:00", &utc)?;
    assert!(a == b && b == c && c == d && d == e);

    // A date that does not exist is an error, with Luxon's wording.
    let err = DateTime::utc_ymd(2023, 2, 29).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnitOutOfRange);
    assert_eq!(err.reason(), "unit out of range");
    assert_eq!(
        err.explanation().as_deref(),
        Some("you specified 29 (of type number) as a day, which is invalid")
    );
    Ok(())
}

#[test]
fn readme_formatting() -> R {
    let _guard = common::fixed_ctx();
    // README: "Formatting".
    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54)?;
    assert_eq!(dt.to_iso(), "2014-08-06T13:07:04.054Z");
    assert_eq!(
        dt.to_format("EEEE, d MMMM yyyy 'at' h:mm a"),
        "Wednesday, 6 August 2014 at 1:07 PM"
    );
    assert_eq!(
        dt.to_locale_string(FormatOptions::DATE_FULL),
        "August 6, 2014"
    );
    assert_eq!(dt.to_rfc2822(), "Wed, 06 Aug 2014 13:07:04 +0000");
    assert_eq!(dt.to_http(), "Wed, 06 Aug 2014 13:07:04 GMT");
    assert_eq!(dt.to_sql(), "2014-08-06 13:07:04.054 Z");
    if Locale::is_available("fr") {
        assert_eq!(
            dt.set_locale("fr")
                .to_locale_string(FormatOptions::DATE_FULL),
            "6 août 2014"
        );
    }
    Ok(())
}

#[test]
fn readme_math_and_zones() -> R {
    let _guard = common::fixed_ctx();
    if !common::tz_available() {
        return Ok(());
    }
    // README: "Math and time zones".
    let new_york = DateTimeOptions::new().zone("America/New_York");
    // The night the clocks go forward in New York.
    let before = DateTime::from_iso_with("2024-03-09T12:00:00", &new_york)?;
    let next_day = before.plus(Duration::from_days(1))?; // same wall time
    let day_later = before.plus(Duration::from_hours(24))?; // 24 real hours
    assert_eq!(next_day.to_iso(), "2024-03-10T12:00:00.000-04:00");
    assert_eq!(day_later.to_iso(), "2024-03-10T13:00:00.000-04:00");

    // Month ends are clamped.
    let jan31 = DateTime::utc_ymd(2024, 1, 31)?;
    assert_eq!(
        jan31.plus(Duration::from_months(1))?.to_iso_date(),
        "2024-02-29"
    );

    // A wall time that happens twice: the earlier instant by default.
    let twice = "2024-11-03T01:30:00";
    assert_eq!(DateTime::from_iso_with(twice, &new_york)?.offset(), -240);
    let later = new_york.clone().disambiguation(Disambiguation::Later);
    assert_eq!(DateTime::from_iso_with(twice, &later)?.offset(), -300);
    let reject = new_york.clone().disambiguation(Disambiguation::Reject);
    assert_eq!(
        DateTime::from_iso_with(twice, &reject).unwrap_err().kind(),
        ErrorKind::AmbiguousTime
    );

    // A wall time that does not exist moves forward; `was_hole` tells.
    let skipped = DateTime::from_iso_with("2024-03-10T02:30:00", &new_york)?;
    assert_eq!(skipped.to_iso(), "2024-03-10T03:30:00.000-04:00");
    assert!(skipped.was_hole());
    Ok(())
}

#[test]
fn readme_durations() -> R {
    let _guard = common::fixed_ctx();
    // README: "Durations".
    let d = Duration::from_object(DurationObject::new().hours(2).minutes(90))?;
    assert_eq!(d.to_iso(), "PT2H90M");
    assert_eq!(d.normalize().to_iso(), "PT3H30M");
    assert_eq!(d.as_unit(Unit::Minute), 210.0);
    assert_eq!(
        d.shift_to(Unit::Hour | Unit::Minute).to_format("h:mm"),
        "3:30"
    );
    assert_eq!(Duration::from_iso("P1Y2M3DT4H")?.months(), 2.0);
    assert_eq!(d.to_human(), "2 hours, 90 minutes");
    Ok(())
}

#[test]
fn readme_settings() -> R {
    // README: "Deterministic tests".
    let _guard = Settings::scoped(
        SettingsOverride::builtin()
            .now(1_594_816_496_789) // 2020-07-15T12:34:56.789Z
            .tz_source(TzSource::Embedded)
            .zone("utc")?
            .locale("en-GB"),
    );
    assert_eq!(DateTime::now().to_iso(), "2020-07-15T12:34:56.789Z");
    assert_eq!(
        DateTime::now().to_locale_string(FormatOptions::DATE_SHORT),
        "15/07/2020"
    );
    let earlier = DateTime::utc_ymd(2020, 7, 12)?;
    assert_eq!(earlier.to_relative()?, "3 days ago");
    Ok(())
}

// ---------------------------------------------------------------------
// The whole surface
// ---------------------------------------------------------------------

#[test]
fn crate_constants() {
    assert_eq!(xtime::VERSION, env!("CARGO_PKG_VERSION"));
    assert_eq!(xtime::LUXON_PARITY_VERSION, "3.7.2");
    assert_eq!(
        xtime::TZDB_VERSION.is_some(),
        cfg!(feature = "embedded-tzdb")
    );
}

#[test]
fn errors() {
    let e = Error::custom("my reason", Some("my explanation".to_string()));
    assert_eq!(e.kind(), ErrorKind::Custom);
    assert_eq!(e.reason(), "my reason");
    assert_eq!(e.explanation().as_deref(), Some("my explanation"));
    let _: &dyn std::error::Error = &e;
    let _ = (e.to_string(), format!("{e:?}"), e.clone() == e);
    let all = [
        Error::UnitOutOfRange {
            unit: "day",
            value: 32.0,
        },
        Error::MismatchedWeekday {
            weekday: 1,
            date: String::new(),
        },
        Error::UnsupportedZone {
            zone: String::new(),
            detail: Some(TzDataError::NotFound),
        },
        Error::Unparsable {
            input: String::new(),
            format: String::new(),
        },
        Error::InvalidInput,
        Error::TimestampOutOfRange,
        Error::EndBeforeStart {
            start: String::new(),
            end: String::new(),
        },
        Error::InvalidZoneOffset {
            zone: String::new(),
            offset_seconds: 0,
        },
        Error::InvalidHour12 { value: 13 },
        Error::ConflictingSpecification("x"),
        Error::InvalidUnit(String::new()),
        Error::InvalidArgument(String::new()),
        Error::AmbiguousTime {
            local: String::new(),
            zone: String::new(),
        },
        Error::NonexistentTime {
            local: String::new(),
            zone: String::new(),
        },
        Error::UnsupportedCalendar(String::new()),
        Error::InputTooLong { len: 2, max: 1 },
    ];
    let kinds = [
        ErrorKind::UnitOutOfRange,
        ErrorKind::MismatchedWeekday,
        ErrorKind::UnsupportedZone,
        ErrorKind::Unparsable,
        ErrorKind::InvalidInput,
        ErrorKind::TimestampOutOfRange,
        ErrorKind::EndBeforeStart,
        ErrorKind::InvalidZoneOffset,
        ErrorKind::InvalidHour12,
        ErrorKind::ConflictingSpecification,
        ErrorKind::InvalidUnit,
        ErrorKind::InvalidArgument,
        ErrorKind::AmbiguousTime,
        ErrorKind::NonexistentTime,
        ErrorKind::UnsupportedCalendar,
        ErrorKind::InputTooLong,
    ];
    for (e, kind) in all.iter().zip(kinds) {
        assert_eq!(e.kind(), kind);
        let _ = (e.reason(), e.to_string());
        let _ = e.explanation();
    }
    for detail in [
        TzDataError::NotFound,
        TzDataError::Malformed("x"),
        TzDataError::TooLarge,
        TzDataError::Io(std::io::ErrorKind::NotFound),
        TzDataError::InvalidName,
    ] {
        assert!(!detail.to_string().is_empty());
    }
}

#[test]
fn units_and_objects() -> R {
    assert_eq!(Unit::ALL.len(), 9);
    assert_eq!((Unit::Day.singular(), Unit::Day.plural()), ("day", "days"));
    assert_eq!(Unit::from_str("hours")?, Unit::Hour);
    assert_eq!("week".parse::<Unit>()?, Unit::Week);
    assert_eq!(Unit::Minute.to_string(), "minutes");

    let set: UnitSet = Unit::Year | Unit::Month;
    let set = set | Unit::Day | UnitSet::from(Unit::Hour);
    assert!(set.contains(Unit::Day) && !set.contains(Unit::Second) && !set.is_empty());
    assert_eq!(set.with(Unit::Second).iter().count(), 5);
    assert!(UnitSet::EMPTY.is_empty());
    assert!(!UnitSet::ALL_EXCEPT_QUARTERS.contains(Unit::Quarter));
    assert_eq!(
        UnitSet::from([Unit::Day, Unit::Hour]),
        Unit::Day | Unit::Hour
    );
    assert_eq!(UnitSet::from(&[Unit::Day][..]), UnitSet::from(Unit::Day));

    assert_eq!(DateField::from_str("weekNumber")?, DateField::WeekNumber);
    let fields = [
        DateField::Year,
        DateField::Quarter,
        DateField::Month,
        DateField::Day,
        DateField::Hour,
        DateField::Minute,
        DateField::Second,
        DateField::Millisecond,
        DateField::Weekday,
        DateField::WeekNumber,
        DateField::WeekYear,
        DateField::Ordinal,
        DateField::LocalWeekday,
        DateField::LocalWeekNumber,
        DateField::LocalWeekYear,
    ];

    let obj = DateObject::new()
        .year(2020)
        .month(1)
        .day(2)
        .ordinal(2)
        .week_year(2020)
        .week_number(1)
        .weekday(4)
        .local_week_year(2020)
        .local_week_number(1)
        .local_weekday(5)
        .hour(3)
        .minute(4)
        .second(5)
        .millisecond(6);
    assert!(!obj.is_empty() && DateObject::new().is_empty());
    assert_eq!(obj.get(DateField::Minute), Some(4));
    assert_eq!(fields.iter().filter(|f| obj.get(**f).is_some()).count(), 14);
    assert_eq!(DateObject::ymd(2020, 1, 2).hms(3, 4, 5).day, Some(2));
    assert_eq!(
        DateObject::from_pairs(&[("year", 2020.0), ("days", 2.0)])?.day,
        Some(2)
    );
    assert_eq!(DateObject::default(), DateObject::new());

    let dur = DurationObject::new()
        .years(1)
        .quarters(2)
        .months(3)
        .weeks(4)
        .days(5)
        .hours(6)
        .minutes(7)
        .seconds(8)
        .milliseconds(9.5);
    assert_eq!(dur.get(Unit::Millisecond), Some(9.5));
    assert_eq!(dur.years, Some(1.0));
    assert_eq!(
        DurationObject::from_pairs(&[("hour", 1.5)])?.hours,
        Some(1.5)
    );
    assert_eq!(DurationObject::default(), DurationObject::new());
    Ok(())
}

#[derive(Debug)]
struct HalfHourAhead;

impl Zone for HalfHourAhead {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Custom("half-hour")
    }
    fn name(&self) -> String {
        "Test/Half_Hour".to_string()
    }
    fn is_universal(&self) -> bool {
        true
    }
    fn offset_seconds(&self, _ts: i64) -> i32 {
        1800
    }
    fn offset_name(&self, _ts: i64, _format: OffsetNameFormat, _locale: &Locale) -> Option<String> {
        Some("HHA".to_string())
    }
}

#[test]
fn zones() -> R {
    let _guard = common::fixed_ctx();
    let en = Locale::resolve("en-US");

    // Fixed offsets.
    let fixed = FixedOffsetZone::instance(330)?;
    assert_eq!(fixed.offset_minutes(), 330);
    assert_eq!(FixedOffsetZone::UTC.offset_minutes(), 0);
    assert_eq!(FixedOffsetZone::parse_specifier("UTC+5:30"), Some(fixed));
    assert_eq!(
        (fixed.kind(), fixed.name(), fixed.iana_name()),
        (
            ZoneKind::Fixed,
            "UTC+5:30".to_string(),
            "+05:30".to_string()
        )
    );
    assert!(fixed.is_universal() && fixed.is_valid());
    assert_eq!((fixed.offset_seconds(0), fixed.offset(0)), (19_800, 330.0));
    assert_eq!(
        fixed.offset_name(0, OffsetNameFormat::Short, &en),
        Some("UTC+5:30".to_string())
    );
    assert_eq!(fixed.format_offset(0, OffsetStyle::Narrow), "+5:30");
    assert_eq!(fixed.format_offset(0, OffsetStyle::Short), "+05:30");
    assert_eq!(fixed.format_offset(0, OffsetStyle::Techie), "+0530");
    assert!(fixed.equals(&TimeZone::fixed(330)?));
    assert_eq!(
        fixed.resolve_local(19_800_000),
        LocalResolution::Unique {
            ts: 0,
            offset: 19_800
        }
    );

    // The zone handle.
    assert_eq!(TimeZone::UTC, TimeZone::fixed(0)?);
    assert_eq!(
        TimeZone::parse("utc+2")?
            .as_fixed()
            .map(|z| z.offset_minutes()),
        Some(120)
    );
    assert_eq!("UTC-3".parse::<TimeZone>()?.to_string(), "UTC-3");
    assert_eq!(TimeZone::from_str("utc")?, TimeZone::UTC);
    let system = TimeZone::system();
    assert_eq!(system.kind(), ZoneKind::System);
    assert!(system.as_iana().is_none());
    let custom = TimeZone::custom(Arc::new(HalfHourAhead));
    assert_eq!(custom.kind(), ZoneKind::Custom("half-hour"));
    assert_eq!(
        (custom.name(), custom.iana_name(), custom.is_universal()),
        (
            "Test/Half_Hour".to_string(),
            "Test/Half_Hour".to_string(),
            true
        )
    );
    assert_eq!(
        (
            custom.offset_seconds(0),
            custom.offset(0),
            custom.is_valid()
        ),
        (1800, 30.0, true)
    );
    assert_eq!(
        custom
            .offset_name(0, OffsetNameFormat::Long, &en)
            .as_deref(),
        Some("HHA")
    );
    assert_eq!(custom.format_offset(0, OffsetStyle::Short), "+00:30");
    assert!(custom.equals(&custom.clone()) && !custom.equals(&TimeZone::UTC));
    assert_eq!(
        custom.resolve_local(1_800_000),
        LocalResolution::Unique {
            ts: 0,
            offset: 1800
        }
    );
    for kind in [
        ZoneKind::System,
        ZoneKind::Iana,
        ZoneKind::Fixed,
        ZoneKind::Custom("x"),
    ] {
        assert!(!kind.as_str().is_empty());
    }
    let _ = [
        LocalResolution::Unique { ts: 0, offset: 0 },
        LocalResolution::Ambiguous {
            earlier: (0, 0),
            later: (0, 0),
        },
        LocalResolution::Gap {
            offset_before: 0,
            offset_after: 0,
        },
    ];

    // Everything that converts to a zone.
    assert_eq!("utc".to_zone()?, TimeZone::UTC);
    assert_eq!(String::from("utc").to_zone()?, TimeZone::UTC);
    assert_eq!(TimeZone::UTC.to_zone()?, TimeZone::UTC);
    let by_ref: &TimeZone = &TimeZone::UTC;
    assert_eq!(by_ref.to_zone()?, TimeZone::UTC);
    assert_eq!(FixedOffsetZone::UTC.to_zone()?, TimeZone::UTC);
    assert_eq!(0_i32.to_zone()?, TimeZone::UTC);
    assert_eq!(SystemZone::instance().to_zone()?.kind(), ZoneKind::System);

    // The system zone.
    let sys = SystemZone::instance();
    let _ = (
        sys.name(),
        sys.is_universal(),
        sys.offset_seconds(0),
        sys.kind(),
    );
    let _ = (
        sys.offset_name(0, OffsetNameFormat::Short, &en),
        sys.equals(&system),
        sys.resolve_local(0),
    );
    let detections = [
        SystemZoneDetection::TzEnv,
        SystemZoneDetection::LocaltimeLink,
        SystemZoneDetection::EtcTimezone,
        SystemZoneDetection::LocaltimeBytes,
        SystemZoneDetection::FallbackUtc,
        SystemZoneDetection::Disabled,
    ];
    assert!(detections.contains(&SystemZone::detection()));

    // POSIX rules and TZif bytes need no database.
    let rule = IanaZone::from_posix_tz("EST5EDT,M3.2.0,M11.1.0")?;
    assert_eq!(rule.offset_seconds(1_594_816_496_789), -4 * 3600);
    assert_eq!(rule.source(), TzDataSource::User);
    assert!(!rule.is_universal());
    // `IanaZone: PartialEq + Eq`: same name and same rules.
    assert_eq!(rule, IanaZone::from_posix_tz("EST5EDT,M3.2.0,M11.1.0")?);
    assert_ne!(rule, IanaZone::from_posix_tz("EST5")?);
    assert_eq!(rule.kind(), ZoneKind::Iana);
    assert_eq!(
        rule.offset_name(1_594_816_496_789, OffsetNameFormat::Short, &en)
            .as_deref(),
        Some("EDT")
    );
    assert!(matches!(
        rule.resolve_local(1_594_816_496_789),
        LocalResolution::Unique { .. }
    ));
    assert_eq!(rule.to_zone()?.kind(), ZoneKind::Iana);
    let bad = IanaZone::from_tzif_bytes("Bad/Zone", b"not a tzif file").unwrap_err();
    assert_eq!(bad.kind(), ErrorKind::UnsupportedZone);
    let _ = [
        TzDataSource::System,
        TzDataSource::Embedded,
        TzDataSource::User,
    ];
    let _ = [
        TzSource::Auto,
        TzSource::System,
        TzSource::Embedded,
        TzSource::Dir("/x".into()),
    ];
    assert_eq!(TzSource::default(), TzSource::Auto);

    // The database.
    IanaZone::reset_cache();
    assert!(!IanaZone::is_valid_zone("Nope/Nowhere"));
    assert_eq!(IanaZone::normalize_zone("Nope/Nowhere"), None);
    assert!(IanaZone::create("../etc/passwd").is_err());
    assert!(TimeZone::iana("Nope/Nowhere").is_err());
    if !common::tz_available() {
        return Ok(());
    }
    let paris = IanaZone::create("Europe/Paris")?;
    assert_eq!(paris.name(), "Europe/Paris");
    assert_eq!(paris.source(), TzDataSource::Embedded);
    assert_eq!(
        IanaZone::normalize_zone("europe/paris").as_deref(),
        Some("Europe/Paris")
    );
    let zone = TimeZone::iana("Europe/Paris")?;
    assert_eq!(
        zone.as_iana().map(|z| z.name()),
        Some("Europe/Paris".to_string())
    );
    assert_eq!(zone.kind(), ZoneKind::Iana);
    assert_eq!(
        zone.offset_name(1_594_816_496_789, OffsetNameFormat::Short, &en)
            .as_deref(),
        Some("CEST")
    );
    Ok(())
}

#[test]
fn locales() -> R {
    let _guard = common::fixed_ctx();
    let en = Locale::resolve("en-GB");
    assert_eq!(en.tag(), "en-GB");
    let data: &LocaleData = en.data();
    assert_eq!(data.tag, "en-GB");
    assert!(Locale::is_available("en") && !Locale::is_available("tlh-api-surface"));

    // Every public field of the data.
    let months: &NameForms<12> = &data.months;
    let widths: &Widths<12> = &months.format;
    assert_eq!(
        (
            widths.long[0].as_ref(),
            widths.short[0].as_ref(),
            widths.narrow[0].as_ref()
        ),
        ("January", "Jan", "J")
    );
    assert_eq!(months.standalone.long[11], "December");
    assert_eq!(data.weekdays.format.long[0], "Monday");
    assert_eq!(data.weekdays.standalone.short[6], "Sun");
    assert_eq!(data.meridiems.len(), 2);
    assert_eq!(data.eras.len(), 3);
    let week: WeekSettings = data.week;
    assert_eq!(
        (week.first_day(), week.minimal_days(), week.weekend()),
        (1, 4, vec![6, 7])
    );
    assert_eq!(data.numbering, NumberingSystem::Latn);
    let _: HourCycle = data.hour_cycle;
    let _ = (
        data.decimal_separator,
        &data.group_separator,
        data.min_grouping_digits,
    );
    let p: &PresetPatterns = &data.patterns;
    let _ = (
        &p.date_short,
        &p.date_med,
        &p.date_med_with_weekday,
        &p.date_full,
        &p.date_huge,
    );
    let _ = (
        &p.time_simple,
        &p.time_with_seconds,
        &p.time_24_simple,
        &p.time_24_with_seconds,
    );
    let _ = (
        &p.time_12_simple,
        &p.time_12_with_seconds,
        &p.time_with_seconds_zoned,
    );
    let _ = (
        &p.time_24_with_seconds_zoned,
        &p.zone_join,
        &p.datetime_join_short,
    );
    let _ = (
        &p.datetime_join_med,
        &p.datetime_join_full,
        &p.datetime_join_huge,
    );
    let _ = (&p.datetime_med_with_weekday, &p.range_separator);
    let relative: &RelativeData = &data.relative;
    let forms: &PluralForms = &relative.future[0][0];
    let _ = (
        &forms.zero,
        &forms.one,
        &forms.two,
        &forms.few,
        &forms.many,
        &forms.other,
    );
    let _ = (&relative.past[0][0].other, &relative.auto[0][0][0]);
    let units: &UnitData = &data.units;
    let _ = &units.units[0][0].other;
    let list: &ListPattern = &data.lists[0];
    let _ = (&list.pair, &list.start, &list.middle, &list.end);
    let _: PluralRule = data.plural;
    let _ = [
        PluralRule::OneOther,
        PluralRule::ZeroOneIsOne,
        PluralRule::Slavic,
        PluralRule::NoPlural,
    ];
    let _ = PluralRule::Custom(|_| PluralCategory::Other);
    let _ = [
        PluralCategory::Zero,
        PluralCategory::One,
        PluralCategory::Two,
        PluralCategory::Few,
        PluralCategory::Many,
        PluralCategory::Other,
    ];

    // Registration: a copy of English under a private tag.
    let mut copy = data.clone();
    copy.tag = "qsa".into();
    copy.months.format.long[0] = "Firstmonth".into();
    Locale::register(copy)?;
    assert!(Locale::is_available("qsa"));
    let dt = DateTime::utc_ymd(2020, 1, 5)?.set_locale("qsa");
    assert_eq!(dt.to_format("MMMM"), "Firstmonth");

    // Week settings, calendars, numbering systems.
    let ws = WeekSettings::new(7, 1, &[6, 7])?;
    assert_eq!(
        (ws.first_day(), ws.minimal_days(), ws.weekend()),
        (7, 1, vec![6, 7])
    );
    assert_eq!(
        (
            WeekSettings::ISO.first_day(),
            WeekSettings::ISO.minimal_days()
        ),
        (1, 4)
    );
    assert_eq!(Calendar::from_str("buddhist")?, Calendar::Buddhist);
    let _ = [
        Calendar::Gregory,
        Calendar::Iso8601,
        Calendar::Buddhist,
        Calendar::Roc,
    ];
    assert_eq!(NumberingSystem::from_str("arab")?, NumberingSystem::Arab);
    assert_eq!(NumberingSystem::Arab.name(), "arab");
    assert_eq!(NumberingSystem::Thai.digits()[0], '๐');
    let all = [
        NumberingSystem::Latn,
        NumberingSystem::Arab,
        NumberingSystem::Arabext,
        NumberingSystem::Bali,
        NumberingSystem::Beng,
        NumberingSystem::Deva,
        NumberingSystem::Fullwide,
        NumberingSystem::Gujr,
        NumberingSystem::Hanidec,
        NumberingSystem::Khmr,
        NumberingSystem::Knda,
        NumberingSystem::Laoo,
        NumberingSystem::Limb,
        NumberingSystem::Mlym,
        NumberingSystem::Mong,
        NumberingSystem::Mymr,
        NumberingSystem::Orya,
        NumberingSystem::Tamldec,
        NumberingSystem::Telu,
        NumberingSystem::Thai,
        NumberingSystem::Tibt,
    ];
    for ns in all {
        assert_eq!(NumberingSystem::from_str(ns.name())?, ns);
        assert_eq!(ns.digits().len(), 10);
    }
    Ok(())
}

#[test]
fn options() -> R {
    let _guard = common::fixed_ctx();
    let ws = WeekSettings::ISO;
    let loc = LocaleOptions::new()
        .locale("en-GB")
        .numbering_system(NumberingSystem::Latn)
        .output_calendar(Calendar::Gregory)
        .week_settings(ws);
    let _ = (loc.clone(), LocaleOptions::default(), format!("{loc:?}"));

    let dto = DateTimeOptions::new()
        .zone("utc")
        .set_zone(true)
        .locale("en-GB")
        .numbering_system(NumberingSystem::Latn)
        .output_calendar(Calendar::Gregory)
        .week_settings(ws)
        .disambiguation(Disambiguation::Earlier)
        .leap_seconds(LeapSecondPolicy::Reject)
        .strict_offset(false);
    let _ = (dto.clone(), DateTimeOptions::default(), format!("{dto:?}"));
    let _ = [
        Disambiguation::Earlier,
        Disambiguation::Later,
        Disambiguation::Reject,
        Disambiguation::LuxonCompat,
    ];
    let _ = [LeapSecondPolicy::Reject, LeapSecondPolicy::Clamp];

    const ISO: IsoOptions = IsoOptions::new()
        .format(IsoFormat::Basic)
        .suppress_seconds(true)
        .suppress_milliseconds(true)
        .include_offset(false)
        .extended_zone(false)
        .precision(DateField::Second)
        .include_prefix(true);
    assert_ne!(ISO, IsoOptions::default());
    let _ = [IsoFormat::Extended, IsoFormat::Basic];

    let sql = SqlOptions {
        include_offset: false,
        include_zone: true,
        include_offset_space: false,
    };
    assert_ne!(sql, SqlOptions::default());
    assert!(!StartOfOptions::default().use_locale_weeks);
    let _ = StartOfOptions {
        use_locale_weeks: true,
    };
    let _ = (
        DiffOptions::new().conversion_accuracy(ConversionAccuracy::Longterm),
        DiffOptions::default(),
    );
    let _ = FormatOverrides::new()
        .locale("fr")
        .numbering_system(NumberingSystem::Latn)
        .output_calendar(Calendar::Gregory);
    let _ = FormatOverrides::default();

    let mut fo = FormatOptions::default();
    fo.weekday = Some(TextWidth::Long);
    fo.era = Some(TextWidth::Short);
    fo.year = Some(NumWidth::Numeric);
    fo.month = Some(MonthWidth::Long);
    fo.day = Some(NumWidth::TwoDigit);
    fo.hour = Some(NumWidth::Numeric);
    fo.minute = Some(NumWidth::TwoDigit);
    fo.second = Some(NumWidth::TwoDigit);
    fo.time_zone_name = Some(ZoneNameWidth::Short);
    fo.hour_cycle = Some(HourCycle::H23);
    let _ = [TextWidth::Narrow, TextWidth::Short, TextWidth::Long];
    let _ = [
        MonthWidth::Numeric,
        MonthWidth::TwoDigit,
        MonthWidth::Narrow,
        MonthWidth::Short,
        MonthWidth::Long,
    ];
    let _ = [ZoneNameWidth::Short, ZoneNameWidth::Long];
    let _ = [
        HourCycle::H11,
        HourCycle::H12,
        HourCycle::H23,
        HourCycle::H24,
    ];
    let presets = [
        FormatOptions::DATE_SHORT,
        FormatOptions::DATE_MED,
        FormatOptions::DATE_MED_WITH_WEEKDAY,
        FormatOptions::DATE_FULL,
        FormatOptions::DATE_HUGE,
        FormatOptions::TIME_SIMPLE,
        FormatOptions::TIME_WITH_SECONDS,
        FormatOptions::TIME_WITH_SHORT_OFFSET,
        FormatOptions::TIME_WITH_LONG_OFFSET,
        FormatOptions::TIME_24_SIMPLE,
        FormatOptions::TIME_24_WITH_SECONDS,
        FormatOptions::TIME_24_WITH_SHORT_OFFSET,
        FormatOptions::TIME_24_WITH_LONG_OFFSET,
        FormatOptions::DATETIME_SHORT,
        FormatOptions::DATETIME_SHORT_WITH_SECONDS,
        FormatOptions::DATETIME_MED,
        FormatOptions::DATETIME_MED_WITH_SECONDS,
        FormatOptions::DATETIME_MED_WITH_WEEKDAY,
        FormatOptions::DATETIME_FULL,
        FormatOptions::DATETIME_FULL_WITH_SECONDS,
        FormatOptions::DATETIME_HUGE,
        FormatOptions::DATETIME_HUGE_WITH_SECONDS,
    ];
    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54)?;
    for preset in presets {
        assert!(!dt.to_locale_string(preset).is_empty());
    }
    assert!(!dt.to_locale_string(fo).is_empty());

    let base = DateTime::utc_ymd(2014, 8, 1)?;
    let rel = RelativeOptions::new()
        .base(&base)
        .style(RelativeStyle::Long)
        .unit(Unit::Day)
        .units(Unit::Day | Unit::Hour)
        .round(true)
        .rounding(Rounding::Trunc)
        .padding(0)
        .locale("en-US")
        .numbering_system(NumberingSystem::Latn);
    let _ = (rel.clone(), RelativeOptions::default());
    let _ = [
        RelativeStyle::Long,
        RelativeStyle::Short,
        RelativeStyle::Narrow,
    ];
    let _ = [
        Rounding::Trunc,
        Rounding::Expand,
        Rounding::Round,
        Rounding::Floor,
        Rounding::Ceil,
    ];
    let _ = [OffsetNameFormat::Short, OffsetNameFormat::Long];
    let _ = [OffsetStyle::Narrow, OffsetStyle::Short, OffsetStyle::Techie];
    let _ = [
        PartKind::Literal,
        PartKind::Weekday,
        PartKind::Era,
        PartKind::Year,
        PartKind::Month,
        PartKind::Day,
        PartKind::DayPeriod,
        PartKind::Hour,
        PartKind::Minute,
        PartKind::Second,
        PartKind::TimeZoneName,
    ];
    Ok(())
}

#[test]
fn datetime_creation() -> R {
    let _guard = common::fixed_ctx_utc();
    let utc = DateTimeOptions::new().zone("utc");
    let loc = LocaleOptions::new();
    let expected = 1_709_209_800_000; // 2024-02-29T12:30:00Z

    assert_eq!(DateTime::now().to_millis(), common::FIXED_NOW);
    assert_eq!(DateTime::utc_now().to_millis(), common::FIXED_NOW);
    assert_eq!(
        DateTime::local(2024, 2, 29, 12, 30, 0, 0)?.to_millis(),
        expected
    );
    assert_eq!(DateTime::local_ymd(2024, 2, 29)?.day(), 29);
    assert_eq!(
        DateTime::local_with(DateObject::ymd(2024, 2, 29).hms(12, 30, 0), &utc)?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::utc(2024, 2, 29, 12, 30, 0, 0)?.to_millis(),
        expected
    );
    assert_eq!(DateTime::utc_ymd(2024, 2, 29)?.hour(), 0);
    assert_eq!(
        DateTime::utc_with(DateObject::ymd(2024, 2, 29).hms(12, 30, 0), &loc)?.to_millis(),
        expected
    );
    assert_eq!(DateTime::from_millis(expected)?.to_millis(), expected);
    assert_eq!(
        DateTime::from_millis_with(expected, &utc)?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_seconds(1_709_209_800.0)?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_seconds_with(1_709_209_800.0, &utc)?.to_millis(),
        expected
    );
    let system_time = UNIX_EPOCH + StdDuration::from_millis(1_709_209_800_000);
    assert_eq!(
        DateTime::from_system_time(system_time)?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_system_time_with(system_time, &utc)?.to_millis(),
        expected
    );
    assert_eq!(DateTime::try_from(system_time)?.to_millis(), expected);
    assert_eq!(
        DateTime::from_object(DateObject::ymd(2024, 2, 29).hms(12, 30, 0))?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_object_with(DateObject::ymd(2024, 2, 29).hms(12, 30, 0), &utc)?.to_millis(),
        expected
    );
    DateTime::reset_cache();

    // Text.
    assert_eq!(
        DateTime::from_iso("2024-02-29T12:30:00Z")?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_iso_with("2024-02-29T12:30", &utc)?.to_millis(),
        expected
    );
    assert_eq!(
        "2024-02-29T12:30:00Z".parse::<DateTime>()?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_rfc2822("Thu, 29 Feb 2024 12:30:00 +0000")?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_rfc2822_with("29 Feb 2024 12:30 Z", &utc)?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_http("Thu, 29 Feb 2024 12:30:00 GMT")?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_http_with("Thursday, 29-Feb-24 12:30:00 GMT", &utc)?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_sql("2024-02-29 12:30:00")?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_sql_with("2024-02-29 12:30:00.000 +00:00", &utc)?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_format("29/02/2024 12:30", "dd/MM/yyyy HH:mm")?.to_millis(),
        expected
    );
    assert_eq!(
        DateTime::from_format_with("29/02/2024 12:30", "dd/MM/yyyy HH:mm", &utc)?.to_millis(),
        expected
    );

    let explain: Explain =
        DateTime::from_format_explain("29/02/2024 12:30 +02:00", "dd/MM/yyyy HH:mm ZZ", &utc);
    assert_eq!(explain.input, "29/02/2024 12:30 +02:00");
    let first: &FormatToken = &explain.tokens[0];
    assert_eq!((first.literal, first.val.as_str()), (false, "dd"));
    assert!(!explain.pattern.is_empty());
    assert_eq!(
        explain.raw_matches.as_ref().map(|m| m.len() > 4),
        Some(true)
    );
    assert!(explain.matches.contains(&('d', MatchValue::Number(29))));
    assert_eq!(explain.result.day, Some(29));
    assert_eq!(
        explain.zone.as_ref().map(|z| z.offset_seconds(0)),
        Some(7200)
    );
    assert_eq!(explain.specific_offset, Some(120));
    assert!(explain.error.is_none());
    let _ = [
        MatchValue::Number(1),
        MatchValue::Text(String::new()),
        MatchValue::Offset(0),
    ];

    let parser = TokenParser::new("dd/MM/yyyy HH:mm", &loc)?;
    assert_eq!(parser.format(), "dd/MM/yyyy HH:mm");
    assert_eq!(parser.locale(), "en-US");
    assert_eq!(parser.tokens().len(), 9);
    assert!(!parser.pattern().is_empty());
    assert_eq!(
        DateTime::from_format_parser("29/02/2024 12:30", &parser, &utc)?.to_millis(),
        expected
    );

    assert_eq!(DateTime::expand_format("D", &loc), "M/d/yyyyy");
    assert_eq!(
        DateTime::parse_format_for_opts(FormatOptions::DATE_SHORT, &loc).as_deref(),
        Some("M/d/yyyyy")
    );
    Ok(())
}

#[test]
fn datetime_getters_and_output() -> R {
    let _guard = common::fixed_ctx_utc();
    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54)?;
    assert_eq!(dt.get(DateField::Year), 2014);
    assert_eq!(
        (dt.year(), dt.quarter(), dt.month(), dt.day()),
        (2014, 3, 8, 6)
    );
    assert_eq!(
        (dt.hour(), dt.minute(), dt.second(), dt.millisecond()),
        (13, 7, 4, 54)
    );
    assert_eq!(
        (dt.week_year(), dt.week_number(), dt.weekday(), dt.ordinal()),
        (2014, 32, 3, 218)
    );
    assert!(!dt.is_weekend());
    assert_eq!(
        (
            dt.local_weekday(),
            dt.local_week_number(),
            dt.local_week_year()
        ),
        (4, 32, 2014)
    );
    assert_eq!(
        (dt.month_short(), dt.month_long()),
        ("Aug".to_string(), "August".to_string())
    );
    assert_eq!(
        (dt.weekday_short(), dt.weekday_long()),
        ("Wed".to_string(), "Wednesday".to_string())
    );
    assert_eq!(
        (dt.locale(), dt.numbering_system(), dt.output_calendar()),
        ("en-US", None, None)
    );
    assert_eq!(
        (dt.zone(), dt.zone_name()),
        (&TimeZone::UTC, "UTC".to_string())
    );
    assert_eq!((dt.offset(), dt.offset_seconds()), (0, 0));
    assert_eq!(
        (
            dt.offset_name_short().as_deref(),
            dt.offset_name_long().as_deref()
        ),
        (Some("UTC"), Some("UTC"))
    );
    assert!(dt.is_offset_fixed() && !dt.is_in_dst() && !dt.was_hole());
    assert_eq!(dt.get_possible_offsets(), vec![dt.clone()]);
    assert_eq!(
        (dt.is_in_leap_year(), dt.days_in_month(), dt.days_in_year()),
        (false, 31, 365)
    );
    assert_eq!(
        (dt.weeks_in_week_year(), dt.weeks_in_local_week_year()),
        (52, 52)
    );
    let resolved: ResolvedLocaleOptions = dt.resolved_locale_options();
    assert_eq!(
        (
            resolved.locale.as_str(),
            resolved.numbering_system,
            resolved.output_calendar
        ),
        ("en-US", NumberingSystem::Latn, Calendar::Gregory)
    );
    assert_eq!(
        (dt.to_millis(), dt.to_seconds(), dt.to_unix_integer()),
        (1_407_330_424_054, 1_407_330_424.054, 1_407_330_424)
    );
    assert_eq!(
        dt.to_object(),
        DateObject::ymd(2014, 8, 6).hms(13, 7, 4).millisecond(54)
    );
    assert_eq!(
        dt.to_system_time()?,
        UNIX_EPOCH + StdDuration::from_millis(1_407_330_424_054)
    );
    assert_eq!(SystemTime::try_from(&dt)?, dt.to_system_time()?);

    // ISO and the technical formats.
    assert_eq!(dt.to_iso(), "2014-08-06T13:07:04.054Z");
    assert_eq!(
        dt.to_iso_with(&IsoOptions::new().format(IsoFormat::Basic))?,
        "20140806T130704.054Z"
    );
    assert_eq!(dt.to_iso_date(), "2014-08-06");
    assert_eq!(
        dt.to_iso_date_with(&IsoOptions::new().format(IsoFormat::Basic))?,
        "20140806"
    );
    assert_eq!(dt.to_iso_week_date(), "2014-W32-3");
    assert_eq!(dt.to_iso_time(), "13:07:04.054Z");
    assert_eq!(
        dt.to_iso_time_with(&IsoOptions::new().include_offset(false))?,
        "13:07:04.054"
    );
    assert_eq!(dt.to_rfc2822(), "Wed, 06 Aug 2014 13:07:04 +0000");
    assert_eq!(dt.to_http(), "Wed, 06 Aug 2014 13:07:04 GMT");
    assert_eq!(dt.to_sql_date(), "2014-08-06");
    assert_eq!(dt.to_sql_time(), "13:07:04.054 Z");
    let bare = SqlOptions {
        include_offset: false,
        ..SqlOptions::default()
    };
    assert_eq!(dt.to_sql_time_with(bare), "13:07:04.054");
    assert_eq!(dt.to_sql(), "2014-08-06 13:07:04.054 Z");
    assert_eq!(dt.to_sql_with(bare), "2014-08-06 13:07:04.054");
    assert_eq!(dt.to_json(), "2014-08-06T13:07:04.054Z");
    assert_eq!(dt.to_string(), "2014-08-06T13:07:04.054Z");
    assert!(format!("{dt:?}").contains("2014-08-06T13:07:04.054Z"));

    // Formats and locales.
    let fr = FormatOverrides::new().locale("en-GB");
    assert_eq!(dt.to_format("yyyy LLL dd"), "2014 Aug 06");
    assert_eq!(dt.to_format_with("D", &fr)?, "06/08/2014");
    assert_eq!(dt.to_locale_string(FormatOptions::DATE_MED), "Aug 6, 2014");
    assert_eq!(
        dt.to_locale_string_with(FormatOptions::DATE_MED, &fr)?,
        "6 Aug 2014"
    );
    let parts: Vec<FormatPart> = dt.to_locale_parts(FormatOptions::DATE_SHORT);
    assert_eq!(
        parts[0],
        FormatPart {
            kind: PartKind::Month,
            value: "8".to_string()
        }
    );
    assert_eq!(parts[1].kind, PartKind::Literal);

    // Relative to the pinned clock (2020-07-15).
    let base = DateTime::utc_ymd(2014, 8, 1)?;
    assert_eq!(dt.to_relative()?, "5 years ago");
    assert_eq!(
        dt.to_relative_with(&RelativeOptions::new().base(&base))?,
        "in 5 days"
    );
    assert_eq!(dt.to_relative_calendar()?, "6 years ago");
    assert_eq!(
        dt.to_relative_calendar_with(&RelativeOptions::new().base(&base))?,
        "in 5 days"
    );
    Ok(())
}

#[test]
fn datetime_math() -> R {
    let _guard = common::fixed_ctx_utc();
    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54)?;
    let other = DateTime::utc(2014, 8, 7, 13, 7, 4, 54)?;

    // Zones and locales.
    assert_eq!(dt.to_utc(), dt);
    assert_eq!(dt.to_utc_offset(120)?.hour(), 15);
    assert_eq!(dt.to_utc_keep_local(120)?.hour(), 13);
    assert_eq!(dt.to_local(), dt);
    assert_eq!(dt.to_zone(&TimeZone::fixed(60)?).hour(), 14);
    assert_eq!(dt.set_zone("UTC+1")?.hour(), 14);
    assert_eq!(dt.set_zone_keep_local(60)?.to_utc().hour(), 12);
    assert_eq!(
        dt.reconfigure(&LocaleOptions::new().locale("en-GB"))?
            .locale(),
        "en-GB"
    );
    assert_eq!(dt.set_locale("en-GB").locale(), "en-GB");

    // Field and duration math.
    assert_eq!(dt.set(DateObject::new().hour(25))?.day(), 7);
    assert!(dt.set_checked(DateObject::new().hour(25)).is_err());
    assert_eq!(dt.plus(Duration::from_days(1))?, other);
    assert_eq!(other.minus(DurationObject::new().days(1))?, dt);
    assert_eq!(dt.plus(86_400_000_i64)?, other);
    assert_eq!(dt.plus(StdDuration::from_secs(86_400))?, other);
    let one_day = Duration::from_days(1);
    assert_eq!(dt.plus(&one_day)?, other);
    assert_eq!((dt.clone() + Duration::from_days(1))?, other);
    assert_eq!((&dt + &Duration::from_days(1))?, other);
    assert_eq!((other.clone() - Duration::from_days(1))?, dt);
    assert_eq!((&other - &Duration::from_days(1))?, dt);
    assert_eq!((&other - &dt).to_millis(), 86_400_000.0);
    assert_eq!((other.clone() - dt.clone()).to_millis(), 86_400_000.0);
    assert_eq!(dt.start_of(Unit::Day)?.hour(), 0);
    assert_eq!(dt.end_of(Unit::Day)?.hour(), 23);
    let locale_weeks = StartOfOptions {
        use_locale_weeks: true,
    };
    assert_eq!(dt.start_of_with(Unit::Week, locale_weeks)?.weekday(), 7);
    assert_eq!(dt.end_of_with(Unit::Week, locale_weeks)?.weekday(), 6);

    // Comparisons.
    assert_eq!(other.diff(&dt, Unit::Hour)?.hours(), 24.0);
    assert_eq!(other.diff_millis(&dt).milliseconds(), 86_400_000.0);
    assert_eq!(
        other.diff_with(&dt, Unit::Day, &DiffOptions::new())?.days(),
        1.0
    );
    assert!(dt.diff_now(Unit::Year)?.years() < -5.0);
    let _: xtime::Result<Interval> = dt.until(&other);
    assert!(dt.has_same(&other, Unit::Month) && !dt.has_same(&other, Unit::Day));
    assert!(dt.has_same_with(&other, Unit::Week, locale_weeks));
    assert!(dt.equals(&dt.clone()) && !dt.equals(&other));
    let both = [other.clone(), dt.clone()];
    assert_eq!(
        (DateTime::min(&both), DateTime::max(&both)),
        (Some(&dt), Some(&other))
    );
    assert!(dt < other && dt != other);
    let mut set = std::collections::HashSet::new();
    set.insert(dt.clone());
    assert!(set.contains(&dt.to_zone(&TimeZone::fixed(60)?)));
    Ok(())
}

#[test]
fn durations() -> R {
    let _guard = common::fixed_ctx();
    let singles = [
        Duration::from_years(1),
        Duration::from_quarters(1),
        Duration::from_months(1),
        Duration::from_weeks(1),
        Duration::from_days(1),
        Duration::from_hours(1),
        Duration::from_minutes(1),
        Duration::from_seconds(1),
        Duration::from_millis(1),
    ];
    for (d, unit) in singles.iter().zip(Unit::ALL) {
        assert!(d.has(unit) && d.get(unit) == 1.0);
    }
    let options = DurationOptions::new()
        .locale("en-US")
        .numbering_system(NumberingSystem::Latn)
        .conversion_accuracy(ConversionAccuracy::Longterm)
        .matrix(ConversionMatrix::LONGTERM);
    let _ = DurationOptions::default();
    let obj = DurationObject::new()
        .years(1)
        .quarters(2)
        .months(3)
        .weeks(4)
        .days(5)
        .hours(6)
        .minutes(7)
        .seconds(8)
        .milliseconds(9);
    let d = Duration::from_object(obj)?;
    let longterm = Duration::from_object_with(obj, &options)?;
    assert_eq!((d.locale(), d.numbering_system()), ("en-US", None));
    assert_eq!(
        (d.conversion_accuracy(), longterm.conversion_accuracy()),
        (ConversionAccuracy::Casual, ConversionAccuracy::Longterm)
    );
    assert_eq!(d.matrix().ratio(Unit::Year, Unit::Day), Some(365.0));
    assert_eq!(
        ConversionMatrix::CASUAL.ratio(Unit::Week, Unit::Day),
        Some(7.0)
    );
    assert_eq!(
        ConversionMatrix::LONGTERM.ratio(Unit::Year, Unit::Day),
        Some(365.2425)
    );
    let custom =
        ConversionMatrix::custom(ConversionAccuracy::Casual, &[(Unit::Day, Unit::Hour, 8.0)])?;
    assert_eq!(custom.ratio(Unit::Day, Unit::Hour), Some(8.0));
    assert_eq!(
        (d.years(), d.quarters(), d.months(), d.weeks(), d.days()),
        (1.0, 2.0, 3.0, 4.0, 5.0)
    );
    assert_eq!(
        (d.hours(), d.minutes(), d.seconds(), d.milliseconds()),
        (6.0, 7.0, 8.0, 9.0)
    );
    assert_eq!(d.to_object(), obj);

    // Math.
    assert_eq!(d.set(DurationObject::new().days(1))?.days(), 1.0);
    assert_eq!(
        d.reconfigure(&options).conversion_accuracy(),
        ConversionAccuracy::Longterm
    );
    assert_eq!(d.plus(Duration::from_days(1))?.days(), 6.0);
    assert_eq!(d.minus(DurationObject::new().days(1))?.days(), 4.0);
    assert_eq!((d.clone() + Duration::from_days(1))?.days(), 6.0);
    assert_eq!((d.clone() - Duration::from_days(1))?.days(), 4.0);
    assert_eq!(d.negate().days(), -5.0);
    assert_eq!((-d.clone()).days(), -5.0);
    assert_eq!(d.map_units(|v, _| v * 2.0)?.days(), 10.0);
    assert!(d.equals(&d.clone()) && d == d.clone());
    let hours = Duration::from_hours(36);
    assert_eq!(hours.as_unit(Unit::Day), 1.5);
    assert_eq!(
        hours.shift_to(Unit::Day | Unit::Hour).to_object(),
        DurationObject::new().days(1).hours(12)
    );
    assert_eq!(hours.shift_to_all().days(), 1.0);
    assert_eq!(
        Duration::from_object(DurationObject::new().hours(1).minutes(90))?
            .normalize()
            .hours(),
        2.0
    );
    assert_eq!(Duration::from_millis(90_000).rescale().minutes(), 1.0);
    assert!(
        !Duration::from_object(DurationObject::new().hours(0).minutes(5))?
            .remove_zeros()
            .has(Unit::Hour)
    );
    assert_eq!(hours.to_millis(), 129_600_000.0);
    assert_eq!(36_i64.into_duration()?.milliseconds(), 36.0);
    assert_eq!(StdDuration::from_secs(2).into_duration()?.seconds(), 2.0);
    assert_eq!(obj.into_duration()?, d);
    assert_eq!((&d).into_duration()?, d);
    assert_eq!(d.clone().into_duration()?, d);
    assert_eq!(
        Duration::from(StdDuration::from_millis(1500)).to_millis(),
        1500.0
    );
    assert_eq!(
        StdDuration::try_from(&hours)?,
        StdDuration::from_secs(129_600)
    );

    // Text.
    assert_eq!(Duration::from_iso("P1DT12H")?.to_millis(), 129_600_000.0);
    assert_eq!(Duration::from_iso_with("PT36H", &options)?.hours(), 36.0);
    assert_eq!(
        Duration::from_iso_time("11:22:33.444")?.milliseconds(),
        444.0
    );
    assert_eq!(
        Duration::from_iso_time_with("T1122", &options)?.minutes(),
        22.0
    );
    assert_eq!("PT36H".parse::<Duration>()?, hours);
    assert_eq!(
        (hours.to_iso(), hours.to_json(), hours.to_string()),
        (
            "PT36H".to_string(),
            "PT36H".to_string(),
            "PT36H".to_string()
        )
    );
    assert_eq!(
        Duration::from_hours(11).to_iso_time().as_deref(),
        Some("11:00:00.000")
    );
    assert_eq!(
        Duration::from_hours(11)
            .to_iso_time_with(&IsoOptions::new().suppress_seconds(true))
            .as_deref(),
        Some("11:00")
    );
    assert_eq!(hours.to_format("h 'hours'"), "36 hours");
    let signed = DurationFormatOptions {
        floor: false,
        sign_mode: SignMode::All,
    };
    assert_eq!(hours.to_format_with("h", signed), "+36");
    let _ = (
        DurationFormatOptions::default(),
        [
            SignMode::Negative,
            SignMode::All,
            SignMode::NegativeLargestOnly,
        ],
    );
    assert_eq!(hours.to_human(), "36 hours");
    let human = HumanOptions::new()
        .list_style(ListStyle::Narrow)
        .unit_display(UnitDisplay::Short)
        .show_zeros(false)
        .maximum_fraction_digits(1);
    assert_eq!(hours.to_human_with(&human), "36 hr");
    let _ = (
        HumanOptions::default(),
        [ListStyle::Long, ListStyle::Short, ListStyle::Narrow],
    );
    let _ = [UnitDisplay::Long, UnitDisplay::Short, UnitDisplay::Narrow];
    assert!(format!("{hours:?}").contains("36"));
    Ok(())
}

/// Runs last in spirit: the process-wide setters. Every other test in this
/// file pins all settings with a scope, so they do not see these writes.
#[test]
fn settings() -> R {
    // Readers and scopes first.
    {
        let overrides = SettingsOverride::builtin()
            .now(5)
            .clock(|| 6)
            .tz_source(TzSource::Embedded)
            .zone("UTC+1")?
            .locale("en-GB")
            .numbering_system(NumberingSystem::Arab)
            .output_calendar(Calendar::Buddhist)
            .week_settings(WeekSettings::ISO)
            .two_digit_cutoff_year(1950)
            .disambiguation(Disambiguation::Later);
        let _ = (
            SettingsOverride::new(),
            SettingsOverride::default(),
            format!("{overrides:?}"),
        );
        let guard: SettingsGuard = Settings::scoped(overrides);
        assert!(guard.is_active());
        assert_eq!(Settings::now(), 6);
        assert_eq!(Settings::default_zone().name(), "UTC+1");
        assert_eq!(Settings::default_locale().as_deref(), Some("en-GB"));
        assert_eq!(
            Settings::default_numbering_system(),
            Some(NumberingSystem::Arab)
        );
        assert_eq!(
            Settings::default_output_calendar(),
            Some(Calendar::Buddhist)
        );
        assert_eq!(Settings::default_week_settings(), Some(WeekSettings::ISO));
        assert_eq!(Settings::two_digit_cutoff_year(), 50);
        assert_eq!(Settings::default_disambiguation(), Disambiguation::Later);
        assert_eq!(Settings::tz_source(), TzSource::Embedded);
        assert!(Settings::throw_on_invalid());
        drop(guard);
    }

    // The process-wide writers, each put back afterwards.
    Settings::set_now(|| 7);
    Settings::reset_now();
    Settings::set_default_zone("utc")?;
    Settings::set_default_zone(TimeZone::system())?;
    Settings::set_default_locale(Some("en-GB"));
    let _ = Settings::set_default_locale_from_env();
    Settings::set_default_locale(None);
    Settings::set_default_numbering_system(Some(NumberingSystem::Latn));
    Settings::set_default_numbering_system(None);
    Settings::set_default_output_calendar(Some(Calendar::Gregory));
    Settings::set_default_output_calendar(None);
    Settings::set_default_week_settings(Some(WeekSettings::ISO));
    Settings::set_default_week_settings(None);
    Settings::set_two_digit_cutoff_year(60);
    Settings::set_default_disambiguation(Disambiguation::Earlier);
    Settings::set_tz_source(TzSource::Auto);
    Settings::reset_caches();
    Settings::reset();
    Ok(())
}

/// Names every `Interval`, `SplitBy` and `Info` item with its signature.
/// Compiled, never run.
#[allow(dead_code)]
fn interval_and_info_items(a: &DateTime, b: &DateTime, i: &Interval) -> R {
    let loc = LocaleOptions::new();
    let d = Duration::from_days(1);

    let _: Interval = Interval::from_date_times(a, b)?;
    let _: Interval = Interval::after(a, &d)?;
    let _: Interval = Interval::before(b, DurationObject::new().days(1))?;
    let _: Interval = Interval::from_iso("2020-01-01/2020-01-02")?;
    let _: Interval = Interval::from_iso_with("2020-01-01/P1D", &DateTimeOptions::new())?;
    let _: Interval = "2020-01-01/2020-01-02".parse()?;
    let _: Vec<Interval> = Interval::merge(std::slice::from_ref(i));
    let _: Vec<Interval> = Interval::xor(std::slice::from_ref(i));
    let _: (&DateTime, &DateTime) = (i.start(), i.end());
    let _: DateTime = i.last_date_time()?;
    let _: f64 = i.length(Unit::Day)?;
    let _: i64 = i.length_millis();
    let _: i64 = i.count(Unit::Day)?;
    let _: i64 = i.count_with(
        Unit::Week,
        StartOfOptions {
            use_locale_weeks: true,
        },
    )?;
    let _: bool = i.has_same(Unit::Day);
    let _: bool = i.is_empty();
    let _: [bool; 3] = [i.is_after(a), i.is_before(a), i.contains(a)];
    let _: Interval = i.set(Some(a), Some(b))?;
    let _: [bool; 5] = [
        i.overlaps(i),
        i.abuts_start(i),
        i.abuts_end(i),
        i.engulfs(i),
        i.equals(i),
    ];
    let _: Option<Interval> = i.intersection(i);
    let _: Interval = i.union(i);
    let _: Vec<Interval> = i.difference(std::slice::from_ref(i));
    let _: Vec<Interval> = i.split_at(std::slice::from_ref(a));
    let split: SplitBy = i.split_by(&d)?;
    let _: Option<Interval> = split.clone().next();
    let _: SplitBy = i.divide_equally(3)?;
    let _: Duration = i.to_duration(Unit::Day | Unit::Hour)?;
    let _: Interval = i.map_endpoints(|dt| dt.plus(&d))?;
    let _: String = i.to_iso();
    let _: String = i.to_iso_with(&IsoOptions::new())?;
    let _: String = i.to_iso_date();
    let _: String = i.to_iso_time();
    let _: String = i.to_iso_time_with(&IsoOptions::new())?;
    let _: String = i.to_format("yyyy");
    let _: String = i.to_format_with("yyyy", " to ");
    let _: String = i.to_locale_string(FormatOptions::DATE_SHORT);
    let _: [String; 2] = [i.to_string(), format!("{i:?}")];
    let _: bool = *i == i.clone();
    let mut set = std::collections::HashSet::new();
    set.insert(i.clone());

    let _: bool = Info::has_dst("America/New_York")?;
    let _: bool = Info::is_valid_iana_zone("America/New_York");
    let _: TimeZone = Info::normalize_zone("utc")?;
    let _: u8 = Info::get_start_of_week(&loc);
    let _: u8 = Info::get_minimum_days_in_first_week(&loc);
    let _: Vec<u8> = Info::get_weekend_weekdays(&loc);
    let _: Vec<String> = Info::months(MonthWidth::Long, &loc);
    let _: Vec<String> = Info::months_format(MonthWidth::Short, &loc);
    let _: Vec<String> = Info::weekdays(TextWidth::Long, &loc);
    let _: Vec<String> = Info::weekdays_format(TextWidth::Short, &loc);
    let _: Vec<String> = Info::meridiems(&loc);
    let _: Vec<String> = Info::eras(TextWidth::Short, &loc);
    let features: Features = Info::features();
    let _: [bool; 4] = [
        features.relative,
        features.locale_week,
        features.embedded_tzdb,
        features.system_tzdb,
    ];
    let _: Vec<String> = Info::available_locales();
    let _: Vec<String> = Info::available_zones();
    Ok(())
}

#[test]
fn interval_and_info_items_exist() {
    // Taking the address is enough to keep the function compiled and used.
    let f: fn(&DateTime, &DateTime, &Interval) -> R = interval_and_info_items;
    let _ = f;
}
