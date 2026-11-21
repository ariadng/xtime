// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The options of `Duration::to_human_with` against real Luxon.
//!
//! Data-driven: `tests/locale_vectors/human.tsv` holds what Luxon's
//! `toHuman(opts)` prints on ICU 78.3 for the list types (conjunction,
//! disjunction, unit) and styles, `useGrouping`, `minimumFractionDigits`,
//! `maximumFractionDigits` and `signDisplay`, in every shipped locale and
//! with other numbering systems (made by
//! `tests/locale_vectors/human_gen.mjs`; see its header for the layout).
//! Every row matches; a last column would hold what xtime prints where it
//! does not, and such a row would be pinned by [`rows_that_differ_are_pinned`].

use xtime::{
    Duration, DurationObject, DurationOptions, HumanOptions, ListStyle, ListType, SignDisplay,
    UnitDisplay,
};

const VECTORS: &str = include_str!("locale_vectors/human.tsv");

struct Row<'a> {
    locale: &'a str,
    cells: Vec<&'a str>,
    luxon: &'a str,
    xtime: Option<&'a str>,
}

fn rows(text: &str) -> Vec<Row<'_>> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            Row {
                locale: cells[0],
                luxon: cells[10],
                xtime: cells.get(11).copied().filter(|x| !x.is_empty()),
                cells,
            }
        })
        .collect()
}

fn available(row: &Row<'_>) -> bool {
    cfg!(feature = "locales") || row.locale.starts_with("en")
}

fn render(row: &Row<'_>) -> String {
    let c = &row.cells;
    let mut obj = DurationObject::new();
    for pair in c[2].split(',') {
        let (unit, value) = pair.split_once('=').unwrap();
        let value: f64 = value.parse().unwrap();
        match unit {
            "years" => obj.years = Some(value),
            "months" => obj.months = Some(value),
            "weeks" => obj.weeks = Some(value),
            "days" => obj.days = Some(value),
            "hours" => obj.hours = Some(value),
            "minutes" => obj.minutes = Some(value),
            "seconds" => obj.seconds = Some(value),
            "milliseconds" => obj.milliseconds = Some(value),
            other => panic!("unknown unit {other}"),
        }
    }
    let mut creation = DurationOptions::new().locale(c[0]);
    if c[1] != "-" {
        creation = creation.numbering_system(c[1].parse().unwrap());
    }
    let mut o = HumanOptions::new();
    o = match c[3] {
        "disjunction" => o.list_type(ListType::Disjunction),
        "unit" => o.list_type(ListType::Unit),
        "conjunction" => o.list_type(ListType::Conjunction),
        _ => o,
    };
    o = match c[4] {
        "long" => o.list_style(ListStyle::Long),
        "short" => o.list_style(ListStyle::Short),
        "narrow" => o.list_style(ListStyle::Narrow),
        _ => o,
    };
    o = match c[5] {
        "long" => o.unit_display(UnitDisplay::Long),
        "short" => o.unit_display(UnitDisplay::Short),
        "narrow" => o.unit_display(UnitDisplay::Narrow),
        _ => o,
    };
    o = match c[6] {
        "t" => o.use_grouping(true),
        "f" => o.use_grouping(false),
        _ => o,
    };
    if c[7] != "-" {
        o = o.minimum_fraction_digits(c[7].parse().unwrap());
    }
    if c[8] != "-" {
        o = o.maximum_fraction_digits(c[8].parse().unwrap());
    }
    o = match c[9] {
        "auto" => o.sign_display(SignDisplay::Auto),
        "always" => o.sign_display(SignDisplay::Always),
        "never" => o.sign_display(SignDisplay::Never),
        "exceptZero" => o.sign_display(SignDisplay::ExceptZero),
        "negative" => o.sign_display(SignDisplay::Negative),
        _ => o,
    };
    Duration::from_object_with(obj, &creation)
        .unwrap()
        .to_human_with(&o)
}

#[test]
fn rows_that_match_luxon() {
    let mut bad = Vec::new();
    let mut checked = 0usize;
    for row in rows(VECTORS)
        .iter()
        .filter(|r| available(r) && r.xtime.is_none())
    {
        checked += 1;
        let got = render(row);
        if got != row.luxon {
            bad.push(format!(
                "{:?}: got {got:?}, Luxon prints {:?}",
                &row.cells[..10],
                row.luxon
            ));
        }
    }
    assert!(checked > 200, "only {checked} rows");
    assert!(
        bad.is_empty(),
        "{} mismatch(es):\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn rows_that_differ_are_pinned() {
    let mut bad = Vec::new();
    for row in rows(VECTORS).iter().filter(|r| available(r)) {
        let Some(pinned) = row.xtime else { continue };
        assert_ne!(pinned, row.luxon, "a pinned difference equals Luxon");
        let got = render(row);
        if got != pinned {
            bad.push(format!(
                "{:?}: got {got:?}, pinned {pinned:?} (Luxon prints {:?})",
                &row.cells[..10],
                row.luxon
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} change(s):\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Development tool: reads the output of `human_gen.mjs` from
/// `XTIME_HUMAN_IN`, writes it to `XTIME_HUMAN_OUT` with the difference
/// column, and prints the match rate.
#[test]
#[ignore = "development tool; needs XTIME_HUMAN_IN and XTIME_HUMAN_OUT"]
fn regenerate() {
    let input = std::fs::read_to_string(std::env::var("XTIME_HUMAN_IN").unwrap()).unwrap();
    let mut out = String::new();
    let (mut total, mut exact) = (0usize, 0usize);
    for row in rows(&input) {
        let got = render(&row);
        total += 1;
        let diff = if got == row.luxon {
            exact += 1;
            ""
        } else {
            got.as_str()
        };
        out.push_str(&row.cells[..11].join("\t"));
        out.push('\t');
        out.push_str(diff);
        out.push('\n');
    }
    std::fs::write(std::env::var("XTIME_HUMAN_OUT").unwrap(), out).unwrap();
    println!("MATCH {exact} of {total}");
}
