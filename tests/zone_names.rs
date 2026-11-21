// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Long offset names of IANA zones against ICU.
//!
//! `tests/zone_vectors/long_names.tsv` holds what `Intl.DateTimeFormat`
//! (ICU 78.3, en-US, `timeZoneName: "long"`) prints for every zone it
//! lists at four instants (January and July of 1975 and 2024); see
//! `tests/zone_vectors/gen.mjs`.
//!
//! The long-name table is keyed on the zone, the offset and the
//! daylight-saving flag, and holds the newest name of each key. So a zone
//! that used one offset as standard time in one period and as summer time
//! in another gets both names right. A zone whose metazone was renamed
//! without a change of offset or flag (Almaty Standard Time became East
//! Kazakhstan Time) gets the new name for the old years too: that is the
//! known difference, and it is measured here.
//!
//! Measured over January and July of every year from 1970 to 2026 for all
//! 418 zones (47 652 instants, `gen.mjs --full`): 96.1 % agree with ICU.
//! With the table keyed on zone and offset only it was 91.5 %.

#[macro_use]
mod common;

use xtime::{DateTime, DateTimeOptions};

const VECTORS: &str = include_str!("zone_vectors/long_names.tsv");

/// 2000-01-01T00:00Z.
const Y2000: i64 = 946_684_800_000;

/// The long name xtime prints, or `None` when the zone is not in the
/// database of this build.
fn long_name(zone: &str, ms: i64) -> Option<String> {
    let dt = DateTime::from_millis_with(ms, &DateTimeOptions::new().zone(zone)).ok()?;
    dt.offset_name_long()
}

/// `(matching, compared, mismatches)` over the rows of a vector file that
/// `keep` accepts.
fn compare(text: &str, keep: impl Fn(i64) -> bool) -> (usize, usize, Vec<String>) {
    let (mut same, mut total) = (0usize, 0usize);
    let mut bad = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let mut cols = line.split('\t');
        let (zone, ms, want) = (
            cols.next().unwrap(),
            cols.next().unwrap().parse::<i64>().unwrap(),
            cols.next().unwrap(),
        );
        if !keep(ms) {
            continue;
        }
        let Some(got) = long_name(zone, ms) else {
            continue;
        };
        total += 1;
        if got == want {
            same += 1;
        } else {
            bad.push(format!("{zone} {ms}: got {got:?}, ICU prints {want:?}"));
        }
    }
    (same, total, bad)
}

#[test]
fn long_names_of_2024_match_icu() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    let (same, total, bad) = compare(VECTORS, |ms| ms >= Y2000);
    println!("long zone names of 2024: {same} of {total} match ICU");
    // The system files may lack some old link names; the embedded data has all.
    assert!(total > 700, "only {total} rows");
    // Measured: 99.3 %. The rest are metazones renamed since (Greenland,
    // Kazakhstan); every difference is printed.
    for line in &bad {
        println!("  {line}");
    }
    assert!(same * 100 >= total * 97, "{same} of {total}");
}

#[test]
fn long_names_of_1975_mostly_match_icu() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    let (same, total, _) = compare(VECTORS, |ms| ms < Y2000);
    println!("long zone names of 1975: {same} of {total} match ICU");
    // The system files may lack some old link names; the embedded data has all.
    assert!(total > 700, "only {total} rows");
    // Measured: 91 %. The rest are renamed metazones (see the file header).
    assert!(same * 100 >= total * 89, "{same} of {total}");
}

#[test]
fn one_offset_two_names() {
    zones_or_skip!();
    let _guard = common::zoned_ctx();
    // Europe/Lisbon used UTC+1 as standard time from 1992 to 1996 (Central
    // European Standard Time) and uses it as summer time now. A table keyed
    // on zone and offset alone can hold only one of the two names.
    let winter_1994 = 758_635_200_000; // 1994-01-15T12:00Z
    let summer_2024 = 1_721_044_800_000; // 2024-07-15T12:00Z
    assert_eq!(
        long_name("Europe/Lisbon", winter_1994).unwrap(),
        "Central European Standard Time"
    );
    assert_eq!(
        long_name("Europe/Lisbon", summer_2024).unwrap(),
        "Western European Summer Time"
    );
}

/// Development tool: the match rate over a `--full` vector file named by
/// `XTIME_ZONES_IN`.
#[test]
#[ignore = "development tool; needs XTIME_ZONES_IN"]
fn measure_long_names() {
    let _guard = common::zoned_ctx();
    let input = std::fs::read_to_string(std::env::var("XTIME_ZONES_IN").unwrap()).unwrap();
    let (same, total, bad) = compare(&input, |_| true);
    println!("MATCH {same} of {total}");
    for line in &bad {
        println!("  {line}");
    }
}
