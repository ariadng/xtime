// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! # xtime
//!
//! Dates, times, durations and intervals with time zones and locales, built
//! on the Rust standard library only. The API and behaviour follow
//! [Luxon](https://moment.github.io/luxon/) 3.7.2: names are Luxon's in
//! `snake_case`, and results match Luxon's unless documented otherwise.
//!
//! The three value types are immutable and `Clone + Send + Sync`:
//!
//! - [`DateTime`]: an instant, seen in a [`TimeZone`], formatted with a
//!   [`Locale`];
//! - [`Duration`]: an amount of time in units from years to milliseconds;
//! - [`Interval`]: a half-open span between two instants.
//!
//! Where Luxon returns an "invalid" object, xtime returns
//! [`Err(Error)`](Error); [`Error::reason`] and [`Error::explanation`] carry
//! Luxon's exact strings. No public function panics.
//!
//! [`Settings`] holds process-wide defaults; [`Settings::scoped`] overrides
//! them for the current thread, which keeps tests deterministic.
//!
//! ```
//! use xtime::{Duration, DurationObject, Settings, SettingsOverride, TimeZone, Unit, Zone};
//!
//! let _guard = Settings::scoped(SettingsOverride::new().now(1_594_816_496_789));
//! assert_eq!(Settings::now(), 1_594_816_496_789);
//!
//! let zone: TimeZone = "UTC+5:30".parse()?;
//! assert_eq!(zone.offset(Settings::now()), 330.0);
//!
//! let d = Duration::from_object(DurationObject::new().hours(1).minutes(30))?;
//! assert_eq!(d.get(Unit::Minute), 30.0);
//! # Ok::<(), xtime::Error>(())
//! ```
//!
//! ## Features
//!
//! - `embedded-tzdb` (default): embeds a snapshot of the IANA time zone
//!   database, used when the system has none.
//! - `locales` (default): builds in `de`, `fr`, `es`, `it`, `pt-BR`, `nl`,
//!   `ru` and `ja` next to the always-present `en-US` and `en-GB`.

#![forbid(unsafe_code)]
#![deny(missing_docs, rust_2018_idioms, unused_must_use)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::indexing_slicing,
        clippy::string_slice,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap,
        clippy::arithmetic_side_effects
    )
)]

mod datetime;
mod duration;
mod error;
mod format;
mod info;
mod interval;
mod isofmt;
mod limits;
mod locale;
mod math;
mod options;
mod parse;
mod settings;
mod unit;
mod util;
mod zone;

/// The version of this crate.
pub const VERSION: &str = "2026.11.0";

/// The Luxon version whose behaviour xtime follows.
pub const LUXON_PARITY_VERSION: &str = "3.7.2";

/// The version of the embedded IANA time zone database snapshot, such as
/// `"2026a"`. `None` when the crate is built without the `embedded-tzdb`
/// feature.
pub const TZDB_VERSION: Option<&str> = zone::embedded::TZDB_VERSION;

pub use datetime::DateTime;
pub use duration::{
    ConversionAccuracy, ConversionMatrix, Duration, DurationFormatOptions, DurationOptions,
    HumanOptions, IntoDuration, ListStyle, SignMode, UnitDisplay,
};
pub use error::{Error, ErrorKind, Result, TzDataError};
pub use format::tokens::FormatToken;
pub use info::{Features, Info};
pub use interval::{Interval, SplitBy};
pub use locale::numbering::NumberingSystem;
pub use locale::{
    Calendar, ListPattern, Locale, LocaleData, NameForms, PluralCategory, PluralForms, PluralRule,
    PresetPatterns, RelativeData, UnitData, WeekSettings, Widths,
};
pub use options::{
    DateTimeOptions, DiffOptions, Disambiguation, FormatOptions, FormatOverrides, FormatPart,
    HourCycle, IsoFormat, IsoOptions, LeapSecondPolicy, LocaleOptions, MonthWidth, NumWidth,
    OffsetNameFormat, OffsetStyle, PartKind, RelativeOptions, RelativeStyle, ResolvedLocaleOptions,
    Rounding, SqlOptions, StartOfOptions, TextWidth, ZoneNameWidth,
};
pub use parse::tokens::{Explain, MatchValue, TokenParser};
pub use settings::{Settings, SettingsGuard, SettingsOverride};
pub use unit::{DateField, DateObject, DurationObject, Unit, UnitSet};
pub use zone::{
    FixedOffsetZone, IanaZone, LocalResolution, SystemZone, SystemZoneDetection, TimeZone, ToZone,
    TzDataSource, TzSource, Zone, ZoneKind,
};

/// Thin wrappers around crate-internal pure functions, for the integration
/// tests in `tests/`. Not part of the public API: hidden from the
/// documentation and exempt from the versioning policy. Every function is
/// total (no input can make it panic).
#[doc(hidden)]
pub mod __internal {
    use crate::error::Error;
    use crate::format::tokens::FormatToken;
    use crate::math::{self, RawFields, WeekDate};

    pub fn is_leap_year(year: i64) -> bool {
        math::is_leap_year(year)
    }

    pub fn days_in_year(year: i64) -> i64 {
        math::days_in_year(year)
    }

    pub fn days_in_month(year: i64, month: i64) -> Option<i64> {
        math::days_in_month(year, month)
    }

    pub fn days_from_civil(year: i64, month: u8, day: u8) -> i64 {
        math::days_from_civil(year, month, day)
    }

    pub fn civil_from_days(days: i64) -> (i64, u8, u8) {
        math::civil_from_days(days)
    }

    /// `fields` is `[year, month, day, hour, minute, second, millisecond]`.
    pub fn local_ms_from_raw(fields: [i64; 7]) -> Option<i64> {
        let [year, month, day, hour, minute, second, millisecond] = fields;
        math::local_ms_from_raw(&RawFields {
            year,
            month,
            day,
            hour,
            minute,
            second,
            millisecond,
        })
    }

    /// Returns `[year, month, day, hour, minute, second, millisecond]`.
    pub fn civil_from_local_ms(local_ms: i64) -> [i64; 7] {
        let c = math::civil_from_local_ms(local_ms);
        [
            i64::from(c.year),
            i64::from(c.month),
            i64::from(c.day),
            i64::from(c.hour),
            i64::from(c.minute),
            i64::from(c.second),
            i64::from(c.millisecond),
        ]
    }

    pub fn day_of_week(year: i64, month: u8, day: u8) -> u8 {
        math::day_of_week(year, month, day)
    }

    pub fn ordinal(year: i64, month: u8, day: u8) -> u16 {
        math::ordinal(year, month, day)
    }

    pub fn month_day_from_ordinal(year: i64, ordinal: u16) -> (u8, u8) {
        math::month_day_from_ordinal(year, ordinal)
    }

    pub fn weeks_in_week_year(week_year: i64, min_days: u8, start_of_week: u8) -> u8 {
        math::weeks_in_week_year(week_year, min_days, start_of_week)
    }

    /// Returns `(week_year, week_number, weekday)`.
    pub fn gregorian_to_week(
        year: i64,
        month: u8,
        day: u8,
        min_days: u8,
        start_of_week: u8,
    ) -> (i64, i64, i64) {
        let w = math::gregorian_to_week(year, month, day, min_days, start_of_week);
        (w.week_year, w.week_number, w.weekday)
    }

    /// Takes `(week_year, week_number, weekday)`, returns `(year, ordinal)`.
    pub fn week_to_year_ordinal(
        week: (i64, i64, i64),
        min_days: u8,
        start_of_week: u8,
    ) -> Option<(i64, i64)> {
        let w = WeekDate {
            week_year: week.0,
            week_number: week.1,
            weekday: week.2,
        };
        math::week_to_year_ordinal(&w, min_days, start_of_week)
    }

    pub fn validate_gregorian(year: i64, month: i64, day: i64) -> Result<(), Error> {
        math::validate_gregorian(year, month, day)
    }

    pub fn validate_ordinal(year: i64, ordinal: i64) -> Result<(), Error> {
        math::validate_ordinal(year, ordinal)
    }

    pub fn validate_week(
        week: (i64, i64, i64),
        min_days: u8,
        start_of_week: u8,
    ) -> Result<(), Error> {
        let w = WeekDate {
            week_year: week.0,
            week_number: week.1,
            weekday: week.2,
        };
        math::validate_week(&w, min_days, start_of_week)
    }

    pub fn validate_time(
        hour: i64,
        minute: i64,
        second: i64,
        millisecond: i64,
    ) -> Result<(), Error> {
        math::validate_time(hour, minute, second, millisecond)
    }

    pub fn tokenize(fmt: &str) -> Vec<FormatToken> {
        crate::format::tokens::tokenize(fmt)
    }

    pub fn js_number_to_string(v: f64) -> String {
        crate::util::num::js_number_to_string(v)
    }
}
