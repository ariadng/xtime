// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The edge cases of the research audit for DateTime core, zones,
//! settings, parsing and validity, as a data-driven test.
//!
//! `tests/audit_vectors/core.tsv` is extracted from section 4 of
//! `docs/research/luxon-research-audit.md` by
//! `tests/audit_vectors/extract.py` (the rows of the other areas are in
//! `cases.tsv` and run in `tests/audit_cases.rs`): every row is a
//! JavaScript expression and the text the audit's harness printed for it
//! on Luxon master f427515, and, where the two builds differ, on the
//! published 3.7.2 tag. This file holds the Rust form of each expression.
//!
//! Every row runs under the default reference and is compared with the
//! master text. A row on which the builds differ runs a second time under
//! `LuxonReference::Release372` and is compared with the tag text.
//!
//! Outcomes:
//!
//! - `Same`: the Rust form prints exactly the audit's text.
//! - `Items`: the audit's value is a list and only some of its elements
//!   have a Rust form; those print exactly the audit's text. The rest is
//!   JavaScript-only (coercion, object identity, invalid objects).
//! - `Deviation`: xtime prints something else on purpose; the value and
//!   the reason (a row of `docs/plan/deviations.md`) are pinned here.
//! - `Skip`: the expression needs JavaScript semantics or an invalid
//!   object, which have no Rust form. The reason is printed and counted.

#[macro_use]
mod common;

use std::collections::BTreeMap;
use xtime::__internal::js_number_to_string as num;
use xtime::{
    DateField, DateObject, DateTime, DateTimeOptions, Disambiguation, DurationObject, Error,
    ErrorKind, FixedOffsetZone, FormatOptions, IanaZone, Info, IsoFormat, IsoOptions,
    LocaleOptions, LuxonReference, MonthWidth, NumberingSystem, OffsetStyle, RelativeOptions,
    Settings, SettingsOverride, StartOfOptions, TimeZone, Unit, WeekSettings, Zone,
};

const CASES: &str = include_str!("audit_vectors/core.tsv");

enum Outcome {
    Same(String),
    Items(Vec<(usize, String)>, &'static str),
    Deviation(String, &'static str),
    Skip(&'static str),
}
use Outcome::{Deviation, Items, Same, Skip};

// ------------------------------------------------------------ notation

fn q(text: impl AsRef<str>) -> String {
    format!("\"{}\"", text.as_ref())
}

fn list<T: AsRef<str>>(items: &[T]) -> String {
    let items: Vec<&str> = items.iter().map(AsRef::as_ref).collect();
    format!("[{}]", items.join(", "))
}

fn flag(b: bool) -> String {
    b.to_string()
}

/// The audit's escapes for the narrow spaces.
fn esc(text: &str) -> String {
    text.replace('\u{202f}', "<U+202F>")
        .replace('\u{2009}', "<U+2009>")
}

fn utc() -> DateTimeOptions {
    DateTimeOptions::new().zone("utc")
}

fn zone(name: &str) -> DateTimeOptions {
    DateTimeOptions::new().zone(name)
}

fn nyo() -> DateTimeOptions {
    zone("America/New_York")
}

fn lho() -> DateTimeOptions {
    zone("Australia/Lord_Howe")
}

fn keep() -> DateTimeOptions {
    DateTimeOptions::new().set_zone(true)
}

fn u(text: &str) -> DateTime {
    DateTime::from_iso_with(text, &utc()).unwrap()
}

fn ny(text: &str) -> DateTime {
    DateTime::from_iso_with(text, &nyo()).unwrap()
}

fn ymd(y: i32, m: u8, d: u8) -> DateTime {
    DateTime::utc_ymd(y, m, d).unwrap()
}

fn dobj() -> DateObject {
    DateObject::new()
}

fn o() -> DurationObject {
    DurationObject::new()
}

/// The audit prints a DateTime as `toISO()` or as
/// `INVALID(reason / explanation)`. An explanation Luxon does not give is
/// `undefined` there, except for the 12-hour check, which passes `null`.
fn show(result: xtime::Result<DateTime>) -> String {
    match result {
        Ok(dt) => dt.to_iso(),
        Err(e) => {
            let missing = if e.kind() == ErrorKind::InvalidHour12 {
                "null"
            } else {
                "undefined"
            };
            format!(
                "INVALID({} / {})",
                e.reason(),
                e.explanation().unwrap_or_else(|| missing.to_string())
            )
        }
    }
}

/// `invalidReason`: the reason, or `null` for a valid value.
fn reason<T>(result: xtime::Result<T>) -> String {
    match result {
        Ok(_) => "null".to_string(),
        Err(e) => q(e.reason()),
    }
}

/// `invalidExplanation`.
fn explanation<T>(result: xtime::Result<T>) -> String {
    match result {
        Ok(_) => "null".to_string(),
        Err(e) => q(e.explanation().unwrap_or_default().replace('"', "\\\"")),
    }
}

/// A thrown error: `THROWS <class>: <message>`.
fn throws<T>(result: xtime::Result<T>) -> String {
    match result {
        Ok(_) => "no error".to_string(),
        Err(e) => {
            let (class, message) = match &e {
                Error::InvalidArgument(message) => ("InvalidArgumentError", message.clone()),
                Error::InvalidUnit(unit) => ("InvalidUnitError", format!("Invalid unit {unit}")),
                Error::ConflictingSpecification(message) => {
                    ("ConflictingSpecificationError", (*message).to_string())
                }
                other => ("Error", other.to_string()),
            };
            format!("THROWS {class}: {message}")
        }
    }
}

fn hole(dt: &DateTime) -> String {
    list(&[q(dt.to_iso()), flag(dt.was_hole())])
}

fn locale_weeks() -> StartOfOptions {
    StartOfOptions {
        use_locale_weeks: true,
    }
}

fn nz(spec: &str) -> xtime::Result<TimeZone> {
    TimeZone::parse(spec)
}

fn offset_at_zero(spec: &str) -> String {
    num(nz(spec).unwrap().offset(0))
}

fn at_now(now: i64) -> xtime::SettingsGuard {
    Settings::scoped(SettingsOverride::new().now(now))
}

/// Luxon's rule for a local time that occurs twice: the offset of "now".
fn compat(o: DateTimeOptions) -> DateTimeOptions {
    o.disambiguation(Disambiguation::LuxonCompat)
}

const JAN: i64 = 1_579_089_600_000; // Date.UTC(2020, 0, 15, 12)
const MAX: i64 = 8_640_000_000_000_000;

// --------------------------------------------------------------- cases

#[allow(clippy::too_many_lines)]
fn run(id: &str) -> Outcome {
    let r4 = "R-4: in the years 0 to 99 a time that carries into another day keeps the carry";
    let s6 = "S-6: weekday 0 and week number 0 are errors, not `not given`";
    let s5 = "S-5: the minutes of an offset stop at 59";
    let typed = "a string or another type where a number is expected; the arguments are typed";
    let invalid = "an invalid object; fallible functions return Err";
    let fraction = "fractional epoch milliseconds; a DateTime holds whole milliseconds";
    match id {
        // ---------------------------------------------------- DateTime
        "E001" => Deviation(
            show(DateTime::from_object_with(dobj().year(50).hour(24), &utc())),
            r4,
        ),
        "E002" => Same(show(DateTime::from_object_with(
            dobj().year(2050).hour(24),
            &utc(),
        ))),
        "E003" => Deviation(
            show(DateTime::from_iso_with("0050-01-01T24:00", &utc())),
            r4,
        ),
        "E004" => Deviation(show(ymd(50, 5, 25).set(dobj().hour(25))), r4),
        "E005" => Same(show(ymd(2050, 5, 25).set(dobj().hour(25)))),
        "E006" => Deviation(
            show(
                DateTime::utc(99, 12, 31, 23, 0, 0, 0)
                    .unwrap()
                    .set(dobj().minute(75)),
            ),
            r4,
        ),
        "E007" => Same(show(ymd(50, 5, 25).set(dobj().day(0)))),
        "E008" => Same(show(ymd(99, 12, 1).set(dobj().day(32)))),
        "E009" => Same(list(&[
            show(ymd(2020, 7, 15).set(dobj().ordinal(0))),
            show(ymd(2020, 7, 15).set(dobj().week_number(-60))),
            show(ymd(2020, 7, 15).set(dobj().week_number(0))),
        ])),
        "E010" => Same(list(&[
            show(ymd(2021, 7, 15).set(dobj().ordinal(366))),
            show(ymd(2021, 7, 15).set(dobj().ordinal(1000))),
        ])),
        "E011" | "E012" | "E013" => Skip(fraction),
        "E014" => {
            // Two spellings of one unit: the last one wins.
            let d = DurationObject::from_pairs(&[("day", 1.0), ("days", 2.0)]).unwrap();
            Same(q(ymd(2020, 1, 1).plus(d).unwrap().to_iso_date()))
        }
        "E015" | "E017" | "E044" | "E045" | "E267" => Skip(invalid),
        "E016" | "E223" | "E224" => Skip("`null` as an argument; there is no null"),
        "E018" => Deviation(
            show(DateTime::from_object_with(dobj().weekday(0), &utc())),
            s6,
        ),
        "E019" => Deviation(
            list(&[
                show(DateTime::from_object_with(dobj().week_year(0), &utc())),
                show(DateTime::from_object_with(
                    dobj().week_year(0).weekday(1),
                    &utc(),
                )),
                show(DateTime::from_object_with(dobj().week_number(0), &utc())),
            ]),
            s6,
        ),
        "E020" => Same(show(ymd(2020, 7, 15).set(dobj().year(2000).weekday(1)))),
        "E021" => Deviation(
            show(ymd(2017, 5, 25).set(dobj().week_number(0).year(2018))),
            "S-6: week number 0 is a given field, and mixing it with a calendar year is the conflict Luxon reports for a non-zero week",
        ),
        "E022" | "E264" => Skip(typed),
        "E023" => Skip("`utc()` with a zone option; `DateTime::utc*` takes no zone"),
        "E024" => Same(q(ny("2017-03-12T12:00")
            .to_relative_with(&RelativeOptions::new().base(&ny("2017-03-11T12:00")))
            .unwrap())),
        "E025" => {
            let dt = DateTime::utc(2016, 5, 25, 9, 8, 7, 6).unwrap();
            Items(
                vec![(
                    2,
                    q(
                        dt.to_iso_date_with(&IsoOptions::new().precision(DateField::Hour))
                            .unwrap(),
                    ),
                )],
                "a precision that is no part of the ISO text is an Err (Luxon prints text without the `T`); the format is an enum",
            )
        }
        "E026" | "E033" | "E036" | "E159" => {
            Skip("an unknown option string throws; the options are enums")
        }
        "E027" => Same(q(DateTime::utc(2016, 5, 25, 9, 8, 0, 0)
            .unwrap()
            .to_iso_with(
                &IsoOptions::new()
                    .precision(DateField::Second)
                    .suppress_seconds(true),
            )
            .unwrap())),
        "E028" => Same(q(DateTime::utc(2016, 5, 25, 9, 8, 7, 0)
            .unwrap()
            .to_iso_time_with(
                &IsoOptions::new()
                    .precision(DateField::Day)
                    .include_prefix(true),
            )
            .unwrap())),
        "E029" => Same(list(&[
            q(ymd(-5, 1, 1).to_iso_week_date()),
            q(ymd(12345, 1, 1).to_iso_week_date()),
            q(ymd(-10, 7, 13).to_rfc2822()),
        ])),
        "E030" => {
            let dt = DateTime::utc(2020, 1, 1, 12, 0, 0, 0).unwrap();
            Items(
                vec![(2, q(dt.to_utc_offset(5).unwrap().zone_name()))],
                "D19: an offset of half a minute cannot be written; offsets are whole minutes by type",
            )
        }
        "E031" => {
            let dt = DateTime::utc(2014, 8, 6, 13, 7, 0, 0).unwrap();
            Deviation(
                list(&[60, 15 * 60, -13 * 60, 330].map(|offset| {
                    q(esc(&dt
                        .to_utc_offset(offset)
                        .unwrap()
                        .to_locale_string(FormatOptions::TIME_WITH_SHORT_OFFSET)))
                })),
                "host detail: ICU prints U+202F before AM/PM for some zones and a space for others; xtime always prints a space",
            )
        }
        "E032" => {
            let base = ymd(2020, 1, 1);
            let dt = ymd(2020, 1, 4);
            Same(list(&[
                q(dt.to_relative_with(
                    &RelativeOptions::new()
                        .base(&base)
                        .numbering_system(NumberingSystem::Arab),
                )
                .unwrap()),
                q(dt.to_relative_with(
                    &RelativeOptions::new().base(&base).locale("en-US-u-nu-arab"),
                )
                .unwrap()),
            ]))
        }
        "E034" => Same(q(ymd(2020, 1, 1)
            .to_relative_with(
                &RelativeOptions::new()
                    .base(&ymd(2020, 1, 1))
                    .padding(3_600_000),
            )
            .unwrap())),
        "E035" => {
            let dt = DateTime::utc(2020, 7, 15, 5, 30, 0, 0).unwrap();
            let base = ymd(2020, 7, 15);
            Same(list(&[
                q(
                    dt.to_relative_with(&RelativeOptions::new().base(&base).round(false))
                        .unwrap(),
                ),
                q(dt.to_relative_with(&RelativeOptions::new().base(&base))
                    .unwrap()),
            ]))
        }
        "E037" => Same(hole(
            &ny("2017-03-11T02:30").plus(o().days(1).hours(-1)).unwrap(),
        )),
        "E038" => Same(hole(
            &ny("2017-03-11T02:30")
                .plus(o().days(1).minutes(-30))
                .unwrap(),
        )),
        "E039" => {
            let casablanca = zone("Africa/Casablanca");
            Same(list(&[
                flag(
                    DateTime::local_with(DateObject::ymd(2020, 1, 15), &casablanca)
                        .unwrap()
                        .is_in_dst(),
                ),
                flag(
                    DateTime::local_with(DateObject::ymd(2020, 4, 25), &casablanca)
                        .unwrap()
                        .is_in_dst(),
                ),
            ]))
        }
        "E040" => Same(list(&[
            q(
                DateTime::from_iso_with("2017-11-05T01:30", &zone("Pacific/Honolulu"))
                    .unwrap()
                    .set_zone_keep_local("America/New_York")
                    .unwrap()
                    .to_iso(),
            ),
            q(
                DateTime::from_iso_with("2017-11-05T01:30", &zone("Asia/Tokyo"))
                    .unwrap()
                    .set_zone_keep_local("America/New_York")
                    .unwrap()
                    .to_iso(),
            ),
        ])),
        "E041" => Same(show(
            DateTime::from_iso_with("2021-01-04", &utc().locale("en-US"))
                .unwrap()
                .start_of_with(Unit::Week, locale_weeks()),
        )),
        "E042" => Deviation(
            list(&[
                show(DateTime::from_millis(-MAX)),
                show(DateTime::from_millis_with(-MAX, &utc())),
                show(DateTime::from_millis(MAX)),
            ]),
            "L416: the first and last instants also show in zones away from UTC (Luxon cannot compute their local fields and reports an invalid value)",
        ),
        "E043" => {
            let _now = at_now(1_581_336_000_000); // Date.UTC(2020, 1, 10, 12)
            Same(show(DateTime::from_object_with(dobj().day(31), &utc())))
        }
        "E046" | "E047" => {
            Skip("a duck-typed zone object; a custom zone implements the `Zone` trait")
        }

        // ------------------------------------- zones, settings, Info
        "E153" => Items(
            vec![
                (0, offset_at_zero("UTC+0:30")),
                (1, offset_at_zero("utc-00:30")),
                (2, q(nz("utc-00:30").unwrap().name())),
            ],
            "object identity and the sign of a zero offset are JavaScript-only",
        ),
        "E154" => Same(list(&[
            q(nz("UTC+5:07").unwrap().name()),
            flag(nz("utc+5:7").is_ok()),
            flag(nz("UTC +3").is_ok()),
            flag(nz("UTC+3:30:00").is_ok()),
        ])),
        "E155" => Deviation(
            list(&[
                offset_at_zero("UTC+24"),
                offset_at_zero("UTC+99"),
                flag(nz("UTC+1:60").is_ok()),
                flag(nz("UTC+1:99").is_ok()),
                flag(nz("UTC+100").is_ok()),
            ]),
            s5,
        ),
        "E156" => Same(list(&[
            offset_at_zero("Etc/GMT+12"),
            offset_at_zero("Etc/GMT-14"),
            flag(nz("Etc/GMT+13").is_ok()),
            flag(nz("Etc/GMT-15").is_ok()),
        ])),
        "E157" => Skip("JavaScript values as zone specifiers (`\"\"`, 1.5, NaN, true, an object)"),
        "E158" => {
            let styles = |minutes: i32| {
                let zone = FixedOffsetZone::instance(minutes).unwrap();
                q(
                    [OffsetStyle::Narrow, OffsetStyle::Short, OffsetStyle::Techie]
                        .map(|style| zone.format_offset(0, style))
                        .join(" "),
                )
            };
            Items(
                vec![(0, styles(-30)), (1, styles(-330)), (2, styles(307))],
                "D19: an offset of 5.5 minutes cannot be written",
            )
        }
        "E160" => {
            let row = |minutes: i32| {
                let zone = FixedOffsetZone::instance(minutes).unwrap();
                list(&[q(zone.name()), q(zone.iana_name()), "true".to_string()])
            };
            Deviation(
                list(&[row(-30), row(330), row(180)]),
                "quirk 24: `Etc/GMT-5:30` is not a zone; an offset with minutes is named `+05:30`. An offset of 5.5 minutes cannot be written (D19)",
            )
        }
        "E161" => {
            let at = -5_364_662_400_000; // Date.UTC(1800, 0, 1)
            Deviation(
                list(
                    &[
                        "America/New_York",
                        "Europe/Amsterdam",
                        "Europe/Paris",
                        "Europe/London",
                        "Asia/Kolkata",
                    ]
                    .map(|name| num(IanaZone::create(name).unwrap().offset(at))),
                ),
                "zone data before 1970: the embedded database keeps Europe/Amsterdam's own local mean time (+0:19:32); ICU reads the zone as Europe/Brussels (+0:17:30)",
            )
        }
        "E162" => {
            let zone = IanaZone::create("America/New_York").unwrap();
            Same(list(&[
                num(zone.offset(-2_717_654_400_000)), // 1883-11-18T16:00Z
                num(zone.offset(-2_717_650_800_000)), // 1883-11-18T17:00Z
            ]))
        }
        "E163" => {
            // Whatever zone this host has: its offset in 1800 is the exact
            // one of that zone, not a whole number of minutes, so a value
            // of 1800 is the same instant in "system" and in the zone the
            // system names.
            let zone = xtime::SystemZone::instance();
            let ts = -5_364_662_400_000; // 1800-01-01T00:00Z
            let exact = zone.offset(ts) == f64::from(zone.offset_seconds(ts)) / 60.0;
            let year = dobj().year(1800);
            let at = |name: &str| {
                DateTime::from_object_with(year, &DateTimeOptions::new().zone(name))
                    .map(|dt| dt.to_millis())
            };
            let apart = match (at("system"), at(&zone.name())) {
                (Ok(a), Ok(b)) => (a - b).to_string(),
                _ => "error".to_string(),
            };
            Deviation(
                list(&[exact.to_string(), apart]),
                "the system zone has the exact offset of its zone, also before standard time (New York in 1800: -4:56:02); Luxon reads `Date#getTimezoneOffset`, which is whole minutes, and is 2 s off there",
            )
        }
        "E164" => Deviation(
            list(
                &["utc", "etc/gmt", "Asia/Kolkata", "US/Eastern", "CET"].map(|name| {
                    list(&[
                        q(IanaZone::create(name).unwrap().name()),
                        q(IanaZone::normalize_zone(name).unwrap()),
                    ])
                }),
            ),
            "zone names come from the IANA database, not from ICU: a name is put into the spelling of the database and a link keeps its own name (ICU maps `Asia/Kolkata` to `Asia/Calcutta` and `CET` to `Europe/Brussels`)",
        ),
        "E165" => Items(
            vec![
                (
                    1,
                    flag(
                        IanaZone::create("Asia/Calcutta")
                            .unwrap()
                            .equals(&IanaZone::create("Asia/Kolkata").unwrap()),
                    ),
                ),
                (
                    2,
                    flag(
                        IanaZone::create("america/new_york")
                            .unwrap()
                            .equals(&IanaZone::create("America/New_York").unwrap()),
                    ),
                ),
            ],
            "object identity (`===`) is JavaScript-only",
        ),
        "E166" => Skip("an invalid zone object; an unknown zone is an Err"),
        "E167" => Skip("`offsetName` without a format; the format is a required enum"),
        "E168" => {
            let dt = DateTime::from_millis_with(1_593_561_600_000, &nyo().locale("fr")).unwrap();
            Deviation(
                list(&[
                    q(dt.offset_name_short().unwrap_or_default()),
                    q(dt.offset_name_long().unwrap_or_default()),
                ]),
                "L276: offset names are English text and abbreviations in every locale",
            )
        }
        "E169" => Items(
            vec![
                (1, flag(Info::has_dst(60).unwrap())),
                (2, flag(Info::has_dst("Asia/Tokyo").unwrap())),
            ],
            "an unknown zone is an Err (Luxon answers `true` for its invalid zone object)",
        ),
        "E170" => Skip("`null` as a zone throws; there is no null"),
        "E171" => {
            let _now = at_now(1_275_350_400_000); // Date.UTC(2010, 5, 1)
            Same(flag(Info::has_dst("America/Sao_Paulo").unwrap()))
        }
        "E172" => Items(
            vec![(1, reason(SettingsOverride::new().zone("blorp")))],
            "an unknown default zone is refused when it is set (Luxon stores an invalid zone and every later DateTime is invalid)",
        ),
        "E173" => Skip("object identity (`===`) is JavaScript-only"),
        "E174" => {
            let cutoff = |year: i32| {
                let _scope = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(year));
                Settings::two_digit_cutoff_year().to_string()
            };
            Deviation(
                list(&[cutoff(2050), cutoff(100), cutoff(-1)]),
                "R-9: a negative cutoff year is stored as its non-negative remainder (99); strings, fractions and null are not numbers here",
            )
        }
        "E175" => {
            let years = |texts: &[&str]| {
                list(
                    &texts
                        .iter()
                        .map(|text| {
                            DateTime::from_format_with(text, "yy", &utc())
                                .unwrap()
                                .year()
                                .to_string()
                        })
                        .collect::<Vec<_>>(),
                )
            };
            let default = years(&["59", "60", "61", "00", "99"]);
            let _scope = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(0));
            Same(list(&[default, years(&["00", "01", "99"])]))
        }
        "E176" => Same(throws(WeekSettings::new(1, 0, &[6]))),
        "E177" => Skip(typed),
        "E178" => {
            let ws = WeekSettings::new(1, 7, &[]).unwrap();
            let _scope = Settings::scoped(SettingsOverride::new().week_settings(ws));
            let ws = Settings::default_week_settings().unwrap();
            Same(format!(
                "{{\"firstDay\":{},\"minimalDays\":{},\"weekend\":[{}]}}",
                ws.first_day(),
                ws.minimal_days(),
                ws.weekend()
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ))
        }
        "E179" => Same(throws(WeekSettings::new(9, 1, &[1]))),
        "E187" | "E188" => Skip("Luxon's internal `Locale` class"),
        "E189" => {
            let loc = LocaleOptions::new()
                .locale("en-US-u-nu-arab")
                .numbering_system(NumberingSystem::Latn);
            let dt = DateTime::from_millis_with(
                0,
                &utc()
                    .locale("en-US-u-nu-arab")
                    .numbering_system(NumberingSystem::Latn),
            )
            .unwrap();
            Deviation(
                list(&[
                    q(dt.to_locale_string(FormatOptions::DATE_SHORT)),
                    q(Info::months(MonthWidth::Numeric, &loc)
                        .first()
                        .cloned()
                        .unwrap_or_default()),
                ]),
                "an explicit numbering system wins over the `-u-nu-` keyword of the tag; Luxon appends it to the tag after the keyword, where ICU ignores it",
            )
        }
        "E190" => Same(list(&[flag(
            DateTime::from_millis_with(0, &DateTimeOptions::new().locale("not a locale")).is_ok(),
        )])),
        "E191" => Deviation(
            q(DateTime::from_millis_with(0, &utc().locale("not a locale"))
                .unwrap()
                .to_format("MMM")),
            "a locale tag that is not well formed falls back to en-US text; Luxon throws a RangeError when the value is formatted",
        ),
        "E192" => Deviation(
            list(&["utc+3", "utc-13", "utc+14", "utc+15"].map(|z| {
                q(esc(&DateTime::from_millis_with(
                    1_407_330_420_000, // Date.UTC(2014, 7, 6, 13, 7)
                    &zone(z).locale("en-US"),
                )
                .unwrap()
                .to_locale_string(FormatOptions::DATETIME_FULL)))
            })),
            "host detail: ICU prints U+202F before AM/PM for some zones and a space for others; xtime always prints a space",
        ),
        "E193" => Same(list(&[
            q(DateTime::from_millis_with(0, &zone("UTC-0"))
                .unwrap()
                .to_iso()),
            q(DateTime::from_millis_with(
                0,
                &DateTimeOptions::new().zone(IanaZone::create("UTC").unwrap()),
            )
            .unwrap()
            .to_iso()),
            q(DateTime::from_millis_with(0, &zone("utc+99"))
                .unwrap()
                .to_iso()),
        ])),
        "E194" => {
            // Luxon guesses with the offset of "now" (and caches it).
            let fields = DateObject::ymd(2017, 11, 5).hms(1, 30, 0);
            let offset_with_now = |now: i64| {
                let _now = at_now(now);
                DateTime::local_with(fields, &compat(nyo()))
                    .unwrap()
                    .offset()
                    .to_string()
            };
            Items(
                vec![
                    (0, offset_with_now(1_484_438_400_000)), // 2017-01-15
                    (2, offset_with_now(1_500_076_800_000)), // 2017-07-15
                ],
                "with `Disambiguation::LuxonCompat`; Luxon's second value comes from a cache that outlives the clock change, and xtime has no such cache",
            )
        }
        "E195" => Skip("a clock that is not a function throws; the clock is typed"),

        // ---------------------------------------------------- parsing
        "E196" => Same(show(DateTime::from_iso("092415"))),
        "E197" => Same(list(&[
            show(DateTime::from_iso_with("-000000-01-01", &utc())),
            reason(DateTime::from_iso_with("+10000-01-01", &utc())),
        ])),
        "E198" => Same(list(&[
            q(DateTime::from_iso_with("2016-05-25T09:24:15-00", &keep())
                .unwrap()
                .zone_name()),
            q(
                DateTime::from_iso_with("2016-05-25T09:24:15-00:30", &keep())
                    .unwrap()
                    .zone_name(),
            ),
        ])),
        "E199" => Same(list(&[
            reason(DateTime::from_iso_with("2016-05-25T24:00:00.001", &utc())),
            explanation(DateTime::from_iso_with("2016-W21-0", &utc())),
        ])),
        "E200" => Deviation(
            show(DateTime::from_iso_with(
                "2016-05-14T10:23:54+01:00[Europe/Paris]",
                &keep(),
            )),
            "S-1: an offset the bracketed zone does not have is an error (`strict_offset(false)` gives Luxon's answer)",
        ),
        "E201" => Same(show(DateTime::from_iso_with(
            "09:24[Europe/Paris]",
            &keep(),
        ))),
        "E202" => Deviation(
            list(&[reason(DateTime::from_iso_with(
                "2016-05-25T09:24+99:99",
                &keep(),
            ))]),
            s5,
        ),
        "E203" => Same(reason(DateTime::from_rfc2822_with(
            "Tue, 01 Nov 2016 (c1) 13:23:12 (c2 (nested)) +0630",
            &keep(),
        ))),
        "E204" => Same(list(&[
            reason(DateTime::from_rfc2822("Tue, 01 Nov 2016 13:23:12 UTC")),
            q(
                DateTime::from_rfc2822_with("1 Nov 016 13:23:12 PST", &keep())
                    .unwrap()
                    .to_iso(),
            ),
        ])),
        "E205" => Same(show(DateTime::from_rfc2822_with(
            "Tue, 01 Nov 2016 13:23:12 UT",
            &utc(),
        ))),
        "E206" => Same(explanation(DateTime::from_rfc2822(
            "Tue, 01 Nov 2016 24:00:00 +0000",
        ))),
        "E207" => Same(list(&[
            explanation(DateTime::from_http("Sunday, 06-Nov-59 08:49:37 GMT")),
            reason(DateTime::from_http("Sun Nov 6 08:49:37 1994")),
        ])),
        "E208" => Same(explanation(DateTime::from_http("garbage"))),
        "E209" => Same(list(&[
            reason(DateTime::from_sql_with(
                "2017-05-15 09:12:34.342  +06:00",
                &utc(),
            )),
            q(DateTime::from_sql_with("2017-05-15 09:12:34 EST", &keep())
                .unwrap()
                .to_iso()),
        ])),
        "E210" => {
            let explain =
                DateTime::from_format_explain("2014 3", "yyyy q", &DateTimeOptions::new());
            let result = explain.result;
            Deviation(
                format!(
                    "{{\"year\":{},\"month\":{}}}",
                    result.year.unwrap_or(0),
                    result.month.unwrap_or(0)
                ),
                "a DateObject has no quarter; the quarter is in `Explain::matches`",
            )
        }
        "E211" => Same(list(&[
            show(DateTime::from_format_with("00 AM", "hh a", &utc())),
            show(DateTime::from_format_with("13:07 PM", "h:mm a", &utc())),
            show(DateTime::from_format_with("13:07", "h:mm", &utc())),
        ])),
        "E212" => Same(show(DateTime::from_format_with("04.0123", "ss.u", &utc()))),
        "E213" => Deviation(
            show(DateTime::from_format_with(
                "１９８２",
                "yyyy",
                &utc().numbering_system(NumberingSystem::Fullwide),
            )),
            "R-13: every digit of a numbering system is read (Luxon reads the full-width 8 and 9 wrongly)",
        ),
        "E214" => Deviation(
            show(DateTime::from_format_with(
                "|九八二",
                "yyyy",
                &utc().numbering_system(NumberingSystem::Hanidec),
            )),
            "R-13: Luxon's digit expression for `hanidec` is a character class that also takes `|`; xtime reads digits only",
        ),
        "E215" => {
            let arab = || utc().numbering_system(NumberingSystem::Arab);
            Deviation(
                list(&[
                    show(DateTime::from_format_with(
                        "+٠٥:٣٠",
                        "ZZ",
                        &arab().set_zone(true),
                    )),
                    show(DateTime::from_format_with("٠٤.٥", "ss.u", &arab())),
                    show(DateTime::from_format_with("٠٤.٥", "ss.uuu", &arab())),
                ]),
                "R-13: offsets and the `u` token are read in every numbering system (Luxon gives offset 0 and 0 ms)",
            )
        }
        "E216" => Deviation(
            list(&[
                reason(DateTime::from_format_with(
                    "13:07 Foo.Bar",
                    "HH:mm z",
                    &keep(),
                )),
                reason(DateTime::from_format_with("13:07 Foo5", "HH:mm z", &keep())),
                reason(DateTime::from_format_with(
                    "13:07 Etc/GMT-5",
                    "HH:mm z",
                    &keep(),
                )),
            ]),
            "quirk 13: the `z` token accepts digits, so `Foo5` is an unknown zone and `Etc/GMT-5` parses",
        ),
        "E217" => Same(show(DateTime::from_format_with(
            "2014-11-02 01:30 America/New_York -0500",
            "yyyy-MM-dd HH:mm z ZZZ",
            &keep(),
        ))),
        "E218" => Same(show(DateTime::from_format_with(
            "2014-11-02 01:30 America/New_York -0400",
            "yyyy-MM-dd HH:mm z ZZZ",
            &keep(),
        ))),
        "E219" => Same(throws(DateTime::from_format_with(
            "2014 08 218",
            "yyyy MM ooo",
            &utc(),
        ))),
        "E220" => Same(list(&[
            reason(DateTime::from_format_with("8/6/2014,1:07 PM", "f", &utc())),
            q(
                DateTime::from_format_with("August 6, 2014 at 1:07 PM +0000", "fff", &utc())
                    .unwrap()
                    .to_iso(),
            ),
            flag(DateTime::from_format_with("1:07\tPM", "t", &utc()).is_ok()),
            flag(DateTime::from_format_with("1:07\nPM", "t", &utc()).is_ok()),
            flag(DateTime::from_format_with("1:07\u{202f}PM", "t", &utc()).is_ok()),
        ])),
        "E221" => Same(list(
            &[
                "Anno\u{202f}Domini 2014",
                "Anno\tDomini 2014",
                "Anno\u{a0}Domini 2014",
            ]
            .map(|text| flag(DateTime::from_format_with(text, "GG yyyy", &utc()).is_ok())),
        )),
        "E222" => Same(list(&[
            reason(DateTime::from_format_with("x", "'x'", &utc())),
            reason(DateTime::from_format_with("PM", "a", &utc())),
            reason(DateTime::from_format_with("A", "GGGGG", &utc())),
        ])),
        "E236" => {
            let basic = IsoOptions::new().format(IsoFormat::Basic);
            let dt = ny("2016-05-25T09:08:07");
            Same(list(&[
                q(dt.to_iso_with(&basic).unwrap()),
                q(dt.to_iso_time_with(&basic).unwrap()),
            ]))
        }

        // ------------------------------------------- validity and math
        "E237" => Same(hole(
            &DateTime::from_iso_with("2020-10-04T02:15", &lho()).unwrap(),
        )),
        "E238" => {
            let dt = DateTime::from_iso_with("2020-04-05T01:45", &compat(lho())).unwrap();
            let offsets: Vec<String> = dt
                .get_possible_offsets()
                .iter()
                .map(|x| q(x.to_iso()))
                .collect();
            Same(list(&[
                list(&offsets),
                q(dt.to_iso()),
                q(DateTime::from_iso_with("2020-04-05T00:45", &lho())
                    .unwrap()
                    .plus(o().hours(2))
                    .unwrap()
                    .to_iso()),
            ]))
        }
        "E239" => {
            let _now = at_now(JAN);
            Same(show(DateTime::from_iso_with(
                "2020-04-05T01:45",
                &compat(lho()),
            )))
        }
        "E240" => Same(list(&[show(DateTime::from_iso_with(
            "2020-04-05T02:30",
            &compat(zone("Australia/Sydney")),
        ))])),
        "E241" => {
            let _now = at_now(JAN);
            Same(list(&[show(DateTime::from_iso_with(
                "2020-04-05T02:30",
                &compat(zone("Australia/Sydney")),
            ))]))
        }
        "E242" => Same(hole(
            &DateTime::from_iso_with("2020-03-29T01:30", &zone("Antarctica/Troll")).unwrap(),
        )),
        "E243" => {
            let dt = DateTime::from_iso_with("2020-10-25T02:30", &compat(zone("Antarctica/Troll")))
                .unwrap();
            let offsets: Vec<String> = dt
                .get_possible_offsets()
                .iter()
                .map(|x| x.offset().to_string())
                .collect();
            Same(list(&[dt.to_iso(), list(&offsets)]))
        }
        "E244" => {
            let _now = at_now(JAN);
            Same(show(DateTime::from_iso_with(
                "2020-10-25T02:30",
                &compat(zone("Antarctica/Troll")),
            )))
        }
        "E245" => Same(show(DateTime::from_iso_with(
            "2011-12-30T12:00",
            &zone("Pacific/Apia"),
        ))),
        "E246" => Same(show(
            DateTime::from_iso_with("2017-10-15T12:00", &zone("America/Sao_Paulo"))
                .unwrap()
                .end_of(Unit::Day),
        )),
        "E247" => {
            let (a, b) = (ny("2017-11-06"), ny("2017-11-05"));
            let hours = a.diff(&b, Unit::Hour).unwrap();
            let both = a.diff(&b, Unit::Day | Unit::Hour).unwrap();
            Same(list(&[
                format!("{{\"hours\":{}}}", num(hours.hours())),
                format!(
                    "{{\"days\":{},\"hours\":{}}}",
                    num(both.days()),
                    num(both.hours())
                ),
            ]))
        }
        "E248" => Same(show(ny("2017-03-11T01:30").plus(o().days(1).hours(1)))),
        "E249" => Same(list(&[
            format!(
                "{{\"years\":{}}}",
                num(u("2021-03-01")
                    .diff(&u("2020-02-29"), Unit::Year)
                    .unwrap()
                    .years())
            ),
            format!(
                "{{\"months\":{}}}",
                num(u("2020-03-01")
                    .diff(&u("2020-01-31"), Unit::Month)
                    .unwrap()
                    .months())
            ),
            format!(
                "{{\"days\":{}}}",
                num(u("2017-01-02T01:00")
                    .diff(&u("2017-01-01T23:00"), Unit::Day)
                    .unwrap()
                    .days())
            ),
        ])),
        "E250" => {
            let days = |a: &str, b: &str| {
                format!(
                    "{{\"days\":{}}}",
                    num(u(a).diff(&u(b), Unit::Day).unwrap().days())
                )
            };
            Same(list(&[
                days("2017-01-03", "2017-01-01"),
                days("2017-01-01", "2017-01-01"),
                days("2017-01-03T12:00", "2017-01-01"),
            ]))
        }
        "E251" => Deviation(
            format!(
                "{{\"milliseconds\":{}}}",
                num(ymd(2017, 3, 1)
                    .diff(&ymd(2017, 1, 1), xtime::UnitSet::EMPTY)
                    .unwrap()
                    .milliseconds())
            ),
            "an empty unit set means milliseconds, the default of `diff`; Luxon throws for an empty array",
        ),
        "E252" => Same(list(&[
            show(ymd(0, 2, 29).plus(o().years(1))),
            show(DateTime::utc_ymd(-4, 2, 29)),
            reason(DateTime::utc_ymd(-1, 2, 29)),
        ])),
        "E253" => Same(show(u("0099-12-31").plus(o().days(61)))),
        "E254" => Same(show(ymd(275_760, 9, 12).plus(o().days(2).hours(-24)))),
        "E255" => {
            let tokyo = zone("Asia/Tokyo");
            Deviation(
                list(&[
                    show(DateTime::from_millis_with(MAX, &tokyo)),
                    show(DateTime::from_millis_with(MAX - 9 * 3_600_000, &tokyo)),
                    flag(DateTime::from_millis_with(MAX - 9 * 3_600_000 + 1, &tokyo).is_ok()),
                    flag(DateTime::from_millis_with(MAX, &zone("UTC+5")).is_ok()),
                ]),
                "L416: the first and last instants also show in zones away from UTC (Luxon cannot compute their local fields and reports an invalid value)",
            )
        }
        "E256" => {
            let last = DateTime::from_millis_with(MAX, &utc()).unwrap();
            Same(list(&[
                show(last.start_of(Unit::Month)),
                show(last.end_of(Unit::Day)),
            ]))
        }
        "E257" => Deviation(
            reason(DateTime::from_millis_with(MAX, &utc()).unwrap().diff(
                &DateTime::from_millis_with(-MAX, &utc()).unwrap(),
                Unit::Year,
            )),
            "an Err with the reason `invalid input`: the step past the last instant fails (Luxon turns the same failure into a NaN duration and throws `Invalid unit value NaN`)",
        ),
        "E258" => Same(show(
            DateTime::utc_ymd(2017, 1, 1).unwrap().plus(o().years(1e9)),
        )),
        "E259" => Same(format!(
            "THROWS InvalidDateTimeError: Invalid DateTime: {}",
            DateTime::from_object_with(dobj().year(275_761), &utc())
                .unwrap_err()
                .reason()
        )),
        "E260" => Same(list(&[
            reason(DateTime::from_millis_with(0, &zone("bogus"))),
            reason(DateTime::utc_ymd(275_760, 9, 14)),
        ])),
        "E261" => Same(format!(
            "THROWS InvalidDateTimeError: Invalid DateTime: {}",
            DateTime::from_millis(9_000_000_000_000_000)
                .unwrap_err()
                .reason()
        )),
        "E262" => Deviation(
            list(&[show(DateTime::from_object_with(
                DateObject::ymd(2017, 1, 5).weekday(0),
                &utc(),
            ))]),
            s6,
        ),
        "E263" => Items(
            vec![
                (0, show(ymd(2017, 1, 31).set(dobj().month(14)))),
                (3, show(ymd(2017, 5, 25).set(dobj().ordinal(400)))),
            ],
            "a fractional month cannot be written; the fields of a DateObject are integers",
        ),
        "E265" => Same(list(&[
            show(
                DateTime::from_iso_with("2023-01-02", &utc().locale("en-US"))
                    .unwrap()
                    .start_of_with(Unit::Week, locale_weeks()),
            ),
            show(
                DateTime::from_iso_with(
                    "2014-08-05",
                    &utc()
                        .locale("en-US")
                        .week_settings(WeekSettings::new(3, 4, &[6, 7]).unwrap()),
                )
                .unwrap()
                .start_of_with(Unit::Week, locale_weeks()),
            ),
            show(
                DateTime::from_iso_with("2022-12-31T13:00:00Z", &keep().locale("de-DE"))
                    .unwrap()
                    .end_of_with(Unit::Week, locale_weeks()),
            ),
        ])),
        "E266" => {
            let a = ny("2017-05-15T23:00");
            let x =
                DateTime::from_iso_with("2023-06-11T03:00:00Z", &keep().locale("en-US")).unwrap();
            let y =
                DateTime::from_iso_with("2023-06-14T03:00:00Z", &keep().locale("de-DE")).unwrap();
            Same(list(&[
                flag(a.has_same(&a.set_zone("Asia/Tokyo").unwrap(), Unit::Day)),
                list(&[
                    flag(x.has_same_with(&y, Unit::Week, locale_weeks())),
                    flag(y.has_same_with(&x, Unit::Week, locale_weeks())),
                ]),
            ]))
        }
        "E268" => Same(list(
            &ny("1883-11-18T12:01")
                .get_possible_offsets()
                .iter()
                .map(|x| num(f64::from(x.offset_seconds()) / 60.0))
                .collect::<Vec<_>>(),
        )),
        "E269" => Same(show(ymd(2017, 1, 31).plus(o().months(1.5)))),
        "E270" => Same(flag(
            DateTime::local_with(DateObject::ymd(2017, 3, 12).hms(2, 30, 0), &nyo())
                .unwrap()
                .was_hole(),
        )),
        "E271" => Skip(invalid),
        _ => Skip("no case"),
    }
}

/// The Rust form under `LuxonReference::Release372`, for the rows on which
/// the two Luxon builds differ. `Same` is compared with the tag's text; a
/// `Deviation` is something the published release does that xtime does not
/// copy under either reference.
fn run_release(id: &str) -> Outcome {
    let kept = |why: &'static str| match run(id) {
        Same(got) | Deviation(got, _) => Deviation(got, why),
        other => other,
    };
    let d1 = "D1: `was_hole` stays under both references (the release has no such getter and prints `undefined`)";
    match id {
        "E037" | "E038" | "E237" | "E242" | "E270" => kept(d1),
        "E030" | "E157" | "E160" => {
            Skip("D19: a fractional offset is valid in the release; it cannot be written here")
        }
        "E164" => kept(
            "D18: the name is kept as typed, as in the release; `normalize_zone` stays (the release has no such function and prints `undefined`)",
        ),
        "E165" => Items(
            vec![
                (
                    1,
                    flag(
                        IanaZone::create("Asia/Calcutta")
                            .unwrap()
                            .equals(&IanaZone::create("Asia/Kolkata").unwrap()),
                    ),
                ),
                (
                    2,
                    flag(
                        IanaZone::create("america/new_york")
                            .unwrap()
                            .equals(&IanaZone::create("America/New_York").unwrap()),
                    ),
                ),
            ],
            "object identity (`===`) is JavaScript-only",
        ),
        "E205" => {
            let result = DateTime::from_rfc2822_with("Tue, 01 Nov 2016 13:23:12 UT", &utc());
            assert!(result.is_err(), "`UT` is invalid in the release");
            Deviation(
                show(result),
                "D17: `UT` is invalid, as in the release, but the reason is `unparsable`; the release's reason (`mismatched weekday`) is an accident of an undefined offset",
            )
        }
        "E208" => kept(
            "D4: the explanation names the input under both references (the release prints `[object Object]`)",
        ),
        _ => run(id),
    }
}

/// Rows that need IANA zone data, and rows that need the optional locales.
fn needs(id: &str, deps: &str) -> (bool, bool) {
    let locales = matches!(id, "E168" | "E265" | "E266");
    // Most rows read zone-less text in the default zone or name a zone;
    // the rows below are the ones that work in UTC alone.
    let no_tz = matches!(
        id,
        "E001" | "E002" | "E003" | "E004" | "E005" | "E006" | "E007" | "E008" | "E009" | "E010"
    );
    (!no_tz || deps.contains("tzdata"), locales)
}

/// The top-level elements of a list as the audit prints it.
fn split_top(text: &str) -> Vec<String> {
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or(text);
    let mut items = Vec::new();
    let mut depth = 0i32;
    let mut in_string = false;
    let mut current = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if in_string => {
                current.push(c);
                if let Some(next) = chars.next() {
                    current.push(next);
                }
                continue;
            }
            '"' => in_string = !in_string,
            '[' | '{' | '(' if !in_string => depth += 1,
            ']' | '}' | ')' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                items.push(current.trim().to_string());
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    if !current.trim().is_empty() {
        items.push(current.trim().to_string());
    }
    items
}

#[derive(Default)]
struct Counts {
    same: usize,
    items: usize,
    deviations: usize,
    skipped: usize,
    unavailable: usize,
}

fn judge(
    id: &str,
    label: &str,
    outcome: Outcome,
    expected: &str,
    counts: &mut Counts,
    problems: &mut Vec<String>,
    reasons: &mut BTreeMap<&'static str, Vec<String>>,
) {
    match outcome {
        Same(got) => {
            counts.same += 1;
            if got != expected {
                problems.push(format!("{id}{label}: got {got}, the audit has {expected}"));
            }
        }
        Items(parts, why) => {
            counts.items += 1;
            let all = split_top(expected);
            for (index, got) in parts {
                if all.get(index) != Some(&got) {
                    problems.push(format!(
                        "{id}{label}: element {index} is {got}, the audit has {:?} in {expected} ({why})",
                        all.get(index)
                    ));
                }
            }
            println!("part {id}{label}: {why}");
        }
        Deviation(got, why) => {
            counts.deviations += 1;
            if got == expected {
                problems.push(format!(
                    "{id}{label}: marked as a deviation but equal to the audit ({why})"
                ));
            }
            println!("deviation {id}{label}: {got}  [audit: {expected}]  {why}");
        }
        Skip(why) => {
            counts.skipped += 1;
            if why == "no case" {
                problems.push(format!("{id}{label}: no case for this row"));
            }
            reasons.entry(why).or_default().push(format!("{id}{label}"));
        }
    }
}

#[test]
fn audit_core_edge_cases() {
    let have_tz = common::zones_available();
    let have_locales = xtime::Locale::is_available("fr");
    let mut master = Counts::default();
    let mut release = Counts::default();
    let mut problems: Vec<String> = Vec::new();
    let mut reasons: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    let (mut rows, mut differing) = (0usize, 0usize);
    for line in CASES.lines().filter(|l| !l.is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let (id, build, deps, expected, tag) = (cols[0], cols[2], cols[3], cols[5], cols[6]);
        rows += 1;
        let (tz, locales) = needs(id, deps);
        // The old spellings of the database (`US/Eastern`, `Asia/Calcutta`).
        let backward = matches!(id, "E164" | "E165") && !common::backward_names_available();
        if (tz && !have_tz) || (locales && !have_locales) || backward {
            master.unavailable += 1;
            continue;
        }
        let outcome = {
            let _guard = common::zoned_ctx();
            run(id)
        };
        judge(
            id,
            "",
            outcome,
            expected,
            &mut master,
            &mut problems,
            &mut reasons,
        );
        if build == "differ" {
            differing += 1;
            let outcome = {
                let _guard = common::zoned_ctx();
                let _release = Settings::scoped(
                    SettingsOverride::new().luxon_reference(LuxonReference::Release372),
                );
                run_release(id)
            };
            judge(
                id,
                " (3.7.2)",
                outcome,
                tag,
                &mut release,
                &mut problems,
                &mut reasons,
            );
        }
    }
    for (why, ids) in &reasons {
        println!("skipped {}: {why}", ids.join(" "));
    }
    println!(
        "AUDIT-CORE rows={rows} same={} parts={} deviations={} skipped={} unavailable={}",
        master.same, master.items, master.deviations, master.skipped, master.unavailable
    );
    println!(
        "AUDIT-CORE under Release372: rows={differing} same={} parts={} deviations={} skipped={}",
        release.same, release.items, release.deviations, release.skipped
    );
    assert_eq!(rows, 148);
    assert!(
        problems.is_empty(),
        "{} problem(s):\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// The deviations, pinned: what xtime prints where it differs from the
/// audit on purpose, under the default reference and (second table) under
/// `LuxonReference::Release372`. Each is a row of
/// `docs/plan/deviations.md`, a numbered quirk of the proposal, or a note
/// of `docs/parity.md`; the reason is in `run` and `run_release`.
#[test]
fn audit_core_deviations_are_pinned() {
    if !common::zones_available() || !xtime::Locale::is_available("fr") {
        println!("skipped: needs zone data and the optional locales");
        return;
    }
    let _guard = common::zoned_ctx();
    let pinned: &[(&str, &str)] = &[
        ("E001", r#"0050-01-02T00:00:00.000Z"#),
        ("E003", r#"0050-01-02T00:00:00.000Z"#),
        ("E004", r#"0050-05-26T01:00:00.000Z"#),
        ("E006", r#"0100-01-01T00:15:00.000Z"#),
        (
            "E018",
            r#"INVALID(unit out of range / you specified 0 (of type number) as a weekday, which is invalid)"#,
        ),
        (
            "E019",
            r#"[0000-01-03T00:00:00.000Z, 0000-01-03T00:00:00.000Z, INVALID(unit out of range / you specified 0 (of type number) as a week, which is invalid)]"#,
        ),
        (
            "E021",
            r#"INVALID(Can't mix weekYear/weekNumber units with year/month/day or ordinals / undefined)"#,
        ),
        (
            "E031",
            r#"["2:07:00 PM GMT+1", "4:07:00 AM UTC+15", "12:07:00 AM UTC-13", "6:37:00 PM UTC+5:30"]"#,
        ),
        (
            "E042",
            r#"[-271821-04-19T19:03:58.000-04:56, -271821-04-20T00:00:00.000Z, +275760-09-12T20:00:00.000-04:00]"#,
        ),
        ("E155", r#"[1440, 5940, false, false, false]"#),
        (
            "E160",
            r#"[["UTC-0:30", "-00:30", true], ["UTC+5:30", "+05:30", true], ["UTC+3", "Etc/GMT-3", true]]"#,
        ),
        (
            "E161",
            r#"[-296.03333333333336, 19.533333333333335, 9.35, -1.25, 353.46666666666664]"#,
        ),
        (
            "E164",
            r#"[["UTC", "UTC"], ["Etc/GMT", "Etc/GMT"], ["Asia/Kolkata", "Asia/Kolkata"], ["US/Eastern", "US/Eastern"], ["CET", "CET"]]"#,
        ),
        ("E168", r#"["EDT", "Eastern Daylight Time"]"#),
        ("E174", r#"[50, 0, 99]"#),
        ("E189", r#"["1/1/1970", "1"]"#),
        ("E191", r#""Jan""#),
        (
            "E192",
            r#"["August 6, 2014 at 4:07 PM GMT+3", "August 6, 2014 at 12:07 AM UTC-13", "August 7, 2014 at 3:07 AM GMT+14", "August 7, 2014 at 4:07 AM UTC+15"]"#,
        ),
        (
            "E200",
            r#"INVALID(offset mismatch / the offset of the input does not match the zone "Europe/Paris" at that time)"#,
        ),
        ("E202", r#"["unparsable"]"#),
        ("E210", r#"{"year":2014,"month":7}"#),
        ("E213", r#"1982-01-01T00:00:00.000Z"#),
        (
            "E214",
            r#"INVALID(unparsable / the input "|九八二" can't be parsed as format yyyy)"#,
        ),
        (
            "E215",
            r#"[2020-07-15T18:04:56.789+05:30, 2020-07-15T12:34:04.500Z, 2020-07-15T12:34:04.500Z]"#,
        ),
        ("E163", r#"[true, 0]"#),
        ("E216", r#"["unsupported zone", "unsupported zone", null]"#),
        ("E251", r#"{"milliseconds":5097600000}"#),
        (
            "E255",
            r#"[+275760-09-13T09:00:00.000+09:00, +275760-09-13T00:00:00.000+09:00, true, true]"#,
        ),
        ("E257", r#""invalid input""#),
        (
            "E262",
            r#"[INVALID(unit out of range / you specified 0 (of type number) as a weekday, which is invalid)]"#,
        ),
    ];
    for (id, want) in pinned {
        match run(id) {
            Deviation(got, _) => assert_eq!(&got, want, "{id}"),
            _ => panic!("{id} is not a deviation"),
        }
    }
    let _release =
        Settings::scoped(SettingsOverride::new().luxon_reference(LuxonReference::Release372));
    let pinned: &[(&str, &str)] = &[
        ("E037", r#"["2017-03-12T01:30:00.000-05:00", true]"#),
        ("E038", r#"["2017-03-12T03:00:00.000-04:00", true]"#),
        (
            "E164",
            r#"[["utc", "UTC"], ["etc/gmt", "Etc/GMT"], ["Asia/Kolkata", "Asia/Kolkata"], ["US/Eastern", "US/Eastern"], ["CET", "CET"]]"#,
        ),
        (
            "E205",
            r#"INVALID(unparsable / the input "Tue, 01 Nov 2016 13:23:12 UT" can't be parsed as RFC 2822)"#,
        ),
        ("E208", r#""the input \"garbage\" can't be parsed as HTTP""#),
        ("E237", r#"["2020-10-04T02:45:00.000+11:00", true]"#),
        ("E242", r#"["2020-03-29T03:30:00.000+02:00", true]"#),
        ("E270", r#"true"#),
    ];
    for (id, want) in pinned {
        match run_release(id) {
            Deviation(got, _) => assert_eq!(&got, want, "{id} under Release372"),
            _ => panic!("{id} is not a deviation under Release372"),
        }
    }
}

/// The bug the audit rows found (E032): relative text in a locale whose
/// tag carries a `-u-nu-` keyword printed Latin digits. Luxon takes its
/// own English wording only for the plain tags `en` and `en-US`; a tagged
/// locale goes through `Intl.RelativeTimeFormat`, digits included.
#[test]
fn relative_text_uses_the_digits_of_a_tagged_locale() {
    let _guard = common::zoned_ctx();
    let base = ymd(2020, 1, 1);
    let dt = ymd(2020, 1, 4);
    let with = |o: RelativeOptions| dt.to_relative_with(&o.base(&base)).unwrap();
    assert_eq!(
        with(RelativeOptions::new().locale("en-US-u-nu-arab")),
        "in \u{663} days"
    );
    assert_eq!(
        with(RelativeOptions::new().locale("en-u-nu-thai")),
        "in \u{e53} days"
    );
    // Unchanged: the plain tags print JavaScript's digits, also when a
    // numbering system is given as an option (Luxon's English path does
    // not look at it).
    assert_eq!(with(RelativeOptions::new().locale("en-US")), "in 3 days");
    assert_eq!(with(RelativeOptions::new()), "in 3 days");
    assert_eq!(
        with(RelativeOptions::new().numbering_system(NumberingSystem::Arab)),
        "in 3 days"
    );
}
