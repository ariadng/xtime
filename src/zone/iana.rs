// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP1
//! IANA zones: `IanaZone`, the parsed zone data `TzInfo`, and the lookups of
//! offsets and local times.

use super::posix::{PosixTz, parse_posix_tz};
use super::{LocalResolution, OffsetNameFormat, TzDataSource, TzSource, Zone, ZoneKind};
use crate::error::{Error, Result, TzDataError};
use crate::isofmt::write_offset;
use crate::limits::{MAX_LOCAL_MS, MAX_TZIF_FOOTER};
use crate::locale::Locale;
use crate::options::OffsetStyle;
use std::sync::Arc;

/// Every offset a `TzInfo` can hold lies strictly inside this many seconds
/// (26 hours; the TZif reader and the POSIX TZ parser both enforce it).
const OFFSET_BOUND: i64 = 93_600;

/// Upper bound on the periods of constant offset examined around one local
/// time. A real zone has at most three within the 52-hour window; the bound
/// only matters for hostile data.
///
/// A file with more than 64 transitions inside one 52-hour window (the
/// reader allows 4 096 transitions, one second apart at the closest) is
/// examined only up to the 64th period. `resolve_local` may then report
/// `Unique` for a wall time that occurs more often, or a gap where a later
/// period would have matched. Every answer is still in range and
/// self-consistent: an instant it names lies in a period with exactly the
/// offset it names. The bound keeps one lookup at a few hundred steps
/// whatever the file holds.
const MAX_SEGMENTS: usize = 64;

/// Parsed data of one zone (a TZif block).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct TzInfo {
    /// Transition instants in Unix seconds, ascending.
    pub transitions: Box<[i64]>,
    /// For each transition, the index into `types` in effect from it.
    pub type_idx: Box<[u8]>,
    /// Local time types.
    pub types: Box<[LocalType]>,
    /// Abbreviation text the types point into.
    pub abbrevs: Box<str>,
    /// Rule for instants after the last transition.
    pub footer: Option<PosixTz>,
    /// TZif version (1 to 4).
    #[allow(dead_code)] // Part of the WP1 interface; read by tests only so far.
    pub version: u8,
    /// Index into `types` of the type in effect before the first transition.
    pub initial_type: u8,
}

/// One local time type of a TZif block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LocalType {
    /// Offset east of UTC in seconds.
    pub utoff: i32,
    /// Daylight saving time flag.
    pub is_dst: bool,
    /// Start of the abbreviation in the abbreviation text.
    pub abbr_start: u16,
    /// Length of the abbreviation in bytes.
    pub abbr_len: u8,
}

/// The offset in effect at an instant.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OffsetInfo<'a> {
    /// Offset east of UTC in seconds.
    pub utoff: i32,
    /// Daylight saving time flag.
    #[allow(dead_code)] // Part of the WP1 interface; for the offset names of WP7.
    pub is_dst: bool,
    /// Abbreviation such as `EST`.
    pub abbr: &'a str,
}

/// [`super::LocalResolution`] in seconds, as the table lookup produces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LocalResolutionSecs {
    /// The local time exists once: `(unix seconds, offset)`.
    Unique(i64, i32),
    /// The local time occurs twice: earlier and later `(unix seconds, offset)`.
    Ambiguous((i64, i32), (i64, i32)),
    /// The local time does not exist: offsets before and after the gap.
    Gap(i32, i32),
}

impl TzInfo {
    /// Data for a zone that follows a POSIX TZ rule and has no table.
    pub(crate) fn from_posix(rule: PosixTz) -> TzInfo {
        let (utoff, abbr) = rule.standard();
        let abbr_len = u8::try_from(abbr.len()).unwrap_or(0);
        let abbrevs: Box<str> = abbr.into();
        TzInfo {
            transitions: Box::default(),
            type_idx: Box::default(),
            types: Box::new([LocalType {
                utoff,
                is_dst: false,
                abbr_start: 0,
                abbr_len,
            }]),
            abbrevs,
            footer: Some(rule),
            version: 3,
            initial_type: 0,
        }
    }

    /// The offset of a local time type; UTC for an index that does not
    /// exist (the reader guarantees it does).
    fn type_info(&self, index: u8) -> OffsetInfo<'_> {
        match self.types.get(usize::from(index)) {
            Some(t) => {
                let start = usize::from(t.abbr_start);
                let end = start.saturating_add(usize::from(t.abbr_len));
                OffsetInfo {
                    utoff: t.utoff,
                    is_dst: t.is_dst,
                    abbr: self.abbrevs.get(start..end).unwrap_or(""),
                }
            }
            None => OffsetInfo {
                utoff: 0,
                is_dst: false,
                abbr: "UTC",
            },
        }
    }

    /// The offset in effect at an instant (binary search, then the footer rule).
    pub(crate) fn offset_at(&self, unix_secs: i64) -> OffsetInfo<'_> {
        // Number of transitions at or before the instant.
        let passed = self.transitions.partition_point(|&t| t <= unix_secs);
        if passed == self.transitions.len() {
            if let Some(footer) = &self.footer {
                return footer.offset_at(unix_secs);
            }
        }
        match passed.checked_sub(1).and_then(|i| self.type_idx.get(i)) {
            Some(&index) => self.type_info(index),
            None => self.type_info(self.initial_type),
        }
    }

    /// The first instant after `unix_secs` at which the table or the footer
    /// rule switches to another local time type.
    fn next_transition_after(&self, unix_secs: i64) -> Option<i64> {
        let passed = self.transitions.partition_point(|&t| t <= unix_secs);
        match self.transitions.get(passed) {
            Some(&t) => Some(t),
            None => self.footer.as_ref()?.next_transition_after(unix_secs),
        }
    }

    /// The instants a local time maps to.
    ///
    /// An instant `t` shows the local time `L` exactly when
    /// `t = L - offset(t)`. Every offset is inside ±26 hours, so `t` lies in
    /// a 52-hour window around `L`; the periods of constant offset that
    /// intersect the window are walked in order (at most `MAX_SEGMENTS`).
    pub(crate) fn resolve_local(&self, local_secs: i64) -> LocalResolutionSecs {
        // Keeps every sum below far inside i64.
        let local = local_secs.clamp(-(MAX_LOCAL_MS / 1000), MAX_LOCAL_MS / 1000);
        let lo = local.saturating_sub(OFFSET_BOUND);
        let hi = local.saturating_add(OFFSET_BOUND);

        let first_offset = self.offset_at(lo).utoff;
        let mut seg_start = lo;
        let mut seg_offset = first_offset;
        let mut earliest: Option<(i64, i32)> = None;
        let mut latest: Option<(i64, i32)> = None;
        let mut gap: Option<(i32, i32)> = None;

        for _ in 0..MAX_SEGMENTS {
            let next = self.next_transition_after(seg_start).filter(|&t| t <= hi);
            let seg_end = next.unwrap_or(i64::MAX);
            let candidate = local.saturating_sub(i64::from(seg_offset));
            if seg_start <= candidate && candidate < seg_end {
                if earliest.is_none() {
                    earliest = Some((candidate, seg_offset));
                }
                latest = Some((candidate, seg_offset));
            }
            let Some(boundary) = next else {
                break;
            };
            let after = self.offset_at(boundary).utoff;
            // The clocks jump forward at `boundary`: local times from
            // `boundary + before` up to `boundary + after` do not exist.
            let skipped_from = boundary.saturating_add(i64::from(seg_offset));
            let skipped_to = boundary.saturating_add(i64::from(after));
            if gap.is_none() && skipped_from <= local && local < skipped_to {
                gap = Some((seg_offset, after));
            }
            seg_start = boundary;
            seg_offset = after;
        }

        match (earliest, latest) {
            (Some(a), Some(b)) if a.0 == b.0 => LocalResolutionSecs::Unique(a.0, a.1),
            (Some(a), Some(b)) => LocalResolutionSecs::Ambiguous(a, b),
            _ => {
                let (before, after) = gap.unwrap_or((first_offset, seg_offset));
                LocalResolutionSecs::Gap(before, after)
            }
        }
    }

    /// The standard-time offset the zone ends on: that of the footer rule,
    /// else of the last table entry, else of the initial type.
    fn standard_offset(&self) -> i32 {
        match &self.footer {
            Some(footer) => footer.standard().0,
            None => {
                let index = self.type_idx.last().copied().unwrap_or(self.initial_type);
                self.type_info(index).utoff
            }
        }
    }
}

/// Name of a zone that is only known by the bytes of `/etc/localtime`.
pub(crate) const UNKNOWN_ZONE: &str = "Etc/Unknown";

/// A zone of the IANA time zone database.
///
/// ```
/// use xtime::{IanaZone, Zone};
/// // A zone that needs no database: built from a POSIX TZ rule.
/// let zone = IanaZone::from_posix_tz("CET-1CEST,M3.5.0,M10.5.0/3").unwrap();
/// assert_eq!(zone.offset(1_577_836_800_000), 60.0); // 2020-01-01
/// assert_eq!(zone.offset(1_593_561_600_000), 120.0); // 2020-07-01
/// assert!(!zone.is_universal());
/// ```
#[derive(Debug, Clone)]
pub struct IanaZone {
    name: Arc<str>,
    data: Arc<TzInfo>,
    source: TzDataSource,
    /// The name is not one a reader could look up (a POSIX TZ string, or
    /// `Etc/Unknown`): extended ISO output prints the numeric offset in the
    /// bracket instead.
    numeric_bracket: bool,
    /// The name as the caller spelled it, when that is what the zone
    /// reports (`LuxonReference::Release372`: the published release does
    /// not put names into their canonical spelling). `name` stays the
    /// canonical name, which the data tables are keyed by.
    label: Option<Arc<str>>,
}

impl IanaZone {
    /// The name the zone reports.
    fn shown_name(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.name)
    }

    /// Luxon `IANAZone.create`: the zone with the given name, looked up in
    /// the configured source (`Settings::tz_source`). Names are matched
    /// ignoring case and reported in canonical case. Under
    /// [`LuxonReference::Release372`](crate::LuxonReference) the zone
    /// reports the name as it was given (`america/new_york`), and two
    /// spellings of one zone are not equal, as in the published release.
    ///
    /// Loaded zones are cached under their canonical name (at most 2 048;
    /// further zones are loaded on every use). A name that does not
    /// resolve is not remembered, and a cached zone is not re-read when
    /// its file changes: call [`IanaZone::reset_cache`] after a tzdata
    /// update. A name in another case than the canonical one is resolved
    /// by listing directories the first time; the canonical name that
    /// exact spelling resolved to is then remembered (at most 2 048
    /// spellings, also until [`IanaZone::reset_cache`]).
    ///
    /// With `TzSource::Auto` the embedded database is asked only when the
    /// system has no such zone or no database; a system file that is
    /// there but damaged is an error.
    ///
    /// `Factory`, the placeholder of the database for "no zone chosen", is
    /// not a zone (ICU and Luxon refuse it too).
    ///
    /// The Windows device names (`CON`, `NUL`, `COM1`, … with or without
    /// an extension) are never zone names, on any platform.
    ///
    /// ```
    /// use xtime::{ErrorKind, IanaZone, Zone};
    /// match IanaZone::create("europe/paris") {
    ///     Ok(zone) => {
    ///         assert_eq!(zone.name(), "Europe/Paris");
    ///         assert_eq!(zone.offset(1_593_561_600_000), 120.0); // 2020-07-01
    ///     }
    ///     // No time zone database on this machine and none embedded.
    ///     Err(e) => assert_eq!(e.kind(), ErrorKind::UnsupportedZone),
    /// }
    /// assert!(IanaZone::create("../../etc/passwd").is_err());
    /// assert!(IanaZone::create("Factory").is_err());
    /// ```
    pub fn create(name: &str) -> Result<IanaZone> {
        IanaZone::create_in(name, &crate::settings::ctx().tz_source)
    }

    /// [`IanaZone::create`] against an explicit source (no settings read).
    pub(crate) fn create_in(name: &str, source: &TzSource) -> Result<IanaZone> {
        match super::db::load_zone(name, source) {
            Ok((canonical, data, source)) => {
                // The published 3.7.2 release keeps the name as typed.
                let label = if *canonical != *name && crate::settings::release372() {
                    Some(Arc::from(name))
                } else {
                    None
                };
                Ok(IanaZone {
                    name: canonical,
                    data,
                    source,
                    numeric_bracket: false,
                    label,
                })
            }
            Err(detail) => Err(Error::unsupported_zone(name, Some(detail))),
        }
    }

    /// Luxon `IANAZone.isValidZone`: `true` when the name resolves.
    ///
    /// ```
    /// use xtime::IanaZone;
    /// assert!(!IanaZone::is_valid_zone("Fantasia/Castle"));
    /// assert!(!IanaZone::is_valid_zone("/etc/passwd"));
    /// assert!(!IanaZone::is_valid_zone(""));
    /// ```
    pub fn is_valid_zone(name: &str) -> bool {
        IanaZone::create(name).is_ok()
    }

    /// Luxon `IANAZone.normalizeZone`: the canonical-case name, or `None`
    /// when the zone is unknown.
    ///
    /// ```
    /// use xtime::IanaZone;
    /// assert_eq!(IanaZone::normalize_zone("Fantasia/Castle"), None);
    /// if IanaZone::is_valid_zone("America/New_York") {
    ///     assert_eq!(
    ///         IanaZone::normalize_zone("america/new_york").as_deref(),
    ///         Some("America/New_York")
    ///     );
    /// }
    /// ```
    pub fn normalize_zone(name: &str) -> Option<String> {
        IanaZone::create(name).ok().map(|z| z.name.to_string())
    }

    /// Luxon `IANAZone.resetCache`: empties the zone cache and forgets the
    /// detected system zone.
    ///
    /// ```
    /// xtime::IanaZone::reset_cache();
    /// ```
    pub fn reset_cache() {
        super::db::reset_cache();
    }

    /// Builds a zone from caller-supplied TZif bytes, through the same
    /// hardened parser as every other source (extension).
    ///
    /// The name is a label and must be a syntactically valid zone name.
    /// Bytes that are not a valid TZif file (at most 1 MiB, no leap
    /// seconds) give `Error::UnsupportedZone` with the reason attached.
    ///
    /// The label is printed as it is in the bracket of extended ISO output
    /// (`[My/Zone]`); whether a reader can resolve it is up to the caller.
    /// The one exception is the label `Etc/Unknown`, which no reader can
    /// resolve: it prints the numeric offset, as
    /// [`IanaZone::from_posix_tz`] zones do.
    ///
    /// ```
    /// use xtime::{Error, IanaZone, TzDataError};
    /// let err = IanaZone::from_tzif_bytes("My/Zone", b"not a TZif file").unwrap_err();
    /// assert!(matches!(
    ///     err,
    ///     Error::UnsupportedZone { detail: Some(TzDataError::Malformed(_)), .. }
    /// ));
    /// ```
    pub fn from_tzif_bytes(name: &str, bytes: &[u8]) -> Result<IanaZone> {
        let load = || -> std::result::Result<TzInfo, TzDataError> {
            super::db::validate_zone_name(name)?;
            super::tzif::parse_tzif(bytes)
        };
        match load() {
            Ok(data) => Ok(IanaZone {
                name: name.into(),
                data: Arc::new(data),
                source: TzDataSource::User,
                numeric_bracket: name.eq_ignore_ascii_case(UNKNOWN_ZONE),
                label: None,
            }),
            Err(detail) => Err(Error::unsupported_zone(name, Some(detail))),
        }
    }

    /// Builds a zone from a POSIX TZ string such as
    /// `"EST5EDT,M3.2.0,M11.1.0"` (extension). The zone is named after the
    /// string.
    ///
    /// A TZ string is not a zone name a reader could look up, and most are
    /// not even valid inside the `[...]` of RFC 9557. So
    /// [`Zone::iana_name_at`], which extended ISO output prints in the
    /// bracket, is the numeric offset in effect (`+02:00`) for such a
    /// zone, as for a fixed-offset zone, and the text parses back.
    /// [`Zone::iana_name`], which has no instant to go by, is the offset
    /// of standard time.
    ///
    /// ```
    /// use xtime::{IanaZone, TzDataSource, Zone};
    /// let zone = IanaZone::from_posix_tz("EST5EDT,M3.2.0,M11.1.0").unwrap();
    /// assert_eq!(zone.name(), "EST5EDT,M3.2.0,M11.1.0");
    /// assert_eq!(zone.source(), TzDataSource::User);
    /// assert_eq!(zone.offset_seconds(1_583_650_799_000), -18_000); // 2020-03-08T06:59:59Z
    /// assert_eq!(zone.offset_seconds(1_583_650_800_000), -14_400);
    /// assert_eq!(zone.iana_name_at(1_583_650_800_000), "-04:00");
    /// assert_eq!(zone.iana_name(), "-05:00");
    /// assert!(IanaZone::from_posix_tz("no such rule").is_err());
    /// ```
    pub fn from_posix_tz(tz: &str) -> Result<IanaZone> {
        if tz.len() > MAX_TZIF_FOOTER {
            return Err(Error::InputTooLong {
                len: tz.len(),
                max: MAX_TZIF_FOOTER,
            });
        }
        match parse_posix_tz(tz.as_bytes()) {
            Ok(rule) => Ok(IanaZone {
                name: tz.into(),
                data: Arc::new(TzInfo::from_posix(rule)),
                source: TzDataSource::User,
                numeric_bracket: true,
                label: None,
            }),
            Err(detail) => Err(Error::unsupported_zone(tz, Some(detail))),
        }
    }

    /// Where the data of this zone came from (extension).
    ///
    /// ```
    /// use xtime::{IanaZone, TzDataSource};
    /// let zone = IanaZone::from_posix_tz("UTC0").unwrap();
    /// assert_eq!(zone.source(), TzDataSource::User);
    /// ```
    pub fn source(&self) -> TzDataSource {
        self.source
    }
}

impl PartialEq for IanaZone {
    /// Same name and same zone data (where the data came from does not
    /// matter).
    fn eq(&self, other: &IanaZone) -> bool {
        self.shown_name() == other.shown_name()
            && (Arc::ptr_eq(&self.data, &other.data) || self.data == other.data)
    }
}

impl Eq for IanaZone {}

impl Zone for IanaZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Iana
    }

    fn name(&self) -> String {
        self.shown_name().to_string()
    }

    /// The zone name. For a zone built from a POSIX TZ string, and for
    /// `Etc/Unknown`, the offset of standard time in the RFC 9557 numeric
    /// form (`+01:00`) instead: such a name cannot be looked up by a
    /// reader. Prefer [`Zone::iana_name_at`], which knows the instant.
    fn iana_name(&self) -> String {
        if self.numeric_bracket {
            numeric_name(self.data.standard_offset())
        } else {
            self.shown_name().to_string()
        }
    }

    /// The zone name. For a zone built from a POSIX TZ string, and for
    /// `Etc/Unknown`, the offset in effect at `ts` in the RFC 9557 numeric
    /// form (`+02:00`) instead, so that extended ISO output parses back.
    fn iana_name_at(&self, ts: i64) -> String {
        if self.numeric_bracket {
            numeric_name(self.offset_seconds(ts))
        } else {
            self.shown_name().to_string()
        }
    }

    fn is_universal(&self) -> bool {
        false
    }

    /// Same name and same zone data. Two zones that share a name but not
    /// their rules are different zones: one loaded from another directory,
    /// one built from bytes, or one loaded after the database changed.
    fn equals(&self, other: &dyn Zone) -> bool {
        other.__iana().is_some_and(|other| self == other)
    }

    fn __iana(&self) -> Option<&IanaZone> {
        Some(self)
    }

    fn offset_seconds(&self, ts: i64) -> i32 {
        self.data.offset_at(ts.div_euclid(1000)).utoff
    }

    fn offset_name(&self, ts: i64, format: OffsetNameFormat, locale: &Locale) -> Option<String> {
        let info = self.data.offset_at(ts.div_euclid(1000));
        Some(super::names::offset_name(&self.name, &info, format, locale))
    }

    /// The exact table search; see [`Zone::resolve_local`].
    ///
    /// At most 64 periods of constant offset around the wall time are
    /// examined. No real zone comes near that; for a constructed file with
    /// more, the answer is still in range and consistent with
    /// [`Zone::offset_seconds`], but it may name fewer instants than the
    /// file would allow.
    fn resolve_local(&self, local_ms: i64) -> LocalResolution {
        let local = local_ms.clamp(-MAX_LOCAL_MS, MAX_LOCAL_MS);
        // |local| <= 8.65e15 and |offset * 1000| < 9.4e7: no overflow.
        let instant = |offset: i32| local.saturating_sub(i64::from(offset).saturating_mul(1000));
        // Transitions fall on whole seconds, so the milliseconds do not
        // change the answer.
        match self.data.resolve_local(local.div_euclid(1000)) {
            LocalResolutionSecs::Unique(_, offset) => LocalResolution::Unique {
                ts: instant(offset),
                offset,
            },
            LocalResolutionSecs::Ambiguous((_, first), (_, second)) => LocalResolution::Ambiguous {
                earlier: (instant(first), first),
                later: (instant(second), second),
            },
            LocalResolutionSecs::Gap(offset_before, offset_after) => LocalResolution::Gap {
                offset_before,
                offset_after,
            },
        }
    }
}

/// An offset as the RFC 9557 numeric bracket content, `+05:30`.
fn numeric_name(offset_seconds: i32) -> String {
    let mut out = String::new();
    write_offset(&mut out, offset_seconds, OffsetStyle::Short);
    out
}

#[cfg(test)]
mod tests {
    use super::super::tzif::parse_tzif;
    use super::super::tzif::testdata::{v1, v2};
    use super::*;

    const H: i32 = 3600;

    fn posix(s: &str) -> TzInfo {
        TzInfo::from_posix(parse_posix_tz(s.as_bytes()).unwrap())
    }

    #[test]
    fn offset_lookup_in_table() {
        let info = parse_tzif(&v1(
            &[(100, 1), (200, 2), (300, 1)],
            &[(-17_762, 0, "LMT"), (-5 * H, 0, "EST"), (-4 * H, 1, "EDT")],
        ))
        .unwrap();
        for (t, abbr) in [
            (i64::MIN, "LMT"),
            (99, "LMT"),
            (100, "EST"),
            (199, "EST"),
            (200, "EDT"),
            (299, "EDT"),
            (300, "EST"),
            (i64::MAX, "EST"),
        ] {
            assert_eq!(info.offset_at(t).abbr, abbr, "t = {t}");
        }
        assert!(info.offset_at(250).is_dst);
        assert_eq!(info.offset_at(0).utoff, -17_762);
        assert_eq!(info.standard_offset(), -5 * H);
    }

    #[test]
    fn footer_takes_over_after_the_table() {
        let info = parse_tzif(&v2(
            &[(100, 1)],
            &[(-17_762, 0, "LMT"), (-5 * H, 0, "EST"), (-4 * H, 1, "EDT")],
            "EST5EDT,M3.2.0,M11.1.0",
        ))
        .unwrap();
        assert_eq!(info.offset_at(99).abbr, "LMT");
        // 2020-07-01 and 2020-12-01.
        assert_eq!(info.offset_at(1_593_561_600).utoff, -4 * H);
        assert_eq!(info.offset_at(1_606_780_800).utoff, -5 * H);
        assert_eq!(info.standard_offset(), -5 * H);
        // No transitions at all: the footer rules from the start.
        let info = parse_tzif(&v2(&[], &[(0, 0, "UTC")], "<+03>-3")).unwrap();
        assert_eq!(info.offset_at(0).utoff, 3 * H);
    }

    #[test]
    fn resolve_unique_gap_and_overlap() {
        let info = posix("EST5EDT,M3.2.0,M11.1.0");
        // 2020-03-08: 02:00 to 03:00 local does not exist.
        let midnight = 1_583_625_600; // 2020-03-08T00:00:00 as if UTC
        assert_eq!(
            info.resolve_local(midnight + 3600),
            LocalResolutionSecs::Unique(midnight + 3600 + 5 * 3600, -5 * H)
        );
        assert_eq!(
            info.resolve_local(midnight + 2 * 3600),
            LocalResolutionSecs::Gap(-5 * H, -4 * H)
        );
        assert_eq!(
            info.resolve_local(midnight + 3 * 3600 - 1),
            LocalResolutionSecs::Gap(-5 * H, -4 * H)
        );
        assert_eq!(
            info.resolve_local(midnight + 3 * 3600),
            LocalResolutionSecs::Unique(midnight + 3 * 3600 + 4 * 3600, -4 * H)
        );
        // 2020-11-01: 01:00 to 02:00 local happens twice.
        let midnight = 1_604_188_800;
        assert_eq!(
            info.resolve_local(midnight + 3599),
            LocalResolutionSecs::Unique(midnight + 3599 + 4 * 3600, -4 * H)
        );
        assert_eq!(
            info.resolve_local(midnight + 3600),
            LocalResolutionSecs::Ambiguous(
                (midnight + 3600 + 4 * 3600, -4 * H),
                (midnight + 3600 + 5 * 3600, -5 * H)
            )
        );
        assert_eq!(
            info.resolve_local(midnight + 7199),
            LocalResolutionSecs::Ambiguous(
                (midnight + 7199 + 4 * 3600, -4 * H),
                (midnight + 7199 + 5 * 3600, -5 * H)
            )
        );
        assert_eq!(
            info.resolve_local(midnight + 7200),
            LocalResolutionSecs::Unique(midnight + 7200 + 5 * 3600, -5 * H)
        );
    }

    #[test]
    fn resolve_across_a_whole_skipped_day() {
        // Like Pacific/Apia at the end of 2011: from -10:00 to +14:00.
        let jump = 1_325_239_200; // 2011-12-30T10:00:00Z
        let info = parse_tzif(&v1(
            &[(jump, 1)],
            &[(-10 * H, 1, "-10"), (14 * H, 1, "+14")],
        ))
        .unwrap();
        let dec30_noon = 1_325_246_400; // 2011-12-30T12:00:00 as if UTC
        assert_eq!(
            info.resolve_local(dec30_noon),
            LocalResolutionSecs::Gap(-10 * H, 14 * H)
        );
        let dec29_last = 1_325_203_199; // 2011-12-29T23:59:59
        assert_eq!(
            info.resolve_local(dec29_last),
            LocalResolutionSecs::Unique(jump - 1, -10 * H)
        );
        let dec31_first = 1_325_289_600; // 2011-12-31T00:00:00
        assert_eq!(
            info.resolve_local(dec31_first),
            LocalResolutionSecs::Unique(jump, 14 * H)
        );
    }

    #[test]
    fn resolve_agrees_with_offset_at() {
        // Every instant maps to a local time that resolves back to it.
        for rule in [
            "EST5EDT,M3.2.0,M11.1.0",
            "AEST-10AEDT,M10.1.0,M4.1.0/3",
            "<+1030>-10:30<+11>-11,M10.1.0,M4.1.0",
            "<-02>2<-01>,M3.5.0/-1,M10.5.0/0",
            "XXX5YYY,0/0,J365/25",
        ] {
            let info = posix(rule);
            let mut t = 1_577_836_800; // 2020-01-01
            while t < 1_640_995_200 {
                let offset = info.offset_at(t).utoff;
                let local = t + i64::from(offset);
                match info.resolve_local(local) {
                    LocalResolutionSecs::Unique(ts, off) => {
                        assert_eq!((ts, off), (t, offset), "{rule} at {t}");
                    }
                    LocalResolutionSecs::Ambiguous(a, b) => {
                        assert!(a.0 < b.0);
                        assert!(a == (t, offset) || b == (t, offset), "{rule} at {t}");
                    }
                    LocalResolutionSecs::Gap(..) => panic!("{rule}: {t} is a real instant"),
                }
                t += 1777;
            }
        }
    }

    #[test]
    fn hostile_tables_stay_bounded() {
        // A transition every second with wildly alternating offsets.
        let times: Vec<(i64, u8)> = (0..4000).map(|i| (i, (i % 2) as u8)).collect();
        let info = parse_tzif(&v1(&times, &[(-89_999, 0, "AAA"), (93_599, 1, "BBB")])).unwrap();
        for local in [
            -200_000,
            -1,
            0,
            1,
            2000,
            93_599,
            200_000,
            i64::MIN,
            i64::MAX,
        ] {
            match info.resolve_local(local) {
                LocalResolutionSecs::Unique(_, o) => assert!(o == -89_999 || o == 93_599),
                LocalResolutionSecs::Ambiguous((_, a), (_, b)) => {
                    assert!(a.abs() <= 93_599 && b.abs() <= 93_599);
                }
                LocalResolutionSecs::Gap(a, b) => {
                    assert!(a.abs() <= 93_599 && b.abs() <= 93_599);
                }
            }
        }
    }

    #[test]
    fn zone_trait_surface() {
        let zone = IanaZone::from_posix_tz("EST5EDT,M3.2.0,M11.1.0").unwrap();
        assert_eq!(zone.kind(), ZoneKind::Iana);
        assert!(!zone.is_universal());
        assert!(zone.is_valid());
        // Review finding 1: a TZ string is not printed as a zone name.
        assert_eq!(zone.iana_name(), "-05:00");
        assert_eq!(zone.iana_name_at(1_593_561_600_000), "-04:00");
        assert_eq!(zone.iana_name_at(1_577_836_800_000), "-05:00");
        let odd = IanaZone::from_posix_tz("<+03>-3").unwrap();
        assert_eq!(
            (odd.iana_name(), odd.iana_name_at(0)),
            ("+03:00".into(), "+03:00".into())
        );
        assert_eq!(zone.offset(1_593_561_600_000), -240.0);
        assert_eq!(
            zone.offset_seconds(i64::MIN),
            zone.offset_seconds(i64::MIN + 1)
        );
        let _ = zone.offset_seconds(i64::MAX);
        let _ = zone.resolve_local(i64::MIN);
        let _ = zone.resolve_local(i64::MAX);
        // Milliseconds are kept.
        assert_eq!(
            zone.resolve_local(1_593_561_600_123),
            LocalResolution::Unique {
                ts: 1_593_561_600_123 + 4 * 3_600_000,
                offset: -4 * H
            }
        );
        // Negative local times with milliseconds.
        assert_eq!(
            zone.resolve_local(-1),
            LocalResolution::Unique {
                ts: -1 + 5 * 3_600_000,
                offset: -5 * H
            }
        );
        let other = IanaZone::from_posix_tz("EST5EDT,M3.2.0,M11.1.0").unwrap();
        assert!(zone.equals(&other));
        assert!(!zone.equals(&crate::zone::FixedOffsetZone::UTC));
    }

    #[test]
    fn user_zones_validate_their_input() {
        let file = v1(&[], &[(3600, 0, "CET")]);
        let zone = IanaZone::from_tzif_bytes("My/Zone", &file).unwrap();
        assert_eq!(zone.name(), "My/Zone");
        assert_eq!(
            (zone.iana_name(), zone.iana_name_at(0)),
            ("My/Zone".into(), "My/Zone".into())
        );
        let unknown = IanaZone::from_tzif_bytes(UNKNOWN_ZONE, &file).unwrap();
        assert_eq!(unknown.name(), "Etc/Unknown");
        assert_eq!(
            (unknown.iana_name(), unknown.iana_name_at(0)),
            ("+01:00".into(), "+01:00".into())
        );
        assert_eq!(zone.source(), TzDataSource::User);
        assert_eq!(zone.offset_seconds(0), 3600);
        assert!(IanaZone::from_tzif_bytes("../evil", &file).is_err());
        assert!(IanaZone::from_tzif_bytes("", &file).is_err());
        assert!(IanaZone::from_tzif_bytes("My/Zone", &[]).is_err());
        let long = "E".repeat(400);
        assert!(matches!(
            IanaZone::from_posix_tz(&long),
            Err(Error::InputTooLong { len: 400, max: 256 })
        ));
    }
}
