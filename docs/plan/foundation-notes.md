# Foundation notes for the wave 1–3 agents

What P0 left you, where things live, and the conventions to follow. Read `deviations.md` next to this file as well: a few signatures differ from the proposal.

## 1. State of the tree

- The crate builds, tests, documents and lints clean with and without default features. `bash tools/check.sh` runs everything.
- Every public item of proposal §5 exists with its final signature and a doc comment. `src/lib.rs` has every module and re-export; you should not need to touch it.
- Each source file starts with `// OWNER: <package>`. Edit only your own files. If you need a change in a P0 file, make the smallest possible change and list it in your report.
- Complete now: `error`, `unit`, `limits`, `math`, `isofmt`, `util/*`, `format/tokens`, `options`, `settings`, `zone/mod`, `zone/fixed`, `locale/mod`, `locale/numbering`, the English names in `locale/en`, the `Duration` value shell, the 22 `FormatOptions` presets, the two built-in conversion matrices.
- Everything else is a stub.

## 2. Stub conventions and how to count them

| Kind | Body | Marker |
|---|---|---|
| Fallible (`Result<T>`) | `crate::util::stub()` (returns `Err(InvalidArgument("not implemented"))`) | the call itself |
| Infallible | a harmless placeholder value | a `// STUB` comment line inside the body |
| Returns `Result<_, TzDataError>` | `Err(TzDataError::…)` | `// STUB` |

- Count: `bash tools/check.sh --no-cargo` prints `stub count: N`; add `--verbose` for the count per file. At hand-over from P0 it is 212 (65 calls + 147 marks). `tools/check.sh --release` fails while any stub is left.
- When you implement a function, delete the `// STUB` line. The count is the progress metric.
- Many "plain" methods are already real and only delegate to the `_with` form (`from_iso` → `from_iso_with`, `start_of` → `start_of_with`, `Display` → `to_iso`, `Add` → `plus`, …). Implement the `_with` form and the rest follows.
- `DateTime::placeholder()` and `Interval::placeholder()` are what infallible stubs return (1970-01-01T00:00Z, `en-US`). Delete them with your last stub.
- Stub files begin with `#![allow(dead_code, unused_variables)] // SKELETON: …`. Remove that line when the file is implemented, so the compiler checks your code. P0 files carry a few `#[allow(dead_code)] // SKELETON` markers on helpers that have no caller yet; remove the marker when you become the first caller (that is an accepted edit in a P0 file). `check.sh` reports how many `SKELETON` markers remain and fails on them with `--release`.
- Stubbed public items have no doc example (it could not pass). Add a runnable example when you implement the item (`#![deny(missing_docs)]` is on; the proposal asks for an example on every public item).

## 3. Rules the build enforces

`src/lib.rs` denies, outside test code: `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, slice and array indexing, string slicing, and the narrowing casts (`cast_possible_truncation`, `cast_sign_loss`, `cast_possible_wrap`). `tools/check.sh` runs clippy with warnings denied and greps for the same constructs plus `assert!` and direct `std::env` access.

Idioms that pass:

- Slices: `get(i)`, `get(a..b)`, `first()`, `split_at_checked`, iterators with `zip`/`enumerate`. Fixed arrays indexed by a `Unit`: `values.get(unit.index())`.
- Strings: cut only with `get(..idx)` at positions from `char_indices`, or use `util::ascii::truncate_chars`. Prefer the byte `Cursor` for ASCII grammars.
- Integers: `i64::from`, `u8::try_from(x).unwrap_or(..)`, `checked_*`, or `i128` with a final range check, or plain arithmetic with a one-line range proof comment. `as f64` from an integer is allowed (no narrowing lint).
- Float to integer: only `util::num::f64_to_i64_trunc` (rejects NaN, infinities and anything beyond ±9.0e15).
- Locks: `util::read_lock` / `util::write_lock` (poison-tolerant). Never hold a guard across a callback, a clock call, a zone call or I/O. Clone out and drop.
- Environment: only `util::env_var(name)` (caps the length, requires UTF-8), and only from `settings.rs`, `zone/system.rs`, `zone/db.rs`.
- Every text entry point checks its cap from `limits.rs` first and returns `Error::InputTooLong { len, max }` (or `Unparsable` where the proposal says so).
- Errors that repeat user input: build them with `Error::unsupported_zone`, `Error::unparsable`, `Error::invalid_unit`, or wrap the text in `error::echo` (120 characters, escaped).

If you want `clippy::arithmetic_side_effects` in your module (proposal T3 asks for it in `zone/tzif`, `zone/posix`, `parse/*`, `datetime/resolve`), add `#![deny(clippy::arithmetic_side_effects)]` at the top of the file.

## 4. Where the helpers are

| Need | Use |
|---|---|
| Settings snapshot for one public call | `let ctx = crate::settings::ctx();` once per entry point, then pass `&ctx` down. Internal functions never call `ctx()` themselves. |
| Current time | `ctx.now()` (clamped to ±`MAX_TS`; runs the user's clock, so hold no lock) |
| Default zone, locale, cutoff year, disambiguation, tz source | fields of `Ctx` |
| Options → zone | `opts.resolved_zone(&ctx)?` (`DateTimeOptions`); disambiguation: `opts.resolved_disambiguation(&ctx)` |
| Options → locale configuration | `LocaleConfig::from_options(&opts.loc, &ctx)?`; defaults only: `LocaleConfig::from_ctx(&ctx)`; Luxon `Locale#clone(alts)`: `loc.merged(&alts, &ctx)?` |
| Digits of the active numbering system | `loc.digits()`; parse a digit: `loc.numbering_system().digit_value(c)` |
| Week rules of a value | `loc.week_settings()` → `first_day()`, `minimal_days()`, `is_weekend(iso_weekday)` |
| Locale names | `loc.data().months.format.long`, `.weekdays.standalone.short`, `.meridiems`, `.eras` (`[short, long, narrow] × [BC, AD]`) |
| Calendar math | `crate::math`: `days_from_civil`, `civil_from_days`, `local_ms_from_raw` (Date.UTC rollover in `i128`), `local_ms_from_civil`, `civil_from_local_ms`, `day_of_week`, `ordinal`, `month_day_from_ordinal`, `gregorian_to_week`, `week_to_year_ordinal`, `weeks_in_week_year`, `days_in_month`, `validate_gregorian`/`_ordinal`/`_week`/`_time` (errors already carry Luxon's unit names) |
| ISO text pieces | `crate::isofmt`: `write_date`, `write_time` (with `TimeStyle`), `write_offset` (narrow, short, techie), `write_date_time` |
| Padded integers | `util::num::pad_int(out, value, width, &digits)` (Luxon `padStart`, sign-aware) |
| `Intl.NumberFormat`-like numbers | `util::num::format_decimal(out, v, min_int, max_frac, SignDisplay, &digits, decimal_sep)` |
| JavaScript `String(number)` | `util::num::js_number_to_string` |
| Luxon `roundTo` | `util::num::round_to(v, digits, Rounding)`; `Math.round`: `util::num::js_round` |
| Plain decimal without exponent (Duration ISO) | `util::num::js_to_fixed_trimmed` |
| Byte cursor for parsers | `util::cursor::Cursor`: `peek`, `peek_at`, `bump`, `eat`, `eat_any`, `eat_ignore_case`, `digits_exact`, `digits_range`, `take_while(max, pred)`, `pos`/`reset`, `rest`, `remaining`, `is_eof` |
| Format-string tokens | `crate::format::tokens::tokenize(fmt)` → `Vec<FormatToken { literal, val }>` (cap the format length first) |
| JS white space test | `util::ascii::is_js_whitespace`, `is_js_whitespace_only` |
| Zone from a specifier string | `crate::zone::parse_zone_spec(spec, &ctx)`; from any `impl ToZone`: `.to_zone()?` |
| Zone offset, validated | `zone.offset_checked(ts)?` (custom zones can return nonsense; this turns it into `InvalidZoneOffset`) |
| Local time → instants | `zone.resolve_local_checked(local_ms)?` → `LocalResolution::{Unique, Ambiguous, Gap}` |
| Zone variant | `zone.repr()` → `ZoneRepr::{Fixed, Iana, System, Custom}`; `as_fixed()`, `as_iana()` |
| Duration internals | `Duration::from_values(values, loc, accuracy, matrix)`, `d.values()` (`[Option<f64>; 9]` in `Unit::ALL` order), `d.loc()`, `d.matrix_handle()`, `d.matrix().ratio(bigger, smaller)` |
| DateTime internals | `dt.ts()`, `dt.civil()`, `dt.loc()`, `dt.local_ms()`, `dt.week_date(min_days, start_of_week)`, `dt.with_loc(loc)`; the private fields are visible inside `src/datetime/*` only |

Interfaces between packages (declared as stubs in their owners' files, use them by full path):

- WP2: `DateTime::from_ts`, `datetime::create::{ParsedFields, CreateParams, from_fields}`, `datetime::resolve::resolve_local`
- WP3: `duration::shift::casual_millis`
- WP4: `format::datetime::format_with_tokens`, `format::presets::{preset_pattern, macro_expansion}`, `format::locale_string::format_parts`
- WP5: `parse::iso::{parse_iso_date_time, parse_iso_interval_end}`, `parse::parse_data_to_date_time`, `parse::{rfc2822::parse_rfc2822, http::parse_http, sql::parse_sql}`
- WP1: `zone::iana::{TzInfo, LocalType, OffsetInfo, LocalResolutionSecs}`, `IanaZone::create_in(name, &TzSource)`, `zone::tzif::parse_tzif`, `zone::posix::{PosixTz, parse_posix_tz}`, `zone::db::{validate_zone_name, load_zone, list_zones, reset_cache}`, `zone::embedded::{TZDB_VERSION, find, names}`, `zone::system::detect_system_zone`
- WP7: `locale::en::{EN_US, EN_GB}`, `locale::data::builtin`, `locale::plural::plural_category`, `locale::week::week_settings_for_region`, `locale::calendar::{calendar_year, calendar_era_name}`, `zone::names::offset_name`

## 5. Writing a deterministic test

Unit tests (inside `src`): pin only what you need with a scope.

```rust
use crate::settings::{Settings, SettingsOverride};

#[test]
fn something() {
    let _guard = Settings::scoped(SettingsOverride::builtin().now(1_594_816_496_789).zone("utc").unwrap());
    // Settings::now(), the default zone and the locale are pinned for this thread.
}
```

Integration tests (in `tests/`):

```rust
#[macro_use]
mod common;

#[test]
fn new_york_case() {
    let _guard = common::fixed_ctx();   // now = 2020-07-15T12:34:56.789Z, America/New_York, en-US, TzSource::Embedded
    tz_or_skip!();                      // returns early when no IANA data is available
    // …
}
```

- `common::fixed_ctx()` falls back to UTC as the default zone when New York cannot be loaded (before WP1 lands, or without `embedded-tzdb`). `common::fixed_ctx_utc()` pins UTC on purpose.
- Keep the guard alive for the whole test (`let _guard`, not `let _`).
- Never call the process-wide setters (`Settings::set_*`, `Settings::reset`) from a test: tests run in parallel and share the process. Scopes are per thread. A zone is resolved when the override is built, with the tz source set earlier on the same override: write `.tz_source(..)` before `.zone(..)`.
- `SettingsOverride::builtin()` pins everything to the built-in defaults first; `SettingsOverride::new()` overrides only what you set.
- Property tests: `common::Rng::from_env()` (SplitMix64; seed from `XTIME_TEST_SEED`), `common::iters()` (20 000, or `XTIME_TEST_ITERS`). Put the seed and the iteration in every failure message.
- Assertions: `common::assert_invalid(result, reason, explanation)` checks Luxon's exact strings; `common::assert_err_kind`; `common::assert_close`.
- `xtime::__internal` (hidden) exposes the calendar functions, `tokenize` and `js_number_to_string` to integration tests.

## 6. Things that may surprise you

1. **The system zone is UTC until WP1 lands.** `SystemZone` delegates to `zone::system::detect_system_zone`, whose stub returns UTC. The default zone is the system zone, so everything behaves as UTC by default.
2. **`IanaZone::create` fails until WP1 lands** (`InvalidArgument("not implemented")`, later `UnsupportedZone`). Wave 1 tests should use fixed zones, or custom zones built on `Zone` (see the `Step` test zone in `src/zone/mod.rs` for a DST-like zone with one transition).
3. **`Zone::resolve_local` has a generic default** that probes offsets around the local time (at most six calls). It is exact for one transition within ±24 hours. `IanaZone` should override it with the table search (`TzInfo::resolve_local`); `SystemZone` already forwards to the detected zone.
4. **The default locale is "not specified".** `ctx.default_locale` is `None` unless a setting or scope sets it; `LocaleConfig::specified` is then `false` and the data is `en-US`. This mirrors Luxon's `specifiedLocale` and matters for `Locale#clone` semantics (`LocaleConfig::merged`).
5. **`Locale::tag()` is the tag that was asked for**, `Locale::data().tag` the data that serves it (`en-AU` → `en-US` data). `LocaleConfig::equals` compares the requested tags as strings, like Luxon.
6. **`en-US` data is partial.** Names, meridiems, eras, week settings and separators are real. `patterns`, `relative`, `units` and `lists` are empty placeholders (`PresetPatterns::EMPTY`, …) until WP7. `locale::week::week_settings_for_region` knows only `US`.
7. **`LocaleData` is `#[non_exhaustive]`** with public fields. Outside the crate it can only be built by cloning an existing locale and changing fields; inside the crate struct literals work.
8. **`Duration` values are `[Option<f64>; 9]`**: `None` is "unit not given", which is different from `Some(0.0)` (`has`, `to_object`, `to_human` depend on it). Keep every value finite; `from_values` trusts its caller.
9. **`write_offset` narrow style does not pad minutes** (`+5:7`), exactly like Luxon's `formatOffset`.
10. **`math` never panics but clamps.** Passing a year beyond ±400 000 or a day number beyond ±147 000 000 gives a clamped answer. Check ranges first (`local_ms_from_raw` returns `None` for you).
11. **`week_to_year_ordinal` can return an out-of-range ordinal for unvalidated input**; feed `(year, 1, ordinal)` to `local_ms_from_raw` to get Luxon's rollover.
12. **Offsets are seconds inside, minutes in the public API.** `Zone::offset_seconds` is the primitive; `Zone::offset` is Luxon's fractional minutes.
13. **Doc tests run.** An example on a stubbed function fails `cargo test`; use explicit zones or a `Settings::scoped` guard in examples, and mark examples that write process settings `no_run`.
14. **Clippy warnings and formatting differences fail `tools/check.sh`.** The tree is formatted with `cargo fmt` (default settings). Run `cargo fmt` and `cargo clippy --all-targets` before you report; because the whole tree is already formatted, `cargo fmt` will only touch the files you changed.
15. **`TZDB_VERSION`** comes from `zone::embedded::TZDB_VERSION`. WP1 changes that constant (behind `#[cfg(feature = "embedded-tzdb")]`) when the blob exists; `src/zone/data/` does not exist yet.
16. **`Explain::specific_offset` is documented in minutes**, while `ParsedFields::specific_offset` is in seconds. WP5 owns `Explain` and may settle this differently; say so in the report if you do.
