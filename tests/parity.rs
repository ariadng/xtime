// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Parity with Luxon, checked against `docs/parity.md`.
//!
//! The reference is moment/luxon **master at commit f427515**, which is
//! later than the published 3.7.2 release and unreleased (it still reports
//! version 3.7.2). `docs/parity.md` has one row per inventory item
//! (L001–L422 of `docs/research/luxon-research.md`) with a status, and a
//! mark for the rows on which that commit and the published release differ.
//! The modules under `tests/parity/` hold at least one case for every item
//! whose status is not `N`. Each case calls the mapped xtime API and
//! asserts a value produced by that Luxon build (Node 22, ICU 78), or, for
//! adapted items, the Rust form of the same behaviour (for example `Err`
//! with Luxon's reason string).
//!
//! The single test below reads the matrix, runs every case, and computes the
//! scores from the statuses, so the matrix and the tests cannot drift
//! apart. Run it with `cargo test --test parity -- --nocapture` to see the
//! scores. `tests/parity_published.rs` holds the evidence for the marks of
//! the "3.7.2" column.
//!
//! A case has a mode. The cases of `tests/parity/release372.rs` run inside
//! a scope with `LuxonReference::Release372` and assert the answers of the
//! published release; a row marked `c` ("both available") must have at
//! least one such case that ran and passed, and then counts in full in the
//! readings against the release.

#[macro_use]
mod common;

#[path = "parity/support.rs"]
#[macro_use]
mod support;

#[path = "parity/l001_l049.rs"]
mod l001_l049;
#[path = "parity/l050_l114.rs"]
mod l050_l114;
#[path = "parity/l115_l175.rs"]
mod l115_l175;
#[path = "parity/l176_l227.rs"]
mod l176_l227;
#[path = "parity/l228_l271.rs"]
mod l228_l271;
#[path = "parity/l272_l323.rs"]
mod l272_l323;
#[path = "parity/l324_l394.rs"]
mod l324_l394;
#[path = "parity/l395_l422.rs"]
mod l395_l422;
#[path = "parity/release372.rs"]
mod release372;

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

const MATRIX: &str = include_str!("../docs/parity.md");
const ITEMS: usize = 422;

/// The sections of the inventory (R§1.1–R§1.23): name, first ID, last ID.
const GROUPS: &[(&str, usize, usize)] = &[
    ("Module exports", 1, 11),
    ("DateTime constructors", 12, 43),
    ("DateTime static utilities", 44, 49),
    ("DateTime format presets", 50, 71),
    ("DateTime getters", 72, 114),
    ("DateTime transformations", 115, 136),
    ("DateTime output", 137, 169),
    ("DateTime comparison", 170, 175),
    ("Duration static", 176, 187),
    ("Duration getters", 188, 202),
    ("Duration methods", 203, 227),
    ("Interval static", 228, 237),
    ("Interval getters", 238, 243),
    ("Interval methods", 244, 271),
    ("Zones", 272, 294),
    ("Settings", 295, 303),
    ("Info", 304, 316),
    ("Errors", 317, 323),
    ("toFormat tokens", 324, 368),
    ("fromFormat tokens", 369, 385),
    ("Duration toFormat tokens", 386, 394),
    ("Parsing grammars", 395, 409),
    ("Behavioural rules", 410, 422),
];

/// The projection of `docs/plan/proposal.md` §2.3. A row whose status class
/// differs from this projection must say why in its Note column.
const PLAN_N: &[usize] = &[34, 36, 284];
const PLAN_P: &[usize] = &[103, 104, 139, 265, 276, 292, 336, 337, 420];
const PLAN_D: &[usize] = &[
    47, 48, 98, 99, 100, 101, 140, 167, 169, 223, 310, 311, 312, 313, 314, 315, 339, 342, 343, 344,
    347, 348, 349, 354, 363, 364, 365, 366, 367, 372, 374, 375, 379, 382,
];
const PLAN_V: &[usize] = &[
    39, 73, 74, 75, 114, 185, 200, 201, 202, 234, 241, 242, 243, 293, 417, 418,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Status {
    F,
    A,
    V,
    D,
    P,
    N,
}

impl Status {
    fn parse(s: &str) -> Option<Status> {
        Some(match s {
            "F" => Status::F,
            "A" => Status::A,
            "V" => Status::V,
            "D" => Status::D,
            "P" => Status::P,
            "N" => Status::N,
            _ => return None,
        })
    }

    /// Weights in the nominal, conservative and strict readings
    /// (proposal §2.1).
    fn weights(self) -> [f64; 3] {
        match self {
            Status::F | Status::A => [1.0, 1.0, 1.0],
            Status::V => [1.0, 1.0, 0.5],
            Status::D => [1.0, 0.5, 0.5],
            Status::P => [0.5, 0.5, 0.5],
            Status::N => [0.0, 0.0, 0.0],
        }
    }

    /// F and A score the same; the plan lists the other four explicitly.
    fn class(self) -> char {
        match self {
            Status::F | Status::A => 'F',
            Status::V => 'V',
            Status::D => 'D',
            Status::P => 'P',
            Status::N => 'N',
        }
    }
}

fn planned_class(id: usize) -> char {
    if PLAN_N.contains(&id) {
        'N'
    } else if PLAN_P.contains(&id) {
        'P'
    } else if PLAN_D.contains(&id) {
        'D'
    } else if PLAN_V.contains(&id) {
        'V'
    } else {
        'F'
    }
}

/// How a row stands against the published 3.7.2 release (the "3.7.2"
/// column of the matrix).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Published {
    /// The two Luxon builds agree on this row.
    Same,
    /// `a`: xtime gives the release's answer wherever the release has a
    /// valid one, and only adds behaviour where the release throws, is
    /// invalid, prints garbage or lacks the API. Keeps its score.
    Addition,
    /// `b`: for input both builds accept, xtime gives master's answer and
    /// the release another valid one, and no setting changes that. Counts
    /// at most 0.5.
    Differs,
    /// `c`: both available. The default follows master, and
    /// `LuxonReference::Release372` reproduces the published release, as
    /// a case run in that mode proves. Keeps its score.
    Both,
}

struct Row {
    status: Status,
    published: Published,
    note: String,
}

/// The rows the audit (`docs/research/luxon-research-audit.md`, section 1)
/// lists as touched by the differences D1–D19 and for which a difference
/// can be observed. Each must carry a mark; no other row may.
const AUDIT_AFFECTED: &[usize] = &[
    30, 31, 41, 81, 115, 121, 141, 142, 151, 170, 174, 210, 211, 213, 214, 217, 219, 221, 222, 223,
    231, 246, 266, 268, 270, 282, 285, 287, 289, 291, 294, 372, 374, 375, 379, 394, 402, 409, 410,
];

fn parse_id(text: &str) -> Option<usize> {
    let digits = text.strip_prefix('L')?;
    if digits.len() != 3 {
        return None;
    }
    digits.parse().ok()
}

/// Reads the table of `docs/parity.md`:
/// `| ID | Status | 3.7.2 | Luxon | xtime API | Note |`.
fn parse_matrix(problems: &mut Vec<String>) -> BTreeMap<usize, Row> {
    let mut rows = BTreeMap::new();
    let mut last = 0usize;
    for line in MATRIX.lines() {
        let line = line.trim();
        if !line.starts_with("| L") {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != 6 {
            problems.push(format!(
                "matrix row with {} cells instead of 6: {line}",
                cells.len()
            ));
            continue;
        }
        let Some(id) = parse_id(cells[0]) else {
            problems.push(format!("matrix row with a malformed ID: {line}"));
            continue;
        };
        let Some(status) = Status::parse(cells[1]) else {
            problems.push(format!("{}: unknown status {:?}", cells[0], cells[1]));
            continue;
        };
        if !(1..=ITEMS).contains(&id) {
            problems.push(format!("{}: not an inventory ID", cells[0]));
            continue;
        }
        if id <= last {
            problems.push(format!("{}: rows are not in ascending order", cells[0]));
        }
        last = id;
        let published = match cells[2] {
            "" => Published::Same,
            "a" => Published::Addition,
            "b" => Published::Differs,
            "c" => Published::Both,
            other => {
                problems.push(format!("{}: unknown 3.7.2 mark {other:?}", cells[0]));
                continue;
            }
        };
        if cells[3].is_empty() || (cells[4].is_empty() && status != Status::N) {
            problems.push(format!("{}: the Luxon or xtime column is empty", cells[0]));
        }
        if (published != Published::Same) != AUDIT_AFFECTED.contains(&id) {
            problems.push(format!(
                "{}: the 3.7.2 mark and the audit's list of affected rows disagree",
                cells[0]
            ));
        }
        if published != Published::Same && !cells[5].contains("3.7.2: ") {
            problems.push(format!(
                "{}: a marked row must say in its note what the published release does",
                cells[0]
            ));
        }
        let row = Row {
            status,
            published,
            note: cells[5].to_string(),
        };
        if rows.insert(id, row).is_some() {
            problems.push(format!("{}: listed more than once", cells[0]));
        }
    }
    for id in 1..=ITEMS {
        if !rows.contains_key(&id) {
            problems.push(format!("L{id:03}: missing from docs/parity.md"));
        }
    }
    rows
}

#[derive(Default, Clone, Copy)]
struct Tally {
    passed: usize,
    failed: usize,
    skipped: usize,
}

fn percent(points: f64, items: usize) -> f64 {
    100.0 * points / items as f64
}

#[test]
fn parity_matrix() {
    let mut problems: Vec<String> = Vec::new();
    let rows = parse_matrix(&mut problems);

    let modules: [&[support::Case]; 9] = [
        l001_l049::CASES,
        l050_l114::CASES,
        l115_l175::CASES,
        l176_l227::CASES,
        l228_l271::CASES,
        l272_l323::CASES,
        l324_l394::CASES,
        l395_l422::CASES,
        release372::CASES,
    ];

    // Run every case in the pinned context, catching panics per case.
    // Cases in `Mode::Release372` run with the published release as the
    // reference and are tallied apart: they are the proof of a `c` mark,
    // not of the row's status.
    let mut tallies: BTreeMap<usize, Tally> = BTreeMap::new();
    let mut release_tallies: BTreeMap<usize, Tally> = BTreeMap::new();
    let mut cases = 0usize;
    let mut release_cases = 0usize;
    let mut skipped_cases = 0usize;
    for (label, mode, case) in modules.iter().flat_map(|m| m.iter()) {
        let Some(id) = parse_id(label).filter(|id| (1..=ITEMS).contains(id)) else {
            problems.push(format!("case with a malformed ID {label:?}"));
            continue;
        };
        cases += 1;
        support::clear_skipped();
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let _guard = common::zoned_ctx();
            let _reference = match mode {
                support::Mode::Master => None,
                support::Mode::Release372 => Some(xtime::Settings::scoped(
                    xtime::SettingsOverride::new()
                        .luxon_reference(xtime::LuxonReference::Release372),
                )),
            };
            assert_eq!(
                xtime::Settings::luxon_reference() == xtime::LuxonReference::Release372,
                *mode == support::Mode::Release372,
                "the reference of the case"
            );
            case();
        }));
        let tally = match mode {
            support::Mode::Master => tallies.entry(id).or_default(),
            support::Mode::Release372 => {
                release_cases += 1;
                release_tallies.entry(id).or_default()
            }
        };
        if outcome.is_err() {
            tally.failed += 1;
            problems.push(format!(
                "{label}: a case failed{} (see the panic above)",
                match mode {
                    support::Mode::Master => "",
                    support::Mode::Release372 => " under LuxonReference::Release372",
                }
            ));
        } else if support::was_skipped() {
            tally.skipped += 1;
            skipped_cases += 1;
        } else {
            tally.passed += 1;
        }
    }

    // Every item that is claimed must be exercised, and every status that
    // is not plain "full" must say what differs. A case that skipped itself
    // (no zone data, no optional locales) counts as a case only in a build
    // that really lacks that feature: with both features compiled in, a
    // row needs a case that ran.
    let full_build = cfg!(all(feature = "embedded-tzdb", feature = "locales"));
    for (id, row) in &rows {
        let tally = tallies.get(id).copied().unwrap_or_default();
        let ran = tally.passed + tally.failed;
        let total = if full_build { ran } else { ran + tally.skipped };
        if row.status != Status::N && total == 0 {
            problems.push(format!(
                "L{id:03}: status {:?} but no case{}",
                row.status,
                if tally.skipped > 0 {
                    " that ran (its cases skipped themselves in a full build)"
                } else {
                    ""
                }
            ));
        }
        // A `c` mark is a claim about `LuxonReference::Release372`: it
        // needs a case that ran in that mode and passed. A case that
        // skipped itself counts only in a build that lacks the feature.
        let release = release_tallies.get(id).copied().unwrap_or_default();
        if row.published == Published::Both {
            let proven = if full_build {
                release.passed
            } else {
                release.passed + release.skipped
            };
            if release.failed > 0 || proven == 0 {
                problems.push(format!(
                    "L{id:03}: marked `c` but {} under LuxonReference::Release372",
                    if release.failed > 0 {
                        "a case fails"
                    } else {
                        "no case ran"
                    }
                ));
            }
        } else if row.published == Published::Same && release.passed + release.failed > 0 {
            problems.push(format!(
                "L{id:03}: has a Release372 case but the two Luxon builds agree on this row"
            ));
        }
        if row.status.class() != planned_class(*id) && row.note.is_empty() {
            problems.push(format!(
                "L{id:03}: status {:?} differs from the plan ({}) without a note",
                row.status,
                planned_class(*id)
            ));
        }
        if !matches!(row.status, Status::F) && row.note.is_empty() {
            problems.push(format!(
                "L{id:03}: status {:?} needs a note saying what differs",
                row.status
            ));
        }
    }

    // Scores.
    let mut counts: BTreeMap<Status, usize> = BTreeMap::new();
    let mut points = [0.0f64; 3];
    for row in rows.values() {
        *counts.entry(row.status).or_default() += 1;
        for (total, weight) in points.iter_mut().zip(row.status.weights()) {
            *total += weight;
        }
    }
    let count = |s: Status| counts.get(&s).copied().unwrap_or(0);
    let [nominal, conservative, strict] = points.map(|p| percent(p, ITEMS));
    // Fourth reading, against the published 3.7.2 release: a row on which
    // xtime follows master and the release returns another valid answer
    // counts at most 0.5. It is computed on the nominal weights (so that
    // it shows the effect of the Luxon build alone) and on the strict
    // weights (everything at once).
    let mut published_points = [0.0f64; 2];
    let mut marks = [0usize; 3];
    for row in rows.values() {
        let [nominal_weight, _, strict_weight] = row.status.weights();
        let cap = match row.published {
            Published::Differs => 0.5,
            _ => 1.0,
        };
        published_points[0] += nominal_weight.min(cap);
        published_points[1] += strict_weight.min(cap);
        match row.published {
            Published::Addition => marks[0] += 1,
            Published::Differs => marks[1] += 1,
            Published::Both => marks[2] += 1,
            Published::Same => {}
        }
    }
    let [published, published_strict] = published_points.map(|p| percent(p, ITEMS));
    // The same two readings for a user who never sets the reference: the
    // `c` rows then give master's answer too, and count 0.5 like `b`.
    let mut default_points = [0.0f64; 2];
    for row in rows.values() {
        let [nominal_weight, _, strict_weight] = row.status.weights();
        let cap = match row.published {
            Published::Differs | Published::Both => 0.5,
            _ => 1.0,
        };
        default_points[0] += nominal_weight.min(cap);
        default_points[1] += strict_weight.min(cap);
    }
    let [published_default, published_default_strict] = default_points.map(|p| percent(p, ITEMS));

    println!();
    println!(
        "Parity with Luxon master f427515 ({ITEMS} inventory items, {cases} cases, \
         {release_cases} of them under LuxonReference::Release372)"
    );
    println!(
        "  {:<28} {:>5} {:>3} {:>3} {:>3} {:>3} {:>3} {:>3} {:>8} {:>6}",
        "group", "items", "F", "A", "V", "D", "P", "N", "strict", "cases"
    );
    for (name, lo, hi) in GROUPS {
        let mut group_counts: BTreeMap<Status, usize> = BTreeMap::new();
        let mut group_strict = 0.0;
        let mut group_cases = 0usize;
        for id in *lo..=*hi {
            if let Some(row) = rows.get(&id) {
                *group_counts.entry(row.status).or_default() += 1;
                group_strict += row.status.weights()[2];
            }
            if let Some(t) = tallies.get(&id) {
                group_cases += t.passed + t.failed + t.skipped;
            }
        }
        let g = |s: Status| group_counts.get(&s).copied().unwrap_or(0);
        println!(
            "  {:<28} {:>5} {:>3} {:>3} {:>3} {:>3} {:>3} {:>3} {:>7.1}% {:>6}",
            name,
            hi - lo + 1,
            g(Status::F),
            g(Status::A),
            g(Status::V),
            g(Status::D),
            g(Status::P),
            g(Status::N),
            percent(group_strict, hi - lo + 1),
            group_cases
        );
    }
    println!("  nominal      (D and V count 1):    {nominal:.1}%");
    println!("  conservative (D counts 0.5):       {conservative:.1}%");
    println!("  strict       (D and V count 0.5):  {strict:.1}%");
    println!(
        "  published    (nominal; the {} rows marked b count 0.5): {published:.1}%",
        marks[1]
    );
    println!("  published and strict together:     {published_strict:.1}%");
    println!(
        "  with the default reference only (the {} rows marked b or c count 0.5): \
         {published_default:.1}%, and strict {published_default_strict:.1}%",
        marks[1] + marks[2]
    );
    println!(
        "  marks against the published release: a={} b={} c={}",
        marks[0], marks[1], marks[2]
    );
    if skipped_cases > 0 {
        println!(
            "  {skipped_cases} cases skipped: zone data or optional locales are not in this build"
        );
    }
    println!(
        "PARITY nominal={nominal:.1}% conservative={conservative:.1}% strict={strict:.1}% \
         published={published:.1}% published_strict={published_strict:.1}% \
         published_default={published_default:.1}% \
         published_default_strict={published_default_strict:.1}% \
         full={} adapted={} validity={} data={} partial={} none={} \
         mark_a={} mark_b={} mark_c={} cases={cases} release372_cases={release_cases}",
        count(Status::F),
        count(Status::A),
        count(Status::V),
        count(Status::D),
        count(Status::P),
        count(Status::N),
        marks[0],
        marks[1],
        marks[2],
    );

    // The summary at the top of the file must be the computed one.
    let summary = [
        format!("| Nominal | D and V count in full | {nominal:.1}% |"),
        format!("| Conservative | D counts half | {conservative:.1}% |"),
        format!("| Strict | D and V count half | {strict:.1}% |"),
        format!(
            "| Against the published 3.7.2 release | Nominal, and the {} rows marked `b` count half | {published:.1}% |",
            marks[1]
        ),
        format!(
            "| Published and strict together | Strict, and the rows marked `b` count half | {published_strict:.1}% |"
        ),
        format!(
            "| Published, default reference only | Nominal, and the {} rows marked `b` or `c` count half | {published_default:.1}% |",
            marks[1] + marks[2]
        ),
        format!(
            "| Published and strict, default reference only | Strict, and the rows marked `b` or `c` count half | {published_default_strict:.1}% |"
        ),
        format!(
            "Marks against the published release: {} rows `a`, {} rows `b`, {} rows `c`.",
            marks[0], marks[1], marks[2]
        ),
        format!(
            "Counts: {} full, {} adapted, {} validity model, {} data-limited, {} partial, {} not offered.",
            count(Status::F),
            count(Status::A),
            count(Status::V),
            count(Status::D),
            count(Status::P),
            count(Status::N),
        ),
    ];
    for line in summary {
        if !MATRIX.lines().any(|l| l.trim() == line) {
            problems.push(format!(
                "docs/parity.md: the summary is stale, expected: {line}"
            ));
        }
    }

    if strict < 90.0 {
        problems.push(format!(
            "the strict score {strict:.1}% is below the 90% floor"
        ));
    }
    if published < 90.0 {
        problems.push(format!(
            "the score against the published release {published:.1}% is below the 90% floor"
        ));
    }
    if published_strict < 90.0 {
        problems.push(format!(
            "the published and strict score {published_strict:.1}% is below the 90% floor"
        ));
    }
    assert!(
        problems.is_empty(),
        "{} parity problem(s):\n  {}",
        problems.len(),
        problems.join("\n  ")
    );
}
