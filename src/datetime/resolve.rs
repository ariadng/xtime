// OWNER: WP2
//! Local time to instant: Luxon `fixOffset` plus the disambiguation policy.
#![deny(clippy::arithmetic_side_effects)]

use crate::error::{Error, Result, echo};
use crate::isofmt::{DatePrecision, TimeStyle, write_date, write_time};
use crate::limits::{MAX_LOCAL_MS, MAX_TS};
use crate::math::civil_from_local_ms;
use crate::options::Disambiguation;
use crate::settings::Ctx;
use crate::zone::{LocalResolution, TimeZone, Zone};

/// `local_ms - offset_secs * 1000`, or `InvalidInput` when that leaves `i64`.
fn instant(local_ms: i64, offset_secs: i32) -> Result<i64> {
    i64::from(offset_secs)
        .checked_mul(1000)
        .and_then(|offset_ms| local_ms.checked_sub(offset_ms))
        .ok_or(Error::InvalidInput)
}

/// The instant must be representable (Luxon: "invalid input" otherwise).
fn in_range(ts: i64) -> Result<i64> {
    if (-MAX_TS..=MAX_TS).contains(&ts) {
        Ok(ts)
    } else {
        Err(Error::InvalidInput)
    }
}

/// The local time as ISO 8601 text without offset, for error messages.
fn local_text(local_ms: i64) -> String {
    let c = civil_from_local_ms(local_ms);
    let mut out = String::new();
    write_date(&mut out, c.year, c.month, c.day, true, DatePrecision::Day);
    out.push('T');
    write_time(&mut out, &c, &TimeStyle::DEFAULT);
    out
}

/// Luxon `fixOffset` (R§3.2) in seconds: resolves a wall-clock time with an
/// offset guess. An overlap keeps the guess when it is one of the two valid
/// offsets; a gap moves the time forward by the length of the gap and sets
/// the third element. At most two zone lookups; every offset the zone
/// reports is range-checked. Returns `(ts, offset_seconds, was_hole)` with
/// `ts` inside the representable range.
pub(crate) fn fix_offset(zone: &TimeZone, local_ms: i64, guess: i32) -> Result<(i64, i32, bool)> {
    if !(-MAX_LOCAL_MS..=MAX_LOCAL_MS).contains(&local_ms) {
        return Err(Error::InvalidInput);
    }
    let utc_guess = instant(local_ms, guess)?;
    let o2 = zone.offset_checked(utc_guess)?;
    if o2 == guess {
        return Ok((in_range(utc_guess)?, guess, false));
    }
    let utc_guess = instant(local_ms, o2)?;
    let o3 = zone.offset_checked(utc_guess)?;
    if o2 == o3 {
        return Ok((in_range(utc_guess)?, o2, false));
    }
    // Inconsistent both ways: the local time does not exist.
    let ts = instant(local_ms, o2.min(o3))?;
    Ok((in_range(ts)?, o2.max(o3), true))
}

/// Resolves a wall-clock time in a zone. `guess` is an offset in seconds to
/// prefer when it is valid (Luxon's behaviour in `set`/`plus`), or `None`
/// to let the policy decide. Returns `(ts, offset_seconds, was_hole)`.
///
/// Without a guess: [`Disambiguation::LuxonCompat`] uses the zone's offset
/// at the current time as the guess; the other policies ask the zone for
/// the exact resolution and pick the earlier or later instant of an overlap
/// (or reject it). A gap moves forward unless the policy is `Reject`.
pub(crate) fn resolve_local(
    zone: &TimeZone,
    local_ms: i64,
    guess: Option<i32>,
    policy: Disambiguation,
    ctx: &Ctx,
) -> Result<(i64, i32, bool)> {
    let guess = match guess {
        Some(offset) => Some(offset),
        None if policy == Disambiguation::LuxonCompat => Some(zone.offset_checked(ctx.now())?),
        None => None,
    };
    if let Some(offset) = guess {
        return fix_offset(zone, local_ms, offset);
    }
    match zone.resolve_local_checked(local_ms)? {
        LocalResolution::Unique { ts, offset } => Ok((in_range(ts)?, offset, false)),
        LocalResolution::Ambiguous { earlier, later } => match policy {
            Disambiguation::Later => Ok((in_range(later.0)?, later.1, false)),
            Disambiguation::Reject => Err(Error::AmbiguousTime {
                local: local_text(local_ms),
                zone: echo(&zone.name()),
            }),
            Disambiguation::Earlier | Disambiguation::LuxonCompat => {
                Ok((in_range(earlier.0)?, earlier.1, false))
            }
        },
        LocalResolution::Gap {
            offset_before,
            offset_after,
        } => {
            if policy == Disambiguation::Reject {
                return Err(Error::NonexistentTime {
                    local: local_text(local_ms),
                    zone: echo(&zone.name()),
                });
            }
            // As `fixOffset`: read with the smaller offset, shown with the
            // larger one.
            let ts = instant(local_ms, offset_before.min(offset_after))?;
            Ok((in_range(ts)?, offset_before.max(offset_after), true))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;
    use crate::locale::Locale;
    use crate::options::OffsetNameFormat;
    use crate::settings::{Settings, SettingsOverride, ctx};
    use crate::zone::ZoneKind;
    use std::sync::Arc;

    const HOUR: i64 = 3_600_000;
    // New York 2017: spring forward at 2017-03-12T07:00Z, fall back at
    // 2017-11-05T06:00Z.
    const SPRING: i64 = 1_489_302_000_000;
    const FALL: i64 = 1_509_861_600_000;

    #[derive(Debug)]
    struct NewYork2017;

    impl Zone for NewYork2017 {
        fn kind(&self) -> ZoneKind {
            ZoneKind::Custom("test")
        }
        fn name(&self) -> String {
            "Test/New_York".to_string()
        }
        fn is_universal(&self) -> bool {
            false
        }
        fn offset_seconds(&self, ts: i64) -> i32 {
            if (SPRING..FALL).contains(&ts) {
                -4 * 3600
            } else {
                -5 * 3600
            }
        }
        fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
            None
        }
    }

    #[derive(Debug)]
    struct Nonsense;

    impl Zone for Nonsense {
        fn kind(&self) -> ZoneKind {
            ZoneKind::Custom("nonsense")
        }
        fn name(&self) -> String {
            "Nonsense".to_string()
        }
        fn is_universal(&self) -> bool {
            false
        }
        fn offset_seconds(&self, ts: i64) -> i32 {
            if ts % 2 == 0 { i32::MAX } else { i32::MIN }
        }
        fn offset_name(&self, _: i64, _: OffsetNameFormat, _: &Locale) -> Option<String> {
            None
        }
    }

    fn ny() -> TimeZone {
        TimeZone::custom(Arc::new(NewYork2017))
    }

    #[test]
    fn fix_offset_plain_gap_and_overlap() {
        let zone = ny();
        // 2017-03-12T02:30 local does not exist: moved to 03:30 EDT.
        let local = SPRING - 5 * HOUR + 30 * 60_000;
        for guess in [-18_000, -14_400, 0, 7200] {
            assert_eq!(
                fix_offset(&zone, local, guess).unwrap(),
                (SPRING + 30 * 60_000, -14_400, true),
                "guess {guess}"
            );
        }
        // 2017-11-05T01:30 local occurs twice: the guess wins.
        let local = FALL - 5 * HOUR + 30 * 60_000;
        assert_eq!(
            fix_offset(&zone, local, -14_400).unwrap(),
            (FALL - 30 * 60_000, -14_400, false)
        );
        assert_eq!(
            fix_offset(&zone, local, -18_000).unwrap(),
            (FALL + 30 * 60_000, -18_000, false)
        );
        // An unrelated guess lands on one of the two.
        let (ts, offset, hole) = fix_offset(&zone, local, 0).unwrap();
        assert!(!hole);
        assert_eq!(ts, local - i64::from(offset) * 1000);
        // Plain times.
        assert_eq!(fix_offset(&zone, 0, 0).unwrap(), (5 * HOUR, -18_000, false));
    }

    #[test]
    fn policies() {
        let zone = ny();
        let ctx = ctx();
        let overlap = FALL - 5 * HOUR + 30 * 60_000;
        let earlier = (FALL - 30 * 60_000, -14_400, false);
        let later = (FALL + 30 * 60_000, -18_000, false);
        assert_eq!(
            resolve_local(&zone, overlap, None, Disambiguation::Earlier, &ctx).unwrap(),
            earlier
        );
        assert_eq!(
            resolve_local(&zone, overlap, None, Disambiguation::Later, &ctx).unwrap(),
            later
        );
        let e = resolve_local(&zone, overlap, None, Disambiguation::Reject, &ctx).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::AmbiguousTime);
        assert_eq!(
            e.explanation().unwrap(),
            "the local time 2017-11-05T01:30:00.000 occurs twice in the zone \"Test/New_York\""
        );
        // A guess overrides the policy.
        assert_eq!(
            resolve_local(&zone, overlap, Some(-18_000), Disambiguation::Earlier, &ctx).unwrap(),
            later
        );

        let gap = SPRING - 5 * HOUR + 30 * 60_000;
        let moved = (SPRING + 30 * 60_000, -14_400, true);
        for policy in [
            Disambiguation::Earlier,
            Disambiguation::Later,
            Disambiguation::LuxonCompat,
        ] {
            assert_eq!(
                resolve_local(&zone, gap, None, policy, &ctx).unwrap(),
                moved
            );
        }
        let e = resolve_local(&zone, gap, None, Disambiguation::Reject, &ctx).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::NonexistentTime);
        assert_eq!(
            e.explanation().unwrap(),
            "the local time 2017-03-12T02:30:00.000 does not exist in the zone \"Test/New_York\""
        );
    }

    #[test]
    fn luxon_compat_depends_on_now() {
        let zone = ny();
        let overlap = FALL - 5 * HOUR + 30 * 60_000;
        // "Now" in summer 2017: the daylight offset wins.
        let _guard = Settings::scoped(SettingsOverride::builtin().now(SPRING + 24 * HOUR));
        let (_, offset, _) =
            resolve_local(&zone, overlap, None, Disambiguation::LuxonCompat, &ctx()).unwrap();
        assert_eq!(offset, -14_400);
        drop(_guard);
        // "Now" in winter: the standard offset wins.
        let _guard = Settings::scoped(SettingsOverride::builtin().now(0));
        let (_, offset, _) =
            resolve_local(&zone, overlap, None, Disambiguation::LuxonCompat, &ctx()).unwrap();
        assert_eq!(offset, -18_000);
    }

    #[test]
    fn limits_and_nonsense() {
        let ctx = ctx();
        let utc = TimeZone::UTC;
        assert_eq!(
            resolve_local(&utc, MAX_TS, None, Disambiguation::Earlier, &ctx).unwrap(),
            (MAX_TS, 0, false)
        );
        for local in [
            MAX_TS + 1,
            -MAX_TS - 1,
            MAX_LOCAL_MS + 1,
            i64::MAX,
            i64::MIN,
        ] {
            for guess in [None, Some(0), Some(i32::MAX), Some(i32::MIN)] {
                let r = resolve_local(&utc, local, guess, Disambiguation::Earlier, &ctx);
                assert_eq!(r.unwrap_err().kind(), ErrorKind::InvalidInput);
            }
        }
        // A fixed zone east of UTC reaches the last instant from a local
        // time beyond it.
        let plus_one = TimeZone::fixed(60).unwrap();
        assert_eq!(
            resolve_local(
                &plus_one,
                MAX_TS + HOUR,
                None,
                Disambiguation::Earlier,
                &ctx
            )
            .unwrap(),
            (MAX_TS, 3600, false)
        );
        let bad = TimeZone::custom(Arc::new(Nonsense));
        for guess in [None, Some(0), Some(i32::MAX)] {
            for policy in [
                Disambiguation::Earlier,
                Disambiguation::Later,
                Disambiguation::Reject,
                Disambiguation::LuxonCompat,
            ] {
                let e = resolve_local(&bad, 0, guess, policy, &ctx).unwrap_err();
                assert_eq!(e.kind(), ErrorKind::InvalidZoneOffset);
            }
        }
    }
}
