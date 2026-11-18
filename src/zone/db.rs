// OWNER: WP1
//! Zone database access: sources, the zone-name check, path safety and the
//! zone cache.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::iana::TzInfo;
use super::{TzDataSource, TzSource};
use crate::error::TzDataError;
use std::sync::Arc;

/// The single choke point for zone names: strict character set, no `..`, no
/// absolute paths, no NUL, length and component caps, reserved names
/// refused. Must pass before any file or index access.
pub(crate) fn validate_zone_name(name: &str) -> Result<(), TzDataError> {
    // STUB
    Err(TzDataError::InvalidName)
}

/// Loads (or fetches from the cache) a zone by name from a source. Returns
/// the canonical name, the data and where it came from.
pub(crate) fn load_zone(
    name: &str,
    source: &TzSource,
) -> Result<(Arc<str>, Arc<TzInfo>, TzDataSource), TzDataError> {
    // STUB
    Err(TzDataError::NoDatabase)
}

/// Names of the zones a source offers, at most `max`.
pub(crate) fn list_zones(source: &TzSource, max: usize) -> Vec<String> {
    // STUB
    Vec::new()
}

/// Empties the zone cache.
pub(crate) fn reset_cache() {
    // STUB: there is no cache yet.
}
