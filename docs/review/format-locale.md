# Package review: formatting and locale

# Review: formatting and locale package (xtime vs Luxon 3.7.2)

**Verdict: approve with fixes.** The Luxon-parity core (token table, ISO/RFC 2822/HTTP/SQL, the 22 presets in Gregorian, relative time) is correct across ~995,000 differential cases. There is one real logic bug (negative zero under `Rounding::Round`), several edge and registry bugs, and one area — non-preset option bags — that diverges from Intl far more than the docs suggest.

Worktree head was `c2da098 Merge security review fixes`. No library code changed, nothing committed; the probe tests I added under `tests/` were deleted and `git status` is clean.

## How I tested

Luxon 3.7.2 source was run directly on Node 22 (ICU 78.3) from the scratchpad clone. A seeded generator wrote TSV cases, and a temporary Rust integration test replayed them against xtime. U+202F/U+00A0 were normalised to a plain space (documented deviation).

- **Instants:** 1900–2100, the full ±8.5e15 ms range, around year 0, around year 10000, 1800–1900 LMT, DST-transition days, midnight/noon edges.
- **Zones:** UTC, six IANA zones including Lord_Howe, St_Johns, Kathmandu, Monrovia and Apia, and fixed offsets including `UTC-0:30`, `UTC-3:30`, `UTC+5:30`, `UTC+14`.
- **Locales:** all 10, with 8 numbering systems and buddhist/roc/gregory calendars.

| Area | Cases | Unexplained mismatches |
|---|---|---|
| `to_format`, random token strings (incl. invalid runs, quotes, macro tokens) | 76,200 + 14,863 fuzz | 0 |
| `to_format` zone-name tokens and macros | 25,400 | 0 outside the documented zone-name deviation |
| `to_iso_with` / `to_iso_date_with` / `to_iso_time_with`, random option combinations | 101,600 | 0 (3,817 are the documented `[Etc/GMT+0:30]` quirk-24 deviation) |
| `to_iso`, `to_iso_date`, `to_iso_time`, `to_iso_week_date`, `to_rfc2822`, `to_http`, `to_sql*`, `to_json`, `Display` | 279,400 | 0 |
| `to_sql_with` / `to_sql_time_with`, option combinations | 25,400 | 0 |
| 22 presets × 10 locales, no zone name | 154,000 | 0 for Gregorian or no calendar; all 13,993 are buddhist/roc |
| 22 presets × 10 locales, with zone name | 88,000 | 0 with UTC + Gregorian; the rest are zone names or calendars |
| `to_locale_parts` | 1,100 | 0 outside zone names |
| `to_relative` (style, unit, round, rounding, padding, numbering, mixed zones, unit lists) | 113,571 | 554, all finding 1 (plus 3,164 from my own harness error, fixed and re-run clean) |
| `to_relative_calendar` | 78,813 | 0 outside the documented hour/minute "this hour" deviation |
| `expand_format` / `parse_format_for_opts`, all locales | 5,280 | 0 |
| Non-preset option bags | 20,000 random + 1,110 common | 10,479 and 183 (finding 3) |

Total: about 994,750 cases, plus about 60 hand-written probes.

One Luxon bug showed up and is not an xtime problem: Luxon's `x` token prints fractions (`253422322479233.97`) for |ts| above roughly 9e12, because `roundTo(i, 3)` loses precision. xtime prints the integer.

## Confirmed findings

### 1. Medium — negative zero is lost under `Rounding::Round`
`src/util/num.rs:186-189` (`js_round`), surfacing through `src/format/relative.rs:214`.

`js_round(-0.3)` computes `floor + 1.0 = +0.0`; JavaScript `Math.round(-0.3)` is `-0`. `format_relative` picks past or future from the sign bit, so a small past difference prints as future when a unit is given explicitly.

```rust
let base = DateTime::from_millis(1_594_816_496_789).unwrap();
let o = RelativeOptions::new().base(&base).unit(Unit::Day).rounding(Rounding::Round);
base.minus(Duration::from_hours(5)).unwrap().to_relative_with(&o)
// xtime: "in 0 days"      Luxon: "0 days ago"
// fr:    "dans 0 jour"    Luxon: "il y a 0 jour"
```

- 554 of the random cases hit this, in every locale (e.g. ja `0 時間後` vs Luxon `0 時間前`).
- Trunc, Ceil, Floor and Expand are correct, as is the automatic-unit path.
- Fix: `let r = if x - floor >= 0.5 { floor + 1.0 } else { floor }; if r == 0.0 { r.copysign(x) } else { r }`. Add a test with an explicit unit, `Round`, and a difference in (−0.5, 0).

### 2. Medium — a registered locale's `week` is ignored when its tag has a region
`src/locale/mod.rs:1002-1018` (`LocaleConfig::week_settings`).

The region table is consulted before the locale's own data, so `LocaleData.week` is dead for any registered tag with a region.

```rust
let mut data = Locale::resolve("en-US").data().clone();
data.tag = "tlh-QO".into();
data.week = WeekSettings::new(3, 7, &[1]).unwrap();   // weeks start Wednesday
Locale::register(data).unwrap();
DateTime::utc_ymd(2014, 8, 6).unwrap().set_locale("tlh-QO").local_weekday()
// 3 (world default, Monday first); expected 1. Registered as "tlh" it gives 1.
```

- Fix: when the data found is an exact match for the requested base tag (not a fallback), use `data.week`; otherwise use the region table.
- No test covers this.

### 3. Medium — non-preset option bags diverge from Intl much more than the docs imply
`src/format/presets.rs:423-468` (`rewritten`), `:508-583` (`date_items`), `:624-689` (`pattern_items`).

- 52% of random bags and 16.5% (183 of 1,110) of a hand-picked list of common bags differ from Luxon.
- `tests/format_luxon_bags.rs` only lists the calls that already match ("of the 1360 sampled calls, the 1144 listed here print exactly…"). The 216 that differ are neither asserted nor listed in `format_differences.rs`.

Concrete cases, all run (`2014-08-06T13:07Z`):

| Bag | Locale | Luxon | xtime |
|---|---|---|---|
| `{day: numeric}` | en-GB, fr, it, pt-BR, ru | `6` | `06` |
| `{weekday: short}` | de | `Mi` | `Mi.` |
| `{hour: numeric}` | de / fr / ja | `13 Uhr` / `13 h` / `13時` | `13` |
| `{year: numeric}`, `{day: numeric}` | ja | `2014年`, `6日` | `2014`, `6` |
| `{weekday: short, month: short, day: numeric}` | en-GB | `Wed 6 Aug` | `Wed, 6 Aug` |
| `{weekday: long, day: numeric}` | fr | `mercredi 6` | `mercredi, 06` |
| `{month: short, year: numeric}` | de | `Aug. 2014` | `Aug 2014` |
| `{month: numeric, day: numeric}` | de | `6.8.` | `6.8` |
| `{year, month: narrow, day, hour, minute}` | en-US | `J 18, 1980, 2:25 AM` | `J 18, 1980 at 2:25 AM` |
| `{era: short, year: numeric}` | ja / ru | `西暦2014年` / `2014 г. н. э.` | `2014 西暦` / `2014 н. э.` |

Suggested fixes, cheapest first:
- **Day padding:** `NumWidth::Numeric` is documented as "as many digits as needed", so `presets.rs:439` should rewrite `dd`→`d` when the bag has no numeric month.
- **Lone weekday:** switch `E`→`c` when the weekday is the only date field, as is already done for a lone month (`M`→`L`).
- **Injected weekday:** `presets.rs:535` hard-codes `", "`; take the separator from the locale's `date_med_with_weekday`.
- **Narrow month:** `presets.rs:509`/`:676` treat it as long for the join; use the medium join.
- **Docs and tests:** say in `to_locale_string` that only the presets are Intl-exact, and pin the differing bags in `format_differences.rs`.

### 4. Low–medium — Gregorian year 0 is labelled with the wrong era
`src/locale/calendar.rs:65` (`if gregorian_year < 0`), reached from `src/format/datetime.rs:178-181` and `:132-141`.

- `to_locale_string` prints the year of the era (year 0 → `1`) but picks the era with `< 0`, so `{year, era}` for year 0 prints **`1 AD`**, a different year. Luxon prints `1 BC` (ja `紀元前1年`; xtime `1 西暦`).
- `to_format("G")` in year 0: Luxon gives BC in every locale except en-US (`fr`: `av. J.-C.`, `en-GB`: `BC`); xtime gives AD everywhere.
- Fix: use `year <= 0` whenever `mode.intl` is set or the locale is not en-US; keep `< 0` only for Luxon's English fast path.
- No test covers year 0.

### 5. Low–medium — `set_locale` with an unsupported `-u-ca-` makes later `*_with` calls fail
`src/locale/mod.rs:962-979` (`merged`).

```rust
let d = DateTime::utc(2014,8,6,13,7,4,54).unwrap().set_locale("fr-u-ca-islamic");
d.to_format("yyyy LLL")                 // "2014 août", silently Gregorian
d.to_format_with("yyyy", &FormatOverrides::new().numbering_system(NumberingSystem::Arab))
                                        // Err(UnsupportedCalendar("islamic"))
d.to_relative_with(&RelativeOptions::new().numbering_system(NumberingSystem::Arab))  // same Err
d.reconfigure(&LocaleOptions::new().numbering_system(NumberingSystem::Arab))         // same Err
```

- The override has nothing to do with calendars; the value's own stored tag is re-parsed and rejected.
- Fix: strip the unsupported `ca` keyword in `set_locale`, as S-12 already does for the default locale, or have `merged` pass `self.calendar` through without re-validating the tag.

### 6. Low — buddhist/roc output differs from Luxon beyond the documented untranslated era names
`src/format/presets.rs:552-581`, `src/format/datetime.rs:118-130`.

- **Era placement.** The era is always inserted directly after the year:
  - ja `2557 BE年8月6日` vs Luxon `仏暦2557年8月6日`
  - ru `2473 BE г.` vs Luxon `2473 г. BE`
  - ja DATE_SHORT `2572 BE/2/23` vs Luxon `BE2572/2/23`
- **Before 1582-10-15.** ICU's buddhist and roc calendars are Julian there, so Luxon's day, month and year differ (e.g. `d` → 11 in Luxon, 4 in xtime). xtime is proleptic Gregorian. Arguably better, but undocumented.
- **en-GB patterns.** With buddhist/roc, ICU uses different patterns (`02:00:27 UTC` vs xtime `2:00:27 UTC`; token `L` → `05` vs `5`).
- Fix: place the era per locale (before the year for ja, after the trailing literal for ru) and document the other two in `format_differences.rs`.

### 7. Low — zone-name digits ignore the numbering system
`src/format/locale_string.rs:21-45`.

- With `deva`: Luxon `३:०८:५० PM GMT-११`, xtime `३:०८:५० PM GMT-11`. Same for `GMT+5:30`-style names.
- Fix: map ASCII digits of the offset name through `loc.digits()` in intl mode.

### 8. Low — `Locale::register` accepts data that then formats silently wrong
`src/locale/validate.rs:136-155`, `src/format/presets.rs:497-504`.

- Empty `time_with_seconds` / `date_med` are accepted. `DATETIME_MED_WITH_SECONDS` then prints `8/6/2014, 12:04 PM` — seconds and short month dropped, no error.
- Only `date_short` and `time_simple` are checked for emptiness, and only to switch wholesale to en-US.
- Fix: reject empty required patterns in `validate`, or fall back per slot to en-US.

### 9. Low — `LocaleData.hour_cycle` is a public field nothing reads
`src/locale/mod.rs:59-60`.

- A grep finds no reader outside data tables and tests; the patterns decide the clock.
- Setting it on a registered locale does nothing. Remove it, or document it as informational.

### 10. Low — language-specific hard-coding applies to registered locales
- `src/format/relative.rs:45-69`: `TWO_DAYS` supplies `vorgestern` etc. for any tag whose data language is de/es/fr/…, including a user-registered `de-AT`.
- `src/format/presets.rs:659-668`: the es `({1})` zone join and the ja `H時mm分ss秒` pattern apply likewise.
- Fix: move these into `LocaleData` (a ±2 slot in `auto`, a `time_full` pattern) or restrict them to the built-in statics with `ptr::eq`.

### 11. Nit — doc comments that do not match the code
- `src/format/datetime.rs:294`: "`allow_z` enables the `Z`-family and zone-name tokens". It only switches `Z` output for a fixed zero offset; the tokens are always on.
- `src/locale/mod.rs:600-602`: register "fails when … a unit or relative-time pattern holds anything but one `{0}`". `validate.rs:71` accepts zero (`Some((0 | 1, 0))`) and a test relies on `"years"` passing.
- `src/locale/week.rs:176-181`: `LIKELY_REGION` is described as ICU 78.3 data but sits outside the GENERATED block and `gen.mjs` does not produce it, so it will drift on regeneration.
- `expand_format` falls back to the default locale on an unsupported calendar while `parse_format_for_opts` returns `None` (`presets.rs:830-861`). Ran: `"M/d/yyyyy"` vs `None` for `fr-u-ca-islamic`.

### 12. Nit — API and DX
- `FormatOptions` is `#[non_exhaustive]` with public fields and no builder methods. Outside the crate, `FormatOptions { hour12: Some(false), ..FormatOptions::TIME_SIMPLE }` does not compile; users must write `let mut f = …; f.x = …;` and cannot build one in a `const`. Add `const fn` builders as on `IsoOptions`.
- `parse_locale_tag` (`mod.rs:737-827`) rejects extlang subtags (`zh-yue`, `zh-cmn-Hans`). The whole tag becomes `en-US`, including `locale()` and any `-u-nu-` keyword. Luxon/Intl accept them.
- `Locale::register` accepts a tag with a `-u-` extension (`tlh-ZZ-u-nu-arab`). It is keyed under `tlh-zz`, the numbering keyword is ignored, and `available_tags` lists the full string.

### 13. Test quality
- `format_luxon_bags.rs` is survivor-filtered (finding 3).
- `tests/locale_all.rs` (`every_preset_composes_and_renders`) renders through `tests/locale_support`, a second implementation of composition, not through the library formatter. It validates data, not `pattern_items`.
- Missing: negative-zero rounding with an explicit unit; year 0 eras; registered locale with a region and custom week; registered locale with empty patterns going through `to_locale_string`; output-calendar presets in ja/ru.

## Suspected (not confirmed by a run)
- `src/format/relative.rs:174`: Luxon's English path uses `Math.abs(count)` stringified, so a huge count prints in exponent form. xtime uses `js_number_to_string`, which should match; not probed beyond ~73,000 days.
- `LocaleConfig::week_settings` for a built-in served by fallback with a script and no region (`zh-Hant`): the likely-region table is keyed by language only, so it would give CN instead of TW. Not run.

## Verified correct
- **Token table:** every token, widths and padding; 12/24-hour at midnight and noon; `S`/`SSS`/`u`/`uu`/`uuu` (5 → `5 005 005 00 0`, 999 → `999 999 999 99 9`).
- **Years and weeks:** `kk`/`kkkk` vs `yy`/`yyyy`; `n`/`nn`/`ii`/`iiii` with locale week rules; negative years including `yy` → `-05`; years above 9999; `G`/`GG`/`GGGGG` away from year 0; ordinal and quarter; `X`/`x` for negative timestamps.
- **Offsets:** `Z`/`ZZ`/`ZZZ` for negative sub-hour offsets (`-0:30 -00:30 -0030`) and LMT.
- **Quoting:** `'it''s'`, unterminated quotes, `''`, unknown runs copied verbatim.
- **ISO:** every `IsoOptions` combination, including date precisions with offset, prefix, suppress flags and basic format.
- **Presets:** all 22 in all 10 locales with Gregorian; `expand_format` and `parse_format_for_opts` in all locales.
- **Relative:** plural selection (ru one/few/many, fr 0/1/1.5); grouping and min-grouping in es/it; Arabic separators; unit thresholds; padding; mixed-zone bases; `to_relative_calendar` words including ±2 days.
- **Numbering and hour cycles:** the 8 numbering systems tested, including the bidi-marked minus in `arab`/`arabext`; hour cycles h11/h12/h23/h24.
- **Week data:** en, en-GB, pt, pt-PT, ja, he, ar, fr-CA, es-MX, en-001.

## Lines read
- **Fully, line by line (about 8,000):**
  - `src/format/*` (2,819)
  - hand-written `src/locale/*.rs` including `en.rs` (3,319)
  - `src/locale/data/mod.rs` and `ru.rs` (642)
  - `tools/localegen/*` (1,201)
- **Spot-checked:** the other seven data files — patterns, separators, eras, plural rule.
- **Not read line by line:** the 8,430 lines of `tests/format_*.rs` and `tests/locale_*.rs`. I read headers, the test inventory and samples only; `format_differences.rs` by its doc comments.
- **Reference docs:** `deviations.md` and `locale-data-notes.md` in full. I did not re-read `luxon-research.md` or proposal §7.10–7.12; Luxon itself was the oracle.
