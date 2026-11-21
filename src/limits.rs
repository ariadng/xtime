// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Every input cap and range limit of the crate, as named constants.
//!
//! Nothing in the crate allocates, loops or reads in proportion to an input
//! without first comparing against one of these values.

/// Largest valid instant in epoch milliseconds (and the negated smallest).
pub(crate) const MAX_TS: i64 = 8_640_000_000_000_000;
/// Largest absolute UTC offset, in seconds, that any zone may report.
pub(crate) const MAX_OFFSET_SECS: i32 = 100 * 3600 - 1;
/// Largest absolute offset of a fixed zone, in minutes (`UTC+99:59`).
pub(crate) const MAX_FIXED_OFFSET_MIN: i32 = 99 * 60 + 59;
/// Largest absolute local wall-clock value in milliseconds.
pub(crate) const MAX_LOCAL_MS: i64 = MAX_TS + 100 * 3_600_000;
/// Bytes: ISO, RFC 2822, HTTP, SQL, ISO duration, zone specifier.
pub(crate) const MAX_TEXT_INPUT: usize = 1024;
/// Bytes: ISO interval text.
pub(crate) const MAX_INTERVAL_INPUT: usize = 2 * MAX_TEXT_INPUT + 1;
/// Bytes: text given to `from_format`.
pub(crate) const MAX_FORMAT_INPUT: usize = 2048;
/// Bytes: format string given to `from_format`, `to_format`, `TokenParser`.
pub(crate) const MAX_FORMAT_STRING: usize = 1024;
/// Tokens in one parse format.
pub(crate) const MAX_PARSE_TOKENS: usize = 256;
/// Bytes in an IANA zone name.
pub(crate) const MAX_ZONE_NAME: usize = 255;
/// `/`-separated components in an IANA zone name.
pub(crate) const MAX_ZONE_COMPONENTS: usize = 4;
/// Bytes in a locale tag.
pub(crate) const MAX_LOCALE_TAG: usize = 64;
/// Bytes in a TZif file (1 MiB).
pub(crate) const MAX_TZIF_FILE: usize = 1 << 20;
/// Transition records in a TZif block.
pub(crate) const MAX_TZIF_TRANSITIONS: usize = 4096;
/// Local time type records in a TZif block.
pub(crate) const MAX_TZIF_TYPES: usize = 256;
/// Bytes of abbreviation text in a TZif block.
pub(crate) const MAX_TZIF_ABBREV_BYTES: usize = 1024;
/// Bytes in a TZif footer (POSIX TZ string).
pub(crate) const MAX_TZIF_FOOTER: usize = 256;
/// Entries in the zone cache.
pub(crate) const MAX_ZONE_CACHE: usize = 2048;
/// Entries in the locale registry.
pub(crate) const MAX_LOCALES: usize = 1024;
/// Bytes: one string (a name or a pattern) of a registered locale.
pub(crate) const MAX_LOCALE_STRING: usize = 256;
/// Bytes: all strings of one registered locale together.
pub(crate) const MAX_LOCALE_DATA: usize = 65_536;
/// Bytes: the separator given to `Interval::to_format_with`.
pub(crate) const MAX_SEPARATOR: usize = 64;
/// Bytes read from one environment variable.
pub(crate) const MAX_ENV_VALUE: usize = 4096;
/// Characters of user input repeated in an error.
pub(crate) const MAX_ERROR_ECHO: usize = 120;
/// Largest absolute year accepted by the day-number functions of `math`.
pub(crate) const MAX_MATH_YEAR: i64 = 400_000;
