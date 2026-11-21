// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Option structs and enums: the Rust form of Luxon's option bags.
//!
//! Every struct has a `Default` and builder-style methods that take and
//! return `self`.

use crate::datetime::DateTime;
use crate::duration::ConversionAccuracy;
use crate::error::Result;
use crate::limits::MAX_LOCALE_TAG;
use crate::locale::{Calendar, NumberingSystem, WeekSettings};
use crate::settings::Ctx;
use crate::unit::{DateField, Unit, UnitSet};
use crate::util::ascii::truncate_chars;
use crate::zone::{TimeZone, ToZone};

/// Locale tag as stored in option structs: capped at the tag length limit.
fn capped_tag(tag: &str) -> String {
    truncate_chars(tag, MAX_LOCALE_TAG).to_string()
}

/// Locale-related options shared by many calls: locale tag, numbering
/// system, output calendar and week settings.
///
/// ```
/// use xtime::{LocaleOptions, NumberingSystem};
/// let opts = LocaleOptions::new().locale("fr").numbering_system(NumberingSystem::Latn);
/// let _ = opts;
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocaleOptions {
    pub(crate) locale: Option<String>,
    pub(crate) numbering_system: Option<NumberingSystem>,
    pub(crate) output_calendar: Option<Calendar>,
    pub(crate) week_settings: Option<WeekSettings>,
}

impl LocaleOptions {
    /// Options with nothing set.
    ///
    /// ```
    /// assert_eq!(xtime::LocaleOptions::new(), xtime::LocaleOptions::default());
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the locale tag, for example `"en-GB"`. An unknown tag falls back
    /// along its subtags and finally to `en-US`.
    ///
    /// ```
    /// let _ = xtime::LocaleOptions::new().locale("de");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.locale = Some(capped_tag(tag));
        self
    }

    /// Sets the numbering system used for digits.
    ///
    /// ```
    /// let _ = xtime::LocaleOptions::new().numbering_system(xtime::NumberingSystem::Arab);
    /// ```
    #[must_use]
    pub fn numbering_system(mut self, ns: NumberingSystem) -> Self {
        self.numbering_system = Some(ns);
        self
    }

    /// Sets the calendar used for locale-aware output.
    ///
    /// ```
    /// let _ = xtime::LocaleOptions::new().output_calendar(xtime::Calendar::Buddhist);
    /// ```
    #[must_use]
    pub fn output_calendar(mut self, cal: Calendar) -> Self {
        self.output_calendar = Some(cal);
        self
    }

    /// Sets explicit week settings, overriding the locale's.
    ///
    /// ```
    /// let _ = xtime::LocaleOptions::new().week_settings(xtime::WeekSettings::ISO);
    /// ```
    #[must_use]
    pub fn week_settings(mut self, ws: WeekSettings) -> Self {
        self.week_settings = Some(ws);
        self
    }

    /// `true` when nothing is set.
    pub(crate) fn is_empty(&self) -> bool {
        self.locale.is_none()
            && self.numbering_system.is_none()
            && self.output_calendar.is_none()
            && self.week_settings.is_none()
    }
}

/// Options for creating and parsing a `DateTime` (Luxon's `opts` argument of
/// `fromObject`, `fromISO`, `fromFormat` and friends).
///
/// ```
/// use xtime::{DateTimeOptions, Disambiguation};
/// let opts = DateTimeOptions::new().zone("utc").locale("en-GB").disambiguation(Disambiguation::Later);
/// let _ = opts;
/// ```
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct DateTimeOptions {
    pub(crate) zone: Option<Result<TimeZone>>,
    pub(crate) set_zone: bool,
    pub(crate) loc: LocaleOptions,
    pub(crate) disambiguation: Option<Disambiguation>,
    pub(crate) leap_seconds: LeapSecondPolicy,
    /// `None`: strict, unless the disambiguation is `LuxonCompat`.
    pub(crate) strict_offset: Option<bool>,
}

impl DateTimeOptions {
    /// Options with nothing set.
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// The zone to create the value in, or to interpret zone-less text in.
    /// A specifier that cannot be resolved is remembered and reported as
    /// `Err` by the call that uses these options.
    ///
    /// The zone is resolved here, once, with the settings in effect now
    /// (the tz source for a zone name). The one exception is the
    /// specifier `"default"`: it means the default zone at the time the
    /// options are used, exactly like options with no zone at all, so
    /// options built outside a [`Settings::scoped`](crate::Settings::scoped)
    /// scope follow the default zone of the scope they are used in.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions, Settings, SettingsOverride};
    /// let _ = DateTimeOptions::new().zone("UTC+5:30");
    /// let _ = DateTimeOptions::new().zone(120);
    /// let opts = DateTimeOptions::new().zone("default");
    /// let _guard = Settings::scoped(SettingsOverride::new().zone("UTC+2").unwrap());
    /// assert_eq!(DateTime::from_millis_with(0, &opts).unwrap().zone_name(), "UTC+2");
    /// ```
    #[must_use]
    pub fn zone(mut self, zone: impl ToZone) -> Self {
        self.zone = if zone.__is_default_spec() {
            None
        } else {
            Some(zone.to_zone())
        };
        self
    }

    /// Luxon `setZone: true`: keep the zone found in the parsed text instead
    /// of converting the result to the target zone.
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new().set_zone(true);
    /// ```
    #[must_use]
    pub fn set_zone(mut self, keep_parsed_zone: bool) -> Self {
        self.set_zone = keep_parsed_zone;
        self
    }

    /// Sets the locale tag of the result.
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new().locale("fr");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.loc = self.loc.locale(tag);
        self
    }

    /// Sets the numbering system of the result (and of parsed digits).
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new().numbering_system(xtime::NumberingSystem::Beng);
    /// ```
    #[must_use]
    pub fn numbering_system(mut self, ns: NumberingSystem) -> Self {
        self.loc = self.loc.numbering_system(ns);
        self
    }

    /// Sets the output calendar of the result.
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new().output_calendar(xtime::Calendar::Roc);
    /// ```
    #[must_use]
    pub fn output_calendar(mut self, cal: Calendar) -> Self {
        self.loc = self.loc.output_calendar(cal);
        self
    }

    /// Sets the week settings of the result.
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new().week_settings(xtime::WeekSettings::ISO);
    /// ```
    #[must_use]
    pub fn week_settings(mut self, ws: WeekSettings) -> Self {
        self.loc = self.loc.week_settings(ws);
        self
    }

    /// How a local time that occurs twice (or not at all) is resolved
    /// (extension). Defaults to the process setting.
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new().disambiguation(xtime::Disambiguation::Reject);
    /// ```
    #[must_use]
    pub fn disambiguation(mut self, d: Disambiguation) -> Self {
        self.disambiguation = Some(d);
        self
    }

    /// How a parsed `:60` second is treated (extension).
    ///
    /// ```
    /// let _ = xtime::DateTimeOptions::new().leap_seconds(xtime::LeapSecondPolicy::Clamp);
    /// ```
    #[must_use]
    pub fn leap_seconds(mut self, p: LeapSecondPolicy) -> Self {
        self.leap_seconds = p;
        self
    }

    /// How ISO text with both a numeric offset and a bracketed zone
    /// (`2016-11-06T01:30:00-05:00[America/New_York]`) is read.
    ///
    /// **On, the default** (RFC 9557): the zone must really have that
    /// offset at that wall time. Then the offset picks the instant (this
    /// is what tells the two 01:30 of an autumn night apart). An offset the
    /// zone does not have there is an "offset mismatch" error. `Z` before
    /// the bracket means that the clock fields are UTC; the result is that
    /// instant, expressed in the zone.
    ///
    /// **Off** (`strict_offset(false)`): the zone decides and a wrong
    /// offset is ignored, as in Luxon; a right one still picks between
    /// the two instants of a repeated wall time.
    ///
    /// With [`Disambiguation::LuxonCompat`] in effect and this option not
    /// set, the offset is ignored altogether, exactly as Luxon does.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let text = "2016-05-25T09:24:00+05:00[+02:00]";
    /// assert!(DateTime::from_iso(text).is_err());
    /// let lenient = DateTimeOptions::new().strict_offset(false).set_zone(true);
    /// assert_eq!(DateTime::from_iso_with(text, &lenient).unwrap().offset(), 120);
    /// ```
    #[must_use]
    pub fn strict_offset(mut self, on: bool) -> Self {
        self.strict_offset = Some(on);
        self
    }

    /// The offset check in effect: the explicit choice, else on unless the
    /// disambiguation is `LuxonCompat`.
    pub(crate) fn resolved_strict_offset(&self, ctx: &Ctx) -> bool {
        self.strict_offset
            .unwrap_or_else(|| self.resolved_disambiguation(ctx) != Disambiguation::LuxonCompat)
    }

    /// The zone to use: the configured one, or the context's default.
    pub(crate) fn resolved_zone(&self, ctx: &Ctx) -> Result<TimeZone> {
        match &self.zone {
            Some(zone) => zone.clone(),
            None => Ok(ctx.default_zone.clone()),
        }
    }

    /// The disambiguation policy to use.
    pub(crate) fn resolved_disambiguation(&self, ctx: &Ctx) -> Disambiguation {
        self.disambiguation.unwrap_or(ctx.disambiguation)
    }
}

/// What to do with a local time that occurs twice (clocks moved back) or
/// not at all (clocks moved forward).
///
/// The rule comes from the options of the call where the call has options
/// ([`DateTimeOptions::disambiguation`]), else from the settings
/// (`Settings::set_default_disambiguation`, `SettingsOverride::disambiguation`).
///
/// # Where it applies
///
/// **Creating a value from local fields** (`DateTime::local`,
/// `from_object`, and every parser reading text without an offset): the
/// rule decides as the variants say.
///
/// **Moving an existing value** (`set`, `set_checked`, `plus`, `minus`,
/// `set_zone_keep_local`; these have no options, so the setting is used).
/// The value already has an offset, and Luxon's rule is to keep it:
///
/// - If the new local time occurs twice and one occurrence has the offset
///   the value had, that one is the result, under every rule. Nothing was
///   chosen, so `Reject` does not refuse it and `Later` does not move it.
///   (An hour added to 01:30 EDT in an autumn night stays what it is.)
/// - If it occurs twice and neither occurrence has that offset:
///   `Earlier` and `LuxonCompat` give what Luxon gives (the occurrence
///   its `fixOffset` lands on, which for `set` and `plus` depends on the
///   old offset and is not always the earlier one), `Later` gives the
///   later instant, `Reject` gives `AmbiguousTime`.
/// - If it does not exist: `Reject` gives `NonexistentTime`; the others
///   move forward by the length of the gap.
///
/// **`start_of` and `end_of`** name one definite instant, the first and
/// the last of a unit, so there is nothing to choose: for a year, quarter,
/// month, week or day the result is the first instant the zone shows that
/// date at (the earlier one of a repeated midnight, the instant of the
/// jump for a skipped one), under `Earlier`, `Later` and `Reject` alike.
/// Under `LuxonCompat` they are Luxon's own `startOf` and `endOf`, which
/// keep the current offset. See `DateTime::start_of`.
///
/// **`has_same`, `diff`, `until` and the internal steps of `end_of`** never
/// fail because of this setting.
///
/// ```
/// assert_eq!(xtime::Disambiguation::default(), xtime::Disambiguation::Earlier);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Disambiguation {
    /// Creating: the earlier instant of an overlap; a gap moves forward.
    /// Moving a value: Luxon's rule (see above). The default.
    #[default]
    Earlier,
    /// Creating: the later instant of an overlap; a gap moves forward.
    /// Moving a value: the later instant when the offset cannot be kept.
    Later,
    /// Return `AmbiguousTime` or `NonexistentTime` instead of choosing,
    /// when creating a value and when moving one to a local time whose
    /// offset cannot be kept.
    Reject,
    /// Luxon's rule everywhere. When creating a value it depends on the
    /// current time.
    LuxonCompat,
}

/// How a parsed leap second (`23:59:60`) is treated.
///
/// ```
/// assert_eq!(xtime::LeapSecondPolicy::default(), xtime::LeapSecondPolicy::Reject);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LeapSecondPolicy {
    /// `:60` is out of range, as in Luxon. The default.
    #[default]
    Reject,
    /// `:60` is read as `:59`.
    Clamp,
}

/// ISO 8601 layout: with or without separators.
///
/// ```
/// let _ = xtime::IsoOptions::new().format(xtime::IsoFormat::Basic);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsoFormat {
    /// `2016-05-25T09:08:07.006Z`
    Extended,
    /// `20160525T090807.006Z`
    Basic,
}

/// Options of the ISO 8601 writers (`to_iso_with`, `to_iso_time_with`, …).
///
/// ```
/// use xtime::{DateField, IsoFormat, IsoOptions};
/// const OPTS: IsoOptions = IsoOptions::new()
///     .format(IsoFormat::Basic)
///     .suppress_milliseconds(true)
///     .precision(DateField::Second);
/// assert_ne!(OPTS, IsoOptions::default());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsoOptions {
    pub(crate) format: IsoFormat,
    pub(crate) suppress_seconds: bool,
    pub(crate) suppress_milliseconds: bool,
    pub(crate) include_offset: bool,
    pub(crate) extended_zone: bool,
    pub(crate) precision: DateField,
    pub(crate) include_prefix: bool,
}

impl Default for IsoOptions {
    /// Extended format, nothing suppressed, offset included, no bracketed
    /// zone, millisecond precision, no `T` prefix.
    fn default() -> Self {
        IsoOptions::new()
    }
}

impl IsoOptions {
    /// Luxon's defaults.
    ///
    /// ```
    /// assert_eq!(xtime::IsoOptions::new(), xtime::IsoOptions::default());
    /// ```
    pub const fn new() -> Self {
        IsoOptions {
            format: IsoFormat::Extended,
            suppress_seconds: false,
            suppress_milliseconds: false,
            include_offset: true,
            extended_zone: false,
            precision: DateField::Millisecond,
            include_prefix: false,
        }
    }

    /// Extended (`-` and `:` separators) or basic layout.
    ///
    /// ```
    /// let _ = xtime::IsoOptions::new().format(xtime::IsoFormat::Basic);
    /// ```
    #[must_use]
    pub const fn format(mut self, f: IsoFormat) -> Self {
        self.format = f;
        self
    }

    /// Leave out the seconds when seconds and milliseconds are both zero.
    ///
    /// ```
    /// let _ = xtime::IsoOptions::new().suppress_seconds(true);
    /// ```
    #[must_use]
    pub const fn suppress_seconds(mut self, on: bool) -> Self {
        self.suppress_seconds = on;
        self
    }

    /// Leave out the milliseconds when they are zero.
    ///
    /// ```
    /// let _ = xtime::IsoOptions::new().suppress_milliseconds(true);
    /// ```
    #[must_use]
    pub const fn suppress_milliseconds(mut self, on: bool) -> Self {
        self.suppress_milliseconds = on;
        self
    }

    /// Append the UTC offset (`Z` or `+02:00`). On by default.
    ///
    /// ```
    /// let _ = xtime::IsoOptions::new().include_offset(false);
    /// ```
    #[must_use]
    pub const fn include_offset(mut self, on: bool) -> Self {
        self.include_offset = on;
        self
    }

    /// Append the zone name in brackets (`[Europe/Paris]`).
    ///
    /// ```
    /// let _ = xtime::IsoOptions::new().extended_zone(true);
    /// ```
    #[must_use]
    pub const fn extended_zone(mut self, on: bool) -> Self {
        self.extended_zone = on;
        self
    }

    /// The smallest field printed: `Year`, `Month`, `Day`, `Hour`, `Minute`,
    /// `Second` or `Millisecond`. Any other field makes the writer return
    /// `Err`. As in Luxon, the offset is still appended at date precisions;
    /// combine with `include_offset(false)` to drop it.
    ///
    /// ```
    /// let _ = xtime::IsoOptions::new().precision(xtime::DateField::Minute);
    /// ```
    #[must_use]
    pub const fn precision(mut self, p: DateField) -> Self {
        self.precision = p;
        self
    }

    /// Start a time with `T` (`to_iso_time_with` only).
    ///
    /// ```
    /// let _ = xtime::IsoOptions::new().include_prefix(true);
    /// ```
    #[must_use]
    pub const fn include_prefix(mut self, on: bool) -> Self {
        self.include_prefix = on;
        self
    }
}

/// Options of the SQL writers.
///
/// ```
/// let o = xtime::SqlOptions::default();
/// assert!(o.include_offset && !o.include_zone && o.include_offset_space);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SqlOptions {
    /// Append the UTC offset (`-04:00`). Default `true`.
    pub include_offset: bool,
    /// Append the zone name instead of the offset. Default `false`.
    pub include_zone: bool,
    /// Put a space before the offset. Default `true`.
    pub include_offset_space: bool,
}

impl Default for SqlOptions {
    fn default() -> Self {
        SqlOptions {
            include_offset: true,
            include_zone: false,
            include_offset_space: true,
        }
    }
}

/// Options of `start_of`, `end_of`, `has_same` and `Interval::count`.
///
/// ```
/// assert!(!xtime::StartOfOptions::default().use_locale_weeks);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StartOfOptions {
    /// Weeks start on the locale's first day instead of Monday.
    pub use_locale_weeks: bool,
}

/// Options of `diff_with`.
///
/// ```
/// let _ = xtime::DiffOptions::new().conversion_accuracy(xtime::ConversionAccuracy::Longterm);
/// ```
#[derive(Debug, Clone, Default)]
pub struct DiffOptions {
    pub(crate) conversion_accuracy: Option<ConversionAccuracy>,
    pub(crate) loc: LocaleOptions,
    pub(crate) matrix: Option<std::sync::Arc<crate::duration::ConversionMatrix>>,
}

impl DiffOptions {
    /// Options with nothing set.
    ///
    /// ```
    /// let _ = xtime::DiffOptions::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// The conversion accuracy of the resulting `Duration`.
    ///
    /// ```
    /// let _ = xtime::DiffOptions::new().conversion_accuracy(xtime::ConversionAccuracy::Casual);
    /// ```
    #[must_use]
    pub fn conversion_accuracy(mut self, accuracy: ConversionAccuracy) -> Self {
        self.conversion_accuracy = Some(accuracy);
        self
    }

    /// The locale of the resulting duration (Luxon `diff(…, { locale })`).
    /// Without it the duration has the locale of the value `diff` is
    /// called on.
    ///
    /// ```
    /// use xtime::{DateTime, DiffOptions, Unit};
    /// let a = DateTime::utc_ymd(2017, 2, 13).unwrap();
    /// let b = DateTime::utc_ymd(2017, 3, 13).unwrap();
    /// let d = b.diff_with(&a, Unit::Day, &DiffOptions::new().locale("fr")).unwrap();
    /// assert_eq!(d.locale(), "fr");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.loc = self.loc.locale(tag);
        self
    }

    /// The numbering system of the resulting duration (Luxon
    /// `diff(…, { numberingSystem })`). Without it the duration has the
    /// numbering system of the value `diff` is called on.
    ///
    /// ```
    /// use xtime::{DateTime, DiffOptions, NumberingSystem, Unit};
    /// let a = DateTime::utc_ymd(2017, 2, 13).unwrap();
    /// let b = DateTime::utc_ymd(2017, 3, 13).unwrap();
    /// let arab = DiffOptions::new().numbering_system(NumberingSystem::Arab);
    /// let d = b.diff_with(&a, Unit::Day, &arab).unwrap();
    /// assert_eq!(d.numbering_system(), Some(NumberingSystem::Arab));
    /// ```
    #[must_use]
    pub fn numbering_system(mut self, ns: NumberingSystem) -> Self {
        self.loc = self.loc.numbering_system(ns);
        self
    }

    /// A conversion matrix for the resulting duration (Luxon
    /// `diff(…, { matrix })`). The calendar units of the difference (years
    /// to days) are counted on the calendar and do not use it; the rest,
    /// spread over hours, minutes, seconds and milliseconds, does, and so
    /// does every later `shift_to` or `normalize` of the result.
    ///
    /// ```
    /// use xtime::{ConversionAccuracy, ConversionMatrix, DateTime, DiffOptions, Unit};
    /// // A matrix with 50-minute hours.
    /// let lessons = ConversionMatrix::custom(
    ///     ConversionAccuracy::Casual,
    ///     &[(Unit::Hour, Unit::Minute, 50.0)],
    /// )
    /// .unwrap();
    /// let a = DateTime::utc(2017, 2, 13, 8, 0, 0, 0).unwrap();
    /// let b = DateTime::utc(2017, 2, 13, 10, 30, 0, 0).unwrap();
    /// let opts = DiffOptions::new().matrix(lessons);
    /// let d = b.diff_with(&a, Unit::Hour | Unit::Minute, &opts).unwrap();
    /// assert_eq!((d.hours(), d.minutes()), (3.0, 0.0));
    /// ```
    #[must_use]
    pub fn matrix(mut self, matrix: crate::duration::ConversionMatrix) -> Self {
        self.matrix = Some(std::sync::Arc::new(matrix));
        self
    }
}

/// Per-call locale overrides of `to_format_with` and `to_locale_string_with`.
///
/// ```
/// let _ = xtime::FormatOverrides::new().locale("fr").numbering_system(xtime::NumberingSystem::Latn);
/// ```
#[derive(Debug, Clone, Default)]
pub struct FormatOverrides {
    pub(crate) loc: LocaleOptions,
}

impl FormatOverrides {
    /// Overrides with nothing set.
    ///
    /// ```
    /// let _ = xtime::FormatOverrides::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the locale.
    ///
    /// ```
    /// let _ = xtime::FormatOverrides::new().locale("ja");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.loc = self.loc.locale(tag);
        self
    }

    /// Overrides the numbering system.
    ///
    /// ```
    /// let _ = xtime::FormatOverrides::new().numbering_system(xtime::NumberingSystem::Thai);
    /// ```
    #[must_use]
    pub fn numbering_system(mut self, ns: NumberingSystem) -> Self {
        self.loc = self.loc.numbering_system(ns);
        self
    }

    /// Overrides the output calendar.
    ///
    /// ```
    /// let _ = xtime::FormatOverrides::new().output_calendar(xtime::Calendar::Buddhist);
    /// ```
    #[must_use]
    pub fn output_calendar(mut self, cal: Calendar) -> Self {
        self.loc = self.loc.output_calendar(cal);
        self
    }
}

/// An `Intl.DateTimeFormat`-style option bag. Luxon's 22 presets are
/// associated constants (`FormatOptions::DATE_SHORT`, …).
///
/// ```
/// use xtime::{FormatOptions, MonthWidth, NumWidth};
/// let mut fmt = FormatOptions::default();
/// fmt.year = Some(NumWidth::Numeric);
/// fmt.month = Some(MonthWidth::Short);
/// fmt.day = Some(NumWidth::Numeric);
/// assert_eq!(fmt, FormatOptions::DATE_MED);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct FormatOptions {
    /// Weekday name width.
    pub weekday: Option<TextWidth>,
    /// Era name width.
    pub era: Option<TextWidth>,
    /// Year width.
    pub year: Option<NumWidth>,
    /// Month width or name width.
    pub month: Option<MonthWidth>,
    /// Day width.
    pub day: Option<NumWidth>,
    /// Hour width.
    pub hour: Option<NumWidth>,
    /// Minute width.
    pub minute: Option<NumWidth>,
    /// Second width.
    pub second: Option<NumWidth>,
    /// Zone name width.
    pub time_zone_name: Option<ZoneNameWidth>,
    /// Hour cycle; overrides the locale's.
    pub hour_cycle: Option<HourCycle>,
    /// Force a 12-hour (`true`) or 24-hour (`false`) clock.
    pub hour12: Option<bool>,
}

/// Width of a name (weekday, era).
///
/// ```
/// assert_ne!(xtime::TextWidth::Short, xtime::TextWidth::Long);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextWidth {
    /// One letter, such as `M`.
    Narrow,
    /// Abbreviated, such as `Mon`.
    Short,
    /// Full, such as `Monday`.
    Long,
}

/// Width of a number.
///
/// ```
/// assert_ne!(xtime::NumWidth::Numeric, xtime::NumWidth::TwoDigit);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumWidth {
    /// As many digits as needed.
    Numeric,
    /// Two digits.
    TwoDigit,
}

/// Width of a month: a number or a name.
///
/// ```
/// assert_ne!(xtime::MonthWidth::Numeric, xtime::MonthWidth::Long);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MonthWidth {
    /// `8`
    Numeric,
    /// `08`
    TwoDigit,
    /// `A`
    Narrow,
    /// `Aug`
    Short,
    /// `August`
    Long,
}

/// Width of a zone name.
///
/// ```
/// assert_ne!(xtime::ZoneNameWidth::Short, xtime::ZoneNameWidth::Long);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZoneNameWidth {
    /// `EDT`
    Short,
    /// `Eastern Daylight Time`
    Long,
}

/// Hour cycle of a clock.
///
/// ```
/// assert_ne!(xtime::HourCycle::H12, xtime::HourCycle::H23);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HourCycle {
    /// 0–11 with a day period.
    H11,
    /// 1–12 with a day period.
    H12,
    /// 0–23.
    H23,
    /// 1–24.
    H24,
}

/// One piece of locale-formatted output (`to_locale_parts`).
///
/// ```
/// use xtime::{FormatPart, PartKind};
/// let p = FormatPart { kind: PartKind::Literal, value: "/".to_string() };
/// assert_eq!(p.kind, PartKind::Literal);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatPart {
    /// What the piece is.
    pub kind: PartKind,
    /// Its text.
    pub value: String,
}

/// Kind of a [`FormatPart`].
///
/// ```
/// assert_ne!(xtime::PartKind::Year, xtime::PartKind::Month);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PartKind {
    /// Separator text.
    Literal,
    /// Weekday name.
    Weekday,
    /// Era name.
    Era,
    /// Year.
    Year,
    /// Month number or name.
    Month,
    /// Day of the month.
    Day,
    /// AM/PM marker.
    DayPeriod,
    /// Hour.
    Hour,
    /// Minute.
    Minute,
    /// Second.
    Second,
    /// Zone name.
    TimeZoneName,
}

/// Style of relative-time text.
///
/// ```
/// assert_eq!(xtime::RelativeStyle::default(), xtime::RelativeStyle::Long);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RelativeStyle {
    /// `in 2 months`
    #[default]
    Long,
    /// `in 2 mo.`
    Short,
    /// `in 2mo`
    Narrow,
}

/// Rounding mode (Luxon `roundTo`).
///
/// ```
/// assert_eq!(xtime::Rounding::default(), xtime::Rounding::Trunc);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Rounding {
    /// Toward zero. Luxon's default for relative time.
    #[default]
    Trunc,
    /// Away from zero.
    Expand,
    /// To nearest, ties toward positive infinity (JavaScript `Math.round`).
    Round,
    /// Toward negative infinity.
    Floor,
    /// Toward positive infinity.
    Ceil,
}

/// Options of `to_relative_with` and `to_relative_calendar_with`.
///
/// ```
/// use xtime::{RelativeOptions, RelativeStyle, Rounding, Unit};
/// let _ = RelativeOptions::new().style(RelativeStyle::Short).unit(Unit::Day).rounding(Rounding::Round);
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct RelativeOptions {
    pub(crate) base: Option<DateTime>,
    pub(crate) style: RelativeStyle,
    pub(crate) unit: Option<Unit>,
    pub(crate) units: Option<UnitSet>,
    pub(crate) round: bool,
    pub(crate) rounding: Rounding,
    pub(crate) padding: i64,
    pub(crate) loc: LocaleOptions,
}

impl Default for RelativeOptions {
    /// Luxon's defaults: base "now", long style, automatic unit, rounding on
    /// (truncating), no padding.
    fn default() -> Self {
        RelativeOptions {
            base: None,
            style: RelativeStyle::Long,
            unit: None,
            units: None,
            round: true,
            rounding: Rounding::Trunc,
            padding: 0,
            loc: LocaleOptions::default(),
        }
    }
}

impl RelativeOptions {
    /// Luxon's defaults.
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// The instant to compare with. Defaults to the current time.
    #[must_use]
    pub fn base(mut self, base: &DateTime) -> Self {
        self.base = Some(base.clone());
        self
    }

    /// Long, short or narrow wording.
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new().style(xtime::RelativeStyle::Narrow);
    /// ```
    #[must_use]
    pub fn style(mut self, s: RelativeStyle) -> Self {
        self.style = s;
        self
    }

    /// Use exactly this unit instead of picking one.
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new().unit(xtime::Unit::Hour);
    /// ```
    #[must_use]
    pub fn unit(mut self, u: Unit) -> Self {
        self.unit = Some(u);
        self
    }

    /// The units the automatic choice may pick from.
    ///
    /// ```
    /// use xtime::Unit;
    /// let _ = xtime::RelativeOptions::new().units(Unit::Day | Unit::Hour);
    /// ```
    #[must_use]
    pub fn units(mut self, u: impl Into<UnitSet>) -> Self {
        self.units = Some(u.into());
        self
    }

    /// Round the number (default `true`).
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new().round(false);
    /// ```
    #[must_use]
    pub fn round(mut self, on: bool) -> Self {
        self.round = on;
        self
    }

    /// The rounding mode used when rounding is on.
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new().rounding(xtime::Rounding::Ceil);
    /// ```
    #[must_use]
    pub fn rounding(mut self, r: Rounding) -> Self {
        self.rounding = r;
        self
    }

    /// Milliseconds added to the difference, away from the base, before the
    /// unit is chosen.
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new().padding(500);
    /// ```
    #[must_use]
    pub fn padding(mut self, millis: i64) -> Self {
        self.padding = millis;
        self
    }

    /// Overrides the locale.
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new().locale("es");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.loc = self.loc.locale(tag);
        self
    }

    /// Overrides the numbering system.
    ///
    /// ```
    /// let _ = xtime::RelativeOptions::new().numbering_system(xtime::NumberingSystem::Deva);
    /// ```
    #[must_use]
    pub fn numbering_system(mut self, ns: NumberingSystem) -> Self {
        self.loc = self.loc.numbering_system(ns);
        self
    }
}

/// The locale settings a `DateTime` actually formats with
/// (`resolved_locale_options`).
///
/// ```
/// use xtime::{Calendar, NumberingSystem, ResolvedLocaleOptions};
/// let r = ResolvedLocaleOptions {
///     locale: "en-US".to_string(),
///     numbering_system: NumberingSystem::Latn,
///     output_calendar: Calendar::Gregory,
/// };
/// assert_eq!(r.locale, "en-US");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedLocaleOptions {
    /// The locale tag.
    pub locale: String,
    /// The numbering system.
    pub numbering_system: NumberingSystem,
    /// The output calendar.
    pub output_calendar: Calendar,
}

/// Which name of a zone offset to produce.
///
/// ```
/// assert_ne!(xtime::OffsetNameFormat::Short, xtime::OffsetNameFormat::Long);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetNameFormat {
    /// `EST`
    Short,
    /// `Eastern Standard Time`
    Long,
}

/// How a numeric offset is written (Luxon `formatOffset`).
///
/// ```
/// use xtime::{FixedOffsetZone, OffsetStyle, Zone};
/// let z = FixedOffsetZone::instance(330).unwrap();
/// assert_eq!(z.format_offset(0, OffsetStyle::Narrow), "+5:30");
/// assert_eq!(z.format_offset(0, OffsetStyle::Short), "+05:30");
/// assert_eq!(z.format_offset(0, OffsetStyle::Techie), "+0530");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetStyle {
    /// `+5` or `+5:30`
    Narrow,
    /// `+05:30`
    Short,
    /// `+0530`
    Techie,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_options() {
        assert!(LocaleOptions::new().is_empty());
        let o = LocaleOptions::new()
            .locale("fr")
            .numbering_system(NumberingSystem::Arab);
        assert!(!o.is_empty());
        assert_eq!(o.locale.as_deref(), Some("fr"));
        let long = "x".repeat(500);
        assert_eq!(
            LocaleOptions::new().locale(&long).locale.unwrap().len(),
            MAX_LOCALE_TAG
        );
    }

    #[test]
    fn date_time_options() {
        let o = DateTimeOptions::new()
            .zone("utc")
            .set_zone(true)
            .strict_offset(true);
        assert!(o.set_zone && o.strict_offset == Some(true));
        assert_eq!(o.zone.unwrap().unwrap(), TimeZone::UTC);
        let o = DateTimeOptions::new().zone("UTC+25:61:00");
        assert!(o.zone.unwrap().is_err());
        let o = DateTimeOptions::new()
            .locale("de")
            .week_settings(WeekSettings::ISO);
        assert_eq!(o.loc.week_settings, Some(WeekSettings::ISO));
        assert_eq!(o.leap_seconds, LeapSecondPolicy::Reject);
    }

    #[test]
    fn iso_and_relative_defaults() {
        let o = IsoOptions::default();
        assert_eq!(o.format, IsoFormat::Extended);
        assert!(o.include_offset && !o.extended_zone && !o.include_prefix);
        assert_eq!(o.precision, DateField::Millisecond);
        let r = RelativeOptions::default();
        assert!(r.round);
        assert_eq!(r.rounding, Rounding::Trunc);
        assert_eq!(r.padding, 0);
    }
}
