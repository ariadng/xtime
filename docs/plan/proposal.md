# xtime — architecture and implementation proposal

Status: proposal for the orchestrator. Target: `xtime` 2026.11.0, a std-only Rust library with more than 90% feature parity with Luxon 3.7.2.
Input: `docs/research/luxon-research.md` (inventory L001–L422, sections §2–§10 referenced below as "R§n").

Facts checked on the build machine while writing this (they shape several decisions):

| Fact | Value |
|---|---|
| Toolchain | rustc/cargo 1.97.0 |
| System tzdata | `/usr/share/zoneinfo`, version 2026e, 499 zone names, 447 distinct TZif files, all TZif v2 or v3, "fat" format, at most 310 transitions per zone |
| Size of all distinct TZif v2+ blocks (v1 block stripped) | 295 KB |
| `/etc/localtime` | symlink to `/usr/share/zoneinfo/Etc/UTC`; `TZ` unset |
| Node | `/opt/node22/bin/node` with full ICU 78.3 (usable as a *development-time* data generator and oracle; never a build or runtime dependency) |

## Contents

- 0. Decisions at a glance
- 1. Goals and non-goals
- 2. Parity strategy
- 3. Architecture
- 4. Developer experience rules
- 5. Public API sketch
- 6. Module layout, phase 0 and work packages
- 7. Algorithms
- 8. Edge cases and quirk decisions
- 9. Testing strategy (no dev-dependencies)
- 10. Threat model and security checklist
- 11. Versioning and release
- 12. Risks and open decisions (with the call made)

---

## 0. Decisions at a glance

| Topic | Decision |
|---|---|
| Dependencies | None. `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` are all empty and there is no `build.rs`. `Cargo.lock` contains one package. |
| Error model | `Result<T, Error>` everywhere. No "invalid object" values. `Error` is a rich enum whose `reason()` returns Luxon's exact invalid-reason strings. No panics in the public API. |
| Instant | `i64` epoch milliseconds, always within ±8 640 000 000 000 000. |
| Offsets | `i32` seconds internally (exact LMT), exposed as minutes the way Luxon prints them. |
| Duration values | nine `Option<f64>` slots (Luxon uses f64; needed for bit-identical `diff`/`shiftTo` results). |
| Time zones | Hardened TZif v1–v4 reader plus POSIX TZ footer evaluator. Two data sources behind one parser: the system zoneinfo directory, and an embedded snapshot (`include_bytes!` of a 0.3 MB checked-in blob generated from system tzdata 2026e; cargo feature `embedded-tzdb`, on by default). Default lookup: system first, embedded fallback. Hermetic mode (`TzSource::Embedded`) never touches the filesystem or environment. |
| System zone | `TZ` env, then `/etc/localtime` symlink, then `/etc/timezone`, then the bytes of `/etc/localtime`, then UTC. Windows: `TZ` or UTC (registry access needs FFI, which is forbidden). |
| Locale | Complete built-in `en-US` and `en-GB`; eight more generated built-ins (`de fr es it pt-BR nl ru ja`) behind feature `locales` (on by default); public `LocaleData` struct plus `Locale::register` for user locales. Default locale is `en-US`, not the host locale (opt-in env detection). |
| Global `Settings` | Three layers, all safe: a process-global `RwLock` default, a thread-local scoped override (`Settings::scoped`, RAII guard), and built-in defaults. One immutable snapshot is taken per public call. |
| DST overlap | Deterministic. Creation and parsing pick the **earlier** instant; gaps move **forward** (same as Luxon). `Disambiguation::{Earlier, Later, Reject, LuxonCompat}` is selectable per call and as a setting. `set`/`plus`/`startOf` keep Luxon's "prefer the current offset" rule, which is already deterministic. |
| Equality | `Eq`/`Ord`/`Hash` on `DateTime` compare the instant only. Luxon's stricter `equals` is the method `equals()`. |
| Operators | `DateTime + Duration` yields `Result<DateTime, Error>` (no panic on overflow). `DateTime - DateTime` yields `Duration`. |
| Versioning | CalVer `YYYY.M.PATCH`, first release `2026.11.0`. |
| Projected parity | 98.2% nominal, 94.2% conservative, 92.3% under the strictest reading (section 2.4). |
| Work split | Phase 0 foundation (serial), then eight work packages with disjoint file ownership (section 6). |

---

## 1. Goals and non-goals

### 1.1 Goals

1. More than 90% of the 422 inventory items, measured by a machine-checked matrix (section 9.7).
2. Zero dependencies of any kind. xtime supplies its own time zone data, locale data, clock and system zone detection.
3. Security first: `#![forbid(unsafe_code)]`, every integer step checked or proven in range, hand-written linear-time parsers with input caps, a hostile-input-proof TZif reader, no panics on any input.
4. A Rust-idiomatic API in which every Luxon concept has one obvious counterpart with the same name in snake_case.
5. Deterministic results: the same input gives the same output on every machine unless the caller opts into host-dependent data (system tzdata, system zone, env locale).
6. Work that can be done by several agents in parallel without file conflicts.

### 1.2 Non-goals

- Full CLDR. Locale coverage is data-driven and extensible but only ten locales ship.
- Non-Gregorian output calendars beyond the year-offset ones (`buddhist`, `roc`). `islamic`, `hebrew`, `persian`, `japanese` and others are not planned.
- CLDR metazone names for every zone and locale. Offset names come from tzdata abbreviations plus a small English long-name table.
- Leap-second-aware arithmetic (Luxon has none).
- Sub-millisecond precision (Luxon has none).
- `no_std`. The crate needs `std` for the clock, files, locks and `Arc`.
- Windows system zone detection and Android's bundled tzdata format. Both platforms work through the embedded database.
- Luxon's deprecated aliases (`fromString`, `fromStringExplain`, `IANAZone.isValidSpecifier`).
- Bug-compatible reproduction of quirks that are unsafe or plainly wrong (section 8.2 lists each call).

---

## 2. Parity strategy

### 2.1 Status vocabulary and scoring

| Code | Meaning | Nominal | Conservative | Strict |
|---|---|---|---|---|
| F | Full: same observable behaviour as Luxon for every input that does not depend on host ICU | 1 | 1 | 1 |
| A | Adapted: the JS-specific shape is replaced by its natural Rust form with the same capability (for example JS `Date` becomes `SystemTime`, thrown errors become `Err`) | 1 | 1 | 1 |
| V | Adapted, validity model: Luxon's invalid-object surface (`isValid`, `invalidReason`, NaN getters) is replaced by `Result`. The reason and explanation strings are preserved on `Error` | 1 | 1 | 0.5 |
| D | Data-limited: the API is complete and exact for built-in and registered locales; other locales fall back to `en-US` | 1 | 0.5 | 0.5 |
| P | Partial: part of the behaviour is missing or approximated even for `en-US` | 0.5 | 0.5 | 0.5 |
| N | Not planned | 0 | 0 | 0 |

### 2.2 Mapping table (every inventory ID)

`_with` variants take an options struct; they are listed once.

| IDs | Luxon | xtime | Status |
|---|---|---|---|
| L001 | `VERSION` | `xtime::VERSION` ("2026.11.0"), `xtime::LUXON_PARITY_VERSION` ("3.7.2"), `xtime::TZDB_VERSION` | F |
| L002–L006 | classes | `DateTime`, `Duration`, `Interval`, `Info`, `Settings` | F |
| L007 | `Zone` base class | `trait Zone` (object-safe, user-implementable) and handle `TimeZone` | F |
| L008, L009, L011 | zone classes | `FixedOffsetZone`, `IanaZone`, `SystemZone` | F |
| L010 | `InvalidZone` export | `Error::UnsupportedZone` | A |
| L012, L013 | `now()`, `local()` | `DateTime::now()` | F, A |
| L014–L017 | `local(...)`, `utc(...)` | `DateTime::local(y,m,d,h,mi,s,ms)`, `local_ymd`, `utc(...)`, `utc_ymd`, `utc_now()`, `local_with(.., &DateTimeOptions)` | F |
| L018 | `fromJSDate` | `DateTime::from_system_time`, `TryFrom<SystemTime>` | A |
| L019, L020 | `fromMillis`, `fromSeconds` | `from_millis(i64)`, `from_seconds(f64)` | F |
| L021–L028 | `fromObject` and its rules | `DateTime::from_object(DateObject)`, `DateObject::from_pairs(&[(&str, f64)])` for the dynamic/normalizing path | F |
| L029–L033 | string constructors | `from_iso`, `from_rfc2822`, `from_http`, `from_sql`, `from_format` | F |
| L034, L036 | deprecated aliases | none | N |
| L035 | `fromFormatExplain` | `DateTime::from_format_explain -> Explain` | F |
| L037, L038 | `buildFormatParser`, `fromFormatParser` | `TokenParser::new`, `DateTime::from_format_parser` | F |
| L039 | `DateTime.invalid` | `Error::custom(reason, explanation)` | V |
| L040–L043 | parse options | `DateTimeOptions::{zone, set_zone, locale, numbering_system, output_calendar, week_settings}` | F |
| L044 | `isDateTime` | the type system | A |
| L045, L046 | `min`, `max` | `DateTime::min(&[DateTime]) -> Option<&DateTime>`, `max`, plus `Ord` | F |
| L047, L048 | `parseFormatForOpts`, `expandFormat` | `DateTime::parse_format_for_opts`, `DateTime::expand_format` | D |
| L049 | `resetCache` | `DateTime::reset_cache()` (clears zone caches; there is no offset-guess cache) | A |
| L050–L071 | 22 presets | `FormatOptions::DATE_SHORT` … `DATETIME_HUGE_WITH_SECONDS` (associated consts) | F |
| L072 | `get(unit)` | `get(DateField) -> i64` | F |
| L073–L075 | validity getters | `Result`; `Error::reason()`, `Error::explanation()` | V |
| L076–L097 | config and numeric getters | `locale()`, `numbering_system()`, `output_calendar()`, `zone()`, `zone_name()`, `was_hole()`, `year()` … `ordinal()` | F |
| L098–L101 | localized names | `month_short()`, `month_long()`, `weekday_short()`, `weekday_long()` | D |
| L102 | `offset` | `offset() -> i32` minutes, `offset_seconds() -> i32` | F |
| L103, L104 | offset names | `offset_name_short()`, `offset_name_long()` | P |
| L105–L112 | DST, leap, lengths | `is_offset_fixed()`, `is_in_dst()`, `get_possible_offsets()`, `is_in_leap_year()`, `days_in_month()`, `days_in_year()`, `weeks_in_week_year()`, `weeks_in_local_week_year()` | F |
| L113 | `resolvedLocaleOptions` | `resolved_locale_options()` | F |
| L114 | NaN getters on invalid | not representable | V |
| L115–L122 | zone and config transforms | `to_utc()`, `to_utc_offset(min)`, `to_local()`, `set_zone(z)`, `set_zone_keep_local(z)`, `reconfigure(..)`, `set_locale(..)` | F |
| L123–L127 | `set` | `set(DateObject)` (Luxon rollover semantics), `set_checked` (validating) | F |
| L128–L133 | `plus`, `minus` | `plus(impl IntoDuration)`, `minus(..)`, `+`, `-` | F |
| L134–L136 | `startOf`, `endOf` | `start_of(Unit)`, `end_of(Unit)`, `_with(.., use_locale_weeks)` | F |
| L137, L138 | `toFormat` | `to_format(fmt)`, `to_format_with` | F |
| L139 | `toLocaleString` | `to_locale_string(FormatOptions)` | P |
| L140 | `toLocaleParts` | `to_locale_parts(FormatOptions) -> Vec<FormatPart>` | D |
| L141–L151 | ISO output and options | `to_iso()`, `to_iso_with(&IsoOptions)`, `to_iso_date`, `to_iso_week_date`, `to_iso_time` | F |
| L152–L156 | RFC 2822, HTTP, SQL | `to_rfc2822()`, `to_http()`, `to_sql_date()`, `to_sql_time()`, `to_sql()` with `SqlOptions` | F |
| L157, L158 | `toString`, inspect | `Display`, `Debug` (same text as Luxon's inspect) | F |
| L159 | `valueOf` | `Ord`, `to_millis()` | A |
| L160–L163 | numeric and JSON output | `to_millis()`, `to_seconds()`, `to_unix_integer()`, `to_json()` | F |
| L164, L166 | `toBSON`, `toJSDate` | `to_system_time()`, `TryFrom<DateTime> for SystemTime` | A |
| L165 | `toObject` | `to_object() -> DateObject`, `resolved_locale_options()` for `includeConfig` | F |
| L167, L169 | relative time | `to_relative()`, `to_relative_calendar()`, `_with(&RelativeOptions)` | D |
| L168 | `rounding` option | `RelativeOptions::rounding(Rounding)` | F |
| L170–L175 | comparison | `diff(&other, units)`, `diff_now(units)`, `until(&other)`, `has_same(&other, Unit)`, `equals(&other)`, `Ord` | F |
| L176–L184 | Duration constructors and options | `Duration::from_millis(i64)`, `from_object`, `from_years(i64)` … `from_milliseconds(i64)`, `DurationOptions::{locale, numbering_system, conversion_accuracy, matrix}`, `IntoDuration`, `from_iso`, `from_iso_time` | F |
| L185 | `Duration.invalid` | `Error::custom` | V |
| L186 | `normalizeUnit` | `Unit::from_str` | F |
| L187 | `isDuration` | the type system | A |
| L188–L199 | Duration getters | `locale()`, `numbering_system()`, `conversion_accuracy()`, `years()` … `milliseconds()` | F |
| L200–L202 | validity getters | `Result` | V |
| L203–L222 | Duration methods | `get`, `set`, `reconfigure`, `plus`, `minus`, `negate`, `map_units`, `as_unit`, `shift_to`, `shift_to_all`, `normalize`, `rescale`, `remove_zeros`, `to_object`, `to_iso`, `to_iso_time`, `to_json`/`Display`, `to_millis`, `to_format` with `DurationFormatOptions::{floor, sign_mode}` | F |
| L223 | `toHuman` | `to_human()`, `to_human_with(&HumanOptions)` | D |
| L224–L227 | equality, inspect, matrices | `equals`, `PartialEq`, `Debug`, `ConversionAccuracy::{Casual, Longterm}`, `ConversionMatrix` | F |
| L228–L233 | Interval constructors | `Interval::from_date_times`, `after`, `before`, `from_iso` (three forms) | F |
| L234 | `Interval.invalid` | `Error::custom` | V |
| L235 | `isInterval` | the type system | A |
| L236, L237 | `merge`, `xor` | `Interval::merge(&[Interval])`, `Interval::xor(&[Interval])` | F |
| L238–L240 | getters | `start()`, `end()`, `last_date_time()` | F |
| L241–L243 | validity getters | `Result` | V |
| L244–L264 | Interval methods | `length`, `count`, `has_same`, `is_empty`, `is_after`, `is_before`, `contains`, `set`, `split_at`, `split_by` (lazy), `divide_equally`, `overlaps`, `abuts_start`, `abuts_end`, `engulfs`, `equals`, `intersection`, `union`, `difference`, `Display`, `Debug` | F |
| L265 | `toLocaleString` (formatRange) | `to_locale_string(FormatOptions)` | P |
| L266–L271 | output and mapping | `to_iso`, `to_iso_date`, `to_iso_time`, `to_format`, `to_duration`, `map_endpoints` | F |
| L272–L275, L277–L280 | Zone interface | `Zone::{kind, name, iana_name, is_universal, format_offset, offset, equals, is_valid}` | F |
| L276 | `offsetName` | `Zone::offset_name(ts, format, &Locale)` | P |
| L281 | duck-typed custom zones | `impl Zone for MyZone`, `TimeZone::custom(Arc<dyn Zone>)` | A |
| L282, L283, L285–L287 | IANAZone API | `IanaZone::create`, `is_valid_zone`, `normalize_zone`, `reset_cache` | F |
| L284 | `isValidSpecifier` | none | N |
| L288–L291 | FixedOffsetZone API | `FixedOffsetZone::UTC`, `instance(minutes)`, `parse_specifier`, naming rules | F |
| L292 | `SystemZone` | `SystemZone::instance()` | P (full on Linux, macOS, BSD; UTC or `TZ` on Windows) |
| L293 | `InvalidZone` | `Error::UnsupportedZone` | V |
| L294 | zone specifier parsing | `TimeZone::parse`, `FromStr`, `trait ToZone` | F |
| L295–L301, L303 | Settings | `Settings::{now, set_now, default_zone, set_default_zone, default_locale, …, two_digit_cutoff_year, reset_caches}` | F |
| L302 | `throwOnInvalid` | always on; `Settings::throw_on_invalid()` returns `true` | A |
| L304–L309 | Info zone and week queries | `Info::has_dst`, `is_valid_iana_zone`, `normalize_zone`, `get_start_of_week`, `get_minimum_days_in_first_week`, `get_weekend_weekdays` | F (CLDR week data for all regions is embedded; it is three short tables) |
| L310–L315 | Info name lists | `Info::months`, `months_format`, `weekdays`, `weekdays_format`, `meridiems`, `eras` | D |
| L316 | `features` | `Info::features() -> Features` | F |
| L317–L323 | error classes | `Error` variants and `ErrorKind` | A |
| L324–L335, L338, L340, L341, L345, L346, L350–L353, L355–L362, L368 | numeric and structural tokens | `to_format` | F |
| L336, L337 | `ZZZZ`, `ZZZZZ` | `to_format` | P |
| L339, L342–L344, L347–L349, L354 | name tokens (meridiem, weekday, month, era) | `to_format` | D |
| L363–L367 | macro tokens | `to_format` | D |
| L369–L371, L373, L376–L378, L380, L381, L383–L385 | parse tokens | `from_format` | F |
| L372, L374, L375, L379 | parse tokens that match names | `from_format` | D |
| L382 | parse macro tokens | `from_format` | D |
| L386–L394 | Duration format tokens | `Duration::to_format` | F |
| L395–L409 | technical grammars | parsers in `src/parse` and `src/duration/iso.rs` | F |
| L410 | DST gap | forward shift, `was_hole()` | F |
| L411 | DST overlap | deterministic default plus `Disambiguation::LuxonCompat` | F |
| L412–L416 | plus order, clamping, diff, week numbering, proleptic range | core | F |
| L417, L418 | validity model, `throwOnInvalid` | `Result` | V |
| L419 | locale weekend, week settings | `is_weekend()`, `WeekSettings` | F |
| L420 | output calendars | `Calendar::{Gregory, Iso8601, Buddhist, Roc}` only | P |
| L421 | numbering systems | all 21 systems, formatting and parsing | F |
| L422 | English built-ins | `locale::en` | F |

### 2.3 Items that are not full (explicit lists, used for the score)

- **N (3):** L034, L036, L284.
- **P (9):** L103, L104, L139, L265, L276, L292, L336, L337, L420.
- **D (34):** L047, L048, L098, L099, L100, L101, L140, L167, L169, L223, L310, L311, L312, L313, L314, L315, L339, L342, L343, L344, L347, L348, L349, L354, L363, L364, L365, L366, L367, L372, L374, L375, L379, L382.
- **V (16):** L039, L073, L074, L075, L114, L185, L200, L201, L202, L234, L241, L242, L243, L293, L417, L418.
- Everything else (360 items) is F or A.

What "partial" means for each P item:

| Item | What works | What does not |
|---|---|---|
| L103, L336, L276 (short offset name) | tzdata abbreviation when it is alphabetic (`EDT`, `CET`); `GMT+3` style otherwise; fixed zones as Luxon (`UTC+5:30`) | ICU shows `GMT+1` for Europe/Paris in `en-US` where xtime shows `CET` |
| L104, L337 (long offset name) | English long names for a curated table (about 120 zones: North America, Europe, UK, Australia, Japan, India, China, Brazil and others); otherwise `GMT+01:00`, which is also ICU's fallback | localized long names; zones outside the table |
| L139 | all 22 presets exact for built-in locales; `hour_cycle`, `hour12`, `time_zone`, `weekday`, `era`, `time_zone_name` options | arbitrary field combinations use a best-fit skeleton algorithm (section 7.11), not CLDR's |
| L265 | same-day time collapse and plain `A – B` | CLDR interval patterns in general |
| L292 | Linux, macOS, BSD | Windows without `TZ` reports UTC and `SystemZone::detection()` says so |
| L420 | `gregory`, `iso8601`, `buddhist`, `roc` | all other calendars return `Error::UnsupportedCalendar` |

### 2.4 Projected score

| Reading | Calculation | Score |
|---|---|---|
| Nominal (D and V count 1) | (422 − 3 − 9 × 0.5) / 422 = 414.5 / 422 | **98.2%** |
| Conservative (D counts 0.5) | (414.5 − 34 × 0.5) / 422 = 397.5 / 422 | **94.2%** |
| Strict (D and V count 0.5) | (397.5 − 16 × 0.5) / 422 = 389.5 / 422 | **92.3%** |

The floor is above 90% even if every data-limited and every validity-model item is halved. The parity test (section 9.7) recomputes all three numbers from `docs/parity.md` and fails the build below 90% on the strict reading.

---

## 3. Architecture

### 3.1 Layering

Each layer may use only the layers above it in this table. The crate is one compilation unit, so the rule is enforced by review and by `tools/check.sh` (a grep over `use crate::` lines), not by the compiler.

| Layer | Modules | Content | State |
|---|---|---|---|
| 0 | `error`, `unit`, `limits`, `util::{num, cursor, ascii}`, `format::tokens` | error type, unit enums, input caps, number formatting, byte cursor, format-string tokenizer | none |
| 1 | `math`, `isofmt` | pure calendar arithmetic on integers; pure ISO field writers | none |
| 2 | `locale` | `LocaleData`, `Locale`, numbering systems, plural rules, week data, built-in locale tables, registry | registry lock |
| 3 | `zone` | `Zone` trait, `TimeZone`, fixed zones, TZif, POSIX TZ, database lookup, system detection | zone cache lock |
| 4 | `settings` | global and scoped settings, `Ctx` snapshot, clock | settings lock, thread-local stack |
| 5 | `duration` | `Duration`, matrices, shift/normalize, ISO, token format, `to_human` | none |
| 6 | `datetime` | `DateTime` struct, creation, local-to-instant resolution, getters, `set`/`plus`/`start_of`, `diff` | none |
| 7 | `format`, `parse` | `impl DateTime` output methods, presets, locale strings, relative time; all string parsers | none |
| 8 | `interval`, `info` | `Interval`, `Info` | none |

Two calls point "upward" in Luxon and are flattened here so the layering holds:

- `Duration::to_iso_time` needs ISO time formatting. It calls `isofmt::write_time` (layer 1), not `DateTime`.
- The "mismatched weekday" explanation needs an ISO string. `datetime` calls `isofmt::write_date_time`.

All mutable process state lives in exactly three places (locale registry, zone cache, settings). Every one is a `std::sync::RwLock` inside a `static`, read with poison recovery (`unwrap_or_else(PoisonError::into_inner)`), never held across a user callback.

### 3.2 Integer and float types

| Quantity | Type | Range and rule |
|---|---|---|
| Epoch milliseconds | `i64` | invariant `|ts| ≤ MAX_TS = 8_640_000_000_000_000`; checked on every construction |
| Local wall time as milliseconds | `i64` | `|local| ≤ MAX_TS + 100 h` |
| Assembly of a local timestamp from loose fields | `i128` intermediate | `set` and `plus` accept any `i64` field; the sum is formed in `i128`, then range-checked back to `i64`. No wrapping is possible |
| Day number since 1970-01-01 | `i64` | `|days| ≤ 100_000_001` |
| Year (public) | `i32` | about −271 821 to 275 760 |
| Month, day, hour, minute, second, weekday, week number, quarter (public getters) | `u8` | |
| Millisecond, ordinal (public getters) | `u16` | |
| Loose input fields (`DateObject`) | `Option<i64>` | signed and wide so that Luxon's rollover (`hour: 25`, `millisecond: -1`) is expressible |
| UTC offset | `i32` seconds | TZif: −89 999 to 93 599 (RFC 8536); fixed zones: `|minutes| ≤ 5 999` (the `UTC±hh:mm` grammar's limit) |
| Duration unit values | `f64` | invariant: finite; constructors and arithmetic return `Err` on NaN or infinity |
| `diff` fractions, `as_unit`, `to_seconds` | `f64` | as Luxon |
| Counts, lengths, indexes | `usize` | always bounded by a cap from `limits` before allocation |

Float-to-integer conversion uses a single helper `util::num::f64_to_i64_trunc(v) -> Option<i64>` that rejects non-finite values and anything outside ±9.0e15. The `as` operator is not used for narrowing in library code (clippy `cast_possible_truncation`, `cast_sign_loss`, `cast_possible_wrap` are denied).

### 3.3 Core types, ownership, thread safety

```rust
pub struct DateTime {
    ts: i64,              // epoch ms, in range
    zone: TimeZone,       // cheap clone (enum; Arc inside for IANA and custom zones)
    offset: i32,          // seconds, valid at ts
    c: Civil,             // cached local fields (12 bytes)
    loc: LocaleConfig,    // locale handle + numbering + calendar + week settings
    was_hole: bool,
}
pub struct Duration {
    values: [Option<f64>; 9],          // indexed by Unit as usize
    loc: LocaleConfig,
    accuracy: ConversionAccuracy,
    matrix: Matrix,                     // Casual | Longterm | Custom(Arc<ConversionMatrix>)
}
pub struct Interval { s: DateTime, e: DateTime }   // invariant: s.ts <= e.ts
```

- All three are immutable values. Every "setter" returns a new value. No interior mutability, no lazily filled caches inside values (Luxon's lazy `weekData` is recomputed on demand; it is a few integer operations).
- All three are `Clone + Send + Sync + 'static`. They are **not** `Copy`, because a zone or a registered locale is shared through `Arc`. A clone costs at most two atomic increments. `Unit`, `UnitSet`, `DateObject`, `DurationObject`, `WeekSettings`, `FixedOffsetZone`, `IsoOptions` and all option enums are `Copy`.
- A compile-time test asserts `Send + Sync` for every public type.
- `Eq`, `Ord`, `Hash` on `DateTime` use `ts` only, which keeps the three traits mutually consistent. Luxon's `equals` (instant, zone and locale) is `DateTime::equals`. `Duration: PartialEq` compares unit by unit with missing treated as 0; it has no `Ord` (months and days are not comparable) and no `Hash`. `Interval: Eq + Hash` on both instants.

### 3.4 Mapping Luxon's global `Settings`

Luxon has process-wide mutable settings. xtime keeps the concept without unsafe globals:

1. **Built-in defaults**: system clock, system zone, locale `en-US`, cutoff year 60, `Disambiguation::Earlier`, `TzSource::Auto`.
2. **Process-global layer**: `static GLOBAL: RwLock<SettingsData>`. `Settings::set_*` writes it. Intended for program start-up.
3. **Thread-scoped layer**: `Settings::scoped(SettingsOverride) -> SettingsGuard`. Pushes onto a `thread_local!` stack and pops on drop. The guard is `!Send`. Out-of-order drops are handled with a depth token (the stack truncates to the guard's depth), and a leaked guard only affects its own thread. This is what makes tests deterministic under the parallel test runner and gives libraries a way to pin behaviour without touching the process.

Each public entry point calls `settings::ctx()` once. It returns an owned `Ctx` snapshot (clock handle, default zone, default locale config, cutoff year, disambiguation, tz source) built from layer 3, then 2, then 1, and passes `&Ctx` down. Internal functions never read settings themselves, so one call sees one consistent configuration and no lock is held while user code (a custom clock or custom zone) runs.

The clock is `Arc<dyn Fn() -> i64 + Send + Sync>`. Its result is clamped into the valid range. A clock that panics unwinds through xtime like any user callback; xtime itself holds no lock at that point.

`Settings.throwOnInvalid` has no switch: xtime always reports errors. `Settings::throw_on_invalid()` exists, returns `true`, and documents why.

### 3.5 Time zone data: recommendation

**One parser, two sources.**

1. **System source.** Read TZif files from the first existing directory of: `$TZDIR` (if absolute), `/usr/share/zoneinfo`, `/usr/lib/zoneinfo`, `/usr/share/lib/zoneinfo`, `/etc/zoneinfo`.
2. **Embedded source.** `src/zone/data/tzdb.bin` (about 0.3 MB), included with `include_bytes!`. It is produced by `tools/tzgen` (a std-only Rust program outside the published package) from the system zoneinfo: a header with the tzdata version, a sorted name index with aliases, then each distinct zone's TZif v2+ block byte-for-byte. Because the payload is real TZif, the embedded path runs through the same hardened parser and the same tests as the file path.
3. **Always available without data:** UTC, fixed offsets, and POSIX TZ strings.
4. **User data:** `IanaZone::from_tzif_bytes(name, &[u8])` loads caller-supplied TZif; `TzSource::Dir(PathBuf)` points at another directory.

Lookup policy `TzSource`:

| Value | Behaviour |
|---|---|
| `Auto` (default) | system directory if the zone is found there, else embedded |
| `System` | system directory only |
| `Embedded` | embedded only; no filesystem access, no env access (hermetic) |
| `Dir(path)` | the given directory only |

Reasons:

- *Freshness against staleness.* Governments change rules a few times a year. System-first means an OS update fixes xtime without a release. This is also what Luxon does (it uses the runtime's data).
- *Works everywhere.* With the embedded fallback, Windows, Android, containers without `tzdata` and WASI all resolve IANA names. Without the feature they return `Error::UnsupportedZone` with an explanation that names the missing database.
- *Determinism.* Tests and reproducible builds select `Embedded`.
- *Size.* 0.3 MB of read-only data; users who mind disable `embedded-tzdb`.
- *Licence.* tzdata is public domain; `NOTICE` says so and records the version. `TZDB_VERSION` exposes it at run time.
- *Why a binary blob and not generated Rust tables.* The same bytes as Rust source would be roughly 1.5 MB of literals, slow to compile and unreadable in review. A blob plus a 150-line generator that anyone can re-run (`cargo run --manifest-path tools/tzgen/Cargo.toml`) is easier to audit; `tests/tzdb_blob.rs` verifies the blob's index, parses every zone, and compares it with the system files when they have the same version.
- *Staleness policy.* Each CalVer release regenerates the blob; a tzdata update alone is a PATCH release.

`right/` (leap-second) zone files are rejected (`leapcnt > 0`), since xtime follows POSIX time like Luxon.

### 3.6 Locale data: recommendation

- A locale is plain data: `pub struct LocaleData` (section 6.4.5) with names, patterns for the 22 presets, relative-time and unit patterns, list patterns, plural rule, week settings, default numbering system and hour cycle.
- **Built in, always:** `en-US` (hand-written from R§5.13, R§3.11, R§8; verified against the research values) and `en-GB`.
- **Built in, feature `locales` (default on):** `de`, `fr`, `es`, `it`, `pt-BR`, `nl`, `ru`, `ja`. They are generated once by `tools/localegen/gen.mjs` (Node with ICU 78, development-time only) into `src/locale/data/*.rs` and checked in. `ru` exercises format-versus-standalone month names and four plural categories; `ja` exercises a locale without plural or spaces. CLDR data is under the Unicode License, which `NOTICE` reproduces.
- **User locales:** `Locale::register(LocaleData)` adds or replaces a locale in a capped registry (1 024 entries).
- **Lookup:** case-insensitive BCP-47 match; `-x-` suffix stripped; `-u-nu-`/`-u-ca-` extensions parsed (R§2.5); then subtags are dropped from the right (`en-AU` → `en`); final fallback `en-US`. `DateTime::locale()` still returns the tag the caller asked for, as in Luxon.
- **Week data** (first day, minimal days, weekend) for every region is embedded as three small tables, so L307–L309 and L419 are full for any locale tag.
- **Numbering systems:** all 21 from R§5.3, for output and input, independent of locale data.
- **Default locale:** `en-US`. Luxon asks Intl for the host locale; xtime does not read the environment unless the program calls `Settings::set_default_locale_from_env()`, which parses `LC_ALL`, `LC_TIME`, `LANG` with a strict tag grammar. This removes Luxon quirk 16 and makes output machine-independent.

---

## 4. Developer experience rules

1. Names are Luxon's in snake_case: `fromISO` → `from_iso`, `toRelativeCalendar` → `to_relative_calendar`, `startOf` → `start_of`.
2. Option bags become builder-style `Copy`/`Clone` structs with `Default`. Every method `m(args)` that takes options in Luxon exists as `m(args)` and `m_with(args, &Options)`.
3. Getters never fail and return plain values (a `DateTime` is always valid).
4. Fallible operations return `Result<_, xtime::Error>`. Operations that cannot fail return plain values: `to_utc()`, `to_zone(&TimeZone)`, `to_iso()`, `to_format()`, all getters, all predicates. Predicates that Luxon computes through `startOf`/`endOf` (`has_same`, `is_in_dst`) return `false` in the one case where that arithmetic leaves the representable range.
5. Zone arguments are `impl ToZone` (`&str`, `String`, `TimeZone`, `&TimeZone`, `FixedOffsetZone`, `IanaZone`, `SystemZone`, `i32` minutes). Duration arguments are `impl IntoDuration` (`Duration`, `&Duration`, `DurationObject`, `i64` milliseconds, `std::time::Duration`). Unit lists are `impl Into<UnitSet>`, so `Unit::Month | Unit::Day` and a single `Unit::Hour` both work.
6. Std traits: `Display` (ISO), `FromStr` (ISO), `Debug` (Luxon's inspect text), `Ord`, `Hash`, `Add`/`Sub`/`Neg`, `TryFrom<SystemTime>`, `From<std::time::Duration>`, `std::error::Error`.
7. Every public item has a doc comment with a runnable example. `#![deny(missing_docs)]`. Examples use `Settings::scoped` or explicit zones so they are deterministic doctests.
8. Enums and option structs that may grow are `#[non_exhaustive]`.

Example of the intended feel:

```rust
use xtime::{DateTime, Duration, Unit, Interval};

let dt = DateTime::from_iso("2017-05-15T09:10:23")?          // default zone
    .set_zone("Europe/Paris")?
    .plus(Duration::from_months(1))?
    .start_of(Unit::Day)?;
assert_eq!(dt.to_format("yyyy LLL dd"), "2017 Jun 15");

let diff = dt.diff(&DateTime::utc_ymd(2016, 1, 1)?, Unit::Year | Unit::Month)?;
let week = Interval::after(&dt, Duration::from_weeks(1))?;
for day in week.split_by(Duration::from_days(1))? { /* lazy */ }
```

---

## 5. Public API sketch

Signatures only. `Result<T>` means `Result<T, xtime::Error>`. Items marked *(ext)* have no Luxon counterpart.

### 5.1 Crate root

```rust
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub const VERSION: &str = "2026.11.0";
pub const LUXON_PARITY_VERSION: &str = "3.7.2";
pub const TZDB_VERSION: Option<&str>;          // embedded snapshot version, None without the feature

pub use {DateTime, Duration, Interval, Info, Settings, Error, ErrorKind, Result,
         Unit, UnitSet, DateField, DateObject, DurationObject,
         Zone, TimeZone, FixedOffsetZone, IanaZone, SystemZone, ZoneKind, ToZone,
         Locale, LocaleData, NumberingSystem, Calendar, WeekSettings,
         FormatOptions, IsoOptions, /* … all option types … */};
```

### 5.2 Errors

```rust
pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// Luxon reason "unit out of range".
    UnitOutOfRange { unit: &'static str, value: f64 },
    /// "mismatched weekday"
    MismatchedWeekday { weekday: i64, date: String },
    /// "unsupported zone"
    UnsupportedZone { zone: String, detail: Option<TzDataError> },
    /// "unparsable"
    Unparsable { input: String, format: String },
    /// "invalid input" (result outside the representable range)
    InvalidInput,
    /// "Timestamp out of range"
    TimestampOutOfRange,
    /// "end before start"
    EndBeforeStart { start: String, end: String },
    /// (ext) a custom zone returned an offset outside ±100 h
    InvalidZoneOffset { zone: String, offset_seconds: i64 },
    /// reason text itself: `the 12-hour value "13" is not in the [1, 12] range`
    InvalidHour12 { value: i64 },
    /// Luxon ConflictingSpecificationError
    ConflictingSpecification(&'static str),
    /// Luxon InvalidUnitError ("Invalid unit X")
    InvalidUnit(String),
    /// Luxon InvalidArgumentError
    InvalidArgument(String),
    /// (ext) Disambiguation::Reject hit an overlap or a gap
    AmbiguousTime { local: String, zone: String },
    NonexistentTime { local: String, zone: String },
    /// (ext) calendar not built in
    UnsupportedCalendar(String),
    /// (ext) input longer than the documented cap
    InputTooLong { len: usize, max: usize },
    /// Luxon `X.invalid(reason, explanation)`
    Custom { reason: String, explanation: Option<String> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind { UnitOutOfRange, MismatchedWeekday, UnsupportedZone, Unparsable, InvalidInput,
    TimestampOutOfRange, EndBeforeStart, InvalidZoneOffset, InvalidHour12, ConflictingSpecification,
    InvalidUnit, InvalidArgument, AmbiguousTime, NonexistentTime, UnsupportedCalendar, InputTooLong, Custom }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TzDataError { NotFound, NoDatabase, InvalidName, TooLarge, Malformed(&'static str),
    LeapSecondsUnsupported, Io(std::io::ErrorKind) }

impl Error {
    pub fn kind(&self) -> ErrorKind;
    /// Luxon's `invalidReason` string, byte for byte.
    pub fn reason(&self) -> std::borrow::Cow<'_, str>;
    /// Luxon's `invalidExplanation` string where Luxon has one.
    pub fn explanation(&self) -> Option<String>;
    pub fn custom(reason: impl Into<String>, explanation: Option<String>) -> Error;
}
impl std::fmt::Display for Error { /* "<reason>: <explanation>" */ }
impl std::error::Error for Error {}
```

Echoed user input inside an error is truncated to 120 characters and written with `char::escape_debug`, so an error message can never smuggle control characters into a log or grow without bound.

### 5.3 Units and field objects

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Unit { Year, Quarter, Month, Week, Day, Hour, Minute, Second, Millisecond }
impl Unit {
    pub const ALL: [Unit; 9];
    pub fn singular(self) -> &'static str;      // "year"
    pub fn plural(self) -> &'static str;        // "years"
}
impl std::str::FromStr for Unit { /* Luxon Duration.normalizeUnit: case-insensitive, singular or plural */ }
impl std::fmt::Display for Unit { /* plural */ }
impl std::ops::BitOr for Unit { type Output = UnitSet; }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct UnitSet(u16);
impl UnitSet {
    pub const EMPTY: UnitSet;
    pub const ALL_EXCEPT_QUARTERS: UnitSet;       // shiftToAll's list
    pub fn contains(self, u: Unit) -> bool;
    pub fn with(self, u: Unit) -> UnitSet;
    pub fn iter(self) -> impl Iterator<Item = Unit>;   // largest to smallest
    pub fn is_empty(self) -> bool;
}
impl From<Unit> for UnitSet; impl From<&[Unit]> for UnitSet; impl<const N: usize> From<[Unit; N]> for UnitSet;
impl std::ops::BitOr<Unit> for UnitSet; impl std::ops::BitOr for UnitSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DateField { Year, Quarter, Month, Day, Hour, Minute, Second, Millisecond,
    Weekday, WeekNumber, WeekYear, Ordinal, LocalWeekday, LocalWeekNumber, LocalWeekYear }
impl std::str::FromStr for DateField { /* Luxon normalizeUnit incl. local-week names */ }

/// Luxon's object argument for fromObject/set and the result of toObject.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct DateObject {
    pub year: Option<i64>, pub month: Option<i64>, pub day: Option<i64>, pub ordinal: Option<i64>,
    pub week_year: Option<i64>, pub week_number: Option<i64>, pub weekday: Option<i64>,
    pub local_week_year: Option<i64>, pub local_week_number: Option<i64>, pub local_weekday: Option<i64>,
    pub hour: Option<i64>, pub minute: Option<i64>, pub second: Option<i64>, pub millisecond: Option<i64>,
}
impl DateObject {
    pub const fn new() -> Self;
    pub const fn year(self, v: i64) -> Self;        // … one const builder per field
    pub const fn ymd(y: i64, m: i64, d: i64) -> Self;                       // (ext)
    pub const fn hms(self, h: i64, mi: i64, s: i64) -> Self;                // (ext)
    /// Dynamic path with Luxon's key normalization and value checks (non-integer → Err).
    pub fn from_pairs(pairs: &[(&str, f64)]) -> Result<Self>;
    pub fn get(&self, field: DateField) -> Option<i64>;
    pub fn is_empty(&self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DurationObject {
    pub years: Option<f64>, pub quarters: Option<f64>, pub months: Option<f64>, pub weeks: Option<f64>,
    pub days: Option<f64>, pub hours: Option<f64>, pub minutes: Option<f64>, pub seconds: Option<f64>,
    pub milliseconds: Option<f64>,
}
impl DurationObject {
    pub const fn new() -> Self;
    pub fn years(self, v: impl Into<f64>) -> Self;   // … one builder per unit
    pub fn from_pairs(pairs: &[(&str, f64)]) -> Result<Self>;
    pub fn get(&self, unit: Unit) -> Option<f64>;
}
```

### 5.4 Options

```rust
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct DateTimeOptions { /* private */ }
impl DateTimeOptions {
    pub fn new() -> Self;
    pub fn zone(self, zone: impl ToZone) -> Self;          // stored unresolved; a bad name surfaces as Err at use
    pub fn set_zone(self, keep_parsed_zone: bool) -> Self;
    pub fn locale(self, tag: &str) -> Self;
    pub fn numbering_system(self, ns: NumberingSystem) -> Self;
    pub fn output_calendar(self, cal: Calendar) -> Self;
    pub fn week_settings(self, ws: WeekSettings) -> Self;
    pub fn disambiguation(self, d: Disambiguation) -> Self;        // (ext)
    pub fn leap_seconds(self, p: LeapSecondPolicy) -> Self;        // (ext)
    pub fn strict_offset(self, on: bool) -> Self;                  // (ext) reject offset/[zone] mismatch
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Disambiguation { #[default] Earlier, Later, Reject, LuxonCompat }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LeapSecondPolicy { #[default] Reject, Clamp }

#[derive(Debug, Clone, Default)]
pub struct LocaleOptions { /* locale, numbering_system, output_calendar, week_settings builders */ }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsoFormat { Extended, Basic }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsoOptions { /* private */ }
impl Default for IsoOptions; // extended, nothing suppressed, include_offset, no extended_zone, precision ms
impl IsoOptions {
    pub const fn new() -> Self;
    pub const fn format(self, f: IsoFormat) -> Self;
    pub const fn suppress_seconds(self, on: bool) -> Self;
    pub const fn suppress_milliseconds(self, on: bool) -> Self;
    pub const fn include_offset(self, on: bool) -> Self;
    pub const fn extended_zone(self, on: bool) -> Self;
    pub const fn precision(self, p: DateField) -> Self;    // Year … Millisecond; other fields → Err at use
    pub const fn include_prefix(self, on: bool) -> Self;   // to_iso_time only
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SqlOptions { /* include_offset=true, include_zone=false, include_offset_space=true */ }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StartOfOptions { pub use_locale_weeks: bool }

#[derive(Debug, Clone, Default)]
pub struct DiffOptions { /* conversion_accuracy */ }

#[derive(Debug, Clone, Default)]
pub struct FormatOverrides { /* locale, numbering_system, output_calendar for to_format/to_locale_string */ }

/// Intl.DateTimeFormat-style option bag; the 22 presets are associated consts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct FormatOptions {
    pub weekday: Option<TextWidth>, pub era: Option<TextWidth>,
    pub year: Option<NumWidth>, pub month: Option<MonthWidth>, pub day: Option<NumWidth>,
    pub hour: Option<NumWidth>, pub minute: Option<NumWidth>, pub second: Option<NumWidth>,
    pub time_zone_name: Option<ZoneNameWidth>,
    pub hour_cycle: Option<HourCycle>, pub hour12: Option<bool>,
}
impl FormatOptions {
    pub const DATE_SHORT: Self; pub const DATE_MED: Self; pub const DATE_MED_WITH_WEEKDAY: Self;
    pub const DATE_FULL: Self; pub const DATE_HUGE: Self;
    pub const TIME_SIMPLE: Self; pub const TIME_WITH_SECONDS: Self;
    pub const TIME_WITH_SHORT_OFFSET: Self; pub const TIME_WITH_LONG_OFFSET: Self;
    pub const TIME_24_SIMPLE: Self; pub const TIME_24_WITH_SECONDS: Self;
    pub const TIME_24_WITH_SHORT_OFFSET: Self; pub const TIME_24_WITH_LONG_OFFSET: Self;
    pub const DATETIME_SHORT: Self; pub const DATETIME_SHORT_WITH_SECONDS: Self;
    pub const DATETIME_MED: Self; pub const DATETIME_MED_WITH_SECONDS: Self; pub const DATETIME_MED_WITH_WEEKDAY: Self;
    pub const DATETIME_FULL: Self; pub const DATETIME_FULL_WITH_SECONDS: Self;
    pub const DATETIME_HUGE: Self; pub const DATETIME_HUGE_WITH_SECONDS: Self;
}
pub enum TextWidth { Narrow, Short, Long }
pub enum NumWidth { Numeric, TwoDigit }
pub enum MonthWidth { Numeric, TwoDigit, Narrow, Short, Long }
pub enum ZoneNameWidth { Short, Long }
pub enum HourCycle { H11, H12, H23, H24 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatPart { pub kind: PartKind, pub value: String }
#[non_exhaustive]
pub enum PartKind { Literal, Weekday, Era, Year, Month, Day, DayPeriod, Hour, Minute, Second, TimeZoneName }

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct RelativeOptions { /* private */ }
impl RelativeOptions {
    pub fn new() -> Self;
    pub fn base(self, base: &DateTime) -> Self;
    pub fn style(self, s: RelativeStyle) -> Self;            // Long | Short | Narrow
    pub fn unit(self, u: Unit) -> Self;
    pub fn units(self, u: impl Into<UnitSet>) -> Self;
    pub fn round(self, on: bool) -> Self;
    pub fn rounding(self, r: Rounding) -> Self;              // Trunc | Expand | Round | Floor | Ceil
    pub fn padding(self, millis: i64) -> Self;
    pub fn locale(self, tag: &str) -> Self;
    pub fn numbering_system(self, ns: NumberingSystem) -> Self;
}
```

### 5.5 DateTime

```rust
impl DateTime {
    // --- construction (L012–L043)
    pub fn now() -> DateTime;
    pub fn utc_now() -> DateTime;
    pub fn local(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> Result<DateTime>;
    pub fn local_ymd(y: i32, mo: u8, d: u8) -> Result<DateTime>;
    pub fn local_with(fields: DateObject, opts: &DateTimeOptions) -> Result<DateTime>;   // Luxon local(..., opts): missing lower units → minimum
    pub fn utc(y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8, ms: u16) -> Result<DateTime>;
    pub fn utc_ymd(y: i32, mo: u8, d: u8) -> Result<DateTime>;
    pub fn utc_with(fields: DateObject, opts: &LocaleOptions) -> Result<DateTime>;
    pub fn from_millis(ms: i64) -> Result<DateTime>;
    pub fn from_millis_with(ms: i64, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_seconds(s: f64) -> Result<DateTime>;
    pub fn from_seconds_with(s: f64, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_system_time(t: std::time::SystemTime) -> Result<DateTime>;
    pub fn from_system_time_with(t: std::time::SystemTime, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_object(obj: DateObject) -> Result<DateTime>;
    pub fn from_object_with(obj: DateObject, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_iso(text: &str) -> Result<DateTime>;
    pub fn from_iso_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_rfc2822(text: &str) -> Result<DateTime>;
    pub fn from_rfc2822_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_http(text: &str) -> Result<DateTime>;
    pub fn from_http_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_sql(text: &str) -> Result<DateTime>;
    pub fn from_sql_with(text: &str, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_format(text: &str, fmt: &str) -> Result<DateTime>;
    pub fn from_format_with(text: &str, fmt: &str, opts: &DateTimeOptions) -> Result<DateTime>;
    pub fn from_format_explain(text: &str, fmt: &str, opts: &DateTimeOptions) -> Explain;
    pub fn from_format_parser(text: &str, parser: &TokenParser, opts: &DateTimeOptions) -> Result<DateTime>;

    // --- static utilities (L045–L049)
    pub fn min<'a>(dts: &'a [DateTime]) -> Option<&'a DateTime>;
    pub fn max<'a>(dts: &'a [DateTime]) -> Option<&'a DateTime>;
    pub fn parse_format_for_opts(fmt: FormatOptions, loc: &LocaleOptions) -> Option<String>;
    pub fn expand_format(fmt: &str, loc: &LocaleOptions) -> String;
    pub fn reset_cache();

    // --- getters (L072–L113)
    pub fn get(&self, field: DateField) -> i64;
    pub fn year(&self) -> i32;            pub fn quarter(&self) -> u8;
    pub fn month(&self) -> u8;            pub fn day(&self) -> u8;
    pub fn hour(&self) -> u8;             pub fn minute(&self) -> u8;
    pub fn second(&self) -> u8;           pub fn millisecond(&self) -> u16;
    pub fn week_year(&self) -> i32;       pub fn week_number(&self) -> u8;
    pub fn weekday(&self) -> u8;          pub fn ordinal(&self) -> u16;
    pub fn is_weekend(&self) -> bool;
    pub fn local_weekday(&self) -> u8;    pub fn local_week_number(&self) -> u8;
    pub fn local_week_year(&self) -> i32;
    pub fn month_short(&self) -> String;  pub fn month_long(&self) -> String;
    pub fn weekday_short(&self) -> String; pub fn weekday_long(&self) -> String;
    pub fn locale(&self) -> &str;
    pub fn numbering_system(&self) -> Option<NumberingSystem>;
    pub fn output_calendar(&self) -> Option<Calendar>;
    pub fn zone(&self) -> &TimeZone;
    pub fn zone_name(&self) -> String;
    pub fn offset(&self) -> i32;                       // minutes, truncated toward zero like Luxon's ISO output
    pub fn offset_seconds(&self) -> i32;               // (ext) exact
    pub fn offset_name_short(&self) -> Option<String>;
    pub fn offset_name_long(&self) -> Option<String>;
    pub fn is_offset_fixed(&self) -> bool;
    pub fn is_in_dst(&self) -> bool;
    pub fn was_hole(&self) -> bool;
    pub fn get_possible_offsets(&self) -> Vec<DateTime>;     // 1 or 2 entries
    pub fn is_in_leap_year(&self) -> bool;
    pub fn days_in_month(&self) -> u8;    pub fn days_in_year(&self) -> u16;
    pub fn weeks_in_week_year(&self) -> u8; pub fn weeks_in_local_week_year(&self) -> u8;
    pub fn resolved_locale_options(&self) -> ResolvedLocaleOptions;   // { locale, numbering_system, output_calendar }

    // --- transformations (L115–L136)
    pub fn to_utc(&self) -> DateTime;
    pub fn to_utc_offset(&self, offset_minutes: i32) -> Result<DateTime>;
    pub fn to_utc_keep_local(&self, offset_minutes: i32) -> Result<DateTime>;
    pub fn to_local(&self) -> DateTime;
    pub fn to_zone(&self, zone: &TimeZone) -> DateTime;                    // (ext) infallible form of set_zone
    pub fn set_zone(&self, zone: impl ToZone) -> Result<DateTime>;
    pub fn set_zone_keep_local(&self, zone: impl ToZone) -> Result<DateTime>;
    pub fn reconfigure(&self, opts: &LocaleOptions) -> Result<DateTime>;
    pub fn set_locale(&self, tag: &str) -> DateTime;
    pub fn set(&self, values: DateObject) -> Result<DateTime>;             // Luxon semantics: rollover, clamp day when day not given
    pub fn set_checked(&self, values: DateObject) -> Result<DateTime>;     // (ext) validates ranges like from_object
    pub fn plus(&self, d: impl IntoDuration) -> Result<DateTime>;
    pub fn minus(&self, d: impl IntoDuration) -> Result<DateTime>;
    pub fn start_of(&self, unit: Unit) -> Result<DateTime>;
    pub fn start_of_with(&self, unit: Unit, opts: StartOfOptions) -> Result<DateTime>;
    pub fn end_of(&self, unit: Unit) -> Result<DateTime>;
    pub fn end_of_with(&self, unit: Unit, opts: StartOfOptions) -> Result<DateTime>;

    // --- output (L137–L169)
    pub fn to_format(&self, fmt: &str) -> String;
    pub fn to_format_with(&self, fmt: &str, o: &FormatOverrides) -> Result<String>;
    pub fn to_locale_string(&self, fmt: FormatOptions) -> String;
    pub fn to_locale_string_with(&self, fmt: FormatOptions, o: &FormatOverrides) -> Result<String>;
    pub fn to_locale_parts(&self, fmt: FormatOptions) -> Vec<FormatPart>;
    pub fn to_iso(&self) -> String;
    pub fn to_iso_with(&self, o: &IsoOptions) -> Result<String>;           // Err only for a non-time precision field
    pub fn to_iso_date(&self) -> String;
    pub fn to_iso_date_with(&self, o: &IsoOptions) -> Result<String>;
    pub fn to_iso_week_date(&self) -> String;
    pub fn to_iso_time(&self) -> String;
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Result<String>;
    pub fn to_rfc2822(&self) -> String;
    pub fn to_http(&self) -> String;
    pub fn to_sql_date(&self) -> String;
    pub fn to_sql_time(&self) -> String;
    pub fn to_sql_time_with(&self, o: SqlOptions) -> String;
    pub fn to_sql(&self) -> String;
    pub fn to_sql_with(&self, o: SqlOptions) -> String;
    pub fn to_json(&self) -> String;
    pub fn to_millis(&self) -> i64;
    pub fn to_seconds(&self) -> f64;
    pub fn to_unix_integer(&self) -> i64;
    pub fn to_object(&self) -> DateObject;
    pub fn to_system_time(&self) -> Result<std::time::SystemTime>;
    pub fn to_relative(&self) -> Result<String>;             // Err only within one unit of the range limits
    pub fn to_relative_with(&self, o: &RelativeOptions) -> Result<String>;
    pub fn to_relative_calendar(&self) -> Result<String>;
    pub fn to_relative_calendar_with(&self, o: &RelativeOptions) -> Result<String>;

    // --- comparison (L170–L175)
    pub fn diff(&self, other: &DateTime, units: impl Into<UnitSet>) -> Result<Duration>;
    pub fn diff_millis(&self, other: &DateTime) -> Duration;                 // Luxon's default unit; infallible
    pub fn diff_with(&self, other: &DateTime, units: impl Into<UnitSet>, o: &DiffOptions) -> Result<Duration>;
    pub fn diff_now(&self, units: impl Into<UnitSet>) -> Result<Duration>;
    pub fn until(&self, other: &DateTime) -> Result<Interval>;
    pub fn has_same(&self, other: &DateTime, unit: Unit) -> bool;
    pub fn has_same_with(&self, other: &DateTime, unit: Unit, o: StartOfOptions) -> bool;
    pub fn equals(&self, other: &DateTime) -> bool;       // instant + zone + locale config
}

impl Clone for DateTime;
impl std::fmt::Debug for DateTime;     // `DateTime { ts: 2017-…, zone: America/New_York, locale: en-US }`
impl std::fmt::Display for DateTime;   // to_iso()
impl std::str::FromStr for DateTime;   // from_iso()
impl PartialEq for DateTime; impl Eq for DateTime;             // instant only
impl PartialOrd for DateTime; impl Ord for DateTime; impl std::hash::Hash for DateTime;
impl std::ops::Add<Duration> for DateTime   { type Output = Result<DateTime>; }
impl std::ops::Add<&Duration> for &DateTime { type Output = Result<DateTime>; }
impl std::ops::Sub<Duration> for DateTime   { type Output = Result<DateTime>; }
impl std::ops::Sub<&Duration> for &DateTime { type Output = Result<DateTime>; }
impl std::ops::Sub<&DateTime> for &DateTime { type Output = Duration; }      // milliseconds
impl std::ops::Sub<DateTime> for DateTime   { type Output = Duration; }
impl TryFrom<std::time::SystemTime> for DateTime { type Error = Error; }
impl TryFrom<&DateTime> for std::time::SystemTime { type Error = Error; }

/// Reusable compiled format (L037).
#[derive(Debug, Clone)]
pub struct TokenParser { /* private */ }
impl TokenParser {
    pub fn new(fmt: &str, loc: &LocaleOptions) -> Result<TokenParser>;
    pub fn format(&self) -> &str;
    pub fn locale(&self) -> &str;
    pub fn tokens(&self) -> &[FormatToken];
    pub fn pattern(&self) -> String;       // human-readable equivalent of Luxon's regex
}
#[derive(Debug, Clone)]
pub struct Explain {
    pub input: String, pub tokens: Vec<FormatToken>, pub pattern: String,
    pub raw_matches: Option<Vec<String>>, pub matches: Vec<(char, MatchValue)>,
    pub result: DateObject, pub zone: Option<TimeZone>, pub specific_offset: Option<i32>,
    pub error: Option<Error>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatToken { pub literal: bool, pub val: String }
```

### 5.6 Duration

```rust
impl Duration {
    pub fn from_millis(ms: i64) -> Duration;
    pub fn from_object(obj: DurationObject) -> Result<Duration>;
    pub fn from_object_with(obj: DurationObject, o: &DurationOptions) -> Result<Duration>;
    pub fn from_years(v: i64) -> Duration;                  // (ext) one per unit: from_quarters … from_milliseconds;
                                                            // integers keep these infallible, fractions go through from_object
    pub fn from_iso(text: &str) -> Result<Duration>;
    pub fn from_iso_with(text: &str, o: &DurationOptions) -> Result<Duration>;
    pub fn from_iso_time(text: &str) -> Result<Duration>;
    pub fn from_iso_time_with(text: &str, o: &DurationOptions) -> Result<Duration>;

    pub fn locale(&self) -> &str;
    pub fn numbering_system(&self) -> Option<NumberingSystem>;
    pub fn conversion_accuracy(&self) -> ConversionAccuracy;
    pub fn matrix(&self) -> &ConversionMatrix;
    pub fn years(&self) -> f64;  pub fn quarters(&self) -> f64; pub fn months(&self) -> f64;
    pub fn weeks(&self) -> f64;  pub fn days(&self) -> f64;     pub fn hours(&self) -> f64;
    pub fn minutes(&self) -> f64; pub fn seconds(&self) -> f64; pub fn milliseconds(&self) -> f64;

    pub fn get(&self, unit: Unit) -> f64;
    pub fn has(&self, unit: Unit) -> bool;                                  // (ext) "key present"
    pub fn set(&self, values: DurationObject) -> Result<Duration>;
    pub fn reconfigure(&self, o: &DurationOptions) -> Duration;
    pub fn plus(&self, d: impl IntoDuration) -> Result<Duration>;
    pub fn minus(&self, d: impl IntoDuration) -> Result<Duration>;
    pub fn negate(&self) -> Duration;
    pub fn map_units(&self, f: impl FnMut(f64, Unit) -> f64) -> Result<Duration>;
    pub fn as_unit(&self, unit: Unit) -> f64;                               // Luxon `as`
    pub fn shift_to(&self, units: impl Into<UnitSet>) -> Duration;
    pub fn shift_to_all(&self) -> Duration;
    pub fn normalize(&self) -> Duration;
    pub fn rescale(&self) -> Duration;
    pub fn remove_zeros(&self) -> Duration;
    pub fn to_object(&self) -> DurationObject;
    pub fn to_iso(&self) -> String;
    pub fn to_iso_time(&self) -> Option<String>;                            // None if < 0 or >= 24 h
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Option<String>;
    pub fn to_json(&self) -> String;
    pub fn to_millis(&self) -> f64;
    pub fn to_format(&self, fmt: &str) -> String;
    pub fn to_format_with(&self, fmt: &str, o: DurationFormatOptions) -> String;
    pub fn to_human(&self) -> String;
    pub fn to_human_with(&self, o: &HumanOptions) -> String;
    pub fn equals(&self, other: &Duration) -> bool;                         // values + locale config
}
#[derive(Debug, Clone, Default)]
pub struct DurationOptions { /* locale, numbering_system, conversion_accuracy, matrix builders */ }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConversionAccuracy { #[default] Casual, Longterm }
#[derive(Debug, Clone, PartialEq)]
pub struct ConversionMatrix { /* private 9x9 upper triangle */ }
impl ConversionMatrix {
    pub const CASUAL: ConversionMatrix; pub const LONGTERM: ConversionMatrix;
    /// Start from a base and override ratios; validates finite, > 0, and fills derived pairs.
    pub fn custom(base: ConversionAccuracy, overrides: &[(Unit, Unit, f64)]) -> Result<ConversionMatrix>;
    pub fn ratio(&self, bigger: Unit, smaller: Unit) -> Option<f64>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurationFormatOptions { pub floor: bool, pub sign_mode: SignMode }   // default floor = true
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SignMode { #[default] Negative, All, NegativeLargestOnly }
#[derive(Debug, Clone, Default)]
pub struct HumanOptions { /* list_style: ListStyle, show_zeros: bool, unit_display: UnitDisplay,
                             maximum_fraction_digits: Option<u8>, sign_display … */ }
pub enum ListStyle { Long, Short, Narrow }       // default Narrow, as Luxon
pub enum UnitDisplay { Long, Short, Narrow }

pub trait IntoDuration { fn into_duration(self) -> Result<Duration>; }
impl IntoDuration for Duration; impl IntoDuration for &Duration; impl IntoDuration for DurationObject;
impl IntoDuration for i64;  /* milliseconds */  impl IntoDuration for std::time::Duration;

impl Clone for Duration; impl PartialEq for Duration;            // per unit, missing == 0
impl std::fmt::Debug for Duration;     // `Duration { values: {"hours":1} }`
impl std::fmt::Display for Duration;   // to_iso()
impl std::str::FromStr for Duration;   // from_iso()
impl std::ops::Add for Duration { type Output = Result<Duration>; }
impl std::ops::Sub for Duration { type Output = Result<Duration>; }
impl std::ops::Neg for Duration { type Output = Duration; }
impl From<std::time::Duration> for Duration;             // {seconds, milliseconds}
impl TryFrom<&Duration> for std::time::Duration { type Error = Error; }   // via to_millis; Err if negative
```

### 5.7 Interval

```rust
impl Interval {
    pub fn from_date_times(start: &DateTime, end: &DateTime) -> Result<Interval>;
    pub fn after(start: &DateTime, d: impl IntoDuration) -> Result<Interval>;
    pub fn before(end: &DateTime, d: impl IntoDuration) -> Result<Interval>;
    pub fn from_iso(text: &str) -> Result<Interval>;
    pub fn from_iso_with(text: &str, o: &DateTimeOptions) -> Result<Interval>;
    pub fn merge(intervals: &[Interval]) -> Vec<Interval>;
    pub fn xor(intervals: &[Interval]) -> Vec<Interval>;

    pub fn start(&self) -> &DateTime;
    pub fn end(&self) -> &DateTime;
    pub fn last_date_time(&self) -> Result<DateTime>;
    pub fn length(&self, unit: Unit) -> Result<f64>;
    pub fn length_millis(&self) -> i64;                                  // (ext)
    pub fn count(&self, unit: Unit) -> Result<i64>;
    pub fn count_with(&self, unit: Unit, o: StartOfOptions) -> Result<i64>;
    pub fn has_same(&self, unit: Unit) -> bool;
    pub fn is_empty(&self) -> bool;
    pub fn is_after(&self, dt: &DateTime) -> bool;
    pub fn is_before(&self, dt: &DateTime) -> bool;
    pub fn contains(&self, dt: &DateTime) -> bool;
    pub fn set(&self, start: Option<&DateTime>, end: Option<&DateTime>) -> Result<Interval>;
    pub fn split_at(&self, dts: &[DateTime]) -> Vec<Interval>;
    pub fn split_by(&self, d: impl IntoDuration) -> Result<SplitBy>;     // lazy iterator
    pub fn divide_equally(&self, parts: u32) -> Result<SplitBy>;          // lazy, yields at most `parts`
    pub fn overlaps(&self, o: &Interval) -> bool;
    pub fn abuts_start(&self, o: &Interval) -> bool;
    pub fn abuts_end(&self, o: &Interval) -> bool;
    pub fn engulfs(&self, o: &Interval) -> bool;
    pub fn equals(&self, o: &Interval) -> bool;
    pub fn intersection(&self, o: &Interval) -> Option<Interval>;
    pub fn union(&self, o: &Interval) -> Interval;
    pub fn difference(&self, others: &[Interval]) -> Vec<Interval>;
    pub fn to_locale_string(&self, fmt: FormatOptions) -> String;
    pub fn to_iso(&self) -> String;
    pub fn to_iso_with(&self, o: &IsoOptions) -> Result<String>;
    pub fn to_iso_date(&self) -> String;
    pub fn to_iso_time(&self) -> String;
    pub fn to_iso_time_with(&self, o: &IsoOptions) -> Result<String>;
    pub fn to_format(&self, fmt: &str) -> String;
    pub fn to_format_with(&self, fmt: &str, separator: &str) -> String;
    pub fn to_duration(&self, units: impl Into<UnitSet>) -> Result<Duration>;
    pub fn map_endpoints(&self, f: impl FnMut(&DateTime) -> Result<DateTime>) -> Result<Interval>;
}
/// Lazy pieces of an interval. Never allocates more than one piece at a time.
#[derive(Debug, Clone)]
pub struct SplitBy { /* private */ }
impl Iterator for SplitBy { type Item = Interval; }
impl std::iter::FusedIterator for SplitBy {}

impl Clone for Interval; impl PartialEq for Interval; impl Eq for Interval; impl std::hash::Hash for Interval;
impl std::fmt::Debug for Interval;     // `Interval { start: …, end: … }`
impl std::fmt::Display for Interval;   // `[<start iso> – <end iso>)`
impl std::str::FromStr for Interval;   // from_iso()
```

### 5.8 Zones

```rust
/// Luxon's Zone interface. Object-safe; implement it for custom zones.
pub trait Zone: Send + Sync + std::fmt::Debug {
    /// Luxon `type`: "fixed", "iana", "system" or a custom string.
    fn kind(&self) -> ZoneKind;
    fn name(&self) -> String;
    fn iana_name(&self) -> String { self.name() }
    fn is_universal(&self) -> bool;
    /// Offset east of UTC in seconds at the instant `ts` (epoch ms).
    fn offset_seconds(&self, ts: i64) -> i32;
    /// Luxon `offset(ts)`: minutes, fractional for sub-minute offsets.
    fn offset(&self, ts: i64) -> f64 { f64::from(self.offset_seconds(ts)) / 60.0 }
    fn offset_name(&self, ts: i64, format: OffsetNameFormat, locale: &Locale) -> Option<String>;
    fn format_offset(&self, ts: i64, style: OffsetStyle) -> String { /* provided */ }
    fn equals(&self, other: &dyn Zone) -> bool { /* provided: kind and name */ }
    fn is_valid(&self) -> bool { true }
    /// (ext) Map a wall-clock time to instants. The provided implementation probes `offset_seconds`
    /// at most six times; table-backed zones override it with an exact search.
    fn resolve_local(&self, local_ms: i64) -> LocalResolution { /* provided */ }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalResolution {
    Unique { ts: i64, offset: i32 },
    Ambiguous { earlier: (i64, i32), later: (i64, i32) },
    Gap { offset_before: i32, offset_after: i32 },
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ZoneKind { Fixed, Iana, System, Custom(&'static str) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum OffsetNameFormat { Short, Long }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum OffsetStyle { Narrow, Short, Techie }

/// Cheap, clonable handle to any zone. Implements `Zone` by delegation.
#[derive(Debug, Clone)]
pub struct TimeZone { /* enum: Fixed(FixedOffsetZone) | Iana(IanaZone) | System(SystemZone) | Custom(Arc<dyn Zone>) */ }
impl TimeZone {
    pub const UTC: TimeZone;
    pub fn system() -> TimeZone;
    pub fn fixed(offset_minutes: i32) -> Result<TimeZone>;
    pub fn iana(name: &str) -> Result<TimeZone>;
    pub fn custom(zone: std::sync::Arc<dyn Zone>) -> TimeZone;
    /// Luxon normalizeZone for strings: "default", "local"/"system", "utc"/"gmt", "utc+h[:mm]", IANA name.
    pub fn parse(spec: &str) -> Result<TimeZone>;
    pub fn as_fixed(&self) -> Option<FixedOffsetZone>;
    pub fn as_iana(&self) -> Option<&IanaZone>;
}
impl PartialEq for TimeZone;          // Zone::equals
impl std::fmt::Display for TimeZone;  // name
impl std::str::FromStr for TimeZone;  // parse
impl Zone for TimeZone;

pub trait ToZone { fn to_zone(&self) -> Result<TimeZone>; }
impl ToZone for str; impl ToZone for String; impl ToZone for TimeZone; impl ToZone for FixedOffsetZone;
impl ToZone for IanaZone; impl ToZone for SystemZone; impl ToZone for i32; impl<T: ToZone + ?Sized> ToZone for &T;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FixedOffsetZone { /* offset minutes */ }
impl FixedOffsetZone {
    pub const UTC: FixedOffsetZone;                                   // Luxon utcInstance
    pub fn instance(offset_minutes: i32) -> Result<FixedOffsetZone>;
    pub fn parse_specifier(s: &str) -> Option<FixedOffsetZone>;       // "UTC+5:30"
    pub fn offset_minutes(self) -> i32;
}
impl Zone for FixedOffsetZone;

#[derive(Debug, Clone)]
pub struct IanaZone { /* name: Arc<str>, data: Arc<TzInfo> */ }
impl IanaZone {
    pub fn create(name: &str) -> Result<IanaZone>;                    // cached; name canonically cased
    pub fn is_valid_zone(name: &str) -> bool;
    pub fn normalize_zone(name: &str) -> Option<String>;
    pub fn reset_cache();
    /// (ext) Build a zone from caller-supplied TZif bytes (same hardened parser).
    pub fn from_tzif_bytes(name: &str, bytes: &[u8]) -> Result<IanaZone>;
    /// (ext) Build a zone from a POSIX TZ string such as "EST5EDT,M3.2.0,M11.1.0".
    pub fn from_posix_tz(tz: &str) -> Result<IanaZone>;
    pub fn source(&self) -> TzDataSource;                             // (ext) System | Embedded | User
}
impl Zone for IanaZone;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemZone;
impl SystemZone {
    pub fn instance() -> SystemZone;
    pub fn detection() -> SystemZoneDetection;   // (ext) { TzEnv, LocaltimeLink, EtcTimezone, LocaltimeBytes, FallbackUtc }
}
impl Zone for SystemZone;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TzSource { Auto, System, Embedded, Dir(std::path::PathBuf) }
```

### 5.9 Settings and Info

```rust
pub struct Settings;    // namespace, not constructible
impl Settings {
    pub fn now() -> i64;
    pub fn set_now(clock: impl Fn() -> i64 + Send + Sync + 'static);
    pub fn reset_now();
    pub fn default_zone() -> TimeZone;
    pub fn set_default_zone(zone: impl ToZone) -> Result<()>;          // "system" resets
    pub fn default_locale() -> Option<String>;
    pub fn set_default_locale(tag: Option<&str>);
    pub fn set_default_locale_from_env() -> Option<String>;            // (ext) opt-in
    pub fn default_numbering_system() -> Option<NumberingSystem>;
    pub fn set_default_numbering_system(ns: Option<NumberingSystem>);
    pub fn default_output_calendar() -> Option<Calendar>;
    pub fn set_default_output_calendar(cal: Option<Calendar>);
    pub fn default_week_settings() -> Option<WeekSettings>;
    pub fn set_default_week_settings(ws: Option<WeekSettings>);
    pub fn two_digit_cutoff_year() -> u8;
    pub fn set_two_digit_cutoff_year(year: i32);                       // stored as rem_euclid(100)
    pub fn throw_on_invalid() -> bool;                                 // always true
    pub fn default_disambiguation() -> Disambiguation;                 // (ext)
    pub fn set_default_disambiguation(d: Disambiguation);              // (ext)
    pub fn tz_source() -> TzSource;                                    // (ext)
    pub fn set_tz_source(src: TzSource);                               // (ext)
    pub fn reset_caches();
    pub fn reset();                                                    // (ext) back to built-in defaults
    /// (ext) Thread-local override, undone when the guard drops.
    pub fn scoped(overrides: SettingsOverride) -> SettingsGuard;
}
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct SettingsOverride { /* builders: now(i64), clock(fn), zone, locale, numbering_system, output_calendar,
                                 week_settings, two_digit_cutoff_year, disambiguation, tz_source */ }
#[must_use] pub struct SettingsGuard { /* !Send */ }

pub struct Info;
impl Info {
    pub fn has_dst(zone: impl ToZone) -> Result<bool>;
    pub fn is_valid_iana_zone(name: &str) -> bool;
    pub fn normalize_zone(input: impl ToZone) -> Result<TimeZone>;
    pub fn get_start_of_week(loc: &LocaleOptions) -> u8;
    pub fn get_minimum_days_in_first_week(loc: &LocaleOptions) -> u8;
    pub fn get_weekend_weekdays(loc: &LocaleOptions) -> Vec<u8>;
    pub fn months(length: MonthWidth, loc: &LocaleOptions) -> Vec<String>;
    pub fn months_format(length: MonthWidth, loc: &LocaleOptions) -> Vec<String>;
    pub fn weekdays(length: TextWidth, loc: &LocaleOptions) -> Vec<String>;
    pub fn weekdays_format(length: TextWidth, loc: &LocaleOptions) -> Vec<String>;
    pub fn meridiems(loc: &LocaleOptions) -> Vec<String>;
    pub fn eras(length: TextWidth, loc: &LocaleOptions) -> Vec<String>;
    pub fn features() -> Features;      // { relative: true, locale_week: true, embedded_tzdb, system_tzdb }
    pub fn available_locales() -> Vec<String>;      // (ext)
    pub fn available_zones() -> Vec<String>;        // (ext) from the active source, capped at 2 048 names
}
```

### 5.10 Locale

```rust
#[derive(Debug, Clone)]
pub struct Locale { /* requested tag + data handle (static or Arc) */ }
impl Locale {
    pub fn resolve(tag: &str) -> Locale;                       // never fails; falls back to en-US
    pub fn register(data: LocaleData) -> Result<()>;           // Err if the tag is malformed or the registry is full
    pub fn is_available(tag: &str) -> bool;
    pub fn tag(&self) -> &str;
    pub fn data(&self) -> &LocaleData;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumberingSystem { Latn, Arab, Arabext, Bali, Beng, Deva, Fullwide, Gujr, Hanidec, Khmr, Knda,
    Laoo, Limb, Mlym, Mong, Mymr, Orya, Tamldec, Telu, Thai, Tibt }
impl NumberingSystem { pub fn digits(self) -> [char; 10]; pub fn name(self) -> &'static str; }
impl std::str::FromStr for NumberingSystem;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Calendar { Gregory, Iso8601, Buddhist, Roc }
impl std::str::FromStr for Calendar;      // other CLDR names → Error::UnsupportedCalendar
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WeekSettings { /* first_day 1..=7, minimal_days 1..=7, weekend: bitmask of weekdays */ }
impl WeekSettings {
    pub const ISO: WeekSettings;                                       // Monday, 4, Sat+Sun
    pub fn new(first_day: u8, minimal_days: u8, weekend: &[u8]) -> Result<WeekSettings>;
    pub fn first_day(self) -> u8; pub fn minimal_days(self) -> u8; pub fn weekend(self) -> Vec<u8>;
}
// `LocaleData` is defined in section 6.4.5.
```

---

## 6. Module layout, phase 0 and work packages

### 6.1 Repository layout and file ownership

Owner codes: **P0** = phase 0 foundation; **WP1**–**WP8** = work packages. After phase 0, a file is edited only by its owner.

```
Cargo.toml                         P0   name, version 2026.11.0, edition 2024, rust-version 1.85, features, `include`
NOTICE                             P0   tzdata (public domain) and CLDR (Unicode License) notices
README.md                          WP8
docs/parity.md                     WP8  machine-readable matrix (section 9.7)
docs/security.md                   WP8  threat model and checklist, kept in sync with section 10
tools/check.sh                     P0   forbidden-construct greps, zero-dependency check, layering check
tools/tzgen/                       WP1  std-only generator for src/zone/data/tzdb.bin (not in the package)
tools/localegen/gen.mjs            WP7  Node/ICU generator for src/locale/data/*.rs (not in the package)
tools/oracle/                      WP8  optional Node script that prints Luxon results for test vectors

src/lib.rs                         P0   crate attributes, module declarations, every re-export (frozen after P0)
src/error.rs                       P0   Error, ErrorKind, TzDataError
src/unit.rs                        P0   Unit, UnitSet, DateField, DateObject, DurationObject
src/limits.rs                      P0   every cap as a named constant
src/math.rs                        P0   calendar arithmetic (complete in P0)
src/isofmt.rs                      P0   pure ISO writers for date, time, offset (complete in P0)
src/util/mod.rs, num.rs, cursor.rs, ascii.rs   P0   number formatting, byte cursor, ASCII helpers (complete in P0)
src/format/tokens.rs               P0   format-string tokenizer of R§5.1 (complete in P0)
src/options.rs                     P0   all option structs and enums of section 5.4 (complete in P0)
src/settings.rs                    P0   Settings, SettingsOverride, SettingsGuard, Ctx (complete in P0)

src/zone/mod.rs                    P0   Zone trait, TimeZone, ToZone, spec parsing, provided methods (complete in P0)
src/zone/fixed.rs                  P0   FixedOffsetZone (complete in P0)
src/zone/iana.rs                   WP1  IanaZone, TzInfo, lookup of offsets and local times
src/zone/tzif.rs                   WP1  TZif parser
src/zone/posix.rs                  WP1  POSIX TZ string parser and evaluator
src/zone/db.rs                     WP1  sources, name validation, path safety, cache
src/zone/embedded.rs               WP1  blob index reader
src/zone/data/tzdb.bin             WP1  generated
src/zone/system.rs                 WP1  SystemZone and detection
src/zone/names.rs                  WP7  offset-name logic and the English long-name table

src/locale/mod.rs                  P0   Locale, LocaleData, LocaleConfig, registry, tag parsing (complete in P0)
src/locale/numbering.rs            P0   NumberingSystem digit tables (complete in P0)
src/locale/en.rs                   WP7  en-US and en-GB tables (P0 ships month/weekday/meridiem/era names only)
src/locale/plural.rs               WP7  plural rules
src/locale/week.rs                 WP7  region week data
src/locale/data/{de,fr,es,it,pt_br,nl,ru,ja}.rs   WP7  generated
src/locale/calendar.rs             WP7  Calendar conversions (buddhist, roc)

src/duration/mod.rs                WP3  struct, constructors, getters, plus/minus/negate/map/set, traits
src/duration/matrix.rs             WP3  ConversionMatrix, casual and longterm tables
src/duration/shift.rs              WP3  shift_to, normalize, rescale, as_unit, to_millis
src/duration/iso.rs                WP3  to_iso, to_iso_time, from_iso, from_iso_time
src/duration/format.rs             WP3  to_format
src/duration/human.rs              WP3  to_human

src/datetime/mod.rs                WP2  struct, internal constructors, traits (Clone, Eq, Ord, Hash, ops, SystemTime)
src/datetime/create.rs             WP2  now, local, utc, from_millis, from_seconds, from_object and the shared `from_fields` engine
src/datetime/resolve.rs            WP2  local-to-instant resolution and disambiguation
src/datetime/fields.rs             WP2  getters, week data, DST queries, possible offsets
src/datetime/arith.rs              WP2  set, plus, minus, start_of, end_of, zone transforms, reconfigure
src/datetime/diff.rs               WP2  diff, diff_now, has_same, equals, min, max

src/format/mod.rs                  WP4  shared formatter state
src/format/datetime.rs             WP4  `impl DateTime { to_format … }`, token table
src/format/iso.rs                  WP4  `impl DateTime { to_iso … to_sql … to_http … Display, Debug }`
src/format/presets.rs              WP4  FormatOptions consts, preset-to-pattern, expand_format, parse_format_for_opts
src/format/locale_string.rs        WP4  to_locale_string, to_locale_parts, skeleton best-fit
src/format/relative.rs             WP4  to_relative, to_relative_calendar

src/parse/mod.rs                   WP5  shared `ParsedFields` plumbing, `parse_data_to_date_time`
src/parse/iso.rs                   WP5  ISO date/time grammar (also the interval end forms, exported for WP6)
src/parse/rfc2822.rs               WP5
src/parse/http.rs                  WP5
src/parse/sql.rs                   WP5
src/parse/tokens.rs                WP5  from_format engine, TokenParser, Explain, digit parsing
src/parse/datetime.rs              WP5  `impl DateTime { from_iso … from_format … FromStr }`

src/interval/mod.rs                WP6  struct, constructors, predicates, set operations, traits
src/interval/split.rs              WP6  split_at, SplitBy, divide_equally
src/interval/iso.rs                WP6  from_iso (uses parse::iso), to_iso*, to_format
src/interval/locale_string.rs      WP6  to_locale_string
src/info.rs                        WP6

tests/common/mod.rs                P0   PRNG, `fixed_ctx()` guard helper, `tz_or_skip!`, assertion helpers
tests/math.rs                      P0
tests/zone_*.rs, tests/tzif_hostile.rs, tests/tzdb_blob.rs      WP1
tests/datetime_*.rs                WP2
tests/duration_*.rs                WP3
tests/format_*.rs                  WP4
tests/parse_*.rs                   WP5
tests/interval_*.rs, tests/info.rs WP6
tests/locale_*.rs                  WP7
tests/parity.rs, tests/parity/*.rs, tests/never_panic.rs, tests/roundtrip.rs, tests/send_sync.rs, tests/api_surface.rs   WP8
```

Unit tests live in `#[cfg(test)] mod tests` at the bottom of each source file and belong to that file's owner.

### 6.2 Phase 0 (serial, one agent, must finish before anything else starts)

Deliverable: a crate that compiles with `cargo build` and `cargo test`, in which

1. every file in the tree above exists;
2. every public item of section 5 is declared with its final signature and doc comment;
3. everything marked "complete in P0" is implemented and tested;
4. every other function body is the single expression `crate::util::stub()` which returns `Err(Error::InvalidArgument("not implemented".into()))` through a generic helper, or for infallible functions a documented placeholder value. There is no `todo!()`, so the no-panic lint set is active from the first commit and `tools/check.sh` counts the remaining stubs (`grep -c 'util::stub()'`) as the progress metric;
5. the internal interfaces of section 6.4 are declared with final signatures.

Why a skeleton first: with all signatures in place, every package compiles against every other from the first minute, `src/lib.rs` never needs a second editor, and cross-package integration is a matter of stubs disappearing.

Phase 0 acceptance: `cargo build`, `cargo test`, `cargo doc`, `tools/check.sh` all pass; `tests/math.rs` covers the calendar layer against the research values.

### 6.3 Work packages

| WP | Name | Owns | Depends on at run time | Size |
|---|---|---|---|---|
| WP1 | Time zone engine | `src/zone/{iana,tzif,posix,db,embedded,system}.rs`, `tzdb.bin`, `tools/tzgen` | P0 | L |
| WP2 | DateTime core | `src/datetime/*` | P0; WP1 through the `Zone` trait only; WP3 for `Duration` values | L |
| WP3 | Duration | `src/duration/*` | P0; WP7 data for `to_human` | M |
| WP4 | Formatting | `src/format/{mod,datetime,iso,presets,locale_string,relative}.rs` | WP2 getters and `diff`; WP7 data | L |
| WP5 | Parsing | `src/parse/*` | WP2 `from_fields`; WP7 names for `from_format` | L |
| WP6 | Interval and Info | `src/interval/*`, `src/info.rs` | WP2, WP3, WP4 output, WP5 `parse::iso` | M |
| WP7 | Locale data | `src/locale/{en,plural,week,calendar}.rs`, `src/locale/data/*`, `src/zone/names.rs`, `tools/localegen` | P0 | M |
| WP8 | Parity, hardening, docs | `tests/parity*`, `tests/never_panic.rs`, `tests/roundtrip.rs`, `docs/parity.md`, `docs/security.md`, `README.md`, `tools/oracle` | everything | M |

Parallelism: all eight start together after phase 0. Packages that call into a not-yet-finished package see the stub error; their own unit tests use fixed zones and `en-US`, which phase 0 already provides, so WP2–WP6 can reach green without WP1 or WP7. The integration order for the orchestrator is WP1 and WP7 first, then WP3, WP2, then WP4 and WP5, then WP6, then WP8's full parity run.

Rules for every package:

- Edit only owned files. A needed change in a file owned by someone else, or in a P0 file, is requested from the orchestrator, not made.
- No new public items beyond section 5 without the orchestrator's approval (keeps `lib.rs` frozen).
- No `unsafe`, `unwrap`, `expect`, `panic!`, `unreachable!`, slice indexing, or unchecked integer arithmetic in non-test code (section 10.2).
- Every public function gets a doc example and at least one test with a value from the research report.

### 6.4 Foundation interfaces (actual signatures)

Everything in this section is written in phase 0. Visibility is `pub(crate)` unless shown as `pub`.

#### 6.4.1 `src/limits.rs`

```rust
pub(crate) const MAX_TS: i64 = 8_640_000_000_000_000;
pub(crate) const MAX_OFFSET_SECS: i32 = 100 * 3600 - 1;      // any zone, including custom ones
pub(crate) const MAX_FIXED_OFFSET_MIN: i32 = 99 * 60 + 59;
pub(crate) const MAX_LOCAL_MS: i64 = MAX_TS + 100 * 3_600_000;
pub(crate) const MAX_TEXT_INPUT: usize = 1024;      // bytes: ISO, RFC 2822, HTTP, SQL, ISO duration, zone spec
pub(crate) const MAX_INTERVAL_INPUT: usize = 2 * MAX_TEXT_INPUT + 1;
pub(crate) const MAX_FORMAT_INPUT: usize = 2048;    // bytes: text given to from_format
pub(crate) const MAX_FORMAT_STRING: usize = 1024;   // bytes: format given to from_format / TokenParser
pub(crate) const MAX_PARSE_TOKENS: usize = 256;
pub(crate) const MAX_ZONE_NAME: usize = 255;
pub(crate) const MAX_ZONE_COMPONENTS: usize = 4;
pub(crate) const MAX_LOCALE_TAG: usize = 64;
pub(crate) const MAX_TZIF_FILE: usize = 1 << 20;    // 1 MiB
pub(crate) const MAX_TZIF_TRANSITIONS: usize = 4096;
pub(crate) const MAX_TZIF_TYPES: usize = 256;
pub(crate) const MAX_TZIF_ABBREV_BYTES: usize = 1024;
pub(crate) const MAX_TZIF_FOOTER: usize = 256;
pub(crate) const MAX_ZONE_CACHE: usize = 2048;
pub(crate) const MAX_LOCALES: usize = 1024;
pub(crate) const MAX_ENV_VALUE: usize = 4096;
pub(crate) const MAX_ERROR_ECHO: usize = 120;       // chars of user input repeated in an error
pub(crate) const MAX_DURATION_UNIT_FOR_MATH: f64 = 9.0e15;   // |value| above this cannot be added to a DateTime
```

#### 6.4.2 `src/math.rs` (pure, no allocation, no state)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Civil { pub year: i32, pub month: u8, pub day: u8,
                          pub hour: u8, pub minute: u8, pub second: u8, pub millisecond: u16 }
/// Unvalidated, possibly out-of-range fields (Luxon `set`, `plus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RawFields { pub year: i64, pub month: i64, pub day: i64,
                              pub hour: i64, pub minute: i64, pub second: i64, pub millisecond: i64 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WeekDate { pub week_year: i64, pub week_number: i64, pub weekday: i64 }

pub(crate) const MS_PER_DAY: i64 = 86_400_000;
pub(crate) fn floor_div(a: i64, b: i64) -> i64;                 // b > 0
pub(crate) fn floor_mod(a: i64, b: i64) -> i64;                 // b > 0, result in 0..b
pub(crate) fn is_leap_year(year: i64) -> bool;
pub(crate) fn days_in_year(year: i64) -> i64;                   // 365 | 366
/// Tolerates any month (Luxon daysInMonth with floorMod). None if the year leaves ±1e9.
pub(crate) fn days_in_month(year: i64, month: i64) -> Option<i64>;
/// Days since 1970-01-01 for a valid civil date. Requires |year| <= 400_000 (callers check).
pub(crate) fn days_from_civil(year: i64, month: u8, day: u8) -> i64;
/// Inverse. Requires |days| <= 146_097_000.
pub(crate) fn civil_from_days(days: i64) -> (i64, u8, u8);
/// `Date.UTC` semantics: every field may overflow and rolls over. Uses i128 inside.
/// None if the result is outside ±MAX_LOCAL_MS.
pub(crate) fn local_ms_from_raw(f: &RawFields) -> Option<i64>;
pub(crate) fn local_ms_from_civil(c: &Civil) -> i64;
/// Requires |local_ms| <= MAX_LOCAL_MS.
pub(crate) fn civil_from_local_ms(local_ms: i64) -> Civil;
pub(crate) fn day_of_week(year: i64, month: u8, day: u8) -> u8;           // 1 = Monday … 7 = Sunday
pub(crate) fn ordinal(year: i64, month: u8, day: u8) -> u16;
pub(crate) fn month_day_from_ordinal(year: i64, ordinal: u16) -> (u8, u8);   // correct inverse (quirk 3)
pub(crate) fn iso_weekday_to_local(iso_weekday: u8, start_of_week: u8) -> u8;
pub(crate) fn first_week_offset(year: i64, min_days: u8, start_of_week: u8) -> i64;
pub(crate) fn weeks_in_week_year(week_year: i64, min_days: u8, start_of_week: u8) -> u8;
pub(crate) fn gregorian_to_week(year: i64, month: u8, day: u8, min_days: u8, start_of_week: u8) -> WeekDate;
/// Returns (year, ordinal); the ordinal is already folded into the right year.
pub(crate) fn week_to_year_ordinal(w: &WeekDate, min_days: u8, start_of_week: u8) -> Option<(i64, i64)>;
/// Validators of R§3.12. Err carries the unit name Luxon reports.
pub(crate) fn validate_gregorian(year: i64, month: i64, day: i64) -> Result<(), Error>;
pub(crate) fn validate_ordinal(year: i64, ordinal: i64) -> Result<(), Error>;
pub(crate) fn validate_week(w: &WeekDate, min_days: u8, start_of_week: u8) -> Result<(), Error>;
pub(crate) fn validate_time(hour: i64, minute: i64, second: i64, millisecond: i64) -> Result<(), Error>;
```

#### 6.4.3 `src/isofmt.rs` and `src/util`

```rust
// isofmt.rs — append to a String, never fail
pub(crate) fn write_date(out: &mut String, year: i32, month: u8, day: u8, extended: bool, precision: DatePrecision);
pub(crate) fn write_time(out: &mut String, c: &Civil, o: &TimeStyle);        // R§5.12 toISOTime body without offset
pub(crate) fn write_offset(out: &mut String, offset_secs: i32, style: OffsetStyle);   // narrow | short | techie
pub(crate) fn write_date_time(out: &mut String, c: &Civil, offset_secs: i32);        // default toISO, used in error text

// util/num.rs
pub(crate) fn pad_int(out: &mut String, value: i64, width: usize, digits: &[char; 10]);   // sign-aware padStart
pub(crate) fn f64_to_i64_trunc(v: f64) -> Option<i64>;
pub(crate) fn js_number_to_string(v: f64) -> String;       // ECMAScript Number::toString (shortest round-trip, JS exponent rules)
pub(crate) fn js_to_fixed_trimmed(v: f64) -> String;       // Duration.toISO helper, always plain decimal
pub(crate) fn round_to(v: f64, digits: u8, mode: Rounding) -> f64;           // Luxon roundTo
/// Intl.NumberFormat-like: shortest decimal of `v`, rounded half away from zero to `max_frac` digits,
/// minimum integer digits, optional sign display, numbering system digits.
pub(crate) fn format_decimal(out: &mut String, v: f64, min_int: usize, max_frac: u8, sign: SignDisplay, digits: &[char; 10], decimal_sep: char);

// util/cursor.rs — the only way parsers read input
pub(crate) struct Cursor<'a> { bytes: &'a [u8], pos: usize }
impl<'a> Cursor<'a> {
    pub(crate) fn new(s: &'a str) -> Self;
    pub(crate) fn peek(&self) -> Option<u8>;
    pub(crate) fn bump(&mut self) -> Option<u8>;
    pub(crate) fn eat(&mut self, b: u8) -> bool;
    pub(crate) fn eat_any(&mut self, set: &[u8]) -> Option<u8>;
    pub(crate) fn digits_exact(&mut self, n: usize) -> Option<i64>;          // n <= 18
    pub(crate) fn digits_range(&mut self, min: usize, max: usize) -> Option<(i64, usize)>;
    pub(crate) fn take_while(&mut self, max: usize, pred: impl Fn(u8) -> bool) -> &'a [u8];
    pub(crate) fn is_eof(&self) -> bool;
    pub(crate) fn pos(&self) -> usize;
    pub(crate) fn reset(&mut self, pos: usize);                              // only to a value returned by pos()
    pub(crate) fn rest(&self) -> &'a [u8];
}

// format/tokens.rs
pub(crate) fn tokenize(fmt: &str) -> Vec<FormatToken>;        // R§5.1, exact; O(len)
```

#### 6.4.4 `src/zone/mod.rs`

The `Zone` trait, `TimeZone`, `ToZone`, `LocalResolution`, `ZoneKind` are as in section 5.8. Internal additions:

```rust
pub(crate) enum ZoneRepr { Fixed(FixedOffsetZone), Iana(IanaZone), System(SystemZone), Custom(Arc<dyn Zone>) }
impl TimeZone {
    pub(crate) fn repr(&self) -> &ZoneRepr;
    /// Offset with the custom-zone result validated against MAX_OFFSET_SECS.
    pub(crate) fn offset_checked(&self, ts: i64) -> Result<i32, Error>;
    pub(crate) fn resolve_local_checked(&self, local_ms: i64) -> Result<LocalResolution, Error>;
}
/// Luxon normalizeZone for strings, against an explicit context (no global read).
pub(crate) fn parse_zone_spec(spec: &str, ctx: &Ctx) -> Result<TimeZone, Error>;
/// The generic probing implementation behind `Zone::resolve_local`.
pub(crate) fn resolve_local_by_probing(zone: &dyn Zone, local_ms: i64) -> LocalResolution;
```

Interface that **WP1 implements** and everyone else calls only through `IanaZone`/`SystemZone`/`Zone`:

```rust
// zone/iana.rs
pub(crate) struct TzInfo { /* transitions: Box<[i64]>, type_idx: Box<[u8]>, types: Box<[LocalType]>,
                              abbrevs: Box<str>, footer: Option<PosixTz>, version: u8 */ }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LocalType { pub utoff: i32, pub is_dst: bool, pub abbr_start: u16, pub abbr_len: u8 }
#[derive(Debug, Clone, Copy)]
pub(crate) struct OffsetInfo<'a> { pub utoff: i32, pub is_dst: bool, pub abbr: &'a str }
impl TzInfo {
    pub(crate) fn offset_at(&self, unix_secs: i64) -> OffsetInfo<'_>;
    pub(crate) fn resolve_local(&self, local_secs: i64) -> LocalResolutionSecs;
    pub(crate) fn has_dst_rule(&self) -> bool;
}
// zone/tzif.rs
pub(crate) fn parse_tzif(bytes: &[u8]) -> Result<TzInfo, TzDataError>;
// zone/posix.rs
pub(crate) struct PosixTz { /* std, dst: Option<(…)> */ }
pub(crate) fn parse_posix_tz(s: &[u8]) -> Result<PosixTz, TzDataError>;
impl PosixTz { pub(crate) fn offset_at(&self, unix_secs: i64) -> OffsetInfo<'_>; }
// zone/db.rs
pub(crate) fn validate_zone_name(name: &str) -> Result<(), TzDataError>;
pub(crate) fn load_zone(name: &str, source: &TzSource) -> Result<(Arc<str> /*canonical name*/, Arc<TzInfo>, TzDataSource), TzDataError>;
pub(crate) fn list_zones(source: &TzSource, max: usize) -> Vec<String>;
pub(crate) fn reset_cache();
// zone/system.rs
pub(crate) fn detect_system_zone(source: &TzSource) -> (TimeZone /*Iana or UTC*/, SystemZoneDetection);
```

Interface that **WP7 implements** in `zone/names.rs`:

```rust
pub(crate) fn offset_name(zone_name: &str, info: &OffsetInfo<'_>, format: OffsetNameFormat, locale: &Locale) -> String;
```

#### 6.4.5 `src/locale/mod.rs`

```rust
type S = std::borrow::Cow<'static, str>;

/// All data xtime needs for one locale. Built-in locales are `static`s; user locales own their strings.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct LocaleData {
    pub tag: S,                                  // "en-US"
    pub months: NameForms<12>,                   // January first
    pub weekdays: NameForms<7>,                  // Monday first
    pub meridiems: [S; 2],                       // AM, PM
    pub eras: [[S; 2]; 3],                       // [short, long, narrow] x [BC, AD]
    pub week: WeekSettings,
    pub numbering: NumberingSystem,
    pub hour_cycle: HourCycle,                   // H12 or H23
    pub decimal_separator: char,
    pub group_separator: S,                      // "," ; used by to_human and relative time, as Intl does
    pub min_grouping_digits: u8,                 // 1 for en, 2 for es/pt-PT style
    pub patterns: PresetPatterns,
    pub relative: RelativeData,
    pub units: UnitData,
    pub lists: [ListPattern; 3],                 // long, short, narrow
    pub plural: PluralRule,
}
#[derive(Debug, Clone)]
pub struct NameForms<const N: usize> {
    pub format: Widths<N>,                       // "августа"
    pub standalone: Widths<N>,                   // "август"
}
#[derive(Debug, Clone)]
pub struct Widths<const N: usize> { pub long: [S; N], pub short: [S; N], pub narrow: [S; N] }

/// Patterns in xtime token syntax (R§5.2 tokens, quotes for literals). No macro tokens inside.
#[derive(Debug, Clone)]
pub struct PresetPatterns {
    pub date_short: S, pub date_med: S, pub date_med_with_weekday: S, pub date_full: S, pub date_huge: S,
    pub time_simple: S, pub time_with_seconds: S,            // locale's default hour cycle
    pub time_24_simple: S, pub time_24_with_seconds: S,
    pub time_12_simple: S, pub time_12_with_seconds: S,      // used when hour12 is forced
    pub zone_join: S,                                        // "{0} {1}": time, zone name
    pub datetime_join_short: S,                              // "{1}, {0}": date, time
    pub datetime_join_med: S,
    pub datetime_join_full: S,                               // "{1} 'at' {0}"
    pub datetime_join_huge: S,
    pub datetime_med_with_weekday: S,                        // not derivable from the others in every locale
    pub range_separator: S,                                  // " – "
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluralCategory { Zero, One, Two, Few, Many, Other }
#[derive(Debug, Clone, Copy)]
pub enum PluralRule { OneOther, ZeroOneIsOne /*fr, pt*/, Slavic /*ru*/, NoPlural /*ja*/, Custom(fn(f64) -> PluralCategory) }
/// One string per plural category; missing categories fall back to `other`.
#[derive(Debug, Clone)]
pub struct PluralForms { pub zero: Option<S>, pub one: Option<S>, pub two: Option<S>, pub few: Option<S>, pub many: Option<S>, pub other: S }
#[derive(Debug, Clone)]
pub struct RelativeData {
    /// [years, quarters, months, weeks, days, hours, minutes, seconds] x [long, short, narrow];
    /// each pattern contains `{0}` for the number.
    pub future: [[PluralForms; 3]; 8],
    pub past: [[PluralForms; 3]; 8],
    /// numeric:"auto" words for -1, 0, +1 for [years, quarters, months, weeks, days] x [long, short, narrow].
    pub auto: [[[Option<S>; 3]; 3]; 5],
}
#[derive(Debug, Clone)]
pub struct UnitData { /// 9 units (Unit order, quarters unused) x [long, short, narrow]; pattern contains `{0}`.
    pub units: [[PluralForms; 3]; 9] }
#[derive(Debug, Clone)]
pub struct ListPattern { pub pair: S, pub start: S, pub middle: S, pub end: S }   // "{0}, {1}"

/// Per-value locale configuration carried by DateTime and Duration.
#[derive(Debug, Clone)]
pub(crate) struct LocaleConfig {
    pub locale: Locale,                              // resolved handle
    pub specified: bool,                             // Luxon specifiedLocale != null
    pub numbering: Option<NumberingSystem>,
    pub calendar: Option<Calendar>,
    pub week: Option<WeekSettings>,
}
impl LocaleConfig {
    pub(crate) fn from_options(o: &LocaleOptions, ctx: &Ctx) -> Result<LocaleConfig, Error>;   // R§2.5
    pub(crate) fn merged(&self, o: &LocaleOptions, ctx: &Ctx) -> Result<LocaleConfig, Error>;  // Luxon Locale.clone
    pub(crate) fn equals(&self, other: &LocaleConfig) -> bool;                                  // tag, numbering, calendar
    pub(crate) fn digits(&self) -> [char; 10];
    pub(crate) fn week_settings(&self) -> WeekSettings;      // explicit, else region table, else ISO
    pub(crate) fn data(&self) -> &LocaleData;
}
pub(crate) fn parse_locale_tag(tag: &str) -> Result<ParsedTag, Error>;   // language, script, region, -u-nu, -u-ca; strips -x-
```

Interface that **WP7 implements**:

```rust
// locale/en.rs
pub(crate) static EN_US: LocaleData;  pub(crate) static EN_GB: LocaleData;
// locale/data/mod (feature "locales")
pub(crate) fn builtin(tag_lowercase: &str) -> Option<&'static LocaleData>;
// locale/plural.rs
pub(crate) fn plural_category(rule: PluralRule, n: f64) -> PluralCategory;
// locale/week.rs
pub(crate) fn week_settings_for_region(region: Option<&str>) -> WeekSettings;
// locale/calendar.rs
pub(crate) fn calendar_year(cal: Calendar, gregorian_year: i32) -> i32;
pub(crate) fn calendar_era_name(cal: Calendar, gregorian_year: i32, width: TextWidth, data: &LocaleData) -> String;
```

#### 6.4.6 `src/settings.rs`

```rust
#[derive(Clone)]
pub(crate) struct Ctx {
    pub clock: Clock,                      // Arc<dyn Fn() -> i64 + Send + Sync> or System
    pub default_zone: TimeZone,
    pub default_locale: Option<Locale>,
    pub default_numbering: Option<NumberingSystem>,
    pub default_calendar: Option<Calendar>,
    pub default_week: Option<WeekSettings>,
    pub cutoff_year: u8,
    pub disambiguation: Disambiguation,
    pub tz_source: TzSource,
}
impl Ctx { pub(crate) fn now(&self) -> i64; }           // clamped to ±MAX_TS
pub(crate) fn ctx() -> Ctx;                             // thread scope, then global, then defaults
```

#### 6.4.7 Interfaces between work packages

These are declared by phase 0 (as stubs) in the files of their eventual owners.

```rust
// ---- WP2 provides (src/datetime) ------------------------------------------------------------
impl DateTime {
    /// The only raw constructor. Checks |ts| <= MAX_TS, computes offset and civil fields.
    pub(crate) fn from_ts(ts: i64, zone: TimeZone, loc: LocaleConfig) -> Result<DateTime, Error>;
    pub(crate) fn civil(&self) -> &Civil;
    pub(crate) fn loc(&self) -> &LocaleConfig;
    pub(crate) fn local_ms(&self) -> i64;
    pub(crate) fn week_date(&self, min_days: u8, start_of_week: u8) -> WeekDate;
    pub(crate) fn with_loc(&self, loc: LocaleConfig) -> DateTime;
}
/// What a parser hands to the creation engine (Luxon parseDataToDateTime + fromObject).
pub(crate) struct ParsedFields {
    pub fields: DateObject,
    pub zone: Option<TimeZone>,            // zone found in the text
    pub specific_offset: Option<i32>,      // seconds; the offset guess (Luxon specificOffset)
}
pub(crate) struct CreateParams<'a> {
    pub ctx: &'a Ctx,
    pub opts: &'a DateTimeOptions,
    pub override_now: Option<i64>,         // Interval.fromISO passes the start instant
    pub format_name: &'static str,         // "ISO 8601", "RFC 2822", "HTTP", "SQL", or the format string
    pub input: &'a str,
}
/// fromObject with all of R§3.4, used by from_object and by every parser.
pub(crate) fn from_fields(p: &ParsedFields, cp: &CreateParams<'_>) -> Result<DateTime, Error>;
/// Luxon fixOffset plus policy. `guess` is an offset in seconds or None (policy decides).
pub(crate) fn resolve_local(zone: &TimeZone, local_ms: i64, guess: Option<i32>, policy: Disambiguation, ctx: &Ctx)
    -> Result<(i64 /*ts*/, i32 /*offset*/, bool /*was_hole*/), Error>;

// ---- WP3 provides (src/duration) ------------------------------------------------------------
impl Duration {
    pub(crate) fn from_values(values: [Option<f64>; 9], loc: LocaleConfig, accuracy: ConversionAccuracy, matrix: Matrix) -> Duration;
    pub(crate) fn values(&self) -> &[Option<f64>; 9];
    pub(crate) fn loc(&self) -> &LocaleConfig;
}
pub(crate) fn casual_millis(values: &[Option<f64>; 9]) -> f64;      // to_millis with the casual matrix (adjustTime)

// ---- WP4 provides (src/format) --------------------------------------------------------------
pub(crate) fn format_with_tokens(dt: &DateTime, tokens: &[FormatToken], loc: &LocaleConfig, allow_z: bool) -> String;
pub(crate) fn preset_pattern(fmt: &FormatOptions, loc: &LocaleConfig) -> Option<String>;   // token string for a preset
pub(crate) fn macro_expansion(token: &str, loc: &LocaleConfig) -> Option<Vec<FormatToken>>; // for from_format (L382)
pub(crate) fn format_parts(dt: &DateTime, fmt: &FormatOptions, loc: &LocaleConfig) -> Vec<FormatPart>;

// ---- WP5 provides (src/parse) ---------------------------------------------------------------
pub(crate) fn parse_iso_date_time(text: &str) -> Option<ParsedFields>;          // R§5.5
pub(crate) fn parse_iso_interval_end(text: &str) -> Option<ParsedFields>;       // R§5.11 abbreviated forms, then full
pub(crate) fn parse_data_to_date_time(parsed: Option<ParsedFields>, cp: &CreateParams<'_>) -> Result<DateTime, Error>;   // R§5.6
```

`Duration::from_iso` and `Duration::from_iso_time` have their own small grammars inside `src/duration/iso.rs` (WP3), so the duration layer never calls the parse layer.

---

## 7. Algorithms

Where the research report transcribes a Luxon algorithm, the instruction is "implement R§x exactly"; this section adds what Rust needs on top.

### 7.1 Calendar primitives (`math.rs`)

Howard Hinnant's era-based algorithms on `i64`:

```
days_from_civil(y, m, d):
    y' = y - (m <= 2)
    era = floor_div(y', 400);  yoe = y' - era*400                      // 0..399
    doy = (153*(m > 2 ? m-3 : m+9) + 2)/5 + d - 1                      // 0..365
    doe = yoe*365 + yoe/4 - yoe/100 + doy                              // 0..146096
    return era*146097 + doe - 719468

civil_from_days(z):
    z += 719468;  era = floor_div(z, 146097);  doe = z - era*146097
    yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365
    doy = doe - (365*yoe + yoe/4 - yoe/100);  mp = (5*doy + 2)/153
    d = doy - (153*mp + 2)/5 + 1;  m = mp < 10 ? mp+3 : mp-9;  y = yoe + era*400 + (m <= 2)
```

Range proof: callers guarantee `|y| ≤ 400 000`, so `|era*146097| < 1.5e8`; every product fits `i64` with more than 40 bits to spare.

`local_ms_from_raw` reproduces `Date.UTC` rollover (R§3.1) in `i128`:

```
ym   = year*12 + (month - 1)                 // i128
y    = floor(ym / 12);  m = ym mod 12 + 1     // reject |y| > 400 000 → None
days = days_from_civil(y, m, 1) + (day - 1)
ms   = days*86_400_000 + hour*3_600_000 + minute*60_000 + second*1000 + millisecond
return ms if |ms| <= MAX_LOCAL_MS else None
```

Each input is an `i64`, so each term is below 2^127. `None` maps to Luxon's `"invalid input"`.

Week functions are R§3.10 verbatim. `month_day_from_ordinal` uses the correct inverse (largest month whose cumulative offset is below the ordinal).

### 7.2 Local time to instant (`datetime/resolve.rs`)

```
resolve_local(zone, local_ms, guess, policy, ctx):
    if policy == LuxonCompat and guess is None:
        guess = zone.offset_checked(ctx.now())
    if guess is Some(o):
        return fix_offset(local_ms, o, zone)            // R§3.2 verbatim, in seconds; at most 3 offset lookups
    match zone.resolve_local_checked(local_ms):
        Unique{ts, off}                 → (ts, off, was_hole = false)
        Ambiguous{earlier, later}       → Earlier: earlier | Later: later | Reject: Err(AmbiguousTime)
        Gap{offset_before, offset_after}→ Reject: Err(NonexistentTime)
                                          otherwise (local_ms - offset_before*1000, offset_after, was_hole = true)
```

Which callers pass a guess (this is the full rule set, and it is deterministic):

| Caller | Guess | Result in an overlap |
|---|---|---|
| `local`, `utc`, `from_object`, all parsers | none (policy) | earlier instant by default |
| `from_format` with a `Z` token | the parsed offset | that offset, as Luxon |
| `set`, `start_of`, `end_of`, calendar part of `plus`/`minus` | the value's current offset | current offset is kept if valid, as Luxon |
| `set_zone_keep_local` | target zone's offset at the current instant | as Luxon |

A gap is always resolved forward by the gap length with `was_hole() == true`, which is Luxon's behaviour, unless the policy is `Reject`.

Generic zones (`resolve_local_by_probing`, the provided trait method): take `oE = offset(local − 24 h)` and `oL = offset(local + 24 h)`; candidates `c1 = local − oE`, `c2 = local − oL`; a candidate is valid when `offset(c) ` equals the offset it was built from. Both valid and different → `Ambiguous` (smaller instant first); one valid → `Unique`; none → `Gap{oE, oL}`; if `oE == oL` and invalid (two transitions inside 48 h), fall back to `fix_offset` with `oE`. At most six lookups.

IANA zones (`TzInfo::resolve_local`) are exact: binary-search the transitions that fall inside `[local − 26 h, local + 26 h]` (UTC), collect the distinct offsets in force there (plus the footer's standard and daylight offsets when the window reaches past the last transition; capped at 8), test each candidate `local − o`, dedupe and sort. For a gap, the skipped transition `T` is the one with `T + before ≤ local < T + after`.

### 7.3 `set`, `plus`, `minus`, `start_of`, `end_of`

R§3.5, R§3.6, R§3.7 verbatim, with:

- `trunc`/`frac` of each calendar unit through `f64_to_i64_trunc`; a value beyond ±9.0e15 gives `Err(InvalidInput)` before any arithmetic.
- field assembly through `RawFields` and `local_ms_from_raw` (no overflow possible);
- the fractional remainder converted with the **casual** matrix (`duration::casual_millis`) and added with `checked_add`; the sum is truncated toward zero to whole milliseconds, as JS `Date` does;
- `end_of(u)` is literally `plus({u: 1}).start_of(u).minus(1 ms)`.

### 7.4 `diff`

R§3.8 verbatim (`highOrderDiffs` with its cursor and high-water logic, the fractional lowest unit relative to that unit's actual length, exact milliseconds for time units through `shift_to`). Results are `f64` so values such as `1.388063524590164` match bit for bit. `dayDiff` compares local calendar dates by day number (`days_from_civil` of each value's civil fields), which equals Luxon's `toUTC(0, keepLocalTime).startOf("day")` subtraction.

### 7.5 Duration: `shift_to`, `normalize`, `rescale`, `as_unit`

R§4.4 four passes verbatim, including `snapFloatingPoint` (`4 * f64::EPSILON * max(1, |r|)`), JS `%` (Rust `%` on `f64` has the same sign rule), `trunc`, and the leftover step that is deliberately not snapped. `normalize`, `shift_to_all`, `rescale`, `remove_zeros` per R§4.5. Matrices per R§4.2, built from the exact expressions (`146097.0/400.0`, `146097.0/4800.0`) so the constants round the same way as in JS.

Known unavoidable difference: Luxon iterates a JS object in insertion order in pass 1; xtime stores units in canonical order. The research report notes this can only change the last bit of a float sum in rare cases. Tests use canonical-order inputs for bit-exact checks.

### 7.6 Duration text

- `to_iso`: R§4.7, with `num()` replaced by `js_number_to_string` for ordinary magnitudes and plain decimal expansion for huge or tiny ones (quirk 8 fixed: never an exponent).
- `from_iso`: one pass with `Cursor`. Optional `-`, `P`, then the designators in the fixed order `Y M W D`, optional `T`, then `H M S`. Each number is `-?` plus 1–20 digits plus an optional fraction of 1–20 digits (`.` only, or `.`/`,` for seconds), converted with `str::parse::<f64>` on the validated ASCII slice. Sign and millisecond rules per R§5.10.
- `from_iso_time`: its own 15-line grammar in `duration/iso.rs` (`T? hh [:? mm [:? ss [(.|,) 1–30 digits]]]`), no range checks, per R§5.10.
- `to_format`: R§4.9. Padding width equals the token length, so output size is linear in the format length.
- `to_human`: R§4.10 with `LocaleData.units` (plural form selected by `plural_category`), `format_decimal` with at most three fraction digits and locale grouping, joined with `LocaleData.lists`. English strings per R§8 (`1 year`, `2 yrs`, `2y`; list styles narrow `a, b, c`, long `a, b, and c`, short `a, b, & c`).

### 7.7 TZif parsing (`zone/tzif.rs`)

Input is a byte slice of at most `MAX_TZIF_FILE`. All reads go through a bounds-checked reader (`get(range)`, `u32::from_be_bytes` on fixed arrays); all size computations use `checked_mul`/`checked_add` on `usize`.

1. Header: magic `TZif`, version byte in `{0, '2', '3', '4'}`, 15 reserved bytes, six big-endian `u32` counts (`isutcnt, isstdcnt, leapcnt, timecnt, typecnt, charcnt`).
2. Count limits: `timecnt ≤ 4096`, `1 ≤ typecnt ≤ 256`, `1 ≤ charcnt ≤ 1024`, `leapcnt ≤ 4096` for skipping purposes, `isutcnt` and `isstdcnt` each 0 or `typecnt`.
3. Version ≥ 2: compute the v1 body length (`timecnt*4 + timecnt + typecnt*6 + charcnt + leapcnt*8 + isstdcnt + isutcnt`), skip it, read the second header, apply the same limits, and parse the 64-bit body (`timecnt*8 + timecnt + typecnt*6 + charcnt + leapcnt*12 + …`). Version 0: parse the 32-bit body.
4. Validation: transition times strictly ascending; every type index `< typecnt`; every `utoff` within −89 999..=93 599; `isdst` is 0 or 1; every abbreviation index `< charcnt` with a NUL terminator inside the table, at most 16 bytes long, ASCII graphic characters only; `leapcnt` must be 0 (else `LeapSecondsUnsupported`).
5. Footer (version ≥ 2): `\n`, at most `MAX_TZIF_FOOTER` ASCII bytes, `\n`. Empty footer is allowed. Otherwise parse with `parse_posix_tz`; a footer that does not parse makes the file `Malformed`.
6. Trailing bytes after the footer are an error.

Offset lookup: binary search for the last transition `≤ t`. Before the first transition: the first non-DST type that appears, else type 0 (RFC 8536 §3.2 guidance). After the last transition: the footer rule if present, else the last transition's type. With no transitions: footer if present, else type 0.

The parsed `TzInfo` stores boxed slices; its size is bounded by the count limits (about 45 KB worst case).

### 7.8 POSIX TZ strings (`zone/posix.rs`)

Grammar (iterative, single pass, input ≤ 256 bytes):

```
tz     = name offset [ name [offset] [ "," rule "," rule ] ]
name   = 3+ ASCII letters | "<" 3+ of [A-Za-z0-9+-] ">"          (at most 16 characters)
offset = ["+"|"-"] h[h[h]] [":" mm [":" ss]]                      (hours ≤ 24 for zone offsets; POSIX sign: positive is west)
rule   = date ["/" time]
date   = "J" 1..365 | 0..365 | "M" 1..12 "." 1..5 "." 0..6
time   = ["+"|"-"] h[h[h]] [":" mm [":" ss]]                      (−167..=167 hours, RFC 8536 v3 extension; default 02:00:00)
```

A daylight name without rules uses `,M3.2.0,M11.1.0`. Daylight offset defaults to standard + 1 h.

Evaluation of `offset_at(t)`: let `y` be the civil year of `t + std_offset`. For each of `y−1`, `y`, `y+1` compute the daylight interval `[start_y, end_y)` in UTC, where `start = date_start(y) + time_start − std_offset` and `end = date_end(y) + time_end − dst_offset`; if `end < start` (southern hemisphere) the interval runs from `start_y` to `end_{y+1}`. `t` is in daylight time iff it lies in one of the (at most three) intervals. Three years are checked because rule times of up to ±167 h and the offsets themselves can move a transition across a year boundary. `Mm.w.d` uses `day_of_week` of the first of the month; week 5 means "last". All values are bounded (`|y| ≤ 300 000`), so plain `i64` arithmetic is provably in range.

### 7.9 Zone database and system zone (`zone/db.rs`, `zone/system.rs`)

Name handling for anything that is treated as an IANA name (API strings, `[zone]` in ISO text, SQL and `z` tokens, `TZ`, `/etc/timezone`):

1. `validate_zone_name`: 1–255 bytes; at most 4 `/`-separated components; each component 1–64 bytes of `[A-Za-z0-9._+-]`, not starting with `.` or `-`; so no `..`, no empty component, no leading `/`, no backslash, colon, NUL or whitespace. Reserved names `localtime`, `posixrules`, `posix/…`, `right/…` and anything ending in `.tab`, `.zi`, `.list` are rejected.
2. Canonical casing: look the name up case-insensitively in the embedded index (when compiled in). On a miss with a filesystem source, walk the components with `read_dir` and an ASCII case-insensitive comparison (at most 4 directory reads, each capped at 4 096 entries).
3. Filesystem load: `path = root.join(canonical components)`; `canonicalize(path)` must stay under `canonicalize(root)`; `metadata` must say regular file with length ≤ `MAX_TZIF_FILE`; read with `File::take(MAX_TZIF_FILE + 1)`; parse.
4. Cache: `RwLock<HashMap<(source id, lowercase name), (Arc<str>, Arc<TzInfo>)>>`, successful loads only, capped at `MAX_ZONE_CACHE`; when full, new zones are simply not cached.

System zone detection, in order, each step validated as above:

1. `TZ` (≤ `MAX_ENV_VALUE` bytes, valid UTF-8): strip a leading `:`; an absolute path is accepted only if it canonicalizes to a file inside the zoneinfo root, from which the name is derived; otherwise try it as an IANA name; otherwise as a POSIX TZ string (zone name = the string); otherwise ignore.
2. `/etc/localtime` as a symlink: the target's components after the last `zoneinfo/` are the name.
3. `/etc/timezone` first line (Debian).
4. `/etc/localtime` content parsed as TZif, reported under the name `Etc/Unknown`.
5. UTC, with `SystemZoneDetection::FallbackUtc`.

The result is cached until `Settings::reset_caches()`. With `TzSource::Embedded`, steps 2–4 are skipped and step 1 accepts only names and POSIX strings.

### 7.10 `to_format` (`format/datetime.rs`)

Tokenizer R§5.1 (phase 0). Token table R§5.2, a single `match` on the token text; anything unmatched is emitted verbatim. Numbers through `pad_int` with the numbering system's digits. Names from `LocaleData` (format or standalone form as the token dictates). `ZZZZ`/`ZZZZZ` through `Zone::offset_name`. Macro tokens expand to the locale's preset pattern and are formatted by the same routine with macros disabled (one level, no recursion). `yy` is the last two digits of the decimal year string, as Luxon. Calendar-dependent tokens (`y`, `G`) consult `locale/calendar.rs` when an output calendar is set.

Locale choice: the value's explicitly specified locale, else the default locale setting, else `en-US`; macro tokens use the same locale as the rest of the string.

### 7.11 `to_locale_string`, `to_locale_parts`, presets

1. Normalize the option bag. If it equals one of the 22 presets, take that preset's pattern from `LocaleData.patterns` (date pattern, time pattern chosen by `hour_cycle`/`hour12`/locale default, joined by the matching `datetime_join_*`, zone name appended through `zone_join`).
2. Otherwise best fit: split into date fields and time fields. For the date part choose, among the five stored date patterns, the one with the smallest distance (missing requested field: 10; extra field: 5; width mismatch: 1), delete tokens for fields not requested together with the literal run that precedes them (or follows, for the first token), and rewrite each remaining token to the requested width. Same for time. Join as in step 1. Add era and zone name when requested.
3. Format the pattern into typed parts (`FormatPart`); `to_locale_string` concatenates them, `to_locale_parts` returns them.

`en-US` patterns reproduce the ICU 78 strings of R§5.13 exactly, including `'at'` in the FULL and HUGE joins. Fixed-offset and custom zones show their own `offset_name` (`UTC+5:30`), as Luxon does.

`expand_format` and `parse_format_for_opts` return the same patterns with Luxon's parse-oriented substitutions (`yyyyy` for numeric year, `m` for numeric minute) so that `from_format` macro parsing matches R§5.3.

### 7.12 Relative time (`format/relative.rs`)

R§3.11 verbatim: `diffRelative`, `roundTo`, padding, unit list. For `en`/`en-US` the built-in `formatRelativeTime` text (`in 2 hr.`, `tomorrow`, `0 seconds ago` for negative zero) is produced by `EN_US.relative`, whose strings are entered to give exactly those outputs. Other locales use their `RelativeData` and plural rule. Negative zero is tracked explicitly (`f64::is_sign_negative`).

### 7.13 `from_format` (`parse/tokens.rs`)

Compile: tokenize, expand macros (`format::macro_expansion`), map each token to a matcher unit:

| Unit | Luxon regex | Choices, in priority order |
|---|---|---|
| `Digits{min, max}` | `\d{min,max}` | longest first, down to `min` |
| `OneOf(names)` | alternation of names | list order; a name matches case-insensitively, with an optional `.` where the name has one and any whitespace for a space |
| `Offset{colon}` | `([+-]\d{1,2})(?::(\d{2}))?` or without colon | 2-digit hour before 1-digit; with minutes before without |
| `ZoneName` | `[a-z_+-/]{1,256}?` plus digits (quirk 13) | shortest first |
| `Space` | `[^\S\n\r]` | one character |
| `Literal(text)` | escaped text | exactly one, case-insensitive |

Match: the whole input must be consumed (`^…$`). The engine is an iterative depth-first search over `(token index, input position)` with an explicit stack and a **failure memo** (bit set of `tokens × (len + 1)` states). Since no unit depends on earlier captures, a state that failed once always fails, so each state is expanded at most once and the search returns the same match a backtracking regex would (same priority order) in `O(tokens × len × choices)` time. A step budget of 4 000 000 is a second line of defence; exceeding it yields `Unparsable`. Input positions are always character boundaries taken from `char_indices`.

Digits are ASCII `0-9` for `latn` and the numbering system's ten code points otherwise. Post-processing (`q`, meridiem and 12-hour check, era, `u` fractions, `Z`/`z`, the `a`+`H` conflict, two-digit years) is R§5.3 step 5; then `parse_data_to_date_time`.

`from_format_explain` returns the same intermediate data; `pattern` is a readable rendering of the units (for example `(\d{1,2})(/)(\d{1,2})`), not a compiled regex.

### 7.14 ISO, RFC 2822, HTTP, SQL parsers

All work on bytes through `Cursor`, reject input longer than `MAX_TEXT_INPUT` first, never recurse, and never index.

The Luxon grammars are small regular expressions with nested optional groups. Each is implemented as a fixed list of variants tried in the regex's priority order; a variant is one straight-line function. Total work is (number of variants, a constant below 40) × (input length).

- **ISO date-time (R§5.5).** Four top-level forms in order: calendar date, week date, ordinal date, time only. Calendar date variants: year-month-day, year-month, year; each must be followed by end of input or `T`/`t` plus a time. This ordering yields `2016200` → ordinal, `201605` → year and month, `0924` → year 924. Time variants: `hh[:mm[:ss[.frac]]]` longest first, then offset (`Z`, `±hh:mm`, `±hhmm`, `±hh`), then optional `[zone]`. Fraction: 1–30 digits, the first three are the milliseconds (digit truncation; verified equal to Luxon's float formula for all 1–3 digit inputs). Bracketed zone: validated with `validate_zone_name`; additionally `[+hh:mm]` is accepted (quirk 24).
- **RFC 2822 (R§5.7).** Pre-pass in one loop: parenthesized comments without nesting, `\n`, `\t` become a space; runs of whitespace collapse; trim. Then the single form with optional weekday and optional seconds; obsolete zone names from a fixed table.
- **HTTP (R§5.8).** Three fixed-layout forms tried in order.
- **SQL (R§5.9).** Date, optional space and time, optional space, offset or zone name; or time alone.
- **Interval (R§5.11).** Split at the first `/` that is not inside `[...]` (quirk 11), then start/end/duration combinations as in the report, with the start's instant as `override_now`.

Every parser returns `ParsedFields`; `parse_data_to_date_time` applies R§5.6 (interpretation zone, `set_zone`, final `setZone`).

---

## 8. Edge cases and quirk decisions

### 8.1 Edge-case rules

| Case | Rule |
|---|---|
| DST gap | forward by the gap length, `was_hole() == true` (R§7.2 rows 1–5, 17). `Disambiguation::Reject` returns `NonexistentTime`. |
| DST overlap, creation and parsing | earlier instant by default; `Later`, `Reject`, `LuxonCompat` selectable. Differs from Luxon only in that Luxon's answer depends on the current date (R§7.2 row 9). |
| DST overlap, `set`/`plus`/`start_of` | current offset kept when valid (R§7.2 rows 10, 11). |
| Time math across DST | exact milliseconds; calendar math keeps wall time (R§7.2 rows 6–8, 15). |
| Midnight gap (São Paulo) | start of day is 01:00. |
| Month-end clamp | in `plus`/`minus` always; in `set` when `day` is not given (R§7.3 rows 2–6, 20). |
| Higher units first in `plus` | years, quarters, months, then clamp, then weeks and days, then time (R§7.3 rows 7–10). |
| Fractional calendar units | integer part calendar, fraction through the casual matrix (R§7.3 rows 12–14). |
| Leap years, year 0, negative years, years 0–99 | proleptic Gregorian; year 0 is leap; no 1900 remapping (R§7.3 rows 15–18). |
| Extended years in ISO | `+010000`, `-000001`, `0000`, `0099` (R§5.12). |
| Range | ±8.64e15 ms inclusive; one beyond is `TimestampOutOfRange` from `from_millis` and `InvalidInput` from arithmetic (R§7.1 rows 13–16). |
| Hour 24 | accepted only as `24:00:00.000`, meaning next midnight. |
| Leap second `:60` | `UnitOutOfRange` by default, as Luxon. `LeapSecondPolicy::Clamp` maps `:60` to `:59` (extension). |
| Fractional seconds in input | truncated to milliseconds, never rounded. |
| Fractional seconds in output | `toISO` prints three digits; `Duration::to_iso` rounds seconds to three decimals with Luxon's `roundTo`. |
| `from_seconds(f64)` | `trunc(s * 1000)` after a finiteness and range check. |
| Week-year boundaries | R§3.10 examples (2005-01-01 → 2004-W53-6, 2008-12-29 → 2009-W01-1, and so on); locale weeks with first day and minimal days. |
| Week 53 that does not exist | `UnitOutOfRange` with unit `week`. |
| Mixed-sign durations | allowed and preserved; `shift_to` signs per R§4.4, including the fractional remainder case. |
| Negative zero | `negate` never produces it; relative time uses it deliberately for "0 seconds ago". |
| Non-finite duration values | rejected at construction and after arithmetic (`InvalidArgument`). |
| Empty interval | valid; `is_empty()`, `count` 0, `contains` nothing, `split_by` yields nothing. |
| Abutting intervals | `intersection` is `None`; `merge` joins them. |
| `split_by` with a zero duration | yields nothing (Luxon). With a duration that does not advance (negative, or rounding to no progress) | `Err(InvalidArgument)`; Luxon loops forever here. |
| Sub-minute offsets (LMT) | exact internally; ISO output truncates to minutes; `Z` token prints `+0:17` (R§3.3). |
| Two-digit years | cutoff setting, stored modulo 100 (R§7.5 row 23). |
| Unknown locale | falls back along the tag, then `en-US`; `locale()` still reports the requested tag. |
| Zone names | case-insensitive, canonical casing reported. |
| Missing tzdata | `UnsupportedZone` with `detail: Some(NoDatabase)`; UTC and fixed zones unaffected. |

### 8.2 The 25 Luxon quirks

| # | Quirk | Decision | Reason |
|---|---|---|---|
| 1 | `set()` does not validate; values roll over | Both | `set` copies Luxon (parity, and `start_of` relies on it); `set_checked` validates |
| 2 | `set({quarter})` ignored; `get("months")` undefined | Fix | typed fields make both unrepresentable; `DateObject::from_pairs` rejects `quarter` with `InvalidUnit`; `DateField::from_str` normalizes plurals |
| 3 | `uncomputeOrdinal` returns January + ordinal | Fix | correct inverse; no observable difference |
| 4 | Overlap resolution depends on the current time | Both | deterministic default; `Disambiguation::LuxonCompat` reproduces Luxon's rule |
| 5 | Fractional-minute offsets | Copy output, fix types | seconds internally; printed forms identical to Luxon; `offset_seconds()` added |
| 6 | `reconfigure({conversionAccuracy})` keeps the old matrix | Fix | documented intent is to switch; a custom matrix is kept only when no accuracy is given |
| 7 | `Duration#toFormat` floors by default | Copy | visible, documented behaviour; `floor: false` exists |
| 8 | `toISO` prints `1e+21`; `P`/`PT` parse; weeks mixed with other units | Fix exponent, copy the rest | exponents are not ISO 8601; lenient parsing and week mixing are harmless and expected by Luxon users |
| 9 | `fromISOTime` has no range checks | Copy | the result is a duration, where `25:00` is meaningful |
| 10 | `shiftTo` can leave a fractional opposite-sign remainder | Copy | falls out of the exact algorithm; changing it would break bit parity elsewhere |
| 11 | `Interval.fromISO` splits on `/` inside `[Zone/Name]` | Fix | strict superset: only strings Luxon rejects are affected |
| 12 | `Interval.merge` sorts the caller's array | Fix | takes `&[Interval]`, returns a new `Vec` |
| 13 | `fromFormat`: BC negates the year; `z` rejects digits; `X`/`x`/`ZZZZ` not parseable; `S` integer vs `u` fraction; `h` without `a` accepts 0–23 | Copy, except `z` accepts digits | parity for existing formats; the `z` change only makes `Etc/GMT+5` parse |
| 14 | `fromFormat` throws for `a` with `H` | Copy | returned as `Err(ConflictingSpecification)` like every other failure |
| 15 | String weekday always mismatches | Fix | typed integers |
| 16 | `toFormat` defaults to en-US but its macro tokens use the system locale | Fix | one locale per call; no implicit host locale at all |
| 17 | Documentation disagrees with code in three places | Follow the code | parity is measured against behaviour |
| 18 | `toISO({precision: "day"})` still appends the offset | Copy | parity; documented on `IsoOptions::precision` with `include_offset(false)` as the remedy |
| 19 | `Info.hasDST` accepts strings by accident | Fix | `impl ToZone` accepts names on purpose |
| 20 | `until` on an invalid DateTime returns the DateTime | Fix | not representable; `until` returns `Result<Interval>` |
| 21 | `min()`/`max()` without arguments return `undefined` | Copy | `Option::None` |
| 22 | `equals` ignores week settings; `Duration#equals` ignores accuracy | Copy | parity for `equals()`; documented |
| 23 | `fromISO` ignores a numeric offset when `[Zone]` is present | Both | default copies Luxon; `strict_offset(true)` rejects a mismatch as RFC 9557 recommends |
| 24 | `FixedOffsetZone.ianaName` invents `Etc/GMT+5:30` | Fix | whole hours keep `Etc/GMT-3`; other offsets use the RFC 9557 form `+05:30`, which `from_iso` also accepts in brackets |
| 25 | `isEnglish()` case handling; `en-GB` goes through Intl | Fix | tags compared case-insensitively; `en-GB` has its own built-in table |

Summary: 9 copied, 11 fixed, 3 offered both ways, 1 split (quirk 8), 1 follows the code over the docs.

---

## 9. Testing strategy (no dev-dependencies)

Everything runs with `cargo test`. Helpers live in `tests/common/mod.rs` (phase 0).

### 9.1 Determinism

- `common::fixed_ctx()` returns a `SettingsGuard` that pins: clock = 2020-07-15T12:34:56.789Z (the research report's pinned "now"), default zone = `America/New_York`, locale = `en-US`, `TzSource::Embedded`. Because the override is thread-local, tests stay parallel.
- `tz_or_skip!()` returns early from a test (printing `skipped: no tzdb`) when the crate is built without `embedded-tzdb`. No test reads the host zone, host locale or host tzdata except the explicitly named system-source tests in `tests/zone_system.rs`, which skip when `/usr/share/zoneinfo` is absent and assert only structural facts (a zone loads, offsets are in range), never specific historical values.
- Doc examples follow the same rule: fixed zones or UTC, or a hidden `fixed_ctx`-style scope.

### 9.2 Unit tests per module

Each source file's owner writes `#[cfg(test)]` tests for its internals: calendar functions against the R§3.1 and R§3.10 value lists; tokenizer cases of R§5.1; number formatting (`js_number_to_string` against a table of JS outputs, half-away rounding cases such as `0.0625 → 0.063`); matrix values; TZif reader on hand-built byte arrays; POSIX rules for both hemispheres.

### 9.3 Integration tests from the research catalogue

One file per area (`tests/datetime_create.rs`, `datetime_dst.rs`, `datetime_math.rs`, `datetime_diff.rs`, `parse_iso.rs`, `parse_format.rs`, `parse_rfc_http_sql.rs`, `format_tokens.rs`, `format_iso.rs`, `format_locale.rs`, `format_relative.rs`, `duration_*.rs`, `interval_*.rs`, `zone_*.rs`, `info.rs`). Each row of R§7.1–R§7.8 and each "Verified" list in R§3–R§6 becomes an assertion whose expected value is copied from the report (that is, from real Luxon 3.7.2). Rows whose Luxon result is an invalid object assert the `ErrorKind` and the exact `reason()` and `explanation()` strings. Rows affected by a "fix" decision assert the xtime behaviour and carry a comment naming the quirk number.

`tools/oracle/` holds an optional Node script that prints Luxon's result for a list of expressions; it is a convenience for adding vectors and is not needed to run the tests.

### 9.4 Property and round-trip tests with a hand-rolled PRNG

`common::Rng` is SplitMix64 (12 lines). Seed is a constant; `XTIME_TEST_SEED` overrides it; every failure message prints the seed and iteration. Default 20 000 iterations per property; `XTIME_TEST_ITERS` scales it.

| Property | Statement |
|---|---|
| Civil round trip | `civil_from_days(days_from_civil(y,m,d)) == (y,m,d)` over the full year range; consecutive days differ by one |
| Timestamp round trip | `from_millis(ts).to_millis() == ts` in UTC, fixed and IANA zones |
| ISO round trip | `from_iso(dt.to_iso(), set_zone) == dt` for all `IsoOptions` that keep full precision |
| Format round trip | `from_format(dt.to_format(f), f) == dt` for a set of lossless formats |
| RFC 2822, HTTP, SQL round trips | at second (or millisecond) precision |
| Zone consistency | for random instants in every embedded zone: `resolve_local(local(ts))` contains `ts`; offsets in range; `get_possible_offsets` agrees with `resolve_local` |
| TZif against POSIX footer | for instants after the last explicit transition minus ten years, table lookup and footer evaluation agree (fat files carry both) |
| Calendar math | `dt.plus(d).minus(d)` is within one month-end clamp; `start_of(u) <= dt <= end_of(u)`; `diff` then `plus` returns the later value for unit sets ending in milliseconds |
| Duration | `shift_to` preserves `to_millis` within 1e-6 relative error for casual matrices; `negate().negate() == self`; ISO round trip for integer values |
| Interval | `merge` output is sorted and disjoint; `xor`, `difference`, `union`, `intersection` agree with a brute-force model on small integer timelines |
| Ordering | `Ord`, `Eq`, `Hash` are mutually consistent |

### 9.5 Never-panics tests (fuzz style)

`tests/never_panic.rs` drives every text entry point with generated input and only asserts that the call returns: `from_iso`, `from_rfc2822`, `from_http`, `from_sql`, `from_format` (random format and random text), `TokenParser::new`, `to_format` and `Duration::to_format` with random formats, `Duration::from_iso`, `from_iso_time`, `Interval::from_iso`, `TimeZone::parse`, `IanaZone::from_posix_tz`, `Locale::resolve`, `Unit::from_str`, `DateObject::from_pairs`.

Generators: (a) random bytes filtered to valid UTF-8, including multi-byte characters, combining marks, RTL marks, NUL, and other-script digits; (b) mutation of valid samples from the research report (delete, duplicate, swap, insert a random character, truncate at every character boundary); (c) grammar-aware strings with extreme numbers (`99999999999999999999`, 30-digit fractions, 256-character zone names); (d) inputs exactly at, one below and one above each cap. Numeric entry points get `i64::MIN`, `i64::MAX`, ±`MAX_TS`, ±`MAX_TS ± 1`, `NaN`, infinities, subnormals, ±1e308. Tests run with overflow checks on (the default test profile), so an unchecked overflow is a failure.

A timing guard runs the worst-case `from_format` pattern (256 ambiguous tokens against 2 048 characters) and asserts completion within a generous wall-clock bound.

### 9.6 Hostile TZif tests

`tests/tzif_hostile.rs` builds files in memory: truncated at every byte offset of a real zone; wrong magic; versions 0, `1`, `5`, 255; each count at 0, limit, limit + 1 and `u32::MAX`; counts whose products overflow `usize`; unsorted and duplicate transitions; type index out of range; abbreviation index past the table; missing NUL; `utoff` of `i32::MIN` and out-of-range values; `isdst = 2`; leap records; footer missing its newline, over-long, non-ASCII, or syntactically wrong; trailing bytes; a v2 file whose v1 block length points past the end; 1 MiB + 1 bytes; all-zero and all-0xFF buffers; 5 000 random mutations of real zones. Each must return `Err(TzDataError)` or a zone whose every lookup returns an in-range offset. Path tests cover `../../etc/passwd`, absolute paths, NUL bytes, backslashes, `C:` forms, 300-character names, `localtime`, `posix/…`, and a temp directory containing a symlink that points outside it.

### 9.7 Parity tests and the machine-checkable matrix

`docs/parity.md` contains one table with 422 rows:

```
| ID | Status | xtime API | Note |
| L001 | F | xtime::VERSION | |
```

`tests/parity/` contains modules `l001_l049.rs`, `l050_l114.rs`, … each exporting `pub const CASES: &[(&str, fn())]` where the string is an inventory ID. An ID may have several cases.

`tests/parity.rs` is a single test that:

1. parses `docs/parity.md` with `include_str!` and checks that IDs L001–L422 each appear exactly once with a status in `{F, A, V, D, P, N}`;
2. runs every case under `std::panic::catch_unwind` and records pass or fail per ID;
3. fails if an ID with a status other than `N` has no case or a failing case (tz-dependent cases report "skipped" without `embedded-tzdb`, and the gate is then not enforced);
4. checks that the N, P, D, V sets equal the lists in section 2.3 unless the matrix file records a justified change;
5. prints the nominal, conservative and strict scores and fails if the strict score is below 90%.

The matrix and the tests therefore cannot drift apart, and the final score is computed, not asserted by hand.

### 9.8 Other checks

- `tests/send_sync.rs`: compile-time `Send + Sync + Clone` assertions.
- `tests/api_surface.rs`: one call of every public function of section 5, so a missing or renamed item fails to compile.
- `tests/tzdb_blob.rs`: index sorted and unique, every zone parses, aliases resolve, version string present; when the system zoneinfo has the same version, every zone's offsets agree at 2 000 random instants.
- `tools/check.sh` (also the CI script): `cargo build`, `cargo test`, `cargo test --no-default-features`, `cargo doc` with warnings denied, `cargo clippy` with the lint set of section 10.2 when clippy is installed, `cargo tree` shows one package, no `build.rs`, greps for `unsafe`, `unwrap(`, `expect(`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` outside test code, the layering grep, and `util::stub()` count equal to zero at release.

---

## 10. Threat model and security checklist

Assets: availability of the host process (no crash, hang or memory exhaustion) and integrity of results. Attacker capabilities considered: full control of any string, number, format string, zone name or locale tag passed to xtime; control of TZif bytes given to `from_tzif_bytes` or found under `TZDIR`; control of the environment variables `TZ`, `TZDIR`, `LANG`, `LC_*`; ability to register a custom zone, clock or locale (a semi-trusted embedder).

### 10.1 Threats and mitigations

| # | Threat | Mitigation |
|---|---|---|
| T1 | Memory-unsafety of any kind | `#![forbid(unsafe_code)]`; zero dependencies; no FFI; no build script; no proc macros |
| T2 | Panic on hostile input (crash of the caller) | no `unwrap`/`expect`/`panic!`/indexing/slicing in library code (lints, grep); all parsing through `Cursor`; never-panic tests; overflow checks on in tests |
| T3 | Integer overflow or wraparound producing wrong dates | invariants on `ts` and offsets; `i128` field assembly; `checked_*` elsewhere or a stated range proof next to the code; `clippy::arithmetic_side_effects` denied in `math`, `zone/tzif`, `zone/posix`, `parse/*`, `datetime/resolve` |
| T4 | Float abuse (NaN, infinity, 1e308, casts) | durations are finite by invariant; one checked float-to-int helper; no `as` narrowing |
| T5 | CPU exhaustion by a crafted date string | input caps; hand-written parsers with a constant number of variants; no regex engine; no recursion |
| T6 | CPU exhaustion by a crafted format string in `from_format` | caps on format length, token count, input length; memoized search with a proven bound; step budget |
| T7 | Output blow-up from format strings | `to_format` output is linear in the format length (bounded token output, padding width equals token length); macro expansion is one level; locale pattern placeholders are substituted in one pass and never re-scanned |
| T8 | Memory exhaustion through interval splitting or large counts | `split_by` and `divide_equally` are lazy iterators that must advance each step; `split_at`, `merge`, `xor`, `difference` are bounded by the caller's slice; no API allocates in proportion to a numeric argument |
| T9 | Malformed or malicious TZif (truncated, huge counts, inconsistent indexes, decompression-style bombs) | size cap before reading; bounds-checked reader; count limits before allocation; checked size arithmetic; full semantic validation; footer length cap; hostile-file tests |
| T10 | Path traversal through zone names (`../../etc/shadow`, absolute paths, NUL, Windows forms), reachable from API strings, ISO `[zone]`, SQL, the `z` token and `TZ` | strict name grammar applied at one choke point (`validate_zone_name`) before any path is built; reserved names rejected |
| T11 | Symlink escape or special files inside the zoneinfo directory | canonical path must stay under the canonical root; regular-file and size check; bounded read. Residual risk: a race by someone who can already write to the zoneinfo directory, which is an administrator-level capability; `TzSource::Embedded` removes the filesystem entirely |
| T12 | Hostile environment (`TZ`, `TZDIR`, locale variables) | read only for system-zone detection and opt-in locale detection; length caps; `TZDIR` must be an absolute existing directory; values go through the same name grammar and parsers; hermetic mode reads no environment |
| T13 | Unbounded caches | zone cache holds only successfully loaded zones and stops growing at 2 048; locale registry capped at 1 024; no negative caching of attacker-chosen names |
| T14 | Misbehaving custom zone, clock or closure (out-of-range values, panic, re-entrancy) | zone offsets validated against ±100 h on every call (`InvalidZoneOffset`); clock clamped; resolution algorithms make a bounded number of calls and never loop on callback results; no lock held during callbacks, so re-entrancy cannot deadlock; lock poisoning is recovered |
| T15 | Data races on global settings | `RwLock` and thread-local only; one snapshot per call |
| T16 | Log or terminal injection through error messages | echoed input truncated to 120 characters and escaped with `escape_debug` |
| T17 | Unicode pitfalls (slicing inside a code point, case-fold expansion, look-alike digits) | byte cursor for ASCII grammars; `char_indices` positions in the token parser; `clippy::string_slice` denied; case-insensitive comparison done character by character on iterators; digit sets are exactly the configured numbering system |
| T18 | Stack exhaustion | no recursion on any input-derived structure anywhere in the crate |
| T19 | Stale or tampered embedded tzdata | blob generated by an auditable tool, version recorded, verified by `tests/tzdb_blob.rs`; system data preferred by default; refresh on every release |
| T20 | Supply chain | nothing to pull in; `Cargo.lock` has one entry; generators (`tools/`) are outside the package and their output is checked in and reviewed |
| T21 | Timing side channels | out of scope: xtime is not constant-time and must not be used to compare secrets (stated in `docs/security.md`) |

### 10.2 Enforced rules (the checklist every package signs off)

```rust
#![forbid(unsafe_code)]
#![deny(missing_docs, rust_2018_idioms, unused_must_use)]
#![cfg_attr(not(test), deny(
    clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented,
    clippy::unreachable, clippy::indexing_slicing, clippy::string_slice,
    clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap
))]
```

1. No `unsafe`, no dependencies, no `build.rs`.
2. No panicking construct in non-test code; slices are read with `get`, `first`, `split_at_checked`, iterators.
3. Every integer operation on input-derived values is `checked_*`, done in `i128` with a final range check, or carries a one-line range proof comment.
4. Every text entry point checks its length cap first and returns `InputTooLong` or `Unparsable`.
5. No recursion on input. No unbounded loop: each loop has a bound that is a cap or the input length.
6. No allocation sized by an unchecked input number; `Vec::with_capacity` only with capped values.
7. Strings are cut only at positions from `char_indices` or on ASCII-verified bytes.
8. Zone names pass `validate_zone_name` before any filesystem or index access.
9. Environment variables are read only in `zone/system.rs`, `zone/db.rs` and `Settings::set_default_locale_from_env`, through one helper that caps length and requires UTF-8.
10. Locks: poison-tolerant acquisition, never held across a callback or I/O.
11. Errors echo at most 120 escaped characters of input.
12. New public API needs a never-panic test entry.

---

## 11. Versioning and release

- `version = "2026.11.0"`: CalVer `YYYY.M.PATCH`, month without a leading zero (Cargo rejects leading zeros).
- Cargo reads this as semver, so `xtime = "2026.11"` also accepts `2026.12.x`. Policy therefore: within one calendar year releases are additive only; breaking changes ship only in the first release of a new year (a new "major" in Cargo's eyes). A tzdata or locale-data refresh is a PATCH release.
- `rust-version = "1.85"`, `edition = "2024"`.
- Features: `default = ["embedded-tzdb", "locales"]`. Both are data-only switches.
- Package `include`: `src/**`, `Cargo.toml`, `README.md`, `LICENSE`, `NOTICE`, `docs/parity.md`.
- Definition of done for 2026.11.0: zero stubs; `tools/check.sh` green with and without default features; strict parity score ≥ 90% computed by `tests/parity.rs`; every public item documented with an example; `docs/security.md` checklist signed off per package.

---

## 12. Risks and open decisions (with the call made)

| # | Question | Decision | Why, and what it costs |
|---|---|---|---|
| 1 | `Result` or Luxon's invalid objects? | `Result` only | Idiomatic, cannot be ignored silently, no NaN getters. Cost: 16 inventory items are "adapted"; reason and explanation strings are preserved so nothing is lost. Offering both would double the API |
| 2 | Default overlap rule | Earlier instant; `LuxonCompat` opt-in | Determinism matters more than matching a behaviour Luxon documents as undefined. About half of ambiguous creations differ from a given Luxon run |
| 3 | Embed tzdata? | Yes, default-on feature, system data preferred at run time | Works on every platform and in tests; 0.3 MB; stale data is mitigated by system-first lookup and PATCH releases |
| 4 | Blob or generated Rust tables | Blob of real TZif blocks via `include_bytes!` | One parser for all sources, small diff, fast compile. Cost: a binary file in the repository, covered by a verification test and a reproducible generator |
| 5 | Default locale | `en-US`, never the host locale implicitly | Reproducible output; env is untrusted. Luxon users who relied on the host locale call `set_default_locale_from_env()` |
| 6 | Which extra locales | `en-GB`, `de`, `fr`, `es`, `it`, `pt-BR`, `nl`, `ru`, `ja` | Cheap once the generator exists; cover gendered month forms, complex plurals and CJK. If Node with full ICU is not available when WP7 runs, ship `en-US`, `en-GB` and hand-entered `de`, `fr`, `es` and keep the others for a PATCH release; the parity score does not change |
| 7 | Node as a development tool | Allowed for `tools/localegen` and `tools/oracle` only | Not a dependency: nothing in `cargo build` or `cargo test` runs it, and its output is checked in |
| 8 | `Eq`/`Ord` semantics | Instant only; `equals()` for Luxon's strict equality | Required for `Ord`/`Hash` consistency and for use as map keys |
| 9 | Operators that can overflow | `Add`/`Sub` return `Result` | Satisfies both "std operator traits" and "no panics". `(a + b)?` is slightly unusual but explicit |
| 10 | `offset()` type | `i32` whole minutes plus `offset_seconds()` | Matches every string Luxon prints; avoids exposing `-296.03333333333336`. The exact value is one call away; the `Zone` trait keeps Luxon's fractional `offset()` |
| 11 | Short and long offset names | tzdata abbreviations and a curated English table | Full CLDR metazones are out of proportion for a std-only crate. Marked partial |
| 12 | Windows and Android system zone | UTC unless `TZ` is set; reported by `SystemZone::detection()` | Registry and Bionic access need FFI. The embedded database still gives named zones there |
| 13 | Losing JS insertion order in `Duration` | Canonical order | Can change the last bit of `shift_to` in rare mixed-unit float cases; documented |
| 14 | Regex semantics without a regex engine | Memoized ordered search for `from_format`; variant lists for fixed grammars | Same matches as Luxon's regexes with a provable bound. Risk of subtle divergence is covered by the research vectors and differential vectors from `tools/oracle` |
| 15 | Single-unit duration constructors take integers | `from_days(i64)`; fractions through `from_object` | Keeps the common path infallible while upholding the finite-value invariant |
| 16 | `to_relative` returns `Result` | Yes | It can fail only within one unit of the range limits, but hiding that would need a panic or a made-up string |
| 17 | Skeleton with stub bodies | Yes, with a stub counter in `check.sh` | Enables true parallel work; the counter must reach zero before release |
| 18 | Expected test values depend on tzdata | Use the embedded 2026e snapshot in tests; prefer historical instants (2014–2023) from the research report | Future tzdata refreshes cannot change past rules that the tests use, short of a rare upstream correction, in which case the vector is updated with the blob |
| 19 | MSRV | 1.85 | Edition 2024; all needed std APIs (`LazyLock`, const `RwLock::new`, `split_at_checked`) are stable there |
| 20 | Size of the public API (plain and `_with` forms) | Accept | It is the Rust equivalent of optional arguments and keeps simple calls simple |
| 21 | `right/` zones and leap seconds | Rejected | POSIX time only, as Luxon |
| 22 | Calendars | Gregorian family only | Each real calendar is a project of its own; `Calendar` is `#[non_exhaustive]` so more can be added without breakage |
