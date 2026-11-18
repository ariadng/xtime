// OWNER: WP1
//! The system zone and its detection (`TZ`, `/etc/localtime`,
//! `/etc/timezone`, then UTC).
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::{
    LocalResolution, OffsetNameFormat, SystemZoneDetection, TimeZone, TzSource, Zone, ZoneKind,
};
use crate::locale::Locale;

/// The zone of the host system. Its name and rules are detected when used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemZone;

/// Finds the system zone: an IANA zone, or UTC when nothing usable is found.
pub(crate) fn detect_system_zone(source: &TzSource) -> (TimeZone, SystemZoneDetection) {
    // STUB: always UTC.
    (TimeZone::UTC, SystemZoneDetection::FallbackUtc)
}

fn current() -> TimeZone {
    detect_system_zone(&crate::settings::ctx().tz_source).0
}

impl SystemZone {
    /// Luxon `SystemZone.instance`.
    pub fn instance() -> SystemZone {
        SystemZone
    }

    /// How the system zone was found (extension).
    pub fn detection() -> SystemZoneDetection {
        detect_system_zone(&crate::settings::ctx().tz_source).1
    }
}

impl Zone for SystemZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::System
    }

    fn name(&self) -> String {
        current().name()
    }

    fn is_universal(&self) -> bool {
        false
    }

    fn offset_seconds(&self, ts: i64) -> i32 {
        current().offset_seconds(ts)
    }

    fn offset_name(&self, ts: i64, format: OffsetNameFormat, locale: &Locale) -> Option<String> {
        current().offset_name(ts, format, locale)
    }

    /// Every system zone equals every other system zone, as in Luxon.
    fn equals(&self, other: &dyn Zone) -> bool {
        other.kind() == ZoneKind::System
    }

    fn resolve_local(&self, local_ms: i64) -> LocalResolution {
        current().resolve_local(local_ms)
    }
}
