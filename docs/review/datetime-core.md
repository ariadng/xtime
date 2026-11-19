# Package review: foundation and DateTime core

# Review: foundation and DateTime core (xtime)

**Verdict: approve with fixes.** I found no high-severity correctness defect. The arithmetic matches the project's Luxon oracle almost everywhere I could measure; the findings are mostly undocumented deviations, one policy gap, and inaccurate docs.

Head after merge: `c2da098 Merge security review fixes`. No library code changed, nothing committed, worktree left clean. My probes are kept outside the repo in `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/rv/` (`gen.mjs`, `gen2.mjs`, `t2.mjs`, `t3.mjs`, `zz_review_probe.rs`, `zz_review_edges.rs`, `zz_review_dst.rs`, `zz_review_misc.rs`).

All paths below are relative to `/home/user/xtime/.claude/worktrees/agent-ae95d37f34503a01d/`.

## CONFIRMED findings

### 1. Medium (parity claim / docs): the oracle is not released Luxon 3.7.2
- **Where:** `README.md:5`, `src/lib.rs:6` and `:85` (`LUXON_PARITY_VERSION = "3.7.2"`), `docs/parity.md:1,10`, the headers of `tests/datetime_*.rs` ("real Luxon 3.7.2 output"), and the doc comments at `src/datetime/arith.rs:36-50` and `src/datetime/diff.rs:78`.
- **What is wrong:** the clone the project used is `moment/luxon` master at `f427515` ("Rewrite Duration#shiftTo and normalize…", 2026-08-09). Its `package.json` still says 3.7.2, but it is unreleased. It differs from npm `luxon@3.7.2` in `duration.js`, `datetime.js`, `interval.js`, the parsers and the zones. `snapFloatingPoint` and `wasHole` do not exist in npm 3.7.2 (`grep -c snapFloat` on `lx/node_modules/luxon/build/node/luxon.js` gives 0).
- **Reproducer:** `node rv/t.mjs`, `DateTime.fromMillis(3661001).diff(DateTime.fromMillis(0), ["hours","minutes"])`:
  - master: `{"hours":1,"minutes":1.0166833333333334}` (xtime gives the same)
  - npm 3.7.2: `{"hours":1,"minutes":1.016683333333333}`
- **Size of the effect in my package:**
  - `diff`: 2,020 of 15,000 random cases (13.5%) differ from npm 3.7.2 in the last float digits; 0 differ from master.
  - `plus`/`minus` with fractional units: 9 of 15,000 differ from npm by 1 ms; 0 from master.
- **Fix:** name the commit in README, `lib.rs` and `parity.md` ("Luxon master f427515, post-3.7.2"). If parity with the release is the goal, port the released `shiftTo` and drop the 3.7.2 claim for `was_hole`.

### 2. Low to medium (API contract): `Disambiguation::Reject` and `Later` apply only to creation
- **Where:** `src/datetime/arith.rs:349` (`set`), `:400` (`plus`/`minus`), `:154` (`keep_local_in`), and so also `start_of`/`end_of`. All call `fix_offset` directly.
- **What is wrong:** the public docs say otherwise. `options.rs:290` says Reject will "Return `AmbiguousTime` or `NonexistentTime` instead of choosing"; `settings.rs:522` calls it "the default rule for ambiguous and nonexistent local times". Only the proposal's internal table (§7.2) scopes it to creation.
- **Reproducer** (ran with `Settings::scoped(SettingsOverride::new().disambiguation(Reject))`, zone America/New_York):
  ```
  global Reject: plus 1 day into gap: 2017-03-12T03:30:00.000-04:00 hole=true
  global Reject: set into gap: 2017-03-12T03:30:00.000-04:00 hole=true
  global Reject: keep local into gap: 2017-03-12T03:30:00.000-04:00 hole=true
  global Reject: keep local into overlap: 2017-11-05T01:30:00.000-04:00 hole=false
  global Reject: set hour 1 from noon (overlap): 2017-11-05T01:30:00.000-05:00 hole=false
  global Reject: local gap: ERR nonexistent time: …
  global Later: plus 1 day into overlap: 2017-11-05T01:30:00.000-04:00
  ```
- **Fix:** either state this on `Disambiguation`, `Settings::set_default_disambiguation`, `set`, `plus` and `set_zone_keep_local`, or honour Reject there (return `NonexistentTime` when `fix_offset` reports a hole and the context policy is Reject).

### 3. Low: `has_same` is inconsistent at the two ends of the time line
- **Where:** `src/datetime/diff.rs:412-428`.
- **What is wrong:** an unrepresentable end of unit counts as "same" (`Err(InvalidInput) => true`), but an unrepresentable start returns `false`. It also contradicts proposal §3 item 4 ("return `false` in the one case where that arithmetic leaves the representable range").
- **Reproducer:**
  ```
  max has_same(max-30d) year true | rev true        (Luxon: false)
  min has_same(min+30d) year false | rev year false (same calendar year -271821)
  ```
- **Fix:** treat an unrepresentable start like an unrepresentable end, or return `false` in both cases as Luxon and the proposal do (then update `tests/datetime_diff.rs` `has_same_and_equals`). Add a test at the minimum; there is none.

### 4. Low: undocumented deviation for years 0–99 with overflowing time fields
- **Where:** `src/math.rs:176-195`, used by `create.rs:296` and `arith.rs:339`.
- **What is wrong:** Luxon's `objToLocalTS` re-applies year, month and day with `setUTCFullYear` for years 0–99, which throws away any day carry from the time fields. xtime carries correctly. xtime's answer is the sensible one, but it is not in `deviations.md` or `parity.md`, and no test covers it. `luxon-research.md:583` mentions the JS fix but not this consequence.
- **Reproducer:**

  | Call | xtime | Luxon |
  |---|---|---|
  | `fromObject({year:50, month:1, day:1, hour:24})` | `0050-01-02T00:00:00.000Z` | `0050-01-01T00:00:00.000Z` |
  | `utc(50,1,1).set({hour:25})` | `0050-01-02T01:00` | `0050-01-01T01:00` |
  | `utc(50,1,1).set({minute:-1})` | `0049-12-31T23:59` | `0050-01-01T23:59` |

- Every `set` mismatch in the fuzz run that was not a zero week field (S-6) or a harness formatting artifact was this (for example `set | Asia/Tehran | year=54,day=26,hour=54`).
- **Fix:** record it as a deliberate deviation and add a test. The parser package should check `0050-01-01T24:00` as well.

### 5. Low: `start_of(Day)` is not always the first instant of the day, and `has_same` is asymmetric there
- **Where:** `src/datetime/arith.rs:470-536`; docs at `arith.rs:470` ("the first instant of the enclosing unit") and `diff.rs:382`.
- **What is wrong:** on a day whose first hour repeats, `start_of` keeps the current offset as the guess and lands on the second midnight. Luxon does the same, so this is parity. But `end_of` was deliberately fixed for the mirror case and `start_of` was not, and the docs are inaccurate.
- **Reproducer** (America/Sao_Paulo, 1950-04-16, clocks went back at 01:00 to 00:00):
  ```
  SP noon start_of day:  1950-04-16T00:00:00.000-03:00   (true start is 00:00-02:00)
  SP first start_of day: 1950-04-16T00:00:00.000-02:00
  SP has_same day noon/first false   first/noon true
  ```
- **Fix:** document it, or choose the earlier instant in `start_of` for calendar units, consistent with the `end_of` correction.

### 6. Low: deliberate deviations in `from_object` and `end_of` that the docs do not record
- **Locale weekday next to a calendar date** (`create.rs:310-326`): xtime validates it; Luxon always reports "mismatched weekday". Only a code comment says so; `parity.md` L026 has an empty note. This accounts for the bulk of the 228 `from_object` mismatches.
- **Weekday range check runs first** (`create.rs:161-166`), which changes which error is reported:
  - `{weekNumber:53, weekday:8}`: xtime reports weekday, Luxon reports week.
  - `{year:3025, month:11, day:2020, weekday:1000}`: xtime reports weekday, Luxon reports day.
  - `{year:1951, month:4, weekday:25}`: xtime "unit out of range", Luxon "mismatched weekday".
- **`end_of` overshoot correction** (`arith.rs:576-598`): proposal §7.3 says `end_of` is "literally" plus, start_of, minus; `deviations.md` and `parity.md` L136 say nothing. The correction itself is right. The one differential mismatch: `end_of(day)` of 1950-04-15T23:30 in Sao_Paulo gives `1950-04-15T23:59:59.999` in xtime and `1950-04-16T00:59:59.999-02:00` in Luxon, which is a Luxon bug.
- **Fix:** add all three to `deviations.md` and the `parity.md` notes. Consider moving the weekday range check after the other validators to keep Luxon's precedence.

### 7. Low: `set_checked` silently ignores calendar fields given next to a weekday
- **Where:** `src/datetime/arith.rs:297-313`.
- **What is wrong:** `utc(2017,1,31,9).set_checked(year(2020).weekday(3))` returns `2017-02-01T09:00:00.000Z` with no error. The doc says it "validates ranges the way `from_object` does". For plain `set` this is Luxon parity (Luxon gives `2017-02-01T09:00:00.000Z`), but the `set` doc does not mention it.
- **Fix:** in checked mode return `ConflictingSpecification` when a week field is combined with year, month, day or ordinal. Document the quirk on `set`.

### 8. Nits
- **`options.rs:141`:** `DateTimeOptions::zone("default")` is resolved when the options are built. Built outside a scope and used inside one with default zone UTC+2, it gave `UTC`, while options with no zone gave `UTC+2`. Document or resolve lazily.
- **`create.rs:618-625`:** `from_system_time` truncates toward zero before the epoch: epoch − 1 ns gives `0`, epoch − 1.5 ms gives `-1`. `to_unix_integer` floors. The doc is silent for negative times.
- **`settings.rs:288`:** `two_digit_cutoff_year(-1)` stores 99; Luxon stores −1 (JS `%`). The doc says "as in Luxon".
- **`diff.rs:256` doc and behaviour:** `max.diff(&(max-30d), Month)` and `max.diff(&(max-1ms), Day)` return `Err(InvalidInput)` although an answer exists. It is documented and Luxon throws too.
- **`diff.rs:216,231`:** the inherent `DateTime::min/max(&[DateTime])` shadow `Ord::min/max` in path form, so `DateTime::min(a, b)` does not compile.
- **`settings.rs:979`:** the comment names `tests/settings_global.rs`; the file is `tests/security_global.rs`.
- **`unit.rs:324-362`:** a 29-entry table plus a separate special case for `localweekyears`; fold it into the table.
- **`arith.rs:57`:** `own.trunc() + own % 1.0` is the identity.
- **`mod.rs:187-217`:** `Add`/`Sub` return `Result`, so callers write `(a + d).unwrap()`.

## SUSPECTED (read, not reproduced)
- `diff_now` (`diff.rs:358`) builds "now" with `from_ts(...)?`, so a faulty custom default zone gives `InvalidZoneOffset`, while `DateTime::now()` (`create.rs:414`) falls back to UTC.
- `SettingsOverride::builtin().zone("default")` resolves "default" against the ambient default zone, not the built-in one.

## What I verified as correct

**Differential against real Luxon** (master f427515 as primary oracle, npm 3.7.2 as second): 470,067 cases executed, about 416,000 distinct. Zones: 17, including Lord_Howe, Apia, Kiritimati, Casablanca, St_Johns, Troll, Tehran. Locales: 10. 40% of instants were placed at or near DST transitions.

| Area | Cases | Mismatches vs master |
|---|---|---|
| `from_object` (calendar, ordinal, ISO week, locale week, weekday validation, defaults from a pinned now) | 15,000 | 228, all classified under finding 6 or S-6 |
| `set`, including out-of-range and negative values | 15,000 | 71, all finding 4, S-6, or a harness formatting artifact (`null` vs `undefined`) |
| `plus`/`minus`, mixed and fractional units | 15,000 | 0 |
| `start_of`, every unit, with and without locale weeks | 7,589 | 0 |
| `end_of` | 7,411 | 1 (finding 6, xtime is right) |
| `diff`, random unit sets, same and different zones | 15,000 | 0 |
| `has_same` | 15,000 | 0 |
| `get_possible_offsets` | 15,000 | 0 |
| `set_zone_keep_local` | 15,000 | 0 |
| `is_in_dst` | 15,000 | 0 |
| Week numbers, week years, weeks-in-year, ordinal, weekend; 1900–2100 around every year boundary, 10 locales | 54,270 | 0 |
| All 49 (first day, minimal days) week settings, 1900–2100: locale week getters plus start/end of locale week | 167,433 | 0 |
| Same sweep: `from_object` with locale week fields | 29,547 | 0 |
| Same sweep: `set` with locale week fields | 29,547 | 0 |

**Disambiguation policies by brute force:** 40 IANA zones, 1850–2040, 4,014 transitions, 108,378 cases, 0 failures. This covered Earlier, Later and Reject in `from_object` and `local_with`, the gap shift and `was_hole`, and `get_possible_offsets`. It includes whole-day skips (Apia, Kiritimati, Kwajalein), the Anchorage 1867 day-long overlap, 30-minute and negative DST, and LMT offsets with seconds.

**By reading and spot checks:**
- `fix_offset` is Luxon's algorithm.
- Month-end clamp, the unit order in `plus`, and the quarter and week logic of `start_of` are right.
- The `diff` high-water logic, `negate` keeping +0, and `equals` are right.
- `Eq`, `Ord` and `Hash` are consistent (instant only).
- Limits at ±8.64e15, years 0, −1 and six digits behave as documented.
- Error reason and explanation strings match Luxon.
- Scoped settings nest, drop out of order and respect the depth cap correctly.
- The existing suites pass (lib 243, plus `math`, `datetime_create`, `datetime_diff`, `datetime_dst`, `datetime_math`). No panic in a debug-mode run of 81,270 differential cases.

**Test quality:** strong (Luxon-derived tables, model and real zones, property tests, hostile inputs). Gaps: years 0–99 with time carry, `has_same` at the minimum, Reject/Later through `set`/`plus`/keep-local, and a day with a repeated midnight.

## Lines read
- All 9,216 source lines of the package, in full: `math.rs`, `isofmt.rs`, `unit.rs`, `error.rs`, `limits.rs`, `util/*`, `settings.rs`, `options.rs`, `datetime/*`.
- 2,806 test lines: `tests/math.rs`, `datetime_create.rs`, `datetime_diff.rs` and `datetime_dst.rs` in full; `datetime_math.rs` in full to about line 640, the last ~300 lines skimmed by section.
- Also `tests/datetime_support/mod.rs`, part of `tests/common/mod.rs`, proposal §7.1–7.5, `deviations.md`, the `parity.md` header, and Luxon's `diff.js`, `shiftTo`/`normalizeValues`, `fromObject`, `quickDT`, and the master-vs-npm diff of `datetime.js`.
- About 11,700 of the 12,022 package lines read line by line.
