// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Rust examples of `README.md`, as tests.
//!
//! Each function below holds one example between the two marker comments,
//! character for character (only indented). `the_examples_are_the_readme`
//! reads `README.md` and this file and compares them, so the README cannot
//! change without this file, and this file cannot change without the
//! README; the other tests run the examples.
//!
//! The functions are not reformatted (`rustfmt::skip`): the README keeps
//! its own line breaks.

#[macro_use]
mod common;

type R = Result<(), xtime::Error>;

/// `zones_or_skip!` for a test that returns a `Result`.
macro_rules! zones_or_skip_ok {
    () => {
        if !common::zones_available() {
            println!("skipped: no zone data");
            return Ok(());
        }
    };
}

const BEGIN: &str = "    // >>> README";
const END: &str = "    // <<< README";

/// The bodies of the fenced `rust` blocks of a Markdown text.
fn rust_blocks(markdown: &str) -> Vec<Vec<String>> {
    let mut blocks = Vec::new();
    let mut current: Option<Vec<String>> = None;
    for line in markdown.lines() {
        match &mut current {
            None if line.trim_end() == "```rust" => current = Some(Vec::new()),
            None => {}
            Some(_) if line.trim_end() == "```" => blocks.extend(current.take()),
            Some(block) => block.push(line.to_string()),
        }
    }
    assert!(
        current.is_none(),
        "a rust block of the README is not closed"
    );
    blocks
}

/// The regions between the marker comments of this file, without their
/// indentation of four spaces.
fn mirrored(source: &str) -> Vec<Vec<String>> {
    let mut regions = Vec::new();
    let mut current: Option<Vec<String>> = None;
    for line in source.lines() {
        match &mut current {
            None if line == BEGIN => current = Some(Vec::new()),
            None => assert_ne!(line, END, "an end marker without a begin marker"),
            Some(_) if line == END => regions.extend(current.take()),
            Some(region) => {
                assert_ne!(line, BEGIN, "a begin marker inside a region");
                let text = if line.is_empty() {
                    line
                } else {
                    line.strip_prefix("    ")
                        .unwrap_or_else(|| panic!("not indented by four spaces: {line:?}"))
                };
                region.push(text.to_string());
            }
        }
    }
    assert!(current.is_none(), "a region of this file is not closed");
    regions
}

#[test]
fn the_examples_are_the_readme() {
    let readme = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"));
    let this_file = include_str!("readme.rs");
    let blocks = rust_blocks(readme);
    let regions = mirrored(this_file);
    assert_eq!(blocks.len(), EXAMPLES.len(), "rust blocks in README.md");
    assert_eq!(regions.len(), EXAMPLES.len(), "marked regions in this file");
    for ((block, region), name) in blocks.iter().zip(&regions).zip(EXAMPLES) {
        assert!(!block.is_empty(), "{name}");
        for (i, (readme_line, test_line)) in block.iter().zip(region).enumerate() {
            assert_eq!(
                readme_line,
                test_line,
                "README example `{name}`, line {} of the block: README.md and tests/readme.rs differ",
                i + 1
            );
        }
        assert_eq!(
            block.len(),
            region.len(),
            "README example `{name}`: number of lines"
        );
    }
    // The README says where its examples are tested.
    assert!(readme.contains("`tests/readme.rs`"));
}

#[test]
fn the_extractors_find_what_is_there() {
    let text = "a\n```rust\nlet x = 1;\n\nlet y = 2;\n```\n```toml\n[x]\n```\n```rust\nz();\n```\n";
    assert_eq!(
        rust_blocks(text),
        [vec!["let x = 1;", "", "let y = 2;"], vec!["z();"]]
    );
    let source = format!("fn f() {{\n{BEGIN}\n    let x = 1;\n\n        y();\n{END}\n}}\n");
    assert_eq!(mirrored(&source), [vec!["let x = 1;", "", "    y();"]]);
}

/// The examples, in the order of the README.
const EXAMPLES: [&str; 7] = [
    "quick_start",
    "creating_values",
    "formatting",
    "math_and_time_zones",
    "durations",
    "calendars_and_locales",
    "deterministic_tests",
];

#[rustfmt::skip]
fn quick_start() -> R {
    // >>> README
    use xtime::{DateTime, Duration, Unit};

    let dt = DateTime::from_iso("2017-05-15T09:10:23+02:00")?
        .set_zone("Europe/Paris")?
        .plus(Duration::from_months(1))?
        .start_of(Unit::Day)?;
    assert_eq!(dt.to_format("yyyy LLL dd"), "2017 Jun 15");
    assert_eq!(dt.to_iso(), "2017-06-15T00:00:00.000+02:00");

    let new_year = DateTime::utc_ymd(2016, 1, 1)?;
    let diff = dt.diff(&new_year, Unit::Year | Unit::Month | Unit::Day)?;
    assert_eq!((diff.years(), diff.months()), (1.0, 5.0));
    // <<< README
    Ok(())
}

#[rustfmt::skip]
fn creating_values() -> R {
    // >>> README
    use xtime::{DateObject, DateTime, DateTimeOptions, ErrorKind};

    let utc = DateTimeOptions::new().zone("utc");
    let a = DateTime::utc(2024, 2, 29, 12, 30, 0, 0)?;
    let b = DateTime::from_millis_with(1_709_209_800_000, &utc)?;
    let c = DateTime::from_object_with(DateObject::ymd(2024, 2, 29).hms(12, 30, 0), &utc)?;
    let d = DateTime::from_format_with("29/02/2024 12:30", "dd/MM/yyyy HH:mm", &utc)?;
    let e = DateTime::from_sql_with("2024-02-29 12:30:00", &utc)?;
    assert!(a == b && b == c && c == d && d == e);

    // A date that does not exist is an error, with Luxon's wording.
    let err = DateTime::utc_ymd(2023, 2, 29).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnitOutOfRange);
    assert_eq!(err.reason(), "unit out of range");
    assert_eq!(
        err.explanation().as_deref(),
        Some("you specified 29 (of type number) as a day, which is invalid")
    );
    // <<< README
    Ok(())
}

#[rustfmt::skip]
fn formatting() -> R {
    // >>> README
    use xtime::{DateTime, FormatOptions};

    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54)?;
    assert_eq!(dt.to_iso(), "2014-08-06T13:07:04.054Z");
    assert_eq!(dt.to_format("EEEE, d MMMM yyyy 'at' h:mm a"), "Wednesday, 6 August 2014 at 1:07 PM");
    assert_eq!(dt.to_locale_string(FormatOptions::DATE_FULL), "August 6, 2014");
    assert_eq!(dt.to_rfc2822(), "Wed, 06 Aug 2014 13:07:04 +0000");
    assert_eq!(dt.to_http(), "Wed, 06 Aug 2014 13:07:04 GMT");
    assert_eq!(dt.to_sql(), "2014-08-06 13:07:04.054 Z");
    assert_eq!(dt.set_locale("fr").to_locale_string(FormatOptions::DATE_FULL), "6 août 2014");
    // <<< README
    Ok(())
}

#[rustfmt::skip]
fn math_and_time_zones() -> R {
    // >>> README
    use xtime::{DateTime, DateTimeOptions, Disambiguation, Duration, ErrorKind};

    let new_york = DateTimeOptions::new().zone("America/New_York");

    // The night the clocks go forward in New York.
    let before = DateTime::from_iso_with("2024-03-09T12:00:00", &new_york)?;
    let next_day = before.plus(Duration::from_days(1))?;    // same wall time
    let day_later = before.plus(Duration::from_hours(24))?; // 24 real hours
    assert_eq!(next_day.to_iso(), "2024-03-10T12:00:00.000-04:00");
    assert_eq!(day_later.to_iso(), "2024-03-10T13:00:00.000-04:00");

    // Month ends are clamped.
    let jan31 = DateTime::utc_ymd(2024, 1, 31)?;
    assert_eq!(jan31.plus(Duration::from_months(1))?.to_iso_date(), "2024-02-29");

    // A wall time that happens twice: the earlier instant by default.
    let twice = "2024-11-03T01:30:00";
    assert_eq!(DateTime::from_iso_with(twice, &new_york)?.offset(), -240);
    let later = new_york.clone().disambiguation(Disambiguation::Later);
    assert_eq!(DateTime::from_iso_with(twice, &later)?.offset(), -300);
    let reject = new_york.clone().disambiguation(Disambiguation::Reject);
    assert_eq!(
        DateTime::from_iso_with(twice, &reject).unwrap_err().kind(),
        ErrorKind::AmbiguousTime
    );

    // A wall time that does not exist moves forward; `was_hole` tells.
    let skipped = DateTime::from_iso_with("2024-03-10T02:30:00", &new_york)?;
    assert_eq!(skipped.to_iso(), "2024-03-10T03:30:00.000-04:00");
    assert!(skipped.was_hole());
    // <<< README
    Ok(())
}

#[rustfmt::skip]
fn durations() -> R {
    // >>> README
    use xtime::{Duration, DurationObject, Unit};

    let d = Duration::from_object(DurationObject::new().hours(2).minutes(90))?;
    assert_eq!(d.to_iso(), "PT2H90M");
    assert_eq!(d.normalize().to_iso(), "PT3H30M");
    assert_eq!(d.as_unit(Unit::Minute), 210.0);
    assert_eq!(d.shift_to(Unit::Hour | Unit::Minute).to_format("h:mm"), "3:30");
    assert_eq!(Duration::from_iso("P1Y2M3DT4H")?.months(), 2.0);
    assert_eq!(d.to_human(), "2 hours, 90 minutes");
    // <<< README
    Ok(())
}

#[rustfmt::skip]
fn calendars_and_locales() -> R {
    // >>> README
    use xtime::{Calendar, DateTime, FormatOptions, LocaleOptions};

    let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 0)?;
    let hijri = dt.reconfigure(&LocaleOptions::new().output_calendar(Calendar::IslamicUmalqura))?;
    assert_eq!(hijri.to_locale_string(FormatOptions::DATE_MED), "Shaw. 10, 1435 AH");
    assert_eq!(hijri.to_format("d MMMM y G"), "10 Shawwal 1435 AH");
    assert_eq!(hijri.year(), 2014); // the fields stay Gregorian

    let id = dt.set_locale("id");
    assert_eq!(id.to_locale_string(FormatOptions::DATE_HUGE), "Rabu, 6 Agustus 2014");
    assert_eq!(id.to_locale_string(FormatOptions::TIME_SIMPLE), "13.07");
    let both = dt.set_locale("id-u-ca-islamic-civil");
    assert_eq!(both.to_locale_string(FormatOptions::DATE_FULL), "9 Syawal 1435 H");
    // <<< README
    Ok(())
}

#[rustfmt::skip]
fn deterministic_tests() -> R {
    // >>> README
    use xtime::{DateTime, FormatOptions, Settings, SettingsOverride, TzSource};

    let _guard = Settings::scoped(
        SettingsOverride::builtin()
            .now(1_594_816_496_789) // 2020-07-15T12:34:56.789Z
            .tz_source(TzSource::Embedded)
            .zone("utc")?
            .locale("en-GB"),
    );
    assert_eq!(DateTime::now().to_iso(), "2020-07-15T12:34:56.789Z");
    assert_eq!(DateTime::now().to_locale_string(FormatOptions::DATE_SHORT), "15/07/2020");
    let earlier = DateTime::utc_ymd(2020, 7, 12)?;
    assert_eq!(earlier.to_relative()?, "3 days ago");
    // <<< README
    Ok(())
}

#[test]
fn quick_start_runs() -> R {
    let _guard = common::zoned_ctx();
    // The example uses Europe/Paris.
    zones_or_skip_ok!();
    quick_start()
}

#[test]
fn creating_values_runs() -> R {
    let _guard = common::zoned_ctx();
    creating_values()
}

#[test]
fn formatting_runs() -> R {
    let _guard = common::zoned_ctx();
    // The last line of the example prints French.
    if !xtime::Locale::is_available("fr") {
        println!("skipped: locale data not built in");
        return Ok(());
    }
    formatting()
}

#[test]
fn math_and_time_zones_runs() -> R {
    let _guard = common::zoned_ctx();
    // The example uses America/New_York.
    zones_or_skip_ok!();
    math_and_time_zones()
}

#[test]
fn durations_runs() -> R {
    let _guard = common::zoned_ctx();
    durations()
}

#[test]
fn calendars_and_locales_runs() -> R {
    let _guard = common::zoned_ctx();
    // The example prints Indonesian.
    if !xtime::Locale::is_available("id") {
        println!("skipped: locale data not built in");
        return Ok(());
    }
    calendars_and_locales()
}

#[test]
fn deterministic_tests_runs() -> R {
    // The example sets up its own scope.
    deterministic_tests()
}
