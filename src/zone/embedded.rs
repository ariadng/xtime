// OWNER: WP1
//! Reader for the embedded time zone database (`src/zone/data/tzdb.bin`,
//! feature `embedded-tzdb`).
//!
//! The blob does not exist yet. WP1 generates it with `tools/tzgen`, adds
//! the `include_bytes!` under `#[cfg(feature = "embedded-tzdb")]`, and sets
//! [`TZDB_VERSION`] from the blob header.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

/// Version of the embedded tzdata snapshot (such as `"2026a"`); `None`
/// without the `embedded-tzdb` feature. Re-exported as `xtime::TZDB_VERSION`.
pub(crate) const TZDB_VERSION: Option<&str> = None; // STUB: no blob yet

/// The TZif bytes of a zone in the embedded database, with its canonical name.
pub(crate) fn find(name: &str) -> Option<(&'static str, &'static [u8])> {
    // STUB
    None
}

/// Names in the embedded database, at most `max`.
pub(crate) fn names(max: usize) -> Vec<&'static str> {
    // STUB
    Vec::new()
}
