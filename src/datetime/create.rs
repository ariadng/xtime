// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP2
//! Creation: `now`, `local`, `utc`, `from_millis`, `from_seconds`,
//! `from_object` and the shared `from_fields` engine (R§3.4).

use super::DateTime;
use super::resolve::resolve_local;
use crate::error::{Error, Result};
use crate::isofmt::write_date_time;
use crate::limits::MAX_TS;
use crate::locale::LocaleConfig;
use crate::math::{
    RawFields, WeekDate, civil_from_local_ms, gregorian_to_week, iso_weekday_to_local,
    local_ms_from_raw, ordinal, validate_gregorian, validate_ordinal, validate_time, validate_week,
    week_to_year_ordinal,
};
use crate::options::{DateTimeOptions, Disambiguation, LeapSecondPolicy, LocaleOptions};
use crate::settings::{Ctx, ctx};
use crate::unit::DateObject;
use crate::util::num::f64_to_i64_trunc;
use crate::zone::{TimeZone, Zone};
use std::time::{SystemTime, UNIX_EPOCH};

/// What a parser hands to the creation engine (Luxon `parseDataToDateTime`
/// plus `fromObject`).
#[derive(Debug, Clone)]
pub(crate) struct ParsedFields {
    /// The parsed fields.
    pub fields: DateObject,
    /// A zone found in the text.
    pub zone: Option<TimeZone>,
    /// The offset guess in seconds (Luxon `specificOffset`).
    pub specific_offset: Option<i32>,
}

/// Everything `from_fields` needs besides the fields.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CreateParams<'a> {
    /// The settings snapshot of the call.
    pub ctx: &'a Ctx,
    /// The caller's options.
    pub opts: &'a DateTimeOptions,
    /// Replaces "now" for defaulted fields (`Interval::from_iso` passes the
    /// start instant).
    pub override_now: Option<i64>,
    /// `"ISO 8601"`, `"RFC 2822"`, `"HTTP"`, `"SQL"` or `"format <fmt>"`,
    /// for error messages.
    #[allow(dead_code)] // read by the parsers (`parse_data_to_date_time`)
    pub format_name: &'a str,
    /// The original text, for error messages.
    #[allow(dead_code)] // read by the parsers (`parse_data_to_date_time`)
    pub input: &'a str,
}

/// The week fields of a `DateObject` after Luxon `usesLocalWeekValues`,
/// with the week rules to read them with.
#[derive(Debug, Clone, Copy)]
pub(super) struct WeekFields {
    pub week_year: Option<i64>,
    pub week_number: Option<i64>,
    pub weekday: Option<i64>,
    /// The fields were given as `local_week_*`.
    pub local: bool,
    pub min_days: u8,
    pub start_of_week: u8,
}

impl WeekFields {
    /// Any of the three fields is present.
    pub(super) fn any(&self) -> bool {
        self.week_year.is_some() || self.week_number.is_some() || self.weekday.is_some()
    }
}

/// Luxon `usesLocalWeekValues` followed by the two conflict checks shared
/// by `fromObject` and `set` (R§3.4 steps 3 and 6).
pub(super) fn week_fields(f: &DateObject, loc: &LocaleConfig) -> Result<WeekFields> {
    let has_local =
        f.local_weekday.is_some() || f.local_week_number.is_some() || f.local_week_year.is_some();
    let has_iso = f.weekday.is_some() || f.week_number.is_some() || f.week_year.is_some();
    let week = if has_local {
        if has_iso {
            return Err(Error::ConflictingSpecification(
                "Cannot mix locale-based week fields with ISO-based week fields",
            ));
        }
        let settings = loc.week_settings();
        WeekFields {
            week_year: f.local_week_year,
            week_number: f.local_week_number,
            weekday: f.local_weekday,
            local: true,
            min_days: settings.minimal_days(),
            start_of_week: settings.first_day(),
        }
    } else {
        WeekFields {
            week_year: f.week_year,
            week_number: f.week_number,
            weekday: f.weekday,
            local: false,
            min_days: 4,
            start_of_week: 1,
        }
    };
    let contains_gregor_md = f.month.is_some() || f.day.is_some();
    let contains_gregor = f.year.is_some() || contains_gregor_md;
    // A week field that is given counts, whatever its value. (Luxon tests
    // truthiness, so its week year 0 and week number 0 pass as "not
    // given" and are then ignored.)
    let definite_week_def = week.week_year.is_some() || week.week_number.is_some();
    if (contains_gregor || f.ordinal.is_some()) && definite_week_def {
        return Err(Error::ConflictingSpecification(
            "Can't mix weekYear/weekNumber units with year/month/day or ordinals",
        ));
    }
    if contains_gregor_md && f.ordinal.is_some() {
        return Err(Error::ConflictingSpecification(
            "Can't mix ordinal dates with month/day",
        ));
    }
    Ok(week)
}

/// Luxon's fill rule (R§3.4 step 9): units before the first given one take
/// the value of "now", units after it take their default.
fn fill<const N: usize>(given: [Option<i64>; N], now: [i64; N], defaults: [i64; N]) -> [i64; N] {
    let mut out = defaults;
    let mut found_first = false;
    for (((slot, given), now), default) in out.iter_mut().zip(given).zip(now).zip(defaults) {
        *slot = match given {
            Some(v) => {
                found_first = true;
                v
            }
            None if found_first => default,
            None => now,
        };
    }
    out
}

/// Luxon `fromObject` with all of R§3.4; used by `from_object` and by every
/// parser.
///
/// The zone is the one found in the text (`p.zone`), else the one of the
/// options, else the default zone. With `p.specific_offset` the local time
/// is resolved with that offset as the guess (Luxon `specificOffset`);
/// otherwise the disambiguation policy of the options decides.
pub(crate) fn from_fields(p: &ParsedFields, cp: &CreateParams<'_>) -> Result<DateTime> {
    let ctx = cp.ctx;
    let zone = match &p.zone {
        Some(zone) => zone.clone(),
        None => cp.opts.resolved_zone(ctx)?,
    };
    let loc = LocaleConfig::from_options(&cp.opts.loc, ctx)?;
    let mut f = p.fields;
    if cp.opts.leap_seconds == LeapSecondPolicy::Clamp && f.second == Some(60) {
        f.second = Some(59);
    }
    let week = week_fields(&f, &loc)?;

    let contains_ordinal = f.ordinal.is_some();
    let contains_gregor = f.year.is_some() || f.month.is_some() || f.day.is_some();
    let definite_week_def = week.week_year.is_some() || week.week_number.is_some();
    let use_week_data = definite_week_def || (week.weekday.is_some() && !contains_gregor);

    let policy = cp.opts.resolved_disambiguation(ctx);
    // "Now" fills the units before the first given one, and under
    // `LuxonCompat` its offset is the guess for the local time. When the
    // largest unit of the reading is given and no such guess is needed,
    // nothing depends on the current time, and the clock (which may be
    // user code) is not called at all.
    let leading_given = if use_week_data {
        week.week_year.is_some()
    } else {
        f.year.is_some()
    };
    let needs_guess = p.specific_offset.is_none() && policy == Disambiguation::LuxonCompat;
    // The offset of a universal zone is the same at every instant.
    let needs_now = !leading_given || (needs_guess && !zone.is_universal());
    let ts_now = match cp.override_now {
        Some(ts) => ts.clamp(-MAX_TS, MAX_TS),
        None if needs_now => ctx.now(),
        None => 0,
    };
    let offset_provis = match p.specific_offset {
        Some(offset) => offset,
        None if needs_now || needs_guess => zone.offset_checked(ts_now)?,
        None => 0,
    };
    let guess = match p.specific_offset {
        Some(offset) => Some(offset),
        None if policy == Disambiguation::LuxonCompat => Some(offset_provis),
        None => None,
    };
    // |ts_now| <= MAX_TS and |offset * 1000| < 2.2e12: no overflow; the
    // calendar function clamps what lies beyond its domain.
    let now =
        civil_from_local_ms(ts_now.saturating_add(i64::from(offset_provis).saturating_mul(1000)));
    let now_h = i64::from(now.hour);
    let now_mi = i64::from(now.minute);
    let now_s = i64::from(now.second);
    let now_ms = i64::from(now.millisecond);

    // Fill, validate and convert to (year, month, day), where the day may
    // be an ordinal with month 1 (`local_ms_from_raw` rolls it over).
    let (year, month, day, time) = if use_week_data {
        let now_week = gregorian_to_week(
            i64::from(now.year),
            now.month,
            now.day,
            week.min_days,
            week.start_of_week,
        );
        let [wy, wn, wd, h, mi, s, ms] = fill(
            [
                week.week_year,
                week.week_number,
                week.weekday,
                f.hour,
                f.minute,
                f.second,
                f.millisecond,
            ],
            [
                now_week.week_year,
                now_week.week_number,
                now_week.weekday,
                now_h,
                now_mi,
                now_s,
                now_ms,
            ],
            [0, 1, 1, 0, 0, 0, 0],
        );
        let w = WeekDate {
            week_year: wy,
            week_number: wn,
            weekday: wd,
        };
        validate_week(&w, week.min_days, week.start_of_week)?;
        validate_time(h, mi, s, ms)?;
        let (year, ord) = week_to_year_ordinal(&w, week.min_days, week.start_of_week)
            .ok_or(Error::InvalidInput)?;
        (year, 1, ord, [h, mi, s, ms])
    } else if contains_ordinal {
        let now_ordinal = i64::from(ordinal(i64::from(now.year), now.month, now.day));
        let [year, ord, h, mi, s, ms] = fill(
            [f.year, f.ordinal, f.hour, f.minute, f.second, f.millisecond],
            [
                i64::from(now.year),
                now_ordinal,
                now_h,
                now_mi,
                now_s,
                now_ms,
            ],
            [0, 1, 0, 0, 0, 0],
        );
        validate_ordinal(year, ord)?;
        validate_time(h, mi, s, ms)?;
        (year, 1, ord, [h, mi, s, ms])
    } else {
        let [year, month, day, h, mi, s, ms] = fill(
            [
                f.year,
                f.month,
                f.day,
                f.hour,
                f.minute,
                f.second,
                f.millisecond,
            ],
            [
                i64::from(now.year),
                i64::from(now.month),
                i64::from(now.day),
                now_h,
                now_mi,
                now_s,
                now_ms,
            ],
            [0, 1, 1, 0, 0, 0, 0],
        );
        validate_gregorian(year, month, day)?;
        validate_time(h, mi, s, ms)?;
        (year, month, day, [h, mi, s, ms])
    };
    // A weekday of 0 is not "no weekday" (Luxon tests truthiness and
    // ignores it). The check comes after the validators above, in Luxon's
    // order: a bad day, week number or time is reported first. In a week
    // date `validate_week` has checked the weekday already; next to a
    // calendar date any other value that is not the weekday of that date,
    // in range or not, is "mismatched weekday" below, as in Luxon.
    if !use_week_data && week.weekday == Some(0) {
        return Err(Error::out_of_range("weekday", 0));
    }
    let [hour, minute, second, millisecond] = time;
    let local_ms = local_ms_from_raw(&RawFields {
        year,
        month,
        day,
        hour,
        minute,
        second,
        millisecond,
    })
    .ok_or(Error::InvalidInput)?;
    let (ts, offset, was_hole) = resolve_local(&zone, local_ms, guess, policy, ctx)?;
    let universal = zone.is_universal();
    let inst = DateTime::from_parts(ts, zone, offset, loc, was_hole);

    // A weekday next to a calendar date or an ordinal with a year only
    // validates. (Luxon compares a locale weekday with the ISO weekday here
    // and so always reports a mismatch; xtime compares like with like.)
    if let Some(weekday) = week.weekday {
        if contains_gregor && !use_week_data {
            let actual = if week.local {
                iso_weekday_to_local(inst.weekday(), week.start_of_week)
            } else {
                inst.weekday()
            };
            if weekday != i64::from(actual) {
                let mut date = String::new();
                write_date_time(&mut date, &inst.c, inst.offset, universal);
                return Err(Error::MismatchedWeekday { weekday, date });
            }
        }
    }
    Ok(inst)
}

/// Luxon `quickDT`: the engine of `local` and `utc`. Only calendar and
/// clock fields are accepted; an empty object is "now".
fn quick(
    fields: &DateObject,
    zone: TimeZone,
    loc: LocaleConfig,
    policy: Disambiguation,
    ctx: &Ctx,
) -> Result<DateTime> {
    let has_week_or_ordinal = fields.ordinal.is_some()
        || fields.week_year.is_some()
        || fields.week_number.is_some()
        || fields.weekday.is_some()
        || fields.local_week_year.is_some()
        || fields.local_week_number.is_some()
        || fields.local_weekday.is_some();
    if has_week_or_ordinal {
        return Err(Error::InvalidArgument(
            "local and utc accept only year, month, day, hour, minute, second and millisecond"
                .to_string(),
        ));
    }
    let Some(year) = fields.year else {
        if fields.is_empty() {
            return DateTime::from_ts(ctx.now(), zone, loc);
        }
        return Err(Error::InvalidArgument(
            "local and utc need a year when any other field is given".to_string(),
        ));
    };
    let month = fields.month.unwrap_or(1);
    let day = fields.day.unwrap_or(1);
    let hour = fields.hour.unwrap_or(0);
    let minute = fields.minute.unwrap_or(0);
    let second = fields.second.unwrap_or(0);
    let millisecond = fields.millisecond.unwrap_or(0);
    validate_gregorian(year, month, day)?;
    validate_time(hour, minute, second, millisecond)?;
    let local_ms = local_ms_from_raw(&RawFields {
        year,
        month,
        day,
        hour,
        minute,
        second,
        millisecond,
    })
    .ok_or(Error::InvalidInput)?;
    let (ts, offset, was_hole) = resolve_local(&zone, local_ms, None, policy, ctx)?;
    Ok(DateTime::from_parts(ts, zone, offset, loc, was_hole))
}

fn ymd_hms(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> DateObject {
    DateObject::ymd(i64::from(y), i64::from(mo), i64::from(d))
        .hms(i64::from(h), i64::from(mi), i64::from(s))
        .millisecond(i64::from(ms))
}

/// The instant `ts` in the zone, or in UTC when the zone reports an
/// unusable offset (only a faulty custom zone can). `ts` is clamped to the
/// representable range.
fn at_or_utc(ts: i64, zone: TimeZone, loc: LocaleConfig) -> DateTime {
    let ts = ts.clamp(-MAX_TS, MAX_TS);
    match zone.offset_checked(ts) {
        Ok(offset) => DateTime::from_parts(ts, zone, offset, loc, false),
        Err(_) => DateTime::from_parts(ts, TimeZone::UTC, 0, loc, false),
    }
}

impl DateTime {
    /// [`DateTime::now`] against an explicit settings snapshot.
    pub(super) fn now_in(ctx: &Ctx) -> DateTime {
        let loc = LocaleConfig::from_ctx(ctx);
        at_or_utc(ctx.now(), ctx.default_zone.clone(), loc)
    }

    /// Luxon `DateTime.now()`: the current instant in the default zone.
    ///
    /// A custom default zone that reports an out-of-range offset is
    /// replaced by UTC.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(
    ///     SettingsOverride::builtin().now(1_594_816_496_789).zone("utc").unwrap(),
    /// );
    /// let now = DateTime::now();
    /// assert_eq!(now.to_millis(), 1_594_816_496_789);
    /// assert_eq!((now.year(), now.month(), now.day(), now.hour()), (2020, 7, 15, 12));
    /// ```
    pub fn now() -> DateTime {
        DateTime::now_in(&ctx())
    }

    /// The current instant in UTC (extension).
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().now(86_400_000));
    /// let now = DateTime::utc_now();
    /// assert_eq!((now.year(), now.month(), now.day()), (1970, 1, 2));
    /// assert_eq!(now.zone_name(), "UTC");
    /// ```
    pub fn utc_now() -> DateTime {
        let ctx = ctx();
        let loc = LocaleConfig::from_ctx(&ctx);
        at_or_utc(ctx.now(), TimeZone::UTC, loc)
    }

    /// Luxon `DateTime.local(...)`: a local time in the default zone.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("UTC+2").unwrap());
    /// let dt = DateTime::local(2017, 5, 25, 9, 10, 11, 12).unwrap();
    /// assert_eq!((dt.hour(), dt.offset()), (9, 120));
    /// let e = DateTime::local(2017, 2, 30, 0, 0, 0, 0).unwrap_err();
    /// assert_eq!(e.reason(), "unit out of range");
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn local(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> Result<DateTime> {
        DateTime::local_with(ymd_hms(y, mo, d, h, mi, s, ms), &DateTimeOptions::default())
    }

    /// Midnight of a calendar date in the default zone (extension).
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// let dt = DateTime::local_ymd(2017, 5, 25).unwrap();
    /// assert_eq!(dt.to_millis(), 1_495_670_400_000);
    /// ```
    pub fn local_ymd(y: i32, mo: u8, d: u8) -> Result<DateTime> {
        DateTime::local(y, mo, d, 0, 0, 0, 0)
    }

    /// Luxon `DateTime.local(..., opts)`: missing lower units take their
    /// minimum. An empty object is the current instant. A missing year next
    /// to other fields, and week or ordinal fields, are `InvalidArgument`
    /// (use [`DateTime::from_object_with`] for those).
    ///
    /// A local time inside a DST overlap resolves by the disambiguation
    /// policy of the options (the earlier instant by default); a local time
    /// inside a DST gap moves forward by the length of the gap.
    ///
    /// ```
    /// use xtime::{DateObject, DateTime, DateTimeOptions};
    /// let opts = DateTimeOptions::new().zone("UTC-5");
    /// let dt = DateTime::local_with(DateObject::new().year(2017).day(5), &opts).unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day(), dt.hour()), (2017, 1, 5, 0));
    /// assert_eq!(dt.offset(), -300);
    /// let bogus = DateTimeOptions::new().zone("bogus");
    /// assert!(DateTime::local_with(DateObject::new().year(2017), &bogus).is_err());
    /// ```
    pub fn local_with(fields: DateObject, opts: &DateTimeOptions) -> Result<DateTime> {
        let ctx = ctx();
        let zone = opts.resolved_zone(&ctx)?;
        let loc = LocaleConfig::from_options(&opts.loc, &ctx)?;
        let policy = opts.resolved_disambiguation(&ctx);
        quick(&fields, zone, loc, policy, &ctx)
    }

    /// Luxon `DateTime.utc(...)`: a time in UTC.
    ///
    /// ```
    /// use xtime::DateTime;
    /// let dt = DateTime::utc(2017, 5, 25, 9, 10, 11, 12).unwrap();
    /// assert_eq!(dt.to_millis(), 1_495_703_411_012);
    /// let e = DateTime::utc(2017, 13, 1, 0, 0, 0, 0).unwrap_err();
    /// assert_eq!(
    ///     e.explanation().unwrap(),
    ///     "you specified 13 (of type number) as a month, which is invalid"
    /// );
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn utc(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> Result<DateTime> {
        DateTime::utc_with(ymd_hms(y, mo, d, h, mi, s, ms), &LocaleOptions::default())
    }

    /// Midnight UTC of a calendar date (extension).
    ///
    /// ```
    /// assert_eq!(xtime::DateTime::utc_ymd(1970, 1, 2).unwrap().to_millis(), 86_400_000);
    /// ```
    pub fn utc_ymd(y: i32, mo: u8, d: u8) -> Result<DateTime> {
        DateTime::utc(y, mo, d, 0, 0, 0, 0)
    }

    /// Luxon `DateTime.utc(..., opts)`. Fields follow the rules of
    /// [`DateTime::local_with`].
    ///
    /// ```
    /// use xtime::{DateObject, DateTime, LocaleOptions};
    /// let dt = DateTime::utc_with(
    ///     DateObject::new().year(2017).month(5),
    ///     &LocaleOptions::new().locale("en-GB"),
    /// )
    /// .unwrap();
    /// assert_eq!((dt.month(), dt.day(), dt.locale()), (5, 1, "en-GB"));
    /// ```
    pub fn utc_with(fields: DateObject, opts: &LocaleOptions) -> Result<DateTime> {
        let ctx = ctx();
        let loc = LocaleConfig::from_options(opts, &ctx)?;
        quick(&fields, TimeZone::UTC, loc, Disambiguation::Earlier, &ctx)
    }

    /// Luxon `DateTime.fromMillis`: an instant from epoch milliseconds, in
    /// the default zone. Outside ±8.64e15 gives `TimestampOutOfRange`.
    ///
    /// An instant is a whole number of milliseconds. Luxon's timestamp is a
    /// JavaScript number and can carry a fraction (`fromMillis(1000.5)`);
    /// here the argument is an integer, so there is none to keep
    /// (`docs/plan/deviations.md`, row M-1).
    ///
    /// ```
    /// use xtime::{DateTime, ErrorKind, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// let max = DateTime::from_millis(8_640_000_000_000_000).unwrap();
    /// assert_eq!((max.year(), max.month(), max.day()), (275_760, 9, 13));
    /// let e = DateTime::from_millis(8_640_000_000_000_001).unwrap_err();
    /// assert_eq!(e.kind(), ErrorKind::TimestampOutOfRange);
    /// ```
    pub fn from_millis(ms: i64) -> Result<DateTime> {
        DateTime::from_millis_with(ms, &DateTimeOptions::default())
    }

    /// [`DateTime::from_millis`] with options.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let dt = DateTime::from_millis_with(0, &DateTimeOptions::new().zone("UTC+5:30")).unwrap();
    /// assert_eq!((dt.hour(), dt.minute()), (5, 30));
    /// ```
    pub fn from_millis_with(ms: i64, opts: &DateTimeOptions) -> Result<DateTime> {
        if !(-MAX_TS..=MAX_TS).contains(&ms) {
            return Err(Error::TimestampOutOfRange);
        }
        let ctx = ctx();
        let zone = opts.resolved_zone(&ctx)?;
        let loc = LocaleConfig::from_options(&opts.loc, &ctx)?;
        DateTime::from_ts(ms, zone, loc)
    }

    /// Luxon `DateTime.fromSeconds`: an instant from epoch seconds. NaN,
    /// infinities and values outside the representable range give
    /// `InvalidInput`.
    ///
    /// An instant is a whole number of milliseconds: what is left below a
    /// millisecond is cut off toward zero, so `from_seconds(1.0005)` is
    /// 1000 ms where Luxon keeps 1000.5 (`docs/plan/deviations.md`, row
    /// M-1).
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().zone("utc").unwrap());
    /// assert_eq!(DateTime::from_seconds(1.5).unwrap().to_millis(), 1500);
    /// assert_eq!(DateTime::from_seconds(1.0005).unwrap().to_millis(), 1000);
    /// assert!(DateTime::from_seconds(f64::NAN).is_err());
    /// assert!(DateTime::from_seconds(1e20).is_err());
    /// ```
    pub fn from_seconds(s: f64) -> Result<DateTime> {
        DateTime::from_seconds_with(s, &DateTimeOptions::default())
    }

    /// [`DateTime::from_seconds`] with options.
    ///
    /// ```
    /// use xtime::{DateTime, DateTimeOptions};
    /// let dt = DateTime::from_seconds_with(-0.5, &DateTimeOptions::new().zone("utc")).unwrap();
    /// assert_eq!(dt.to_millis(), -500);
    /// ```
    pub fn from_seconds_with(s: f64, opts: &DateTimeOptions) -> Result<DateTime> {
        // A non-finite product is rejected by the conversion.
        let ms = f64_to_i64_trunc(s * 1000.0).ok_or(Error::InvalidInput)?;
        let ctx = ctx();
        let zone = opts.resolved_zone(&ctx)?;
        let loc = LocaleConfig::from_options(&opts.loc, &ctx)?;
        DateTime::from_ts(ms, zone, loc)
    }

    /// Luxon `DateTime.fromJSDate`, for `std::time::SystemTime`. A time
    /// outside the representable range gives `InvalidInput`.
    ///
    /// A `SystemTime` has nanoseconds; the millisecond is the one the
    /// instant lies in, before the epoch too: the value is floored, never
    /// rounded toward the epoch. One nanosecond before the epoch is
    /// millisecond −1, like `to_unix_integer` floors seconds.
    ///
    /// On Windows a `SystemTime` counts in steps of 100 nanoseconds: a
    /// shorter distance is dropped when the `SystemTime` is made, before
    /// xtime sees it. The example uses 100 nanoseconds and so holds on
    /// every platform.
    ///
    /// ```
    /// use std::time::{Duration, UNIX_EPOCH};
    /// use xtime::DateTime;
    /// let dt = DateTime::from_system_time(UNIX_EPOCH + Duration::from_millis(1500)).unwrap();
    /// assert_eq!(dt.to_millis(), 1500);
    /// let dt = DateTime::from_system_time(UNIX_EPOCH - Duration::from_millis(1500)).unwrap();
    /// assert_eq!(dt.to_millis(), -1500);
    /// let dt = DateTime::from_system_time(UNIX_EPOCH - Duration::from_nanos(100)).unwrap();
    /// assert_eq!(dt.to_millis(), -1);
    /// ```
    pub fn from_system_time(t: SystemTime) -> Result<DateTime> {
        DateTime::from_system_time_with(t, &DateTimeOptions::default())
    }

    /// [`DateTime::from_system_time`] with options.
    ///
    /// ```
    /// use std::time::UNIX_EPOCH;
    /// use xtime::{DateTime, DateTimeOptions};
    /// let dt = DateTime::from_system_time_with(UNIX_EPOCH, &DateTimeOptions::new().zone("UTC+1")).unwrap();
    /// assert_eq!(dt.hour(), 1);
    /// ```
    pub fn from_system_time_with(t: SystemTime, opts: &DateTimeOptions) -> Result<DateTime> {
        let ms = match t.duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_millis()).ok(),
            // Floor: a part of a millisecond before the epoch belongs to
            // the millisecond below.
            Err(before) => i64::try_from(before.duration().as_nanos().div_ceil(1_000_000))
                .ok()
                .and_then(i64::checked_neg),
        }
        .ok_or(Error::InvalidInput)?;
        let ctx = ctx();
        let zone = opts.resolved_zone(&ctx)?;
        let loc = LocaleConfig::from_options(&opts.loc, &ctx)?;
        DateTime::from_ts(ms, zone, loc)
    }

    /// Luxon `DateTime.fromObject`: calendar, ordinal, ISO week or locale
    /// week fields; missing leading fields default from "now", missing
    /// trailing fields to their minimum.
    ///
    /// ```
    /// use xtime::{DateObject, DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(
    ///     SettingsOverride::builtin().now(1_594_816_496_789).zone("utc").unwrap(),
    /// );
    /// // "Now" is 2020-07-15T12:34:56.789Z.
    /// let dt = DateTime::from_object(DateObject::new().day(3)).unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day(), dt.hour()), (2020, 7, 3, 0));
    /// let dt = DateTime::from_object(DateObject::new().week_year(2016).week_number(2).weekday(3)).unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day()), (2016, 1, 13));
    /// let dt = DateTime::from_object(DateObject::new().year(2016).ordinal(200)).unwrap();
    /// assert_eq!((dt.month(), dt.day()), (7, 18));
    /// let e = DateTime::from_object(DateObject::new().month(6).day(400)).unwrap_err();
    /// assert_eq!(
    ///     e.explanation().unwrap(),
    ///     "you specified 400 (of type number) as a day, which is invalid"
    /// );
    /// ```
    pub fn from_object(obj: DateObject) -> Result<DateTime> {
        DateTime::from_object_with(obj, &DateTimeOptions::default())
    }

    /// [`DateTime::from_object`] with options (zone, locale, numbering
    /// system, output calendar, week settings, disambiguation).
    ///
    /// ```
    /// use xtime::{DateObject, DateTime, DateTimeOptions};
    /// let opts = DateTimeOptions::new().zone("UTC+9").locale("en-US");
    /// let dt = DateTime::from_object_with(DateObject::ymd(2017, 5, 15).hour(23), &opts).unwrap();
    /// assert_eq!((dt.hour(), dt.offset()), (23, 540));
    /// // Locale week fields: the first day of the first week of 2022 in the US.
    /// let week = DateObject::new().local_week_year(2022).local_week_number(1).local_weekday(1);
    /// let dt = DateTime::from_object_with(week, &opts).unwrap();
    /// assert_eq!((dt.year(), dt.month(), dt.day()), (2021, 12, 26));
    /// ```
    pub fn from_object_with(obj: DateObject, opts: &DateTimeOptions) -> Result<DateTime> {
        let ctx = ctx();
        from_fields(
            &ParsedFields {
                fields: obj,
                zone: None,
                specific_offset: None,
            },
            &CreateParams {
                ctx: &ctx,
                opts,
                override_now: None,
                format_name: "",
                input: "",
            },
        )
    }

    /// Luxon `DateTime.resetCache`: empties the zone cache.
    ///
    /// ```no_run
    /// xtime::DateTime::reset_cache();
    /// ```
    pub fn reset_cache() {
        crate::settings::Settings::reset_caches();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;
    use crate::settings::{Settings, SettingsOverride};

    fn run(
        p: &ParsedFields,
        opts: &DateTimeOptions,
        override_now: Option<i64>,
    ) -> Result<DateTime> {
        let ctx = ctx();
        from_fields(
            p,
            &CreateParams {
                ctx: &ctx,
                opts,
                override_now,
                format_name: "ISO 8601",
                input: "",
            },
        )
    }

    #[test]
    fn parsed_zone_offset_guess_and_override_now() {
        // "Now" is 2020-07-15T12:34:56.789Z.
        let _guard = Settings::scoped(
            SettingsOverride::builtin()
                .now(1_594_816_496_789)
                .zone("utc")
                .unwrap(),
        );
        let opts = DateTimeOptions::new().zone("UTC+1");
        // The zone found in the text wins over the zone of the options.
        let p = ParsedFields {
            fields: DateObject::ymd(2017, 5, 15).hour(9),
            zone: Some(TimeZone::fixed(-540).unwrap()),
            specific_offset: None,
        };
        let dt = run(&p, &opts, None).unwrap();
        assert_eq!((dt.hour(), dt.offset()), (9, -540));
        assert_eq!(dt.to_millis(), 1_494_871_200_000);
        // … even when the zone of the options is unusable.
        let bad = DateTimeOptions::new().zone("not a zone");
        assert!(run(&p, &bad, None).is_ok());
        let no_zone = ParsedFields {
            zone: None,
            ..p.clone()
        };
        assert!(run(&no_zone, &bad, None).is_err());
        assert_eq!(run(&no_zone, &opts, None).unwrap().offset(), 60);

        // Missing leading fields come from the overridden "now", read with
        // the provisional offset.
        let time_only = ParsedFields {
            fields: DateObject::new().hour(1),
            zone: None,
            specific_offset: None,
        };
        let dt = run(&time_only, &opts, Some(0)).unwrap();
        assert_eq!(
            (dt.year(), dt.month(), dt.day(), dt.hour()),
            (1970, 1, 1, 1)
        );
        let dt = run(&time_only, &opts, Some(-1)).unwrap();
        assert_eq!((dt.year(), dt.month(), dt.day()), (1970, 1, 1));
        let dt = run(&time_only, &opts, Some(-3_600_001)).unwrap();
        assert_eq!((dt.year(), dt.month(), dt.day()), (1969, 12, 31));
        for now in [i64::MIN, i64::MAX] {
            let _ = run(&time_only, &opts, Some(now));
        }
        // A specific offset is the guess, and also dates "now".
        let with_offset = ParsedFields {
            fields: DateObject::new().hour(23),
            zone: None,
            specific_offset: Some(-12 * 3600),
        };
        let dt = run(&with_offset, &opts, Some(0)).unwrap();
        assert_eq!(
            (dt.year(), dt.month(), dt.day(), dt.hour()),
            (1969, 12, 31, 23)
        );
        assert_eq!(dt.offset(), 60);
        for offset in [i32::MIN, i32::MAX] {
            let wild = ParsedFields {
                specific_offset: Some(offset),
                ..with_offset.clone()
            };
            let dt = run(&wild, &opts, None).unwrap();
            assert_eq!(dt.offset(), 60);
        }
    }

    #[test]
    fn fill_rule() {
        assert_eq!(fill([None, Some(5), None], [1, 2, 3], [7, 8, 9]), [1, 5, 9]);
        assert_eq!(fill([None, None], [1, 2], [7, 8]), [1, 2]);
        assert_eq!(fill([Some(4), None], [1, 2], [7, 8]), [4, 8]);
    }

    #[test]
    fn from_ts_checks_the_range() {
        let loc = LocaleConfig::en_us();
        assert!(DateTime::from_ts(MAX_TS, TimeZone::UTC, loc.clone()).is_ok());
        for ts in [MAX_TS + 1, -MAX_TS - 1, i64::MAX, i64::MIN] {
            let e = DateTime::from_ts(ts, TimeZone::UTC, loc.clone()).unwrap_err();
            assert_eq!(e.kind(), ErrorKind::InvalidInput);
        }
    }
}
