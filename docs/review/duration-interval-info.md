# Package review: Duration, Interval and Info

**Verdict: approve with fixes.** The code is a faithful port of its reference, but the reference is not the published Luxon 3.7.2. It is unreleased `moment/luxon` master, and nothing user-facing says so.

Worktree head after the merge is `c2da098 Merge security review fixes`. No library code was changed, nothing was committed, and the probe tests were deleted (`git status` is clean).

I differential-tested against two references under Node 22 (ICU 78.3, tzdata 2026e):
- **npm `luxon@3.7.2`**, the published release (installed into the scratchpad).
- **`moment/luxon` master**, shallow clone at commit `f427515` "Rewrite Duration#shiftTo and normalize…", which still reports `VERSION = "3.7.2"`.

## CONFIRMED findings

### 1. HIGH — The parity target is unreleased master, not published 3.7.2
- **Where:** `src/duration/shift.rs:5` ("is Luxon 3.7.2's `Duration#shiftTo`, pass for pass … bit-identical"), `docs/parity.md:1,10`, `tests/duration_math.rs:4`, `tests/interval_ops.rs:2`, and `docs/research/luxon-research.md` §4.4–4.5, which transcribes the master algorithm.
- **What is wrong:** xtime matches master bit for bit but diverges from what `npm i luxon@3.7.2` returns. A user comparing against the release sees different numbers, including different whole-unit values. Neither `deviations.md` nor `parity.md` mentions it.
- **Mismatch rates against npm 3.7.2** (ran; random mixed-sign and fractional inputs, both accuracies):

| Operation | Mismatches vs npm 3.7.2 |
|---|---|
| `shift_to` | 1,045 / 3,000 (494 materially different, 551 last-digit) |
| `normalize` | 590 / 3,000 |
| `shift_to_all` | 1,664 / 3,000 |
| `rescale` | 1,722 / 3,000 |
| `as_unit` | 106 / 3,000 (last digit only) |
| `to_format` | 704 / 6,000 |
| `Interval::to_duration` | 34 / 3,000 |
| `Interval::has_same` (mixed-zone set) | 1,941 / 36,000 |

- **Minimal reproducers** (xtime equals master in every row):

| Call | npm 3.7.2 | master and xtime |
|---|---|---|
| `{weeks:66}.shiftTo("years","seconds")` | `{years:1, seconds:8380800}` | `{years:1, seconds:8467200}` |
| `{minutes:1, seconds:-0.5}.normalize()` | `{minutes:0, seconds:59.5}` | `{minutes:1, seconds:-0.5}` |
| `{days:1.1}.shiftTo("days","hours")` | `hours: 2.4000000000000004` | `hours: 2.400000000000002` |
| `{quarters:2, months:1}.toHuman()` | throws `RangeError` (unit `quarter`) | `"7 months"` |
| `{hours:1e-7}.toISO()` | `PT1e-7H` | `PT0.0000001H` |
| `{hours:0, minutes:-30}.toFormat("h:mm", {signMode:"negativeLargestOnly"})` | `0:30` | `-0:30` |
| `Interval.fromISO("2007-12-14T13:30/15:30")` | end is today at 15:30 | end is 2007-12-14T15:30 |
| empty interval, Paris start / UTC end, `hasSame("hours")` | `true` | `false` |

- **Fix:** pick one.
  - Keep master semantics (they are arguably better): rename the target everywhere to "Luxon master @ f427515 (post-3.7.2, unreleased)", add a `deviations.md` section listing the eight differences above, and reword `LUXON_PARITY_VERSION` and the `parity.md` header.
  - Or implement 3.7.2's `shiftTo` + `normalizeValues`, `rescale = normalize().shiftToAll()`, and the 3.7.2 `Interval.fromISO` / `hasSame`, then regenerate the vectors from the npm build.
  - Either way, pin the reference commit in `tests/*/gen.mjs` instead of "path to luxon/src/luxon.js".

### 2. LOW — Doc claim "every unit gets the sign of the whole" is false
- **Where:** `src/duration/shift.rs:269` (`shift_to`); the `normalize` doc implies the same.
- **Reproducer (ran):** `{quarters:-17, minutes:11559}.shift_to(Day|Hour)` gives `{days:-1539, hours:0.65}`. `{minutes:1, seconds:-0.5}.normalize()` gives `{minutes:1, seconds:-0.5}`. Master returns the same.
- **Why:** pass 2 borrows `trunc((v + (conv-1)·sign)/conv)`, which is 0 for an opposite-sign remainder smaller than one unit.
- **Fix:** document the exception. If sign consistency is wanted beyond Luxon, borrow one unit when `|v| < 1` and the sign is wrong.

### 3. LOW — Insertion order of units is not reproducible
- **Where:** `src/duration/shift.rs:7-10` (mentioned only in a source comment), `DurationObject`.
- **What is wrong:** Luxon sums `accumulated` in the caller's key order; xtime always uses canonical order.
- **Reproducer (ran):** `Duration.fromObject({days:-68, weeks:-68}).as("years")` is `-1.4939936775553215` in Luxon; xtime gives `…213`, which is Luxon's answer for `{weeks, days}` order.
- **Size:** with randomised key order, 61/6,000 `as`, 52/6,000 `shiftTo`, and 7/12,000 `toFormat` differ. The `toFormat` ones are visible: `…:35.400` vs `…:35.399` with floor.
- **Fix:** add a row to `deviations.md`, and soften "bit-identical" to "for units given in canonical order".

### 4. LOW — `Interval::to_locale_string` time ranges are wrong for en-GB and de, and parity.md says they match
- **Where:** `src/interval/locale_string.rs:86-151`, `docs/parity.md:318` (L265: "Time ranges, same-day collapsing … match ICU").
- **Reproducer (ran), 2022-11-07 17:00–19:00 UTC:**

| Locale / format | ICU 78.3 (Luxon) | xtime |
|---|---|---|
| en-GB `TIME_24_SIMPLE` | `17:00–19:00` | `17:00 – 19:00` |
| de `TIME_24_SIMPLE` | `17:00–19:00 Uhr` | `17:00 – 19:00` |
| en-GB `DATETIME_MED` | `7 Nov 2022, 17:00–19:00` | `7 Nov 2022, 17:00 – 19:00` |

- **Size:** 259/2,299 same-zone cases wrong for each of `TIME_SIMPLE`, `TIME_24_SIMPLE`, `DATETIME_SHORT`, `DATETIME_MED`, all en-GB or de. en-US and fr match; `TIME_WITH_SECONDS` matches in all four locales.
- **Also:** de `DATE_SHORT` ranges differ (`01.–15.01.2017` vs `1.1.2017 – 15.1.2017`), and date ranges inside one year are not collapsed (already documented).
- **Note:** `tests/interval_format.rs:328` already acknowledges the en-GB case in a comment.
- **Fix:** add per-locale hour-minute interval patterns (en-GB `{0}–{1}`, de `{0}–{1} Uhr`), or correct the L265 note to "match ICU for en-US and fr".

### 5. LOW — Fractional-millisecond pieces are attributed to Luxon incorrectly
- **Where:** `src/interval/split.rs:207` ("As in Luxon … gives some empty pieces"), `docs/parity.md` L253/L254 (status F, no note).
- **Reproducer (ran):**

| Call | Luxon | xtime |
|---|---|---|
| 2 ms interval, `divideEqually(4)` | `0:0.5, 0.5:1, 1:1.5, 1.5:2` | `0:0, 0:1, 1:1, 1:2` |
| `splitBy({milliseconds:0.6})` | four pieces | `Err("the duration does not advance the interval")` |
| 10 ms interval, `divide_equally(3)` | piece ends 3.33, 6.67, 10 | piece ends 3, 6, 10 |

- **What is wrong:** the truncation is inherent to integer timestamps and acceptable. The doc sentence is not accurate, the `split_by` doc says only "a negative one" errors, and the parity rows carry no note.
- **Size:** about 28% of random `divideEqually` cases and every fractional-step `splitBy` differ from Luxon by the cut.
- **Fix:** reword the docs and add a parity note: "piece boundaries are cut to whole milliseconds; a step under 1 ms is an error".

### 6. NIT — `Duration::reconfigure` silently ignores a failing option bag
- **Where:** `src/duration/mod.rs:560-563`.
- **Reproducer (ran):** `reconfigure(locale("en-u-ca-hebrew").numbering_system(Arab))` returns locale `en-US`, numbering `None`. The valid numbering system is dropped along with the bad locale. `from_object_with` with the same options returns `Err(UnsupportedCalendar)`.
- **Fix:** return `Result`, or apply the parts that are valid; document which.

### 7. NIT — Number formatting edge cases against ICU
- **Where:** `src/duration/format.rs:68-72`, `src/duration/human.rs:324-334`.
- **Arabic plus sign:** `fr` + `arab` + `SignMode::All` gives `"\u{61c}+١"`; ICU gives `"\u{200f}+١"`. en-US, de and ru with `arab` match. 51/4,000 cases.
- **Plural of huge values:** `{years:1e21}` in fr prints `…ans`; ICU prints `…an` (plural operand overflow). Same for pt-BR. Only for |v| ≥ 1e19.
- **Rounding above 15 significant digits:** values around 1e13–1e16 with `floor:false` differ in the last fraction digit (`…,13` vs ICU `…,12`). 4/4,000 cases.

### 8. NIT — API and documentation polish
- `impl Add/Sub for Duration` has `Output = Result<Duration>`, so `a + b + c` does not compile. Consider dropping the operators or documenting it.
- `DurationFormatOptions` is a public-field struct without `#[non_exhaustive]`, while `HumanOptions` and `DurationOptions` are builders.
- `ConversionMatrix::custom` derivation is surprising: overriding `(Year, Month, 13)` gives `Year→Day = 364` (through weeks, 52×7), not 13×30. Overriding `(Week, Day, 5)` changes `Month→Day` to 20 and `Year→Day` to 260. The "smallest intermediate" rule is documented; add these consequences to the doc.
- `Duration::to_iso_time_with(precision = Weekday)` returns `None`; Luxon ignores the bad precision and prints `01:00:00.000`. Documented choice, but worth a `deviations.md` row.
- `SplitBy` has no `size_hint`.

## SUSPECTED (not proven)

- **`format_decimal` precision above 2^53/1000** (`util::num`, outside this package): finding 7's rounding case suggests it scales in floating point rather than using the exact decimal expansion. I did not read that function.
- **`format_month_width` for registered locales** (`src/info.rs:75-92`): padding is hard-coded per language (en-GB/fr/it/pt/ru → 2, es → 1). The ten shipped locales are correct; a user-registered locale will get a guess. Could not test without registering one.

## Verified correct

**Against Luxon master `f427515`: about 1.1 million comparisons across 5 seeds, all exact except where listed above.**

- **Duration, 14,000 random durations per op** (canonical key order; mixed signs, fractions, zeros, both accuracies): `shiftTo`, `normalize`, `rescale`, `shiftToAll`, `removeZeros`, `negate`, `as`, `toMillis`, `toISO`, `toISOTime` — zero mismatches, compared bit for bit including the sign of zero.
- **Duration, edge-value set of 7,000** (1e-7, 5e-324, 1e21, 2^53, ±0, x.0005 rounding boundaries):
  - `plus`, `minus`, `mapUnits`, `equals` exact.
  - `toISOTime` with all option combinations exact.
  - `toISO` exact except the documented no-exponent form for ≥1e21.
- **`toHuman`:** 42,000 cases over 10 locales × list style × unit display × showZeros × maxFractionDigits; exact except finding 7.
- **`toFormat`:** 28,000 cases over 15 formats (quotes, unclosed quotes, non-tokens) × floor × 3 sign modes × 5 numbering systems; exact except findings 3 and 7.
- **`Duration.fromISO` / `fromISOTime`:** 14,000 each, valid and invalid. Zero mismatches, including `-0` seconds, signed fractions, comma fractions, 20/21-digit limits and 30/31-digit time fractions.
- **Interval, 11,000 same-zone:** `merge`, `xor`, `union`, `intersection`, `difference`, `overlaps`, `abutsStart`, `abutsEnd`, `engulfs`, `equals`, `contains`, `isBefore`, `isAfter`, `isEmpty`, `splitAt`, `toISO`, `toISODate`, `toISOTime`, `toFormat`, `toString` on grids that force exact boundary hits and empty intervals. Zero mismatches; half-open `[start, end)` is right everywhere.
- **Interval, 33,000 same-zone each:** `count`, `length`, `hasSame` — zero mismatches.
- **Interval, 6,500 mixed-zone** (start and end in different zones, DST edges, pre-1970):
  - `count`, `hasSame`, `length` × 9 units exact.
  - `count` with `useLocaleWeeks` exact.
  - `toDuration`, `lastDateTime`, `toISO*`, `toString` exact.
- **`splitBy`:** 17,500 cases (months from month-end, DST, mixed sign that still advances) exact apart from fractional-ms steps.
- **`Interval.fromISO`:** 6,500 random start/end/duration forms × 3 zones × setZone. The only differences contain a bracketed zone (documented deviation S-4 / quirk 11).
- **Info, 1,283 rows per run:** months, monthsFormat, weekdays, weekdaysFormat, eras, meridiems, start of week, minimal days, weekend for 11 locale tags × 5 numbering systems, plus `hasDST` (7 zones) and `isValidIANAZone` (11 names). Zero mismatches.

**Property checks without a reference:**
- `divide_equally` over 299,900 (length, parts) pairs always yields exactly `parts` pieces ending at the interval end; the float product `n·(len/n) < len` is absorbed by the snap in `plus`.
- `split_by` is lazy: 3 pieces of a 1.7e16-piece split took 20 µs.
- `split_by` terminates for negative, zero, sub-millisecond, huge and later-backwards steps.

**Matrices:** the casual and longterm tables agree with both Luxon builds (`toMillis` 3,000/3,000 exact against npm too).

**Tests:** quality is good — bit-exact vectors, a model-based set-operation test, a randomised tiling/termination test for `split_by`, and range-limit tests. Their only weakness is finding 1: the vectors encode master, labelled as 3.7.2.

## Lines read
- **4,906 source lines, every line:** `duration/mod.rs` 941, `matrix.rs` 580, `shift.rs` 414, `iso.rs` 539, `format.rs` 299, `human.rs` 402, `interval/mod.rs` 562, `split.rs` 237, `iso.rs` 355, `locale_string.rs` 196, `info.rs` 381.
- **About 450 of the 12,318 test lines:** headers, `split_by` tests, the vector layout. The test files were sampled, not read in full.
- Also read: the relevant parts of `docs/research/luxon-research.md` §4.3–4.5, `docs/parity.md` L220–L269, a grep of `docs/plan/deviations.md`, and the Luxon sources for `duration.js`, `interval.js` and `formatter.js` in both builds.

Scratch artefacts (generators, case files, Luxon builds) are under `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/` — `lx/gen.js`, `lx/gen2.js`, `lx/q3.mjs`, `luxon-master/`.
