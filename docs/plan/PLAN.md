# xtime — master plan

Target: `xtime` 2026.11.0. A Rust time library with the full feature set of Luxon 3.7.2, built on `std` only.

This is the plan the orchestrator runs. It is built on two inputs:

- `docs/research/luxon-research.md` — what Luxon does (422 numbered features `L001`–`L422`, exact algorithms, about 130 edge cases with real Luxon outputs). Called **R** below.
- `docs/plan/proposal.md` — the architect's design (full API signatures, internal interfaces, algorithms, threat model). Called **P** below.

Where this plan and P disagree, this plan wins. Where this plan is silent, P is the spec. Where P is silent, R (real Luxon behaviour) is the spec.

---

## 1. What "done" means

All of these must hold at the end:

1. Every public function has a real body. Zero stubs (`util::stub()` count is 0).
2. `cargo build`, `cargo test`, `cargo test --no-default-features`, and `cargo doc` (warnings denied) all pass.
3. `Cargo.lock` lists one package. No `build.rs`. No `unsafe`.
4. `tests/parity.rs` computes the parity score from `docs/parity.md` and the per-feature test cases, and the **strict** score is at least 90%. Every feature not marked "not planned" has at least one passing test.
5. The security checklist (section 7) is checked by `tools/check.sh` and by an independent review.
6. The orchestrator has reviewed every package and the final whole.
7. All work is committed and pushed, with no attribution or co-author lines.

---

## 2. Fixed decisions

| Topic | Decision |
|---|---|
| Dependencies | None of any kind: no crates, no dev-dependencies, no build script. |
| Version | CalVer `YYYY.M.PATCH`. First release `2026.11.0`. Within one year, releases only add; breaking changes wait for the first release of a new year. |
| Rust | Edition 2024, minimum Rust 1.85. |
| Errors | `Result<T, xtime::Error>` everywhere. No "invalid object". `Error::reason()` and `explanation()` return Luxon's exact strings. No panics in the public API. |
| Instant | `i64` milliseconds since the Unix epoch, always within ±8 640 000 000 000 000. |
| Offsets | `i32` seconds inside; minutes in the public API as Luxon prints them. |
| Loose field math | `set` and `plus` build the local time in `i128`, then range-check. Nothing can wrap. |
| Duration values | Nine `Option<f64>` slots, so results match Luxon bit for bit. Values are always finite. |
| Value types | `DateTime`, `Duration`, `Interval` are immutable and `Clone + Send + Sync`. |
| Equality | `Eq`/`Ord`/`Hash` on `DateTime` compare the instant only. `equals()` is Luxon's strict check. |
| Operators | `DateTime + Duration` returns `Result<DateTime>`. No operator can panic. |
| Settings | A process default behind `RwLock`, plus a thread-local scoped override with an RAII guard. One snapshot is taken per public call. No lock is held while user code runs. |
| Time zones | One hardened TZif reader plus a POSIX TZ rule evaluator. Data comes from the system zoneinfo folder first, then from an embedded copy of tzdata (feature `embedded-tzdb`, on by default, about 0.3 MB). `TzSource::Embedded` uses no files and no environment. UTC and fixed offsets always work. |
| System zone | `TZ`, then `/etc/localtime` link, then `/etc/timezone`, then UTC. Windows: `TZ` or UTC. |
| Locales | `en-US` and `en-GB` always. `de fr es it pt-BR nl ru ja` behind feature `locales` (on by default). Users can register their own with `Locale::register`. Default locale is `en-US`, never read from the host unless asked. |
| DST gap | Move forward, like Luxon. `was_hole()` reports it. |
| DST overlap | Creation and parsing pick the earlier instant, every time. `Disambiguation::{Earlier, Later, Reject, LuxonCompat}` lets the caller choose. `set`/`plus`/`start_of` keep the current offset when it is still valid, like Luxon. |
| Luxon quirks | 9 copied, 11 fixed, 3 offered both ways, 1 split, 1 follows the code over the docs. The table is P §8.2. |

---

## 3. Parity target

Scoring per feature: full = 1, partial = 0.5, not planned = 0. Three readings are computed.

| Reading | What is halved | Projected |
|---|---|---|
| Nominal | only partial features | 98.2% |
| Conservative | also the 34 features limited by shipped locale data | 94.2% |
| Strict | also the 16 features where `Result` replaces Luxon's invalid objects | 92.3% |

- Not planned (3): the deprecated aliases `L034`, `L036`, `L284`.
- Partial (9): offset names `L103 L104 L276 L336 L337`, free-form `toLocaleString` options `L139`, interval range formatting `L265`, system zone on Windows `L292`, calendars beyond gregory/buddhist/roc `L420`.
- The full ID-by-ID mapping is P §2.2. `docs/parity.md` is the checked-in, machine-read version.

The gate is the strict reading: the build fails below 90%.

---

## 4. Architecture in brief

Layers. A layer may only use layers above it in this list.

| # | Modules | Holds |
|---|---|---|
| 0 | `error`, `unit`, `limits`, `util`, `format::tokens`, `options` | error type, unit enums, input caps, number helpers, byte cursor, format tokenizer, option structs |
| 1 | `math`, `isofmt` | pure calendar math on integers; ISO text writers |
| 2 | `locale` | locale data, numbering systems, plural rules, week data, registry |
| 3 | `zone` | `Zone` trait, `TimeZone`, fixed zones, TZif, POSIX TZ, database, system zone |
| 4 | `settings` | global and scoped settings, per-call snapshot, clock |
| 5 | `duration` | `Duration` and all its math and text |
| 6 | `datetime` | `DateTime` creation, local-to-instant resolution, getters, math, diff |
| 7 | `format`, `parse` | all DateTime output and input text |
| 8 | `interval`, `info` | `Interval`, `Info` |

Mutable process state lives in three places only: the settings, the zone cache, and the locale registry. Each is an `RwLock` with poison recovery and a size cap.

Full signatures for every public type are in P §5. Internal interfaces between packages are in P §6.4.

---

## 5. Execution plan

### 5.1 How agents work together

- Each implementation agent works in its own git worktree, so half-written code from one agent never breaks another agent's build.
- Each agent edits only the files it owns (P §6.1), commits on its worktree branch with a plain message and no attribution, and reports the branch name.
- The orchestrator merges each branch into `claude/busy-lovelace-we9qee`, runs the full test suite, reviews, and pushes. File ownership is disjoint, so merges are clean.
- If an agent needs a change in a file it does not own, it makes the smallest possible change, lists it clearly in its report, and the orchestrator checks it at merge.
- Work runs in waves so that each agent builds on real, merged code rather than on stubs.

### 5.2 Waves

| Wave | Packages (run in parallel inside a wave) | Why this order |
|---|---|---|
| 0 | **P0 Foundation** (one agent) | Everything compiles against it. |
| 1 | **WP1 Zones**, **WP7 Locale data**, **WP3 Duration**, **WP2 DateTime core** | Need only the foundation. WP2 tests against fixed zones; real zones arrive at merge. |
| 2 | **WP4 Formatting**, **WP5 Parsing** | Need DateTime, zones, and locale data. |
| 3 | **WP6 Interval + Info**, **WP8a Parity matrix and parity tests** | Need formatting and parsing. |
| 4 | **WP8b Hardening tests + docs**, **Security review** (fresh reviewer, not anchored on the builders) | Need the whole crate. |
| 5 | Orchestrator final review, fixes, score, report | |

After each wave: merge, `cargo test`, review, fix, commit, push.

### 5.3 Package details

**P0 Foundation.** Owns `Cargo.toml`, `NOTICE`, `tools/check.sh`, `src/lib.rs`, `error.rs`, `unit.rs`, `limits.rs`, `math.rs`, `isofmt.rs`, `util/*`, `format/tokens.rs`, `options.rs`, `settings.rs`, `zone/mod.rs`, `zone/fixed.rs`, `locale/mod.rs`, `locale/numbering.rs`, `tests/common/mod.rs`, `tests/math.rs`.
- Creates every file in P §6.1 with every public item declared, documented, and stubbed.
- Fully implements: errors with Luxon reason strings; units; caps; calendar math (days↔civil, ISO and locale week math, ordinals, leap years, days in month) proven in range for the full ±271 821-year span; ISO writers; JS-compatible number formatting; byte cursor; format tokenizer; options; settings with scoped guard; `Zone` trait, `TimeZone`, zone spec parsing, fixed zones; locale structs, registry, tag parsing, 21 numbering systems; minimal `en-US` names.
- Also fully implements the plain `Duration` struct shell (`from_values`, `values`, object and single-unit constructors, getters) so Wave 1 packages can pass durations around.
- Accept: build, test, doc pass; `tools/check.sh` passes; calendar tests match R §3.1 and §3.10.

**WP1 Zones.** Owns `src/zone/{iana,tzif,posix,db,embedded,system}.rs`, `src/zone/data/tzdb.bin`, `tools/tzgen/`, `tests/zone_*.rs`, `tests/tzif_hostile.rs`, `tests/tzdb_blob.rs`.
- TZif v1–v4 reader: size cap before read, every count limited before allocation, checked size math, full validation (sorted transitions, indexes in range, offsets in range), leap-second files rejected.
- POSIX TZ footer: names, offsets, `Jn`, `n`, `Mm.w.d` rules, times from −167 to +167 hours, both hemispheres, always-DST forms.
- Lookups: offset at an instant (binary search, then footer rule); possible offsets for a local time.
- Database: one name-check choke point (strict charset, no `..`, no absolute paths, no NUL, length cap, reserved names refused); canonical path must stay under the root; regular file only; bounded read; cache capped at 2 048; no caching of failures.
- Embedded blob and its std-only generator; system zone detection with every env value treated as hostile.
- Accept: the hostile-file tests of P §9.6 pass; every embedded zone parses; table and footer agree; known offsets from R match (New York, Paris, Kolkata, Lord Howe, Apia date-line skip, pre-1900 local mean time).

**WP7 Locale data.** Owns `src/locale/{en,plural,week,calendar}.rs`, `src/locale/data/*`, `src/zone/names.rs`, `tools/localegen/`, `tests/locale_*.rs`.
- Complete `en-US` and `en-GB`: names in every width, format and standalone forms, eras, meridiems, the 22 preset patterns, relative-time and unit patterns, list patterns.
- Eight more locales generated at development time from Node's ICU into checked-in Rust source. If the generator cannot run, hand-enter `de fr es` and note it.
- Plural rules for all shipped locales; week data (first day, minimum days, weekend) for all regions; buddhist and roc year conversion; offset names from tzdata abbreviations plus an English long-name table.
- Accept: `en-US` outputs match R §5.13, §3.11, §8.

**WP3 Duration.** Owns `src/duration/*`, `tests/duration_*.rs`.
- Casual and longterm matrices exactly as R; custom matrices.
- `plus`, `minus`, `negate`, `map_units`, `set`, `get`, `as_unit`, `to_millis`, `shift_to` (Luxon's four passes), `shift_to_all`, `normalize`, `rescale`, `remove_zeros`, `reconfigure`, `equals`.
- Text: `to_iso`, `to_iso_time`, `from_iso`, `from_iso_time`, `to_format` (all tokens, floor option, sign modes), `to_human`.
- Mixed signs, fractional inputs, NaN and infinity rejected, huge values, negative zero.
- Accept: every Duration row of R §7 matches.

**WP2 DateTime core.** Owns `src/datetime/*`, `tests/datetime_*.rs`.
- Creation: `now`, `local`, `utc`, `from_millis`, `from_seconds`, `from_system_time`, `from_object` with every rule of R §3.4 (calendar, ordinal, week, and locale-week forms; defaults from "now"; conflicts; range checks with Luxon's messages).
- `resolve_local`: local time → instant with the gap and overlap rules of section 2, bounded steps, custom-zone offsets checked.
- Getters, week data, DST queries, possible offsets.
- `set` (Luxon rollover) and `set_checked`; `plus`/`minus` (calendar units first with month-end clamp, then exact time units; fractional units); `start_of`/`end_of` including locale weeks; zone changes with and without keeping local time; `reconfigure`.
- `diff` (Luxon's cursor and high-water method), `diff_now`, `until`, `has_same`, `equals`, `min`, `max`; std traits and operators.
- Accept: every creation, DST, math, and diff row of R §7 matches; limits (min and max instant, years ±271 821) are handled without panic.

**WP4 Formatting.** Owns `src/format/{mod,datetime,iso,presets,locale_string,relative}.rs`, `tests/format_*.rs`.
- `to_format` with the full token table and macro tokens; quoting and escapes.
- `to_iso` with every option, `to_iso_date`, `to_iso_week_date`, `to_iso_time`, `to_rfc2822`, `to_http`, `to_sql*`, `Display`, `Debug`, `to_json`.
- The 22 presets, `to_locale_string`, `to_locale_parts`, `expand_format`, `parse_format_for_opts`.
- `to_relative` and `to_relative_calendar` with Luxon's unit choice, rounding modes, padding, styles.
- Accept: every formatting row of R matches for `en-US`; extended and negative years print as Luxon does.

**WP5 Parsing.** Owns `src/parse/*`, `tests/parse_*.rs`.
- Hand-written byte-cursor parsers, no regex, no recursion, length caps first.
- ISO 8601: calendar, ordinal, and week dates; basic and extended; time-only; fractions; offsets; `[Zone]` suffix; signed six-digit years; `:60` handled by policy.
- RFC 2822 including comments, obsolete zones, and two-digit years; the three HTTP forms; SQL.
- `from_format`: every parse token, numbering systems, locale names, macro tokens, two-digit cutoff year, `from_format_explain`, `TokenParser`. A memoized ordered search with a step budget gives Luxon's regex results in bounded time.
- Accept: every parsing row of R matches, including the exact failure reasons.

**WP6 Interval + Info.** Owns `src/interval/*`, `src/info.rs`, `tests/interval_*.rs`, `tests/info.rs`.
- All constructors including the three ISO interval forms; all predicates; `split_at`; `split_by` and `divide_equally` as lazy iterators that must advance each step; `merge`, `xor`, `union`, `intersection`, `difference`; all text output; `map_endpoints`; `to_duration`.
- `Info`: zone checks, week queries, month/weekday/meridiem/era lists, features.
- Accept: every Interval and Info row of R matches.

**WP8a Parity.** Owns `docs/parity.md`, `tests/parity.rs`, `tests/parity/*`, `tests/api_surface.rs`, `tests/send_sync.rs`.
- One row per feature `L001`–`L422`. At least one test per feature not marked "not planned", with expected values from R.
- The test recomputes the three scores and fails under 90% strict.

**WP8b Hardening + docs.** Owns `tests/never_panic.rs`, `tests/roundtrip.rs`, `docs/security.md`, `README.md`.
- Never-panic tests on every text and number entry point with random, mutated, oversized, and multi-byte input (hand-rolled SplitMix64, fixed seed).
- Round-trip and property tests (P §9.4). A timing guard on the worst-case `from_format`.

**Security review.** A fresh agent audits the whole crate against section 7, tries to break it, and reports findings. The orchestrator has every confirmed finding fixed and re-tested.

---

## 6. Edge cases that must be handled and tested

- **DST:** gap (spring forward), overlap (fall back), zones with 30-minute shifts (Lord Howe), a skipped whole day (Apia, 2011-12-30), midnight gaps (start of day does not exist), zones that changed their base offset, pre-1900 local mean time with seconds in the offset.
- **Calendar:** month-end clamp (Jan 31 + 1 month), Feb 29 ± years, leap centuries (1900, 2000), year 0 and negative years, six-digit years, the minimum and maximum instants and one step beyond each.
- **Weeks:** week 53 years, Dec 29–31 in week 1 of the next year, Jan 1–3 in week 52/53 of the last year, locale weeks starting on Sunday or Saturday, minimum-days rules.
- **Math:** order of unit application in `plus`, fractional units, mixed signs, negative zero, adding across a DST change (days keep wall time, hours do not), `diff` across DST and across month ends, `diff` with several units.
- **Text in:** `:60` seconds, 24:00, more than three fraction digits, lowercase `t`/`z`, offset with no colon, missing parts, trailing junk, non-ASCII digits, empty string, very long string, bytes cut in the middle of a character.
- **Text out:** years below 0 and above 9999, offsets with seconds, suppressed fields, zero milliseconds.
- **Duration:** empty, all zero, fractional, mixed sign, values near the `f64` integer limit, ISO with weeks mixed in, negative ISO.
- **Interval:** empty, end before start, touching intervals, split by zero or negative duration, split that never advances, merge of nested and touching sets.
- **Zones:** unknown name, bad name, hostile name, missing database, hostile TZif bytes, custom zone returning nonsense.
- **Numbers:** `i64::MIN`, `i64::MAX`, NaN, infinities, `1e308`, subnormals at every numeric entry point.

---

## 7. Security rules (enforced)

Threats and mitigations are P §10.1 (21 rows). The rules every package must meet:

1. No `unsafe`, no dependencies, no build script.
2. No `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, slice indexing, or string slicing in library code. Use `get`, iterators, and checked splits.
3. Every integer step on input-derived values is `checked_*`, or done in `i128` with a final range check, or carries a one-line proof that it stays in range. No narrowing `as` casts.
4. Every text entry point checks its length cap first.
5. No recursion on input. Every loop has a bound that is a cap or the input length.
6. No allocation sized by an unchecked input number.
7. Strings are cut only at character boundaries.
8. Zone names pass the one name check before any file or index access.
9. Environment variables are read only in the system-zone and opt-in locale code, through one helper that caps length and requires UTF-8.
10. Locks recover from poisoning and are never held across a callback or file read.
11. Errors echo at most 120 escaped characters of input.
12. Every new public API gets a never-panic test entry.

`tools/check.sh` greps for rule breaks and counts stubs. Clippy lints from P §10.2 are set in `lib.rs` and run when clippy is installed.

---

## 8. Testing

- Unit tests in each source file for its internals.
- Integration tests per area, with expected values copied from R (real Luxon 3.7.2 output).
- Tests pin the clock, zone, locale, and tz source through the scoped settings guard, so they are deterministic and still run in parallel.
- Property and round-trip tests with a fixed-seed generator.
- Never-panic tests on all inputs.
- Hostile TZif and hostile path tests.
- Parity test that computes the score.
- Everything runs with plain `cargo test`. No test needs the network, Node, or host time zone data.

---

## 9. Review gates

At every merge the orchestrator checks:

1. The agent stayed in its files, or listed and justified each outside change.
2. Full `cargo test` passes on the merged tree.
3. `tools/check.sh` shows no rule breaks in the new code and the stub count went down as expected.
4. A read of the riskiest code in the package (parsers, resolution, TZif, overflow paths).
5. Spot checks of outputs against R.

Problems go back to the owning agent, or are fixed directly when small.

---

## 10. Deliverables

- The `xtime` crate, tested, at version 2026.11.0.
- `docs/parity.md` with the computed score.
- `docs/security.md` with the threat model and checklist.
- `README.md` with a quick start and a Luxon-to-xtime name map.
- A CTO report as a slide deck.
