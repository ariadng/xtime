// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP2
//! `DateTime`: an instant, a zone and a locale configuration.
//!
//! This file holds the struct, the raw constructors, the crate-internal
//! accessors, and the comparison and operator traits. Creation is in
//! `create`, local-time resolution in `resolve`, getters in `fields`,
//! `set`/`plus`/`start_of` and zone changes in `arith`, `diff` and the
//! comparisons in `diff`.

pub(crate) mod arith;
pub(crate) mod create;
pub(crate) mod diff;
pub(crate) mod fields;
pub(crate) mod resolve;

use crate::duration::Duration;
use crate::error::{Error, Result};
use crate::limits::MAX_TS;
use crate::locale::LocaleConfig;
use crate::math::{Civil, WeekDate, civil_from_local_ms, gregorian_to_week, local_ms_from_civil};
use crate::zone::TimeZone;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::time::SystemTime;

/// A moment in time, seen in a time zone and formatted with a locale.
/// Immutable; every "setter" returns a new value.
///
/// `==`, ordering and hashing compare the instant only. Luxon's stricter
/// `equals` (instant, zone and locale) is [`DateTime::equals`].
///
/// ```
/// use xtime::{DateTime, DurationObject, Unit};
/// let dt = DateTime::utc(2017, 1, 31, 9, 30, 0, 0).unwrap();
/// assert_eq!((dt.year(), dt.month(), dt.day(), dt.hour()), (2017, 1, 31, 9));
/// // Calendar math clamps to the end of the month.
/// let next = dt.plus(DurationObject::new().months(1)).unwrap();
/// assert_eq!((next.month(), next.day()), (2, 28));
/// assert_eq!(next.start_of(Unit::Month).unwrap().day(), 1);
/// // The same instant in another zone is equal, but not `equals`.
/// let shifted = dt.to_utc_offset(120).unwrap();
/// assert_eq!(shifted.hour(), 11);
/// assert!(shifted == dt && !shifted.equals(&dt));
/// ```
#[derive(Clone)]
pub struct DateTime {
    /// Epoch milliseconds, within ±8.64e15.
    ts: i64,
    /// The zone.
    zone: TimeZone,
    /// Offset in seconds, valid at `ts`.
    offset: i32,
    /// Cached local fields at `ts + offset`.
    c: Civil,
    /// Locale configuration.
    loc: LocaleConfig,
    /// Created from a local time that does not exist (DST gap).
    was_hole: bool,
}

impl DateTime {
    /// The only raw constructor. Checks `|ts| <= MAX_TS` (`InvalidInput`
    /// otherwise, as Luxon), computes the offset (validated) and the civil
    /// fields.
    pub(crate) fn from_ts(ts: i64, zone: TimeZone, loc: LocaleConfig) -> Result<DateTime> {
        if !(-MAX_TS..=MAX_TS).contains(&ts) {
            return Err(Error::InvalidInput);
        }
        let offset = zone.offset_checked(ts)?;
        Ok(DateTime::from_parts(ts, zone, offset, loc, false))
    }

    /// Assembles a value from an instant and the offset the zone has there.
    /// The caller guarantees `|ts| <= MAX_TS` and an offset that passed
    /// `TimeZone::offset_checked`; both are clamped here so that the local
    /// time stays inside the domain of the calendar functions regardless.
    pub(super) fn from_parts(
        ts: i64,
        zone: TimeZone,
        offset: i32,
        loc: LocaleConfig,
        was_hole: bool,
    ) -> DateTime {
        let ts = ts.clamp(-MAX_TS, MAX_TS);
        let offset = offset.clamp(
            -crate::limits::MAX_OFFSET_SECS,
            crate::limits::MAX_OFFSET_SECS,
        );
        // |ts| <= 8.64e15 and |offset * 1000| < 3.6e8: no overflow, and the
        // sum is within MAX_LOCAL_MS.
        let c = civil_from_local_ms(ts.saturating_add(i64::from(offset).saturating_mul(1000)));
        DateTime {
            ts,
            zone,
            offset,
            c,
            loc,
            was_hole,
        }
    }

    /// A copy at another instant of the same zone, with the offset already
    /// known (from `resolve`). `InvalidInput` outside the representable
    /// range.
    pub(super) fn at(&self, ts: i64, offset: i32, was_hole: bool) -> Result<DateTime> {
        if !(-MAX_TS..=MAX_TS).contains(&ts) {
            return Err(Error::InvalidInput);
        }
        Ok(DateTime::from_parts(
            ts,
            self.zone.clone(),
            offset,
            self.loc.clone(),
            was_hole,
        ))
    }

    /// Epoch milliseconds.
    pub(crate) fn ts(&self) -> i64 {
        self.ts
    }

    /// The cached local fields.
    pub(crate) fn civil(&self) -> &Civil {
        &self.c
    }

    /// The locale configuration.
    pub(crate) fn loc(&self) -> &LocaleConfig {
        &self.loc
    }

    /// The local wall-clock time as milliseconds (as if it were UTC).
    pub(crate) fn local_ms(&self) -> i64 {
        local_ms_from_civil(&self.c)
    }

    /// The week date under the given week rules (ISO: `4, 1`).
    pub(crate) fn week_date(&self, min_days: u8, start_of_week: u8) -> WeekDate {
        gregorian_to_week(
            i64::from(self.c.year),
            self.c.month,
            self.c.day,
            min_days,
            start_of_week,
        )
    }

    /// A copy with another locale configuration.
    pub(crate) fn with_loc(&self, loc: LocaleConfig) -> DateTime {
        DateTime {
            loc,
            ..self.clone()
        }
    }
}

impl PartialEq for DateTime {
    /// Same instant. Zone and locale are not compared.
    fn eq(&self, other: &DateTime) -> bool {
        self.ts == other.ts
    }
}

impl Eq for DateTime {}

impl PartialOrd for DateTime {
    fn partial_cmp(&self, other: &DateTime) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DateTime {
    /// By instant.
    fn cmp(&self, other: &DateTime) -> Ordering {
        self.ts.cmp(&other.ts)
    }
}

impl Hash for DateTime {
    /// The instant only, consistent with `==`.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.ts.hash(state);
    }
}

/// `dt + duration` is [`DateTime::plus`] and so returns a `Result`: the sum
/// can leave the representable range (and, under
/// `Disambiguation::Reject`, land on a local time that is refused). The
/// operator exists for symmetry with `dt - dt`; in code that handles the
/// error, `dt.plus(d)?` reads better than `(dt + d)?`.
impl std::ops::Add<Duration> for DateTime {
    type Output = Result<DateTime>;
    /// [`DateTime::plus`].
    fn add(self, rhs: Duration) -> Result<DateTime> {
        self.plus(rhs)
    }
}

impl std::ops::Add<&Duration> for &DateTime {
    type Output = Result<DateTime>;
    /// [`DateTime::plus`].
    fn add(self, rhs: &Duration) -> Result<DateTime> {
        self.plus(rhs)
    }
}

impl std::ops::Sub<Duration> for DateTime {
    type Output = Result<DateTime>;
    /// [`DateTime::minus`].
    fn sub(self, rhs: Duration) -> Result<DateTime> {
        self.minus(rhs)
    }
}

impl std::ops::Sub<&Duration> for &DateTime {
    type Output = Result<DateTime>;
    /// [`DateTime::minus`].
    fn sub(self, rhs: &Duration) -> Result<DateTime> {
        self.minus(rhs)
    }
}

impl std::ops::Sub<&DateTime> for &DateTime {
    type Output = Duration;
    /// The difference in milliseconds ([`DateTime::diff_millis`]).
    fn sub(self, rhs: &DateTime) -> Duration {
        self.diff_millis(rhs)
    }
}

impl std::ops::Sub<DateTime> for DateTime {
    type Output = Duration;
    /// The difference in milliseconds ([`DateTime::diff_millis`]).
    fn sub(self, rhs: DateTime) -> Duration {
        self.diff_millis(&rhs)
    }
}

impl TryFrom<SystemTime> for DateTime {
    type Error = Error;
    /// [`DateTime::from_system_time`].
    fn try_from(t: SystemTime) -> Result<DateTime> {
        DateTime::from_system_time(t)
    }
}

impl TryFrom<&DateTime> for SystemTime {
    type Error = Error;
    /// [`DateTime::to_system_time`].
    fn try_from(dt: &DateTime) -> Result<SystemTime> {
        dt.to_system_time()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;

    #[test]
    fn epoch_and_accessors() {
        let dt = DateTime::from_parts(0, TimeZone::UTC, 0, LocaleConfig::en_us(), false);
        assert_eq!(dt.ts(), 0);
        assert_eq!(dt.local_ms(), 0);
        assert_eq!(dt.civil().year, 1970);
        assert_eq!(dt.loc().locale.tag(), "en-US");
        let w = dt.week_date(4, 1);
        assert_eq!((w.week_year, w.week_number, w.weekday), (1970, 1, 4));
        let other = dt.with_loc(LocaleConfig::en_us());
        assert_eq!(other, dt);
        assert_eq!(other.cmp(&dt), Ordering::Equal);
        let hash = |d: &DateTime| {
            let mut h = DefaultHasher::new();
            d.hash(&mut h);
            h.finish()
        };
        assert_eq!(hash(&other), hash(&dt));
    }
}

#[cfg(test)]
mod thread_safety {
    fn assert_send_sync<T: Send + Sync + Clone + 'static>() {}

    #[test]
    fn value_types_are_send_sync_clone() {
        assert_send_sync::<crate::DateTime>();
        assert_send_sync::<crate::Duration>();
        assert_send_sync::<crate::Interval>();
        assert_send_sync::<crate::TimeZone>();
        assert_send_sync::<crate::Locale>();
        assert_send_sync::<crate::LocaleData>();
        assert_send_sync::<crate::Error>();
        assert_send_sync::<crate::SettingsOverride>();
        assert_send_sync::<crate::DateTimeOptions>();
        assert_send_sync::<crate::RelativeOptions>();
        assert_send_sync::<crate::TokenParser>();
        assert_send_sync::<crate::Explain>();
        assert_send_sync::<crate::SplitBy>();
    }
}
