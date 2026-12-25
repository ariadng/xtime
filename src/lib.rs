// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! # xtime
//!
//! Dates, times, durations and intervals with time zones and locales, built
//! on the Rust standard library only. The API and behaviour follow
//! [Luxon](https://moment.github.io/luxon/): names are Luxon's in
//! `snake_case`, and results match Luxon's unless documented otherwise.
//!
//! "Luxon" here means one exact source tree: the `master` branch of
//! `moment/luxon` at commit `f427515` ([`LUXON_PARITY_COMMIT`]). That
//! commit is later than the published 3.7.2 release, still carries the
//! version number 3.7.2 ([`LUXON_PARITY_VERSION`]) and is not released.
//! By default xtime follows that newer code; where it differs from the
//! npm package `luxon@3.7.2` (the last digits of some `diff` results, for
//! example), xtime agrees with the commit.
//!
//! The published release is selectable. With
//! [`LuxonReference::Release372`], set through
//! [`Settings::set_luxon_reference`] or, for one thread,
//! [`SettingsOverride::luxon_reference`], xtime reproduces the npm
//! package wherever the package returns a valid answer; [`LuxonReference`]
//! lists what changes and what does not. Of the 422 items of Luxon that
//! `docs/parity.md` tracks, 98.1% are covered (92.1% on the strictest
//! weights), against either build.
//!
//! Deliberate differences from both builds (errors instead of invalid
//! objects, a deterministic rule for repeated wall times, strict reading
//! of offsets next to a `[Zone]`, and the rest) are listed in the README
//! and, with the reason for each, in `docs/plan/deviations.md`.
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
//!   `ru`, `ja` and `id` next to the always-present `en-US` and `en-GB`.
//!
//! ## Output calendars
//!
//! Formatting can use the Buddhist, Minguo and the five Islamic calendars
//! of ICU ([`Calendar`]), with each locale's own month and era names. The
//! fields of a [`DateTime`] stay Gregorian.
//!
//! ## Platform support
//!
//! 2026.12.0 is tested on Linux only. macOS and Windows are expected to
//! work through the embedded time zone database but are untested; they
//! will be tested and supported in a later release. On Windows the system zone
//! is `TZ` or UTC for now.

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

/// The version of this crate (the `version` of its `Cargo.toml`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The Luxon version whose behaviour xtime follows: the version number in
/// the `package.json` of the Luxon source tree that xtime was written and
/// tested against.
///
/// That tree is not the published 3.7.2 release. It is the `master` branch
/// of `moment/luxon` at the commit [`LUXON_PARITY_COMMIT`], which is later
/// than the 3.7.2 tag, still calls itself 3.7.2 and has not been released.
/// Where the two differ, xtime follows the newer code by default and the
/// published release under [`LuxonReference::Release372`]. See
/// [`LUXON_PARITY_COMMIT`].
pub const LUXON_PARITY_VERSION: &str = "3.7.2";

/// The commit of the `moment/luxon` repository that is xtime's default
/// reference ("the oracle"): every "as in Luxon" in this documentation
/// and every row of the parity matrix means Luxon as of this commit on
/// `master`, unless it names the published release.
///
/// The commit is later than the published 3.7.2 release (tag commit
/// `4262a38`) and is not itself a release. It differs from npm
/// `luxon@3.7.2` in nineteen behaviours, among them: `Duration#shiftTo`
/// and `normalize` were rewritten (so `diff` can differ from the release
/// in the last digits of a float), the validation of 12-hour values in
/// `fromFormat`, and abbreviated ends in ISO interval text. The list is
/// kept in `docs/research/luxon-research-audit.md` of the repository.
/// [`LuxonReference::Release372`] selects the release's behaviour.
///
/// ```
/// assert_eq!(xtime::LUXON_PARITY_VERSION, "3.7.2");
/// assert_eq!(xtime::LUXON_PARITY_COMMIT, "f427515");
/// ```
pub const LUXON_PARITY_COMMIT: &str = "f427515";

/// The version of the embedded IANA time zone database snapshot, such as
/// `"2026a"`. `None` when the crate is built without the `embedded-tzdb`
/// feature.
pub const TZDB_VERSION: Option<&str> = zone::embedded::TZDB_VERSION;

pub use datetime::DateTime;
pub use duration::{
    ConversionAccuracy, ConversionMatrix, Duration, DurationFormatOptions, DurationOptions,
    HumanOptions, IntoDuration, ListStyle, ListType, SignDisplay, SignMode, UnitDisplay,
};
pub use error::{Error, ErrorKind, Result, TzDataError};
pub use format::tokens::FormatToken;
pub use info::{Features, Info};
pub use interval::{Interval, SplitBy};
pub use locale::numbering::NumberingSystem;
pub use locale::{
    Calendar, CalendarData, CalendarTables, ListPattern, Locale, LocaleData, NameForms,
    PluralCategory, PluralForms, PluralRule, PresetPatterns, RelativeData, UnitData, WeekSettings,
    Widths,
};
pub use options::{
    DateTimeOptions, DiffOptions, Disambiguation, FormatOptions, FormatOverrides, FormatPart,
    HourCycle, IsoFormat, IsoOptions, LeapSecondPolicy, LocaleOptions, MonthWidth, NumWidth,
    OffsetNameFormat, OffsetStyle, PartKind, RelativeOptions, RelativeStyle, ResolvedLocaleOptions,
    Rounding, SqlOptions, StartOfOptions, TextWidth, ZoneNameWidth,
};
pub use parse::tokens::{Explain, MatchValue, ParserUnit, TokenParser};
pub use settings::{LuxonReference, Settings, SettingsGuard, SettingsOverride};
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

    /// `(year, month, day)` of a day number (from 1970-01-01) in an
    /// Islamic calendar; `utc_ms` is the instant being formatted.
    pub fn hijri_from_day_number(
        calendar: crate::Calendar,
        day_number: i64,
        utc_ms: i64,
    ) -> (i64, u8, i64) {
        let d = crate::locale::islamic::hijri_from_day_number(calendar, day_number, utc_ms);
        (d.year, d.month, d.day)
    }

    /// The inverse of [`hijri_from_day_number`].
    pub fn hijri_to_day_number(
        calendar: crate::Calendar,
        year: i64,
        month: u8,
        day: i64,
    ) -> Option<i64> {
        crate::locale::islamic::hijri_to_day_number(calendar, year, month, day)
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
