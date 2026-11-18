// OWNER: WP2
//! Local time to instant: Luxon `fixOffset` plus the disambiguation policy.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::error::Result;
use crate::options::Disambiguation;
use crate::settings::Ctx;
use crate::zone::TimeZone;

/// Resolves a wall-clock time in a zone. `guess` is an offset in seconds to
/// prefer when it is valid (Luxon's behaviour in `set`/`plus`), or `None`
/// to let the policy decide. Returns `(ts, offset_seconds, was_hole)`.
pub(crate) fn resolve_local(
    zone: &TimeZone,
    local_ms: i64,
    guess: Option<i32>,
    policy: Disambiguation,
    ctx: &Ctx,
) -> Result<(i64, i32, bool)> {
    crate::util::stub()
}
