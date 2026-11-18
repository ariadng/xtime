// OWNER: WP6
//! Splitting intervals: `split_at`, `split_by`, `divide_equally`.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::Interval;
use crate::datetime::DateTime;
use crate::duration::IntoDuration;
use crate::error::Result;

/// The lazy pieces of an interval ([`Interval::split_by`],
/// [`Interval::divide_equally`]). Holds one piece at a time; every step
/// must advance, so the iteration always ends.
#[derive(Debug, Clone)]
pub struct SplitBy {
    // Placeholder field; WP6 defines the real state.
    _placeholder: (),
}

impl Iterator for SplitBy {
    type Item = Interval;

    fn next(&mut self) -> Option<Interval> {
        // STUB
        None
    }
}

impl std::iter::FusedIterator for SplitBy {}

impl Interval {
    /// Luxon `splitAt`: cuts the interval at each of the given instants
    /// that lie inside it.
    pub fn split_at(&self, dts: &[DateTime]) -> Vec<Interval> {
        // STUB
        Vec::new()
    }

    /// Luxon `splitBy`: consecutive pieces of the given length; the last
    /// one may be shorter. A zero duration yields nothing; a duration that
    /// does not advance is an error.
    pub fn split_by(&self, d: impl IntoDuration) -> Result<SplitBy> {
        crate::util::stub()
    }

    /// Luxon `divideEqually`: `parts` pieces of equal length.
    pub fn divide_equally(&self, parts: u32) -> Result<SplitBy> {
        crate::util::stub()
    }
}
