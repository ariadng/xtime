# Deviations from the proposal (recorded by P0 Foundation)

## Luxon reference version

Wherever this project says "Luxon", "as in Luxon", "Luxon 3.7.2" or "the oracle" without naming the published release, it means one exact source tree:

- repository `moment/luxon`, branch `master`, commit **`f427515`** ("Rewrite Duration#shiftTo and normalize…", 2026-08-09);
- its `package.json` says version 3.7.2, but the commit is **later than the published 3.7.2 tag and has not been released**. It is not the npm package `luxon@3.7.2`.

That commit is xtime's **default** reference. The research report, the differential test vectors (`tests/parse_vectors/*.tsv`, `tests/interval_vectors/*.tsv`, `tests/info_vectors/*.tsv`), the expected values of the tests that run under the default settings and the parity matrix (`docs/parity.md`) were produced from it. The crate says so in `xtime::LUXON_PARITY_COMMIT` (`"f427515"`) next to `xtime::LUXON_PARITY_VERSION` (`"3.7.2"`, the version number of that tree), in `README.md` and in the crate documentation.

The **published release** (tag `3.7.2`, commit **`4262a38`**, byte-identical to npm `luxon@3.7.2`) is the second reference, and it is selectable: `xtime::LuxonReference::Release372`, set with `Settings::set_luxon_reference` or, for one thread, `SettingsOverride::luxon_reference`. The default is `LuxonReference::Master`.

The two builds differ in nineteen behaviours, D1 to D19 of [`docs/research/luxon-research-audit.md`](../research/luxon-research-audit.md), section 1. Every one of them was verified by running both builds under Node 22 (the audit, and again when the setting was written). What `Release372` does with each:

| D | Difference | Under `LuxonReference::Release372` |
|---|---|---|
| D1 | `wasHole` exists on master only | Not copied: `DateTime::was_hole` stays. The value of the DateTime is the same on both builds. |
| D2 | Basic-format ISO offsets: `-0400` on master, `-04:00` in the release | Reproduced (`DateTime` and `Interval`, `to_iso*_with`). |
| D3 | `reconfigure` takes week settings on master only | Reproduced: week settings given to `DateTime::reconfigure` are ignored. |
| D4 | `fromHTTP` explanation prints `[object Object]` in the release | Not copied: the explanation names the input. |
| D5 | `Interval.fromISO`: master reads the end relative to the start; the release reads both halves on their own | Reproduced: missing parts of the end come from the clock, the end does not inherit the start's offset, abbreviated date forms are `Unparsable`. A second `/` stays an error (S-4) and a `/` inside `[...]` still does not split (quirk 11). |
| D6 | `Interval#hasSame` on an empty interval: the release always answers `true` | Reproduced. |
| D7 | `Duration#shiftTo` algorithm | Reproduced: the release's algorithm (boil down, then `normalizeValues`) is ported from the tag and runs instead. `DateTime::diff`, `Interval::to_duration`, `Interval::count`, relative text, `Duration::to_format` and fractional `plus`/`minus` are built on it. |
| D8 | `shiftTo()` with no units: the release returns the duration | Reproduced. |
| D9 | `normalize()`: the release has its own `normalizeValues` | Reproduced, with one limit: a `Duration` has no key order, so `{minutes: 61, hours: 0}` normalizes to the release's values in the canonical order. |
| D10 | `rescale()`: the release normalizes first | Reproduced. |
| D11 | Near-integers are snapped in `shiftTo` and `as` on master only | Reproduced: nothing is snapped. |
| D12 | `Duration#toISO`: the release prints `String(v)`, so `P1e-7Y` | Not copied: exponent notation is not ISO 8601 and neither build reads it back. Plain decimals under both references (and no `P1e+3Y`, master's bug for 1e30). All other values print the same on both builds. |
| D13 | `signMode: "negativeLargestOnly"` with a zero largest unit: `-0:30` on master, `0:30` in the release | Reproduced. |
| D14 | `toHuman` with quarters throws in the release | Not copied: quarters are folded into months. |
| D15 | `fromFormat`: master checks 12-hour values against 1 to 12 | Reproduced: no check (`13:07 PM` is 13:07, `00 AM` is 00:00). |
| D16 | White space inside a localized name in `fromFormat`: any on master; only space and U+00A0 in the release | Reproduced. The rule is fixed when a `TokenParser` is built. |
| D17 | RFC 2822 zone `UT`: UTC on master, invalid in the release | Reproduced as an error. The reason is `unparsable`; the release's own reason (`mismatched weekday`, or `invalid input` without a weekday) is an accident of an undefined offset and is not copied. |
| D18 | IANA names: canonical spelling on master, as typed in the release | Reproduced: `IanaZone::create("america/new_york").name()` is the input, and two spellings of one zone are not equal. `IanaZone::normalize_zone` stays (the release has no such function). |
| D19 | `FixedOffsetZone#isValid`: fractional offsets are valid in the release | Not applicable: offsets are whole minutes by type. |

Evidence: `tests/release372.rs` replays 29 069 calls recorded from the published release by `tests/release372_vectors/gen.mjs` (which checks that it runs on commit `4262a38`) and requires exact equality, floats bit for bit; `tests/parity/release372.rs` holds one case per affected parity row; `tests/audit_cases.rs` and `tests/audit_cases_core.rs` run the audit's 46 edge cases that differ between the builds a second time under `Release372` and compare with the tag's value. `tests/parity_published.rs` asserts master's side of each difference under the default reference.

What a user sees who compares xtime, with the default reference, with the npm package `luxon@3.7.2`:

- `DateTime::diff` and `Duration::shift_to`: fractional results can differ from the package in the last digits of a float. Measured by the core review: 2 020 of 15 000 random `diff` cases differ from the package, none from the commit. Example: `fromMillis(3661001).diff(fromMillis(0), ["hours", "minutes"])` gives minutes `1.0166833333333334` at the commit (and in xtime) and `1.016683333333333` in the package (and in xtime under `Release372`).
- `plus` and `minus` with fractional units: the commit snaps the millisecond sum to a whole number when it is within a few ulps of one, the package does not. The results agree except for rare random doubles (1 of 1 650 recorded `plus` calls).
- The other differences are those of the table above and of the rows M-1 to M-8 further down.

The column heading "Luxon 3.7.2" further down in this file means the commit `f427515`.

Each entry: what differs from `docs/plan/proposal.md`, and why. Later packages should read this before relying on a signature from the proposal.

## Signatures that changed

| # | Where | Proposal | Now | Why |
|---|---|---|---|---|
| 1 | `isofmt::write_date_time` | `(out, c, offset_secs)` | `(out, c, offset_secs, utc_z: bool)` | Luxon prints `Z` only for universal zones at offset 0; an IANA zone at offset 0 prints `+00:00`. The writer cannot know which without the flag. |
| 2 | `zone::resolve_local_by_probing` | `(zone: &dyn Zone, local_ms)` | `<Z: Zone + ?Sized>(zone: &Z, local_ms)` | A provided trait method has `&Self` with `Self: ?Sized` and cannot coerce it to `&dyn Zone`. |
| 3 | `SettingsOverride::zone` | builder returning `Self` | returns `Result<Self>` | The zone is resolved when the override is built, so a bad name must surface there. It is resolved with the tz source already set on the same override: call `.tz_source(..)` before `.zone(..)`. |
| 4 | `CreateParams::format_name` | `&'static str` | `&'a str` | `from_format` reports `format <format string>`, which is not static. |
| 5 | `DateTime::min` / `max` | explicit lifetime `'a` | elided lifetime | Same meaning; clippy `needless_lifetimes`. |
| 6 | `Ctx::clock` | "`Arc<dyn Fn>` or System" | `Clock` enum: `System`, `Fixed(i64)`, `Custom(Arc<dyn Fn() -> i64 + Send + Sync>)` | A pinned instant needs no allocation and prints in `Debug`. |
| 7 | `math::civil_from_days` domain | `|days| <= 146_097_000` | `|days| <= 147_000_000` (`math::MAX_DAYS`) | The old bound did not cover year −400 000, which `days_from_civil` accepts. |

## Additions (not in the proposal)

| # | Item | Why |
|---|---|---|
| 8 | `SettingsOverride::builtin()` (public) | An override that pins every setting to its built-in default. Without it a scope cannot clear a default locale, numbering system, calendar or week settings that the process layer has set, so `fixed_ctx()` could not be fully deterministic. |
| 9 | `xtime::__internal` (public, `#[doc(hidden)]`) | Thin wrappers over `math`, the tokenizer and `js_number_to_string` with primitive arguments, so `tests/math.rs` (an integration test) can reach the calendar layer. Not part of the API; every wrapper is total. |
| 10 | `IanaZone::create_in(name, &TzSource)` (`pub(crate)`) | `parse_zone_spec` takes an explicit `Ctx` and must not read the settings again. `IanaZone::create(name)` calls `create_in` with `ctx().tz_source`. WP1 implements `create_in`. |
| 11 | `limits::MAX_MATH_YEAR` (400 000) | The year bound of the day-number functions, as a named constant. |
| 12 | `isofmt::{DatePrecision, TimePrecision, TimeStyle}` | Named by the proposal but not defined there. |
| 13 | `util::{read_lock, write_lock, env_var}`, `util::ascii::*`, `Cursor::{from_bytes, peek_at, eat_ignore_case, remaining}`, `util::num::{SignDisplay, digit_char, js_round}` | Shared helpers; see `foundation-notes.md`. |
| 14 | `LocaleConfig::{en_us, from_ctx, numbering_system}`, `Locale::{en_us, region}`, `locale::available_tags`, `WeekSettings::{US, from_parts, is_weekend}`, `NumberingSystem::{ALL, digit_value}`, `Calendar::name` (all `pub(crate)`) | Needed by the Duration shell, the settings and the packages that follow. |
| 15 | `DateTime::{placeholder, ts}`, `Interval::placeholder`, `Duration::matrix_handle` (`pub(crate)`) | `placeholder()` is what infallible stubs return; delete both with the last stub. |
| 16 | Public types the proposal only names in comments: `TzDataSource`, `SystemZoneDetection`, `Features`, `MatchValue`, `ResolvedLocaleOptions`, `RelativeStyle`, `Rounding`, and the methods `ZoneKind::as_str`, `HumanOptions::{list_style, unit_display, show_zeros, maximum_fraction_digits}`, `DurationOptions::{locale, numbering_system, conversion_accuracy, matrix}`, `DiffOptions::conversion_accuracy`, `FormatOverrides::{locale, numbering_system, output_calendar}` | The proposal says "builders" or lists the variants in a comment; P0 chose the concrete shape. `MatchValue` is `Number(i64) | Text(String) | Offset(i32)` and `#[non_exhaustive]`; WP5 may adjust it. |

## Behaviour choices where the proposal was silent or impractical

| # | Topic | Choice |
|---|---|---|
| 17 | Where `OffsetStyle` and `OffsetNameFormat` live | Defined in `options.rs` (layer 0) and re-exported from `zone`, because `isofmt` (layer 1) needs `OffsetStyle`. |
| 18 | Layering | `options.rs`, `locale/mod.rs` and `zone/*` name types of higher layers (`Ctx`, `TimeZone`, `DateTime` in option structs), exactly as the proposal's own signatures require. The layering check in `tools/check.sh` therefore reports upward references instead of failing. |
| 19 | `math` functions are total | Arguments outside the documented domain are clamped (never panic, never overflow). `day_of_week`, `first_week_offset`, `weeks_in_week_year` accept any `i64` year through the 400-year cycle. Callers still range-check, because a clamped result is not a meaningful date. |
| 20 | `math::week_to_year_ordinal` | Folds the ordinal once into the neighbouring year (as Luxon does). For unvalidated input the ordinal may still be out of range; feed it to `local_ms_from_raw` as `month = 1, day = ordinal` to get Luxon's rollover. |
| 21 | `FixedOffsetZone::instance` out of range | `Error::InvalidZoneOffset { zone: "UTC", .. }`. `parse_specifier` returns `None` for minutes above 59 (`UTC+5:99`, `UTC+99:99`), which then fail as unknown IANA names. See the security table below, row S-5. |
| 22 | `FixedOffsetZone::iana_name` (quirk 24) | `Etc/GMT∓h` only for the whole-hour offsets the IANA database really has (−12 … +14 hours); every other offset uses the numeric form `+05:30`, `+15:00`. The proposal said "whole hours keep `Etc/GMT-3`" without a range. |
| 23 | `Error` display of `UnsupportedZone` | `explanation()` is Luxon's exact string; `Display` appends the `TzDataError` in parentheses when there is one. |
| 24 | Error echo | `error::echo` truncates to 120 characters and escapes with `escape_debug`, except `'`, which is kept so that Luxon's messages are unchanged for ordinary input. The double quote is escaped (security table, row S-9). |
| 25 | `DateObject::from_pairs` | Non-integer and out-of-`i64` values give `UnitOutOfRange` with Luxon's unit name (as Luxon reports `day: 1.5`); NaN and infinities give `InvalidArgument("Invalid unit value …")`; `quarter` gives `InvalidUnit` (quirk 2). The typed fields of `DateObject` are integers, so `from_object` and `set` cannot be given a fraction at all: Luxon's `set({day: 1.5})`, which truncates to the 1st, has no spelling here, and the caller rounds first (row M-8). |
| 26 | Locale tags | The grammar is strict BCP-47 with `-` only (`en_US` is rejected). A malformed or over-long tag resolves to `en-US` and `Locale::tag()` reports `en-US` (it cannot safely echo arbitrary text). An unknown `-u-nu-` value is ignored. A `-u-fw-` value sets the first day of the week (row M-4). An unsupported `-u-ca-` value in a per-call locale option makes `LocaleConfig::from_options` return `UnsupportedCalendar` unless an explicit calendar overrides it; in a *default* locale it is removed when the default is set (security table, row S-12). |
| 27 | `LocaleConfig::week_settings` | Explicit settings, else the region table for the tag's region, else the locale data's `week`. Until WP7 fills `locale/week.rs`, only region `US` is known. |
| 28 | `Duration: PartialEq` | Compares values only (missing = 0). Locale and accuracy are ignored; `Duration::equals` (WP3) is Luxon's check. |
| 29 | `ConversionMatrix` | P0 wrote the casual and longterm tables and `ratio` (the shell needs the constants); the products are computed with Luxon's operations in Luxon's order. Two values differ from the rounded figures in the research table because of binary floating point, exactly as in JavaScript: months→weeks is `4.3481250000000005` and years→milliseconds is `31556951999.999996`. WP3 should confirm against the oracle. |
| 30 | `FormatOptions` presets | The 22 constants are filled in by P0 in `format/presets.rs` (plain data from R§1.4). |
| 31 | `js_to_fixed_trimmed` | Always plain decimal (quirk 8), with an exact emulation of `toFixed(20)` including ties away from zero. |
| 32 | Probing window of `Zone::resolve_local` | 24 hours on either side; exact for zones with at most one transition in that window and offsets up to 24 hours. Table-backed zones override the method. |
| 33 | `TZDB_VERSION` | `zone::embedded::TZDB_VERSION`, currently `None`. WP1 sets it with the blob; `lib.rs` does not change. |
| 34 | Doc examples | Implemented items have runnable examples. Stubbed items have a doc comment without an example (it could not pass); each owner adds the example with the implementation. Examples that write process-wide settings are `no_run`. |
| 35 | Lints | The set of proposal §10.2 is in `lib.rs`, with `clippy::arithmetic_side_effects` added for the whole crate. Four functions of `math.rs` allow it, each under a `// Range proof:` comment that `tools/check.sh` requires. One `#[allow(clippy::cast_possible_truncation)]` exists, in `util::num::f64_to_i64_trunc` (the single float-to-int helper). |
| 36 | Package licence | `Cargo.toml` says `GPL-3.0-only`, matching the `LICENSE` file in the repository. |

## Changes made after the security review

The independent review (`docs/security-review.md`) found places where copying Luxon, or the first design, was the unsafe choice. The owner's priority is security, so these now differ from Luxon or from the proposal. Every row has a regression test in `tests/security_regressions.rs` (or the file named).

### Behaviour that differs from Luxon

| # | Topic | Luxon 3.7.2 | xtime | How to get Luxon's behaviour |
|---|---|---|---|---|
| S-1 | ISO text with a numeric offset and a `[Zone]` (proposal quirk 23, finding C2) | The offset is ignored; the zone decides. | Default (RFC 9557): the zone must have that offset at that wall time, and the offset then picks the instant, also between the two instants of a repeated wall time. Otherwise `Error::Custom` with reason `offset mismatch`. | `DateTimeOptions::strict_offset(false)`: the zone decides and a wrong offset is ignored (a right one still disambiguates). With `Disambiguation::LuxonCompat` and no explicit `strict_offset`, the offset is ignored altogether, exactly as in Luxon. |
| S-2 | `Z` before a `[Zone]` | Ignored: the clock fields are read as local time in the zone. | The clock fields are UTC; the result is that instant, expressed in the zone. | As S-1. |
| S-3 | `z` (zone name) together with `Z`/`ZZ`/`ZZZ` (offset) in `from_format` | The zone decides; the offset is only the guess for a repeated wall time. | The same rule as S-1: an offset the zone does not have there is `offset mismatch`. | As S-1. |
| S-4 | A second `/` in interval text (finding C8) | `text.split("/", 2)`: everything after the second `/` is ignored. | `Interval::from_iso` returns `Unparsable`. A `/` inside `[...]` still does not count. | None. Cut the text yourself. |
| S-5 | Minutes of a numeric offset (finding C10) | `\d\d`: 00 to 99, so `+05:99` is +06:39. | 00 to 59 in every parser (ISO, SQL, RFC 2822, the `Z`/`ZZ`/`ZZZ` tokens, `[±hh:mm]`, `UTC±h:mm` specifiers). Text with larger minutes is `Unparsable` (a specifier: not a zone). Hours stay 00 to 99, the range of a fixed zone. One function, `parse::signed_offset`, makes the check. | None. |
| S-6 | Weekday 0 and week number 0 (finding C11) | Tested for truthiness, so `0` counts as "not given" and is ignored. | A given field counts: weekday 0 and week number 0 are `UnitOutOfRange`, in `from_object`, `from_format` (`E`, `c`, `W`) and ISO week dates. Week year 0 is the week year 0. Mixing a zero week field with calendar fields is the same conflict as mixing a non-zero one. | None. |

The Luxon-differential vectors of these cases are still in `tests/parse_vectors/*.tsv` and `tests/interval_vectors/from_iso.tsv`. The tests run all vectors with `strict_offset(false)` and `LuxonCompat`, and for the vectors of S-4 to S-6 they require exactly the answer of this table instead of Luxon's.

### Behaviour that differs from the proposal or from the first implementation

| # | Topic | Before | Now |
|---|---|---|---|
| S-7 | `TzSource::Embedded` (findings C5, G1) | Read `TZ` for the system zone; `Info::features()` looked at the disk. | Hermetic: no environment variable, no file. The system zone is UTC; `SystemZone::detection()` returns the new `SystemZoneDetection::Disabled`; `Features::system_tzdb` is `false`. |
| S-8 | `Locale::register` (findings C3, C16, G3) | Checked the tag only; a registered locale replaced a built-in one of the same tag. | Refuses built-in tags; caps every string at 256 bytes and the locale at 65 536 bytes; refuses control characters; a list pattern must hold `{0}` and `{1}` exactly once each, a unit or relative-time pattern at most one `{0}`, a date-time join pattern each placeholder at most once. Every pattern is filled in one pass. |
| S-9 | Error echo (finding C15) | `"` was copied as it is. | `"` is escaped as `\"`. Messages for input without a double quote or backslash are unchanged. |
| S-10 | Zone equality (finding C6) | `IanaZone` compared kind and name. | Name and zone data (`IanaZone: PartialEq`; `Zone::equals` of an `IanaZone`). `set_zone`, `to_zone` and `set_zone_keep_local` therefore switch to a zone of the same name with other rules. A custom zone that claims kind `Iana` and the same name is not equal to an `IanaZone`. |
| S-11 | Zone cache key (finding C7) | Lower-cased name. | The canonical name as the source spells it. A request in another case is resolved through the directory first. |
| S-12 | Default locale with an unsupported calendar (gap G7) | Stored as given; every later parser and constructor then failed with `UnsupportedCalendar`. | The `-u-ca-` keyword is removed when the default is set (`ja-u-ca-japanese` is stored as `ja`). |
| S-13 | `Settings::scoped` (finding C9) | A guard removed its scope and every scope opened after it; a scope past depth 1 024 was silently ignored. | A guard removes only its own scope. `SettingsGuard::is_active()` reports whether the override was installed. |
| S-14 | `DateTime::to_format_with` and a format over 1 024 bytes (finding C12) | Used the first 1 024 bytes. | `Error::InputTooLong`. The infallible `to_format` family still cuts, and says so in its documentation. `Interval::to_format_with` uses the first 64 bytes of the separator. |
| S-15 | `ConversionMatrix::custom` (finding C20) | Any finite positive ratio. | Ratios from 1e-9 to 1e18, given or derived. |
| S-16 | The clock (gap G6) | Called by every parser and constructor. | Not called when the year (or week year) is given and no `LuxonCompat` offset guess is needed. |
| S-17 | Zone names (finding S3) | `CON`, `NUL`, `COM1`, … passed the name check. | Refused on every platform, with or without an extension. |

## Review round (text, locale, duration, interval)

Changes made after the package reviews `docs/review/format-locale.md`, `docs/review/duration-interval-info.md`, the parity audit in `docs/review/parsing-and-verification.md` and finding 3 of `docs/review/zones.md`. Regression tests: `tests/format_review.rs`, `tests/format_luxon_bags.rs`, `tests/format_differences.rs`, `tests/interval_format.rs`, `tests/interval_ops.rs`, `tests/duration_format.rs`, `tests/zone_names.rs`, `tests/parity_published.rs`, `tests/audit_cases.rs`.

### Luxon master `f427515`, not the published 3.7.2

By default xtime follows moment/luxon master at commit `f427515` ("Rewrite Duration#shiftTo and normalize…"). That commit is later than the published 3.7.2 release (tag commit `4262a38`, what npm installs) and is unreleased; both report `VERSION = "3.7.2"`. Every "matches Luxon" statement in the code, the tests and `docs/parity.md` means that commit unless it names the release. The test vectors (`tests/*_vectors/`, the tables in `tests/duration_*.rs`) are its answers, and the generators name it in their headers; the one exception is `tests/release372_vectors/`, which holds the answers of the published release.

The differences a user sees when comparing with `npm i luxon@3.7.2` under the default reference (xtime equals master in every row). The last column says what `LuxonReference::Release372` gives:

| # | Call | Published 3.7.2 | Master `f427515` and xtime by default | xtime under `Release372` |
|---|---|---|---|---|
| M-1 | `{weeks: 66}.shiftTo("years", "seconds")` | `{years: 1, seconds: 8380800}` | `{years: 1, seconds: 8467200}` | the release's answer |
| M-2 | `{minutes: 1, seconds: -0.5}.normalize()` | `{minutes: 0, seconds: 59.5}` | `{minutes: 1, seconds: -0.5}` | the release's answer |
| M-3 | `{days: 1.1}.shiftTo("days", "hours")` | `hours: 2.4000000000000004` | `hours: 2.400000000000002` | the release's answer |
| M-4 | `{quarters: 2, months: 1}.toHuman()` | throws `RangeError` (unit `quarter`) | `"7 months"` | `"7 months"` (the release throws; not copied) |
| M-5 | `{hours: 1e-7}.toISO()` | `PT1e-7H` | `PT0.0000001H` | `PT0.0000001H` (exponent notation is not copied) |
| M-6 | `{hours: 0, minutes: -30}.toFormat("h:mm", {signMode: "negativeLargestOnly"})` | `0:30` | `-0:30` | the release's answer |
| M-7 | `Interval.fromISO("2007-12-14T13:30/15:30")` | the end is today at 15:30 | the end is 2007-12-14T15:30 | the release's answer |
| M-8 | empty interval with a Paris start and a UTC end, `hasSame("hours")` | `true` | `false` | the release's answer |

Measured by the review on random input, with the default reference: `shift_to` differs from the release in 35 % of cases (half of them in more than the last digit), `normalize` in 20 %, `shift_to_all` and `rescale` in about 56 %, `as_unit` in 3.5 % (last digit), `to_format` in 12 %, `Interval::to_duration` in 1 %. Under `LuxonReference::Release372` none of the 29 069 recorded calls differs (`tests/release372.rs`). The full list of nineteen differences (D1–D19) and what the setting does with each is in the section "Luxon reference version" at the top of this file; `docs/parity.md` marks the 39 affected rows: 24 as `c` (both answers available) and 15 as `a` (xtime only adds behaviour where the release throws, is invalid or prints unreadable text). The scores are 98.1 % nominal and 92.1 % strict, against master and against the published release alike; with the default reference only, against the release, 95.3 % and 89.3 %.

### Behaviour

| # | Topic | Before | Now |
|---|---|---|---|
| T-1 | `Rounding::Round` in `to_relative` (finding 1) | `js_round(-0.3)` was `+0`: a small past difference with an explicit unit printed `in 0 days`. | Negative zero is kept, as in `Math.round`: `0 days ago`. |
| T-2 | Week data of a registered locale (finding 2) | Ignored when the tag had a region; the region table decided. | Used when the tag asked for is exactly the registered tag (`tlh-QO`). A tag served by fallback (`tlh-US` by `tlh`) still takes its week data from the region. |
| T-3 | Option bags that are not presets (finding 3) | Fitted to the closest preset pattern. 48.5 % of 20 000 random bags printed what Luxon prints. | `LocaleData::date_skeletons` and `time_skeletons`, generated from `Intl` for the built-in locales, hold the pattern of every field combination `Intl` answers plainly; the best fit is the fallback (registered locales without tables). 100 % of the same 20 000 bags match; 94.9 % of a list of common bags that includes the Buddhist and Minguo calendars (79.9 % before; 100 % of the 5 020 rows of the current list since 2026.11.0, row C-10). |
| T-4 | Best fit, where it still applies | `{day: numeric}` kept the padding of the pattern (`06`); a lone weekday used the format form; an added weekday was followed by `", "`; a narrow month used the long pattern and join. | A numeric day is padded only next to a numeric month; a lone weekday is standalone; the separator after an added weekday is the locale's (`date_med_with_weekday`); a narrow month uses the medium pattern and the short date-time join (what ICU does: French `6 A 2014 13:07`). |
| T-5 | Year 0 (finding 4) | `{year, era}` printed `1 AD`; `G` printed `AD` in every locale. | `1 BC` in `to_locale_string`, and `BC` for the `G` tokens of every locale Luxon formats through `Intl`. Only Luxon's English fast path (`en`/`en-US`, Latin digits, Gregorian) keeps `AD`, as Luxon does. |
| T-6 | A value whose locale tag names an unsupported calendar (finding 5) | `to_format_with`, `to_relative_with`, `reconfigure` with any override failed with `UnsupportedCalendar`. | The stored tag is not validated again (its calendar keyword was already ignored when the value was made). A tag passed in the call itself is still checked. |
| T-7 | Era of the Buddhist and Minguo calendars (finding 6) | Always directly after the year: `2557 BE年8月6日`, `2473 BE г.`. | Where the locale puts an era (its Gregorian pattern with an era): `BE2557年8月6日`, `2557 г. BE`. Still different from Luxon: the era names are English, ICU's own patterns for these calendars differ in a few locales (German and Italian numeric dates are not padded there, Dutch uses `-`), and before 1582-10-15 ICU's two calendars are Julian while xtime is proleptic Gregorian. Pinned in `tests/format_differences.rs`. **Closed in 2026.11.0** (row C-10): the locale's own era names and ICU's patterns for the calendar are used, and the dates before the change are Julian. |
| T-8 | Digits of a zone name in `to_locale_string` (finding 7) | ASCII (`GMT-11` with `deva`). | The numbering system (`GMT-११`). `to_format` is unchanged (Luxon's plain name). |
| T-9 | Empty preset patterns of a registered locale (finding 8) | An empty `date_short` or `time_simple` switched the whole locale to en-US patterns; any other empty slot silently used a neighbouring slot (seconds or the short month were lost). | Each empty slot uses the en-US pattern of the same slot. Decision: fall back per slot instead of rejecting at registration, so that partial data keeps working. |
| T-10 | `LocaleData::hour_cycle` (finding 9) | Undocumented, read by nothing. | Documented as informational: the clock is the one the patterns are written in. Not made effective, because the patterns already decide it and a second switch could contradict them. |
| T-11 | Language-specific code (finding 10) | The words for ±2 days, the Spanish `(zone)` join and the Japanese `H時mm分ss秒` pattern were chosen by the language of the data's tag, also for registered locales. | Data: `LocaleData::two_day_words` and `time_skeletons`. A registered `de-AT` or `es-MX` has what its data has. |
| T-12 | `to_locale_string` and U+202F | The Spanish day periods (`a.<U+202F>m.`) were printed as stored. | `to_locale_string` and the macro tokens print a plain space there, as `Intl.DateTimeFormat#format` does in V8; `to_format("a")` and `to_locale_parts` keep the stored text. |
| T-13 | Locale tags (finding 12) | `zh-yue` and `zh-cmn-Hans` were malformed (the whole tag became `en-US`); `Locale::register` accepted `tlh-ZZ-u-nu-arab` and ignored the extension. | Up to three extended-language subtags are accepted. `Locale::register` refuses a tag with an extension. |
| T-14 | `Interval::to_locale_string` (duration review, finding 4) | A small model of `formatRange`: 64.3 % of 6 000 random ranges over 16 presets and ten locales matched `Intl`. | `LocaleData::range_patterns`, generated from `formatRange`: 96.8 %. en-GB `17:00–19:00`, de `17:00–19:00 Uhr`, `Nov 7 – 9, 2022`, `07.–08.11.2022`. The rest are long zone names. |
| T-15 | Long offset names (zones review, finding 3) | Table keyed on zone and offset; the docs said zone and DST flag. 91.5 % of 47 652 samples (every zone, January and July of 1970–2026) matched ICU. | Keyed on zone, offset and daylight-saving flag: 96.1 %, and 99.3 % for 2024. The rest are metazones renamed without a change of offset or flag; a table keyed on periods would be needed for those. |
| T-16 | `Duration::reconfigure` with a locale tag that names an unsupported calendar (finding 6) | Dropped the whole option bag, a valid numbering system included. | Applies everything that is valid: the tag without the calendar keyword, the numbering system, the accuracy and the matrix. |
| T-17 | Plus sign in the `arab` numbering system (finding 7) | `U+061C +` in every locale. | The locale's (`LocaleData::arab_signs`): French writes `U+200F +`. |
| T-18 | `Info::months_format` numeric widths for registered locales | Padding chosen by language (`fr`, `it`, `pt`, `ru` → 2, `es` → 1). | Read from the locale's own patterns. |

### Documented, not changed

| # | Topic | Note |
|---|---|---|
| T-19 | Key order of duration units (finding 3) | Luxon sums in the caller's key order; a `Duration` starts from the canonical order. `{days: -68, weeks: -68}` as years is `-1.4939936775553215` in Luxon and `…213` here. About 1 % of random `as_unit` and `shift_to` calls with shuffled keys differ in the last digit. "Bit-identical" in the docs now says "for units given in canonical order". |
| T-20 | Sign after `shift_to` and `normalize` (finding 2) | An opposite-sign remainder smaller than one unit is kept (`{minutes: 1, seconds: -0.5}`), as on Luxon master. The docs no longer say that every unit gets the sign of the whole. |
| T-21 | Pieces of `split_by` and `divide_equally` (finding 5) | Boundaries are whole milliseconds; a step under 1 ms is an error. Luxon keeps fractional milliseconds: about 28 % of random `divideEqually` cases differ by the cut. |
| T-22 | `Duration::to_iso_time_with` with a precision that is not a time or date unit | `None`; Luxon ignores the precision and prints `01:00:00.000`. |
| T-23 | `impl Add` and `impl Sub` for `Duration` | Kept, with `Output = Result<Duration>`; a chain needs `?` between steps. Documented with a `try_fold` example. |
| T-24 | `ConversionMatrix::custom` | The derivation through the smallest intermediate unit is documented with its consequences (years to months 13 leaves years to days at 364; weeks to days 5 makes a month 20 days). |
| T-25 | Open: plural of huge values, last digit above 15 significant digits (finding 7) | For 1e19 and above ICU picks the plural form from an overflowed operand (French `…an`); xtime applies the rule. The review's four-in-4 000 last-digit differences for values around 1e13 to 1e16 were not reproduced with the number helper alone (800 000 comparisons against `Intl.NumberFormat` agree), so the cause is in how the value is produced; open. |
| T-26 | Open: `zh-Hant` week data | A built-in served by fallback with a script and no region would use the language's likely region. No such locale is built in. |

### Public API added (nothing removed or changed)

| Item | Purpose |
|---|---|
| `LocaleData::date_skeletons`, `time_skeletons: Cow<'static, [(Cow<str>, Cow<str>)]>` | Patterns for option bags that are not presets (T-3). |
| `LocaleData::range_patterns: Cow<'static, [(Cow<str>, [Cow<str>; 3])]>` | Range patterns (T-14). |
| `LocaleData::two_day_words: [[Option<Cow<str>>; 2]; 3]` | Words for ±2 days (T-11). |
| `LocaleData::arab_signs: [Cow<str>; 2]` | Minus and plus sign of the `arab` system (T-17). |
| `FormatOptions::new()` and the `const fn` builders `weekday`, `era`, `year`, `month`, `day`, `hour`, `minute`, `second`, `time_zone_name`, `hour_cycle`, `hour12` | `FormatOptions` is `#[non_exhaustive]`; a bag can now be built in one expression and in a `const`. |
| `DurationFormatOptions::new()`, `floor`, `sign_mode` (`const fn`) | The builder style of the other option types; the struct literal still works. |
| `Iterator::size_hint` for `SplitBy` | At least one more piece, at most one per remaining millisecond (or the parts left). |

`LocaleData` is `#[non_exhaustive]`, so the new fields break no caller: a registered locale is made by cloning a built-in one and inherits its tables. A clone that changes `patterns` should also clear or edit the tables, because a listed skeleton wins over `patterns` (the 22 presets themselves are not listed, except the long-zone times of Spanish and Japanese).

## Review round (core, zones, parsing)

Changes made after the package reviews in `docs/review/` (`zones.md`, `datetime-core.md`, `parsing-and-verification.md`). Each row names its regression test.

### Behaviour that differs from Luxon

"Luxon" is the reference commit named at the top of this file.

| # | Topic | Luxon | xtime | How to get Luxon's behaviour | Test |
|---|---|---|---|---|---|
| R-1 | `start_of` of a year, quarter, month, week or day whose first wall-clock time occurs twice (core finding 5). Example: America/Sao_Paulo, 1950-04-16, clocks back from 01:00 to 00:00. | `startOf` keeps the current offset, so from noon it returns the second midnight (`00:00-03:00`), which is an hour after the day began. `hasSame` is then not symmetric (`noon.hasSame(first, "day")` is false, the reverse is true). | The first instant at which the zone shows that date: the earlier midnight (`00:00-02:00`). `has_same` is symmetric. | `Disambiguation::LuxonCompat` (as a setting): `start_of`, `end_of` and `has_same` then use Luxon's `startOf`. | `tests/datetime_review.rs`, `finding_5_*` |
| R-2 | `start_of` where the first wall-clock time of the unit is skipped and the gap does not begin at that time (clocks jump from 23:30 to 00:30). | The missing midnight is moved forward by the length of the gap (`01:00`). | The instant of the jump (`00:30`), which is the first instant of the day; `was_hole()` is true. Where the gap begins at midnight (every real case found), both give the same answer. | As R-1. | `finding_5_start_of_day_with_a_skipped_midnight` |
| R-3 | `end_of` next to a skipped day or a repeated first hour (core finding 6; the correction itself is older). Example: `end_of(Day)` of 1950-04-15T23:30 in America/Sao_Paulo. | The recipe "plus one unit, start of, minus one millisecond" can land in a later period: `1950-04-16T00:59:59.999-02:00`. | The end of the period the value is in: `1950-04-15T23:59:59.999-02:00`. When the recipe overshoots, the unit is added to the start of the period instead. The proposal (§7.3) said "literally" the recipe. | None; Luxon's result is a bug. | `finding_5_*`, `tests/datetime_dst.rs` |
| R-4 | Years 0 to 99 with a time that carries into another day (core finding 4): `from_object` with `hour: 24`, `set` with `hour: 25` or `minute: -1`, and the parsers (`0050-01-01T24:00`). | `objToLocalTS` re-applies year, month and day after `Date.UTC` for these years, which throws the day carry away: `fromObject({year: 50, month: 1, day: 1, hour: 24})` is `0050-01-01T00:00`, `utc(50, 1, 1).set({minute: -1})` is `0050-01-01T23:59`. | The carry is kept, as in every other year: `0050-01-02T00:00` and `0049-12-31T23:59`. | None; Luxon's result is a bug. | `finding_4_years_0_to_99_carry_into_the_next_day` |
| R-5 | A locale weekday (`local_weekday`) next to a calendar date in `from_object` (core finding 6). | Compared with the ISO weekday of the date, so it reports "mismatched weekday" for every value but a coincidence. | Compared with the locale weekday of the date: the right one validates, a wrong one is `MismatchedWeekday`. | None. | `finding_6_locale_weekday_next_to_a_date_validates` |
| R-6 | Order of the checks when a weekday is given next to other fields in `from_object` (core finding 6). | Week number, day, time and so on are checked first; a weekday next to a calendar date is compared with the date last. | The same order (before this round the weekday range was checked first, which changed which error was reported). A weekday that no date has (25, −3) next to a calendar date is "mismatched weekday", as in Luxon. One difference remains, from S-6: weekday 0 next to a calendar date is `UnitOutOfRange` (Luxon ignores a 0), reported after the other fields were checked. | None for weekday 0. | `finding_6_weekday_errors_keep_luxons_precedence` |
| R-7 | `set_checked` with a weekday next to year, month, day or ordinal (core finding 7). `set_checked` is an xtime extension. | (`set`: the weekday of the current week wins and the calendar fields are dropped without a word.) | `set` does what Luxon does and its documentation now says so. `set_checked` returns `ConflictingSpecification("Can't mix a weekday with year/month/day or ordinals")`. | Use `set`. | `finding_7_*` |
| R-8 | `has_same` within one unit of the first or last representable instant (core finding 3). | `false` whenever `startOf` or `endOf` is invalid. | The same now, at both ends (before: `true` when only the end was unrepresentable, `false` when only the start was; the proposal asked for `false`). | n/a (this row removes a difference). | `tests/datetime_diff.rs`, `has_same_and_equals` |
| R-9 | A negative two-digit cutoff year (core finding 8). | `twoDigitCutoffYear = -1` stores −1 (JavaScript `%`), so every two-digit year is read as 19xx. | The non-negative remainder is stored (−1 → 99), so every two-digit year is read as 20xx. Documented on `Settings::set_two_digit_cutoff_year`. A negative cutoff has no sensible meaning in either. | None. | `finding_8_negative_cutoff_year_is_documented` |
| R-10 | White space inside the literal text a macro token expands to, such as `" г."` in the Russian `DD` (parsing finding 4). | Must be the exact character of the expansion, which depends on the host ICU and on the zone: Luxon prints U+202F there in UTC and U+0020 in an IANA zone, and reads back only one of them. | Each white-space character of such text accepts any one white-space character that is not a line break (the rule Luxon applies to a part that is white space only). Literal text written by the caller is still exact. | None. | `tests/parse_format.rs`, `review_4_white_space_in_macro_literals` |
| R-11 | Weekday names in `from_format` (`EEE`, `EEEE`, `ccc`, `cccc`) (parsing finding 5). | Only the stand-alone form is known (`Fr` in German), although `toFormat("EEE")` prints the other one (`Fr.`). | Both forms are accepted, so what xtime prints reads back. | None. | `review_5_both_forms_of_a_weekday_name` |
| R-12 | A fraction of a second with many digits (parsing finding 6). | Computed in floating point: twenty nines round up to 1000 ms and the value is refused ("unit out of range"). | Cut to three digits, never rounded: `.99999999999999999999` is 999 ms. | None. | `review_6_long_fractions_are_cut_not_rounded` |
| R-13 | Two Luxon bugs in `from_format` that xtime does not copy (parsing finding 7). | Full-width digits 8 and 9 are read wrongly (`１９８２` is the year 12). The `u` and `uu` tokens give 0 ms in a non-Latin numbering system. | Every digit of every numbering system is read; `u` and `uu` work in all of them. | None. | `review_7_*` |
| R-14 | `from_format_explain` for text with a zone name (`z`) and an offset (`Z`) the zone does not have (parsing finding 8). | No such check exists (see S-3). | `Explain::error` is the `offset mismatch` that `from_format_with` returns for the same input and options (before this round it was `None`). | `strict_offset(false)`. | `review_8_explain_reports_an_offset_mismatch` |
| R-15 | The zone name `Factory` (zones finding 7). | Refused (ICU does not know it). | Refused: reserved in `validate_zone_name`, left out of the embedded database by `tools/tzgen` (before: accepted and listed). | n/a (this row removes a difference). | `src/zone/db.rs`, `rejects_hostile_names`; `tools/tzgen` test |
| R-16 | `[EST]` and other old link names before standard time existed (parsing finding 9). `from_iso("1850-01-01T00:00[EST]")`. | Offset −19 088 s: its ICU links `EST` to `America/Panama`, which was on local mean time then. | Offset −18 000 s: tzdata 2026e as packaged by the system (and embedded from it) keeps `EST` as its own zone with a fixed −05:00. Only dates before 1908 are affected. This is a property of the data, not of the code. | Use `America/Panama`. | none (data) |
| R-17 | Names of fixed zones with minutes below 10 (zones finding 9). | `FixedOffsetZone.instance(65).name` is `UTC+1:5`, which `parseSpecifier` does not read back. | The same (exact parity), now documented on `FixedOffsetZone`, `Zone::name` and `TimeZone::parse`. | n/a | `src/zone/fixed.rs`, `zone_behaviour` |

### Behaviour that differs from the proposal or from the first implementation

| # | Topic | Before | Now | Test |
|---|---|---|---|---|
| R-18 | `Disambiguation::Reject` and `Later` when an existing value is moved (core finding 2): `set`, `set_checked`, `plus`, `minus`, `set_zone_keep_local`. These take no options, so the setting is used (`Settings::set_default_disambiguation`, `SettingsOverride::disambiguation`). | Only creation and parsing looked at the rule, although its documentation said it was "the default rule for ambiguous and nonexistent local times". | Luxon's rule stays the base: an offset the value has and that is still valid is kept, under every rule, and nothing is refused then. Otherwise: a local time that does not exist is `NonexistentTime` under `Reject` (the other rules move forward); a local time that occurs twice, with neither occurrence at the value's offset, is `AmbiguousTime` under `Reject` and the later instant under `Later`. `Earlier` (the default) and `LuxonCompat` are unchanged in every case: Luxon's `fixOffset`, which in that last case is not always the earlier instant. `start_of` and `end_of` name one definite instant (R-1, R-2) and are never refused for a gap; `has_same`, `diff` and the internal steps of `end_of` never fail because of the setting. Documented on `Disambiguation` and on each method. | `tests/datetime_review.rs`, `finding_2_*`; `src/datetime/resolve.rs`, `moved_values_follow_the_policy` |
| R-19 | The bracket of extended ISO output for a zone built from a POSIX TZ string, and for `Etc/Unknown` (zones finding 1). | The zone name: `[<+03>-3]`, `[CET-1CEST,M3.5.0,M10.5.0/3]`, which no reader parses. | New provided method `Zone::iana_name_at(ts)`: the numeric offset in effect (`[+02:00]`), as for fixed zones. `Zone::iana_name()`, which has no instant, gives the offset of standard time for such a zone. `SystemZone` forwards both. **Open:** the ISO writer (`src/format/iso.rs`, outside this change's file scope) still calls `iana_name()`; until it calls `iana_name_at(dt.ts())`, a value in daylight time in such a zone prints the standard offset in the bracket, and the strict reader then refuses the text ("offset mismatch") rather than read another instant. Values in standard time, and all zones without a daylight rule, round-trip. | `tests/zone_posix.rs`, `bracket_name_is_the_numeric_offset`, `extended_iso_round_trips` |
| R-20 | `TzSource::Auto` and a damaged system file (zones finding 5). | Any failure of the system file fell back to the embedded database, so a corrupt installation was silently papered over. | The embedded database is used only for `NotFound` and `NoDatabase`. A file that exists but is malformed, too large, unreadable or outside the root gives that error. | `src/zone/db.rs`, `auto_reports_a_damaged_system_file` |
| R-21 | A zone name in another spelling than the canonical one, such as `america/new_york` (zones finding 6). | Resolved through directory listings on every call. | The canonical name each exact spelling resolved to is remembered in a second map (at most 2 048 entries, per source, emptied by `reset_cache`). An entry is used only while the zone it names is cached. S-11 still holds: the key is the exact spelling asked for, so a file whose name differs only in case is never served under another's name. `FixedOffsetZone` equality compares minutes instead of formatting two names. | `other_spellings_are_remembered`, `alias_map_is_capped`; `tests/security_regressions.rs`, `c7_*` |
| R-22 | A `TZ` environment variable that is set but not usable (zones finding 8): empty, an unknown name, a path outside the zoneinfo directory, a malformed rule. | Ignored; detection went on to `/etc/localtime` and `/etc/timezone`. | UTC, with the new `SystemZoneDetection::TzEnvUnusable`, and nothing else is consulted. That is what the C library does, so a program gets the same zone from xtime as from `localtime()`. The proposal (§ system zone, step 5) listed only `FallbackUtc`. | `src/zone/system.rs`, `hostile_tz_values_are_ignored` |
| R-23 | `/etc/localtime` reached through a chain of links whose first target does not contain `zoneinfo/` (suspected S2). | The name was lost (`Etc/Unknown`, from the bytes). | The chain is canonicalized; when it ends inside the zoneinfo directory of the source, the rest of the path is the name. A copied file still has no name. | `localtime_link_chain` |
| R-24 | System-zone detection cache (suspected S3), `Info::available_zones` cut-off (S4), `tools/tzgen` name grammar (S5). | The cache key had no `TZDIR`; a short list held whichever names the directory walk met first; tzgen accepted Windows device names. | `TZDIR` is part of the key; the list is the first names in byte order; tzgen has the device-name rule and a test. | `short_lists_are_the_first_names_in_order`; `tools/tzgen` test |
| R-25 | `DateTimeOptions::zone("default")`, `SettingsOverride::zone("default")`, `Settings::set_default_zone("default")` (core finding 8 and a suspected one). | `"default"` was resolved to the default zone of the moment the call was made. Options built outside a scope kept that zone inside it; `SettingsOverride::builtin().zone("default")` pinned the ambient zone, not the built-in one. | `"default"` means the default zone when the value is used: the options keep no zone, the override and the setter are left as they are. | `finding_8_default_zone_in_options_is_resolved_when_used`, `suspected_default_zone_in_settings_overrides` |
| R-26 | `DateTime::from_system_time` before the epoch (core finding 8). | Truncated toward zero: one nanosecond before the epoch was millisecond 0. | Floored, like `to_unix_integer`: millisecond −1. | `finding_8_from_system_time_floors_before_the_epoch` |
| R-27 | `DateTime::diff_now` with a custom default zone that reports an out-of-range offset (suspected). | `InvalidZoneOffset`, while `DateTime::now()` falls back to UTC. | The same fallback as `DateTime::now()`. | `suspected_diff_now_with_a_faulty_default_zone` |
| R-28 | `Zone::resolve_local` with a wall time outside the representable range (zones finding 10). | Clamped silently, undocumented. | Still clamped (the method cannot fail); now documented. Every `DateTime` operation checks the range first. | n/a |

### Signatures and public items

| # | Item | Change |
|---|---|---|
| R-29 | `DateTime::min_of(&[DateTime])`, `DateTime::max_of(&[DateTime])` | New names for the slice helpers. `DateTime::min` and `DateTime::max` stay, with the same behaviour, because existing callers use them; their documentation says that they take the place of `Ord::min` and `Ord::max` in path form (`DateTime::min(a, b)` does not compile; `a.min(b)`, `Ord::min(a, b)` and `std::cmp::min(a, b)` do). Deviation 5 above is about the same two functions. |
| R-30 | `Zone::iana_name_at(&self, ts: i64) -> String` | New provided trait method (R-19). Existing `Zone` implementations compile unchanged. |
| R-31 | `SystemZoneDetection::TzEnvUnusable` | New variant of a `#[non_exhaustive]` enum (R-22). |
| R-32 | `xtime::LUXON_PARITY_COMMIT` | New constant, `"f427515"`. `xtime::VERSION` is now `env!("CARGO_PKG_VERSION")` (same value). |
| R-33 | `Zone::__fixed`, `ToZone::__is_default_spec` | New `#[doc(hidden)]` provided methods, like `Zone::__iana`: the first lets fixed zones compare by minutes, the second lets options and settings see the specifier `"default"` (R-25). Not part of the API. |
| R-34 | Test helpers (`tests/common/mod.rs`) | New `zoned_ctx()`, `zoned_ctx_utc()`, `zones_or_skip!()`, `zones_available()`, `test_tz_source()`: like `fixed_ctx()` and `tz_or_skip!()`, but they fall back to the system zone files when the embedded database is not compiled in (zones finding 2). The tests of the zone, core and parsing areas use them, so `cargo test --no-default-features` runs the real-zone tests through the system-file reader wherever tzdata is installed. `fixed_ctx()` and `tz_or_skip!()` keep their embedded-only meaning for the test files that pin `TzSource::Embedded` themselves. |
| R-35 | `tools/check.sh` | Rewritten rule checks, `tools/clippy-allow.txt`, `tools/check-selftest.sh`, `--allow-missing-tools`; see `docs/security.md`, section 7. |

## Selectable Luxon reference and the audit's edge cases

### Public API added (nothing removed or changed)

| # | Item | Note |
|---|---|---|
| L-1 | `enum LuxonReference { Master, Release372 }` (`#[non_exhaustive]`, `Default` = `Master`, `Copy`, `Eq`, `Hash`, `Debug`) | Which Luxon build is reproduced where the two differ. Re-exported from the crate root. |
| L-2 | `Settings::luxon_reference() -> LuxonReference`, `Settings::set_luxon_reference(LuxonReference)` | The process setting. `Settings::reset()` puts it back to `Master`. |
| L-3 | `SettingsOverride::luxon_reference(LuxonReference) -> Self` | The thread-scoped override. `SettingsOverride::builtin()` pins `Master`. |

Internally the value travels in the per-call `Ctx` snapshot (`Ctx::reference`); the pure `Duration` functions, which take no snapshot, read it with `settings::luxon_reference()`, one `Copy` value. A `TokenParser` fixes the white-space rule of names (D16) when it is built and applies the 12-hour rule (D15) when it runs; `from_format` does both in one call.

### Bug found by the audit rows and fixed

| # | Topic | Before | Now | Test |
|---|---|---|---|---|
| L-4 | Relative text (`to_relative`, `to_relative_calendar`) in a locale whose tag carries a `-u-` extension, such as `en-US-u-nu-arab` (audit row E032). | Luxon's own English wording with JavaScript digits: `in 3 days`. | As in Luxon, which takes its English path only for the plain tags `en` and `en-US`: the `Intl` path, with the digits the tag asks for (`in ٣ days`). | `tests/audit_cases_core.rs`, `relative_text_uses_the_digits_of_a_tagged_locale` |

### Differences from Luxon that the audit rows pin

`tests/audit_cases_core.rs` runs the 148 edge cases of the audit for DateTime core, zones, settings, parsing and validity (`tests/audit_cases.rs` runs the other 123). Where xtime differs on purpose the value is pinned in `audit_core_deviations_are_pinned`. Most of those rows are differences already listed above (R-4, R-9, R-13, S-1, S-5, S-6, quirks 13 and 24, parity row L416). The ones that were not written down before:

| # | Topic (audit row) | Luxon | xtime | Why |
|---|---|---|---|---|
| A-1 | White space before AM/PM in `to_locale_string` for fixed-offset zones (E031, E192) | U+202F for some zones, a plain space for others, depending on which ICU code path the zone takes (`4:07:00 AM UTC+15`, `2:07:00 PM GMT+1`). | Always a plain space. | A property of the host ICU, not a rule; noted in `docs/parity.md` under "How to read the rows". |
| A-2 | A locale tag with `-u-nu-` and an explicit numbering system that contradicts it (E189): `locale: "en-US-u-nu-arab", numberingSystem: "latn"` | Arabic digits: the option is appended to the tag after the keyword, where ICU ignores it. | Latin digits: the explicit option wins. | The option is the more specific request; Luxon's answer is an accident of string concatenation. |
| A-3 | Formatting with a locale tag that is not well formed (E191): `locale: "not a locale"` | The value is created; formatting it throws a `RangeError`. | `en-US` text (deviation 26). | Nothing may panic or fail late. |
| A-4 | Local mean time of `Europe/Amsterdam` before 1937 (E161) | +0:17:30: ICU reads the zone as `Europe/Brussels`. | +0:19:32: the zone's own history, from the IANA database as packaged. | Data, not code; only dates before 1970 are affected (see R-16). |
| A-5 | Names reported for IANA zones (E164): `etc/gmt`, `Asia/Kolkata`, `US/Eastern`, `CET` | `IANAZone.create(name).name` is the input unless ICU's canonical name differs only by case; `normalizeZone` gives ICU's canonical zone (`Asia/Calcutta`, `America/New_York`, `Europe/Brussels`). | The name in the spelling of the IANA database (`Etc/GMT`); a link keeps its own name. | xtime has the IANA database, not ICU's alias table. Under `Release372` the name is the input, as in the release. |
| A-6 | Offset names in other locales (E168): `offsetName` for `fr` | CLDR text (`UTC−4`, `heure d’été de l’Est nord-américain`). | English abbreviations and names (`EDT`, `Eastern Daylight Time`). | Parity row L276 (status P). |
| A-7 | `diff` with an empty set of units (E251) | Throws `InvalidUnitError: Invalid unit undefined`. | Milliseconds, the default of `diff`. | An empty `UnitSet` is "no units given". |
| A-8 | `diff` in years between the first and the last representable instant (E257) | Throws `InvalidArgumentError: Invalid unit value NaN`. | `Err` with the reason `invalid input`. | The same failure (a step past the last instant), reported as the error it is. |
| A-9 | `from_format_explain(...).result` for a quarter token (E210) | `{year, quarter, month}`. | `DateObject` with year and month; the quarter is in `Explain::matches`. | A `DateObject` has no quarter field (quirk 2). |
| A-10 | An unknown default zone (E172) | Stored as an invalid zone; every later DateTime is invalid. | `Settings::set_default_zone` and `SettingsOverride::zone` return `Err` and nothing is stored. | There is no invalid zone value. |
| A-11 | An ambiguous local time and the clock (E194) | The offset of "now" decides, through a cache that outlives a change of the clock. | The earlier instant by default; with `Disambiguation::LuxonCompat` the offset of "now", read on every call. | Determinism; no hidden cache. |

## 2026.11.0 additions (Islamic calendar, Indonesian)

Added before the first release, at the owner's request: the five Islamic output calendars, calendar tables per locale (which also closed the gaps of the Buddhist and Minguo calendars), and the locale `id`. Generated data comes from Node 22.23.5 (ICU 78.3, CLDR 48.0); nothing in `cargo build` or `cargo test` runs Node.

### What ICU does for each Islamic identifier, and what xtime does

Determined by experiment (`new Intl.DateTimeFormat("en-u-ca-…").resolvedOptions().calendar`, and the date of every day from 1800 to 2200) and from ICU's `islamcal.cpp` (release 78).

| Identifier | ICU 78 | xtime |
|---|---|---|
| `islamic-civil` (alias `islamicc`) | Resolves to itself. Tabular: 30-year cycle with 11 leap years, months of 30 and 29 days in turn; day 1 is Friday 16 July 622 Julian (19 July Gregorian). | `Calendar::IslamicCivil`: the same integer arithmetic. `islamicc` parses to it. |
| `islamic-tbla` | Resolves to itself. The same table with the Thursday epoch, 15 July 622 Julian: always one day ahead of `islamic-civil`. | `Calendar::IslamicTbla`. |
| `islamic-umalqura` | Resolves to itself. A table of month lengths for 1300 to 1600 AH (1882-11-12 to 2174-11-25); `islamic-civil` before and after it. The table meets the civil calendar exactly at both ends. | `Calendar::IslamicUmalqura`: the table is read back from ICU by `tools/localegen/umalqura.mjs` into `src/locale/umalqura.rs` (301 years, one 12-bit mask each; it equals the table in ICU's source), with the civil arithmetic outside it. |
| `islamic` | Resolves to itself. **Not** an alias of a tabular calendar: ICU's astronomical calendar. A month starts on the day after the last day whose "moon age" (moon longitude minus sun longitude, from the low-precision formulas of `CalendarAstronomer`) is negative at 00:00 UTC. It differs from `islamic-civil` on 86 % of the days from 1800 to 2200, and it drifts from the real moon far from the present (three months from the civil calendar at the end of the supported range). | `Calendar::Islamic`: ICU's computation in `f64`, step for step and in the same order of operations (`src/locale/islamic.rs`), so that it gives ICU's day also where ICU's formulas no longer describe the moon. |
| `islamic-rgsa` | Resolves to itself, and computes exactly like `islamic` (in ICU's source the class only changes the name; no day differs from 1800 to 2200). | `Calendar::IslamicRgsa`: the same function as `Islamic`. The two stay separate values because `resolvedLocaleOptions` and the tag keep the name that was asked for. |

For all five, ICU has one era (`AH`) and counts the years before the Hijra down through zero (`Shawwal 6, -23 AH`); xtime prints the same. The names and patterns are one set for the five (CLDR aliases them to `islamic`; the generator stops if a variant prints a preset in another shape).

Measured against ICU and Luxon (see the test files for the generators):

| Area | Vectors | Result |
|---|---|---|
| Conversion, every day of 1300 to 1600 AH and 40 days on either side (`tests/calendar_vectors/days.tsv`) | 106 746 days × (3 tabular calendars + 2 astronomical ones at 00:00, 12:00 and 23:59:59.999 UTC) = 960 714 dates | all equal |
| Conversion, sampled (`samples.tsv`): 1 601 days around the epoch, the limits ±8.64e15 ms, 2 400 random instants per calendar | 20 085 | all equal |
| Presets, token strings, parts, `Info.months` / `monthsFormat`, `monthShort` / `monthLong`, in 11 locales × 7 calendars, with and without a numbering system (`tests/calendar_vectors/format.tsv`, from Luxon 3.7.2) | 6 490 + 2 360 + 616 + 930 + 186 = 10 582 | all equal |
| `Interval#toLocaleString` in the seven calendars (same file) | 770 | 765 equal; 5 pinned (row C-7) |
| Option bags that are not presets (`tests/format_vectors/bags.tsv`, regenerated with `id` and the Islamic calendars) | 5 020, of which 1 578 with a calendar | all equal (the Buddhist and Minguo rows differed in 127 of 280 cases before) |
| Indonesian: presets, tokens, parts, relative times, `toHuman`, `Info`, macro expansion (`tests/locale_vectors/id.tsv`) | 871 | all equal |

### Public API added (nothing removed)

| # | Item | Notes |
|---|---|---|
| C-1 | `Calendar::{Islamic, IslamicCivil, IslamicTbla, IslamicUmalqura, IslamicRgsa}` | `Calendar` is `#[non_exhaustive]`. `FromStr` reads the BCP-47 names (and `islamicc`); a calendar tag with several subtags (`-u-ca-islamic-umalqura`) is now read whole. `"islamic".parse::<Calendar>()` was an `UnsupportedCalendar` error and is `Ok`. |
| C-2 | `impl Display for Calendar` | Writes the BCP-47 name. |
| C-3 | `CalendarData`, `CalendarTables`, the field `LocaleData::calendars` | What a locale writes differently in another calendar: month, weekday and era names, the preset patterns, the skeleton and range tables. The three tables of a calendar are packed strings (one entry per line, cells separated by tabs), not arrays of pairs like the Gregorian ones: with three calendar entries per locale the arrays cost about five times their text in headers and relocations (a release build with all locales grew by 1.9 MB with arrays and by 0.9 MB packed, the new locale `id` included; an English-only build by 0.1 MB). `CalendarTables` (`#[non_exhaustive]`, `Default`) has one optional entry for the Islamic calendars, one for Buddhist, one for Minguo. `LocaleData` is `#[non_exhaustive]`, so the new field breaks no caller. |
| C-4 | The locale `id` (also `id-ID`, and the old tag `in`) | Behind the `locales` feature, generated like the other eight. `Info::available_locales()` lists it. |
| C-5 | `PluralRule::OneIsOne` | The rule of Spanish: the value 1 is singular however it is written (`1,0 hora`). `es` moved to it from `OneOther`, for which a 1 written with fraction digits is plural (`1.0 hours`). Seen only through `HumanOptions::minimum_fraction_digits`. |
| C-6 | `LocaleData::{lists_or, lists_unit}` | List patterns of the `Intl.ListFormat` types `disjunction` and `unit`, for `HumanOptions::list_type`. |

### Behaviour

| # | Topic | Luxon | xtime | Why |
|---|---|---|---|---|
| C-7 | A range in an output calendar whose two ends are printed in full, in Russian | `formatRange` writes U+202F before `г.` (`82\u{202f}г. Minguo`). | The plain space of a single date. | The generic range joins two single dates; 5 of 770 sampled ranges. Pinned in `tests/format_differences.rs` (`calendar_ranges_in_full_keep_plain_spaces`). |
| C-8 | A calendar given both as an option and inside the locale tag (`locale: "fr-u-ca-islamic", outputCalendar: "buddhist"`) | The tag wins: Luxon appends the option to the tag as a second `ca` keyword, and ICU reads the first. | The option wins (deviation 26; the same choice as A-2 for numbering systems). | The option is the more specific request. The one visible exception is kept as in Luxon: `Info::months` and `Info::eras` default to the Gregorian calendar, and a calendar in the tag overrides that default. |
| C-9 | `from_format` with an output calendar | Uses the month names of the calendar and Gregorian numbers, which reads no real date. | Reads Gregorian dates only; the output calendar is carried to the result. | A parser for the other calendars is not part of Luxon either. |
| C-10 | The old Buddhist and Minguo behaviour (rows T-3 and T-7 above) | Era names and patterns from CLDR; Julian dates before 15 October 1582. | Now the same: each locale's own era names (`E. B.`, `RdC`, `仏暦`, `BROC`) and ICU's patterns for the calendar, and Julian dates before the change. The differences T-7 listed are gone. | The calendar tables made it cheap. |
| C-11 | Offset names in Indonesian (`GMT+07.00`) and the other gaps of offset names | CLDR text. | English forms, as for every locale (parity rows L103, L104, L276). | Unchanged. |
| C-12 | Registered locales and the size cap | Not applicable. | The cap of 65 536 bytes of text is counted once for the Gregorian tables and once for each entry of `LocaleData::calendars`. | A copy of a built-in locale, which now carries three calendar entries, must still register. |
| C-13 | The astronomical calendars and floating point | Not applicable. | `islamic` and `islamic-rgsa` use `f64` sine, cosine and arctangent of the platform's standard library. A month start changes only if a rounding difference flips the sign of the moon's age at a midnight, which needs the age to be within about 1e-13 degrees of zero; on Linux x86-64 every tested day equals ICU. The three tabular calendars are integer arithmetic. | ICU's own rule; there is no integer form of it. |

## Missing-items check

From `docs/research/missing-items-coverage.md` (the audit's 77 missing items re-run against xtime): six MISSING items and two BUG items. What was done about each.

### Public API added

| # | Item | Notes |
|---|---|---|
| M-2 | `DiffOptions::{locale, numbering_system, matrix}`; `DateTime::diff_now_with`; `Interval::to_duration_with` | Items 1.11 and 3.1. `diff` passes every duration option on, as Luxon does. A custom matrix spreads what is left below a day over the time units (Luxon: `Duration.fromMillis(rest, opts).shiftTo(…)`). A locale tag in the options that asks for an unsupported calendar is an error. |
| M-3 | `ListType`, `SignDisplay`, `HumanOptions::{list_type, minimum_fraction_digits, use_grouping, sign_display}` | Item 2.1. Verified on 1 862 calls against Luxon in all eleven locales (`tests/duration_human_options.rs`), all equal. Parity row L223 stays P: `notation`, `roundingMode`, significant digits and the other `Intl.NumberFormat` options are not offered. |
| M-4 | The `-u-fw-` keyword | Item 4.14. `en-US-u-fw-mon` starts the week on Monday, as `Intl.Locale#getWeekInfo`; explicit `WeekSettings` are not changed by it. Audit row E180 is now equal to Luxon. |
| M-5 | `TokenParser::units() -> Vec<ParserUnit<'_>>`, `ParserUnit` | Item 5.1. One entry per token: the token, the piece of the pattern that reads it, and the key of the value it sets (the key of `Explain::matches`). Luxon's entries hold a compiled `RegExp` and a deserializer function, which have no Rust counterpart; the pattern text stands for the first. |

### Differences that stay, now written down

| # | Topic | Luxon | xtime | Why |
|---|---|---|---|---|
| M-1 | Fractional milliseconds (item 1.1; audit rows E011 to E013) | The timestamp is a JavaScript number: `fromSeconds(1.0005)` is 1000.5 ms, and `plus({milliseconds: 0.5})` adds half a millisecond. Fields truncate. | The timestamp is an `i64` of whole milliseconds. `from_seconds(1.0005)` is 1000 ms; `plus` of 0.5 ms adds 0, of 1.5 ms adds 1, of −0.5 ms adds −1 (the sum is cut toward the earlier instant, as Luxon's fields are). `from_millis` takes an `i64`, so a fraction cannot be passed. | One exact representation for an instant: equality, ordering and hashing are those of an integer, and no arithmetic can produce a value that prints one way and compares another. Stated on `from_millis`, `from_seconds` and `plus`. |
| M-6 | The system zone before standard time (BUG 4.7; audit row E163) | `SystemZone#offset` is `Date#getTimezoneOffset`: whole minutes. For New York in 1800 that is −296, and a value of 1800 is 2 s apart from the same wall time in `America/New_York`. | The exact offset of the zone the system names: −296.033… minutes (`offset_seconds` −17 762), and the two values are the same instant. | Luxon's answer is a limit of the JavaScript `Date` API. Pinned in `audit_core_deviations_are_pinned` in a form that does not depend on the host's zone. |
| M-7 | An upper-case `-U-` in a locale tag (BUG 4.16) | Not read: Luxon looks for the text `-u-`, so `en-US-U-nu-arab` prints Latin digits. | Read: BCP-47 tags are not case-sensitive (`en-US-U-nu-arab` prints Arabic digits, and `EN-us-U-FW-MON` starts the week on Monday). | Luxon's answer is an accident of a case-sensitive search. Tested in `tests/missing_items.rs`. |
| M-8 | `set` with a fractional value (note of area 6) | `set({day: 1.5})` truncates to the 1st. | Cannot be written: the fields of `DateObject` are integers, for `set` as for `from_object` (row 25 covers `from_pairs`, where a fraction is `UnitOutOfRange`). The caller rounds, in the direction it wants. | Typed fields. |
| M-9 | `Duration::to_format` with 22 or more repeated letters (note of area 2) | Throws a `RangeError` (`minimumIntegerDigits` is capped at 21 in `Intl.NumberFormat`). | Pads to the width asked for, up to the format length cap. | Nothing may fail on a format string that is merely long. |
| M-10 | `ConversionMatrix::custom` with an inconsistent table (note of area 2) | Not checked. | An error (parity row L181). | Unchanged. |
