// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP1
//! POSIX TZ string parser and evaluator (`EST5EDT,M3.2.0,M11.1.0`).
//!
//! The grammar is parsed in one forward pass over at most
//! [`MAX_TZIF_FOOTER`] bytes. Evaluation uses a fixed number of steps and
//! saturating arithmetic on clamped instants, so no input can overflow,
//! loop or panic.
#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects))]

use super::iana::OffsetInfo;
use crate::error::TzDataError;
use crate::limits::{MAX_TS, MAX_TZIF_FOOTER};
use crate::math::{civil_from_days, days_from_civil, days_in_month, is_leap_year};
use crate::util::cursor::Cursor;

/// Longest abbreviation in a POSIX TZ string, in bytes.
pub(crate) const MAX_ABBR: usize = 16;
/// Shortest abbreviation in a POSIX TZ string, in bytes.
const MIN_ABBR: usize = 3;
/// Largest hour value of a zone offset.
const MAX_OFFSET_HOURS: i64 = 24;
/// Largest hour value of a rule time (RFC 8536 version 3 extension).
const MAX_RULE_HOURS: i64 = 167;
/// Seconds in a day.
const DAY: i64 = 86_400;
/// Instants are clamped to this many seconds on either side of the epoch
/// before any calendar math: a little beyond the largest valid instant, far
/// inside the domain of the `math` functions.
const MAX_SECS: i64 = MAX_TS / 1000 + 400 * DAY;

/// An abbreviation stored inline (ASCII, at most [`MAX_ABBR`] bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Abbr {
    buf: [u8; MAX_ABBR],
    len: u8,
}

impl Abbr {
    fn new(text: &[u8]) -> Option<Abbr> {
        if text.len() < MIN_ABBR || text.len() > MAX_ABBR || !text.is_ascii() {
            return None;
        }
        let mut buf = [0u8; MAX_ABBR];
        for (dst, src) in buf.iter_mut().zip(text) {
            *dst = *src;
        }
        Some(Abbr {
            buf,
            len: u8::try_from(text.len()).ok()?,
        })
    }

    fn as_str(&self) -> &str {
        self.buf
            .get(..usize::from(self.len))
            .and_then(|b| std::str::from_utf8(b).ok())
            .unwrap_or("")
    }
}

/// The day a rule fires on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RuleDate {
    /// `Jn`: day 1 to 365, February 29 is never counted.
    Julian(u16),
    /// `n`: day 0 to 365, February 29 is counted.
    ZeroBased(u16),
    /// `Mm.w.d`: weekday `d` (0 is Sunday) of week `w` (5 is the last) of
    /// month `m`.
    MonthWeekDay { month: u8, week: u8, weekday: u8 },
}

/// One side of the daylight saving rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rule {
    date: RuleDate,
    /// Seconds after local midnight, within ±167:59:59.
    time: i32,
}

/// The daylight saving part of a POSIX TZ rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Dst {
    abbr: Abbr,
    /// Offset east of UTC in seconds while daylight time is in effect.
    utoff: i32,
    start: Rule,
    end: Rule,
}

/// A parsed POSIX TZ rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PosixTz {
    std_abbr: Abbr,
    /// Offset east of UTC in seconds while standard time is in effect.
    std_utoff: i32,
    dst: Option<Dst>,
}

const BAD: TzDataError = TzDataError::Malformed("invalid POSIX TZ string");

/// Parses a POSIX TZ string.
pub(crate) fn parse_posix_tz(s: &[u8]) -> Result<PosixTz, TzDataError> {
    if s.len() > MAX_TZIF_FOOTER {
        return Err(TzDataError::TooLarge);
    }
    if !s.is_ascii() {
        return Err(BAD);
    }
    let mut c = Cursor::from_bytes(s);
    let std_abbr = parse_name(&mut c).ok_or(BAD)?;
    let std_utoff = parse_offset(&mut c).ok_or(BAD)?;
    if c.is_eof() {
        return Ok(PosixTz {
            std_abbr,
            std_utoff,
            dst: None,
        });
    }
    let abbr = parse_name(&mut c).ok_or(BAD)?;
    let utoff = if c.is_eof() || c.peek() == Some(b',') {
        // Both operands are within ±25 hours.
        std_utoff.saturating_add(3600)
    } else {
        parse_offset(&mut c).ok_or(BAD)?
    };
    let (start, end) = if c.is_eof() {
        // The rule POSIX systems assume when none is given.
        (
            Rule {
                date: RuleDate::MonthWeekDay {
                    month: 3,
                    week: 2,
                    weekday: 0,
                },
                time: 7200,
            },
            Rule {
                date: RuleDate::MonthWeekDay {
                    month: 11,
                    week: 1,
                    weekday: 0,
                },
                time: 7200,
            },
        )
    } else {
        if !c.eat(b',') {
            return Err(BAD);
        }
        let start = parse_rule(&mut c).ok_or(BAD)?;
        if !c.eat(b',') {
            return Err(BAD);
        }
        let end = parse_rule(&mut c).ok_or(BAD)?;
        (start, end)
    };
    if !c.is_eof() {
        return Err(BAD);
    }
    Ok(PosixTz {
        std_abbr,
        std_utoff,
        dst: Some(Dst {
            abbr,
            utoff,
            start,
            end,
        }),
    })
}

/// `name = 3+ letters | "<" 3+ of [A-Za-z0-9+-] ">"`.
fn parse_name(c: &mut Cursor<'_>) -> Option<Abbr> {
    // One byte more than the cap is read so an over-long name is seen.
    let limit = MAX_ABBR.saturating_add(1);
    if c.eat(b'<') {
        let text = c.take_while(limit, |b| {
            b.is_ascii_alphanumeric() || b == b'+' || b == b'-'
        });
        if !c.eat(b'>') {
            return None;
        }
        Abbr::new(text)
    } else {
        Abbr::new(c.take_while(limit, |b| b.is_ascii_alphabetic()))
    }
}

/// `h[h[h]][:m[m][:s[s]]]` as seconds; `None` when a field is out of range.
fn parse_hms(c: &mut Cursor<'_>, max_hours: i64) -> Option<i64> {
    let (hours, _) = c.digits_range(1, 3)?;
    if hours > max_hours {
        return None;
    }
    let mut minutes = 0;
    let mut seconds = 0;
    if c.eat(b':') {
        minutes = c.digits_range(1, 2)?.0;
        if c.eat(b':') {
            seconds = c.digits_range(1, 2)?.0;
        }
    }
    if minutes > 59 || seconds > 59 {
        return None;
    }
    // At most 167 * 3600 + 59 * 60 + 59.
    hours
        .checked_mul(3600)?
        .checked_add(minutes.checked_mul(60)?)?
        .checked_add(seconds)
}

/// `+1` or `-1` for an optional sign.
fn parse_sign(c: &mut Cursor<'_>) -> i64 {
    if c.eat(b'-') {
        -1
    } else {
        c.eat(b'+');
        1
    }
}

/// A zone offset, returned in seconds east of UTC (POSIX writes west as
/// positive).
fn parse_offset(c: &mut Cursor<'_>) -> Option<i32> {
    let sign = parse_sign(c);
    let secs = parse_hms(c, MAX_OFFSET_HOURS)?;
    i32::try_from(secs.checked_mul(sign)?.checked_neg()?).ok()
}

/// `date[/time]`.
fn parse_rule(c: &mut Cursor<'_>) -> Option<Rule> {
    let date = if c.eat(b'J') {
        let (n, _) = c.digits_range(1, 3)?;
        if !(1..=365).contains(&n) {
            return None;
        }
        RuleDate::Julian(u16::try_from(n).ok()?)
    } else if c.eat(b'M') {
        let (month, _) = c.digits_range(1, 2)?;
        if !c.eat(b'.') {
            return None;
        }
        let (week, _) = c.digits_range(1, 1)?;
        if !c.eat(b'.') {
            return None;
        }
        let (weekday, _) = c.digits_range(1, 1)?;
        if !(1..=12).contains(&month) || !(1..=5).contains(&week) || !(0..=6).contains(&weekday) {
            return None;
        }
        RuleDate::MonthWeekDay {
            month: u8::try_from(month).ok()?,
            week: u8::try_from(week).ok()?,
            weekday: u8::try_from(weekday).ok()?,
        }
    } else {
        let (n, _) = c.digits_range(1, 3)?;
        if !(0..=365).contains(&n) {
            return None;
        }
        RuleDate::ZeroBased(u16::try_from(n).ok()?)
    };
    let time = if c.eat(b'/') {
        let sign = parse_sign(c);
        let secs = parse_hms(c, MAX_RULE_HOURS)?;
        i32::try_from(secs.checked_mul(sign)?).ok()?
    } else {
        7200
    };
    Some(Rule { date, time })
}

/// Day number (days since 1970-01-01) a rule date falls on in `year`.
///
/// `|year|` is at most about 276 000 here, so every sum is far inside
/// `i64`; saturating operations are used all the same.
fn rule_day(date: RuleDate, year: i64) -> i64 {
    let jan1 = days_from_civil(year, 1, 1);
    match date {
        RuleDate::Julian(n) => {
            let n = i64::from(n);
            let leap_shift = i64::from(is_leap_year(year) && n >= 60);
            jan1.saturating_add(n.saturating_sub(1))
                .saturating_add(leap_shift)
        }
        RuleDate::ZeroBased(n) => jan1.saturating_add(i64::from(n)),
        RuleDate::MonthWeekDay {
            month,
            week,
            weekday,
        } => {
            let first = days_from_civil(year, month, 1);
            // 1970-01-01 was a Thursday (4 when Sunday is 0).
            let first_weekday = first.saturating_add(4).rem_euclid(7);
            let delta = i64::from(weekday)
                .saturating_sub(first_weekday)
                .rem_euclid(7);
            let weeks = i64::from(week).saturating_sub(1);
            let mut day = first
                .saturating_add(delta)
                .saturating_add(weeks.saturating_mul(7));
            let length = days_in_month(year, i64::from(month)).unwrap_or(28);
            // Week 5 means "last": delta + 28 is at most one week too far.
            if day >= first.saturating_add(length) {
                day = day.saturating_sub(7);
            }
            day
        }
    }
}

impl Dst {
    /// The instant daylight time starts in `year`.
    fn start_utc(&self, year: i64, std_utoff: i32) -> i64 {
        rule_day(self.start.date, year)
            .saturating_mul(DAY)
            .saturating_add(i64::from(self.start.time))
            .saturating_sub(i64::from(std_utoff))
    }

    /// The instant daylight time ends in `year`.
    fn end_utc(&self, year: i64) -> i64 {
        rule_day(self.end.date, year)
            .saturating_mul(DAY)
            .saturating_add(i64::from(self.end.time))
            .saturating_sub(i64::from(self.utoff))
    }
}

impl PosixTz {
    /// The civil year of an instant in standard time.
    fn std_year(&self, t: i64) -> i64 {
        let local = t.saturating_add(i64::from(self.std_utoff));
        civil_from_days(local.div_euclid(DAY)).0
    }

    fn std_info(&self) -> OffsetInfo<'_> {
        OffsetInfo {
            utoff: self.std_utoff,
            is_dst: false,
            abbr: self.std_abbr.as_str(),
        }
    }

    /// The offset in effect at an instant under this rule.
    pub(crate) fn offset_at(&self, unix_secs: i64) -> OffsetInfo<'_> {
        let Some(dst) = &self.dst else {
            return self.std_info();
        };
        let t = unix_secs.clamp(-MAX_SECS, MAX_SECS);
        let year = self.std_year(t);
        // Rule times of up to ±167 hours and the offsets themselves can move
        // a transition across a year boundary, so three years are checked.
        for delta in -1i64..=1 {
            let y = year.saturating_add(delta);
            let start = dst.start_utc(y, self.std_utoff);
            let mut end = dst.end_utc(y);
            if end < start {
                // Southern hemisphere: daylight time runs into the next year.
                end = dst.end_utc(y.saturating_add(1));
            }
            if start <= t && t < end {
                return OffsetInfo {
                    utoff: dst.utoff,
                    is_dst: true,
                    abbr: dst.abbr.as_str(),
                };
            }
        }
        self.std_info()
    }

    /// The first instant after `unix_secs` at which the rule switches
    /// between standard and daylight time. `None` without a daylight rule.
    pub(crate) fn next_transition_after(&self, unix_secs: i64) -> Option<i64> {
        let dst = self.dst.as_ref()?;
        let t = unix_secs.clamp(-MAX_SECS, MAX_SECS);
        let year = self.std_year(t);
        let mut best: Option<i64> = None;
        for delta in -1i64..=2 {
            let y = year.saturating_add(delta);
            for candidate in [dst.start_utc(y, self.std_utoff), dst.end_utc(y)] {
                if candidate > t && best.is_none_or(|b| candidate < b) {
                    best = Some(candidate);
                }
            }
        }
        best
    }

    /// The standard-time offset and abbreviation.
    pub(crate) fn standard(&self) -> (i32, &str) {
        (self.std_utoff, self.std_abbr.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tz(s: &str) -> PosixTz {
        parse_posix_tz(s.as_bytes()).unwrap()
    }

    /// Unix seconds of a UTC civil time.
    fn utc(y: i64, mo: u8, d: u8, h: i64, mi: i64) -> i64 {
        days_from_civil(y, mo, d) * DAY + h * 3600 + mi * 60
    }

    #[test]
    fn plain_standard_time() {
        let z = tz("EST5");
        let info = z.offset_at(0);
        assert_eq!(
            (info.utoff, info.is_dst, info.abbr),
            (-18_000, false, "EST")
        );
        assert!(z.dst.is_none());
        assert_eq!(z.next_transition_after(0), None);
        assert_eq!(tz("<+0530>-5:30").offset_at(0).utoff, 19_800);
        assert_eq!(tz("<+0530>-5:30").offset_at(0).abbr, "+0530");
        assert_eq!(tz("UTC0").offset_at(1).utoff, 0);
        assert_eq!(tz("XXX+1:02:03").offset_at(1).utoff, -3723);
    }

    #[test]
    fn northern_rule() {
        let z = tz("EST5EDT,M3.2.0,M11.1.0");
        // 2020-03-08 07:00 UTC and 2020-11-01 06:00 UTC.
        let spring = utc(2020, 3, 8, 7, 0);
        let autumn = utc(2020, 11, 1, 6, 0);
        assert_eq!(z.offset_at(spring - 1).utoff, -18_000);
        assert_eq!(z.offset_at(spring).utoff, -14_400);
        assert_eq!(z.offset_at(spring).abbr, "EDT");
        assert!(z.offset_at(spring).is_dst);
        assert_eq!(z.offset_at(autumn - 1).utoff, -14_400);
        assert_eq!(z.offset_at(autumn).utoff, -18_000);
        assert_eq!(z.next_transition_after(spring - 1), Some(spring));
        assert_eq!(z.next_transition_after(spring), Some(autumn));
        assert_eq!(
            z.next_transition_after(autumn),
            Some(utc(2021, 3, 14, 7, 0))
        );
    }

    #[test]
    fn default_rule_and_default_dst_offset() {
        assert_eq!(tz("EST5EDT"), tz("EST5EDT,M3.2.0/2,M11.1.0/2"));
        assert_eq!(tz("EST5EDT4,M3.2.0,M11.1.0"), tz("EST5EDT,M3.2.0,M11.1.0"));
    }

    #[test]
    fn southern_rule() {
        // Australia/Sydney.
        let z = tz("AEST-10AEDT,M10.1.0,M4.1.0/3");
        assert_eq!(z.offset_at(utc(2020, 1, 15, 0, 0)).utoff, 39_600);
        assert_eq!(z.offset_at(utc(2020, 7, 15, 0, 0)).utoff, 36_000);
        // DST ends 2020-04-05 03:00 AEDT = 2020-04-04 16:00 UTC.
        let end = utc(2020, 4, 4, 16, 0);
        assert_eq!(z.offset_at(end - 1).utoff, 39_600);
        assert_eq!(z.offset_at(end).utoff, 36_000);
        // DST starts 2020-10-04 02:00 AEST = 2020-10-03 16:00 UTC.
        let start = utc(2020, 10, 3, 16, 0);
        assert_eq!(z.offset_at(start - 1).utoff, 36_000);
        assert_eq!(z.offset_at(start).utoff, 39_600);
        // New Year lies inside daylight time.
        assert_eq!(z.offset_at(utc(2020, 12, 31, 23, 59)).utoff, 39_600);
        assert_eq!(z.offset_at(utc(2021, 1, 1, 0, 0)).utoff, 39_600);
    }

    #[test]
    fn half_hour_shift() {
        // Australia/Lord_Howe.
        let z = tz("<+1030>-10:30<+11>-11,M10.1.0,M4.1.0");
        assert_eq!(z.offset_at(utc(2020, 1, 15, 0, 0)).utoff, 39_600);
        assert_eq!(z.offset_at(utc(2020, 7, 15, 0, 0)).utoff, 37_800);
    }

    #[test]
    fn julian_and_zero_based_days() {
        // J60 is always March 1; day 59 (zero-based) is February 29 in a
        // leap year and March 1 otherwise.
        let j = tz("AAA0BBB,J60/0,J300/0");
        assert_eq!(
            j.next_transition_after(utc(2020, 1, 1, 0, 0)),
            Some(utc(2020, 3, 1, 0, 0))
        );
        assert_eq!(
            j.next_transition_after(utc(2021, 1, 1, 0, 0)),
            Some(utc(2021, 3, 1, 0, 0))
        );
        let n = tz("AAA0BBB,59/0,300/0");
        assert_eq!(
            n.next_transition_after(utc(2020, 1, 1, 0, 0)),
            Some(utc(2020, 2, 29, 0, 0))
        );
        assert_eq!(
            n.next_transition_after(utc(2021, 1, 1, 0, 0)),
            Some(utc(2021, 3, 1, 0, 0))
        );
    }

    #[test]
    fn always_daylight() {
        let z = tz("XXX5YYY,0/0,J365/25");
        for t in [
            utc(2019, 12, 31, 23, 59),
            utc(2020, 1, 1, 0, 0),
            utc(2020, 1, 1, 5, 0),
            utc(2020, 6, 1, 0, 0),
            utc(2020, 12, 31, 23, 59),
            utc(2021, 1, 1, 4, 59),
            utc(2021, 1, 1, 5, 0),
        ] {
            let info = z.offset_at(t);
            assert_eq!((info.utoff, info.is_dst), (-14_400, true), "t = {t}");
        }
    }

    #[test]
    fn negative_and_large_rule_times() {
        // America/Nuuk: starts 24:00 before the last Sunday of March minus
        // one hour, in the style of the real footer.
        let z = tz("<-02>2<-01>,M3.5.0/-1,M10.5.0/0");
        // Last Sunday of March 2024 is the 31st; start is the 30th 23:00
        // local standard time (UTC-2) = 2024-03-31 01:00 UTC.
        let start = utc(2024, 3, 31, 1, 0);
        assert_eq!(z.offset_at(start - 1).utoff, -7200);
        assert_eq!(z.offset_at(start).utoff, -3600);
        // A rule time of 167 hours moves the start a week on.
        let far = tz("AAA0BBB,M1.1.0/167,M6.1.0");
        let first_sunday = utc(2023, 1, 1, 0, 0);
        assert_eq!(
            far.next_transition_after(first_sunday),
            Some(first_sunday + 167 * 3600)
        );
        assert!(parse_posix_tz(b"AAA0BBB,M1.1.0/168,M6.1.0").is_err());
        assert!(parse_posix_tz(b"AAA0BBB,M1.1.0/-167:59:59,M6.1.0").is_ok());
    }

    #[test]
    fn last_week_of_month() {
        // Europe/Paris: last Sundays of March and October at 01:00 UTC.
        let z = tz("CET-1CEST,M3.5.0,M10.5.0/3");
        assert_eq!(
            z.next_transition_after(utc(2020, 1, 1, 0, 0)),
            Some(utc(2020, 3, 29, 1, 0))
        );
        assert_eq!(
            z.next_transition_after(utc(2020, 3, 29, 1, 0)),
            Some(utc(2020, 10, 25, 1, 0))
        );
        // 2026: March 29 and October 25.
        assert_eq!(
            z.next_transition_after(utc(2026, 1, 1, 0, 0)),
            Some(utc(2026, 3, 29, 1, 0))
        );
    }

    #[test]
    fn rejects_bad_strings() {
        for bad in [
            "",
            "E",
            "ES5",
            "EST",
            "EST+",
            "EST25",
            "EST5:60",
            "EST5:00:60",
            "EST5EDT,",
            "EST5EDT,M3.2.0",
            "EST5EDT,M3.2.0,",
            "EST5EDT,M13.2.0,M11.1.0",
            "EST5EDT,M0.2.0,M11.1.0",
            "EST5EDT,M3.6.0,M11.1.0",
            "EST5EDT,M3.0.0,M11.1.0",
            "EST5EDT,M3.2.7,M11.1.0",
            "EST5EDT,J0,J300",
            "EST5EDT,J366,J300",
            "EST5EDT,366,300",
            "EST5EDT,M3.2.0,M11.1.0,",
            "EST5EDT,M3.2.0,M11.1.0x",
            "EST5EDT,M3.2.0/,M11.1.0",
            "EST5EDT,M3.2.0/1:,M11.1.0",
            "<+5>-5",
            "<+05-5",
            "<+05!>-5",
            "ABCDEFGHIJKLMNOPQ5",
            "EST5 EDT",
            " EST5",
            "EST5\0",
            ":EST5",
            "EST5EDT4EDT",
            "E\u{301}ST5",
        ] {
            assert!(parse_posix_tz(bad.as_bytes()).is_err(), "{bad:?}");
        }
        let long = format!("EST5{}", "0".repeat(300));
        assert_eq!(parse_posix_tz(long.as_bytes()), Err(TzDataError::TooLarge));
        assert!(parse_posix_tz(&[0xFF, 0xFE, 0x35]).is_err());
    }

    #[test]
    fn extreme_instants_do_not_panic() {
        let z = tz("EST5EDT,M3.2.0,M11.1.0");
        for t in [
            i64::MIN,
            i64::MIN + 1,
            -MAX_SECS,
            0,
            MAX_SECS,
            i64::MAX - 1,
            i64::MAX,
        ] {
            let off = z.offset_at(t).utoff;
            assert!(off == -18_000 || off == -14_400);
            let _ = z.next_transition_after(t);
        }
        // Far future: the rule still applies in the year 200000.
        let july = utc(200_000, 7, 1, 12, 0);
        assert_eq!(z.offset_at(july).utoff, -14_400);
        let january = utc(200_000, 1, 15, 12, 0);
        assert_eq!(z.offset_at(january).utoff, -18_000);
    }

    #[test]
    fn transitions_alternate() {
        // Walking the transitions flips the offset every time.
        for s in [
            "EST5EDT,M3.2.0,M11.1.0",
            "AEST-10AEDT,M10.1.0,M4.1.0/3",
            "<+1030>-10:30<+11>-11,M10.1.0,M4.1.0",
            "IST-1GMT0,M10.5.0,M3.5.0/1",
        ] {
            let z = tz(s);
            let mut t = utc(2000, 1, 1, 0, 0);
            for _ in 0..200 {
                let next = z.next_transition_after(t).unwrap();
                assert!(next > t);
                assert_ne!(
                    z.offset_at(next - 1).utoff,
                    z.offset_at(next).utoff,
                    "{s} at {next}"
                );
                t = next;
            }
        }
    }
}
