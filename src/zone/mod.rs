// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Time zones: the [`Zone`] trait, the [`TimeZone`] handle, zone specifier
//! parsing and the generic local-time resolution.

pub(crate) mod db;
pub(crate) mod embedded;
pub(crate) mod fixed;
pub(crate) mod iana;
pub(crate) mod names;
pub(crate) mod posix;
pub(crate) mod system;
pub(crate) mod tzif;

pub use fixed::FixedOffsetZone;
pub use iana::IanaZone;
pub use system::SystemZone;

pub use crate::options::{OffsetNameFormat, OffsetStyle};

use crate::error::{Error, Result, echo};
use crate::isofmt::write_offset;
use crate::limits::{MAX_LOCAL_MS, MAX_OFFSET_SECS, MAX_TEXT_INPUT};
use crate::locale::Locale;
use crate::settings::Ctx;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// Luxon's `Zone` interface. Object-safe; implement it for custom zones and
/// wrap the result with [`TimeZone::custom`].
///
/// ```
/// use xtime::{Locale, OffsetNameFormat, TimeZone, Zone, ZoneKind};
/// use std::sync::Arc;
///
/// #[derive(Debug)]
/// struct Nepal;
/// impl Zone for Nepal {
///     fn kind(&self) -> ZoneKind { ZoneKind::Custom("nepal") }
///     fn name(&self) -> String { "Nepal".to_string() }
///     fn is_universal(&self) -> bool { true }
///     fn offset_seconds(&self, _ts: i64) -> i32 { 5 * 3600 + 45 * 60 }
///     fn offset_name(&self, _ts: i64, _f: OffsetNameFormat, _l: &Locale) -> Option<String> {
///         Some("NPT".to_string())
///     }
/// }
///
/// let zone = TimeZone::custom(Arc::new(Nepal));
/// assert_eq!(zone.offset(0), 345.0);
/// assert_eq!(zone.format_offset(0, xtime::OffsetStyle::Short), "+05:45");
/// ```
pub trait Zone: Send + Sync + fmt::Debug {
    /// Luxon `type`: fixed, IANA, system or a custom kind.
    fn kind(&self) -> ZoneKind;

    /// The name of the zone, such as `"America/New_York"` or `"UTC+3"`.
    fn name(&self) -> String;

    /// The name to print in brackets in extended ISO output. Defaults to
    /// [`Zone::name`].
    fn iana_name(&self) -> String {
        self.name()
    }

    /// The name to print in brackets in extended ISO output for the
    /// instant `ts` (epoch milliseconds; extension). Defaults to
    /// [`Zone::iana_name`].
    ///
    /// A zone whose name a reader cannot look up prints the numeric offset
    /// it has at `ts` here ([`IanaZone::from_posix_tz`], and a system zone
    /// that is only known by a TZ string or by the bytes of
    /// `/etc/localtime`), so that the text parses back.
    ///
    /// ```
    /// use xtime::{IanaZone, TimeZone, Zone};
    /// assert_eq!(TimeZone::UTC.iana_name_at(0), "Etc/UTC");
    /// let zone = IanaZone::from_posix_tz("CET-1CEST,M3.5.0,M10.5.0/3").unwrap();
    /// assert_eq!(zone.iana_name_at(1_593_561_600_000), "+02:00"); // 2020-07-01
    /// ```
    fn iana_name_at(&self, ts: i64) -> String {
        let _ = ts;
        self.iana_name()
    }

    /// `true` when the offset never changes.
    fn is_universal(&self) -> bool;

    /// Offset east of UTC in seconds at the instant `ts` (epoch
    /// milliseconds). Must be within ±100 hours; xtime checks every value.
    fn offset_seconds(&self, ts: i64) -> i32;

    /// Luxon `offset(ts)`: the offset in minutes, fractional for sub-minute
    /// offsets.
    fn offset(&self, ts: i64) -> f64 {
        f64::from(self.offset_seconds(ts)) / 60.0
    }

    /// The name of the offset in effect at `ts`, such as `"EST"` or
    /// `"Eastern Standard Time"`.
    fn offset_name(&self, ts: i64, format: OffsetNameFormat, locale: &Locale) -> Option<String>;

    /// The offset at `ts` as text: `+5`, `+05:00` or `+0500`.
    fn format_offset(&self, ts: i64, style: OffsetStyle) -> String {
        let mut out = String::new();
        write_offset(&mut out, self.offset_seconds(ts), style);
        out
    }

    /// `true` when `other` is the same zone. The provided implementation
    /// compares kind and name.
    ///
    /// [`IanaZone`] also compares the zone data, so two zones with one name
    /// but different rules (from two directories, or from caller-supplied
    /// bytes) are different zones.
    fn equals(&self, other: &dyn Zone) -> bool {
        self.kind() == other.kind() && self.name() == other.name()
    }

    /// The [`IanaZone`] behind this zone, when it is one. Used by
    /// `IanaZone::equals` to compare zone data; custom zones keep the
    /// provided `None`.
    #[doc(hidden)]
    fn __iana(&self) -> Option<&IanaZone> {
        None
    }

    /// The [`FixedOffsetZone`] behind this zone, when it is one. Used by
    /// `FixedOffsetZone::equals` to compare offsets without formatting
    /// names; custom zones keep the provided `None`.
    #[doc(hidden)]
    fn __fixed(&self) -> Option<FixedOffsetZone> {
        None
    }

    /// Luxon `isValid`. Zones in xtime are always valid; an unknown zone is
    /// an `Err` at creation instead.
    fn is_valid(&self) -> bool {
        true
    }

    /// Maps a wall-clock time (milliseconds, as if it were UTC) to instants
    /// (extension). The provided implementation probes
    /// [`Zone::offset_seconds`] at most four times; table-backed zones
    /// override it with an exact search.
    ///
    /// `local_ms` is not validated here: a value beyond the range a
    /// `DateTime` can hold (±8.64e15 ms plus 100 hours) is silently
    /// clamped to that range before it is resolved, so the instant in the
    /// answer is then not `local_ms - offset`. Every `DateTime` operation
    /// checks the range before it calls this; a direct caller that may
    /// pass such values has to check it itself.
    fn resolve_local(&self, local_ms: i64) -> LocalResolution {
        resolve_local_by_probing(self, local_ms)
    }
}

/// The instants a wall-clock time maps to in a zone.
///
/// ```
/// use xtime::{LocalResolution, TimeZone, Zone};
/// let r = TimeZone::fixed(60).unwrap().resolve_local(3_600_000);
/// assert_eq!(r, LocalResolution::Unique { ts: 0, offset: 3600 });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalResolution {
    /// The local time exists once.
    Unique {
        /// The instant, in epoch milliseconds.
        ts: i64,
        /// The offset in seconds at that instant.
        offset: i32,
    },
    /// The local time occurs twice (clocks moved back). Each entry is
    /// `(instant in epoch milliseconds, offset in seconds)`.
    Ambiguous {
        /// The earlier instant.
        earlier: (i64, i32),
        /// The later instant.
        later: (i64, i32),
    },
    /// The local time does not exist (clocks moved forward).
    Gap {
        /// Offset in seconds before the gap.
        offset_before: i32,
        /// Offset in seconds after the gap.
        offset_after: i32,
    },
}

/// Luxon's zone `type`.
///
/// ```
/// use xtime::{TimeZone, Zone, ZoneKind};
/// assert_eq!(TimeZone::UTC.kind(), ZoneKind::Fixed);
/// assert_eq!(ZoneKind::Iana.as_str(), "iana");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ZoneKind {
    /// A fixed offset from UTC.
    Fixed,
    /// A zone of the IANA time zone database.
    Iana,
    /// The system zone.
    System,
    /// A user-defined zone, with its own type name.
    Custom(&'static str),
}

impl ZoneKind {
    /// Luxon's `type` string: `"fixed"`, `"iana"`, `"system"` or the custom
    /// name.
    ///
    /// ```
    /// assert_eq!(xtime::ZoneKind::Custom("mine").as_str(), "mine");
    /// ```
    pub fn as_str(&self) -> &'static str {
        match self {
            ZoneKind::Fixed => "fixed",
            ZoneKind::Iana => "iana",
            ZoneKind::System => "system",
            ZoneKind::Custom(name) => name,
        }
    }
}

/// Where IANA zone data is looked up.
///
/// ```
/// assert_eq!(xtime::TzSource::default(), xtime::TzSource::Auto);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TzSource {
    /// The system zoneinfo directory when the zone is found there, else the
    /// embedded database. The default.
    ///
    /// The embedded database is asked only when the system has no such
    /// zone or no database at all. A system file that exists but cannot be
    /// used (malformed, too large, unreadable) is an error: a damaged
    /// installation is reported, not hidden behind the embedded data.
    ///
    /// The system zoneinfo directory is the one `TZDIR` names, or on Unix
    /// the first of `/usr/share/zoneinfo` and similar that exists. Other
    /// platforms have no such place: without `TZDIR` there is no system
    /// directory there, and this source is the embedded database.
    ///
    /// `TZDIR` counts only as an absolute path. On Windows it must also
    /// start with a drive letter (`C:/zoneinfo`): a network path, a device
    /// path and a path without a drive are treated as if it were not set.
    #[default]
    Auto,
    /// The system zoneinfo directory only (see [`TzSource::Auto`] for
    /// where it is). Outside Unix it exists only when `TZDIR` names it.
    System,
    /// The embedded database only. Hermetic: no file is opened or listed
    /// and no environment variable (`TZ`, `TZDIR`) is read, anywhere. The
    /// system zone is not detected in this mode; it is UTC
    /// ([`SystemZoneDetection::Disabled`]) unless a default zone is set.
    Embedded,
    /// The given directory only.
    Dir(std::path::PathBuf),
}

/// Where the data of an [`IanaZone`] came from.
///
/// ```
/// assert_ne!(xtime::TzDataSource::System, xtime::TzDataSource::Embedded);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TzDataSource {
    /// A zoneinfo directory on disk.
    System,
    /// The embedded database.
    Embedded,
    /// Bytes or a POSIX TZ string supplied by the caller.
    User,
}

/// How the system zone was found.
///
/// The three answers that name a file are given on Unix only. On other
/// platforms no file is read for the system zone: it is `TZ`, or UTC.
///
/// ```
/// let _ = xtime::SystemZone::detection();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SystemZoneDetection {
    /// From the `TZ` environment variable.
    TzEnv,
    /// From the target of the `/etc/localtime` symbolic link (Unix).
    LocaltimeLink,
    /// From the contents of `/etc/timezone` (Unix).
    EtcTimezone,
    /// From the bytes of `/etc/localtime` (Unix).
    LocaltimeBytes,
    /// Nothing usable was found; UTC is used.
    FallbackUtc,
    /// `TZ` is set, but not to anything usable (empty, an unknown name, a
    /// path outside the zoneinfo directory, a malformed rule): UTC is
    /// used, as the C library does. `/etc/localtime` is not consulted.
    TzEnvUnusable,
    /// Detection is switched off because the tz source is
    /// [`TzSource::Embedded`]: nothing was read; UTC is used.
    Disabled,
}

/// The variants behind a [`TimeZone`].
#[derive(Debug, Clone)]
pub(crate) enum ZoneRepr {
    Fixed(FixedOffsetZone),
    Iana(IanaZone),
    System(SystemZone),
    Custom(Arc<dyn Zone>),
}

/// A cheap, clonable handle to any zone. Implements [`Zone`] by delegation.
///
/// ```
/// use xtime::{TimeZone, Zone};
/// let zone: TimeZone = "UTC+5:30".parse().unwrap();
/// assert_eq!(zone.name(), "UTC+5:30");
/// assert_eq!(zone.offset_seconds(0), 19_800);
/// assert_eq!(zone, TimeZone::fixed(330).unwrap());
/// assert_eq!(TimeZone::UTC.to_string(), "UTC");
/// ```
#[derive(Debug, Clone)]
pub struct TimeZone(ZoneRepr);

impl TimeZone {
    /// The UTC zone.
    pub const UTC: TimeZone = TimeZone(ZoneRepr::Fixed(FixedOffsetZone::UTC));

    /// The system zone.
    ///
    /// ```
    /// use xtime::{TimeZone, Zone, ZoneKind};
    /// assert_eq!(TimeZone::system().kind(), ZoneKind::System);
    /// ```
    pub fn system() -> TimeZone {
        TimeZone(ZoneRepr::System(SystemZone))
    }

    /// A fixed offset in minutes east of UTC, within ±99:59.
    ///
    /// ```
    /// use xtime::{TimeZone, Zone};
    /// assert_eq!(TimeZone::fixed(-300).unwrap().name(), "UTC-5");
    /// assert!(TimeZone::fixed(6000).is_err());
    /// ```
    pub fn fixed(offset_minutes: i32) -> Result<TimeZone> {
        FixedOffsetZone::instance(offset_minutes).map(|z| TimeZone(ZoneRepr::Fixed(z)))
    }

    /// A zone of the IANA time zone database, by name.
    pub fn iana(name: &str) -> Result<TimeZone> {
        IanaZone::create(name).map(|z| TimeZone(ZoneRepr::Iana(z)))
    }

    /// Wraps a user-defined zone.
    ///
    /// ```
    /// use xtime::{FixedOffsetZone, TimeZone, Zone};
    /// use std::sync::Arc;
    /// let zone = TimeZone::custom(Arc::new(FixedOffsetZone::UTC));
    /// assert_eq!(zone.name(), "UTC");
    /// ```
    pub fn custom(zone: Arc<dyn Zone>) -> TimeZone {
        TimeZone(ZoneRepr::Custom(zone))
    }

    /// Luxon `normalizeZone` for strings: `"default"`, `"local"` or
    /// `"system"`, `"utc"` or `"gmt"`, `"utc+h[:mm]"`, or an IANA name, all
    /// ignoring case. Anything else is `Error::UnsupportedZone`.
    ///
    /// The minutes of a fixed offset need two digits, as in Luxon. So the
    /// name of a fixed zone whose minutes are below 10 (`UTC+1:5` for 65
    /// minutes, see [`FixedOffsetZone`]) does not parse back.
    ///
    /// ```
    /// use xtime::{TimeZone, Zone};
    /// assert_eq!(TimeZone::parse("utc").unwrap(), TimeZone::UTC);
    /// assert_eq!(TimeZone::parse("UTC-05:30").unwrap().offset(0), -330.0);
    /// assert!(TimeZone::parse("UTC+5:7").is_err());
    /// ```
    pub fn parse(spec: &str) -> Result<TimeZone> {
        parse_zone_spec(spec, &crate::settings::ctx())
    }

    /// The fixed-offset zone inside, when this is one.
    ///
    /// ```
    /// use xtime::TimeZone;
    /// assert_eq!(TimeZone::fixed(60).unwrap().as_fixed().unwrap().offset_minutes(), 60);
    /// assert!(TimeZone::system().as_fixed().is_none());
    /// ```
    pub fn as_fixed(&self) -> Option<FixedOffsetZone> {
        match &self.0 {
            ZoneRepr::Fixed(z) => Some(*z),
            _ => None,
        }
    }

    /// The IANA zone inside, when this is one.
    ///
    /// ```
    /// assert!(xtime::TimeZone::UTC.as_iana().is_none());
    /// ```
    pub fn as_iana(&self) -> Option<&IanaZone> {
        match &self.0 {
            ZoneRepr::Iana(z) => Some(z),
            _ => None,
        }
    }

    /// The variant inside.
    #[cfg_attr(not(test), allow(dead_code))] // exercised by the unit tests only
    pub(crate) fn repr(&self) -> &ZoneRepr {
        &self.0
    }

    fn as_dyn(&self) -> &dyn Zone {
        match &self.0 {
            ZoneRepr::Fixed(z) => z,
            ZoneRepr::Iana(z) => z,
            ZoneRepr::System(z) => z,
            ZoneRepr::Custom(z) => z.as_ref(),
        }
    }

    fn check_offset(&self, offset: i32) -> Result<i32> {
        if offset.unsigned_abs() > MAX_OFFSET_SECS.unsigned_abs() {
            return Err(Error::InvalidZoneOffset {
                zone: echo(&self.name()),
                offset_seconds: i64::from(offset),
            });
        }
        Ok(offset)
    }

    /// The offset in seconds at `ts`, validated against ±100 hours. A
    /// custom zone that returns anything else gives `InvalidZoneOffset`.
    pub(crate) fn offset_checked(&self, ts: i64) -> Result<i32> {
        self.check_offset(self.offset_seconds(ts))
    }

    /// [`Zone::resolve_local`] with every returned offset and instant
    /// validated. `local_ms` outside ±`MAX_LOCAL_MS` gives `InvalidInput`.
    pub(crate) fn resolve_local_checked(&self, local_ms: i64) -> Result<LocalResolution> {
        if !(-MAX_LOCAL_MS..=MAX_LOCAL_MS).contains(&local_ms) {
            return Err(Error::InvalidInput);
        }
        let resolution = self.resolve_local(local_ms);
        // |local_ms| <= MAX_LOCAL_MS and |offset| < 360 000 s after the
        // check, so the subtraction cannot overflow.
        let consistent = |ts: i64, offset: i32| -> Result<()> {
            self.check_offset(offset)?;
            if ts == local_ms.saturating_sub(i64::from(offset).saturating_mul(1000)) {
                Ok(())
            } else {
                Err(Error::InvalidZoneOffset {
                    zone: echo(&self.name()),
                    offset_seconds: i64::from(offset),
                })
            }
        };
        match resolution {
            LocalResolution::Unique { ts, offset } => consistent(ts, offset)?,
            LocalResolution::Ambiguous { earlier, later } => {
                consistent(earlier.0, earlier.1)?;
                consistent(later.0, later.1)?;
            }
            LocalResolution::Gap {
                offset_before,
                offset_after,
            } => {
                self.check_offset(offset_before)?;
                self.check_offset(offset_after)?;
            }
        }
        Ok(resolution)
    }
}

impl PartialEq for TimeZone {
    /// [`Zone::equals`].
    fn eq(&self, other: &TimeZone) -> bool {
        self.as_dyn().equals(other)
    }
}

impl fmt::Display for TimeZone {
    /// Writes the zone name.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

impl FromStr for TimeZone {
    type Err = Error;

    /// [`TimeZone::parse`].
    fn from_str(s: &str) -> Result<TimeZone> {
        TimeZone::parse(s)
    }
}

impl Zone for TimeZone {
    fn kind(&self) -> ZoneKind {
        self.as_dyn().kind()
    }
    fn name(&self) -> String {
        self.as_dyn().name()
    }
    fn iana_name(&self) -> String {
        self.as_dyn().iana_name()
    }
    fn iana_name_at(&self, ts: i64) -> String {
        self.as_dyn().iana_name_at(ts)
    }
    fn is_universal(&self) -> bool {
        self.as_dyn().is_universal()
    }
    fn offset_seconds(&self, ts: i64) -> i32 {
        self.as_dyn().offset_seconds(ts)
    }
    fn offset(&self, ts: i64) -> f64 {
        self.as_dyn().offset(ts)
    }
    fn offset_name(&self, ts: i64, format: OffsetNameFormat, locale: &Locale) -> Option<String> {
        self.as_dyn().offset_name(ts, format, locale)
    }
    fn format_offset(&self, ts: i64, style: OffsetStyle) -> String {
        self.as_dyn().format_offset(ts, style)
    }
    fn equals(&self, other: &dyn Zone) -> bool {
        self.as_dyn().equals(other)
    }
    fn __iana(&self) -> Option<&IanaZone> {
        self.as_dyn().__iana()
    }
    fn __fixed(&self) -> Option<FixedOffsetZone> {
        self.as_dyn().__fixed()
    }
    fn is_valid(&self) -> bool {
        self.as_dyn().is_valid()
    }
    fn resolve_local(&self, local_ms: i64) -> LocalResolution {
        self.as_dyn().resolve_local(local_ms)
    }
}

/// Anything that names a zone: `&str`, `String`, [`TimeZone`],
/// [`FixedOffsetZone`], [`IanaZone`], [`SystemZone`], or an `i32` offset in
/// minutes.
///
/// ```
/// use xtime::{TimeZone, ToZone, Zone};
/// assert_eq!("utc".to_zone().unwrap(), TimeZone::UTC);
/// assert_eq!(90.to_zone().unwrap().name(), "UTC+1:30");
/// assert!("Not/AZone!".to_zone().is_err());
/// ```
pub trait ToZone {
    /// Resolves the value to a zone.
    fn to_zone(&self) -> Result<TimeZone>;

    /// `true` for the specifier `"default"` (any case): the default zone,
    /// whatever it is when the value is used. Options and settings that
    /// store a zone ask this first, so that `"default"` is not frozen to
    /// the default zone of the moment the options were built.
    #[doc(hidden)]
    fn __is_default_spec(&self) -> bool {
        false
    }
}

impl ToZone for str {
    fn to_zone(&self) -> Result<TimeZone> {
        TimeZone::parse(self)
    }
    fn __is_default_spec(&self) -> bool {
        self.eq_ignore_ascii_case("default")
    }
}

impl ToZone for String {
    fn to_zone(&self) -> Result<TimeZone> {
        TimeZone::parse(self)
    }
    fn __is_default_spec(&self) -> bool {
        self.eq_ignore_ascii_case("default")
    }
}

impl ToZone for TimeZone {
    fn to_zone(&self) -> Result<TimeZone> {
        Ok(self.clone())
    }
}

impl ToZone for FixedOffsetZone {
    fn to_zone(&self) -> Result<TimeZone> {
        Ok(TimeZone(ZoneRepr::Fixed(*self)))
    }
}

impl ToZone for IanaZone {
    fn to_zone(&self) -> Result<TimeZone> {
        Ok(TimeZone(ZoneRepr::Iana(self.clone())))
    }
}

impl ToZone for SystemZone {
    fn to_zone(&self) -> Result<TimeZone> {
        Ok(TimeZone::system())
    }
}

impl ToZone for i32 {
    /// A fixed offset in minutes (Luxon accepts a number as a zone).
    fn to_zone(&self) -> Result<TimeZone> {
        TimeZone::fixed(*self)
    }
}

impl<T: ToZone + ?Sized> ToZone for &T {
    fn to_zone(&self) -> Result<TimeZone> {
        (**self).to_zone()
    }
    fn __is_default_spec(&self) -> bool {
        (**self).__is_default_spec()
    }
}

/// Luxon `normalizeZone` for strings, against an explicit context (no
/// global read).
pub(crate) fn parse_zone_spec(spec: &str, ctx: &Ctx) -> Result<TimeZone> {
    if spec.len() > MAX_TEXT_INPUT {
        return Err(Error::InputTooLong {
            len: spec.len(),
            max: MAX_TEXT_INPUT,
        });
    }
    if spec.eq_ignore_ascii_case("default") {
        return Ok(ctx.default_zone.clone());
    }
    if spec.eq_ignore_ascii_case("local") || spec.eq_ignore_ascii_case("system") {
        return Ok(TimeZone::system());
    }
    if spec.eq_ignore_ascii_case("utc") || spec.eq_ignore_ascii_case("gmt") {
        return Ok(TimeZone::UTC);
    }
    if let Some(fixed) = FixedOffsetZone::parse_specifier(spec) {
        return Ok(TimeZone(ZoneRepr::Fixed(fixed)));
    }
    IanaZone::create_in(spec, &ctx.tz_source).map(|z| TimeZone(ZoneRepr::Iana(z)))
}

/// How far on either side of the wall-clock value the probing looks for the
/// offsets in effect. Larger than any real offset, smaller than the distance
/// between two transitions of any real zone.
const PROBE_WINDOW_MS: i64 = 24 * 3_600_000;

/// The generic implementation behind [`Zone::resolve_local`]: at most four
/// calls of `offset_seconds`, no loop on callback results.
///
/// Exact when the zone has at most one transition within 24 hours on either
/// side of the local time and its offsets do not exceed 24 hours.
pub(crate) fn resolve_local_by_probing<Z: Zone + ?Sized>(
    zone: &Z,
    local_ms: i64,
) -> LocalResolution {
    // The clamp keeps every sum below in range even for a raw i32 offset:
    // |local| <= 8.65e15, window 8.64e7, |offset * 1000| <= 2.2e12.
    let local = local_ms.clamp(-MAX_LOCAL_MS, MAX_LOCAL_MS);
    let instant = |offset: i32| local.saturating_sub(i64::from(offset).saturating_mul(1000));
    let before = zone.offset_seconds(local.saturating_sub(PROBE_WINDOW_MS));
    let after = zone.offset_seconds(local.saturating_add(PROBE_WINDOW_MS));
    let ts_before = instant(before);
    let at_before = zone.offset_seconds(ts_before);
    if before == after {
        if at_before == before {
            return LocalResolution::Unique {
                ts: ts_before,
                offset: before,
            };
        }
        // A short period with another offset lies inside the window.
        let ts_inner = instant(at_before);
        if zone.offset_seconds(ts_inner) == at_before {
            return LocalResolution::Unique {
                ts: ts_inner,
                offset: at_before,
            };
        }
        return LocalResolution::Gap {
            offset_before: before,
            offset_after: at_before,
        };
    }
    let ts_after = instant(after);
    let at_after = zone.offset_seconds(ts_after);
    match (at_before == before, at_after == after) {
        (true, true) => {
            if ts_before <= ts_after {
                LocalResolution::Ambiguous {
                    earlier: (ts_before, before),
                    later: (ts_after, after),
                }
            } else {
                LocalResolution::Ambiguous {
                    earlier: (ts_after, after),
                    later: (ts_before, before),
                }
            }
        }
        (true, false) => LocalResolution::Unique {
            ts: ts_before,
            offset: before,
        },
        (false, true) => LocalResolution::Unique {
            ts: ts_after,
            offset: after,
        },
        (false, false) => LocalResolution::Gap {
            offset_before: before,
            offset_after: after,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;
    use crate::limits::MAX_TS;
    use crate::settings::ctx;

    const HOUR: i64 = 3_600_000;

    /// A zone with one transition at `at` (epoch ms) from `before` to
    /// `after` (seconds).
    #[derive(Debug)]
    struct Step {
        at: i64,
        before: i32,
        after: i32,
    }

    impl Zone for Step {
        fn kind(&self) -> ZoneKind {
            ZoneKind::Custom("step")
        }
        fn name(&self) -> String {
            "Step".to_string()
        }
        fn is_universal(&self) -> bool {
            false
        }
        fn offset_seconds(&self, ts: i64) -> i32 {
            if ts < self.at {
                self.before
            } else {
                self.after
            }
        }
        fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
            None
        }
    }

    #[derive(Debug)]
    struct Garbage(i32);

    impl Zone for Garbage {
        fn kind(&self) -> ZoneKind {
            ZoneKind::Custom("garbage")
        }
        fn name(&self) -> String {
            "Garbage\n".to_string()
        }
        fn is_universal(&self) -> bool {
            true
        }
        fn offset_seconds(&self, ts: i64) -> i32 {
            // Deliberately erratic.
            self.0.wrapping_mul((ts % 7) as i32)
        }
        fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
            None
        }
    }

    // New York 2017: spring forward at 2017-03-12T07:00Z, fall back at
    // 2017-11-05T06:00Z (R§7.2).
    const SPRING: i64 = 1_489_302_000_000;
    const FALL: i64 = 1_509_861_600_000;

    #[test]
    fn probing_unique() {
        let z = Step {
            at: SPRING,
            before: -5 * 3600,
            after: -4 * 3600,
        };
        // 2017-03-11T12:00 local, before the transition.
        let local = SPRING - 5 * HOUR - 14 * HOUR;
        assert_eq!(
            z.resolve_local(local),
            LocalResolution::Unique {
                ts: local + 5 * HOUR,
                offset: -18_000
            }
        );
        // 2017-03-12T03:00 local is the first instant after the gap.
        let local = SPRING - 4 * HOUR;
        assert_eq!(
            z.resolve_local(local),
            LocalResolution::Unique {
                ts: SPRING,
                offset: -14_400
            }
        );
        // 01:59:59.999 is the last instant before it.
        let local = SPRING - 5 * HOUR - 1;
        assert_eq!(
            z.resolve_local(local),
            LocalResolution::Unique {
                ts: SPRING - 1,
                offset: -18_000
            }
        );
        // Far away from the transition.
        assert_eq!(
            z.resolve_local(0),
            LocalResolution::Unique {
                ts: 5 * HOUR,
                offset: -18_000
            }
        );
    }

    #[test]
    fn probing_gap() {
        let z = Step {
            at: SPRING,
            before: -5 * 3600,
            after: -4 * 3600,
        };
        // 02:00 .. 02:59:59.999 local do not exist.
        for local in [
            SPRING - 5 * HOUR,
            SPRING - 5 * HOUR + 30 * 60_000,
            SPRING - 4 * HOUR - 1,
        ] {
            assert_eq!(
                z.resolve_local(local),
                LocalResolution::Gap {
                    offset_before: -18_000,
                    offset_after: -14_400
                }
            );
        }
        // A whole skipped day (Apia, 2011-12-30): -10:00 to +14:00.
        let at = 1_325_239_200_000;
        let apia = Step {
            at,
            before: -10 * 3600,
            after: 14 * 3600,
        };
        let noon_dec_30 = at - 10 * HOUR + 12 * HOUR;
        assert_eq!(
            apia.resolve_local(noon_dec_30),
            LocalResolution::Gap {
                offset_before: -36_000,
                offset_after: 50_400
            }
        );
        assert_eq!(
            apia.resolve_local(at + 14 * HOUR),
            LocalResolution::Unique {
                ts: at,
                offset: 50_400
            }
        );
    }

    #[test]
    fn probing_overlap() {
        let z = Step {
            at: FALL,
            before: -4 * 3600,
            after: -5 * 3600,
        };
        // 01:00 .. 01:59:59.999 local occur twice.
        let local = FALL - 5 * HOUR + 30 * 60_000;
        assert_eq!(
            z.resolve_local(local),
            LocalResolution::Ambiguous {
                earlier: (local + 4 * HOUR, -14_400),
                later: (local + 5 * HOUR, -18_000)
            }
        );
        let local = FALL - 5 * HOUR;
        assert_eq!(
            z.resolve_local(local),
            LocalResolution::Ambiguous {
                earlier: (FALL - HOUR, -14_400),
                later: (FALL, -18_000)
            }
        );
        // 02:00 local is unique again.
        let local = FALL - 4 * HOUR;
        assert_eq!(
            z.resolve_local(local),
            LocalResolution::Unique {
                ts: FALL + HOUR,
                offset: -18_000
            }
        );
        // 00:59:59.999 local is unique.
        let local = FALL - 5 * HOUR - 1;
        assert_eq!(
            z.resolve_local(local),
            LocalResolution::Unique {
                ts: FALL - HOUR - 1,
                offset: -14_400
            }
        );
    }

    #[test]
    fn probing_never_overflows() {
        for seed in [1, -1, 3600, i32::MAX, i32::MIN, 123_456_789] {
            let z = Garbage(seed);
            for local in [
                i64::MIN,
                -MAX_LOCAL_MS,
                -1,
                0,
                1,
                MAX_TS,
                MAX_LOCAL_MS,
                i64::MAX,
            ] {
                let _ = z.resolve_local(local);
                let _ = z.format_offset(local, OffsetStyle::Short);
                let _ = z.offset(local);
            }
        }
    }

    #[test]
    fn checked_wrappers() {
        let bad = TimeZone::custom(Arc::new(Garbage(i32::MAX)));
        let e = bad.offset_checked(1).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidZoneOffset);
        assert!(e.to_string().contains("Garbage\\n"));
        assert!(bad.offset_checked(0).is_ok());
        assert_eq!(TimeZone::UTC.offset_checked(0), Ok(0));

        let limit = TimeZone::custom(Arc::new(Step {
            at: 0,
            before: MAX_OFFSET_SECS,
            after: -MAX_OFFSET_SECS,
        }));
        assert_eq!(limit.offset_checked(-1), Ok(MAX_OFFSET_SECS));
        let over = TimeZone::custom(Arc::new(Step {
            at: 0,
            before: MAX_OFFSET_SECS + 1,
            after: 0,
        }));
        assert!(over.offset_checked(-1).is_err());

        assert_eq!(
            TimeZone::UTC.resolve_local_checked(MAX_LOCAL_MS + 1),
            Err(Error::InvalidInput)
        );
        assert_eq!(
            TimeZone::UTC.resolve_local_checked(i64::MIN),
            Err(Error::InvalidInput)
        );
        assert_eq!(
            TimeZone::UTC.resolve_local_checked(MAX_LOCAL_MS),
            Ok(LocalResolution::Unique {
                ts: MAX_LOCAL_MS,
                offset: 0
            })
        );
        let ny = TimeZone::custom(Arc::new(Step {
            at: SPRING,
            before: -18_000,
            after: -14_400,
        }));
        assert!(matches!(
            ny.resolve_local_checked(SPRING - 5 * HOUR),
            Ok(LocalResolution::Gap { .. })
        ));
        for local in [-MAX_LOCAL_MS, 0, 12_345, MAX_LOCAL_MS] {
            // Either a consistent answer or an error; never a panic.
            if let Ok(LocalResolution::Unique { ts, offset }) = bad.resolve_local_checked(local) {
                assert_eq!(ts, local - i64::from(offset) * 1000);
            }
        }
    }

    #[test]
    fn spec_parsing() {
        // R§6.1
        let ctx = ctx();
        let p = |s: &str| parse_zone_spec(s, &ctx);
        assert_eq!(p("default").unwrap(), ctx.default_zone);
        assert_eq!(p("DEFAULT").unwrap(), ctx.default_zone);
        assert_eq!(p("local").unwrap().kind(), ZoneKind::System);
        assert_eq!(p("System").unwrap().kind(), ZoneKind::System);
        assert_eq!(p("utc").unwrap(), TimeZone::UTC);
        assert_eq!(p("GMT").unwrap(), TimeZone::UTC);
        assert_eq!(p("UTC+3").unwrap().name(), "UTC+3");
        assert_eq!(p("utc-05:30").unwrap().name(), "UTC-5:30");
        assert_eq!(p("UTC+14").unwrap().offset(0), 840.0);
        assert_eq!(p("UTC+0").unwrap(), TimeZone::UTC);
        assert_eq!(p("UTC-0").unwrap(), TimeZone::UTC);
        for bad in [
            "UTC+5:7",
            "Z",
            "",
            "bogus",
            "UTC+6:30:00",
            "../../etc/passwd",
            "utc ",
        ] {
            let e = p(bad).unwrap_err();
            assert_eq!(e.kind(), ErrorKind::UnsupportedZone, "{bad}: {e}");
        }
        let long = "a".repeat(MAX_TEXT_INPUT + 1);
        assert_eq!(p(&long).unwrap_err().kind(), ErrorKind::InputTooLong);
    }

    #[test]
    fn to_zone_impls() {
        assert_eq!("utc".to_zone().unwrap(), TimeZone::UTC);
        assert_eq!(String::from("gmt").to_zone().unwrap(), TimeZone::UTC);
        assert_eq!((&"utc").to_zone().unwrap(), TimeZone::UTC);
        assert_eq!(TimeZone::UTC.to_zone().unwrap(), TimeZone::UTC);
        let by_ref: &TimeZone = &TimeZone::UTC;
        assert_eq!(by_ref.to_zone().unwrap(), TimeZone::UTC);
        assert_eq!(FixedOffsetZone::UTC.to_zone().unwrap(), TimeZone::UTC);
        assert_eq!(SystemZone.to_zone().unwrap().kind(), ZoneKind::System);
        assert_eq!(90.to_zone().unwrap().name(), "UTC+1:30");
        assert_eq!(0.to_zone().unwrap(), TimeZone::UTC);
        assert!(100_000.to_zone().is_err());
        fn takes(z: impl ToZone) -> Result<TimeZone> {
            z.to_zone()
        }
        assert!(takes("utc").is_ok());
        assert!(takes(String::from("utc")).is_ok());
        assert!(takes(60).is_ok());
        assert!(takes(&TimeZone::UTC).is_ok());
        // Only the text "default" is the lazy default.
        assert!("default".__is_default_spec() && "DEFAULT".__is_default_spec());
        assert!(String::from("Default").__is_default_spec());
        assert!((&"default").__is_default_spec());
        assert!(!"system".__is_default_spec() && !"utc".__is_default_spec());
        assert!(!TimeZone::UTC.__is_default_spec() && !60.__is_default_spec());
    }

    #[test]
    fn time_zone_handle() {
        let fixed = TimeZone::fixed(180).unwrap();
        assert_eq!(fixed.kind(), ZoneKind::Fixed);
        assert_eq!(fixed.kind().as_str(), "fixed");
        assert!(fixed.is_universal() && fixed.is_valid());
        assert_eq!(fixed.iana_name(), "Etc/GMT-3");
        assert_eq!(fixed.iana_name_at(12_345), "Etc/GMT-3");
        assert_eq!(fixed.__fixed(), fixed.as_fixed());
        assert_eq!(TimeZone::system().__fixed(), None);
        assert_eq!(fixed.to_string(), "UTC+3");
        assert_eq!(
            fixed
                .offset_name(0, OffsetNameFormat::Short, &Locale::en_us())
                .unwrap(),
            "UTC+3"
        );
        assert_eq!(fixed, TimeZone::fixed(180).unwrap());
        assert_ne!(fixed, TimeZone::UTC);
        assert_ne!(fixed, TimeZone::system());
        assert_eq!(TimeZone::system(), TimeZone::system());
        assert_eq!("UTC+3".parse::<TimeZone>().unwrap(), fixed);
        assert_eq!(fixed.as_fixed().unwrap().offset_minutes(), 180);
        assert!(fixed.as_iana().is_none());
        assert!(matches!(fixed.repr(), ZoneRepr::Fixed(_)));
        let custom = TimeZone::custom(Arc::new(Step {
            at: 0,
            before: 0,
            after: 3600,
        }));
        assert_eq!(custom.kind(), ZoneKind::Custom("step"));
        assert_eq!(custom.kind().as_str(), "step");
        assert_eq!(custom, custom.clone());
        assert_ne!(custom, fixed);
        assert_eq!(custom.offset(-1), 0.0);
        assert_eq!(custom.offset(0), 60.0);
        assert_eq!(custom.iana_name(), "Step");
        assert_eq!(custom.iana_name_at(0), "Step");
        assert_eq!(custom.__fixed(), None);
    }
}
