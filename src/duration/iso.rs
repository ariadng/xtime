// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP3
//! ISO 8601 text for durations: `to_iso`, `to_iso_time`, `from_iso`,
//! `from_iso_time` (R§4.7, R§4.8, R§5.10).
//!
//! The two parsers are hand-written over a byte cursor and accept exactly
//! the strings Luxon's regular expressions accept. They read the input
//! once, never backtrack and never recurse.

use super::{Duration, DurationOptions};
use crate::error::{Error, Result};
use crate::isofmt::{TimePrecision, TimeStyle, write_time};
use crate::limits::MAX_TEXT_INPUT;
use crate::math::Civil;
use crate::options::{IsoFormat, IsoOptions, Rounding};
use crate::unit::{DateField, DurationObject, Unit};
use crate::util::cursor::Cursor;
use crate::util::num::{f64_to_i64_trunc, js_to_fixed_trimmed, round_to};
use std::fmt;
use std::str::FromStr;

/// Longest run of digits Luxon's duration grammar accepts (`\d{1,20}`).
const MAX_DIGITS: usize = 20;
/// Longest fraction of `fromISOTime` (`\d{1,30}`).
const MAX_TIME_FRACTION: usize = 30;

/// One number of the duration grammar: `-?\d{1,20}`, then optionally a
/// separator and `-?\d{1,20}`.
struct Number<'a> {
    /// Sign and integer digits.
    int: &'a str,
    /// Everything, including the fraction.
    whole: &'a str,
    /// `.` or `,` when a fraction follows.
    sep: Option<u8>,
    /// A `-` right after the separator (Luxon allows it for seconds).
    frac_negative: bool,
    /// The fraction digits.
    frac: &'a str,
}

fn scan_digits<'a>(text: &'a str, c: &mut Cursor<'a>, max: usize) -> Option<&'a str> {
    let start = c.pos();
    let digits = c.take_while(max.saturating_add(1), |b| b.is_ascii_digit());
    if digits.is_empty() || digits.len() > max {
        return None;
    }
    text.get(start..c.pos())
}

fn scan_number<'a>(text: &'a str, c: &mut Cursor<'a>) -> Option<Number<'a>> {
    let start = c.pos();
    c.eat(b'-');
    scan_digits(text, c, MAX_DIGITS)?;
    let int = text.get(start..c.pos())?;
    let mut number = Number {
        int,
        whole: int,
        sep: None,
        frac_negative: false,
        frac: "",
    };
    if let Some(sep) = c.eat_any(b".,") {
        number.sep = Some(sep);
        number.frac_negative = c.eat(b'-');
        number.frac = scan_digits(text, c, MAX_DIGITS)?;
        number.whole = text.get(start..c.pos())?;
    }
    Some(number)
}

impl Number<'_> {
    /// Luxon `parseFloating` of a `-?\d+(\.\d+)?` group; `None` when the
    /// number has a form only the seconds group allows.
    fn plain(&self) -> Option<f64> {
        if self.frac_negative || self.sep == Some(b',') {
            return None;
        }
        self.whole.parse::<f64>().ok()
    }

    /// The integer part alone.
    fn integer(&self) -> Option<f64> {
        self.int.parse::<f64>().ok()
    }

    /// Luxon `parseMillis` of the fraction: `floor(0.<digits> * 1000)`.
    /// `parseFloat("0.-5")` is 0, so a signed fraction counts as zero.
    fn millis(&self) -> Option<f64> {
        self.sep?;
        if self.frac_negative {
            return Some(0.0);
        }
        fraction_millis(self.frac)
    }
}

/// `Math.floor(parseFloat("0." + digits) * 1000)`.
fn fraction_millis(digits: &str) -> Option<f64> {
    let value = format!("0.{digits}").parse::<f64>().ok()?;
    Some((value * 1000.0).floor())
}

fn store(values: &mut [Option<f64>; 9], unit: Unit, value: f64) {
    if let Some(slot) = values.get_mut(unit.index()) {
        *slot = Some(value);
    }
}

/// Luxon's `isoDuration` regular expression and `extractISODuration`.
fn parse_iso_duration(text: &str) -> Option<[Option<f64>; 9]> {
    const DATE: [(u8, Unit); 4] = [
        (b'Y', Unit::Year),
        (b'M', Unit::Month),
        (b'W', Unit::Week),
        (b'D', Unit::Day),
    ];
    const TIME: [(u8, Unit); 3] = [
        (b'H', Unit::Hour),
        (b'M', Unit::Minute),
        (b'S', Unit::Second),
    ];

    let mut c = Cursor::new(text);
    let negative_prefix = c.eat(b'-');
    if !c.eat(b'P') {
        return None;
    }
    // Luxon `maybeNegate`.
    let negate = |v: f64, force: bool| {
        if force || (v != 0.0 && negative_prefix) {
            -v
        } else {
            v
        }
    };
    let mut values = [None; 9];

    // Each round consumes a number and a designator, and the designators
    // must come in order, so there are at most four rounds.
    let mut allowed = 0usize;
    while !c.is_eof() && c.peek() != Some(b'T') {
        let number = scan_number(text, &mut c)?;
        let designator = c.bump()?;
        let idx = DATE.iter().position(|(d, _)| *d == designator)?;
        if idx < allowed {
            return None;
        }
        allowed = idx.saturating_add(1);
        let (_, unit) = DATE.get(idx)?;
        store(&mut values, *unit, negate(number.plain()?, false));
    }

    if c.eat(b'T') {
        let mut allowed = 0usize;
        while !c.is_eof() {
            let number = scan_number(text, &mut c)?;
            let designator = c.bump()?;
            let idx = TIME.iter().position(|(d, _)| *d == designator)?;
            if idx < allowed {
                return None;
            }
            allowed = idx.saturating_add(1);
            let (_, unit) = TIME.get(idx)?;
            if *unit == Unit::Second {
                let seconds = negate(number.integer()?, number.int == "-0");
                store(&mut values, Unit::Second, seconds);
                if let Some(ms) = number.millis() {
                    let ms = negate(ms, number.int.starts_with('-'));
                    store(&mut values, Unit::Millisecond, ms);
                }
            } else {
                store(&mut values, *unit, negate(number.plain()?, false));
            }
        }
    }
    Some(values)
}

/// Luxon's `isoTimeOnly` regular expression and `extractISOTime`:
/// `T? hh [:? mm [:? ss [(.|,) 1–30 digits]]]`, no range checks.
fn parse_iso_time(text: &str) -> Option<[Option<f64>; 9]> {
    let mut c = Cursor::new(text);
    c.eat(b'T');
    // Two digits: the value is at most 99 and exact as a float.
    let two = |c: &mut Cursor<'_>| c.digits_exact(2).map(|v| v as f64);
    let hours = two(&mut c)?;
    let mut minutes = 0.0;
    let mut seconds = 0.0;
    let mut millis = None;
    if !c.is_eof() {
        c.eat(b':');
        minutes = two(&mut c)?;
        if !c.is_eof() {
            c.eat(b':');
            seconds = two(&mut c)?;
            if c.eat_any(b".,").is_some() {
                millis = Some(fraction_millis(scan_digits(
                    text,
                    &mut c,
                    MAX_TIME_FRACTION,
                )?)?);
            }
        }
    }
    if !c.is_eof() {
        return None;
    }
    let mut values = [None; 9];
    store(&mut values, Unit::Hour, hours);
    store(&mut values, Unit::Minute, minutes);
    store(&mut values, Unit::Second, seconds);
    if let Some(ms) = millis {
        store(&mut values, Unit::Millisecond, ms);
    }
    Some(values)
}

/// Runs one of the two grammars behind the length cap.
fn parse_with(
    text: &str,
    o: &DurationOptions,
    grammar: fn(&str) -> Option<[Option<f64>; 9]>,
) -> Result<Duration> {
    if text.len() > MAX_TEXT_INPUT {
        return Err(Error::InputTooLong {
            len: text.len(),
            max: MAX_TEXT_INPUT,
        });
    }
    match grammar(text) {
        Some(values) => Duration::from_object_with(DurationObject::from_array(&values), o),
        None => Err(Error::unparsable(text, "ISO 8601")),
    }
}

/// Luxon `roundTo(v, 3)`, without overflowing for values too large to have
/// a fraction.
fn round_millis(v: f64) -> f64 {
    let rounded = round_to(v, 3, Rounding::Round);
    if rounded.is_finite() { rounded } else { v }
}

/// A sum of two finite values, kept finite.
fn finite_sum(a: f64, b: f64) -> f64 {
    (a + b).clamp(f64::MIN, f64::MAX)
}

impl Duration {
    /// Luxon `Duration.fromISO`: parses `P1Y2M3DT4H5M6.5S` and its variants.
    ///
    /// - The designators are case-sensitive and come in the order
    ///   `Y M W D`, then `T`, then `H M S`. Weeks may be mixed with the
    ///   other units. `P` and `PT` alone give an empty duration.
    /// - Every number has 1 to 20 digits and may have a `.` fraction of 1 to
    ///   20 digits; seconds also accept `,`. The fraction of the seconds
    ///   becomes milliseconds, cut (not rounded) to whole milliseconds.
    /// - A leading `-` negates every component; a component may also have
    ///   its own `-`.
    ///
    /// Fails with `Unparsable` (reason `unparsable`), or `InputTooLong`
    /// for more than 1024 bytes.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_iso("P3Y6M1W4DT12H30M5S").unwrap();
    /// let want = DurationObject::new().years(3).months(6).weeks(1).days(4).hours(12).minutes(30).seconds(5);
    /// assert_eq!(d.to_object(), want);
    /// let d = Duration::from_iso("-PT1.5S").unwrap();
    /// assert_eq!(d.to_object(), DurationObject::new().seconds(-1).milliseconds(-500));
    /// let e = Duration::from_iso("pt1m").unwrap_err();
    /// assert_eq!(e.reason(), "unparsable");
    /// assert_eq!(e.explanation().unwrap(), "the input \"pt1m\" can't be parsed as ISO 8601");
    /// ```
    pub fn from_iso(text: &str) -> Result<Duration> {
        Duration::from_iso_with(text, &DurationOptions::default())
    }

    /// [`Duration::from_iso`] with options.
    ///
    /// ```
    /// use xtime::{ConversionAccuracy, Duration, DurationOptions, Unit};
    /// let o = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    /// let d = Duration::from_iso_with("P1Y", &o).unwrap();
    /// assert_eq!(d.as_unit(Unit::Day), 365.2425);
    /// ```
    pub fn from_iso_with(text: &str, o: &DurationOptions) -> Result<Duration> {
        parse_with(text, o, parse_iso_duration)
    }

    /// Luxon `Duration.fromISOTime`: parses a time of day such as
    /// `11:22:33.444` as a duration. Accepted forms: `hh`, `hh:mm`, `hhmm`,
    /// `hh:mm:ss`, `hhmmss`, with an optional `T` in front and an optional
    /// fraction of the seconds after `.` or `,`. As in Luxon there are no
    /// range checks: `25:00` is 25 hours.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_iso_time("11:22:33.444").unwrap();
    /// assert_eq!(d.to_object(), DurationObject::new().hours(11).minutes(22).seconds(33).milliseconds(444));
    /// let d = Duration::from_iso_time("T1100").unwrap();
    /// assert_eq!(d.to_object(), DurationObject::new().hours(11).minutes(0).seconds(0));
    /// assert!(Duration::from_iso_time("11:2").is_err());
    /// ```
    pub fn from_iso_time(text: &str) -> Result<Duration> {
        Duration::from_iso_time_with(text, &DurationOptions::default())
    }

    /// [`Duration::from_iso_time`] with options.
    ///
    /// ```
    /// use xtime::{Duration, DurationOptions};
    /// let d = Duration::from_iso_time_with("25:00", &DurationOptions::new().locale("en-GB")).unwrap();
    /// assert_eq!((d.hours(), d.locale()), (25.0, "en-GB"));
    /// ```
    pub fn from_iso_time_with(text: &str, o: &DurationOptions) -> Result<Duration> {
        parse_with(text, o, parse_iso_time)
    }

    /// Luxon `Duration#toISO`: `P3YT45S`.
    ///
    /// - Zero units are left out; an empty or all-zero duration is `PT0S`.
    /// - Quarters are written as months, milliseconds as a fraction of the
    ///   seconds (rounded to three decimals).
    /// - Each unit keeps its own sign (`PT-1H30M`); weeks may appear next
    ///   to other units (`P2W3D`), as in Luxon.
    /// - Unlike Luxon, a number is never written with an exponent:
    ///   10^21 seconds is `PT1000000000000000000000S`, not `PT1e+21S`.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// let d = Duration::from_object(DurationObject::new().years(3).seconds(45)).unwrap();
    /// assert_eq!(d.to_iso(), "P3YT45S");
    /// assert_eq!(Duration::from_millis(6).to_iso(), "PT0.006S");
    /// assert_eq!(Duration::from_object(DurationObject::new()).unwrap().to_iso(), "PT0S");
    /// ```
    pub fn to_iso(&self) -> String {
        let mut s = String::from("P");
        let part = |s: &mut String, v: f64, designator: char| {
            s.push_str(&js_to_fixed_trimmed(v));
            s.push(designator);
        };
        if self.years() != 0.0 {
            part(&mut s, self.years(), 'Y');
        }
        if self.months() != 0.0 || self.quarters() != 0.0 {
            let months = finite_sum(
                self.months(),
                (self.quarters() * 3.0).clamp(f64::MIN, f64::MAX),
            );
            part(&mut s, months, 'M');
        }
        if self.weeks() != 0.0 {
            part(&mut s, self.weeks(), 'W');
        }
        if self.days() != 0.0 {
            part(&mut s, self.days(), 'D');
        }
        let has_seconds = self.seconds() != 0.0 || self.milliseconds() != 0.0;
        if self.hours() != 0.0 || self.minutes() != 0.0 || has_seconds {
            s.push('T');
        }
        if self.hours() != 0.0 {
            part(&mut s, self.hours(), 'H');
        }
        if self.minutes() != 0.0 {
            part(&mut s, self.minutes(), 'M');
        }
        if has_seconds {
            let seconds = finite_sum(self.seconds(), self.milliseconds() / 1000.0);
            part(&mut s, round_millis(seconds), 'S');
        }
        if s == "P" {
            s.push_str("T0S");
        }
        s
    }

    /// Luxon `Duration#toISOTime`: the duration as a time of day
    /// (`11:22:33.444`); `None` when it is negative or 24 hours or more.
    ///
    /// ```
    /// use xtime::{Duration, DurationObject};
    /// assert_eq!(Duration::from_hours(11).to_iso_time().unwrap(), "11:00:00.000");
    /// let d = Duration::from_object(DurationObject::new().days(0.5).minutes(3)).unwrap();
    /// assert_eq!(d.to_iso_time().unwrap(), "12:03:00.000");
    /// assert_eq!(Duration::from_hours(24).to_iso_time(), None);
    /// assert_eq!(Duration::from_hours(-1).to_iso_time(), None);
    /// ```
    pub fn to_iso_time(&self) -> Option<String> {
        self.to_iso_time_with(&IsoOptions::default())
    }

    /// [`Duration::to_iso_time`] with options. Used: `format`,
    /// `suppress_seconds`, `suppress_milliseconds`, `include_prefix` and
    /// `precision`. There is never an offset.
    ///
    /// A precision of `Year`, `Month` or `Day` prints no time at all, as in
    /// Luxon; a field that is not a precision (`Weekday`, …) gives `None`.
    /// Luxon ignores such a precision here and prints the full time
    /// (`01:00:00.000`); xtime reports it, as `DateTime::to_iso_with` does.
    ///
    /// ```
    /// use xtime::{DateField, Duration, IsoFormat, IsoOptions};
    /// let d = Duration::from_hours(11);
    /// assert_eq!(d.to_iso_time_with(&IsoOptions::new().suppress_milliseconds(true)).unwrap(), "11:00:00");
    /// assert_eq!(d.to_iso_time_with(&IsoOptions::new().suppress_seconds(true)).unwrap(), "11:00");
    /// assert_eq!(d.to_iso_time_with(&IsoOptions::new().include_prefix(true)).unwrap(), "T11:00:00.000");
    /// assert_eq!(d.to_iso_time_with(&IsoOptions::new().format(IsoFormat::Basic)).unwrap(), "110000.000");
    /// assert_eq!(d.to_iso_time_with(&IsoOptions::new().precision(DateField::Minute)).unwrap(), "11:00");
    /// ```
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Option<String> {
        let millis = self.to_millis();
        // Written so that NaN fails the test.
        if !(0.0..86_400_000.0).contains(&millis) {
            return None;
        }
        let total = f64_to_i64_trunc(millis)?;
        let precision = match o.precision {
            DateField::Year | DateField::Month | DateField::Day => None,
            DateField::Hour => Some(TimePrecision::Hour),
            DateField::Minute => Some(TimePrecision::Minute),
            DateField::Second => Some(TimePrecision::Second),
            DateField::Millisecond => Some(TimePrecision::Millisecond),
            _ => return None,
        };
        let mut out = String::new();
        if o.include_prefix {
            out.push('T');
        }
        if let Some(precision) = precision {
            // 0 <= total < 86 400 000, so every field is in range.
            let field = |v: i64| u8::try_from(v).unwrap_or(0);
            let civil = Civil {
                year: 1970,
                month: 1,
                day: 1,
                hour: field(total / 3_600_000),
                minute: field(total / 60_000 % 60),
                second: field(total / 1000 % 60),
                millisecond: u16::try_from(total % 1000).unwrap_or(0),
            };
            let style = TimeStyle {
                extended: o.format == IsoFormat::Extended,
                suppress_seconds: o.suppress_seconds,
                suppress_milliseconds: o.suppress_milliseconds,
                precision,
            };
            write_time(&mut out, &civil, &style);
        }
        Some(out)
    }

    /// Luxon `Duration#toJSON`: the ISO text.
    ///
    /// ```
    /// assert_eq!(xtime::Duration::from_days(2).to_json(), "P2D");
    /// ```
    pub fn to_json(&self) -> String {
        self.to_iso()
    }
}

impl fmt::Display for Duration {
    /// [`Duration::to_iso`].
    ///
    /// ```
    /// assert_eq!(xtime::Duration::from_minutes(90).to_string(), "PT90M");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso())
    }
}

impl FromStr for Duration {
    type Err = Error;

    /// [`Duration::from_iso`].
    ///
    /// ```
    /// let d: xtime::Duration = "PT36H".parse().unwrap();
    /// assert_eq!(d.hours(), 36.0);
    /// ```
    fn from_str(s: &str) -> Result<Duration> {
        Duration::from_iso(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_scanner() {
        let text = "-12.5Y";
        let mut c = Cursor::new(text);
        let n = scan_number(text, &mut c).unwrap();
        assert_eq!((n.int, n.whole, n.frac), ("-12", "-12.5", "5"));
        assert_eq!(n.plain(), Some(-12.5));
        assert_eq!(c.peek(), Some(b'Y'));

        for bad in [
            "",
            "-",
            ".5",
            "1.",
            "1.-",
            "123456789012345678901",
            "1.123456789012345678901",
        ] {
            let mut c = Cursor::new(bad);
            assert!(scan_number(bad, &mut c).is_none(), "{bad}");
        }
        let text = "1,-5";
        let mut c = Cursor::new(text);
        let n = scan_number(text, &mut c).unwrap();
        assert_eq!(n.plain(), None);
        assert_eq!(n.integer(), Some(1.0));
        assert_eq!(n.millis(), Some(0.0));
    }

    #[test]
    fn fraction_to_millis_floors() {
        assert_eq!(fraction_millis("5"), Some(500.0));
        assert_eq!(fraction_millis("0001"), Some(0.0));
        assert_eq!(fraction_millis("23456"), Some(234.0));
        assert_eq!(fraction_millis("9999"), Some(999.0));
        assert_eq!(fraction_millis("29"), Some(290.0));
        assert_eq!(fraction_millis("57"), Some(570.0));
        assert_eq!(fraction_millis("005"), Some(5.0));
    }

    #[test]
    fn rounding_helpers() {
        assert_eq!(round_millis(59.9995), 60.0);
        assert_eq!(round_millis(1.0005), 1.001);
        assert_eq!(round_millis(-0.0005), 0.0);
        assert_eq!(round_millis(f64::MAX), f64::MAX);
        assert_eq!(finite_sum(f64::MAX, f64::MAX), f64::MAX);
        assert_eq!(finite_sum(f64::MIN, f64::MIN), f64::MIN);
    }
}
