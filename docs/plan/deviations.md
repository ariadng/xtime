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
| 21 | `FixedOffsetZone::instance` out of range | `Error::InvalidZoneOffset { zone: "UTC", .. }`. `parse_specifier` returns `None` for minutes above 59 (`UTC+5:99`, `UTC+99:99`), which then fail as unknown IANA names. See the security table below, row S-5. |
| 22 | `FixedOffsetZone::iana_name` (quirk 24) | `Etc/GMT∓h` only for the whole-hour offsets the IANA database really has (−12 … +14 hours); every other offset uses the numeric form `+05:30`, `+15:00`. The proposal said "whole hours keep `Etc/GMT-3`" without a range. |
| 23 | `Error` display of `UnsupportedZone` | `explanation()` is Luxon's exact string; `Display` appends the `TzDataError` in parentheses when there is one. |
| 24 | Error echo | `error::echo` truncates to 120 characters and escapes with `escape_debug`, except `'`, which is kept so that Luxon's messages are unchanged for ordinary input. The double quote is escaped (security table, row S-9). |
| 25 | `DateObject::from_pairs` | Non-integer and out-of-`i64` values give `UnitOutOfRange` with Luxon's unit name (as Luxon reports `day: 1.5`); NaN and infinities give `InvalidArgument("Invalid unit value …")`; `quarter` gives `InvalidUnit` (quirk 2). |
| 26 | Locale tags | The grammar is strict BCP-47 with `-` only (`en_US` is rejected). A malformed or over-long tag resolves to `en-US` and `Locale::tag()` reports `en-US` (it cannot safely echo arbitrary text). An unknown `-u-nu-` value is ignored. An unsupported `-u-ca-` value in a per-call locale option makes `LocaleConfig::from_options` return `UnsupportedCalendar` unless an explicit calendar overrides it; in a *default* locale it is removed when the default is set (security table, row S-12). |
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

xtime follows moment/luxon master at commit `f427515` ("Rewrite Duration#shiftTo and normalize…"). That commit is later than the published 3.7.2 release (tag commit `4262a38`, what npm installs) and is unreleased; both report `VERSION = "3.7.2"`. Every "matches Luxon" statement in the code, the tests and `docs/parity.md` means that commit. The test vectors (`tests/*_vectors/`, the tables in `tests/duration_*.rs`) are its answers, and the generators name it in their headers.

The differences a user sees when comparing with `npm i luxon@3.7.2` (xtime equals master in every row):

| # | Call | Published 3.7.2 | Master `f427515` and xtime |
|---|---|---|---|
| M-1 | `{weeks: 66}.shiftTo("years", "seconds")` | `{years: 1, seconds: 8380800}` | `{years: 1, seconds: 8467200}` |
| M-2 | `{minutes: 1, seconds: -0.5}.normalize()` | `{minutes: 0, seconds: 59.5}` | `{minutes: 1, seconds: -0.5}` |
| M-3 | `{days: 1.1}.shiftTo("days", "hours")` | `hours: 2.4000000000000004` | `hours: 2.400000000000002` |
| M-4 | `{quarters: 2, months: 1}.toHuman()` | throws `RangeError` (unit `quarter`) | `"7 months"` |
| M-5 | `{hours: 1e-7}.toISO()` | `PT1e-7H` | `PT0.0000001H` |
| M-6 | `{hours: 0, minutes: -30}.toFormat("h:mm", {signMode: "negativeLargestOnly"})` | `0:30` | `-0:30` |
| M-7 | `Interval.fromISO("2007-12-14T13:30/15:30")` | the end is today at 15:30 | the end is 2007-12-14T15:30 |
| M-8 | empty interval with a Paris start and a UTC end, `hasSame("hours")` | `true` | `false` |

Measured by the review on random input: `shift_to` differs from the release in 35 % of cases (half of them in more than the last digit), `normalize` in 20 %, `shift_to_all` and `rescale` in about 56 %, `as_unit` in 3.5 % (last digit), `to_format` in 12 %, `Interval::to_duration` in 1 %. The full list of nineteen differences (D1–D19: also basic-format ISO offsets, `reconfigure` with week settings, the 12-hour check of `from_format`, canonical IANA names, the `UT` zone, `wasHole`) is in `docs/research/luxon-research-audit.md`, section 1; `docs/parity.md` marks the 39 affected rows and scores them (95.0 % against the published release on the nominal weights, 89.1 % together with the strict weights), and `tests/parity_published.rs` asserts each difference.

### Behaviour

| # | Topic | Before | Now |
|---|---|---|---|
| R-1 | `Rounding::Round` in `to_relative` (finding 1) | `js_round(-0.3)` was `+0`: a small past difference with an explicit unit printed `in 0 days`. | Negative zero is kept, as in `Math.round`: `0 days ago`. |
| R-2 | Week data of a registered locale (finding 2) | Ignored when the tag had a region; the region table decided. | Used when the tag asked for is exactly the registered tag (`tlh-QO`). A tag served by fallback (`tlh-US` by `tlh`) still takes its week data from the region. |
| R-3 | Option bags that are not presets (finding 3) | Fitted to the closest preset pattern. 48.5 % of 20 000 random bags printed what Luxon prints. | `LocaleData::date_skeletons` and `time_skeletons`, generated from `Intl` for the built-in locales, hold the pattern of every field combination `Intl` answers plainly; the best fit is the fallback (registered locales without tables). 100 % of the same 20 000 bags match; 94.9 % of a list of common bags that includes the Buddhist and Minguo calendars (79.9 % before). |
| R-4 | Best fit, where it still applies | `{day: numeric}` kept the padding of the pattern (`06`); a lone weekday used the format form; an added weekday was followed by `", "`; a narrow month used the long pattern and join. | A numeric day is padded only next to a numeric month; a lone weekday is standalone; the separator after an added weekday is the locale's (`date_med_with_weekday`); a narrow month uses the medium pattern and the short date-time join (what ICU does: French `6 A 2014 13:07`). |
| R-5 | Year 0 (finding 4) | `{year, era}` printed `1 AD`; `G` printed `AD` in every locale. | `1 BC` in `to_locale_string`, and `BC` for the `G` tokens of every locale Luxon formats through `Intl`. Only Luxon's English fast path (`en`/`en-US`, Latin digits, Gregorian) keeps `AD`, as Luxon does. |
| R-6 | A value whose locale tag names an unsupported calendar (finding 5) | `to_format_with`, `to_relative_with`, `reconfigure` with any override failed with `UnsupportedCalendar`. | The stored tag is not validated again (its calendar keyword was already ignored when the value was made). A tag passed in the call itself is still checked. |
| R-7 | Era of the Buddhist and Minguo calendars (finding 6) | Always directly after the year: `2557 BE年8月6日`, `2473 BE г.`. | Where the locale puts an era (its Gregorian pattern with an era): `BE2557年8月6日`, `2557 г. BE`. Still different from Luxon: the era names are English, ICU's own patterns for these calendars differ in a few locales (German and Italian numeric dates are not padded there, Dutch uses `-`), and before 1582-10-15 ICU's two calendars are Julian while xtime is proleptic Gregorian. Pinned in `tests/format_differences.rs`. |
| R-8 | Digits of a zone name in `to_locale_string` (finding 7) | ASCII (`GMT-11` with `deva`). | The numbering system (`GMT-११`). `to_format` is unchanged (Luxon's plain name). |
| R-9 | Empty preset patterns of a registered locale (finding 8) | An empty `date_short` or `time_simple` switched the whole locale to en-US patterns; any other empty slot silently used a neighbouring slot (seconds or the short month were lost). | Each empty slot uses the en-US pattern of the same slot. Decision: fall back per slot instead of rejecting at registration, so that partial data keeps working. |
| R-10 | `LocaleData::hour_cycle` (finding 9) | Undocumented, read by nothing. | Documented as informational: the clock is the one the patterns are written in. Not made effective, because the patterns already decide it and a second switch could contradict them. |
| R-11 | Language-specific code (finding 10) | The words for ±2 days, the Spanish `(zone)` join and the Japanese `H時mm分ss秒` pattern were chosen by the language of the data's tag, also for registered locales. | Data: `LocaleData::two_day_words` and `time_skeletons`. A registered `de-AT` or `es-MX` has what its data has. |
| R-12 | `to_locale_string` and U+202F | The Spanish day periods (`a.<U+202F>m.`) were printed as stored. | `to_locale_string` and the macro tokens print a plain space there, as `Intl.DateTimeFormat#format` does in V8; `to_format("a")` and `to_locale_parts` keep the stored text. |
| R-13 | Locale tags (finding 12) | `zh-yue` and `zh-cmn-Hans` were malformed (the whole tag became `en-US`); `Locale::register` accepted `tlh-ZZ-u-nu-arab` and ignored the extension. | Up to three extended-language subtags are accepted. `Locale::register` refuses a tag with an extension. |
| R-14 | `Interval::to_locale_string` (duration review, finding 4) | A small model of `formatRange`: 64.3 % of 6 000 random ranges over 16 presets and ten locales matched `Intl`. | `LocaleData::range_patterns`, generated from `formatRange`: 96.8 %. en-GB `17:00–19:00`, de `17:00–19:00 Uhr`, `Nov 7 – 9, 2022`, `07.–08.11.2022`. The rest are long zone names. |
| R-15 | Long offset names (zones review, finding 3) | Table keyed on zone and offset; the docs said zone and DST flag. 91.5 % of 47 652 samples (every zone, January and July of 1970–2026) matched ICU. | Keyed on zone, offset and daylight-saving flag: 96.1 %, and 99.3 % for 2024. The rest are metazones renamed without a change of offset or flag; a table keyed on periods would be needed for those. |
| R-16 | `Duration::reconfigure` with a locale tag that names an unsupported calendar (finding 6) | Dropped the whole option bag, a valid numbering system included. | Applies everything that is valid: the tag without the calendar keyword, the numbering system, the accuracy and the matrix. |
| R-17 | Plus sign in the `arab` numbering system (finding 7) | `U+061C +` in every locale. | The locale's (`LocaleData::arab_signs`): French writes `U+200F +`. |
| R-18 | `Info::months_format` numeric widths for registered locales | Padding chosen by language (`fr`, `it`, `pt`, `ru` → 2, `es` → 1). | Read from the locale's own patterns. |

### Documented, not changed

| # | Topic | Note |
|---|---|---|
| R-19 | Key order of duration units (finding 3) | Luxon sums in the caller's key order; a `Duration` starts from the canonical order. `{days: -68, weeks: -68}` as years is `-1.4939936775553215` in Luxon and `…213` here. About 1 % of random `as_unit` and `shift_to` calls with shuffled keys differ in the last digit. "Bit-identical" in the docs now says "for units given in canonical order". |
| R-20 | Sign after `shift_to` and `normalize` (finding 2) | An opposite-sign remainder smaller than one unit is kept (`{minutes: 1, seconds: -0.5}`), as on Luxon master. The docs no longer say that every unit gets the sign of the whole. |
| R-21 | Pieces of `split_by` and `divide_equally` (finding 5) | Boundaries are whole milliseconds; a step under 1 ms is an error. Luxon keeps fractional milliseconds: about 28 % of random `divideEqually` cases differ by the cut. |
| R-22 | `Duration::to_iso_time_with` with a precision that is not a time or date unit | `None`; Luxon ignores the precision and prints `01:00:00.000`. |
| R-23 | `impl Add` and `impl Sub` for `Duration` | Kept, with `Output = Result<Duration>`; a chain needs `?` between steps. Documented with a `try_fold` example. |
| R-24 | `ConversionMatrix::custom` | The derivation through the smallest intermediate unit is documented with its consequences (years to months 13 leaves years to days at 364; weeks to days 5 makes a month 20 days). |
| R-25 | Open: plural of huge values, last digit above 15 significant digits (finding 7) | For 1e19 and above ICU picks the plural form from an overflowed operand (French `…an`); xtime applies the rule. The review's four-in-4 000 last-digit differences for values around 1e13 to 1e16 were not reproduced with the number helper alone (800 000 comparisons against `Intl.NumberFormat` agree), so the cause is in how the value is produced; open. |
| R-26 | Open: `zh-Hant` week data | A built-in served by fallback with a script and no region would use the language's likely region. No such locale is built in. |

### Public API added (nothing removed or changed)

| Item | Purpose |
|---|---|
| `LocaleData::date_skeletons`, `time_skeletons: Cow<'static, [(Cow<str>, Cow<str>)]>` | Patterns for option bags that are not presets (R-3). |
| `LocaleData::range_patterns: Cow<'static, [(Cow<str>, [Cow<str>; 3])]>` | Range patterns (R-14). |
| `LocaleData::two_day_words: [[Option<Cow<str>>; 2]; 3]` | Words for ±2 days (R-11). |
| `LocaleData::arab_signs: [Cow<str>; 2]` | Minus and plus sign of the `arab` system (R-17). |
| `FormatOptions::new()` and the `const fn` builders `weekday`, `era`, `year`, `month`, `day`, `hour`, `minute`, `second`, `time_zone_name`, `hour_cycle`, `hour12` | `FormatOptions` is `#[non_exhaustive]`; a bag can now be built in one expression and in a `const`. |
| `DurationFormatOptions::new()`, `floor`, `sign_mode` (`const fn`) | The builder style of the other option types; the struct literal still works. |
| `Iterator::size_hint` for `SplitBy` | At least one more piece, at most one per remaining millisecond (or the parts left). |

`LocaleData` is `#[non_exhaustive]`, so the new fields break no caller: a registered locale is made by cloning a built-in one and inherits its tables. A clone that changes `patterns` should also clear or edit the tables, because a listed skeleton wins over `patterns` (the 22 presets themselves are not listed, except the long-zone times of Spanish and Japanese).
