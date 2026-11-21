// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Fixed-offset zones (`UTC`, `UTC+5:30`).

use super::{OffsetNameFormat, Zone, ZoneKind};
use crate::error::{Error, Result};
use crate::isofmt::write_offset;
use crate::limits::MAX_FIXED_OFFSET_MIN;
use crate::locale::Locale;
use crate::options::OffsetStyle;
use crate::util::cursor::Cursor;

/// A zone with a constant offset from UTC, in whole minutes.
///
/// The name is Luxon's: `UTC`, `UTC+3`, `UTC+5:30`, with the minutes
/// printed without padding. As in Luxon, a name whose minutes are below 10
/// does not read back: [`FixedOffsetZone::instance`]`(65)` is named
/// `UTC+1:5`, and [`FixedOffsetZone::parse_specifier`] (like
/// `TimeZone::parse` and `FromStr`) wants exactly two minute digits
/// (`UTC+1:05`). Use [`FixedOffsetZone::offset_minutes`], or the padded
/// `format_offset(ts, OffsetStyle::Short)`, to carry such a zone as text.
///
/// ```
/// use xtime::{FixedOffsetZone, Zone};
/// let zone = FixedOffsetZone::instance(330).unwrap();
/// assert_eq!(zone.name(), "UTC+5:30");
/// assert_eq!(zone.offset_seconds(0), 19_800);
/// assert_eq!(FixedOffsetZone::parse_specifier("utc-9"), FixedOffsetZone::instance(-540).ok());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FixedOffsetZone {
    minutes: i32,
}

impl FixedOffsetZone {
    /// UTC (Luxon `FixedOffsetZone.utcInstance`).
    pub const UTC: FixedOffsetZone = FixedOffsetZone { minutes: 0 };

    /// The zone with the given offset in minutes east of UTC. The offset
    /// must be within ±99:59 (5 999 minutes); anything else is
    /// `Error::InvalidZoneOffset`.
    ///
    /// ```
    /// use xtime::FixedOffsetZone;
    /// assert_eq!(FixedOffsetZone::instance(0).unwrap(), FixedOffsetZone::UTC);
    /// assert!(FixedOffsetZone::instance(5999).is_ok());
    /// assert!(FixedOffsetZone::instance(-6000).is_err());
    /// ```
    pub fn instance(offset_minutes: i32) -> Result<FixedOffsetZone> {
        if offset_minutes.unsigned_abs() > MAX_FIXED_OFFSET_MIN.unsigned_abs() {
            return Err(Error::InvalidZoneOffset {
                zone: "UTC".to_string(),
                offset_seconds: i64::from(offset_minutes).saturating_mul(60),
            });
        }
        Ok(FixedOffsetZone {
            minutes: offset_minutes,
        })
    }

    /// Luxon `FixedOffsetZone.parseSpecifier`: `UTC`, `UTC+6`, `UTC-05:30`
    /// (any case; one or two hour digits; exactly two minute digits, at
    /// most 59).
    /// Returns `None` for anything else, including `UTC+6:30:00`.
    ///
    /// ```
    /// use xtime::FixedOffsetZone;
    /// assert_eq!(FixedOffsetZone::parse_specifier("UTC+5:30").unwrap().offset_minutes(), 330);
    /// assert_eq!(FixedOffsetZone::parse_specifier("utc").unwrap(), FixedOffsetZone::UTC);
    /// assert_eq!(FixedOffsetZone::parse_specifier("UTC+6:30:00"), None);
    /// assert_eq!(FixedOffsetZone::parse_specifier("UTC+5:60"), None);
    /// assert_eq!(FixedOffsetZone::parse_specifier("Europe/Paris"), None);
    /// ```
    pub fn parse_specifier(s: &str) -> Option<FixedOffsetZone> {
        // The longest valid form is "UTC+hh:mm" (9 bytes).
        if s.len() > 9 {
            return None;
        }
        let mut c = Cursor::new(s);
        if !c.eat_ignore_case(b"utc") {
            return None;
        }
        if c.is_eof() {
            return Some(FixedOffsetZone::UTC);
        }
        let sign = c.eat_any(b"+-")?;
        let (hours, _) = c.digits_range(1, 2)?;
        let minutes = if c.eat(b':') { c.digits_exact(2)? } else { 0 };
        // Minutes above 59 are refused (Luxon reads `UTC+5:99` as +6:39).
        if !c.is_eof() || minutes > 59 {
            return None;
        }
        // hours <= 99 and minutes <= 59.
        let total = i32::try_from(hours.saturating_mul(60).saturating_add(minutes)).ok()?;
        let signed = if sign == b'-' {
            total.saturating_neg()
        } else {
            total
        };
        FixedOffsetZone::instance(signed).ok()
    }

    /// The offset in minutes east of UTC.
    ///
    /// ```
    /// assert_eq!(xtime::FixedOffsetZone::UTC.offset_minutes(), 0);
    /// ```
    pub fn offset_minutes(self) -> i32 {
        self.minutes
    }

    /// The offset in seconds. |minutes| <= 5 999, so this cannot overflow.
    fn seconds(self) -> i32 {
        self.minutes.saturating_mul(60)
    }
}

impl Zone for FixedOffsetZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Fixed
    }

    /// `"UTC"` for a zero offset, else `"UTC"` plus the narrow offset
    /// (`UTC+5:30`, `UTC-9`). Minutes are not padded (`UTC+1:5` for 65
    /// minutes, as in Luxon); such a name is not accepted by
    /// [`FixedOffsetZone::parse_specifier`].
    fn name(&self) -> String {
        let mut out = String::from("UTC");
        if self.minutes != 0 {
            write_offset(&mut out, self.seconds(), OffsetStyle::Narrow);
        }
        out
    }

    /// `"Etc/UTC"` for a zero offset; `Etc/GMT-3` style names (note the
    /// inverted sign) for the whole-hour offsets the IANA database defines
    /// (−12 to +14 hours); the RFC 9557 numeric form `+05:30` otherwise.
    ///
    /// Luxon prints made-up names such as `Etc/GMT+5:30` in the last case
    /// (quirk 24); xtime does not.
    fn iana_name(&self) -> String {
        if self.minutes == 0 {
            return "Etc/UTC".to_string();
        }
        let mut out = String::new();
        if self.minutes % 60 == 0 && (-12 * 60..=14 * 60).contains(&self.minutes) {
            out.push_str("Etc/GMT");
            write_offset(
                &mut out,
                self.seconds().saturating_neg(),
                OffsetStyle::Narrow,
            );
        } else {
            write_offset(&mut out, self.seconds(), OffsetStyle::Short);
        }
        out
    }

    fn is_universal(&self) -> bool {
        true
    }

    /// Same offset. Compares the minutes; no name is formatted. (A custom
    /// zone that calls itself `ZoneKind::Fixed` is compared by name, as
    /// the provided implementation does.)
    fn equals(&self, other: &dyn Zone) -> bool {
        match other.__fixed() {
            Some(other) => self.minutes == other.minutes,
            None => other.kind() == ZoneKind::Fixed && other.name() == self.name(),
        }
    }

    fn __fixed(&self) -> Option<FixedOffsetZone> {
        Some(*self)
    }

    fn offset_seconds(&self, _ts: i64) -> i32 {
        self.seconds()
    }

    /// The zone name, as in Luxon.
    fn offset_name(&self, _ts: i64, _format: OffsetNameFormat, _locale: &Locale) -> Option<String> {
        Some(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::LocalResolution;

    fn fixed(minutes: i32) -> FixedOffsetZone {
        FixedOffsetZone::instance(minutes).unwrap()
    }

    #[test]
    fn names() {
        // R§6.1
        assert_eq!(FixedOffsetZone::UTC.name(), "UTC");
        assert_eq!(fixed(330).name(), "UTC+5:30");
        assert_eq!(fixed(-540).name(), "UTC-9");
        assert_eq!(fixed(90).name(), "UTC+1:30");
        assert_eq!(fixed(180).name(), "UTC+3");
        assert_eq!(fixed(-30).name(), "UTC-0:30");
        assert_eq!(fixed(5999).name(), "UTC+99:59");
        assert_eq!(FixedOffsetZone::UTC.iana_name(), "Etc/UTC");
        assert_eq!(fixed(180).iana_name(), "Etc/GMT-3");
        assert_eq!(fixed(-300).iana_name(), "Etc/GMT+5");
        assert_eq!(fixed(840).iana_name(), "Etc/GMT-14");
        assert_eq!(fixed(-720).iana_name(), "Etc/GMT+12");
        // Quirk 24 fixed: no invented Etc names.
        assert_eq!(fixed(330).iana_name(), "+05:30");
        assert_eq!(fixed(-330).iana_name(), "-05:30");
        assert_eq!(fixed(900).iana_name(), "+15:00");
        assert_eq!(fixed(-780).iana_name(), "-13:00");
    }

    #[test]
    fn zone_behaviour() {
        let z = fixed(-270);
        assert_eq!(z.kind(), ZoneKind::Fixed);
        assert!(z.is_universal());
        assert!(z.is_valid());
        assert_eq!(z.offset_seconds(123), -16_200);
        assert_eq!(z.offset(i64::MAX), -270.0);
        assert_eq!(z.format_offset(0, OffsetStyle::Techie), "-0430");
        assert_eq!(z.format_offset(0, OffsetStyle::Short), "-04:30");
        assert_eq!(z.format_offset(0, OffsetStyle::Narrow), "-4:30");
        assert_eq!(
            z.offset_name(0, OffsetNameFormat::Long, &Locale::en_us())
                .unwrap(),
            "UTC-4:30"
        );
        assert!(z.equals(&fixed(-270)));
        assert!(!z.equals(&fixed(270)));
        assert!(!z.equals(&FixedOffsetZone::UTC));
        // Through the handle, and against other kinds of zone.
        let handle = crate::zone::TimeZone::fixed(-270).unwrap();
        assert!(z.equals(&handle) && handle.equals(&z));
        assert!(!z.equals(&crate::zone::TimeZone::system()));
        assert!(!FixedOffsetZone::UTC.equals(&crate::zone::TimeZone::system()));
        // Names with unpadded minutes do not read back (as in Luxon).
        assert_eq!(fixed(65).name(), "UTC+1:5");
        assert_eq!(FixedOffsetZone::parse_specifier("UTC+1:5"), None);
        assert_eq!(
            FixedOffsetZone::parse_specifier("UTC+1:05"),
            Some(fixed(65))
        );
        assert_eq!(
            z.resolve_local(0),
            LocalResolution::Unique {
                ts: 16_200_000,
                offset: -16_200
            }
        );
        assert_eq!(FixedOffsetZone::instance(0).unwrap(), FixedOffsetZone::UTC);
    }

    #[test]
    fn range() {
        assert!(FixedOffsetZone::instance(5999).is_ok());
        assert!(FixedOffsetZone::instance(-5999).is_ok());
        for bad in [6000, -6000, i32::MAX, i32::MIN] {
            let e = FixedOffsetZone::instance(bad).unwrap_err();
            assert_eq!(e.kind(), crate::ErrorKind::InvalidZoneOffset);
        }
    }

    #[test]
    fn specifiers() {
        let p = |s: &str| FixedOffsetZone::parse_specifier(s).map(FixedOffsetZone::offset_minutes);
        assert_eq!(p("UTC"), Some(0));
        assert_eq!(p("utc"), Some(0));
        assert_eq!(p("UTC+3"), Some(180));
        assert_eq!(p("utc-05:30"), Some(-330));
        assert_eq!(p("UTC+14"), Some(840));
        assert_eq!(p("UTC+0"), Some(0));
        assert_eq!(p("UTC-0"), Some(0));
        assert_eq!(p("UTC-0:30"), Some(-30));
        assert_eq!(p("Utc+5:30"), Some(330));
        assert_eq!(p("UTC+99:59"), Some(5999));
        assert_eq!(p("UTC+05:00"), Some(300));
        for bad in [
            "UTC+5:7",
            "UTC+6:30:00",
            "UTC+",
            "UTC+123",
            "UTC+1:234",
            "UTC+1:",
            "UTC5",
            "UT",
            "",
            "GMT+1",
            "UTC +1",
            "UTC+1 ",
            "UTC+99:99",
            "UTC+٣",
            "UTC+a",
            "UTC:30",
            "UTCUTC",
            "Europe/Paris",
            "UTC+1:2x",
        ] {
            assert_eq!(p(bad), None, "{bad}");
        }
    }
}
