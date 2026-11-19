# Audit area 2: Duration (report `docs/research/luxon-research.md`, sections 1.9-1.11, 1.21, 2.2-2.3, 4, 5.10, 7.7, 9 quirks 6-10)

All outputs below were produced by running Node 22 (`/opt/node22/bin/node`) with `TZ=America/New_York`, system locale en-US.
Scripts live in `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/dur/` (master) and `.../dur/tag/` (tag).

## 0. Critical finding: the report documents unreleased `master`, not the 3.7.2 release

The pre-existing clone at `.../scratchpad/src/luxon` is **not** tag 3.7.2. It is a grafted `master` checkout:

```
$ git log -1 --format='%H %cd %s'
f427515a38f6a671f8de663e6bcc040ed81f114e Sun Aug 9 14:44:44 2026 +0200 Rewrite Duration#shiftTo and normalize to do less "unintuitive" conversions.
```

Its `src/luxon.js` still says `VERSION = "3.7.2"`, so the brief's version check passes, but the code is post-release. The real tag (`git clone --depth 1 --branch 3.7.2`, commit `4262a38ded77`, 2025-09-05, cloned to `.../scratchpad/a2/luxon`) differs in `duration.js` by 262 changed lines, plus `impl/formatter.js`, `impl/util.js`, `impl/regexParser.js`, `datetime.js` (101 lines), `interval.js`, `tokenParser.js`, `IANAZone.js`, `fixedOffsetZone.js`. The report's header itself says "moment/luxon master". Every Duration algorithm in section 4 (four-pass `shiftTo`, `snapFloatingPoint`, `normalize` = `shiftTo()`, `toISONumber`, `humanizeUnitConversion`, the `-0` fix for `negativeLargestOnly`) is master-only. **The lead must decide the target** (3.7.2 tag or master) and, if it is the tag, the other audit areas (DateTime, Interval, parsing) should be re-checked against the tag too.

Everything in the report's section 4 is **correct for master** (verified, see "Verified OK" below). For the **3.7.2 tag** these items differ (all re-run on the tag):

| Item | master (what the report says) | tag 3.7.2 (release) |
|---|---|---|
| `shiftTo` algorithm | 4 passes with `snapFloatingPoint`, sign borrowing, carry (duration.js:756-902) | 2-phase: accumulate/boil down into target units (`accumulated[k] = (own*1000 - i*1000)/1000`), then `normalizeValues(matrix, built)` (tag duration.js:140-185 and 784-843). No snap, no borrow pass. |
| `shiftTo()` with no units | = `normalize()` (keys of values) | returns `this` unchanged: `Duration.fromObject({years:0,days:367}).shiftTo().toObject()` -> `{"years":0,"days":367}` |
| `normalize()` | `shiftTo()` | separate `normalizeValues`: factor = sign of `toMillis()`, `Math.floor(prev*factor/conv)` roll-up, then fractions pushed down. Output key order follows input key order: `{minutes:61,hours:0}.normalize()` -> `{"minutes":1,"hours":1}` (master `{"hours":1,"minutes":1}`) |
| `rescale()` | `shiftToAll()` then drop zeros | `normalize().shiftToAll()` then drop zeros: `{days:400}.rescale()` -> `{"years":1,"months":2,"weeks":1,"days":1}` (master `{"years":1,"months":1,"days":5}`) |
| `{days:396}.shiftTo("years","months","hours")` | `{"years":1,"months":1,"hours":24}` | `{"years":1,"months":1,"hours":144}` |
| `{years:1}`-in-ms to y/m/d: `Duration.fromMillis(365*86400000).shiftTo("years","months","days")` | `{"years":1,"months":0,"days":0}` | `{"years":1,"months":0,"days":5}` (upstream issue 1634) |
| `{months:12,days:730}.shiftTo("years","months","days")` | `{"years":3,"months":0,"days":0}` | `{"years":3,"months":0,"days":10}` |
| `{minutes:1,seconds:-0.5}.normalize()` (quirk 10) | `{"minutes":1,"seconds":-0.5}` (mixed sign survives) | `{"minutes":0,"seconds":59.5}` (no mixed sign) |
| `{hours:1,seconds:-1}.shiftTo("hours","minutes")` | `{"hours":1,"minutes":-0.016666666666666666}` | `{"hours":0,"minutes":59.983333333333334}` |
| float noise | `{hours:1.17}.shiftTo("hours","minutes","seconds")` seconds `11.999999999999744`; `toFormat("h:mm:ss")` -> `1:10:11` | seconds `12.000000000000108`; `toFormat("h:mm:ss")` -> `1:10:12`. `{days:1.1}` hours `2.4000000000000004` (master `2.400000000000002`) |
| `{days:400}.toFormat("y M d")` | `1 1 5` | `1 1 10` |
| `toISO` small/large numbers | `toISONumber` (expands exponent form) | plain `String(v)`: `{years:1e-7}.toISO()` -> `P1e-7Y` (not parseable: `Duration.fromISO("P1e-7Y").isValid` false; `{milliseconds:1}.shiftTo("hours").toISO()` -> `PT2.7777777777777776e-7H`) |
| `toFormat` `negativeLargestOnly` with zero largest unit | `{seconds:-30}` "m:ss" -> `-0:30` | `0:30` (sign lost; no `-0` fix) |
| `toHuman` and quarters | folds quarters into months | **throws**: `Duration.fromObject({quarters:1}).toHuman()` -> `RangeError: Invalid unit argument for Intl.NumberFormat() 'quarter'` (also `{quarters:0}` with default showZeros) |
| longterm float values | `as("milliseconds")` of 1 longterm year = `31556952000` (snapped) | `31556951999.999996` (no `snapFloatingPoint`) |
| custom matrix | works with a partial matrix as long as no missing pair is used | `shiftTo`/`as` call `durationToMillis` on the result, so every unit in the result needs a full row: `{days:1}` with `{matrix:{days:{hours:10,...}}}` `.as("hours")` -> `TypeError: Cannot read properties of undefined (reading 'milliseconds')` |
| `snapFloatingPoint` export in `impl/util.js` | exists | absent |
| `Duration#equals`, `plus`, `negate`, `mapUnits`, `set`, `reconfigure`, `fromISO`, `toISOTime`, `toFormat` tokens, signMode `all`/`negative`, ISO grammar, `fromISOTime` | as in report | identical (diff of outputs empty) |

Unchanged between tag and master (so safe): casual matrix, `reconfigure` matrix bug, ISO parse grammar, `toISOTime`, `equals`, `plus/minus/negate/mapUnits/set`, getters, invalid handling.

## Missing items

(M-numbers; "both" = identical on master and tag.)

1. **M1 `toHuman` option pass-through is only half described** (both unless noted). The same `opts` object is spread into `Intl.NumberFormat` **and** `Intl.ListFormat` (`{type:"conjunction", style: opts.listStyle||"narrow", ...opts}`, duration.js:496-498). Consequences a port must copy or consciously drop:
   - `opts.style` and `opts.type` override ListFormat's style/type: `toHuman({style:"decimal"})` -> `RangeError: Value decimal out of range for Intl.ListFormat options property style`; `toHuman({type:"disjunction"})` on `{hours:5,minutes:6,seconds:7}` -> `5 hours, 6 minutes, or 7 seconds`.
   - `useGrouping:false` is the PolyNumberFormatter default: `{hours:1234567}.toHuman()` -> `1234567 hours`; `{useGrouping:true}` -> `1,234,567 hours`.
   - `PolyNumberFormatter` consumes `floor` and `padTo` from opts (locale.js:193-216): `{seconds:1.7}.toHuman({floor:true})` -> `1 second`; `{seconds:1,minutes:2}.toHuman({padTo:3})` -> `002 minutes, 001 second`.
   - `unit` cannot be overridden (`toHuman({unit:"day"})` on hours still prints hours); `signDisplay:"always"` -> `+5 hours, -3 minutes`; `notation:"compact"` -> `1.2M hours`.
   - Invalid `listStyle`/`unitDisplay` throw `RangeError` from Intl (not Luxon).
   - Intl default max 3 fraction digits and ICU decimal rounding: `{seconds:1234.5678}` -> `1234.568 seconds`, `{seconds:1.2345}` -> `1.235 seconds`, `{seconds:0.0004}` -> `0 seconds`.
   - `{hours:-0}` (kept as `-0` in `values`) -> `-0 hours`.
   - en-US en list defaults: 2 items narrow `1 hour, 2 minutes`; `long` -> `1 hour and 2 minutes` (two items: no comma); three items long -> `1 hour, 2 minutes, and 3 seconds`; `short` -> `1 hour, 2 minutes, & 3 seconds`; `unitDisplay:"narrow"` -> `1h, 2m, 3s`. Singular/plural: `1 year, 1 month, 1 week, 1 day, 1 hour, 1 minute, 1 second, 1 millisecond`; `{days:0}` -> `0 days`; `{hours:0.5}` -> `0.5 hours`.
   - Non-Latin numbering: `{hours:12}` with `numberingSystem:"arab"` -> `١٢ hours` (digits localised, unit words stay English because locale string is `en-US-u-nu-arab`).
2. **M2 `toMillis()` vs `valueOf()`** (both). Identical (`valueOf(){return this.toMillis()}`, duration.js:610-622) but the report never states the JS consequences a port may mirror via operator traits: `Duration.fromObject({hours:1}) < Duration.fromObject({minutes:61})` -> `true`; `+Duration.fromObject({hours:1}) + Duration.fromObject({hours:1})` -> `7200000`; template literal/`String()` use `toString()` (ISO): `` `${Duration.fromObject({hours:1})}` `` -> `"PT1H"`; `JSON.stringify` uses `toJSON` (ISO, or `null` when invalid). Invalid: `toMillis()`/`valueOf()` -> `NaN`. `toMillis()` ignores locale/accuracy but **does** use the matrix: with a 7-hour-day matrix `{days:1}.toMillis()` -> `25200000`. Also `toMillis` skips falsy values (`if (vals[unit])`), so a missing matrix row for an absent/zero unit never throws, whereas `{days:1},{matrix:{}}` -> `TypeError ... (reading 'milliseconds')`.
3. **M3 Invalid-state surface** (both). Missing from inventory: invalid getters return `NaN` for the 9 unit getters, `null` for `locale`/`numberingSystem`; `invalidReason`/`invalidExplanation` are `null` on valid durations and `explanation` is `null` when omitted (`Duration.invalid("r").invalidExplanation` -> `null`); `Duration.invalid()` with no reason throws `InvalidArgumentError: need to specify a reason the Duration is invalid`; with `Settings.throwOnInvalid = true`, `Duration.invalid`, `fromISO("bad")` and `fromISOTime("bad")` throw `InvalidDurationError: Invalid Duration: unparsable: the input "bad" can't be parsed as ISO 8601`; `Duration.invalid` accepts an `Invalid` instance as reason. `shiftTo("foo")`/`as("foo")`/`plus("x")`/`set({foo:1})` on an invalid duration do **not** throw (guard comes first) and return the invalid duration / `NaN`.
4. **M4 Accuracy/matrix constructor rules** (both). `conversionAccuracy` is accepted only as the exact string `"longterm"`; anything else, including `"Longterm"` or `"foo"`, silently becomes `"casual"` (duration.js:187,205): `Duration.fromObject({days:1},{conversionAccuracy:"Longterm"}).conversionAccuracy` -> `"casual"`. `opts.matrix` wins over accuracy for conversions but `conversionAccuracy` still reports `"longterm"` if both given. No matrix validation. The three tables (`casualMatrix`, `accurateMatrix`, `lowOrderMatrix`) and `daysInYearAccurate`/`daysInMonthAccurate` are exported from `src/duration.js` but not from `luxon.js`; the official custom-matrix test builds on `{...casualMatrix, months:{...}, weeks:{...}, days:{...}}` (test/duration/customMatrix.test.js), so a port's matrix type must be a full row set (tag: every unit that appears in a result needs its row).
5. **M5 `fromObject` coercion details** (both): `normalizeObject` uses plain `Number(v)` then rejects only boolean/`""`/non-finite. So `{hours:"0x10",minutes:"  ",seconds:[5]}` -> `{"hours":16,"minutes":0,"seconds":5}`; `{hours:[]}` -> `0`; `null`/`undefined` values are skipped (`{hours:null,minutes:undefined,seconds:1}` -> `{"seconds":1}`); `{hour:1,hours:2}` -> `{"hours":2}` (later key wins); unit keys are case-insensitive/singular (`{Hour:1,MINUTES:2}`); an array argument is accepted as an object (`Duration.fromObject([]).toObject()` -> `{}`); passing a Duration instance throws `InvalidUnitError: Invalid unit values`; `-0` is kept in `values` (`Object.is(Duration.fromObject({hours:-0}).values.hours,-0)`), only getters hide it (`values[u] || 0`), so `toHuman()` prints `-0 hours` while `toISO()` -> `PT0S`; `toFormat("h",{signMode:"all"})` -> `+0`.
6. **M6 `Duration.normalizeUnit` non-string input** (both): `Duration.normalizeUnit(5)` -> `TypeError: unit.toLowerCase is not a function`; `normalizeUnit(null)`/`undefined` -> `InvalidUnitError: Invalid unit null` / `undefined`; `"day "` (trailing space) throws; `as()` with no argument -> `InvalidUnitError: Invalid unit undefined`; `get("constructor")` throws but `get` of a valid-but-absent unit is `0`.
7. **M7 Key-order rules** (master, partly tag): `fromObject` keeps insertion order; `plus`/`minus` rebuild in canonical order (`{seconds:1}.plus({hours:1})` -> `{"hours":1,"seconds":1}`); `set` appends (`{minutes:1}.set({hours:2})` -> `{"minutes":1,"hours":2}`); `shiftTo`/`rescale`/`shiftToAll` output canonical order; this matters because `toFormat` treats the first key of the shifted duration as `largestUnit`.
8. **M8 `mapUnits` return coercion** (both): uses `asNumber` so `() => null` -> `{"hours":0}`, `() => "5"` -> `5`, `undefined`/`true`/`NaN`/`"hello?"` throw `InvalidArgumentError: Invalid unit value ...`. The report lists only "non-finite/boolean/empty string".
9. **M9 `toISO` rounding and sign details** (both): seconds+ms are combined as `roundTo(seconds + milliseconds/1000, 3)` with `Math.round` (ties toward +infinity, drops sign when result is -0): `{milliseconds:2.5}` -> `PT0.003S`, `{milliseconds:-2.5}` -> `PT-0.002S`, `{seconds:-0.0005}` -> `PT0S`, `{seconds:59.9996}` -> `PT60S` (no carry), `{hours:1,milliseconds:-1000}` -> `PT1H-1S`, `{months:3,quarters:-1}` -> `P0M`, `{years:1,months:-12}` -> `P1Y-12M`, `{quarters:1.5}` -> `P4.5M`. Zero-valued explicit keys vanish (`{years:0,months:0}` -> `PT0S`).
10. **M10 ISO duration parse details** (both): option plumbing (`fromISO(text,{locale,numberingSystem,conversionAccuracy,matrix})`, `fromISOTime` same); each numeric field is capped at 20 integer digits (`PT100000000000000000000S` is 21 digits -> invalid; `PT10000000000000000000.999S` OK); `+` signs rejected (`P+1Y`, `PT+1S`, `P--1Y` invalid); `,` fraction only for seconds (`PT1,5H`, `P1,5D` invalid; `PT1,5S` OK); `PT.5S`, `PT5.S` invalid; unit order is enforced (`P1M1Y`, `PT1M1H`, `P1D1W`, `P5D2W` invalid); `P1WT` -> `{"weeks":1}`; leading/trailing whitespace and `\n` invalid; Unicode minus invalid; non-string input is stringified (`Duration.fromISO(null)` -> invalid with explanation `the input "null" can't be parsed as ISO 8601`); the seconds fraction group itself accepts a minus sign, giving the odd `PT1.-5S` -> `{"seconds":1,"milliseconds":0}`; `fromISOTime` caps fraction at 30 digits (31 -> invalid), `-00:00` invalid, `24:00:00` -> `{"hours":24,"minutes":0,"seconds":0}`, `11:22:33.05` -> `milliseconds:50` (not 5), `T11:22:33.0` -> `milliseconds:0` present, `11:22:33,5` accepted.
11. **M11 `toFormat` number rendering and tokenizer corner cases** (both). Because `signDisplay` is always passed, `Formatter.num` never takes the `forceSimple`/`padStart` fast path (formatter.js:129-145, locale.js:200): every number goes through `Intl.NumberFormat` (also in en-US), so a dependency-free port must reproduce ICU: max 3 fraction digits, ICU half-expand on the shortest decimal representation (`{milliseconds:1.2345}.toFormat("S",{floor:false})` -> `1.235`, `{seconds:1.0005}` -> `1.001`), `minimumIntegerDigits` applies to the integer part (`{hours:1.5}.toFormat("hh",{floor:false})` -> `01.5`), numbering-system digits (`thai` -> `๐๑:๐๒`, `bn` locale -> `০১:০২`), negative padding `-05`. Tokenization: every maximal run of one letter is a token and any run whose first letter is in `SsmhdwMy` is a field, so `"hello"` -> `0ello` (`h` is a token), uppercase `D` is literal, whitespace/tabs literal, `round:false` has the same effect as `floor:false` (and `round:true`/`round:undefined` has no effect), unknown `signMode` values silently behave as `"negative"`, a format with no field tokens still calls `shiftTo()` with no units (master: normalizes; tag: no-op).
12. **M12 `shiftTo` argument handling** (both): unit arguments may be singular/any case and in any order, duplicates are harmless (`shiftTo("hours","hours")` -> `{"hours":2.5}`), result keys follow canonical order, `shiftTo` returns a new Duration carrying locale/accuracy/matrix.
13. **M13 `equals` argument handling** (both): `equals(null)`/`equals()` -> `TypeError: Cannot read properties of null (reading 'isValid')`; `equals({hours:1})` or a number -> `false`; locale compared as strings so `{locale:"en"}` vs `{locale:"en-US"}` -> `false`; `numberingSystem` compared (`null` vs `"latn"` -> `false`); `{quarters:1}` vs `{months:3}` -> `false`; both-invalid -> `false`.
14. **M14 `reconfigure` on an invalid Duration** (both): has no `isValid` guard, so `Duration.invalid("x","why").reconfigure({locale:"fr"})` is a **valid empty** duration (`isValid` true, `toObject()` `{}`, `toISO()` `PT0S`, `locale` `fr`, `invalidReason` `null`). Likewise `Duration.fromObject({hours:1}).plus(Duration.invalid("x"))` -> `TypeError: Cannot convert undefined or null to object`.
15. **M15 Docs error**: `docs/math.md:246` shows `Duration.fromISO('PY23', {conversionAccuracy:'longterm'})`, which is not valid ISO; it returns an invalid duration (`INVALID unparsable`). Not a behaviour to port, but do not copy that example into a port's docs/tests.

Not missing (checked): the `round` option is listed in the inventory (L221) and 4.9 step 1; `toMillis`/`valueOf` appear (L220); Intl pass-through is mentioned in L223 (only the details above are missing); inspect output (L225) is present.

## Corrections

**Verified OK on master** (re-run): every cell of the casual matrix table (all 36 `as()` conversions identical to the report); every longterm cell value as `as()` output except the float-noise cases below; all 12 `shiftTo` examples; all `as(...)` examples (including `{years:1}.as("weeks")` 52, longterm `{years:1}.as("days")` 365.2425 and `.as("weeks")` 52.1775, `{weeks:5}.as("months")` 1.25 - the report's last two examples without the word "casual" are casual); the normalize/rescale/shiftToAll/removeZeros examples; all `toISO`, `toISOTime`, `toFormat`, `toHuman` examples; all section 5.10 examples; 7.7 rows 2-11; the docs quote "quarter->weeks 13.04435" (docs/math.md:237, code `13.044375`).

### C0. Version (see section 0)
Quote: "Luxon **3.7.2** (latest 3.x as of this research, `moment/luxon` `master`, `src/luxon.js` exports `VERSION = "3.7.2"`)" and every section 4 algorithm statement. Correct statement: the described algorithms are `master@f427515` (2026-08-09, commit "Rewrite Duration#shiftTo and normalize..."), not the 3.7.2 release. Release behaviour is in the table in section 0. Evidence: `git -C .../a2/luxon log -1` -> `4262a38d... Version 3.7.2`; `diff -rq a2/luxon/src src/luxon/src` lists 10 differing files; CHANGELOG top entry is `# 3.7.2 (2025-07-09) - Fix ES6 packaging` and contains nothing about the rewrite.

### C1. The `reconfigure({conversionAccuracy})` matrix bug: CONFIRMED (both master and tag), but the report's explanation is incomplete
Quote: "`reconfigure({conversionAccuracy:"longterm"})` sets `conversionAccuracy` to "longterm" but **keeps the old matrix** ... = **365** in 3.7.2".

Verified. Cause: `clone()` always passes a matrix: `matrix: alts.matrix || dur.matrix` (master duration.js:134; tag :124), and the constructor lets any truthy `config.matrix` override the accuracy-selected table (`if (config.matrix) matrix = config.matrix`, duration.js:190-192). `reconfigure` (master :703-707) passes `{loc, matrix, conversionAccuracy}`, where `matrix` is `undefined`, so `dur.matrix` always wins. The accuracy-based table is only chosen when a Duration is created from scratch (`fromObject`, `fromMillis`, `fromISO`, `fromISOTime`, `diff`).
```js
const c = Duration.fromObject({years:1});
const lt = c.reconfigure({conversionAccuracy:"longterm"});
[lt.conversionAccuracy, lt.as("days"), lt.matrix === c.matrix]      // ["longterm", 365, true]
Duration.fromObject({years:1},{conversionAccuracy:"longterm"}).as("days")   // 365.2425
```
Additions the report lacks:
- The reverse direction is also broken: `Duration.fromObject({years:1},{conversionAccuracy:"longterm"}).reconfigure({conversionAccuracy:"casual"})` has `conversionAccuracy === "casual"` but `.as("days")` -> `365.2425` (longterm matrix retained).
- The property is therefore not a reliable indicator of behaviour; `equals()` ignores both.
- `reconfigure({matrix: m})` **does** switch the matrix: `reconfigure({matrix: casualCopy}).as("days")` on the broken longterm duration gives `365`; a 10-hour-day matrix gives `10`.
- Every other derived operation preserves the matrix correctly (checked: `negate`, `set`, `plus`, `mapUnits`, `rescale`, `shiftTo`, `fromISO(...,{conversionAccuracy:"longterm"})` all give `365.2425`).
- Workaround that works: `Duration.fromObject(d.toObject(), {conversionAccuracy:"longterm", locale:d.locale})`.
- The upstream docs (`docs/math.md:251-254`) promise "You can also create an accurate Duration out of an existing one ... These Durations will do their conversions differently." and `test/duration/reconfigure.test.js` only asserts the property, never a conversion. The test `Duration#normalize can convert all unit pairs` uses `reconfigure({conversionAccuracy:"longterm"})` and therefore silently tests the casual matrix twice.

Report row 7.7 #3 and quirk 6 are right; add the reverse case and the `matrix` escape hatch.

### C2. Longterm exact values (4.2 table and 4.3)
Quotes: "years ... Y·86400000 = 31556952000", "months ... M/7 = 4.348125", "longterm year = 31556952000" (4.3).
Correct: the longterm matrix entries are IEEE doubles computed as `daysInYearAccurate * 24 * 60 * 60 * 1000` etc. (duration.js:75-99), and are **not exact**:
```js
const L = Duration.fromObject({},{conversionAccuracy:"longterm"}).matrix;
JSON.stringify(L.years)    // {"quarters":4,"months":12,"weeks":52.1775,"days":365.2425,"hours":8765.82,"minutes":525949.2,"seconds":31556951.999999996,"milliseconds":31556951999.999996}
JSON.stringify(L.quarters) // {"months":3,"weeks":13.044375,"days":91.310625,"hours":2191.455,"minutes":131487.3,"seconds":7889237.999999999,"milliseconds":7889237999.999999}
JSON.stringify(L.months)   // {"weeks":4.3481250000000005,"days":30.436875,"hours":730.485,"minutes":43829.1,"seconds":2629746,"milliseconds":2629746000}
Duration.fromObject({years:1},{conversionAccuracy:"longterm"}).toMillis()   // 31556951999.999996   (report: 31556952000)
Duration.fromObject({quarters:1},{conversionAccuracy:"longterm"}).toMillis() // 7889237999.999999
Duration.fromObject({years:400},{conversionAccuracy:"longterm"}).toMillis()  // 12622780799999.998
```
Master `as()` snaps near-integers via `snapFloatingPoint` (so `{years:1}.as("milliseconds")` -> `31556952000`, `.as("seconds")` -> `31556952`); the tag does not (`31556951999.999996`). `{months:1}.as("weeks")` longterm -> master `4.3481250000000005`, tag `4.348125000000001`. A Rust port must evaluate the matrix with the same f64 expression order (`days * 24 * 60 * 60 * 1000`, not a decimal constant) to reproduce these bits. The casual table needs no change (all integers; exact).

### C3. toISO exponent handling (4.7, quirk 8)
Quote: "`num(v) = String(v)` unless it contains "e", then `v.toFixed(20)` with trailing zeros/point stripped" and "`{seconds:1e21}` → `PT1e+21S` (toFixed returns exponent form ≥1e21)".
The description is faithful to master's source (duration.js:164-167: `value.toFixed(20).replace(/\.?0+$/, "")`) but the example hides two real defects: the strip regex also eats zeros of the exponent, and values below 1e-20 or with more than 20 decimals lose everything.
```js
Duration.fromObject({years:1e30}).toISO()     // "P1e+3Y"      (value silently becomes 1000)
Duration.fromObject({seconds:1e100}).toISO()  // "PT1e+1S"
Duration.fromISO("P1e+3Y").isValid            // false
Duration.fromObject({years:1e-21}).toISO()    // "P0Y"
Duration.fromObject({hours:1e-30}).toISO()    // "PT0H"
Duration.fromObject({years:1.23456789e-15}).toISO() // "P0.00000000000000123457Y"
Duration.fromObject({years:1e21}).toISO()     // "P1e+21Y"   (correct only because no trailing zero)
```
Tag: plain `String(v)`: `P1e-7Y`, `P1e+30Y`, `PT2.7777777777777776e-7H`. A port should decide: replicate master quirks or emit non-exponent decimals (the intended behaviour). Report example `{seconds:1e-7}` -> `PT0S` is correct on both (the seconds path goes through `roundTo(...,3)` first).

### C4. toHuman quarter handling (4.10)
Quote: "`if unit == "months" and values.quarters: val = (val ?? 0) + quarters*3`".
Master code (duration.js:476-489): `val + val2 * this.matrix[convertUnit][unit]` i.e. `quarters * matrix.quarters.months`, not a literal 3 (the same for casual and longterm, different for a custom matrix): `Duration.fromObject({quarters:2},{matrix:{quarters:{months:4}}}).toHuman()` -> `"8 months"`. (`toISO` does use a literal `3`: `months + quarters*3`.) Further master behaviour not in the report: the fold applies only if `values.quarters` is truthy; the zero check happens after folding, so `{quarters:1,months:-3}` -> `"0 months"` with showZeros and `""` with `showZeros:false`; fractional quarters fold (`{quarters:0.5}` -> `1.5 months`); `{quarters:0}` alone prints nothing (months undefined, quarters skipped). Tag: throws `RangeError ... 'quarter'` (C0).

### C5. Invalid-duration statement (4.6)
Quote: "`Duration.invalid(...)`: ... operations return the same invalid duration."
Not true for `reconfigure` (no guard) - see M14: `Duration.invalid("x").reconfigure({locale:"fr"}).isValid` -> `true` with `toObject()` `{}`. All other operations (`plus`, `minus`, `negate`, `mapUnits`, `set`, `shiftTo`, `shiftToAll`, `normalize`, `rescale`, `removeZeros`) do return `this`. Evidence: reconfigure source duration.js:703-707 (no `isValid` test, `clone` rebuilds with `{...dur.values}` = `{}`).

### C6. Duration.normalizeUnit error type (2.2, L186)
Quote: "Anything else (incl. empty) throws `InvalidUnitError`."
Non-string truthy input throws `TypeError` instead because of `unit.toLowerCase()` (duration.js:385): `Duration.normalizeUnit(5)` -> `TypeError: unit.toLowerCase is not a function`; object keys are always strings, so `fromObject({5:1})` gives `InvalidUnitError: Invalid unit 5`. `null`/`undefined`/`""` -> `InvalidUnitError`. Matters for a typed port only in so far as the error enum has no type-error variant.

### C7. `fromObject` / `fromDurationLike` (L177, L182, 4.6)
Quote: "`Duration.fromDurationLike(x)` (number → ms, Duration → itself, object → fromObject, else throw)" and "obj must be a non-null object".
Details: `fromDurationLike(null)` takes the object branch (`typeof null === "object"`), so the error is `Duration.fromObject: argument expected to be an object, got null`, not "Unknown duration argument"; `fromDurationLike(undefined)` -> `Unknown duration argument undefined of type undefined`; `fromDurationLike(true)` -> `Unknown duration argument true of type boolean`; `NaN`/`Infinity` -> `InvalidArgumentError: Invalid unit value NaN` (via `fromMillis`/`asNumber`); arrays pass `fromObject`. `fromDurationLike("PT1H")` -> `Unknown duration argument PT1H of type string` (row 6 correct).

### C8. Quirk 10 and the "mixed sign" narrative (4.4, 4.5, quirk 10)
Correct for master (all verified), wrong for the tag (C0). Add: mixed signs are produced only when a fractional opposite-sign remainder smaller than one unit remains; `{hours:1,seconds:-1}.shiftTo("hours","minutes")` (master) -> `{"hours":1,"minutes":-0.016666666666666666}`; `{hours:-1,minutes:30}.normalize()` -> `{"hours":0,"minutes":-30}`; `{months:1,days:-32}.normalize()` -> `{"months":0,"days":-2}`.

### C9. 5.10 negation rules, combined case
Quote: "Leading `-` negates every **non-zero** component; per-component `-` also allowed ... Negative seconds sign propagates to the ms part".
Each rule is right alone, but they are applied independently, so the combination yields a **mixed-sign result**:
```js
Duration.fromISO("-PT-1.5S").toObject()   // {"seconds":1,"milliseconds":-500}
Duration.fromISO("-P-1W1DT13H-23M34S").toObject() // {"weeks":1,"days":-1,"hours":-13,"minutes":23,"seconds":-34}
```
(`-` flips the seconds to +1 but the ms digits still see `negativeSeconds === true` and are negated, regexParser.js `extractISODuration`.) Also the "`-0` seconds forces negation" rule only turns `-0` into `+0` (`Duration.fromISO("PT-0S").values.seconds` is `0`, `Object.is(...,-0)` false); `-P0D` -> `{"days":0}`. The quoted seconds regex group `(?:[.,](-?\d{1,20}))` allows a minus in the fraction (`PT1.-5S`, see M10); report's regex copy matches the source byte for byte.

### C10. Minor wording
- 1.9 L177 "throws on non-object": arrays are accepted (M5).
- 2.3 "`{hours:"2"}` is accepted as 2": also accepts `"0x10"`, `"1e3"` (1000), `"  "` (0) and `[5]` (M5).
- 4.6 `mapUnits`: `null` return becomes 0 (M8).
- 4.1 "operations that rebuild values use canonical order": `set` and `mapUnits`/`negate`/`removeZeros` keep insertion order; only `plus`/`minus`, `shiftTo` family use canonical order (M7).
- 4.9 step 4 says `collapsed.toMillis() < 0`; code is `collapsed < 0` (`valueOf`), equivalent.
- 7.7 row 1: with my fixed date (2020-01-01 UTC + 50000 years) the year difference is 34 (`[52020, 51986]`), docs say 33 from "now"; "~33" is fine.

## Extra edge cases

"expected" is the master output (what the report documents) unless a `tag:` note is given. All verified by running. `D` = `Duration`; `L` = `{conversionAccuracy:"longterm"}`; `biz` = `{...casualMatrix, months:{weeks:4,days:22,hours:154,minutes:9240,seconds:554400,milliseconds:554400000}, weeks:{days:5,hours:35,minutes:2100,seconds:126000,milliseconds:126000000}, days:{hours:7,minutes:420,seconds:25200,milliseconds:25200000}}` (from test/duration/customMatrix.test.js, `casualMatrix` imported from `src/duration.js`).

| area | expression | expected |
|---|---|---|
| Duration | `D.fromObject({years:1}).reconfigure({conversionAccuracy:"longterm"}).as("days")` | `365` (tag: same) |
| Duration | `D.fromObject({years:1},L).reconfigure({conversionAccuracy:"casual"}).as("days")` | `365.2425` (property says "casual", matrix stays longterm; tag: same) |
| Duration | `D.fromObject({years:1},L).toMillis()` | `31556951999.999996` (tag: same) |
| Duration | `D.fromObject({years:1},L).as("milliseconds")` | `31556952000` (tag: `31556951999.999996`) |
| Duration | `D.fromObject({minutes:1,seconds:-0.5}).normalize().toObject()` | `{"minutes":1,"seconds":-0.5}` (tag: `{"minutes":0,"seconds":59.5}`) |
| Duration | `D.fromObject({hours:1,seconds:-1}).shiftTo("hours","minutes").toObject()` | `{"hours":1,"minutes":-0.016666666666666666}` (tag: `{"hours":0,"minutes":59.983333333333334}`) |
| Duration | `D.fromObject({hours:-1,minutes:30}).normalize().toObject()` | `{"hours":0,"minutes":-30}` (tag: same) |
| Duration | `D.fromObject({weeks:5}).shiftTo("months","days").toObject()` | `{"months":1,"days":7}` (casual 4 weeks = 1 month; tag: `{"months":1,"days":5}`) |
| Duration | `D.fromObject({hours:1.17}).toFormat("h:mm:ss")` | `"1:10:11"` (float 11.999999999999744 floored; `{floor:false}` gives `"1:10:12"`; tag: `"1:10:12"`) |
| Duration | `D.fromObject({days:400}).toFormat("y M d")` | `"1 1 5"` (tag: `"1 1 10"`) |
| Duration | `D.fromMillis(365*86400000).shiftTo("years","months","days").toObject()` | `{"years":1,"months":0,"days":0}` (tag: `{"years":1,"months":0,"days":5}`) |
| Duration | `D.fromObject({days:1.1}).shiftTo("days","hours").toObject()` | `{"days":1,"hours":2.400000000000002}` (tag: `2.4000000000000004`) |
| Duration | `D.fromObject({months:14}).shiftTo("years","quarters","months").toObject()` | `{"years":1,"quarters":0,"months":2}` (tag: same) |
| Duration | `D.fromISO("-PT-1.5S").toObject()` | `{"seconds":1,"milliseconds":-500}` (mixed signs) |
| Duration | `D.fromISO("PT1.-5S").toObject()` | `{"seconds":1,"milliseconds":0}` |
| Duration | `[D.fromISO("PT1,5H").isValid, D.fromISO("PT1,5S").toObject()]` | `[false, {"seconds":1,"milliseconds":500}]` |
| Duration | `D.fromISO("P1WT").toObject()` and `D.fromISO("P").toObject()` | `{"weeks":1}` and `{}` |
| Duration | `D.fromISO("PT100000000000000000000S").isValid` | `false` (21 digits; 20 digits `PT10000000000000000000.999S` -> `{"seconds":10000000000000000000,"milliseconds":999}`) |
| Duration | `D.fromISO(D.fromObject({seconds:1,milliseconds:-500}).toISO()).toObject()` | `{"seconds":0,"milliseconds":500}` (toISO is `"PT0.5S"`; sign structure not round-tripped) |
| Duration | `D.fromObject({milliseconds:2.5}).toISO()` and `D.fromObject({seconds:-0.0005}).toISO()` | `"PT0.003S"` and `"PT0S"` |
| Duration | `D.fromObject({quarters:1,months:1}).toISO()` then `D.fromISO("P4M").toObject()` | `"P4M"` then `{"months":4}` |
| Duration | `D.fromObject({years:1e30}).toISO()` | `"P1e+3Y"` (tag: `"P1e+30Y"`) |
| Duration | `D.fromObject({years:1e-21}).toISO()` | `"P0Y"` (tag: `"P1e-21Y"`) |
| Duration | `D.fromObject({milliseconds:-1500}).toFormat("s.SSS")` | `"-1.-500"` (each unit signed independently; `negativeLargestOnly` gives `"-1.500"`) |
| Duration | `D.fromObject({minutes:-90}).toFormat("hh:mm")` | `"-01:-30"` (`{signMode:"negativeLargestOnly"}` -> `"-01:30"`) |
| Duration | `D.fromObject({seconds:-0.5}).toFormat("s")` | `"-1"` (floor away from zero; `{floor:false}` -> `"-0.5"`) |
| Duration | `D.fromObject({milliseconds:1.2345}).toFormat("S",{floor:false})` | `"1.235"` (ICU decimal rounding; f64 1.2345 is below the tie) |
| Duration | `D.fromObject({seconds:5}).toFormat("hello")` | `"0ello"` (`h` is a token, rest literal) |
| Duration | `D.fromObject({hours:-0}).toHuman()` | `"-0 hours"` (while `.toISO()` is `"PT0S"` and `.hours` is `0`) |
| Duration | `D.fromObject({quarters:1,months:-3}).toHuman()` | `"0 months"` (`showZeros:false` -> `""`; tag: throws `RangeError: Invalid unit argument for Intl.NumberFormat() 'quarter'`) |
| Duration | `D.fromObject({hours:1,minutes:2,seconds:3}).toHuman({listStyle:"long"})` | `"1 hour, 2 minutes, and 3 seconds"` (two items long: `"1 hour and 2 minutes"`; default narrow: `"1 hour, 2 minutes"`) |
| Duration | `D.fromObject({hours:1234567}).toHuman()` | `"1234567 hours"` (no grouping; `{seconds:1234.5678}` -> `"1234.568 seconds"`) |
| Duration | `D.fromObject({weeks:1.5},{matrix:biz}).shiftTo("days","hours","minutes").toObject()` | `{"days":7,"hours":3,"minutes":30}` (tag: same) |
| Duration | `D.fromObject({hours:1},{locale:"en"}).equals(D.fromObject({hours:1},{locale:"en-US"}))` | `false` |
| Duration | `D.fromObject({hours:"0x10",minutes:"  ",seconds:[5]}).toObject()` | `{"hours":16,"minutes":0,"seconds":5}` |
| Duration | `D.fromObject({days:1},{conversionAccuracy:"Longterm"}).conversionAccuracy` | `"casual"` |
| Duration | `D.invalid("x","why").reconfigure({locale:"fr"}).isValid` | `true` (empty valid duration, `toISO()` `"PT0S"`) |

Also verified but omitted from the table for length: `D.fromObject({hours:1}).mapUnits(()=>null).toObject()` -> `{"hours":0}`; `D.normalizeUnit(5)` -> `TypeError: unit.toLowerCase is not a function`; `D.fromObject({hours:1}).equals(null)` -> `TypeError: Cannot read properties of null (reading 'isValid')`; `D.fromObject({hours:1}).plus(D.invalid("x"))` -> `TypeError: Cannot convert undefined or null to object`; `D.fromObject({hours:1}).as()` -> `InvalidUnitError: Invalid unit undefined`; `D.fromISOTime("24:00:00").toObject()` -> `{"hours":24,"minutes":0,"seconds":0}`; `D.fromISOTime("11:22:33.05").toObject()` -> `{"hours":11,"minutes":22,"seconds":33,"milliseconds":50}`; `D.fromObject({hours:23,minutes:59,seconds:59,milliseconds:999}).toISOTime()` -> `"23:59:59.999"`; `D.fromObject({hours:24}).toISOTime()` -> `null`; `D.fromObject({seconds:1}).plus({hours:1}).toObject()` -> `{"hours":1,"seconds":1}`; `D.fromObject({minutes:1}).set({hours:2}).toObject()` -> `{"minutes":1,"hours":2}`.
