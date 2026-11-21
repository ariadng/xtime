// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! The error type of the crate.
//!
//! Luxon reports failures through "invalid" objects that carry a reason and
//! an explanation. xtime returns `Result<T, Error>` instead and keeps both
//! strings, byte for byte, in [`Error::reason`] and [`Error::explanation`].

use crate::limits::MAX_ERROR_ECHO;
use crate::util::num::js_number_to_string;
use std::borrow::Cow;
use std::fmt;

/// `Result` with [`Error`] as the error type.
pub type Result<T> = core::result::Result<T, Error>;

/// Everything that can go wrong in xtime.
///
/// ```
/// use xtime::{Error, ErrorKind};
/// let e = Error::custom("my reason", Some("my explanation".to_string()));
/// assert_eq!(e.kind(), ErrorKind::Custom);
/// assert_eq!(e.to_string(), "my reason: my explanation");
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// A calendar or time field is outside its range. Luxon reason
    /// `"unit out of range"`.
    UnitOutOfRange {
        /// Luxon's name of the unit (`"month"`, `"day"`, `"week"`, …).
        unit: &'static str,
        /// The offending value.
        value: f64,
    },
    /// A weekday was given together with a date that falls on another
    /// weekday. Luxon reason `"mismatched weekday"`.
    MismatchedWeekday {
        /// The weekday that was asked for (1 = Monday).
        weekday: i64,
        /// ISO 8601 text of the date the other fields produce.
        date: String,
    },
    /// A zone specifier could not be resolved. Luxon reason
    /// `"unsupported zone"`.
    UnsupportedZone {
        /// The specifier as given (truncated and escaped).
        zone: String,
        /// Why the time zone data could not supply the zone, when known.
        detail: Option<TzDataError>,
    },
    /// Text did not match the expected format. Luxon reason `"unparsable"`.
    Unparsable {
        /// The input (truncated and escaped).
        input: String,
        /// The format name as Luxon words it: `"ISO 8601"`, `"RFC 2822"`,
        /// `"HTTP"`, `"SQL"` or `"format <format string>"`.
        format: String,
    },
    /// The result lies outside the representable range. Luxon reason
    /// `"invalid input"`.
    InvalidInput,
    /// An epoch value outside ±8.64e15 milliseconds. Luxon reason
    /// `"Timestamp out of range"`.
    TimestampOutOfRange,
    /// An interval whose end precedes its start. Luxon reason
    /// `"end before start"`.
    EndBeforeStart {
        /// ISO 8601 text of the start.
        start: String,
        /// ISO 8601 text of the end.
        end: String,
    },
    /// A custom zone returned an offset outside ±100 hours, or a fixed
    /// offset outside the supported range was requested (extension).
    InvalidZoneOffset {
        /// Name of the zone.
        zone: String,
        /// The offset in seconds.
        offset_seconds: i64,
    },
    /// A 12-hour value outside 1–12 was parsed together with a meridiem.
    /// The reason text is Luxon's whole message.
    InvalidHour12 {
        /// The parsed hour.
        value: i64,
    },
    /// Luxon `ConflictingSpecificationError`; the payload is its message.
    ConflictingSpecification(&'static str),
    /// Luxon `InvalidUnitError`; the payload is the unit name as given.
    InvalidUnit(String),
    /// Luxon `InvalidArgumentError`; the payload is the message.
    InvalidArgument(String),
    /// A local time that occurs twice was rejected by
    /// `Disambiguation::Reject` (extension).
    AmbiguousTime {
        /// The local time as ISO 8601 text without offset.
        local: String,
        /// Name of the zone.
        zone: String,
    },
    /// A local time that does not exist was rejected by
    /// `Disambiguation::Reject` (extension).
    NonexistentTime {
        /// The local time as ISO 8601 text without offset.
        local: String,
        /// Name of the zone.
        zone: String,
    },
    /// A calendar that is not built in was requested (extension).
    UnsupportedCalendar(String),
    /// The input is longer than the documented cap (extension).
    InputTooLong {
        /// Length of the input in bytes.
        len: usize,
        /// The cap in bytes.
        max: usize,
    },
    /// Luxon `X.invalid(reason, explanation)`.
    Custom {
        /// The reason.
        reason: String,
        /// The optional explanation.
        explanation: Option<String>,
    },
}

/// The variant of an [`Error`] without its payload.
///
/// ```
/// use xtime::{Error, ErrorKind};
/// assert_eq!(Error::InvalidInput.kind(), ErrorKind::InvalidInput);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// See [`Error::UnitOutOfRange`].
    UnitOutOfRange,
    /// See [`Error::MismatchedWeekday`].
    MismatchedWeekday,
    /// See [`Error::UnsupportedZone`].
    UnsupportedZone,
    /// See [`Error::Unparsable`].
    Unparsable,
    /// See [`Error::InvalidInput`].
    InvalidInput,
    /// See [`Error::TimestampOutOfRange`].
    TimestampOutOfRange,
    /// See [`Error::EndBeforeStart`].
    EndBeforeStart,
    /// See [`Error::InvalidZoneOffset`].
    InvalidZoneOffset,
    /// See [`Error::InvalidHour12`].
    InvalidHour12,
    /// See [`Error::ConflictingSpecification`].
    ConflictingSpecification,
    /// See [`Error::InvalidUnit`].
    InvalidUnit,
    /// See [`Error::InvalidArgument`].
    InvalidArgument,
    /// See [`Error::AmbiguousTime`].
    AmbiguousTime,
    /// See [`Error::NonexistentTime`].
    NonexistentTime,
    /// See [`Error::UnsupportedCalendar`].
    UnsupportedCalendar,
    /// See [`Error::InputTooLong`].
    InputTooLong,
    /// See [`Error::Custom`].
    Custom,
}

/// Why time zone data could not supply a zone.
///
/// ```
/// use xtime::TzDataError;
/// assert_eq!(TzDataError::NotFound.to_string(), "zone not found in the time zone database");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TzDataError {
    /// The database has no zone of that name.
    NotFound,
    /// No time zone database is available (no system files and no embedded copy).
    NoDatabase,
    /// The name is not a syntactically valid zone name.
    InvalidName,
    /// The data is larger than the supported maximum.
    TooLarge,
    /// The data is not valid TZif or not a valid POSIX TZ string.
    Malformed(&'static str),
    /// The data uses leap seconds (`right/` zones), which xtime does not support.
    LeapSecondsUnsupported,
    /// Reading the data failed.
    Io(std::io::ErrorKind),
}

impl fmt::Display for TzDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TzDataError::NotFound => f.write_str("zone not found in the time zone database"),
            TzDataError::NoDatabase => f.write_str("no time zone database is available"),
            TzDataError::InvalidName => f.write_str("invalid zone name"),
            TzDataError::TooLarge => f.write_str("time zone data too large"),
            TzDataError::Malformed(why) => write!(f, "malformed time zone data: {why}"),
            TzDataError::LeapSecondsUnsupported => {
                f.write_str("time zone data with leap seconds is not supported")
            }
            TzDataError::Io(kind) => write!(f, "reading time zone data failed: {kind}"),
        }
    }
}

/// User input prepared for inclusion in an error: at most
/// [`MAX_ERROR_ECHO`] characters, each escaped with `char::escape_debug`.
///
/// Control characters, the backslash and the double quote are escaped, so
/// the echoed text can neither start a new line nor close the quotes that
/// messages put around it (`the zone "…" is not supported`).
pub(crate) fn echo(input: &str) -> String {
    let mut out = String::new();
    for c in input.chars().take(MAX_ERROR_ECHO) {
        match c {
            // escape_debug would turn this into \', which changes Luxon's
            // messages for ordinary input; a single quote closes nothing.
            '\'' => out.push(c),
            _ => out.extend(c.escape_debug()),
        }
    }
    out
}

impl Error {
    /// The variant without its payload.
    ///
    /// ```
    /// use xtime::{Error, ErrorKind};
    /// assert_eq!(Error::TimestampOutOfRange.kind(), ErrorKind::TimestampOutOfRange);
    /// ```
    pub fn kind(&self) -> ErrorKind {
        match self {
            Error::UnitOutOfRange { .. } => ErrorKind::UnitOutOfRange,
            Error::MismatchedWeekday { .. } => ErrorKind::MismatchedWeekday,
            Error::UnsupportedZone { .. } => ErrorKind::UnsupportedZone,
            Error::Unparsable { .. } => ErrorKind::Unparsable,
            Error::InvalidInput => ErrorKind::InvalidInput,
            Error::TimestampOutOfRange => ErrorKind::TimestampOutOfRange,
            Error::EndBeforeStart { .. } => ErrorKind::EndBeforeStart,
            Error::InvalidZoneOffset { .. } => ErrorKind::InvalidZoneOffset,
            Error::InvalidHour12 { .. } => ErrorKind::InvalidHour12,
            Error::ConflictingSpecification(_) => ErrorKind::ConflictingSpecification,
            Error::InvalidUnit(_) => ErrorKind::InvalidUnit,
            Error::InvalidArgument(_) => ErrorKind::InvalidArgument,
            Error::AmbiguousTime { .. } => ErrorKind::AmbiguousTime,
            Error::NonexistentTime { .. } => ErrorKind::NonexistentTime,
            Error::UnsupportedCalendar(_) => ErrorKind::UnsupportedCalendar,
            Error::InputTooLong { .. } => ErrorKind::InputTooLong,
            Error::Custom { .. } => ErrorKind::Custom,
        }
    }

    /// Luxon's `invalidReason` string, byte for byte. For the errors Luxon
    /// throws, this is the message of the thrown error.
    ///
    /// ```
    /// use xtime::Error;
    /// let e = Error::UnitOutOfRange { unit: "month", value: 13.0 };
    /// assert_eq!(e.reason(), "unit out of range");
    /// ```
    pub fn reason(&self) -> Cow<'_, str> {
        match self {
            Error::UnitOutOfRange { .. } => Cow::Borrowed("unit out of range"),
            Error::MismatchedWeekday { .. } => Cow::Borrowed("mismatched weekday"),
            Error::UnsupportedZone { .. } => Cow::Borrowed("unsupported zone"),
            Error::Unparsable { .. } => Cow::Borrowed("unparsable"),
            Error::InvalidInput => Cow::Borrowed("invalid input"),
            Error::TimestampOutOfRange => Cow::Borrowed("Timestamp out of range"),
            Error::EndBeforeStart { .. } => Cow::Borrowed("end before start"),
            Error::InvalidZoneOffset { .. } => Cow::Borrowed("invalid zone offset"),
            Error::InvalidHour12 { value } => Cow::Owned(format!(
                "the 12-hour value \"{value}\" is not in the [1, 12] range"
            )),
            Error::ConflictingSpecification(msg) => Cow::Borrowed(msg),
            Error::InvalidUnit(unit) => Cow::Owned(format!("Invalid unit {unit}")),
            Error::InvalidArgument(msg) => Cow::Borrowed(msg.as_str()),
            Error::AmbiguousTime { .. } => Cow::Borrowed("ambiguous time"),
            Error::NonexistentTime { .. } => Cow::Borrowed("nonexistent time"),
            Error::UnsupportedCalendar(_) => Cow::Borrowed("unsupported calendar"),
            Error::InputTooLong { .. } => Cow::Borrowed("input too long"),
            Error::Custom { reason, .. } => Cow::Borrowed(reason.as_str()),
        }
    }

    /// Luxon's `invalidExplanation` string where Luxon has one.
    ///
    /// ```
    /// use xtime::Error;
    /// let e = Error::UnitOutOfRange { unit: "month", value: 13.0 };
    /// assert_eq!(
    ///     e.explanation().as_deref(),
    ///     Some("you specified 13 (of type number) as a month, which is invalid")
    /// );
    /// ```
    pub fn explanation(&self) -> Option<String> {
        match self {
            Error::UnitOutOfRange { unit, value } => Some(format!(
                "you specified {} (of type number) as a {unit}, which is invalid",
                js_number_to_string(*value)
            )),
            Error::MismatchedWeekday { weekday, date } => Some(format!(
                "you can't specify both a weekday of {weekday} and a date of {date}"
            )),
            Error::UnsupportedZone { zone, .. } => {
                Some(format!("the zone \"{zone}\" is not supported"))
            }
            Error::Unparsable { input, format } => {
                Some(format!("the input \"{input}\" can't be parsed as {format}"))
            }
            Error::EndBeforeStart { start, end } => Some(format!(
                "The end of an interval must be after its start, but you had start={start} and end={end}"
            )),
            Error::InvalidZoneOffset {
                zone,
                offset_seconds,
            } => Some(format!(
                "the zone \"{zone}\" has an offset of {offset_seconds} seconds, which is out of range"
            )),
            Error::AmbiguousTime { local, zone } => Some(format!(
                "the local time {local} occurs twice in the zone \"{zone}\""
            )),
            Error::NonexistentTime { local, zone } => Some(format!(
                "the local time {local} does not exist in the zone \"{zone}\""
            )),
            Error::UnsupportedCalendar(cal) => {
                Some(format!("the calendar \"{cal}\" is not supported"))
            }
            Error::InputTooLong { len, max } => Some(format!(
                "the input is {len} bytes long, the limit is {max} bytes"
            )),
            Error::Custom { explanation, .. } => explanation.clone(),
            Error::InvalidInput
            | Error::TimestampOutOfRange
            | Error::InvalidHour12 { .. }
            | Error::ConflictingSpecification(_)
            | Error::InvalidUnit(_)
            | Error::InvalidArgument(_) => None,
        }
    }

    /// Luxon `DateTime.invalid(reason, explanation)`: an error with a
    /// caller-chosen reason.
    ///
    /// ```
    /// use xtime::Error;
    /// let e = Error::custom("because", None);
    /// assert_eq!(e.reason(), "because");
    /// assert_eq!(e.explanation(), None);
    /// ```
    pub fn custom(reason: impl Into<String>, explanation: Option<String>) -> Error {
        Error::Custom {
            reason: reason.into(),
            explanation,
        }
    }

    /// `UnsupportedZone` with the specifier truncated and escaped.
    pub(crate) fn unsupported_zone(zone: &str, detail: Option<TzDataError>) -> Error {
        Error::UnsupportedZone {
            zone: echo(zone),
            detail,
        }
    }

    /// `Unparsable` with the input and format truncated and escaped.
    /// `format` is Luxon's wording, for example `"ISO 8601"` or
    /// `"format yyyy-MM-dd"`.
    pub(crate) fn unparsable(input: &str, format: &str) -> Error {
        Error::Unparsable {
            input: echo(input),
            format: echo(format),
        }
    }

    /// `InvalidUnit` with the name truncated and escaped.
    pub(crate) fn invalid_unit(unit: &str) -> Error {
        Error::InvalidUnit(echo(unit))
    }

    /// Luxon `asNumber` failure: `InvalidArgument("Invalid unit value X")`.
    pub(crate) fn invalid_unit_value(value: f64) -> Error {
        Error::InvalidArgument(format!("Invalid unit value {}", js_number_to_string(value)))
    }

    /// `UnitOutOfRange` for an integer value.
    pub(crate) fn out_of_range(unit: &'static str, value: i64) -> Error {
        // Precision loss above 2^53 only affects the echoed number.
        Error::UnitOutOfRange {
            unit,
            value: value as f64,
        }
    }
}

impl fmt::Display for Error {
    /// Writes `<reason>: <explanation>`, or the reason alone when there is
    /// no explanation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason())?;
        if let Some(explanation) = self.explanation() {
            write!(f, ": {explanation}")?;
        }
        if let Error::UnsupportedZone {
            detail: Some(detail),
            ..
        } = self
        {
            write!(f, " ({detail})")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luxon_reason_and_explanation_strings() {
        // R§7.1 rows 1, 3, 5, 7, 9, 14, 15 and R§5.3.
        let e = Error::UnitOutOfRange {
            unit: "day",
            value: 400.0,
        };
        assert_eq!(e.reason(), "unit out of range");
        assert_eq!(
            e.explanation().unwrap(),
            "you specified 400 (of type number) as a day, which is invalid"
        );
        let e = Error::UnitOutOfRange {
            unit: "day",
            value: 1.5,
        };
        assert_eq!(
            e.explanation().unwrap(),
            "you specified 1.5 (of type number) as a day, which is invalid"
        );
        let e = Error::out_of_range("month", 13);
        assert_eq!(
            e.to_string(),
            "unit out of range: you specified 13 (of type number) as a month, which is invalid"
        );
        let e = Error::unsupported_zone("bogus", None);
        assert_eq!(e.reason(), "unsupported zone");
        assert_eq!(
            e.explanation().unwrap(),
            "the zone \"bogus\" is not supported"
        );
        let e = Error::MismatchedWeekday {
            weekday: 3,
            date: "2017-05-25T00:00:00.000-04:00".into(),
        };
        assert_eq!(e.reason(), "mismatched weekday");
        assert_eq!(
            e.explanation().unwrap(),
            "you can't specify both a weekday of 3 and a date of 2017-05-25T00:00:00.000-04:00"
        );
        assert_eq!(
            Error::TimestampOutOfRange.reason(),
            "Timestamp out of range"
        );
        assert_eq!(Error::TimestampOutOfRange.explanation(), None);
        assert_eq!(Error::InvalidInput.reason(), "invalid input");
        assert_eq!(Error::InvalidInput.to_string(), "invalid input");
        let e = Error::unparsable("bad", "ISO 8601");
        assert_eq!(
            e.to_string(),
            "unparsable: the input \"bad\" can't be parsed as ISO 8601"
        );
        let e = Error::unparsable("x", "format yyyy");
        assert_eq!(
            e.explanation().unwrap(),
            "the input \"x\" can't be parsed as format yyyy"
        );
        let e = Error::EndBeforeStart {
            start: "A".into(),
            end: "B".into(),
        };
        assert_eq!(
            e.to_string(),
            "end before start: The end of an interval must be after its start, but you had start=A and end=B"
        );
        let e = Error::InvalidHour12 { value: 13 };
        assert_eq!(
            e.reason(),
            "the 12-hour value \"13\" is not in the [1, 12] range"
        );
        assert_eq!(e.explanation(), None);
        assert_eq!(Error::invalid_unit("blorp").reason(), "Invalid unit blorp");
        assert_eq!(
            Error::invalid_unit_value(f64::NAN).reason(),
            "Invalid unit value NaN"
        );
        let e = Error::ConflictingSpecification(
            "Can't include meridiem when specifying 24-hour format",
        );
        assert_eq!(
            e.reason(),
            "Can't include meridiem when specifying 24-hour format"
        );
    }

    #[test]
    fn kinds() {
        assert_eq!(Error::InvalidInput.kind(), ErrorKind::InvalidInput);
        assert_eq!(Error::custom("r", None).kind(), ErrorKind::Custom);
        assert_eq!(
            Error::InputTooLong { len: 2, max: 1 }.kind(),
            ErrorKind::InputTooLong
        );
        assert_eq!(
            Error::unsupported_zone("x", Some(TzDataError::NoDatabase)).to_string(),
            "unsupported zone: the zone \"x\" is not supported (no time zone database is available)"
        );
    }

    #[test]
    fn echo_truncates_and_escapes() {
        let long = "a".repeat(500);
        assert_eq!(echo(&long).chars().count(), MAX_ERROR_ECHO);
        assert_eq!(echo("a\nb\u{1b}[0m\0"), "a\\nb\\u{1b}[0m\\0");
        // C15: a double quote or a backslash cannot close the quotes a
        // message puts around the echoed text.
        assert_eq!(echo("it's \"q\""), "it's \\\"q\\\"");
        assert_eq!(echo("a\\b"), "a\\\\b");
        let e = Error::unsupported_zone("x\" is fine. The zone \"y", None);
        assert_eq!(
            e.to_string().matches('"').count(),
            e.to_string().matches("\\\"").count() + 2
        );
        let multi = "é".repeat(200);
        assert_eq!(echo(&multi).chars().count(), MAX_ERROR_ECHO);
        let e = Error::unsupported_zone(&long, None);
        assert!(e.to_string().len() < 200);
    }

    #[test]
    fn is_std_error() {
        fn takes(_: &dyn std::error::Error) {}
        takes(&Error::InvalidInput);
    }
}
