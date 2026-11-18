# Deviations from the proposal (recorded by P0 Foundation)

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
| 21 | `FixedOffsetZone::instance` out of range | `Error::InvalidZoneOffset { zone: "UTC", .. }`. `parse_specifier` returns `None` for forms whose total exceeds ±99:59 (`UTC+99:99`), which then fail as unknown IANA names. |
| 22 | `FixedOffsetZone::iana_name` (quirk 24) | `Etc/GMT∓h` only for the whole-hour offsets the IANA database really has (−12 … +14 hours); every other offset uses the numeric form `+05:30`, `+15:00`. The proposal said "whole hours keep `Etc/GMT-3`" without a range. |
| 23 | `Error` display of `UnsupportedZone` | `explanation()` is Luxon's exact string; `Display` appends the `TzDataError` in parentheses when there is one. |
| 24 | Error echo | `error::echo` truncates to 120 characters and escapes with `escape_debug`, except `"` and `'`, which are kept so that Luxon's messages are unchanged for ordinary input. |
| 25 | `DateObject::from_pairs` | Non-integer and out-of-`i64` values give `UnitOutOfRange` with Luxon's unit name (as Luxon reports `day: 1.5`); NaN and infinities give `InvalidArgument("Invalid unit value …")`; `quarter` gives `InvalidUnit` (quirk 2). |
| 26 | Locale tags | The grammar is strict BCP-47 with `-` only (`en_US` is rejected). A malformed or over-long tag resolves to `en-US` and `Locale::tag()` reports `en-US` (it cannot safely echo arbitrary text). An unknown `-u-nu-` value is ignored. An unsupported `-u-ca-` value makes `LocaleConfig::from_options` return `UnsupportedCalendar` unless an explicit calendar overrides it; `LocaleConfig::from_ctx` (infallible) ignores it. |
| 27 | `LocaleConfig::week_settings` | Explicit settings, else the region table for the tag's region, else the locale data's `week`. Until WP7 fills `locale/week.rs`, only region `US` is known. |
| 28 | `Duration: PartialEq` | Compares values only (missing = 0). Locale and accuracy are ignored; `Duration::equals` (WP3) is Luxon's check. |
| 29 | `ConversionMatrix` | P0 wrote the casual and longterm tables and `ratio` (the shell needs the constants); the products are computed with Luxon's operations in Luxon's order. Two values differ from the rounded figures in the research table because of binary floating point, exactly as in JavaScript: months→weeks is `4.3481250000000005` and years→milliseconds is `31556951999.999996`. WP3 should confirm against the oracle. |
| 30 | `FormatOptions` presets | The 22 constants are filled in by P0 in `format/presets.rs` (plain data from R§1.4). |
| 31 | `js_to_fixed_trimmed` | Always plain decimal (quirk 8), with an exact emulation of `toFixed(20)` including ties away from zero. |
| 32 | Probing window of `Zone::resolve_local` | 24 hours on either side; exact for zones with at most one transition in that window and offsets up to 24 hours. Table-backed zones override the method. |
| 33 | `TZDB_VERSION` | `zone::embedded::TZDB_VERSION`, currently `None`. WP1 sets it with the blob; `lib.rs` does not change. |
| 34 | Doc examples | Implemented items have runnable examples. Stubbed items have a doc comment without an example (it could not pass); each owner adds the example with the implementation. Examples that write process-wide settings are `no_run`. |
| 35 | Lints | The set of proposal §10.2 is in `lib.rs`. `clippy::arithmetic_side_effects` is not yet denied in `math.rs`: the arithmetic there is unchecked with range proofs in comments, as rule 3 allows. One `#[allow(clippy::cast_possible_truncation)]` exists, in `util::num::f64_to_i64_trunc` (the single float-to-int helper). |
| 36 | Package licence | `Cargo.toml` says `GPL-3.0-only`, matching the `LICENSE` file in the repository. |
