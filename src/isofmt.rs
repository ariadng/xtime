// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Pure ISO 8601 writers for dates, times and offsets (R§5.12).
//!
//! Each function appends to a `String` and cannot fail. They sit below the
//! `DateTime` layer so that `Duration::to_iso_time` and error messages can
//! use them without depending on `DateTime`.

use crate::math::Civil;
use crate::options::OffsetStyle;
use crate::util::num::pad_int;

const LATN: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

/// How much of a date [`write_date`] prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DatePrecision {
    /// `2016`
    Year,
    /// `2016-05`
    Month,
    /// `2016-05-25`
    Day,
}

/// How much of a time [`write_time`] prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimePrecision {
    /// `09`
    Hour,
    /// `09:08`
    Minute,
    /// `09:08:07`
    Second,
    /// `09:08:07.006`
    Millisecond,
}

/// Options of [`write_time`] (the time-related part of Luxon's `toISOTime`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TimeStyle {
    /// `:` separators.
    pub extended: bool,
    /// Drop the seconds when seconds and milliseconds are both zero.
    pub suppress_seconds: bool,
    /// Drop the milliseconds when they are zero.
    pub suppress_milliseconds: bool,
    /// Smallest field printed.
    pub precision: TimePrecision,
}

impl TimeStyle {
    /// Luxon's defaults: extended, nothing suppressed, millisecond precision.
    pub(crate) const DEFAULT: TimeStyle = TimeStyle {
        extended: true,
        suppress_seconds: false,
        suppress_milliseconds: false,
        precision: TimePrecision::Millisecond,
    };
}

/// Luxon `toISODate`: years outside 0..=9999 are written with six digits and
/// a sign (`+010000`, `-000001`).
pub(crate) fn write_date(
    out: &mut String,
    year: i32,
    month: u8,
    day: u8,
    extended: bool,
    precision: DatePrecision,
) {
    let long = !(0..=9999).contains(&year);
    if long && year >= 0 {
        out.push('+');
    }
    pad_int(out, i64::from(year), if long { 6 } else { 4 }, &LATN);
    if precision == DatePrecision::Year {
        return;
    }
    if extended {
        out.push('-');
    }
    pad_int(out, i64::from(month), 2, &LATN);
    if precision == DatePrecision::Month {
        return;
    }
    if extended {
        out.push('-');
    }
    pad_int(out, i64::from(day), 2, &LATN);
}

/// The body of Luxon `toISOTime`, without prefix and without offset.
pub(crate) fn write_time(out: &mut String, c: &Civil, o: &TimeStyle) {
    let show_seconds = !o.suppress_seconds || c.millisecond != 0 || c.second != 0;
    pad_int(out, i64::from(c.hour), 2, &LATN);
    if o.precision == TimePrecision::Hour {
        return;
    }
    if o.extended {
        out.push(':');
    }
    pad_int(out, i64::from(c.minute), 2, &LATN);
    if o.precision == TimePrecision::Minute {
        return;
    }
    if show_seconds {
        if o.extended {
            out.push(':');
        }
        pad_int(out, i64::from(c.second), 2, &LATN);
    }
    if o.precision == TimePrecision::Second {
        return;
    }
    if show_seconds && (!o.suppress_milliseconds || c.millisecond != 0) {
        out.push('.');
        pad_int(out, i64::from(c.millisecond), 3, &LATN);
    }
}

/// Luxon `formatOffset`: `+5` / `+5:30` (narrow), `+05:30` (short),
/// `+0530` (techie). Seconds are truncated; narrow minutes are not padded,
/// exactly as Luxon prints them (`+0:17`, `+5:7`).
pub(crate) fn write_offset(out: &mut String, offset_secs: i32, style: OffsetStyle) {
    let total_minutes = offset_secs.unsigned_abs() / 60;
    let hours = i64::from(total_minutes / 60);
    let minutes = i64::from(total_minutes % 60);
    out.push(if offset_secs >= 0 { '+' } else { '-' });
    match style {
        OffsetStyle::Short => {
            pad_int(out, hours, 2, &LATN);
            out.push(':');
            pad_int(out, minutes, 2, &LATN);
        }
        OffsetStyle::Narrow => {
            pad_int(out, hours, 1, &LATN);
            if minutes > 0 {
                out.push(':');
                pad_int(out, minutes, 1, &LATN);
            }
        }
        OffsetStyle::Techie => {
            pad_int(out, hours, 2, &LATN);
            pad_int(out, minutes, 2, &LATN);
        }
    }
}

/// Luxon's default `toISO()`: `2017-05-25T00:00:00.000-04:00`.
///
/// `utc_z` says whether a zero offset is written as `Z` (Luxon does that
/// only for universal zones).
pub(crate) fn write_date_time(out: &mut String, c: &Civil, offset_secs: i32, utc_z: bool) {
    write_date(out, c.year, c.month, c.day, true, DatePrecision::Day);
    out.push('T');
    write_time(out, c, &TimeStyle::DEFAULT);
    if utc_z && offset_secs == 0 {
        out.push('Z');
    } else {
        write_offset(out, offset_secs, OffsetStyle::Short);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn civil(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
    ) -> Civil {
        Civil {
            year,
            month,
            day,
            hour,
            minute,
            second,
            millisecond,
        }
    }

    fn date(year: i32, extended: bool, p: DatePrecision) -> String {
        let mut s = String::new();
        write_date(&mut s, year, 5, 25, extended, p);
        s
    }

    fn time(c: &Civil, o: &TimeStyle) -> String {
        let mut s = String::new();
        write_time(&mut s, c, o);
        s
    }

    fn offset(secs: i32, style: OffsetStyle) -> String {
        let mut s = String::new();
        write_offset(&mut s, secs, style);
        s
    }

    #[test]
    fn dates() {
        // R§5.12
        assert_eq!(date(2016, true, DatePrecision::Day), "2016-05-25");
        assert_eq!(date(2016, false, DatePrecision::Day), "20160525");
        assert_eq!(date(2016, true, DatePrecision::Month), "2016-05");
        assert_eq!(date(2016, false, DatePrecision::Month), "201605");
        assert_eq!(date(2016, true, DatePrecision::Year), "2016");
        assert_eq!(date(10000, true, DatePrecision::Day), "+010000-05-25");
        assert_eq!(date(-1, true, DatePrecision::Day), "-000001-05-25");
        assert_eq!(date(0, true, DatePrecision::Day), "0000-05-25");
        assert_eq!(date(99, true, DatePrecision::Day), "0099-05-25");
        assert_eq!(date(275_760, true, DatePrecision::Day), "+275760-05-25");
        assert_eq!(date(-271_821, true, DatePrecision::Day), "-271821-05-25");
        assert_eq!(date(i32::MIN, true, DatePrecision::Year), "-2147483648");
    }

    #[test]
    fn times() {
        let c = civil(2016, 5, 25, 9, 8, 7, 6);
        let d = TimeStyle::DEFAULT;
        assert_eq!(time(&c, &d), "09:08:07.006");
        assert_eq!(
            time(
                &c,
                &TimeStyle {
                    extended: false,
                    ..d
                }
            ),
            "090807.006"
        );
        assert_eq!(
            time(
                &c,
                &TimeStyle {
                    precision: TimePrecision::Hour,
                    ..d
                }
            ),
            "09"
        );
        assert_eq!(
            time(
                &c,
                &TimeStyle {
                    precision: TimePrecision::Minute,
                    ..d
                }
            ),
            "09:08"
        );
        assert_eq!(
            time(
                &c,
                &TimeStyle {
                    precision: TimePrecision::Second,
                    ..d
                }
            ),
            "09:08:07"
        );
        // suppressSeconds with non-zero seconds still shows them.
        let c7 = civil(2016, 5, 25, 9, 8, 7, 0);
        assert_eq!(
            time(
                &c7,
                &TimeStyle {
                    suppress_seconds: true,
                    ..d
                }
            ),
            "09:08:07.000"
        );
        let c0 = civil(2016, 5, 25, 9, 8, 0, 0);
        assert_eq!(
            time(
                &c0,
                &TimeStyle {
                    suppress_seconds: true,
                    ..d
                }
            ),
            "09:08"
        );
        assert_eq!(
            time(
                &c7,
                &TimeStyle {
                    suppress_milliseconds: true,
                    ..d
                }
            ),
            "09:08:07"
        );
        let c5 = civil(2016, 5, 25, 9, 8, 7, 5);
        assert_eq!(
            time(
                &c5,
                &TimeStyle {
                    suppress_milliseconds: true,
                    ..d
                }
            ),
            "09:08:07.005"
        );
        assert_eq!(
            time(
                &c0,
                &TimeStyle {
                    suppress_seconds: true,
                    suppress_milliseconds: true,
                    ..d
                }
            ),
            "09:08"
        );
    }

    #[test]
    fn offsets() {
        assert_eq!(offset(0, OffsetStyle::Short), "+00:00");
        assert_eq!(offset(0, OffsetStyle::Narrow), "+0");
        assert_eq!(offset(0, OffsetStyle::Techie), "+0000");
        assert_eq!(offset(-4 * 3600 - 30 * 60, OffsetStyle::Techie), "-0430");
        assert_eq!(offset(5 * 3600 + 30 * 60, OffsetStyle::Narrow), "+5:30");
        assert_eq!(offset(-9 * 3600, OffsetStyle::Narrow), "-9");
        assert_eq!(offset(3 * 3600, OffsetStyle::Short), "+03:00");
        // LMT offsets with seconds are truncated (R§3.3): Amsterdam +0:17:30.
        assert_eq!(offset(1050, OffsetStyle::Narrow), "+0:17");
        assert_eq!(offset(1050, OffsetStyle::Short), "+00:17");
        assert_eq!(offset(1050, OffsetStyle::Techie), "+0017");
        // New York LMT -4:56:02.
        assert_eq!(offset(-17_762, OffsetStyle::Short), "-04:56");
        assert_eq!(offset(-30, OffsetStyle::Short), "-00:00");
        assert_eq!(offset(307 * 60, OffsetStyle::Narrow), "+5:7");
        assert_eq!(offset(i32::MIN, OffsetStyle::Short), "-596523:14");
        assert_eq!(offset(i32::MAX, OffsetStyle::Techie), "+59652314");
    }

    #[test]
    fn date_times() {
        let mut s = String::new();
        write_date_time(&mut s, &civil(2017, 5, 25, 0, 0, 0, 0), -4 * 3600, false);
        assert_eq!(s, "2017-05-25T00:00:00.000-04:00");
        s.clear();
        write_date_time(&mut s, &civil(2016, 5, 25, 9, 8, 7, 6), 0, true);
        assert_eq!(s, "2016-05-25T09:08:07.006Z");
        s.clear();
        write_date_time(&mut s, &civil(2016, 5, 25, 9, 8, 7, 6), 0, false);
        assert_eq!(s, "2016-05-25T09:08:07.006+00:00");
        s.clear();
        write_date_time(&mut s, &civil(10000, 1, 1, 0, 0, 0, 0), 0, true);
        assert_eq!(s, "+010000-01-01T00:00:00.000Z");
    }
}
