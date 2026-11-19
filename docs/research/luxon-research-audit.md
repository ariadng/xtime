# Luxon research audit (merged)

This audit covers `docs/research/luxon-research.md` (the "original report"). It does not edit that report. Section 1 is the list the team should use to decide which Luxon build xtime follows.

## 0. Method

- **Who did what.** Six Sonnet helper agents did the area audits, one per area: 1 DateTime API, 2 Duration, 3 Interval, 4 Zones/Settings/Info, 5 formatting and parsing, 6 validity and math. They worked from briefs I wrote (`docs/research/audit/brief-1.md` … `brief-6.md`). The orchestrator spawned them, because my session has no tool for spawning agents. Their raw outputs are `docs/research/audit/area-1.md` … `area-6.md`. I (the research lead) verified their findings and merged them into this file.
- **Which builds.**
  - The original report and five of the six helpers (areas 1, 3, 4, 5, 6) used the clone at `scratchpad/src/luxon`. That clone is **moment/luxon master at commit `f427515`** ("Rewrite Duration#shiftTo and normalize…", 2026-08-09). It is unreleased, but still reports `VERSION = "3.7.2"`.
  - The **published 3.7.2** is tag commit `4262a38` (clone at `scratchpad/a2/luxon`). I confirmed that `scratchpad/lx/node_modules/luxon/src` (npm `luxon@3.7.2`) is byte-identical to that tag (`diff -rq` gives no output).
  - Helper 2 found this version split. I re-checked all of it.
- **How I verified.**
  - I diffed the two `src/` trees file by file. Ten source files differ (section 1).
  - Every edge-case row in section 4 (271 rows) was re-executed by me with one harness against both builds. The harness is `scratchpad/merge/harness.mjs`, the cases are in `cases.mjs`, and the raw results are `master.json` / `tag.json`. The run used `/opt/node22/bin/node` (Node 22.23.5, ICU 78.3, tzdata 2026e), `TZ=America/New_York`, `LANG=en_US.UTF-8`, and `Settings.now = Date.UTC(2020,6,15,12,34,56,789)` unless a row says `now=Jan` (`Date.UTC(2020,0,15,12)`).
  - All Settings were reset and `Settings.resetCaches()` was called before each row.
  - Helper rows that did not reproduce, or that duplicated other rows, were dropped or merged.
  - Claims I could not run are marked "(source)" or "(unverified)".
- **Notation.**
  - `D` = DateTime, `Du` = Duration, `I` = Interval, `Locale` = internal `src/impl/locale.js` default export.
  - `NYo` = `{zone:"America/New_York"}`, `Uo` = `{zone:"utc"}`, `To` = `{zone:"Asia/Tokyo"}`, `LHo` = `{zone:"Australia/Lord_Howe"}`.
  - `u(s)` = `D.fromISO(s,{zone:"utc"})`, `ny(s)` = `D.fromISO(s,{zone:"America/New_York"})`, `Iv(a,b)` = `I.fromDateTimes(u(a),u(b))`, `nz(x)` = `Info.normalizeZone(x)`.
  - Results are printed as follows: a DateTime as `toISO()` or `INVALID(reason / explanation)`; an Interval as `toISO()`; a Duration as `JSON(toObject())`; a zone as `Zone(type "name" valid=…)`.

---

## 1. Master `f427515` vs published 3.7.2 (`4262a38`)

`diff -rq` lists ten differing source files: `datetime.js`, `duration.js`, `interval.js`, `impl/conversions.js`, `impl/formatter.js`, `impl/regexParser.js`, `impl/tokenParser.js`, `impl/util.js`, `zones/IANAZone.js`, `zones/fixedOffsetZone.js`.

Diffs with no behavioural effect:
- `impl/conversions.js`: JSDoc `@ignore` only.
- `impl/util.js`: adds the `snapFloatingPoint` helper (its effect is listed under D7–D11), plus JSDoc.
- In `datetime.js`: JSDoc fixes; `parseDataToDateTime` is exported; an internal `opts.overrideNow` is added to `fromObject` (used only by D5).
- In `regexParser.js`: `"weekDay"` → `"weekday"` key in `extractISOWeekData`. This has no effect, because unit normalization lowercases keys. `fromISO("2016-W21-3")` gives the same result on both.
- Tests and docs also differ. `docs/parsing.md` swaps the standalone/format columns of the token table.

The behavioural differences are below. Each was verified by running both builds. Output is shown as master → tag.

| ID | difference (file) | minimal expression | master f427515 | published 3.7.2 | inventory IDs affected |
|---|---|---|---|---|---|
| D1 | `wasHole` getter and its tracking through `fixOffset`/`quickDT`/`fromObject`/`set`/`plus`/`setZone` exist only on master (`datetime.js`) | `D.local(2017,3,12,2,30,NYo).wasHole` | `true` | `undefined` (no getter; the DateTime value itself is the same `2017-03-12T03:30:00.000-04:00`) | L081, L410 (the hole shift itself is identical on both; only the flag differs) |
| D2 | Basic-format ISO offsets: master omits the colon, tag always prints `±HH:MM` (`datetime.js` `toISOTime` helper) | `ny("2016-05-25T09:08:07").toISO({format:"basic"})`, `.toISOTime({format:"basic"})` | `20160525T090807.000-0400`, `090807.000-0400` | `20160525T090807.000-04:00`, `090807.000-04:00` (`Z` unaffected) | L141, L142, L151, L266, L268 |
| D3 | `reconfigure()` accepts `weekSettings` only on master; the tag silently ignores it (`datetime.js`) | `u("2014-08-06").reconfigure({weekSettings:{firstDay:3,minimalDays:1,weekend:[1,2]}}).startOf("week",{useLocaleWeeks:true}).toISODate()` | `"2014-08-06"` | `"2014-08-03"` (system en-US week used) | L121 (weekSettings via creation options and `Settings.defaultWeekSettings` work on both) |
| D4 | `fromHTTP` passes `opts` instead of `text` into the error explanation on the tag (`datetime.js`) | `D.fromHTTP("garbage").invalidExplanation` | `the input "garbage" can't be parsed as HTTP` | `the input "[object Object]" can't be parsed as HTTP` | L031 |
| D5 | `Interval.fromISO`: master parses the end with `parseISOIntervalEnd` (abbreviated ends; missing units, offset and zone inherited from the start via `overrideNow` and `zone: start.zone`). The tag parses both halves independently with `DateTime.fromISO(part, opts)`, so missing date parts come from **now**, and the end does not inherit the start's offset (`interval.js`, `regexParser.js`, `datetime.js`) | `I.fromISO("2008-02-15/03-14",Uo)` | `2008-02-15T00:00:00.000Z/2008-03-14T00:00:00.000Z` | `2008-02-15T00:00:00.000Z/2020-07-14T17:00:00.000Z` (`03-14` read as time 03:00−14:00 today) | L231, L409, L041 |
| | | `I.fromISO("2007-12-14T13:30/15:30",Uo)` | `…/2007-12-14T15:30:00.000Z` | `…/2020-07-15T15:30:00.000Z` | |
| | | `I.fromISO("2009-W01-1/W01-7",Uo)`, `"2009-001/100"`, `"2007-11-13T09:00+05:00/11-15T12:00"`, `"2025-W20-1T09/W21-3T15:30"`, `"2017-W01-1/0"`, `"2017-01-01T10:00/T12"` | valid (see E112–E118) | `INVALID(unparsable …)` | |
| | | `I.fromISO("2007-11-13T09:00+05:00/2007-11-13T12:00",Uo)` | `2007-11-13T04:00:00.000Z/2007-11-13T07:00:00.000Z` (end in +05:00) | `2007-11-13T04:00:00.000Z/2007-11-13T12:00:00.000Z` (end in `zone` option) | |
| | | same with `{setZone:true}` (no zone) | `…09:00:00.000+05:00/…12:00:00.000+05:00` | `…09:00:00.000+05:00/…12:00:00.000-05:00` | |
| | | `I.fromISO("2017-01-31T00:00/02",Uo).invalidReason` | `"end before start"` | `null` (valid; end = 02:00 today) | |
| | | `I.fromISO("P1D/15")` | `2020-07-14T00:00:00.000-04:00/2020-07-15T00:00:00.000-04:00` | `2020-07-14T15:00:00.000-04:00/2020-07-15T15:00:00.000-04:00` | |
| D6 | `Interval#hasSame` on an empty interval: tag always `true`, master compares the endpoints (`interval.js`) | `I.fromDateTimes(D.fromISO("2023-01-01T10:15:00.000+00:00",{zone:"UTC+2"}), D.fromISO("2023-01-01T10:15:00.000+00:00",{zone:"UTC+1"})).hasSame("hour")` | `false` | `true` | L246 |
| D7 | `Duration#shiftTo` algorithm. Master: the four-pass algorithm with `snapFloatingPoint` (report §4.4). Tag: older two-phase "boil down into target units" followed by `normalizeValues` (`duration.js`) | `Du.fromObject({days:396}).shiftTo("years","months","hours")` | `{"years":1,"months":1,"hours":24}` | `{"years":1,"months":1,"hours":144}` | L211, L210, L221, L394, L170, L270 (consumers: `as`, `toFormat`, `diff` lower-order units, `Interval#toDuration`) |
| | | `Du.fromMillis(365*86400000).shiftTo("years","months","days")` | `{"years":1,"months":0,"days":0}` | `{"years":1,"months":0,"days":5}` | |
| | | `Du.fromObject({months:12,days:730}).shiftTo("years","months","days")` | `{"years":3,"months":0,"days":0}` | `{"years":3,"months":0,"days":10}` | |
| | | `Du.fromObject({weeks:5}).shiftTo("months","days")` | `{"months":1,"days":7}` | `{"months":1,"days":5}` | |
| | | `Du.fromObject({hours:1,seconds:-1}).shiftTo("hours","minutes")` | `{"hours":1,"minutes":-0.016666666666666666}` | `{"hours":0,"minutes":59.983333333333334}` | |
| | | `Du.fromObject({days:1.1}).shiftTo("days","hours")` | `{"days":1,"hours":2.400000000000002}` | `{"days":1,"hours":2.4000000000000004}` | |
| | | `Du.fromObject({hours:1.17}).toFormat("h:mm:ss")` | `"1:10:11"` | `"1:10:12"` | |
| | | `Du.fromObject({days:400}).toFormat("y M d")` | `"1 1 5"` | `"1 1 10"` | |
| | | `u("2017-03-01T05:07:09.123").diff(u("2017-01-01T00:00"),["months","hours","minutes"]).toObject()` | `{"months":2,"hours":5,"minutes":7.15205}` | `{"months":2,"hours":5,"minutes":7.152049999999974}` | |
| | Unchanged on both builds (not in D7): `{hours:1,seconds:30}→minutes,ms`; `{years:1,days:-1}→months,days` = `{11,29}`; `{hours:3,minutes:-122}` = `{0,58}`; `{minutes:-125}` = `{-2,-5}`; `{months:4,weeks:2,days:6}→weeks,hours` = `{18,144}`; `{minutes:0.3}→seconds` = 18; `{minutes:61}→hours`; `{years:2.5}→years,months`; all `as()` examples of report §4.4 except longterm ms (D11) | | | | |
| D8 | `shiftTo()` with no units: master = shiftTo(current units); tag returns `this` unchanged | `Du.fromObject({years:0,days:367}).shiftTo()` | `{"years":1,"days":2}` | `{"years":0,"days":367}` | L211 |
| D9 | `normalize()`: master = `shiftTo()`; tag = separate `normalizeValues` (sign-factor roll-up with `Math.floor`, then fractions pushed down; key order follows the input) | `Du.fromObject({minutes:1,seconds:-0.5}).normalize()` | `{"minutes":1,"seconds":-0.5}` (mixed sign survives) | `{"minutes":0,"seconds":59.5}` | L213, quirk 10 of report §9 is master-only |
| | | `Du.fromObject({minutes:61,hours:0}).normalize().toObject()` | `{"hours":1,"minutes":1}` | `{"minutes":1,"hours":1}` (key order) | |
| | Unchanged on both: every `normalize()` example in report §4.5 (`{years:2,days:5000}`, `{hours:12,minutes:-45}`, `{years:2.5,days:0,hours:0}`, `{hours:-12,minutes:45}`, `{years:1,months:-13}`, `{days:5000}`), `{hours:-1,minutes:30}`, `{months:1,days:-32}` | | | | |
| D10 | `rescale()`: master = `shiftToAll()` then drop zeros; tag = `normalize().shiftToAll()` then drop zeros (with the D7 algorithm) | `Du.fromObject({days:400}).rescale()` | `{"years":1,"months":1,"days":5}` | `{"years":1,"months":2,"weeks":1,"days":1}` | L214 |
| D11 | Near-integers are snapped in `shiftTo`/`as` only on master | `Du.fromObject({years:1},{conversionAccuracy:"longterm"}).as("milliseconds")` | `31556952000` | `31556951999.999996` (`toMillis()` is `31556951999.999996` on both) | L210 |
| | | `Du.fromObject({months:1},{conversionAccuracy:"longterm"}).as("weeks")` | `4.3481250000000005` | `4.348125000000001` | |
| D12 | `Duration#toISO` number rendering: master `toISONumber` (exponent form expanded with `toFixed(20)`, trailing zeros stripped — buggy for ≥1e21 with trailing zeros); tag `String(v)` | `Du.fromObject({years:1e-7}).toISO()`, `{years:1e30}`, `{years:1e-21}` | `P0.0000001Y`, `P1e+3Y` (bug: value becomes 1000), `P0Y` | `P1e-7Y`, `P1e+30Y`, `P1e-21Y` (not re-parseable by `fromISO`) | L217, L219 |
| | | `Du.fromObject({milliseconds:1}).shiftTo("hours").toISO()` | `PT0.00000027777777777778H` | `PT2.7777777777777776e-7H` | |
| D13 | `toFormat` `signMode:"negativeLargestOnly"` when the largest unit is 0: master prints `-0`, tag loses the sign (`formatter.js`) | `Du.fromObject({seconds:-30}).toFormat("m:ss",{signMode:"negativeLargestOnly"})` | `"-0:30"` | `"0:30"` | L222 |
| D14 | `toHuman` with quarters: master folds quarters into months (`quarters * matrix.quarters.months`); tag passes unit `quarter` to Intl and throws | `Du.fromObject({quarters:1},{locale:"en-US"}).toHuman()` | `"3 months"` | `THROWS RangeError: Invalid unit argument for Intl.NumberFormat() 'quarter'` | L223 |
| D15 | `fromFormat` 12-hour validation (`h` together with `a`): master makes hours outside [1,12] invalid; tag accepts them (13 PM → 13, 0 AM → 0) (`tokenParser.js`) | `D.fromFormat("13:07 PM","h:mm a",Uo)` / `D.fromFormat("00 AM","hh a",Uo)` | `INVALID(the 12-hour value "13" is not in the [1, 12] range / null)` / `INVALID(… "0" …)` | `2020-07-15T13:07:00.000Z` / `2020-07-15T00:00:00.000Z` | L372 (L339 formatting unaffected) |
| D16 | Whitespace inside localized names in `fromFormat`: master matches any `\s` (and normalizes it); tag only treats space and U+00A0 as interchangeable (`tokenParser.js` `fixListRegex`/`stripInsensitivities`) | `D.fromFormat("Anno Domini 2014","GG yyyy",Uo).isValid`, with `\t`, with ` ` | `true`, `true`, `true` | `false`, `false`, `true` | L372, L374, L375, L379 (all name tokens: meridiems, months, weekdays, eras) |
| D17 | RFC 2822 obsolete zone `UT` is in the table only on master (`regexParser.js` `obsOffsets`) | `D.fromRFC2822("Tue, 01 Nov 2016 13:23:12 UT",Uo)` | `2016-11-01T13:23:12.000Z` | `INVALID(mismatched weekday / you can't specify both a weekday of 2 and a date of null)` (an undefined offset makes the inner DT invalid) | L030, L402 |
| D18 | IANA name canonicalization: master stores the Intl-canonical id when it differs only by case, and adds static `IANAZone.normalizeZone`; tag keeps the input string as-is (`zones/IANAZone.js`) | `IANAZone.create("america/new_york").name` | `"America/New_York"` | `"america/new_york"` | L282, L285 (absent on tag), L287, L294, L174 |
| | | `IANAZone.create("america/new_york").equals(IANAZone.create("America/New_York"))`; `u…setZone("america/new_york").equals(…setZone("America/New_York"))` | `true`; `true` | `false`; `false` | |
| | | `IANAZone.normalizeZone("EST5EDT")` | `"EST5EDT"` (ICU 78) | `THROWS TypeError: IANAZone.normalizeZone is not a function` | |
| | `isValidZone` results are the same on both (implementation changed from `.format()` to `resolvedOptions()`) | | | | L283, L305 |
| D19 | `FixedOffsetZone#isValid`: master = `Number.isInteger(offset)`; tag always `true` (`zones/fixedOffsetZone.js`) | `D.utc(2020,1,1,12).toUTC(0.5)` → `[isValid, toISO(), offset, zoneName]` | `[false, null, null, null]` (invalid "unsupported zone", explanation `the zone "UTC+0" is not supported`) | `[true, "2020-01-01T12:00:30.000+00:00", 0.5, "UTC+0"]` | L289, L291, L115, L294 |
| | | `FixedOffsetZone.instance(1.5).isValid`, `nz(NaN).isValid`, `D.utc(2014,1,1).setZone(90.5).isValid` | `false`, `false`, `false` | `true`, `true`, `true` | |

**Inventory IDs touched by master-vs-tag differences (19 items D1–D19):** L030, L031, L041, L081, L115, L121, L141, L142, L151, L170, L174, L210, L211, L213, L214, L217, L219, L221, L222, L223, L231, L246, L266, L268, L270, L282, L283*, L285, L287, L289, L291, L294, L305*, L372, L374, L375, L379, L394, L402, L409, L410 (42 IDs, 40 with an observable difference). (* = implementation changed but no observable difference found.)

**Recommendation for the planners.** The original report's algorithm sections describe **master**. Master is a strict improvement on all 19 items, except D12's `1e+3` bug and arguably D2 (master's no-colon basic offsets are ISO-correct). If xtime targets "published 3.7.2" for test-vector parity, use the `tag` columns above and in section 4. If it targets "Luxon as it will next be released", use master.

---

## 2. Missing items (not in the inventory L001–L422)

Each item was verified by running it (row references point to section 4) unless marked (source). Areas follow the helper split.

### 2.1 DateTime API (area 1)
1. Fractional `ts` is legal. `fromMillis`/`fromSeconds` store any finite number. `plus(number)` adds fractional ms. Fields truncate toward zero (`-1.5` reads as `.999`). `toMillis`, `valueOf`, `equals`, comparisons and `diff` use the fraction. Calendar ops rebuild from fields and drop it (E011–E013; `datetime.js` `tsToObj`, `fromMillis`, `adjustTime`).
2. Year 0–99 time-overflow quirk in `objToLocalTS` (`impl/util.js`): carries out of hour/minute/second/ms are lost, so the result is a day early. This affects `set`, `fromObject` and `fromISO` with hour 24 (E001–E008).
3. `set({ordinal:≤0})` and very negative `weekNumber` give an invalid DateTime ("invalid input") via `uncomputeOrdinal` (E009).
4. `fromObject` uses truthiness for week keys (`weekday:0`, `weekYear:0`, `weekNumber:0` are ignored → now; `weekday:0` with Gregorian fields skips validation). `set` uses `isUndefined`, and week keys make it ignore `year`/`month`/`day` (E018–E021, E261).
5. `plus`/`minus` argument rules:
   - an invalid Duration argument throws `Invalid unit value NaN` (E015);
   - `null` throws `Duration.fromObject: argument expected to be an object, got null` (E016);
   - duplicate keys normalizing to the same unit: the last one wins (E014);
   - an array argument throws `InvalidUnitError: Invalid unit 0` (source);
   - the fractional part always uses the casual matrix, even for a longterm Duration.
6. `local()`/`utc()` argument handling:
   - options are recognized only as the last argument and only if it is an object;
   - there is no string coercion (`local("2017")` is invalid "unit out of range … of type string") (E022);
   - `utc()` overrides `opts.zone` and mutates the options object (E023).
7. ISO output option rules:
   - `format` is extended only for the exact string `"extended"`;
   - `precision` accepts the DateTime unit names `quarter`/`weekday`/`ordinal`/`weeknumber`/`weekyear` and produces malformed output without the `T`;
   - `precision:null` throws `TypeError`;
   - `toISODate` ignores precisions finer than a day;
   - `toISOTime` with year/month/day precision returns only the offset and drops `includePrefix`;
   - `precision` combines with `suppressSeconds` (E025–E028).
8. Technical formats (`toISOWeekDate`, `toRFC2822`, `toHTTP`, `toSQL*`) always use en-US with forced ASCII digits, and pad years with `kkkk`/`yyyy` rather than ISO extended years (E029).
9. Argument roles of `toLocaleString(formatOpts, opts)`: only the second argument changes the Locale. `locale`/`numberingSystem`/`outputCalendar` inside `formatOpts` have no effect. Verified: under `LC_ALL=fr_FR` `toLocaleString({locale:"es", ...DATE_FULL})` → `25 septembre 2017`; docs/intl.md claims Spanish. `toLocaleParts(opts)` and `resolvedLocaleOptions(opts)` use their single argument for both.
10. Option-level behaviours of `toRelative`/`toRelativeCalendar`:
    - `padding` applies even when `this == base` (E034);
    - `unit` is not validated, and the English path accepts only plural keys (`unit:"day"` throws `TypeError`, E033);
    - `numberingSystem` is ignored in the English path (E032);
    - an invalid `base` gives "in 0 seconds" (source);
    - `style` is validated only on the Intl path;
    - `toRelativeCalendar` honours `style`.
11. `diff` options: all Duration creation options (`locale`, `numberingSystem`, `conversionAccuracy`, `matrix`) pass through, and an empty unit array throws `InvalidUnitError: Invalid unit undefined` (E250).
12. `FixedOffsetZone.instance`/`toUTC` have no range check, and fixed names do not pad minutes (`toUTC(5)` → `UTC+0:5`) (E030).
13. JS-protocol facts (low value): there is no `Symbol.toPrimitive`; `get(unit)` returns any property.

### 2.2 Duration (area 2)
1. `toHuman` option pass-through: the same `opts` goes to both `Intl.NumberFormat` and `Intl.ListFormat`.
   - `type:"disjunction"` gives "or" (E091), and `style` collides with ListFormat style.
   - `useGrouping:false` is the default (E090).
   - The `floor` and `padTo` options are consumed by PolyNumberFormatter.
   - At most 3 fraction digits are printed (E090).
   - `-0` prints as `-0 hours` (E086).
   - en-US list styles (E089).
2. `toMillis`/`valueOf` consequences: comparisons and `+d` work; template strings use ISO; JSON uses `toJSON`; `toMillis` uses the matrix and skips falsy units.
3. Invalid-Duration surface:
   - getters return NaN, and config getters return null;
   - `invalidExplanation` is null when omitted;
   - `Duration.invalid()` with no reason throws;
   - under `throwOnInvalid`, `fromISO` and `fromISOTime` throw;
   - operations on an invalid Duration do not validate their arguments.
4. Accuracy and matrix constructor rules:
   - only the exact string `"longterm"` counts (`"Longterm"` → casual, E096);
   - a matrix overrides the accuracy, while the property still reports the accuracy;
   - matrices are not validated;
   - `casualMatrix`/`accurateMatrix` are exported from `src/duration.js` but not from `luxon.js`.
5. `fromObject` coercion: `Number(v)` semantics (`"0x10"`→16, `"  "`→0, `[5]`→5, E095), arrays accepted, `-0` kept in `values`, and a Duration passed as the object throws `Invalid unit values`.
6. `normalizeUnit` with non-string input: a number throws `TypeError` (E099), and `null`/`undefined` throw `InvalidUnitError`.
7. Key-order rules:
   - `plus`/`minus`/the `shiftTo` family use canonical order;
   - `set`/`mapUnits`/`negate`/`removeZeros` keep insertion order (E102);
   - order matters for `toFormat`'s `largestUnit`.
8. `mapUnits` coerces return values with `asNumber` (`null`→0, E098).
9. `toISO` rounding: `roundTo(seconds + ms/1000, 3)` with `Math.round`, and there is no carry (`59.9996s`→`PT60S`). Mixed signs are emitted per component (E075, E076).
10. ISO duration parse details (E071–E074):
    - at most 20 integer digits per field;
    - `+` signs rejected;
    - `,` decimals only for seconds;
    - unit order enforced;
    - no surrounding whitespace;
    - `PT1.-5S` accepted;
    - `fromISOTime` performs no range checks (E101).
11. `toFormat` numbers always go through `Intl.NumberFormat`, because `signDisplay` is always passed:
    - ICU rounding (E083);
    - `minimumIntegerDigits` applies to the integer part (`01.5`, E084);
    - any run of letters is a token (`"hello"` → `0ello`, E085);
    - `round:false` ≡ `floor:false`;
    - unknown `signMode` values act as `"negative"`.
12. `shiftTo` arguments may be singular, in any case and order, or duplicated.
13. `equals` edge cases: `equals(null)` throws `TypeError`; locales are compared as strings (`en` ≠ `en-US`, E094); `{quarters:1}` ≠ `{months:3}`.
14. `reconfigure` on an invalid Duration returns a **valid** empty Duration (E097). `plus(Duration.invalid())` throws `TypeError` (E100).
15. docs/math.md shows `Duration.fromISO('PY23', …)`, which is unparsable (verified by grep and run).

### 2.3 Interval (area 3)
1. `toDuration(unit, opts)` options:
   - `opts` is spread after the **end** endpoint's locale and numbering system, so it accepts `conversionAccuracy`, `matrix`, `locale` and `numberingSystem` (E152);
   - an invalid interval loses its explanation (E146).
2. `toLocaleString(formatOpts, opts)`:
   - `opts` overrides the start's locale config;
   - both ends are rendered in the **start's zone** (E150);
   - ICU collapses equal ends into a single value (E149);
   - there is no dependency-free equivalent of `formatRange`.
3. `toISO`/`toISOTime` forward their options to each endpoint and format each endpoint in its own zone (E147). `toISODate()` forwards nothing (E148). `toFormat(fmt, null)` throws, and `separator:""` is allowed.
4. `count(unit, opts)` passes the whole `opts` to `startOf`. With `useLocaleWeeks`, the end is re-localized to the start's locale (E128).
5. **Non-terminating loops:** `splitBy` with a negative duration and `divideEqually(n<0)` never terminate. Verified: both builds abort with out-of-memory (exit 134) under `--max-old-space-size=120`.
6. Throwing behaviours:
   - `Interval.invalid()` with no reason throws;
   - `throwOnInvalid` applies;
   - `after`/`splitBy` with an ISO string throw (E135);
   - `Interval.after(dt, Duration.invalid())` throws;
   - conflicting object endpoints throw;
   - `count`/`hasSame` with an unknown unit throw;
   - `length(["days"])` throws `TypeError`.
7. Duck typing: `Interval.isInterval({isLuxonInterval:true})` → `true`.
8. Parameter leniency: `isAfter`/`isBefore`/`contains` accept anything with a numeric `valueOf`; `splitAt`/`after`/`before` accept a Date or an object (E132).
9. Order of the end parser (master only, see D5): abbreviated date → full YMD → week → ordinal → time-only.
   - A bare two-digit end is a **day**, not an hour (E117).
   - One digit is a weekday, and `0` is silently ignored (E118).
   - Four digits are a year.
10. If the start does not parse (a `<duration>/<end>` form), missing end units come from `Settings.now()` (E125).
11. Option routing in `Interval.fromISO`: `zone` and `setZone` are consumed by the Interval; the other options go to both DateTime parses; the full `opts` goes to `Duration.fromISO`.

### 2.4 Zones / Settings / Info (area 4)
1. Every member of the `Zone` base class throws `ZoneIsAbstractError("Zone is an abstract class")` (source). No error class is exported from `luxon.js` (verified `Object.keys`).
2. `InvalidZone` is produced only for non-string, non-number input that fails the duck-typing check (`true`, `{offset:1}`, `[]`, a Date). An unknown string gives an invalid **IANAZone** (E157).
3. `normalizeZone(number)` never yields an InvalidZone; `NaN`/`1.5` give FixedOffsetZones that are valid on the tag and invalid on master (E157, D19).
4. Fixed-offset specifier rules (E153–E155):
   - no range checks (`UTC+99`, `UTC+1:99`);
   - exactly 1–2 hour digits;
   - minutes take the sign of the hours, even for `-00`;
   - a string always yields a fresh FixedOffsetZone, never the singleton;
   - `"UTC-0"` stores `-0`.
5. `FixedOffsetZone`:
   - `formatOffset` ignores `ts`;
   - an unknown format throws `RangeError("Value long is out of range for property format")` (E159);
   - names print even for non-integer offsets (E160).
6. IANAZone details:
   - `ianaName` returns `name`;
   - falsy names are invalid;
   - `create` caches by the exact string (`create("utc") !== create("UTC")`);
   - `equals` compares strings (`Asia/Calcutta` ≠ `Asia/Kolkata`);
   - `offsetName` on an invalid zone throws `RangeError`, and with an undefined `format` it returns `null` (E165–E167);
   - `resetCache` clears both of its caches.
7. SystemZone:
   - `name` is re-read on every access (source);
   - `offset` uses `getTimezoneOffset`, so integer minutes (E163).
8. `Settings.defaultZone`:
   - the setter stores the raw value;
   - the getter normalizes on every call;
   - a bad zone makes `local()`/`now()` invalid (E172);
   - parsed fixed zones are rebuilt on every get, while IANA zones are cached (E173).
9. `Settings.resetCaches()` does not clear the `Intl.ListFormat` cache (`intlLFCache` in `impl/locale.js` is never reset, verified by grep) and does not reset Settings values.
10. `Settings.twoDigitCutoffYear` is a literal `% 100` (`-1`, `60.5`, `"70"`→70, `null`→0) (E174).
11. `Settings.defaultWeekSettings` validation messages:
    - bad values throw;
    - the set value is copied;
    - `minimalDays:7` and an empty weekend are allowed;
    - bad `weekSettings` in creation options **throw** rather than giving an invalid DateTime (E176–E179).
12. Assigning a non-function to `Settings.now` makes `now()` throw `TypeError` (E195).
13. `Info.hasDST`:
    - invalid zones return `true` (the luxon test "Europe/Andora" passes only because of this);
    - `null` throws;
    - the answer depends on the year of `Settings.now()` (E169–E171).
14. `Info.getStartOfWeek` and friends:
    - they honour `Settings.defaultLocale`/`defaultWeekSettings` and `-u-fw-`;
    - an invalid locale throws `RangeError` (E180, E181).
15. `Info.months`:
    - special case for `ja` (E182);
    - the default `outputCalendar:"gregory"` overrides `Settings.defaultOutputCalendar` (E186);
    - unknown lengths give `null` in English and throw on the Intl path;
    - English `weekdays("numeric")` works (E183, E184).
16. Locale parsing:
    - any `-u-` makes Intl supply both `numberingSystem` and `calendar` (so `en-US-u-ca-gregory` is not "English", E187, E188);
    - uppercase `-U-` is not parsed;
    - a `-u-` that fails falls back to the stripped locale string;
    - invalid locales without `-u-` fail only on first Intl use (E190, E191);
    - `clone({locale:undefined})` is not treated as an empty change.
17. The fallback for Intl week info fills all three fields when `minimalDays` is missing (source).

### 2.5 Formatting / parsing (area 5)
1. `TokenParser` full surface (source):
   - fields `locale`, `format`, `tokens`, `units`, `disqualifyingUnit`, `regex` (flag `i`), `handlers`;
   - method `explainFromTokens`;
   - the invalid reason `missing Intl.DateTimeFormat.formatToParts support`.
2. In `fromFormat` results, `quarter` stays alongside the derived `month` (E210).
3. Macro expansion details:
   - non-whitespace literal parts (`", "`, `" at "`) must match exactly (E220: `"8/6/2014,1:07 PM"` with `f` is unparsable);
   - hour token priority: `hour12`, then `hourCycle`, then the resolved locale;
   - `parseFormatForOpts` returns `null` for falsy input and prints unmapped parts as empty (E234);
   - `expandFormat` drops quotes;
   - `expandFormat`/`parseFormatForOpts` use the system locale, not en-US.
4. `toFormat(fmt, opts)` honours only locale config; a user-passed `allowZ` is ignored (E232). `Settings.defaultLocale` beats the en-US default (E235).
5. The `Z` shortcut requires a fixed-offset zone: an IANA zone at +00:00 prints `+00:00` in `toSQL` (E231).
6. ISO `-00` offset becomes the UTC zone, while `-00:30` keeps its sign (E198). Time-only ISO accepts an offset or `[zone]` (E201). Offsets are not range-checked (`+99:99` → `UTC+100:39`, E202).
7. `fromFormat(null, …)` throws `TypeError` (not InvalidArgumentError), while `fromISO(null)` is invalid with explanation `the input "null"…` (E223, E224). A format that matches only literals or non-field tokens is "unparsable" (E222).
8. The docs token tables differ from the code (parsing.md lists `GGGGG`, which is not parseable, E222).
9. `escapeToken` escapes regex-special literals (source).

### 2.6 Validity / math (area 6)
1. **Every distinct `invalidReason`:**
   - DateTime:
     - `unsupported zone`;
     - `unparsable` (format names `ISO 8601`, `RFC 2822`, `HTTP`, `SQL`, `format <fmt>`);
     - `invalid input` (explanation `undefined` from the constructor path, `null` via `DateTime.invalid`);
     - `Timestamp out of range`;
     - `unit out of range`;
     - `mismatched weekday`;
     - `missing Intl.DateTimeFormat.formatToParts support` (source);
     - `the 12-hour value "<h>" is not in the [1, 12] range` (master only);
     - any user string.
   - Duration: `unparsable`; `created by diffing an invalid DateTime`; the interval's reason, without explanation, from `toDuration`.
   - Interval: `missing or invalid start`, `missing or invalid end`, `end before start`, `unparsable`.
2. Error messages missing from inventory group 1.18:
   - `fromSeconds requires a numerical input`;
   - `fromFormat requires an input string and a format`;
   - `fromFormatParser requires an input string and a format parser`;
   - `min/max requires all arguments be DateTimes`;
   - the Duration and Interval "need to specify a reason" variants;
   - `RangeError`s from `roundTo` and `formatOffset`;
   - `Invalid unit undefined`.
3. `throwOnInvalid` applies only to invalids created through `DateTime.invalid()`. Constructor-made invalids are returned, not thrown (E257–E260).
4. If an intermediate local time is out of range, the result is invalid even when the final result would be in range (E253). `endOf` fails near the range limit while `startOf` works (E255).
5. Validity requires both `|ts| ≤ 8.64e15` **and** `|ts + offset| ≤ 8.64e15` (E042, E254).
6. `set` edge rules (E262, E263):
   - a fractional `month` without `day` → invalid;
   - `month:14` is clamped against the un-normalized month (Feb 28 of the next year);
   - non-numeric values throw.
7. `diff` across the whole range throws `Invalid unit value NaN` (E256). Duplicate units collapse.
8. Invalid DateTimes short-circuit before validating arguments (no throw) (E266).
9. `hasSame` is asymmetric with `useLocaleWeeks` (only the receiver's locale counts) and across zones (E265).
10. The `wasHole` flag comes from the calendar step of `plus`: `+{days:1, minutes:-30}` from 02:30 gives 03:00 with `wasHole` true (E038, master only).
11. `getPossibleOffsets` works for overlaps of 30 minutes or 2 hours and for the LMT→EST transition (E238, E242, E267).
12. `fromFormatParser` also passes `specificOffset`. With `z` and `Z` together, `Z` only disambiguates DST overlaps (E217, E218).

---

## 3. Corrections to the original report

All verified by running the code unless marked (source) or (unverified). "Both" = holds on master and on the tag.

| # | report location | report says | correct statement | evidence |
|---|---|---|---|---|
| C0 | §0 header, §4 throughout | "Luxon **3.7.2** … `master`" | The source read was **unreleased master f427515**. Algorithm text in §4.4–4.10, D1/D2/D5/D15–D19 behaviour, and all values that differ in section 1 apply to master only | Section 1 |
| C1 | §0, §0.2 `ts` | ts is an "f64 holding an integer" | ts can be fractional (both) | E011–E013 |
| C2 | §0.2 `_zone`; §7.1 #24 | invalid DTs keep the zone passed | DTs made invalid by validation (`fromObject`, `local`, parsers) carry the **default** zone; only constructor-invalid DTs (NaN ts) keep the zone. `invalidExplanation` is `undefined` (constructor path) or `null` (`DateTime.invalid` path) | E044 |
| C3 | L114; §7.1 #24 | invalid getters return NaN/null/false | `daysInMonth` returns `undefined` | E045 |
| C4 | §3.1 "no observable difference" | correct ordinal inverse is unobservable | `set({ordinal:0})` and `set({weekNumber:-60})` give invalid "invalid input" in Luxon (both) | E009 |
| C5 | §3.1 objToLocalTS; §3.12 hour 24; §7.1 #8 | Date.UTC-like normalization; hour 24 → next day | For years 0–99, time-field carries are lost (`utc(50,5,25).set({hour:25})` → same day 01:00; `fromObject({year:50,hour:24})` → Jan 1 00:00) (both) | E001–E008 |
| C6 | §3.12 last line; §7.1 #13 | NY at 8.64e15 shown as "just outside, valid"; ±8.64e15 values without a zone | Validity also requires `|ts+offset| ≤ 8.64e15`: `fromMillis(-8.64e15)` in NY is invalid; `fromMillis(8.64e15, Asia/Tokyo)` is invalid. The §7.1 #13 strings are the UTC results | E042, E254 |
| C7 | §3.13 min/max | "unspecified" with an invalid member | Deterministic: whenever either side is NaN, the later argument replaces the current best | E017 |
| C8 | §3.11 | `round = opts.round ?? true` | `isUndefined` checks: `round:null` keeps 2 decimals (`in 5.5 hours`); `rounding:null` throws `RangeError` | E035, E036 |
| C9 | §5.12; L142 | precision accepts any unit name; format basic/extended | Only year…millisecond are meaningful; other accepted names produce malformed output; any `format` other than `"extended"` is basic | E025 |
| C10 | §5.13; §6.1 | `Etc/GMT∓H` "for whole-hour offsets" | Only for non-zero whole-hour offsets with a valid `Etc/GMT` id (−12…+14); UTC±13/15 use the substitute path (`UTC+15`) | E031, E192 |
| C11 | §9 quirk 25; §3.11 | `isEnglish` "lowercases only the first two checks" | `locale === "en"` (case-sensitive) or lower-cased `"en-us"`; the third clause is dead (Intl returns `en-US`). `EN` → false, `EN-US` → true. The English relative path ignores `numberingSystem` | E188, E032 |
| C12 | §2.5 step 4 | explicit args win over `-u-` | True for the stored fields, false for Intl output: the first `-nu-`/`-ca-` in the string wins | E189 |
| C13 | L281 | custom duck-typed zones accepted anywhere | Accepted by `normalizeZone`, but a DateTime is invalid "unsupported zone" unless `zone.isValid` is truthy | E046, E047 |
| C14 | §3.3; quirk 5 | offsets can be fractional (LMT) | Only for IANAZone; SystemZone gives integer minutes (`-296`), so the same NY instant differs by 2 s between `"system"` and `"America/New_York"` before 1883 | E163 |
| C15 | §6.1 `"UTC+0"` row | → UTC | A new FixedOffsetZone (equal to, but not identical with, `utcInstance`); `"UTC-0"` stores `-0` | E153 |
| C16 | §2.4 `resetCaches` | clears Locale caches | Does not clear the `Intl.ListFormat` cache (source, verified by grep) | — |
| C17 | L312; §6.2 | weekdays lengths narrow/short/long | English mode also accepts `numeric`; Intl mode throws for it | E183, E184 |
| C18 | §4.2 table; §4.3 | longterm year = 31556952000 ms; 4.348125 | The matrix entries are f64 products (`toMillis` of 1 longterm year = `31556951999.999996`, months→weeks `4.3481250000000005`); the port must use the same expression order. `as()` snaps on master only (D11) | E050–E052 |
| C19 | §4.10 | quarters folded as `quarters*3` | Folded as `quarters * matrix.quarters.months` (custom matrix → 8 months for 2 quarters); master only; the tag throws (D14) | E103, E087, E088 |
| C20 | §4.6 | operations on invalid Durations return the invalid Duration | `reconfigure` has no guard: `Duration.invalid(…).reconfigure({locale:"fr"})` is a valid empty Duration (both) | E097 |
| C21 | §2.2; L186; L182 | anything else throws InvalidUnitError; `fromDurationLike` else throws | `normalizeUnit(5)` throws `TypeError`; `fromDurationLike(null)` gives the `fromObject` "got null" message | E099, E016 |
| C22 | §5.10 negation rules | rules stated separately | They combine into mixed signs: `-PT-1.5S` → `{seconds:1, milliseconds:-500}` | E068, E069 |
| C23 | §4.7 `num(v)` | exponent form expanded | Master's strip regex also eats exponent zeros: `{years:1e30}` → `P1e+3Y` (value 1000); `1e-21` → `P0Y`. The tag prints raw `String(v)` (D12) | E077 |
| C24 | §4.2 reconfigure quirk | only casual→longterm described | The reverse is also broken (`longterm…reconfigure({conversionAccuracy:"casual"}).as("days")` = 365.2425); `reconfigure({matrix})` does switch the matrix (both) | E048, E049 |
| C25 | §4B divideEqually | "the plus of fractional ms truncates" | Fractional ms are kept in ts (`[0, 3.3333333333333335)…`); `divideEqually(0)` throws `Invalid unit value Infinity`; negative n or a negative `splitBy` duration never terminates | E136, E137, OOM test |
| C26 | §4B invalid-interval bullet | set/intersection/union return this | Only for an invalid **receiver**: `union`/`intersection` with an invalid argument throw; `invalid.difference(x)` throws `TypeError`; `merge` keeps invalid members | E143–E145 |
| C27 | §4B friendlyDateTime | objects with numeric `valueOf` → `fromJSDate` | Only real Dates are valid; `fromDateTimes(5,10)` is invalid "missing or invalid start"; `fromDateTimes(0,1)` throws (0 is falsy) | E109, E110 |
| C28 | §4B splitAt | — | A split point equal to the start produces an empty leading piece; duplicate points produce empty middle pieces; an empty interval returns `[]` | E131 |
| C29 | §5.11; quirk 11 | "splits on the first /" | `split("/",2)` keeps two segments and **silently drops** the rest (`a/b/c` is valid a–b) | E121 |
| C30 | §5.11 | end filled from the start | Only when the start parsed; for `<duration>/<end>` the end is filled from `Settings.now()` | E125 |
| C31 | §4B count | empty interval → 0 | Only at a unit boundary; an empty interval at 05:00 counts 1 day | E127 |
| C32 | L418; §7.1 #21 | throwOnInvalid converts invalid creation into exceptions | Only invalids built through `DateTime.invalid()` throw; constructor-made invalids (overflowing `plus`, `utc(275760,9,14)`, `fromMillis(0,{zone:"bogus"})`) are returned | E257–E260 |
| C33 | §3.8 `highWater != cursor` gloss | "if a high unit was processed" | It is reference identity, false exactly when the last high-order step landed exactly on `later` (remaining = 0). A port should skip the fraction when the remainder is 0, otherwise it divides 0/0 → NaN → throw | E249 (source `impl/diff.js`) |
| C34 | §3.5; quirk 1 | set never validates; rolls over | Mostly true, but non-numeric values throw; a fractional month without a day → invalid; out-of-range results → invalid; `month:14` clamps against Feb (→ Feb 28 next year) | E262, E263 |
| C35 | L043 | fromFormat/fromSQL default to en-US | Only the **parser** locale of `fromFormat`/`fromFormatExplain`/`buildFormatParser` defaults to en-US; the resulting DateTime (and `fromSQL`) carries the system locale (`fr-FR` under `LC_ALL=fr_FR.UTF-8`, verified on both builds) | `scratchpad/merge/extra.mjs` |
| C36 | quirk 16 | macro tokens in toFormat use the system locale | They use the DateTime's explicit locale if one was set (`setLocale("fr").toFormat("D DD t")` → `06/08/2014 6 août 2014 13:07`); the system locale only when none was specified | E233 |
| C37 | §5.2 row `Z`; §5.9 | `Z` only if `allowZ` | Requires `isOffsetFixed && offset === 0 && allowZ`: Europe/London and Etc/UTC print `+00:00` in `toSQL` | E231 |
| C38 | §5.3 row `z` | `[a-z_+-/]` "no digits" | Correct regex, but `+-/` is a range U+002B–U+002F, so `,` `-` `.` also match (`Foo.Bar` → "unsupported zone" vs `Foo5` → "unparsable") | E216 |
| C39 | §5.3 digit table; L384 | fullwide U+FF10–FF19 etc. | `parseDigits` uses U+FF10–FF17 (8 and 9 dropped: `１９８２` → year 12); hanidec accepts a literal `\|` as −1; offsets and `u`/`uu` fractions bypass `parseDigits` (arab offset → 0, fraction → 0) | E213–E215 |
| C40 | L382 | offset-name macros unsupported in parsing | `ttt`/`TTT`/`fff`/`FFF` expand to `ZZZ` and parse numeric offsets (`fff` with `+0000` parses); only the `…tttt/ffff` (long-name) forms can never match | E220 |
| C41 | quirk 17 | formatting docs show `Fri, 14 Oct 1983, 9:30 AM` | That string is in the JSDoc of `DateTime.DATETIME_MED_WITH_WEEKDAY` (`src/datetime.js` line 2548 tag / 2587 master); `docs/formatting.md` already shows `Fri, Oct 14, 1983, 1:30 PM` | grep |
| C42 | §5.13 | "Older ICU versions put U+202F … use `, ` instead of ` at `" | (unverified) The direction is likely reversed (U+202F before AM/PM came with newer CLDR 42 / ICU 72). It could not be tested with an older ICU here; ICU 78.3 prints U+0020 in `toFormat("t")` and in DATETIME presets, but U+202F/U+2009 in `formatRange` | E149 |
| C43 | §4B hasSame | `e.minus(1).hasSame(s, unit)` | Correct, but zone semantics matter: it re-anchors e−1 in **s's zone keeping wall time**, so `[NY 2020-01-01 00:00, UTC 2020-01-02T03:00)` → `false` | E129 |
| C44 | §6.2 `Info.hasDST` | NY true / Tokyo false / UTC false | Also: invalid zones → `true`; `null` throws; the answer depends on the current year (Sao Paulo true when now = 2010) | E169–E171 |
| C45 | L376, L377 | `yy`, `kk` "untruncated" | The wording is inverted: `untruncateYear` **is** applied (`"82"` → 1982, `"1960"` → 1960) | E175 |
| C46 | §5.13 / §1.7 L139 | toLocaleString accepts Intl options | `locale`, `numberingSystem`, `outputCalendar` in the first argument are ignored; only the second argument changes the locale | §2.1 item 9 |
| C47 | §5.11 example list | `2007-12-14T13:30/15:30`, `2008-02-15/03-14`, `2009-W01-1/7`, `2009-001/100` all valid | Master only; on the published tag these are invalid or mis-dated (D5) | Section 1 D5 |
| C48 | L081/L410, L121, L142, L222, L223, L282, L285, L291, L372, L402 | features stated without a version caveat | These items are master-only or behave differently on the tag (D1–D19) | Section 1 |

Helper claims I **dropped** after checking:
- area-1 Correction 12 was folded into C11 (it is not a separate error).
- area-6 C8 (`fromFormatParser` also passes `specificOffset`) is a wording addition only, kept as §2.6 item 12.
- area-5 C8's ICU-direction claim is marked unverified (C42).

No helper numerical claim failed to reproduce on master. All rows they marked as "expected" matched my re-run on master. 46 rows differ on the tag; they are marked as such in section 4.

---

## 4. Extra edge cases (verified on both builds)

There are 271 rows, de-duplicated across the six helper reports and re-executed by me with the harness against both builds:
- **build** = `both` means the two builds agree. `differ` means the expected value is given per build: master f427515 and published 3.7.2 tag.
- **deps** marks rows whose output depends on ICU 78.3 / tzdata 2026e (`ICU/tzdata`) or on a pinned January "now" (`now=Jan`). All other rows use now = 2020-07-15T12:34:56.789Z.
- Rows mutate `Settings` only inside the expression; the harness resets all Settings before each row.
- Special characters in output are shown escaped: ` `/` ` as `<U+202F>`/`<U+2009>`, `|` as `\|`.

| # | area | expression | expected | build | deps |
|---|---|---|---|---|---|
| E001 | DateTime | `D.fromObject({year:50,hour:24},Uo)` | `0050-01-01T00:00:00.000Z` | both | - |
| E002 | DateTime | `D.fromObject({year:2050,hour:24},Uo)` | `2050-01-02T00:00:00.000Z` | both | - |
| E003 | DateTime | `D.fromISO("0050-01-01T24:00",Uo)` | `0050-01-01T00:00:00.000Z` | both | - |
| E004 | DateTime | `D.utc(50,5,25).set({hour:25})` | `0050-05-25T01:00:00.000Z` | both | - |
| E005 | DateTime | `D.utc(2050,5,25).set({hour:25})` | `2050-05-26T01:00:00.000Z` | both | - |
| E006 | DateTime | `D.utc(99,12,31,23).set({minute:75})` | `0099-12-31T00:15:00.000Z` | both | - |
| E007 | DateTime | `D.utc(50,5,25).set({day:0})` | `0050-04-30T00:00:00.000Z` | both | - |
| E008 | DateTime | `D.utc(99,12,1).set({day:32})` | `0100-01-01T00:00:00.000Z` | both | - |
| E009 | DateTime | `[D.utc(2020,7,15).set({ordinal:0}), D.utc(2020,7,15).set({weekNumber:-60}), D.utc(2020,7,15).set({weekNumber:0})]` | `[INVALID(invalid input / undefined), INVALID(invalid input / undefined), 2019-12-25T00:00:00.000Z]` | both | - |
| E010 | DateTime | `[D.utc(2021,7,15).set({ordinal:366}), D.utc(2021,7,15).set({ordinal:1000})]` | `[2022-01-01T00:00:00.000Z, 2023-09-27T00:00:00.000Z]` | both | - |
| E011 | DateTime | `[D.fromMillis(-1.5,Uo).toISO(), D.fromMillis(-1.5,Uo).toMillis(), D.fromMillis(-1.5,Uo).millisecond]` | `["1969-12-31T23:59:59.999Z", -1.5, 999]` | both | - |
| E012 | DateTime | `[D.fromMillis(1.5,Uo).toMillis(), D.fromSeconds(1.0005,Uo).toMillis(), D.fromSeconds(-1.9999,Uo).toISO()]` | `[1.5, 1000.5, "1969-12-31T23:59:58.001Z"]` | both | - |
| E013 | DateTime | `[D.utc(2020,1,1).plus(0.5).toMillis(), D.fromMillis(1.5,Uo).plus(1).toMillis(), D.fromMillis(2.7,Uo).toJSDate().getTime(), D.fromMillis(1.5,Uo).equals(D.fromMillis(1,Uo))]` | `[1577836800000.5, 2, 2, false]` | both | - |
| E014 | DateTime | `D.utc(2020,1,1).plus({day:1, days:2}).toISODate()` | `"2020-01-03"` | both | - |
| E015 | DateTime | `D.utc(2020,1,1).plus(Du.invalid("x"))` | `THROWS InvalidArgumentError: Invalid unit value NaN` | both | - |
| E016 | DateTime | `D.utc(2020,1,1).plus(null)` | `THROWS InvalidArgumentError: Duration.fromObject: argument expected to be an object, got null` | both | - |
| E017 | DateTime | `[D.min(D.utc(2020), D.invalid("x")).isValid, D.min(D.invalid("x"), D.utc(2020)).isValid, D.max(D.utc(2020), D.invalid("x")).isValid, D.min(D.invalid("x"), D.utc(2020), D.utc(2019)).toISO()]` | `[false, true, false, "2019-01-01T00:00:00.000Z"]` | both | - |
| E018 | DateTime | `D.fromObject({weekday:0},Uo)` | `2020-07-15T12:34:56.789Z` | both | - |
| E019 | DateTime | `[D.fromObject({weekYear:0},Uo), D.fromObject({weekYear:0, weekday:1},Uo), D.fromObject({weekNumber:0},Uo)]` | `[2020-07-15T12:34:56.789Z, 0000-01-03T00:00:00.000Z, 2020-07-15T12:34:56.789Z]` | both | - |
| E020 | DateTime | `D.utc(2020,7,15).set({year:2000, weekday:1})` | `2020-07-13T00:00:00.000Z` | both | - |
| E021 | DateTime | `D.utc(2017,5,25).set({weekNumber:0,year:2018})` | `2016-12-29T00:00:00.000Z` | both | - |
| E022 | DateTime | `[D.local("2017").invalidExplanation, D.utc(2017,"5").invalidReason]` | `["you specified 2017 (of type string) as a year, which is invalid", "unit out of range"]` | both | - |
| E023 | DateTime | `D.utc(2017,5,25,{zone:"Asia/Tokyo"}).zoneName` | `"UTC"` | both | - |
| E024 | DateTime | `D.fromISO("2017-03-12T12:00",NYo).toRelative({base:D.fromISO("2017-03-11T12:00",NYo)})` | `"in 1 day"` | both | - |
| E025 | DateTime | `[D.utc(2016,5,25,9,8,7,6).toISO({precision:"weekday"}), D.utc(2016,5,25,9,8,7,6).toISO({format:"bogus"}), D.utc(2016,5,25,9,8,7,6).toISODate({precision:"hour"})]` | `["2016-05-2509:08:07.006Z", "20160525T090807.006Z", "2016-05-25"]` | both | - |
| E026 | DateTime | `D.utc(2016,5,25,9,8,7,6).toISO({precision:"bogus"})` | `THROWS InvalidUnitError: Invalid unit bogus` | both | - |
| E027 | DateTime | `D.utc(2016,5,25,9,8,0).toISO({precision:"second", suppressSeconds:true})` | `"2016-05-25T09:08Z"` | both | - |
| E028 | DateTime | `D.utc(2016,5,25,9,8,7).toISOTime({precision:"day", includePrefix:true})` | `"Z"` | both | - |
| E029 | DateTime | `[D.utc(-5,1,1).toISOWeekDate(), D.utc(12345,1,1).toISOWeekDate(), D.utc(-10,7,13).toRFC2822()]` | `["-0006-W52-7", "12345-W01-1", "Fri, 13 Jul -0010 00:00:00 +0000"]` | both | - |
| E030 | DateTime | `[D.utc(2020,1,1,12).toUTC(0.5).invalidReason, D.utc(2020,1,1,12).toUTC(0.5).invalidExplanation, D.utc(2020,1,1,12).toUTC(5).zoneName]` | master: `["unsupported zone", "the zone \"UTC+0\" is not supported", "UTC+0:5"]`<br>tag: `[null, null, "UTC+0:5"]` | differ | - |
| E031 | DateTime | `[D.utc(2014,8,6,13,7).toUTC(60).toLocaleString(D.TIME_WITH_SHORT_OFFSET), D.utc(2014,8,6,13,7).toUTC(15*60).toLocaleString(D.TIME_WITH_SHORT_OFFSET), D.utc(2014,8,6,13,7).toUTC(-13*60).toLocaleString(D.TIME_WITH_SHORT_OFFSET), D.utc(2014,8,6,13,7).toUTC(330).toLocaleString(D.TIME_WITH_SHORT_OFFSET)]` | `["2:07:00 PM GMT+1", "4:07:00<U+202F>AM UTC+15", "12:07:00<U+202F>AM UTC-13", "6:37:00<U+202F>PM UTC+5:30"]` | both | ICU/tzdata |
| E032 | DateTime | `[D.utc(2020,1,4).toRelative({base:D.utc(2020,1,1), numberingSystem:"arab"}), D.utc(2020,1,4).toRelative({base:D.utc(2020,1,1), locale:"en-US-u-nu-arab"})]` | `["in 3 days", "in ٣ days"]` | both | ICU/tzdata |
| E033 | DateTime | `D.utc(2020,1,2).toRelative({base:D.utc(2020,1,1), unit:"day"})` | `THROWS TypeError: Cannot read properties of undefined (reading '0')` | both | - |
| E034 | DateTime | `D.utc(2020,1,1).toRelative({base:D.utc(2020,1,1), padding:3600000})` | `"in 1 hour"` | both | - |
| E035 | DateTime | `[D.utc(2020,7,15,5,30).toRelative({round:null, base:D.utc(2020,7,15)}), D.utc(2020,7,15,5,30).toRelative({round:undefined, base:D.utc(2020,7,15)})]` | `["in 5.5 hours", "in 5 hours"]` | both | - |
| E036 | DateTime | `D.utc(2020,7,15,5,30).toRelative({rounding:null, base:D.utc(2020,7,15)})` | `THROWS RangeError: Value rounding null is out of range` | both | - |
| E037 | DateTime | `(d=>[d.toISO(), d.wasHole])(D.fromISO("2017-03-11T02:30",NYo).plus({days:1, hours:-1}))` | master: `["2017-03-12T01:30:00.000-05:00", true]`<br>tag: `["2017-03-12T01:30:00.000-05:00", undefined]` | differ | - |
| E038 | DateTime | `(d=>[d.toISO(), d.wasHole])(D.fromISO("2017-03-11T02:30",NYo).plus({days:1, minutes:-30}))` | master: `["2017-03-12T03:00:00.000-04:00", true]`<br>tag: `["2017-03-12T03:00:00.000-04:00", undefined]` | differ | - |
| E039 | DateTime | `[D.local(2020,1,15,{zone:"Africa/Casablanca"}).isInDST, D.local(2020,4,25,{zone:"Africa/Casablanca"}).isInDST]` | `[true, false]` | both | ICU/tzdata |
| E040 | DateTime | `[D.fromISO("2017-11-05T01:30",{zone:"Pacific/Honolulu"}).setZone("America/New_York",{keepLocalTime:true}).toISO(), D.fromISO("2017-11-05T01:30",To).setZone("America/New_York",{keepLocalTime:true}).toISO()]` | `["2017-11-05T01:30:00.000-05:00", "2017-11-05T01:30:00.000-04:00"]` | both | - |
| E041 | DateTime | `D.fromISO("2021-01-04",{zone:"utc",locale:"en-US"}).startOf("week",{useLocaleWeeks:true})` | `2021-01-03T00:00:00.000Z` | both | - |
| E042 | DateTime | `[D.fromMillis(-8.64e15), D.fromMillis(-8.64e15,Uo), D.fromMillis(8.64e15)]` | `[INVALID(invalid input / undefined), -271821-04-20T00:00:00.000Z, +275760-09-12T20:00:00.000-04:00]` | both | - |
| E043 | DateTime | `(Settings.now = () => Date.UTC(2020,1,10,12), D.fromObject({day:31},Uo))` | `INVALID(unit out of range / you specified 31 (of type number) as a day, which is invalid)` | both | - |
| E044 | DateTime | `[D.fromObject({month:13},To).zone.name, D.fromMillis(NaN,To).zone.name, D.fromMillis(NaN).invalidExplanation, D.fromJSDate(new Date(NaN)).invalidExplanation]` | `["America/New_York", "Asia/Tokyo", undefined, null]` | both | - |
| E045 | DateTime | `[D.invalid("x").daysInMonth, D.invalid("x").daysInYear, D.invalid("x").isInLeapYear]` | `[undefined, NaN, false]` | both | - |
| E046 | DateTime | `D.fromMillis(0,{zone:{offset:()=>60}}).invalidReason` | `"unsupported zone"` | both | - |
| E047 | DateTime | `D.fromMillis(0,{zone:{offset:()=>60, isValid:true}}).toISO()` | `"1970-01-01T01:00:00.000+01:00"` | both | - |
| E048 | Duration | `Du.fromObject({years:1}).reconfigure({conversionAccuracy:"longterm"}).as("days")` | `365` | both | - |
| E049 | Duration | `Du.fromObject({years:1},{conversionAccuracy:"longterm"}).reconfigure({conversionAccuracy:"casual"}).as("days")` | `365.2425` | both | - |
| E050 | Duration | `Du.fromObject({years:1},{conversionAccuracy:"longterm"}).toMillis()` | `31556951999.999996` | both | - |
| E051 | Duration | `Du.fromObject({years:1},{conversionAccuracy:"longterm"}).as("milliseconds")` | master: `31556952000`<br>tag: `31556951999.999996` | differ | - |
| E052 | Duration | `Du.fromObject({months:1},{conversionAccuracy:"longterm"}).as("weeks")` | master: `4.3481250000000005`<br>tag: `4.348125000000001` | differ | - |
| E053 | Duration | `Du.fromObject({minutes:1,seconds:-0.5}).normalize()` | master: `{"minutes":1,"seconds":-0.5}`<br>tag: `{"minutes":0,"seconds":59.5}` | differ | - |
| E054 | Duration | `Du.fromObject({hours:1,seconds:-1}).shiftTo("hours","minutes")` | master: `{"hours":1,"minutes":-0.016666666666666666}`<br>tag: `{"hours":0,"minutes":59.983333333333334}` | differ | - |
| E055 | Duration | `Du.fromObject({hours:-1,minutes:30}).normalize()` | `{"hours":0,"minutes":-30}` | both | - |
| E056 | Duration | `Du.fromObject({months:1,days:-32}).normalize()` | `{"months":0,"days":-2}` | both | - |
| E057 | Duration | `Du.fromObject({weeks:5}).shiftTo("months","days")` | master: `{"months":1,"days":7}`<br>tag: `{"months":1,"days":5}` | differ | - |
| E058 | Duration | `Du.fromObject({hours:1.17}).toFormat("h:mm:ss")` | master: `"1:10:11"`<br>tag: `"1:10:12"` | differ | - |
| E059 | Duration | `Du.fromObject({days:400}).toFormat("y M d")` | master: `"1 1 5"`<br>tag: `"1 1 10"` | differ | - |
| E060 | Duration | `Du.fromMillis(365*86400000).shiftTo("years","months","days")` | master: `{"years":1,"months":0,"days":0}`<br>tag: `{"years":1,"months":0,"days":5}` | differ | - |
| E061 | Duration | `Du.fromObject({months:12,days:730}).shiftTo("years","months","days")` | master: `{"years":3,"months":0,"days":0}`<br>tag: `{"years":3,"months":0,"days":10}` | differ | - |
| E062 | Duration | `Du.fromObject({days:396}).shiftTo("years","months","hours")` | master: `{"years":1,"months":1,"hours":24}`<br>tag: `{"years":1,"months":1,"hours":144}` | differ | - |
| E063 | Duration | `Du.fromObject({days:1.1}).shiftTo("days","hours")` | master: `{"days":1,"hours":2.400000000000002}`<br>tag: `{"days":1,"hours":2.4000000000000004}` | differ | - |
| E064 | Duration | `Du.fromObject({days:400}).rescale()` | master: `{"years":1,"months":1,"days":5}`<br>tag: `{"years":1,"months":2,"weeks":1,"days":1}` | differ | - |
| E065 | Duration | `Du.fromObject({years:0,days:367}).shiftTo()` | master: `{"years":1,"days":2}`<br>tag: `{"years":0,"days":367}` | differ | - |
| E066 | Duration | `Du.fromObject({minutes:61,hours:0}).normalize().toObject()` | master: `{"hours":1,"minutes":1}`<br>tag: `{"minutes":1,"hours":1}` | differ | - |
| E067 | Duration | `Du.fromObject({months:14}).shiftTo("years","quarters","months")` | `{"years":1,"quarters":0,"months":2}` | both | - |
| E068 | Duration | `Du.fromISO("-PT-1.5S")` | `{"seconds":1,"milliseconds":-500}` | both | - |
| E069 | Duration | `Du.fromISO("-P-1W1DT13H-23M34S")` | `{"weeks":1,"days":-1,"hours":-13,"minutes":23,"seconds":-34}` | both | - |
| E070 | Duration | `Du.fromISO("PT1.-5S")` | `{"seconds":1,"milliseconds":0}` | both | - |
| E071 | Duration | `[Du.fromISO("PT1,5H").isValid, Du.fromISO("PT1,5S").toObject()]` | `[false, {"seconds":1,"milliseconds":500}]` | both | - |
| E072 | Duration | `[Du.fromISO("P1WT").toObject(), Du.fromISO("P").toObject(), Du.fromISO("PT").toObject()]` | `[{"weeks":1}, {}, {}]` | both | - |
| E073 | Duration | `[Du.fromISO("PT100000000000000000000S").isValid, Du.fromISO("P1M1Y").isValid, Du.fromISO("P+1Y").isValid, Du.fromISO(" P1Y").isValid]` | `[false, false, false, false]` | both | - |
| E074 | Duration | `Du.fromISO(Du.fromObject({seconds:1,milliseconds:-500}).toISO())` | `{"seconds":0,"milliseconds":500}` | both | - |
| E075 | Duration | `[Du.fromObject({milliseconds:2.5}).toISO(), Du.fromObject({milliseconds:-2.5}).toISO(), Du.fromObject({seconds:-0.0005}).toISO(), Du.fromObject({seconds:59.9996}).toISO()]` | `["PT0.003S", "PT-0.002S", "PT0S", "PT60S"]` | both | - |
| E076 | Duration | `[Du.fromObject({hours:1,milliseconds:-1000}).toISO(), Du.fromObject({months:3,quarters:-1}).toISO(), Du.fromObject({quarters:1.5}).toISO()]` | `["PT1H-1S", "P0M", "P4.5M"]` | both | - |
| E077 | Duration | `[Du.fromObject({years:1e-7}).toISO(), Du.fromObject({years:1e30}).toISO(), Du.fromObject({years:1e-21}).toISO()]` | master: `["P0.0000001Y", "P1e+3Y", "P0Y"]`<br>tag: `["P1e-7Y", "P1e+30Y", "P1e-21Y"]` | differ | - |
| E078 | Duration | `Du.fromObject({milliseconds:1}).shiftTo("hours").toISO()` | master: `"PT0.00000027777777777778H"`<br>tag: `"PT2.7777777777777776e-7H"` | differ | - |
| E079 | Duration | `[Du.fromObject({milliseconds:-1500}).toFormat("s.SSS"), Du.fromObject({milliseconds:-1500}).toFormat("s.SSS",{signMode:"negativeLargestOnly"})]` | `["-1.-500", "-1.500"]` | both | - |
| E080 | Duration | `[Du.fromObject({minutes:-90}).toFormat("hh:mm"), Du.fromObject({minutes:-90}).toFormat("hh:mm",{signMode:"negativeLargestOnly"})]` | `["-01:-30", "-01:30"]` | both | - |
| E081 | Duration | `[Du.fromObject({seconds:-0.5}).toFormat("s"), Du.fromObject({seconds:-0.5}).toFormat("s",{floor:false})]` | `["-1", "-0.5"]` | both | - |
| E082 | Duration | `[Du.fromObject({seconds:-30}).toFormat("m:ss",{signMode:"negativeLargestOnly"}), Du.fromObject({seconds:-30}).toFormat("m:ss")]` | master: `["-0:30", "0:-30"]`<br>tag: `["0:30", "0:-30"]` | differ | - |
| E083 | Duration | `Du.fromObject({milliseconds:1.2345}).toFormat("S",{floor:false})` | `"1.235"` | both | ICU/tzdata |
| E084 | Duration | `[Du.fromObject({hours:1.5}).toFormat("hh",{floor:false}), Du.fromObject({hours:1.5}).toFormat("hh",{round:false})]` | `["01.5", "01.5"]` | both | - |
| E085 | Duration | `Du.fromObject({seconds:5}).toFormat("hello")` | `"0ello"` | both | - |
| E086 | Duration | `[Du.fromObject({hours:-0}).toHuman(), Du.fromObject({hours:-0}).toISO()]` | `["-0 hours", "PT0S"]` | both | - |
| E087 | Duration | `Du.fromObject({quarters:1,months:-3},{locale:"en-US"}).toHuman()` | master: `"0 months"`<br>tag: `THROWS RangeError: Invalid unit argument for Intl.NumberFormat() 'quarter'` | differ | - |
| E088 | Duration | `Du.fromObject({quarters:1},{locale:"en-US"}).toHuman()` | master: `"3 months"`<br>tag: `THROWS RangeError: Invalid unit argument for Intl.NumberFormat() 'quarter'` | differ | - |
| E089 | Duration | `[Du.fromObject({hours:1,minutes:2,seconds:3},{locale:"en-US"}).toHuman({listStyle:"long"}), Du.fromObject({hours:1,minutes:2},{locale:"en-US"}).toHuman({listStyle:"long"}), Du.fromObject({hours:1,minutes:2,seconds:3},{locale:"en-US"}).toHuman({listStyle:"short"})]` | `["1 hour, 2 minutes, and 3 seconds", "1 hour and 2 minutes", "1 hour, 2 minutes, & 3 seconds"]` | both | ICU/tzdata |
| E090 | Duration | `[Du.fromObject({hours:1234567},{locale:"en-US"}).toHuman(), Du.fromObject({seconds:1234.5678},{locale:"en-US"}).toHuman(), Du.fromObject({hours:1,minutes:2,seconds:3},{locale:"en-US"}).toHuman({unitDisplay:"narrow"})]` | `["1234567 hours", "1234.568 seconds", "1h, 2m, 3s"]` | both | ICU/tzdata |
| E091 | Duration | `Du.fromObject({hours:5,minutes:6,seconds:7},{locale:"en-US"}).toHuman({type:"disjunction"})` | `"5 hours, 6 minutes, or 7 seconds"` | both | ICU/tzdata |
| E092 | Duration | `Du.fromObject({weeks:1.5},{matrix:{...casualMatrix, months:{weeks:4,days:22,hours:154,minutes:9240,seconds:554400,milliseconds:554400000}, weeks:{days:5,hours:35,minutes:2100,seconds:126000,milliseconds:126000000}, days:{hours:7,minutes:420,seconds:25200,milliseconds:25200000}}}).shiftTo("days","hours","minutes")` | `{"days":7,"hours":3,"minutes":30}` | both | - |
| E093 | Duration | `Du.fromObject({days:1},{matrix:{days:{hours:10,minutes:600,seconds:36000,milliseconds:36000000},hours:{minutes:60,seconds:3600,milliseconds:3600000},minutes:{seconds:60,milliseconds:60000},seconds:{milliseconds:1000}}}).as("hours")` | `10` | both | - |
| E094 | Duration | `Du.fromObject({hours:1},{locale:"en"}).equals(Du.fromObject({hours:1},{locale:"en-US"}))` | `false` | both | - |
| E095 | Duration | `Du.fromObject({hours:"0x10",minutes:"  ",seconds:[5]})` | `{"hours":16,"minutes":0,"seconds":5}` | both | - |
| E096 | Duration | `Du.fromObject({days:1},{conversionAccuracy:"Longterm"}).conversionAccuracy` | `"casual"` | both | - |
| E097 | Duration | `(d=>[d.isValid, d.toISO(), d.locale])(Du.invalid("x","why").reconfigure({locale:"fr"}))` | `[true, "PT0S", "fr"]` | both | - |
| E098 | Duration | `Du.fromObject({hours:1}).mapUnits(()=>null)` | `{"hours":0}` | both | - |
| E099 | Duration | `Du.normalizeUnit(5)` | `THROWS TypeError: unit.toLowerCase is not a function` | both | - |
| E100 | Duration | `Du.fromObject({hours:1}).plus(Du.invalid("x"))` | `THROWS TypeError: Cannot convert undefined or null to object` | both | - |
| E101 | Duration | `[Du.fromISOTime("24:00:00").toObject(), Du.fromISOTime("11:22:33.05").toObject(), Du.fromISOTime("25:00").toObject()]` | `[{"hours":24,"minutes":0,"seconds":0}, {"hours":11,"minutes":22,"seconds":33,"milliseconds":50}, {"hours":25,"minutes":0,"seconds":0}]` | both | - |
| E102 | Duration | `[Du.fromObject({seconds:1}).plus({hours:1}).toObject(), Du.fromObject({minutes:1}).set({hours:2}).toObject()]` | `[{"hours":1,"seconds":1}, {"minutes":1,"hours":2}]` | both | - |
| E103 | Duration | `Du.fromObject({quarters:2},{matrix:{...casualMatrix, quarters:{...casualMatrix.quarters, months:4}}, locale:"en-US"}).toHuman()` | master: `"8 months"`<br>tag: `THROWS RangeError: Invalid unit argument for Intl.NumberFormat() 'quarter'` | differ | - |
| E104 | Interval | `[Iv("2017-01-01","2017-01-10").overlaps(Iv("2017-01-05","2017-01-05")), Iv("2017-01-05","2017-01-05").overlaps(Iv("2017-01-01","2017-01-10"))]` | `[true, true]` | both | - |
| E105 | Interval | `[Iv("2017-01-01","2017-01-10").overlaps(Iv("2017-01-01","2017-01-01")), Iv("2017-01-01","2017-01-10").overlaps(Iv("2017-01-10","2017-01-10")), Iv("2017-01-05","2017-01-05").overlaps(Iv("2017-01-05","2017-01-05"))]` | `[false, false, false]` | both | - |
| E106 | Interval | `[Iv("2017-01-01","2017-01-10").engulfs(Iv("2017-01-10","2017-01-10")), Iv("2017-01-05","2017-01-05").engulfs(Iv("2017-01-05","2017-01-05"))]` | `[true, true]` | both | - |
| E107 | Interval | `(e=>[e.contains(u("2017-01-05")), e.isBefore(u("2017-01-05")), e.isAfter(u("2017-01-05")), e.abutsStart(e), e.lastDateTime.toISO()])(Iv("2017-01-05","2017-01-05"))` | `[false, true, false, true, "2017-01-04T23:59:59.999Z"]` | both | - |
| E108 | Interval | `I.fromDateTimes(ny("2017-01-02T12:00"),u("2017-01-01T16:00")).invalidExplanation` | `"The end of an interval must be after its start, but you had start=2017-01-02T12:00:00.000-05:00 and end=2017-01-01T16:00:00.000Z"` | both | - |
| E109 | Interval | `I.fromDateTimes(5,10).invalidReason` | `"missing or invalid start"` | both | - |
| E110 | Interval | `I.fromDateTimes(0,1)` | `THROWS InvalidArgumentError: Unknown datetime argument: 0, of type number` | both | - |
| E111 | Interval | `I.fromDateTimes(new Date(0),new Date(1000))` | `1969-12-31T19:00:00.000-05:00/1969-12-31T19:00:01.000-05:00` | both | - |
| E112 | Interval | `I.fromISO("2007-11-13T09:00+05:00/11-15T12:00",{zone:"utc",setZone:true})` | master: `2007-11-13T09:00:00.000+05:00/2007-11-15T12:00:00.000+05:00`<br>tag: `INVALID(unparsable / the input "2007-11-13T09:00+05:00/11-15T12:00" can't be parsed as ISO 8601)` | differ | - |
| E113 | Interval | `I.fromISO("1988-04-15T09/15:30-07:00")` | master: `1988-04-15T09:00:00.000-04:00/1988-04-15T18:30:00.000-04:00`<br>tag: `1988-04-15T09:00:00.000-04:00/2020-07-15T18:30:00.000-04:00` | differ | - |
| E114 | Interval | `I.fromISO("1988-04-15T09:00:00+01:00/15T15:00",{zone:"UTC-06:00"})` | master: `1988-04-15T02:00:00.000-06:00/1988-04-15T08:00:00.000-06:00`<br>tag: `INVALID(unparsable / the input "1988-04-15T09:00:00+01:00/15T15:00" can't be parsed as ISO 8601)` | differ | - |
| E115 | Interval | `I.fromISO("2025-W20-1T09/W21-3T15:30")` | master: `2025-05-12T09:00:00.000-04:00/2025-05-21T15:30:00.000-04:00`<br>tag: `INVALID(unparsable / the input "2025-W20-1T09/W21-3T15:30" can't be parsed as ISO 8601)` | differ | - |
| E116 | Interval | `I.fromISO("2025-132T09/135T15:30")` | master: `2025-05-12T09:00:00.000-04:00/2025-05-15T15:30:00.000-04:00`<br>tag: `INVALID(unparsable / the input "2025-132T09/135T15:30" can't be parsed as ISO 8601)` | differ | - |
| E117 | Interval | `[I.fromISO("2017-01-01T10:00/12",Uo), I.fromISO("2017-01-01T10:00/T12",Uo)]` | master: `[2017-01-01T10:00:00.000Z/2017-01-12T00:00:00.000Z, 2017-01-01T10:00:00.000Z/2017-01-01T12:00:00.000Z]`<br>tag: `[2017-01-01T10:00:00.000Z/2020-07-15T12:00:00.000Z, INVALID(unparsable / the input "2017-01-01T10:00/T12" can't be parsed as ISO 8601)]` | differ | - |
| E118 | Interval | `[I.fromISO("2017-W01-1/0",Uo), I.fromISO("2017-W01-1/8",Uo).invalidReason]` | master: `[2017-01-02T00:00:00.000Z/2017-01-02T00:00:00.000Z, "unparsable"]`<br>tag: `[INVALID(unparsable / the input "2017-W01-1/0" can't be parsed as ISO 8601), "unparsable"]` | differ | - |
| E119 | Interval | `[I.fromISO("2017-01-31T00:00/02",Uo).invalidReason, I.fromISO("2017-02-01/31",Uo).invalidReason]` | master: `["end before start", "unparsable"]`<br>tag: `[null, "unparsable"]` | differ | - |
| E120 | Interval | `[I.fromISO("-P1D/2017-01-02",Uo).invalidReason, I.fromISO("2017-01-01/P0D",Uo), I.fromISO("2017-01-01/P1.5D",Uo)]` | `["end before start", 2017-01-01T00:00:00.000Z/2017-01-01T00:00:00.000Z, 2017-01-01T00:00:00.000Z/2017-01-02T12:00:00.000Z]` | both | - |
| E121 | Interval | `I.fromISO("2017-01-01/2017-01-02/2017-01-03",Uo)` | `2017-01-01T00:00:00.000Z/2017-01-02T00:00:00.000Z` | both | - |
| E122 | Interval | `[I.fromISO("2007-03-01T13:00/2007-03-01T14:00[UTC]",Uo), I.fromISO("2007-03-01T13:00/2007-03-01T14:00[America/Chicago]",Uo).invalidReason]` | `[2007-03-01T13:00:00.000Z/2007-03-01T14:00:00.000Z, "unparsable"]` | both | - |
| E123 | Interval | `I.fromISO("2017-03-11T17:00Z/P1D")` | `2017-03-11T12:00:00.000-05:00/2017-03-12T12:00:00.000-04:00` | both | - |
| E124 | Interval | `I.fromISO("2007-03-01T13:00:00Z/2008-05-11T15:30:00Z")` | `2007-03-01T08:00:00.000-05:00/2008-05-11T11:30:00.000-04:00` | both | - |
| E125 | Interval | `I.fromISO("P1D/15")` | master: `2020-07-14T00:00:00.000-04:00/2020-07-15T00:00:00.000-04:00`<br>tag: `2020-07-14T15:00:00.000-04:00/2020-07-15T15:00:00.000-04:00` | differ | - |
| E126 | Interval | `(i=>[i.count("hours"), i.length("hours"), i.length("days")])(I.fromDateTimes(ny("2017-11-05T00:00"),ny("2017-11-06T00:00")))` | `[25, 25, 1]` | both | - |
| E127 | Interval | `[I.fromDateTimes(ny("2017-01-01T05:00"),ny("2017-01-01T05:00")).count("days"), I.fromDateTimes(ny("2017-01-01T00:00"),ny("2017-01-01T00:00")).count("days"), I.fromDateTimes(ny("2017-01-01T05:00"),ny("2017-01-03T00:00:00.001")).count("days")]` | `[1, 0, 3]` | both | - |
| E128 | Interval | `[I.fromDateTimes(u("2014-08-03").reconfigure({locale:"en-US"}),u("2014-08-17")).count("weeks",{useLocaleWeeks:true}), I.fromDateTimes(u("2014-08-03"),u("2014-08-17")).count("weeks")]` | `[2, 3]` | both | - |
| E129 | Interval | `I.fromDateTimes(ny("2020-01-01T00:00"),u("2020-01-02T03:00")).hasSame("day")` | `false` | both | - |
| E130 | Interval | `I.fromDateTimes(D.fromISO("2023-01-01T10:15:00.000+00:00",{zone:"UTC+2"}),D.fromISO("2023-01-01T10:15:00.000+00:00",{zone:"UTC+1"})).hasSame("hour")` | master: `false`<br>tag: `true` | differ | - |
| E131 | Interval | `[Iv("2017-01-01","2017-01-10").splitAt(u("2017-01-01")), Iv("2017-01-01","2017-01-10").splitAt(u("2017-01-05"),u("2017-01-05")), Iv("2017-01-01","2017-01-01").splitAt(u("2017-01-01"))]` | `[[2017-01-01T00:00:00.000Z/2017-01-01T00:00:00.000Z, 2017-01-01T00:00:00.000Z/2017-01-10T00:00:00.000Z], [2017-01-01T00:00:00.000Z/2017-01-05T00:00:00.000Z, 2017-01-05T00:00:00.000Z/2017-01-05T00:00:00.000Z, 2017-01-05T00:00:00.000Z/2017-01-10T00:00:00.000Z], []]` | both | - |
| E132 | Interval | `Iv("2017-01-01","2017-01-10").splitAt(new Date("2017-01-05T00:00:00Z"))` | `[2017-01-01T00:00:00.000Z/2017-01-04T19:00:00.000-05:00, 2017-01-04T19:00:00.000-05:00/2017-01-10T00:00:00.000Z]` | both | - |
| E133 | Interval | `I.fromDateTimes(ny("2017-11-05T00:00"),ny("2017-11-05T04:00")).splitBy({hours:1})` | `[2017-11-05T00:00:00.000-04:00/2017-11-05T01:00:00.000-04:00, 2017-11-05T01:00:00.000-04:00/2017-11-05T01:00:00.000-05:00, 2017-11-05T01:00:00.000-05:00/2017-11-05T02:00:00.000-05:00, 2017-11-05T02:00:00.000-05:00/2017-11-05T03:00:00.000-05:00, 2017-11-05T03:00:00.000-05:00/2017-11-05T04:00:00.000-05:00]` | both | - |
| E134 | Interval | `I.fromDateTimes(u("2017-01-31"),u("2017-04-30")).splitBy({months:1,days:1})` | `[2017-01-31T00:00:00.000Z/2017-03-01T00:00:00.000Z, 2017-03-01T00:00:00.000Z/2017-04-02T00:00:00.000Z, 2017-04-02T00:00:00.000Z/2017-04-30T00:00:00.000Z]` | both | - |
| E135 | Interval | `[Iv("2017-01-01","2017-01-10").splitBy({days:1,hours:-24}), Iv("2017-01-01","2017-01-10").splitBy("P1D")]` | `THROWS InvalidArgumentError: Unknown duration argument P1D of type string` | both | - |
| E136 | Interval | `(z=>I.fromDateTimes(z,z.plus(10)).divideEqually(3).map(i=>[i.s.toMillis(),i.e.toMillis()]))(D.fromMillis(0,Uo))` | `[[0, 3.3333333333333335], [3.3333333333333335, 6.666666666666667], [6.666666666666667, 10]]` | both | - |
| E137 | Interval | `(z=>I.fromDateTimes(z,z.plus(10)).divideEqually(0))(D.fromMillis(0,Uo))` | `THROWS InvalidArgumentError: Invalid unit value Infinity` | both | - |
| E138 | Interval | `[I.xor([Iv("2017-01-01","2017-01-05"),Iv("2017-01-01","2017-01-05"),Iv("2017-01-01","2017-01-05")]), I.xor([Iv("2017-01-05","2017-01-09"),Iv("2017-01-01","2017-01-05")]), I.xor([Iv("2017-01-01","2017-01-10"),Iv("2017-01-05","2017-01-05")])]` | `[[], [2017-01-01T00:00:00.000Z/2017-01-09T00:00:00.000Z], [2017-01-01T00:00:00.000Z/2017-01-10T00:00:00.000Z]]` | both | - |
| E139 | Interval | `I.xor([Iv("2017-01-01","2017-01-10"),Iv("2017-01-03","2017-01-08"),Iv("2017-01-05","2017-01-12")])` | `[2017-01-01T00:00:00.000Z/2017-01-03T00:00:00.000Z, 2017-01-10T00:00:00.000Z/2017-01-12T00:00:00.000Z]` | both | - |
| E140 | Interval | `[I.merge([Iv("2017-01-05","2017-01-05")]), I.merge([Iv("2017-01-10","2017-01-10"),Iv("2017-01-01","2017-01-10")])]` | `[[2017-01-05T00:00:00.000Z/2017-01-05T00:00:00.000Z], [2017-01-01T00:00:00.000Z/2017-01-10T00:00:00.000Z]]` | both | - |
| E141 | Interval | `Iv("2017-01-01","2017-01-10").difference(Iv("2017-01-02","2017-01-06"),Iv("2017-01-04","2017-01-08"))` | `[2017-01-01T00:00:00.000Z/2017-01-02T00:00:00.000Z, 2017-01-08T00:00:00.000Z/2017-01-10T00:00:00.000Z]` | both | - |
| E142 | Interval | `[Iv("2017-01-01","2017-01-10").intersection(Iv("2017-01-05","2017-01-05")), Iv("2017-01-05","2017-01-05").union(Iv("2017-01-07","2017-01-07"))]` | `[null, 2017-01-05T00:00:00.000Z/2017-01-07T00:00:00.000Z]` | both | - |
| E143 | Interval | `Iv("2017-01-01","2017-01-05").union(I.invalid("x"))` | `THROWS InvalidArgumentError: Unknown datetime argument: undefined, of type undefined` | both | - |
| E144 | Interval | `I.invalid("x").difference(Iv("2017-01-01","2017-01-05"))` | `THROWS TypeError: Cannot read properties of undefined (reading 'valueOf')` | both | - |
| E145 | Interval | `I.merge([Iv("2017-01-01","2017-01-05"), I.invalid("x")])` | `[2017-01-01T00:00:00.000Z/2017-01-05T00:00:00.000Z, INVALID(x / null)]` | both | - |
| E146 | Interval | `[I.invalid("r","e").toDuration("days").invalidReason, I.invalid("r","e").toDuration("days").invalidExplanation]` | `["r", null]` | both | - |
| E147 | Interval | `(iv=>[iv.toISO({format:"basic"}), iv.toISO({extendedZone:true}), iv.toISOTime({includePrefix:true}), iv.toFormat("HH:mm",{separator:""})])(I.fromDateTimes(ny("2017-03-11T09:05"),u("2017-03-12T13:30:15.120")))` | master: `["20170311T090500.000-0500/20170312T133015.120Z", "2017-03-11T09:05:00.000-05:00[America/New_York]/2017-03-12T13:30:15.120+00:00[Etc/UTC]", "T09:05:00.000-05:00/T13:30:15.120Z", "09:0513:30"]`<br>tag: `["20170311T090500.000-05:00/20170312T133015.120Z", "2017-03-11T09:05:00.000-05:00[America/New_York]/2017-03-12T13:30:15.120+00:00[Etc/UTC]", "T09:05:00.000-05:00/T13:30:15.120Z", "09:0513:30"]` | differ | - |
| E148 | Interval | `Iv("2017-01-01","2017-02-11").toISODate({precision:"month"})` | `"2017-01-01/2017-02-11"` | both | - |
| E149 | Interval | `[I.fromDateTimes(u("2022-11-07T09:00"),u("2022-11-07T09:00")).toLocaleString(D.TIME_SIMPLE), I.fromDateTimes(u("2017-01-01T09:00"),u("2017-01-03T12:00")).toLocaleString({weekday:"short"})]` | `["9:00 AM", "Sun<U+2009>–<U+2009>Tue"]` | both | ICU/tzdata |
| E150 | Interval | `I.fromDateTimes(u("2017-01-01T09:00"),ny("2017-01-01T12:00")).toLocaleString(D.DATETIME_FULL)` | `"January 1, 2017, 9:00<U+202F>AM<U+2009>–<U+2009>5:00<U+202F>PM UTC"` | both | ICU/tzdata |
| E151 | Interval | `I.after(u("2017-01-01"),{days:-1}).invalidReason` | `"end before start"` | both | - |
| E152 | Interval | `I.fromDateTimes(ny("2017-02-13",{locale:"fr"}),ny("2017-02-14")).toDuration("days").locale` | `"en-US"` | both | - |
| E153 | Zones/Settings/Info | `[nz("UTC+0:30").offset(0), nz("utc-00:30").offset(0), nz("utc-00:30").name, nz("UTC-0").offset(0), nz("UTC+0")===FixedOffsetZone.utcInstance, nz(0)===FixedOffsetZone.utcInstance]` | `[30, -30, "UTC-0:30", -0, false, true]` | both | - |
| E154 | Zones/Settings/Info | `[nz("UTC+5:07").name, nz("utc+5:7").isValid, nz("UTC +3").isValid, nz("UTC+3:30:00").isValid]` | `["UTC+5:7", false, false, false]` | both | - |
| E155 | Zones/Settings/Info | `[nz("UTC+24").offset(0), nz("UTC+99").offset(0), nz("UTC+1:60").offset(0), nz("UTC+1:99").offset(0), nz("UTC+100").isValid]` | `[1440, 5940, 120, 159, false]` | both | - |
| E156 | Zones/Settings/Info | `[nz("Etc/GMT+12").offset(0), nz("Etc/GMT-14").offset(0), nz("Etc/GMT+13").isValid, nz("Etc/GMT-15").isValid]` | `[-720, 840, false, false]` | both | ICU/tzdata |
| E157 | Zones/Settings/Info | `[nz(""), nz(1.5), nz(NaN), nz(3).name, nz(true).type, nz({offset:1}).type]` | master: `[Zone(iana "" valid=false), Zone(fixed "UTC+0:1" valid=false), Zone(fixed "UTC-NaN" valid=false), "UTC+0:3", "invalid", "invalid"]`<br>tag: `[Zone(iana "" valid=false), Zone(fixed "UTC+0:1" valid=true), Zone(fixed "UTC-NaN" valid=true), "UTC+0:3", "invalid", "invalid"]` | differ | - |
| E158 | Zones/Settings/Info | `[-30,-330,307,5.5].map(o=>["narrow","short","techie"].map(f=>FixedOffsetZone.instance(o).formatOffset(0,f)).join(" "))` | `["-0:30 -00:30 -0030", "-5:30 -05:30 -0530", "+5:7 +05:07 +0507", "+0:5 +00:05 +0005"]` | both | - |
| E159 | Zones/Settings/Info | `FixedOffsetZone.instance(60).formatOffset(0,"long")` | `THROWS RangeError: Value format long is out of range for property format` | both | - |
| E160 | Zones/Settings/Info | `[-30,330,180,5.5].map(o=>[FixedOffsetZone.instance(o).name, FixedOffsetZone.instance(o).ianaName, FixedOffsetZone.instance(o).isValid])` | master: `[["UTC-0:30", "Etc/GMT+0:30", true], ["UTC+5:30", "Etc/GMT-5:30", true], ["UTC+3", "Etc/GMT-3", true], ["UTC+0:5", "Etc/GMT-0:5", false]]`<br>tag: `[["UTC-0:30", "Etc/GMT+0:30", true], ["UTC+5:30", "Etc/GMT-5:30", true], ["UTC+3", "Etc/GMT-3", true], ["UTC+0:5", "Etc/GMT-0:5", true]]` | differ | - |
| E161 | Zones/Settings/Info | `["America/New_York","Europe/Amsterdam","Europe/Paris","Europe/London","Asia/Kolkata"].map(n=>IANAZone.create(n).offset(Date.UTC(1800,0,1)))` | `[-296.03333333333336, 17.5, 9.35, -1.25, 353.46666666666664]` | both | ICU/tzdata |
| E162 | Zones/Settings/Info | `[IANAZone.create("America/New_York").offset(Date.UTC(1883,10,18,16)), IANAZone.create("America/New_York").offset(Date.UTC(1883,10,18,17))]` | `[-296.03333333333336, -300]` | both | ICU/tzdata |
| E163 | Zones/Settings/Info | `[SystemZone.instance.offset(Date.UTC(1800,0,1)), D.fromObject({year:1800},{zone:"system"}).toMillis() - D.fromObject({year:1800},NYo).toMillis()]` | `[-296, -2000]` | both | ICU/tzdata |
| E164 | Zones/Settings/Info | `["utc","etc/gmt","Asia/Kolkata","US/Eastern","CET"].map(n=>[IANAZone.create(n).name, IANAZone.normalizeZone && IANAZone.normalizeZone(n)])` | master: `[["UTC", "UTC"], ["etc/gmt", "UTC"], ["Asia/Kolkata", "Asia/Calcutta"], ["US/Eastern", "America/New_York"], ["CET", "Europe/Brussels"]]`<br>tag: `[["utc", undefined], ["etc/gmt", undefined], ["Asia/Kolkata", undefined], ["US/Eastern", undefined], ["CET", undefined]]` | differ | ICU/tzdata |
| E165 | Zones/Settings/Info | `[IANAZone.create("utc")===IANAZone.create("UTC"), IANAZone.create("Asia/Calcutta").equals(IANAZone.create("Asia/Kolkata")), IANAZone.create("america/new_york").equals(IANAZone.create("America/New_York"))]` | master: `[false, false, true]`<br>tag: `[false, false, false]` | differ | - |
| E166 | Zones/Settings/Info | `IANAZone.create("blorp").offsetName(0,{format:"short",locale:"en-US"})` | `THROWS RangeError: Invalid time zone specified: blorp` | both | - |
| E167 | Zones/Settings/Info | `IANAZone.create("America/New_York").offsetName(0,{locale:"en-US"})` | `null` | both | - |
| E168 | Zones/Settings/Info | `["short","long"].map(f=>IANAZone.create("America/New_York").offsetName(Date.UTC(2020,6,1),{format:f,locale:"fr"}))` | `["UTC−4", "heure d’été de l’Est nord-américain"]` | both | ICU/tzdata |
| E169 | Zones/Settings/Info | `[Info.hasDST("blorp"), Info.hasDST(60), Info.hasDST("Asia/Tokyo")]` | `[true, false, false]` | both | - |
| E170 | Zones/Settings/Info | `Info.hasDST(null)` | `THROWS TypeError: Cannot read properties of null (reading 'isUniversal')` | both | - |
| E171 | Zones/Settings/Info | `(Settings.now=()=>Date.UTC(2010,5,1), Info.hasDST("America/Sao_Paulo"))` | `true` | both | ICU/tzdata |
| E172 | Zones/Settings/Info | `(Settings.defaultZone="blorp", [Settings.defaultZone.isValid, D.local().invalidReason])` | `[false, "unsupported zone"]` | both | - |
| E173 | Zones/Settings/Info | `(Settings.defaultZone="utc+3", Settings.defaultZone===Settings.defaultZone)` | `false` | both | - |
| E174 | Zones/Settings/Info | `[2050,100,-1,"70",60.5,null].map(v=>(Settings.twoDigitCutoffYear=v, Settings.twoDigitCutoffYear))` | `[50, 0, -1, 70, 60.5, 0]` | both | - |
| E175 | Zones/Settings/Info | `[["59","60","61","00","99"].map(y=>D.fromFormat(y,"yy",Uo).year), (Settings.twoDigitCutoffYear=0, ["00","01","99"].map(y=>D.fromFormat(y,"yy",Uo).year))]` | `[[2059, 2060, 1961, 2000, 1999], [2000, 1901, 1999]]` | both | - |
| E176 | Zones/Settings/Info | `(Settings.defaultWeekSettings={firstDay:1,minimalDays:0,weekend:[6]})` | `THROWS InvalidArgumentError: Invalid week settings` | both | - |
| E177 | Zones/Settings/Info | `(Settings.defaultWeekSettings="", 1)` | `THROWS InvalidArgumentError: Week settings must be an object` | both | - |
| E178 | Zones/Settings/Info | `(Settings.defaultWeekSettings={firstDay:1,minimalDays:7,weekend:[]}, Settings.defaultWeekSettings)` | `{"firstDay":1,"minimalDays":7,"weekend":[]}` | both | - |
| E179 | Zones/Settings/Info | `D.local(2022,1,1,{locale:"en-US",weekSettings:{firstDay:9,minimalDays:1,weekend:[1]}})` | `THROWS InvalidArgumentError: Invalid week settings` | both | - |
| E180 | Zones/Settings/Info | `["en-US","de-DE","he","ar-EG","fa","en-GB","hi-IN","en-US-u-fw-mon"].map(l=>[Info.getStartOfWeek({locale:l}), Info.getMinimumDaysInFirstWeek({locale:l}), Info.getWeekendWeekdays({locale:l})])` | `[[7, 1, [6, 7]], [1, 4, [6, 7]], [7, 1, [5, 6]], [6, 1, [5, 6]], [6, 1, [5]], [1, 4, [6, 7]], [7, 1, [7]], [1, 1, [6, 7]]]` | both | ICU/tzdata |
| E181 | Zones/Settings/Info | `Info.getStartOfWeek({locale:"not a locale"})` | `THROWS RangeError: Incorrect locale information provided` | both | - |
| E182 | Zones/Settings/Info | `[Info.months("numeric",{locale:"ja"})[0], Info.monthsFormat("long",{locale:"ja"})[0], Info.months("short",{locale:"fr"})[6], Info.months("short",{locale:"fr-CA"})[6], Info.months("numeric",{locale:"ar-EG"})[0]]` | `["1月", "1月", "juil.", "juill.", "١"]` | both | ICU/tzdata |
| E183 | Zones/Settings/Info | `[Info.weekdays("numeric",{locale:"en"}), Info.weekdays("2-digit",{locale:"en"}), Info.months("blorp",{locale:"en"})]` | `[["1", "2", "3", "4", "5", "6", "7"], null, null]` | both | - |
| E184 | Zones/Settings/Info | `Info.weekdays("numeric",{locale:"fr"})` | `THROWS RangeError: Value numeric out of range for Intl.DateTimeFormat options property weekday` | both | - |
| E185 | Zones/Settings/Info | `["ja","es","sv","en-GB","ar"].map(l=>Info.meridiems({locale:l}))` | `[["午前", "午後"], ["a.<U+202F>m.", "p.<U+202F>m."], ["fm", "em"], ["am", "pm"], ["ص", "م"]]` | both | ICU/tzdata |
| E186 | Zones/Settings/Info | `(Settings.defaultOutputCalendar="islamic", [Info.months("long",{locale:"en"})[0], Info.months("long",{locale:"en",outputCalendar:null})[0]])` | `["January", "Muharram"]` | both | ICU/tzdata |
| E187 | Zones/Settings/Info | `["en-US-u-ca-islamic","en-US-u-nu-arab"].map(l=>{const x=Locale.create(l); return [x.numberingSystem,x.outputCalendar,x.intl]})` | `[["latn", "islamic", "en-US-u-ca-islamic-ca-islamic-nu-latn"], ["arab", "gregory", "en-US-u-nu-arab-ca-gregory-nu-arab"]]` | both | ICU/tzdata |
| E188 | Zones/Settings/Info | `["EN","EN-US","en-US-x-foo","en-US-u-ca-gregory","en-GB"].map(l=>Locale.create(l).isEnglish())` | `[false, true, true, false, false]` | both | - |
| E189 | Zones/Settings/Info | `[D.fromMillis(0,{zone:"utc",locale:"en-US-u-nu-arab",numberingSystem:"latn"}).toLocaleString(), Info.months("numeric",{locale:"en-US-u-nu-arab",numberingSystem:"latn"})[0]]` | `["١/١/١٩٧٠", "١"]` | both | ICU/tzdata |
| E190 | Zones/Settings/Info | `[D.fromMillis(0,{locale:"not a locale"}).isValid]` | `[true]` | both | - |
| E191 | Zones/Settings/Info | `D.fromMillis(0,{locale:"not a locale"}).toFormat("MMM")` | `THROWS RangeError: Incorrect locale information provided` | both | - |
| E192 | Zones/Settings/Info | `["utc+3","utc-13","utc+14","utc+15"].map(z=>D.fromMillis(Date.UTC(2014,7,6,13,7),{zone:z,locale:"en-US"}).toLocaleString(D.DATETIME_FULL))` | `["August 6, 2014 at 4:07 PM GMT+3", "August 6, 2014 at 12:07<U+202F>AM UTC-13", "August 7, 2014 at 3:07 AM GMT+14", "August 7, 2014 at 4:07<U+202F>AM UTC+15"]` | both | ICU/tzdata |
| E193 | Zones/Settings/Info | `[D.fromMillis(0,{zone:"UTC-0"}).toISO(), D.fromMillis(0,{zone:IANAZone.create("UTC")}).toISO(), D.fromMillis(0,{zone:"utc+99"}).toISO()]` | `["1970-01-01T00:00:00.000Z", "1970-01-01T00:00:00.000+00:00", "1970-01-05T03:00:00.000+99:00"]` | both | - |
| E194 | Zones/Settings/Info | `(Settings.now=()=>Date.UTC(2017,0,15), [D.local(2017,11,5,1,30,NYo).offset, (Settings.now=()=>Date.UTC(2017,6,15), D.local(2017,11,5,1,30,NYo).offset), (Settings.resetCaches(), D.local(2017,11,5,1,30,NYo).offset)])` | `[-300, -300, -240]` | both | - |
| E195 | Zones/Settings/Info | `(Settings.now = 5, D.now())` | `THROWS TypeError: Settings.now is not a function` | both | - |
| E196 | Format/Parse | `D.fromISO("092415")` | `INVALID(unit out of range / you specified 15 (of type number) as a month, which is invalid)` | both | - |
| E197 | Format/Parse | `[D.fromISO("-000000-01-01",Uo), D.fromISO("+10000-01-01",Uo).invalidReason]` | `[0000-01-01T00:00:00.000Z, "unparsable"]` | both | - |
| E198 | Format/Parse | `[D.fromISO("2016-05-25T09:24:15-00",{setZone:true}).zoneName, D.fromISO("2016-05-25T09:24:15-00:30",{setZone:true}).zoneName]` | `["UTC", "UTC-0:30"]` | both | - |
| E199 | Format/Parse | `[D.fromISO("2016-05-25T24:00:00.001",Uo).invalidReason, D.fromISO("2016-W21-0",Uo).invalidExplanation]` | `["unit out of range", "you specified 0 (of type number) as a weekday, which is invalid"]` | both | - |
| E200 | Format/Parse | `D.fromISO("2016-05-14T10:23:54+01:00[Europe/Paris]",{setZone:true})` | `2016-05-14T10:23:54.000+02:00` | both | - |
| E201 | Format/Parse | `D.fromISO("09:24[Europe/Paris]",{setZone:true})` | `2020-07-15T09:24:00.000+02:00` | both | - |
| E202 | Format/Parse | `[D.fromISO("2016-05-25T09:24+99:99",{setZone:true}).zoneName]` | `["UTC+100:39"]` | both | - |
| E203 | Format/Parse | `D.fromRFC2822("Tue, 01 Nov 2016 (c1) 13:23:12 (c2 (nested)) +0630",{setZone:true}).invalidReason` | `"unparsable"` | both | - |
| E204 | Format/Parse | `[D.fromRFC2822("Tue, 01 Nov 2016 13:23:12 UTC").invalidReason, D.fromRFC2822("1 Nov 016 13:23:12 PST",{setZone:true}).toISO()]` | `["unparsable", "0016-11-01T13:23:12.000-08:00"]` | both | - |
| E205 | Format/Parse | `D.fromRFC2822("Tue, 01 Nov 2016 13:23:12 UT",Uo)` | master: `2016-11-01T13:23:12.000Z`<br>tag: `INVALID(mismatched weekday / you can't specify both a weekday of 2 and a date of null)` | differ | - |
| E206 | Format/Parse | `D.fromRFC2822("Tue, 01 Nov 2016 24:00:00 +0000").invalidExplanation` | `"you can't specify both a weekday of 2 and a date of 2016-11-02T00:00:00.000Z"` | both | - |
| E207 | Format/Parse | `[D.fromHTTP("Sunday, 06-Nov-59 08:49:37 GMT").invalidExplanation, D.fromHTTP("Sun Nov 6 08:49:37 1994").invalidReason]` | `["you can't specify both a weekday of 7 and a date of 2059-11-06T08:49:37.000Z", "unparsable"]` | both | - |
| E208 | Format/Parse | `D.fromHTTP("garbage").invalidExplanation` | master: `"the input \"garbage\" can't be parsed as HTTP"`<br>tag: `"the input \"[object Object]\" can't be parsed as HTTP"` | differ | - |
| E209 | Format/Parse | `[D.fromSQL("2017-05-15 09:12:34.342  +06:00",Uo).invalidReason, D.fromSQL("2017-05-15 09:12:34 EST",{setZone:true}).toISO()]` | `["unparsable", "2017-05-15T09:12:34.000-05:00"]` | both | - |
| E210 | Format/Parse | `D.fromFormatExplain("2014 3","yyyy q").result` | `{"year":2014,"quarter":3,"month":7}` | both | - |
| E211 | Format/Parse | `[D.fromFormat("00 AM","hh a",Uo), D.fromFormat("13:07 PM","h:mm a",Uo), D.fromFormat("13:07","h:mm",Uo)]` | master: `[INVALID(the 12-hour value "0" is not in the [1, 12] range / null), INVALID(the 12-hour value "13" is not in the [1, 12] range / null), 2020-07-15T13:07:00.000Z]`<br>tag: `[2020-07-15T00:00:00.000Z, 2020-07-15T13:07:00.000Z, 2020-07-15T13:07:00.000Z]` | differ | - |
| E212 | Format/Parse | `D.fromFormat("04.0123","ss.u",Uo)` | `2020-07-15T12:34:04.012Z` | both | - |
| E213 | Format/Parse | `D.fromFormat("１９８２","yyyy",{numberingSystem:"fullwide",zone:"utc"})` | `0012-01-01T00:00:00.000Z` | both | - |
| E214 | Format/Parse | `D.fromFormat("\|九八二","yyyy",{numberingSystem:"hanidec",zone:"utc"})` | `-001982-01-01T00:00:00.000Z` | both | - |
| E215 | Format/Parse | `[D.fromFormat("+٠٥:٣٠","ZZ",{numberingSystem:"arab",setZone:true,zone:"utc"}), D.fromFormat("٠٤.٥","ss.u",{numberingSystem:"arab",zone:"utc"}), D.fromFormat("٠٤.٥","ss.uuu",{numberingSystem:"arab",zone:"utc"})]` | `[2020-07-15T12:34:56.789Z, 2020-07-15T12:34:04.000Z, 2020-07-15T12:34:04.500Z]` | both | - |
| E216 | Format/Parse | `[D.fromFormat("13:07 Foo.Bar","HH:mm z",{setZone:true}).invalidReason, D.fromFormat("13:07 Foo5","HH:mm z",{setZone:true}).invalidReason, D.fromFormat("13:07 Etc/GMT-5","HH:mm z",{setZone:true}).invalidReason]` | `["unsupported zone", "unparsable", "unparsable"]` | both | - |
| E217 | Format/Parse | `D.fromFormat("2014-11-02 01:30 America/New_York -0500","yyyy-MM-dd HH:mm z ZZZ",{setZone:true})` | `2014-11-02T01:30:00.000-05:00` | both | - |
| E218 | Format/Parse | `D.fromFormat("2014-11-02 01:30 America/New_York -0400","yyyy-MM-dd HH:mm z ZZZ",{setZone:true})` | `2014-11-02T01:30:00.000-04:00` | both | - |
| E219 | Format/Parse | `D.fromFormat("2014 08 218","yyyy MM ooo",Uo)` | `THROWS ConflictingSpecificationError: Can't mix ordinal dates with month/day` | both | - |
| E220 | Format/Parse | `[D.fromFormat("8/6/2014,1:07 PM","f",Uo).invalidReason, D.fromFormat("August 6, 2014 at 1:07 PM +0000","fff",Uo).toISO(), D.fromFormat("1:07\tPM","t",Uo).isValid, D.fromFormat("1:07\nPM","t",Uo).isValid, D.fromFormat("1:07\u202fPM","t",Uo).isValid]` | `["unparsable", "2014-08-06T13:07:00.000Z", true, false, true]` | both | ICU/tzdata |
| E221 | Format/Parse | `[D.fromFormat("Anno\u202fDomini 2014","GG yyyy",Uo).isValid, D.fromFormat("Anno\tDomini 2014","GG yyyy",Uo).isValid, D.fromFormat("Anno\u00a0Domini 2014","GG yyyy",Uo).isValid]` | master: `[true, true, true]`<br>tag: `[false, false, true]` | differ | - |
| E222 | Format/Parse | `[D.fromFormat("x","'x'",Uo).invalidReason, D.fromFormat("PM","a",Uo).invalidReason, D.fromFormat("A","GGGGG",Uo).invalidReason]` | `["unparsable", "unparsable", "unparsable"]` | both | - |
| E223 | Format/Parse | `D.fromFormat(null,"yyyy")` | `THROWS TypeError: Cannot read properties of null (reading 'match')` | both | - |
| E224 | Format/Parse | `D.fromISO(null).invalidExplanation` | `"the input \"null\" can't be parsed as ISO 8601"` | both | - |
| E225 | Format/Parse | `D.utc(-44,3,15).toFormat("y yy yyyy yyyyyy G GG GGGGG kk kkkk")` | `"-44 44 -0044 -000044 BC Before Christ B 44 -0044"` | both | - |
| E226 | Format/Parse | `D.utc(-1,3,15).toFormat("y yy yyyy yyyyyy G")` | `"-1 -01 -0001 -000001 BC"` | both | - |
| E227 | Format/Parse | `D.utc(2014,8,6).toFormat("''''\|'' ''\|'a'''b\|'it''s'\|'")` | `"''\|' '\|a'b\|its\|"` | both | - |
| E228 | Format/Parse | `[ny("2014-08-06T13:07").toFormat("a",{locale:"en-GB"}), ny("2014-08-06T13:07").toFormat("a",{locale:"EN-us"})]` | `["pm", "PM"]` | both | ICU/tzdata |
| E229 | Format/Parse | `ny("2014-08-06T13:07").reconfigure({outputCalendar:"chinese"}).toFormat("y MM dd")` | `"null 07 11"` | both | ICU/tzdata |
| E230 | Format/Parse | `D.fromISO("1800-01-01",NYo).toFormat("Z ZZ ZZZ ZZZZ")` | `"-4:56 -04:56 -0456 GMT-4:56:02"` | both | ICU/tzdata |
| E231 | Format/Parse | `[D.fromISO("2014-01-06T13:07",{zone:"Europe/London"}).toSQL(), D.fromISO("2014-01-06T13:07",{zone:"Etc/UTC"}).toSQL(), D.fromISO("2014-01-06T13:07",Uo).toSQL()]` | `["2014-01-06 13:07:00.000 +00:00", "2014-01-06 13:07:00.000 +00:00", "2014-01-06 13:07:00.000 Z"]` | both | - |
| E232 | Format/Parse | `D.utc(2014,8,6).toFormat("Z",{allowZ:true})` | `"+0"` | both | - |
| E233 | Format/Parse | `[ny("2014-08-06T13:07").setLocale("fr").toFormat("D DD t"), ny("2014-08-06T13:07").toFormat("D",{locale:"fr"})]` | `["06/08/2014 6 août 2014 13:07", "06/08/2014"]` | both | ICU/tzdata |
| E234 | Format/Parse | `[D.expandFormat("D 'D' DDDDD",{locale:"de"}), D.expandFormat("fff",{locale:"en-US"}), D.parseFormatForOpts({hour:"2-digit",hour12:false}), D.parseFormatForOpts({era:"short"}), D.parseFormatForOpts(null)]` | `["d.M.yyyyy D DDDDD", "MMMM d, yyyyy at h:m a ZZZ", "HH", "// ", null]` | both | ICU/tzdata |
| E235 | Format/Parse | `(Settings.defaultLocale="fr", D.utc(2014,8,6).toFormat("MMMM"))` | `"août"` | both | ICU/tzdata |
| E236 | Format/Parse | `[ny("2016-05-25T09:08:07").toISO({format:"basic"}), ny("2016-05-25T09:08:07").toISOTime({format:"basic"})]` | master: `["20160525T090807.000-0400", "090807.000-0400"]`<br>tag: `["20160525T090807.000-04:00", "090807.000-04:00"]` | differ | - |
| E237 | Validity/Math | `(d=>[d.toISO(), d.wasHole])(D.fromISO("2020-10-04T02:15",LHo))` | master: `["2020-10-04T02:45:00.000+11:00", true]`<br>tag: `["2020-10-04T02:45:00.000+11:00", undefined]` | differ | ICU/tzdata |
| E238 | Validity/Math | `[D.fromISO("2020-04-05T01:45",LHo).getPossibleOffsets().map(x=>x.toISO()), D.fromISO("2020-04-05T01:45",LHo).toISO(), D.fromISO("2020-04-05T00:45",LHo).plus({hours:2}).toISO()]` | `[["2020-04-05T01:45:00.000+11:00", "2020-04-05T01:45:00.000+10:30"], "2020-04-05T01:45:00.000+10:30", "2020-04-05T02:15:00.000+10:30"]` | both | ICU/tzdata |
| E239 | Validity/Math | `D.fromISO("2020-04-05T01:45",LHo)` | `2020-04-05T01:45:00.000+11:00` | both | ICU/tzdata, now=Jan |
| E240 | Validity/Math | `[D.fromISO("2020-04-05T02:30",{zone:"Australia/Sydney"})]` | `[2020-04-05T02:30:00.000+10:00]` | both | ICU/tzdata |
| E241 | Validity/Math | `[D.fromISO("2020-04-05T02:30",{zone:"Australia/Sydney"})]` | `[2020-04-05T02:30:00.000+11:00]` | both | ICU/tzdata, now=Jan |
| E242 | Validity/Math | `(d=>[d.toISO(), d.wasHole])(D.fromISO("2020-03-29T01:30",{zone:"Antarctica/Troll"}))` | master: `["2020-03-29T03:30:00.000+02:00", true]`<br>tag: `["2020-03-29T03:30:00.000+02:00", undefined]` | differ | ICU/tzdata |
| E243 | Validity/Math | `[D.fromISO("2020-10-25T02:30",{zone:"Antarctica/Troll"}), D.fromISO("2020-10-25T02:30",{zone:"Antarctica/Troll"}).getPossibleOffsets().map(x=>x.offset)]` | `[2020-10-25T02:30:00.000+02:00, [120, 0]]` | both | ICU/tzdata |
| E244 | Validity/Math | `D.fromISO("2020-10-25T02:30",{zone:"Antarctica/Troll"})` | `2020-10-25T02:30:00.000+00:00` | both | ICU/tzdata, now=Jan |
| E245 | Validity/Math | `D.fromISO("2011-12-30T12:00",{zone:"Pacific/Apia"})` | `2011-12-31T12:00:00.000+14:00` | both | ICU/tzdata |
| E246 | Validity/Math | `D.fromISO("2017-10-15T12:00",{zone:"America/Sao_Paulo"}).endOf("day")` | `2017-10-15T23:59:59.999-02:00` | both | ICU/tzdata |
| E247 | Validity/Math | `[ny("2017-11-06").diff(ny("2017-11-05"),"hours").toObject(), ny("2017-11-06").diff(ny("2017-11-05"),["days","hours"]).toObject()]` | `[{"hours":25}, {"days":1,"hours":0}]` | both | - |
| E248 | Validity/Math | `ny("2017-03-11T01:30").plus({days:1,hours:1})` | `2017-03-12T03:30:00.000-04:00` | both | - |
| E249 | Validity/Math | `[u("2021-03-01").diff(u("2020-02-29"),"years").toObject(), u("2020-03-01").diff(u("2020-01-31"),"months").toObject(), u("2017-01-02T01:00").diff(u("2017-01-01T23:00"),"days").toObject()]` | `[{"years":1.0027397260273974}, {"months":1.032258064516129}, {"days":0.08333333333333333}]` | both | - |
| E250 | Validity/Math | `[u("2017-01-03").diff(u("2017-01-01"),"days").toObject(), u("2017-01-01").diff(u("2017-01-01"),"days").toObject(), u("2017-01-03T12:00").diff(u("2017-01-01"),"days").toObject()]` | `[{"days":2}, {"days":0}, {"days":2.5}]` | both | - |
| E251 | Validity/Math | `D.utc(2017,3,1).diff(D.utc(2017,1,1),[])` | `THROWS InvalidUnitError: Invalid unit undefined` | both | - |
| E252 | Validity/Math | `[D.utc(0,2,29).plus({years:1}), D.utc(-4,2,29), D.utc(-1,2,29).invalidReason]` | `[0001-02-28T00:00:00.000Z, -000004-02-29T00:00:00.000Z, "unit out of range"]` | both | - |
| E253 | Validity/Math | `u("0099-12-31").plus({day:61})` | `0100-03-02T00:00:00.000Z` | both | - |
| E254 | Validity/Math | `D.utc(275760,9,12).plus({days:2,hours:-24})` | `INVALID(invalid input / undefined)` | both | - |
| E255 | Validity/Math | `[D.fromMillis(8.64e15,To), D.fromMillis(8.64e15-9*3600e3,To), D.fromMillis(8.64e15-9*3600e3+1,To).isValid, D.fromMillis(8.64e15,{zone:"UTC+5"}).isValid]` | `[INVALID(invalid input / undefined), +275760-09-13T00:00:00.000+09:00, false, false]` | both | ICU/tzdata |
| E256 | Validity/Math | `[D.fromMillis(8.64e15,Uo).startOf("month"), D.fromMillis(8.64e15,Uo).endOf("day")]` | `[+275760-09-01T00:00:00.000Z, INVALID(invalid input / undefined)]` | both | - |
| E257 | Validity/Math | `D.fromMillis(8.64e15,Uo).diff(D.fromMillis(-8.64e15,Uo),"years")` | `THROWS InvalidArgumentError: Invalid unit value NaN` | both | - |
| E258 | Validity/Math | `(()=>{Settings.throwOnInvalid=true;return D.utc(2017).plus({years:1e9})})()` | `INVALID(invalid input / undefined)` | both | - |
| E259 | Validity/Math | `(()=>{Settings.throwOnInvalid=true;return D.fromObject({year:275761},Uo)})()` | `THROWS InvalidDateTimeError: Invalid DateTime: invalid input` | both | - |
| E260 | Validity/Math | `(()=>{Settings.throwOnInvalid=true;return [D.fromMillis(0,{zone:"bogus"}).invalidReason, D.utc(275760,9,14).invalidReason]})()` | `["unsupported zone", "invalid input"]` | both | - |
| E261 | Validity/Math | `(()=>{Settings.throwOnInvalid=true;return D.fromMillis(9e15)})()` | `THROWS InvalidDateTimeError: Invalid DateTime: Timestamp out of range` | both | - |
| E262 | Validity/Math | `[D.fromObject({year:2017,month:1,day:5,weekday:0},Uo), D.fromObject({year:2017,month:1,day:5,weekday:"4"},Uo).invalidReason, D.fromObject({year:" "},Uo)]` | `[2017-01-05T00:00:00.000Z, "mismatched weekday", 0000-01-01T00:00:00.000Z]` | both | - |
| E263 | Validity/Math | `[D.utc(2017,1,31).set({month:14}), D.utc(2017,1,31).set({month:1.5}), D.utc(2017,5,25).set({month:0.5,day:10}), D.utc(2017,5,25).set({ordinal:400})]` | `[2018-02-28T00:00:00.000Z, INVALID(invalid input / undefined), 2017-01-10T00:00:00.000Z, 2018-02-04T00:00:00.000Z]` | both | - |
| E264 | Validity/Math | `D.utc(2017,5,25).set({hour:"abc"})` | `THROWS InvalidArgumentError: Invalid unit value abc` | both | - |
| E265 | Validity/Math | `[D.fromISO("2023-01-02",{zone:"utc",locale:"en-US"}).startOf("week",{useLocaleWeeks:true}), D.fromISO("2014-08-05",{zone:"utc",locale:"en-US",weekSettings:{firstDay:3,minimalDays:4,weekend:[6,7]}}).startOf("week",{useLocaleWeeks:true}), D.fromISO("2022-12-31T13:00:00Z",{setZone:true,locale:"de-DE"}).endOf("week",{useLocaleWeeks:true})]` | `[2023-01-01T00:00:00.000Z, 2014-07-30T00:00:00.000Z, 2023-01-01T23:59:59.999Z]` | both | ICU/tzdata |
| E266 | Validity/Math | `[(a=>a.hasSame(a.setZone("Asia/Tokyo"),"day"))(ny("2017-05-15T23:00")), (x=>[x[0].hasSame(x[1],"week",{useLocaleWeeks:true}), x[1].hasSame(x[0],"week",{useLocaleWeeks:true})])([D.fromISO("2023-06-11T03:00:00Z",{setZone:true,locale:"en-US"}),D.fromISO("2023-06-14T03:00:00Z",{setZone:true,locale:"de-DE"})])]` | `[false, [true, false]]` | both | ICU/tzdata |
| E267 | Validity/Math | `[D.invalid("x").startOf("fortnight").isValid, D.invalid("x").plus("junk").isValid, D.invalid("x").set({blorp:1}).isValid]` | `[false, false, false]` | both | - |
| E268 | Validity/Math | `ny("1883-11-18T12:01").getPossibleOffsets().map(x=>x.offset)` | `[-296.03333333333336, -300]` | both | ICU/tzdata |
| E269 | Validity/Math | `D.utc(2017,1,31).plus({months:1.5})` | `2017-03-15T00:00:00.000Z` | both | - |
| E270 | Validity/Math | `D.local(2017,3,12,2,30,NYo).wasHole` | master: `true`<br>tag: `undefined` | differ | - |
| E271 | Validity/Math | `D.fromObject({month:13},{zone:"Asia/Tokyo"}).zone.name` | `"America/New_York"` | both | - |
