// OWNER: WP1
//! IANA zones: `IanaZone`, the parsed zone data `TzInfo`, and the lookups of
//! offsets and local times.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::posix::PosixTz;
use super::{OffsetNameFormat, TzDataSource, TzSource, Zone, ZoneKind};
use crate::error::Result;
use crate::locale::Locale;
use std::sync::Arc;

/// Parsed data of one zone (a TZif block).
#[derive(Debug)]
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
    pub version: u8,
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
    /// The offset in effect at an instant (binary search, then the footer rule).
    pub(crate) fn offset_at(&self, unix_secs: i64) -> OffsetInfo<'_> {
        // STUB: UTC.
        OffsetInfo {
            utoff: 0,
            is_dst: false,
            abbr: "UTC",
        }
    }

    /// The instants a local time maps to.
    pub(crate) fn resolve_local(&self, local_secs: i64) -> LocalResolutionSecs {
        // STUB: UTC.
        LocalResolutionSecs::Unique(local_secs, 0)
    }

    /// `true` when the zone observes daylight saving time now or in the future.
    pub(crate) fn has_dst_rule(&self) -> bool {
        // STUB
        false
    }
}

/// A zone of the IANA time zone database.
#[derive(Debug, Clone)]
pub struct IanaZone {
    name: Arc<str>,
    data: Arc<TzInfo>,
    source: TzDataSource,
}

impl IanaZone {
    /// Luxon `IANAZone.create`: the zone with the given name, looked up in
    /// the configured source (`Settings::tz_source`). Names are matched
    /// ignoring case and reported in canonical case. Loaded zones are cached.
    pub fn create(name: &str) -> Result<IanaZone> {
        IanaZone::create_in(name, &crate::settings::ctx().tz_source)
    }

    /// [`IanaZone::create`] against an explicit source (no settings read).
    pub(crate) fn create_in(name: &str, source: &TzSource) -> Result<IanaZone> {
        crate::util::stub()
    }

    /// Luxon `IANAZone.isValidZone`: `true` when the name resolves.
    pub fn is_valid_zone(name: &str) -> bool {
        IanaZone::create(name).is_ok()
    }

    /// Luxon `IANAZone.normalizeZone`: the canonical-case name, or `None`
    /// when the zone is unknown.
    pub fn normalize_zone(name: &str) -> Option<String> {
        IanaZone::create(name).ok().map(|z| z.name.to_string())
    }

    /// Luxon `IANAZone.resetCache`: empties the zone cache.
    pub fn reset_cache() {
        super::db::reset_cache();
    }

    /// Builds a zone from caller-supplied TZif bytes, through the same
    /// hardened parser as every other source (extension).
    pub fn from_tzif_bytes(name: &str, bytes: &[u8]) -> Result<IanaZone> {
        crate::util::stub()
    }

    /// Builds a zone from a POSIX TZ string such as
    /// `"EST5EDT,M3.2.0,M11.1.0"` (extension).
    pub fn from_posix_tz(tz: &str) -> Result<IanaZone> {
        crate::util::stub()
    }

    /// Where the data of this zone came from (extension).
    pub fn source(&self) -> TzDataSource {
        self.source
    }
}

impl Zone for IanaZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::Iana
    }

    fn name(&self) -> String {
        self.name.to_string()
    }

    fn is_universal(&self) -> bool {
        false
    }

    fn offset_seconds(&self, ts: i64) -> i32 {
        // STUB: goes through the stubbed table lookup.
        self.data.offset_at(ts.div_euclid(1000)).utoff
    }

    fn offset_name(&self, ts: i64, format: OffsetNameFormat, locale: &Locale) -> Option<String> {
        // STUB
        None
    }
}
