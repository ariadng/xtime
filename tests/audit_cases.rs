// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The extra edge cases of the research audit, as a data-driven test.
//!
//! `tests/audit_vectors/cases.tsv` is extracted from section 4 of
//! `docs/research/luxon-research-audit.md` by
//! `tests/audit_vectors/extract.py`: every row is a JavaScript expression
//! and the text the audit's harness printed for it on Luxon master f427515
//! (and, where the two builds differ, on the published 3.7.2 tag). This
//! file holds the Rust form of each expression for the Duration, Interval,
//! Info and formatting rows; the rows of the other areas are in
//! `tests/audit_vectors/core.tsv` and run in `tests/audit_cases_core.rs`.
//!
//! Every row runs under the default reference and is compared with the
//! master text. A row on which the two builds differ runs a second time
//! under `LuxonReference::Release372` and is compared with the tag text.
//!
//! Every run has one of four outcomes:
//!
//! - `Same`: the Rust form prints exactly the audit's text.
//! - `Partial`: the part of the expression that exists in Rust prints the
//!   beginning of the audit's text; the rest is JavaScript-only.
//! - `Deviation`: xtime prints something else on purpose; the value and
//!   the reason are pinned here.
//! - `Skip`: the expression needs JavaScript semantics (coercion, duck
//!   typing, `null`) or an invalid object, which have no Rust form, or a
//!   feature xtime does not offer. The reason is printed and counted.

#[macro_use]
mod common;

use xtime::__internal::js_number_to_string as num;
use xtime::{
    ConversionAccuracy, ConversionMatrix, DateTime, DateTimeOptions, Duration,
    DurationFormatOptions, DurationObject, DurationOptions, ErrorKind, FormatOptions,
    FormatOverrides, HumanOptions, Info, Interval, IsoFormat, IsoOptions, ListStyle, LocaleOptions,
    LuxonReference, MonthWidth, NumWidth, Settings, SettingsOverride, SignMode, StartOfOptions,
    TextWidth, Unit, UnitDisplay, UnitSet,
};

const CASES: &str = include_str!("audit_vectors/cases.tsv");

enum Outcome {
    Same(String),
    Partial(String, &'static str),
    Deviation(String, &'static str),
    Skip(&'static str),
}
use Outcome::{Deviation, Partial, Same, Skip};

// ------------------------------------------------------------ notation

fn q(text: impl AsRef<str>) -> String {
    format!("\"{}\"", text.as_ref())
}

fn list<T: AsRef<str>>(items: &[T]) -> String {
    let items: Vec<&str> = items.iter().map(AsRef::as_ref).collect();
    format!("[{}]", items.join(", "))
}

/// `JSON.stringify(duration.toObject())`.
fn obj(d: &Duration) -> String {
    let text = format!("{d:?}");
    text.trim_start_matches("Duration { values: ")
        .trim_end_matches(" }")
        .to_string()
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

fn u(text: &str) -> DateTime {
    DateTime::from_iso_with(text, &utc()).unwrap()
}

fn ny(text: &str) -> DateTime {
    DateTime::from_iso_with(text, &DateTimeOptions::new().zone("America/New_York")).unwrap()
}

/// `Iv(a, b)` of the audit: an interval between two UTC dates.
fn iv(a: &str, b: &str) -> Interval {
    Interval::from_date_times(&u(a), &u(b)).unwrap()
}

fn o() -> DurationObject {
    DurationObject::new()
}

fn d(object: DurationObject) -> Duration {
    Duration::from_object(object).unwrap()
}

fn longterm(object: DurationObject) -> Duration {
    let opts = DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm);
    Duration::from_object_with(object, &opts).unwrap()
}

fn iso(i: &Interval) -> String {
    i.to_iso()
}

fn isos(intervals: &[Interval]) -> String {
    list(&intervals.iter().map(iso).collect::<Vec<_>>())
}

/// An interval or its reason, the way the audit prints `invalidReason`.
fn reason<T>(result: xtime::Result<T>) -> String {
    match result {
        Ok(_) => "null".to_string(),
        Err(e) => q(e.reason()),
    }
}

/// An interval as the audit prints it: `toISO()` or
/// `INVALID(reason / explanation)`.
fn parsed(text: &str, opts: &DateTimeOptions) -> String {
    Interval::from_iso_with(text, opts)
        .map(|i| i.to_iso())
        .unwrap_or_else(|e| {
            format!(
                "INVALID({} / {})",
                e.reason(),
                e.explanation().unwrap_or_else(|| "undefined".to_string())
            )
        })
}

fn local_opts() -> DateTimeOptions {
    DateTimeOptions::new()
}

fn sign(mode: SignMode) -> DurationFormatOptions {
    DurationFormatOptions::new().sign_mode(mode)
}

fn week_info(tag: &str) -> String {
    let l = LocaleOptions::new().locale(tag);
    let weekend: Vec<String> = Info::get_weekend_weekdays(&l)
        .iter()
        .map(u8::to_string)
        .collect();
    list(&[
        Info::get_start_of_week(&l).to_string(),
        Info::get_minimum_days_in_first_week(&l).to_string(),
        list(&weekend),
    ])
}

// --------------------------------------------------------------- cases

#[allow(clippy::too_many_lines)]
fn run(id: &str) -> Outcome {
    let ymd = Unit::Year | Unit::Month | Unit::Day;
    match id {
        // ---------------------------------------------------- Duration
        "E048" => Deviation(
            num(d(o().years(1))
                .reconfigure(
                    &DurationOptions::new().conversion_accuracy(ConversionAccuracy::Longterm),
                )
                .as_unit(Unit::Day)),
            "quirk 6: changing the accuracy also switches the conversion table",
        ),
        "E049" => Deviation(
            num(longterm(o().years(1))
                .reconfigure(
                    &DurationOptions::new().conversion_accuracy(ConversionAccuracy::Casual),
                )
                .as_unit(Unit::Day)),
            "quirk 6: changing the accuracy also switches the conversion table",
        ),
        "E050" => Same(num(longterm(o().years(1)).to_millis())),
        "E051" => Same(num(longterm(o().years(1)).as_unit(Unit::Millisecond))),
        "E052" => Same(num(longterm(o().months(1)).as_unit(Unit::Week))),
        "E053" => Same(obj(&d(o().minutes(1).seconds(-0.5)).normalize())),
        "E054" => Same(obj(
            &d(o().hours(1).seconds(-1)).shift_to(Unit::Hour | Unit::Minute)
        )),
        "E055" => Same(obj(&d(o().hours(-1).minutes(30)).normalize())),
        "E056" => Same(obj(&d(o().months(1).days(-32)).normalize())),
        "E057" => Same(obj(&d(o().weeks(5)).shift_to(Unit::Month | Unit::Day))),
        "E058" => Same(q(d(o().hours(1.17)).to_format("h:mm:ss"))),
        "E059" => Same(q(d(o().days(400)).to_format("y M d"))),
        "E060" => Same(obj(&Duration::from_millis(365 * 86_400_000).shift_to(ymd))),
        "E061" => Same(obj(&d(o().months(12).days(730)).shift_to(ymd))),
        "E062" => Same(obj(
            &d(o().days(396)).shift_to(Unit::Year | Unit::Month | Unit::Hour)
        )),
        "E063" => Same(obj(&d(o().days(1.1)).shift_to(Unit::Day | Unit::Hour))),
        "E064" => Same(obj(&d(o().days(400)).rescale())),
        "E065" => Same(obj(&d(o().years(0).days(367)).shift_to(UnitSet::EMPTY))),
        "E066" => Same(obj(&d(o().minutes(61).hours(0)).normalize())),
        "E067" => Same(obj(
            &d(o().months(14)).shift_to(Unit::Year | Unit::Quarter | Unit::Month)
        )),
        "E068" => Same(obj(&Duration::from_iso("-PT-1.5S").unwrap())),
        "E069" => Same(obj(&Duration::from_iso("-P-1W1DT13H-23M34S").unwrap())),
        "E070" => Same(obj(&Duration::from_iso("PT1.-5S").unwrap())),
        "E071" => Same(list(&[
            flag(Duration::from_iso("PT1,5H").is_ok()),
            obj(&Duration::from_iso("PT1,5S").unwrap()),
        ])),
        "E072" => Same(list(&[
            obj(&Duration::from_iso("P1WT").unwrap()),
            obj(&Duration::from_iso("P").unwrap()),
            obj(&Duration::from_iso("PT").unwrap()),
        ])),
        "E073" => Same(list(
            &["PT100000000000000000000S", "P1M1Y", "P+1Y", " P1Y"]
                .map(|text| flag(Duration::from_iso(text).is_ok())),
        )),
        "E074" => Same(obj(&Duration::from_iso(
            &d(o().seconds(1).milliseconds(-500)).to_iso(),
        )
        .unwrap())),
        "E075" => Same(list(&[
            q(d(o().milliseconds(2.5)).to_iso()),
            q(d(o().milliseconds(-2.5)).to_iso()),
            q(d(o().seconds(-0.0005)).to_iso()),
            q(d(o().seconds(59.9996)).to_iso()),
        ])),
        "E076" => Same(list(&[
            q(d(o().hours(1).milliseconds(-1000)).to_iso()),
            q(d(o().months(3).quarters(-1)).to_iso()),
            q(d(o().quarters(1.5)).to_iso()),
        ])),
        "E077" => Deviation(
            list(&[
                q(d(o().years(1e-7)).to_iso()),
                q(d(o().years(1e30)).to_iso()),
                q(d(o().years(1e-21)).to_iso()),
            ]),
            "quirk 8: master prints 1e30 years as `P1e+3Y` (a bug); xtime prints the plain decimal",
        ),
        "E078" => Same(q(d(o().milliseconds(1)).shift_to(Unit::Hour).to_iso())),
        "E079" => Same(list(&[
            q(d(o().milliseconds(-1500)).to_format("s.SSS")),
            q(d(o().milliseconds(-1500))
                .to_format_with("s.SSS", sign(SignMode::NegativeLargestOnly))),
        ])),
        "E080" => Same(list(&[
            q(d(o().minutes(-90)).to_format("hh:mm")),
            q(d(o().minutes(-90)).to_format_with("hh:mm", sign(SignMode::NegativeLargestOnly))),
        ])),
        "E081" => Same(list(&[
            q(d(o().seconds(-0.5)).to_format("s")),
            q(d(o().seconds(-0.5)).to_format_with("s", DurationFormatOptions::new().floor(false))),
        ])),
        "E082" => Same(list(&[
            q(d(o().seconds(-30)).to_format_with("m:ss", sign(SignMode::NegativeLargestOnly))),
            q(d(o().seconds(-30)).to_format("m:ss")),
        ])),
        "E083" => Same(q(d(o().milliseconds(1.2345))
            .to_format_with("S", DurationFormatOptions::new().floor(false)))),
        "E084" => {
            // `round: false` is `floor: false`.
            let text =
                q(d(o().hours(1.5))
                    .to_format_with("hh", DurationFormatOptions::new().floor(false)));
            Same(list(&[text.clone(), text]))
        }
        "E085" => Same(q(d(o().seconds(5)).to_format("hello"))),
        "E086" => Same(list(&[
            q(d(o().hours(-0.0)).to_human()),
            q(d(o().hours(-0.0)).to_iso()),
        ])),
        "E087" => Same(q(d(o().quarters(1).months(-3)).to_human())),
        "E088" => Same(q(d(o().quarters(1)).to_human())),
        "E089" => {
            let long = HumanOptions::new().list_style(ListStyle::Long);
            let short = HumanOptions::new().list_style(ListStyle::Short);
            Same(list(&[
                q(d(o().hours(1).minutes(2).seconds(3)).to_human_with(&long)),
                q(d(o().hours(1).minutes(2)).to_human_with(&long)),
                q(d(o().hours(1).minutes(2).seconds(3)).to_human_with(&short)),
            ]))
        }
        "E090" => Same(list(&[
            q(d(o().hours(1_234_567)).to_human()),
            q(d(o().seconds(1234.5678)).to_human()),
            q(d(o().hours(1).minutes(2).seconds(3))
                .to_human_with(&HumanOptions::new().unit_display(UnitDisplay::Narrow))),
        ])),
        "E091" => Skip(
            "toHuman forwards `type: \"disjunction\"` to Intl.ListFormat; HumanOptions has the list style only",
        ),
        "E092" => {
            let m = ConversionMatrix::custom(
                ConversionAccuracy::Casual,
                &[
                    (Unit::Month, Unit::Week, 4.0),
                    (Unit::Month, Unit::Day, 22.0),
                    (Unit::Week, Unit::Day, 5.0),
                    (Unit::Day, Unit::Hour, 7.0),
                ],
            )
            .unwrap();
            let dur = Duration::from_object_with(o().weeks(1.5), &DurationOptions::new().matrix(m))
                .unwrap();
            Same(obj(&dur.shift_to(Unit::Day | Unit::Hour | Unit::Minute)))
        }
        "E093" => {
            let m = ConversionMatrix::custom(
                ConversionAccuracy::Casual,
                &[(Unit::Day, Unit::Hour, 10.0)],
            )
            .unwrap();
            let dur =
                Duration::from_object_with(o().days(1), &DurationOptions::new().matrix(m)).unwrap();
            Same(num(dur.as_unit(Unit::Hour)))
        }
        "E094" => {
            let with = |tag: &str| {
                Duration::from_object_with(o().hours(1), &DurationOptions::new().locale(tag))
                    .unwrap()
            };
            Same(flag(with("en").equals(&with("en-US"))))
        }
        "E095" => {
            Skip("JavaScript number coercion (`\"0x10\"`, `[5]`); DurationObject takes numbers")
        }
        "E096" => {
            Skip("an unknown accuracy string falls back to casual; ConversionAccuracy is an enum")
        }
        "E097" => Skip("an invalid Duration object; fallible constructors return Err"),
        "E098" => Skip("`mapUnits` coerces `null` to 0; the closure returns f64"),
        "E099" => Skip("`normalizeUnit(5)` is a TypeError; units are an enum"),
        "E100" => Skip("an invalid Duration object as an argument; there is none"),
        "E101" => Same(list(
            &["24:00:00", "11:22:33.05", "25:00"]
                .map(|text| obj(&Duration::from_iso_time(text).unwrap())),
        )),
        "E102" => Deviation(
            list(&[
                obj(&d(o().seconds(1)).plus(o().hours(1)).unwrap()),
                obj(&d(o().minutes(1)).set(o().hours(2)).unwrap()),
            ]),
            "`set` keeps JavaScript's key order (minutes, hours); a Duration has the canonical order only",
        ),
        "E103" => {
            let m = ConversionMatrix::custom(
                ConversionAccuracy::Casual,
                &[(Unit::Quarter, Unit::Month, 4.0)],
            )
            .unwrap();
            let dur =
                Duration::from_object_with(o().quarters(2), &DurationOptions::new().matrix(m))
                    .unwrap();
            Same(q(dur.to_human()))
        }

        // ---------------------------------------------------- Interval
        "E104" => Same(list(&[
            flag(iv("2017-01-01", "2017-01-10").overlaps(&iv("2017-01-05", "2017-01-05"))),
            flag(iv("2017-01-05", "2017-01-05").overlaps(&iv("2017-01-01", "2017-01-10"))),
        ])),
        "E105" => Same(list(&[
            flag(iv("2017-01-01", "2017-01-10").overlaps(&iv("2017-01-01", "2017-01-01"))),
            flag(iv("2017-01-01", "2017-01-10").overlaps(&iv("2017-01-10", "2017-01-10"))),
            flag(iv("2017-01-05", "2017-01-05").overlaps(&iv("2017-01-05", "2017-01-05"))),
        ])),
        "E106" => Same(list(&[
            flag(iv("2017-01-01", "2017-01-10").engulfs(&iv("2017-01-10", "2017-01-10"))),
            flag(iv("2017-01-05", "2017-01-05").engulfs(&iv("2017-01-05", "2017-01-05"))),
        ])),
        "E107" => {
            let e = iv("2017-01-05", "2017-01-05");
            let at = u("2017-01-05");
            Same(list(&[
                flag(e.contains(&at)),
                flag(e.is_before(&at)),
                flag(e.is_after(&at)),
                flag(e.abuts_start(&e)),
                q(e.last_date_time().unwrap().to_iso()),
            ]))
        }
        "E108" => {
            let e = Interval::from_date_times(&ny("2017-01-02T12:00"), &u("2017-01-01T16:00"))
                .unwrap_err();
            Same(q(e.explanation().unwrap_or_default()))
        }
        "E109" | "E110" => Skip("numbers as endpoints; the endpoints are typed"),
        "E111" => Skip("JavaScript Date endpoints in the system zone"),
        "E112" => Same(parsed(
            "2007-11-13T09:00+05:00/11-15T12:00",
            &utc().set_zone(true),
        )),
        "E113" => Same(parsed("1988-04-15T09/15:30-07:00", &local_opts())),
        "E114" => Same(parsed(
            "1988-04-15T09:00:00+01:00/15T15:00",
            &DateTimeOptions::new().zone("UTC-06:00"),
        )),
        "E115" => Same(parsed("2025-W20-1T09/W21-3T15:30", &local_opts())),
        "E116" => Same(parsed("2025-132T09/135T15:30", &local_opts())),
        "E117" => Same(list(&[
            parsed("2017-01-01T10:00/12", &utc()),
            parsed("2017-01-01T10:00/T12", &utc()),
        ])),
        "E118" => Deviation(
            list(&[
                reason(Interval::from_iso_with("2017-W01-1/0", &utc())),
                reason(Interval::from_iso_with("2017-W01-1/8", &utc())),
            ]),
            "S-6: weekday 0 is an error; Luxon ignores a zero and returns an empty interval",
        ),
        "E119" => Same(list(&[
            reason(Interval::from_iso_with("2017-01-31T00:00/02", &utc())),
            reason(Interval::from_iso_with("2017-02-01/31", &utc())),
        ])),
        "E120" => Same(list(&[
            reason(Interval::from_iso_with("-P1D/2017-01-02", &utc())),
            parsed("2017-01-01/P0D", &utc()),
            parsed("2017-01-01/P1.5D", &utc()),
        ])),
        "E121" => Deviation(
            reason(Interval::from_iso_with(
                "2017-01-01/2017-01-02/2017-01-03",
                &utc(),
            )),
            "S-4: a second `/` is an error; Luxon ignores what follows it",
        ),
        "E122" => Deviation(
            list(&[
                parsed("2007-03-01T13:00/2007-03-01T14:00[UTC]", &utc()),
                reason(Interval::from_iso_with(
                    "2007-03-01T13:00/2007-03-01T14:00[America/Chicago]",
                    &utc(),
                )),
            ]),
            "quirk 11: a `/` inside a bracketed zone name does not split the text, so the second form parses",
        ),
        "E123" => Same(parsed("2017-03-11T17:00Z/P1D", &local_opts())),
        "E124" => Same(parsed(
            "2007-03-01T13:00:00Z/2008-05-11T15:30:00Z",
            &local_opts(),
        )),
        "E125" => Same(parsed("P1D/15", &local_opts())),
        "E126" => {
            let i = Interval::from_date_times(&ny("2017-11-05T00:00"), &ny("2017-11-06T00:00"))
                .unwrap();
            Same(list(&[
                i.count(Unit::Hour).unwrap().to_string(),
                num(i.length(Unit::Hour).unwrap()),
                num(i.length(Unit::Day).unwrap()),
            ]))
        }
        "E127" => {
            let days = |a: &str, b: &str| {
                Interval::from_date_times(&ny(a), &ny(b))
                    .unwrap()
                    .count(Unit::Day)
                    .unwrap()
                    .to_string()
            };
            Same(list(&[
                days("2017-01-01T05:00", "2017-01-01T05:00"),
                days("2017-01-01T00:00", "2017-01-01T00:00"),
                days("2017-01-01T05:00", "2017-01-03T00:00:00.001"),
            ]))
        }
        "E128" => {
            let us = u("2014-08-03")
                .reconfigure(&LocaleOptions::new().locale("en-US"))
                .unwrap();
            let a = Interval::from_date_times(&us, &u("2014-08-17")).unwrap();
            let b = iv("2014-08-03", "2014-08-17");
            Same(list(&[
                a.count_with(
                    Unit::Week,
                    StartOfOptions {
                        use_locale_weeks: true,
                    },
                )
                .unwrap()
                .to_string(),
                b.count(Unit::Week).unwrap().to_string(),
            ]))
        }
        "E129" => Same(flag(
            Interval::from_date_times(&ny("2020-01-01T00:00"), &u("2020-01-02T03:00"))
                .unwrap()
                .has_same(Unit::Day),
        )),
        "E130" => {
            let at = |zone: &str| {
                DateTime::from_iso_with(
                    "2023-01-01T10:15:00.000+00:00",
                    &DateTimeOptions::new().zone(zone),
                )
                .unwrap()
            };
            Same(flag(
                Interval::from_date_times(&at("UTC+2"), &at("UTC+1"))
                    .unwrap()
                    .has_same(Unit::Hour),
            ))
        }
        "E131" => Same(list(&[
            isos(&iv("2017-01-01", "2017-01-10").split_at(&[u("2017-01-01")])),
            isos(&iv("2017-01-01", "2017-01-10").split_at(&[u("2017-01-05"), u("2017-01-05")])),
            isos(&iv("2017-01-01", "2017-01-01").split_at(&[u("2017-01-01")])),
        ])),
        "E132" => Skip("a JavaScript Date as the split point, shown in the system zone"),
        "E133" => {
            let i = Interval::from_date_times(&ny("2017-11-05T00:00"), &ny("2017-11-05T04:00"))
                .unwrap();
            let pieces: Vec<Interval> = i.split_by(o().hours(1)).unwrap().collect();
            Same(isos(&pieces))
        }
        "E134" => {
            let pieces: Vec<Interval> = iv("2017-01-31", "2017-04-30")
                .split_by(o().months(1).days(1))
                .unwrap()
                .collect();
            Same(isos(&pieces))
        }
        "E135" => Skip("a string as the duration argument throws; the argument is typed"),
        "E136" => {
            let z = DateTime::from_millis_with(0, &utc()).unwrap();
            let i = Interval::after(&z, 10i64).unwrap();
            let pieces: Vec<String> = i
                .divide_equally(3)
                .unwrap()
                .map(|p| {
                    list(&[
                        p.start().to_millis().to_string(),
                        p.end().to_millis().to_string(),
                    ])
                })
                .collect();
            Deviation(
                list(&pieces),
                "instants are whole milliseconds: piece boundaries are cut where Luxon keeps the fraction",
            )
        }
        "E137" => {
            let z = DateTime::from_millis_with(0, &utc()).unwrap();
            let e = Interval::after(&z, 10i64)
                .unwrap()
                .divide_equally(0)
                .map(|it| it.count())
                .unwrap_err();
            assert_eq!(e.kind(), ErrorKind::InvalidArgument);
            Same(format!("THROWS InvalidArgumentError: {}", e.reason()))
        }
        "E138" => {
            let same = iv("2017-01-01", "2017-01-05");
            Same(list(&[
                isos(&Interval::xor(&[same.clone(), same.clone(), same])),
                isos(&Interval::xor(&[
                    iv("2017-01-05", "2017-01-09"),
                    iv("2017-01-01", "2017-01-05"),
                ])),
                isos(&Interval::xor(&[
                    iv("2017-01-01", "2017-01-10"),
                    iv("2017-01-05", "2017-01-05"),
                ])),
            ]))
        }
        "E139" => Same(isos(&Interval::xor(&[
            iv("2017-01-01", "2017-01-10"),
            iv("2017-01-03", "2017-01-08"),
            iv("2017-01-05", "2017-01-12"),
        ]))),
        "E140" => Same(list(&[
            isos(&Interval::merge(&[iv("2017-01-05", "2017-01-05")])),
            isos(&Interval::merge(&[
                iv("2017-01-10", "2017-01-10"),
                iv("2017-01-01", "2017-01-10"),
            ])),
        ])),
        "E141" => Same(isos(&iv("2017-01-01", "2017-01-10").difference(&[
            iv("2017-01-02", "2017-01-06"),
            iv("2017-01-04", "2017-01-08"),
        ]))),
        "E142" => Same(list(&[
            iv("2017-01-01", "2017-01-10")
                .intersection(&iv("2017-01-05", "2017-01-05"))
                .map_or("null".to_string(), |i| iso(&i)),
            iso(&iv("2017-01-05", "2017-01-05").union(&iv("2017-01-07", "2017-01-07"))),
        ])),
        "E143" | "E144" | "E145" | "E146" => {
            Skip("an invalid Interval object; fallible constructors return Err")
        }
        "E147" => {
            let i =
                Interval::from_date_times(&ny("2017-03-11T09:05"), &u("2017-03-12T13:30:15.120"))
                    .unwrap();
            Same(list(&[
                q(i.to_iso_with(&IsoOptions::new().format(IsoFormat::Basic))
                    .unwrap()),
                q(i.to_iso_with(&IsoOptions::new().extended_zone(true))
                    .unwrap()),
                q(i.to_iso_time_with(&IsoOptions::new().include_prefix(true))
                    .unwrap()),
                q(i.to_format_with("HH:mm", "")),
            ]))
        }
        // `toISODate` forwards no options: the precision is not looked at.
        "E148" => Same(q(iv("2017-01-01", "2017-02-11").to_iso_date())),
        "E149" => Same(list(&[
            q(esc(&Interval::from_date_times(
                &u("2022-11-07T09:00"),
                &u("2022-11-07T09:00"),
            )
            .unwrap()
            .to_locale_string(FormatOptions::TIME_SIMPLE))),
            q(esc(&Interval::from_date_times(
                &u("2017-01-01T09:00"),
                &u("2017-01-03T12:00"),
            )
            .unwrap()
            .to_locale_string(
                FormatOptions::new().weekday(TextWidth::Short),
            ))),
        ])),
        "E150" => Same(q(esc(&Interval::from_date_times(
            &u("2017-01-01T09:00"),
            &ny("2017-01-01T12:00"),
        )
        .unwrap()
        .to_locale_string(FormatOptions::DATETIME_FULL)))),
        "E151" => Same(reason(Interval::after(&u("2017-01-01"), o().days(-1)))),
        "E152" => {
            let start = ny("2017-02-13").set_locale("fr");
            let i = Interval::from_date_times(&start, &ny("2017-02-14")).unwrap();
            Same(q(i.to_duration(Unit::Day).unwrap().locale()))
        }

        // -------------------------------------------------------- Info
        "E180" => Same(list(
            &[
                "en-US",
                "de-DE",
                "he",
                "ar-EG",
                "fa",
                "en-GB",
                "hi-IN",
                "en-US-u-fw-mon",
            ]
            .map(week_info),
        )),
        "E181" => Deviation(
            Info::get_start_of_week(&LocaleOptions::new().locale("not a locale")).to_string(),
            "a malformed locale tag is `en-US` (deviation 26); Luxon throws a RangeError",
        ),
        "E182" => {
            let month = |length, tag: &str, at: usize, format: bool| {
                let l = LocaleOptions::new().locale(tag);
                let names = if format {
                    Info::months_format(length, &l)
                } else {
                    Info::months(length, &l)
                };
                q(&names[at])
            };
            Deviation(
                list(&[
                    month(MonthWidth::Numeric, "ja", 0, false),
                    month(MonthWidth::Long, "ja", 0, true),
                    month(MonthWidth::Short, "fr", 6, false),
                    month(MonthWidth::Short, "fr-CA", 6, false),
                    month(MonthWidth::Numeric, "ar-EG", 0, false),
                ]),
                "data-limited: `fr-CA` is served by `fr` (`juil.`), and `ar-EG` by `en-US` with Latin digits",
            )
        }
        "E183" | "E184" => Skip(
            "a width that is not one of the enum's variants (`weekdays(\"numeric\")`, `months(\"blorp\")`)",
        ),
        "E185" => Deviation(
            list(&["ja", "es", "sv", "en-GB", "ar"].map(|tag| {
                let m = Info::meridiems(&LocaleOptions::new().locale(tag));
                list(&m.iter().map(|x| q(esc(x))).collect::<Vec<_>>())
            })),
            "data-limited: `sv` and `ar` are not built in and print the `en-US` markers",
        ),
        "E186" => {
            // `Info.months` without an output calendar is Gregorian whatever
            // the default is. Luxon's `outputCalendar: null` ("use the
            // default") has no spelling here: the calendar is named.
            let _cal =
                Settings::scoped(SettingsOverride::new().output_calendar(xtime::Calendar::Islamic));
            let en = LocaleOptions::new().locale("en");
            let default = en
                .clone()
                .output_calendar(Settings::default_output_calendar().unwrap());
            Same(list(&[
                q(&Info::months(xtime::MonthWidth::Long, &en)[0]),
                q(&Info::months(xtime::MonthWidth::Long, &default)[0]),
            ]))
        }

        // -------------------------------------------------- formatting
        "E225" => Same(q(DateTime::utc(-44, 3, 15, 0, 0, 0, 0)
            .unwrap()
            .to_format("y yy yyyy yyyyyy G GG GGGGG kk kkkk"))),
        "E226" => Same(q(DateTime::utc(-1, 3, 15, 0, 0, 0, 0)
            .unwrap()
            .to_format("y yy yyyy yyyyyy G"))),
        "E227" => Same(q(DateTime::utc_ymd(2014, 8, 6)
            .unwrap()
            .to_format("''''|'' ''|'a'''b|'it''s'|'"))),
        "E228" => {
            let dt = ny("2014-08-06T13:07");
            let with = |tag: &str| {
                q(dt.to_format_with("a", &FormatOverrides::new().locale(tag))
                    .unwrap())
            };
            Same(list(&[with("en-GB"), with("EN-us")]))
        }
        "E229" => {
            Skip("the chinese calendar is not offered (L420); Luxon prints `null` for its year")
        }
        "E230" => Same(q(DateTime::from_iso_with(
            "1800-01-01",
            &DateTimeOptions::new().zone("America/New_York"),
        )
        .unwrap()
        .to_format("Z ZZ ZZZ ZZZZ"))),
        "E231" => {
            let sql = |zone: &str| {
                q(
                    DateTime::from_iso_with("2014-01-06T13:07", &DateTimeOptions::new().zone(zone))
                        .unwrap()
                        .to_sql(),
                )
            };
            Same(list(&[sql("Europe/London"), sql("Etc/UTC"), sql("utc")]))
        }
        // A caller cannot pass `allowZ` to `toFormat`; neither can a caller here.
        "E232" => Same(q(DateTime::utc_ymd(2014, 8, 6).unwrap().to_format("Z"))),
        "E233" => {
            let dt = ny("2014-08-06T13:07");
            Same(list(&[
                q(dt.set_locale("fr").to_format("D DD t")),
                q(dt.to_format_with("D", &FormatOverrides::new().locale("fr"))
                    .unwrap()),
            ]))
        }
        "E234" => {
            let items = [
                q(DateTime::expand_format(
                    "D 'D' DDDDD",
                    &LocaleOptions::new().locale("de"),
                )),
                q(DateTime::expand_format(
                    "fff",
                    &LocaleOptions::new().locale("en-US"),
                )),
                q(DateTime::parse_format_for_opts(
                    FormatOptions::new().hour(NumWidth::TwoDigit).hour12(false),
                    &LocaleOptions::new(),
                )
                .unwrap()),
                q(DateTime::parse_format_for_opts(
                    FormatOptions::new().era(TextWidth::Short),
                    &LocaleOptions::new(),
                )
                .unwrap()),
            ];
            let mut text = list(&items);
            text.pop(); // the closing bracket: one more element follows in the audit
            Partial(text, "`parseFormatForOpts(null)` has no Rust form")
        }
        "E235" => {
            let _fr = Settings::scoped(SettingsOverride::new().locale("fr"));
            Same(q(DateTime::utc_ymd(2014, 8, 6).unwrap().to_format("MMMM")))
        }
        _ => Skip("no case"),
    }
}

/// Rows that need a zone database or the optional locales.
fn needs(id: &str) -> (bool, bool) {
    let tz = matches!(
        id,
        "E108"
            | "E113"
            | "E122"
            | "E115"
            | "E116"
            | "E123"
            | "E124"
            | "E125"
            | "E126"
            | "E127"
            | "E129"
            | "E133"
            | "E147"
            | "E150"
            | "E152"
            | "E228"
            | "E230"
            | "E231"
            | "E233"
    );
    let locales = matches!(
        id,
        "E152" | "E180" | "E182" | "E185" | "E233" | "E234" | "E235"
    );
    (tz, locales)
}

/// The Rust form under `LuxonReference::Release372`, for the rows on which
/// the two Luxon builds differ. `Same` is compared with the tag's text; a
/// `Deviation` is something the published release does that xtime does not
/// copy under either reference.
fn run_release(id: &str) -> Outcome {
    let kept = |why: &'static str| match run(id) {
        Same(got) | Deviation(got, _) | Partial(got, _) => Deviation(got, why),
        other => other,
    };
    let d12 = "D12: no exponent notation in ISO durations under either reference (the release prints `String(v)`, which no ISO parser reads)";
    let d14 = "D14: quarters in `to_human` are folded into months under both references (the release throws a RangeError)";
    match id {
        "E066" => kept(
            "the values are the release's (1 hour, 1 minute); it lists them in the caller's key order, and a Duration has the canonical order only",
        ),
        "E077" | "E078" => kept(d12),
        "E087" | "E088" | "E103" => kept(d14),
        // The release cannot read `2017-W01-1/0` at all, so the weekday 0
        // of S-6 does not come into it.
        "E118" => Same(list(&[
            parsed("2017-W01-1/0", &utc()),
            reason(Interval::from_iso_with("2017-W01-1/8", &utc())),
        ])),
        _ => run(id),
    }
}

#[test]
fn audit_edge_cases() {
    let have_tz = common::zones_available();
    let have_locales = xtime::Locale::is_available("fr");
    let (mut same, mut partial, mut deviations, mut skipped, mut unavailable) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut problems: Vec<String> = Vec::new();
    let mut reasons: std::collections::BTreeMap<&'static str, Vec<String>> = Default::default();
    let mut rows = 0usize;
    // (same, deviations) of the second pass, under Release372.
    let mut release = (0usize, 0usize);
    let mut passes: Vec<(&str, &str, Outcome)> = Vec::new();
    for line in CASES.lines().filter(|l| !l.is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let (id, expected) = (cols[0], cols[5]);
        rows += 1;
        let (tz, locales) = needs(id);
        if (tz && !have_tz) || (locales && !have_locales) {
            unavailable += 1;
            continue;
        }
        let outcome = {
            let _guard = common::zoned_ctx();
            run(id)
        };
        passes.push((id, expected, outcome));
        if cols[2] == "differ" {
            let outcome = {
                let _guard = common::zoned_ctx();
                let _release = Settings::scoped(
                    SettingsOverride::new().luxon_reference(LuxonReference::Release372),
                );
                run_release(id)
            };
            match outcome {
                Same(got) => {
                    release.0 += 1;
                    if got != cols[6] {
                        problems.push(format!(
                            "{id} under Release372: got {got}, the published release has {}",
                            cols[6]
                        ));
                    }
                }
                Deviation(got, why) => {
                    release.1 += 1;
                    if got == cols[6] {
                        problems.push(format!(
                            "{id} under Release372: marked as a deviation but equal to the published release ({why})"
                        ));
                    }
                    println!("deviation {id} (3.7.2): {got}  [audit: {}]  {why}", cols[6]);
                }
                Partial(..) | Skip(_) => problems.push(format!(
                    "{id} under Release372: a row on which the builds differ needs a full answer"
                )),
            }
        }
    }
    for (id, expected, outcome) in passes {
        match outcome {
            Same(got) => {
                same += 1;
                if got != expected {
                    problems.push(format!("{id}: got {got}, the audit has {expected}"));
                }
            }
            Partial(got, why) => {
                partial += 1;
                if !expected.starts_with(&got) {
                    problems.push(format!(
                        "{id}: got {got}…, the audit has {expected} ({why})"
                    ));
                }
            }
            Deviation(got, why) => {
                deviations += 1;
                if got == expected {
                    problems.push(format!(
                        "{id}: marked as a deviation but equal to the audit ({why})"
                    ));
                }
                println!("deviation {id}: {got}  [audit: {expected}]  {why}");
            }
            Skip(why) => {
                skipped += 1;
                if why == "no case" {
                    problems.push(format!("{id}: no case for this row"));
                }
                reasons.entry(why).or_default().push(id.to_string());
            }
        }
    }
    for (why, ids) in &reasons {
        println!("skipped {}: {why}", ids.join(" "));
    }
    println!(
        "AUDIT rows={rows} same={same} partial={partial} deviations={deviations} skipped={skipped} unavailable={unavailable}"
    );
    println!(
        "AUDIT under Release372: rows={} same={} deviations={}",
        release.0 + release.1,
        release.0,
        release.1
    );
    assert_eq!(rows, 123);
    assert!(
        problems.is_empty(),
        "{} problem(s):\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// The deviations, pinned: what xtime prints where it differs from the
/// audit on purpose.
#[test]
fn audit_deviations_are_pinned() {
    if !common::zones_available() || !xtime::Locale::is_available("fr") {
        println!("skipped: needs zone data and the optional locales");
        return;
    }
    let _guard = common::zoned_ctx();
    let pinned: &[(&str, &str)] = &[
        ("E048", "365.2425"),
        ("E049", "365"),
        (
            "E102",
            r#"[{"hours":1,"seconds":1}, {"hours":2,"minutes":1}]"#,
        ),
        ("E121", r#""unparsable""#),
        ("E136", "[[0, 3], [3, 6], [6, 10]]"),
        ("E181", "7"),
    ];
    for (id, want) in pinned {
        match run(id) {
            Deviation(got, _) => assert_eq!(&got, want, "{id}"),
            _ => panic!("{id} is not a deviation"),
        }
    }
}
