# Area 6 audit: validity model, math and edge cases (Luxon 3.7.2)

Method: source at `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/src/luxon` (`src/luxon.js` has `VERSION = "3.7.2"`). Node `/opt/node22/bin/node`, `TZ=America/New_York`, scripts in `.../scratchpad/a6/` (`t1..t16.mjs`, `edge.mjs`; final run of the edge table is saved as `edge.out`). Where "now" matters it was pinned with `Settings.now`: **now=Jul** = `Date.UTC(2020,6,15,12,34,56,789)` (2020-07-15T12:34:56.789Z) unless a row says **now=Jan** = `Date.UTC(2020,0,15,12,0,0,0)`.

Re-run results: every row of the §3.8 diff table and of tables §7.1, §7.2, §7.3, §7.4 reproduces exactly (both with now in winter and in summer for §7.2). The §3.4 fill-rule examples, the §3.5 set examples, the §3.6 plus examples, the §3.7 startOf/endOf and locale-week examples, and the §3.10 ISO/local week examples also reproduce. The `fixOffset` transcription in §3.2 matches `src/datetime.js:105-128` line for line (guess `o`, `o2`, `o3`, the `min/max` hole branch). The only deviations are in the Corrections section below.

## Missing items

### M1. Every distinct `invalidReason` Luxon can produce
"ran" = observed in a Node run; "src" = read from source only.

| reason | explanation | produced by | status |
|---|---|---|---|
| `unsupported zone` | `the zone "<name>" is not supported` | any creator or `setZone` with a bad zone (`datetime.js:58`); also the constructor path (`fromMillis(0,{zone:"bogus"})`, `fromSeconds`) | ran |
| `unparsable` | `the input "<text>" can't be parsed as <fmt>` with fmt = `ISO 8601`, `RFC 2822`, `HTTP`, `SQL`, or `format <fmt-string>` (`datetime.js:204`) | `fromISO/fromRFC2822/fromHTTP/fromSQL/fromFormat/fromFormatParser` when nothing matched | ran (all five) |
| `invalid input` | **`undefined`** when produced by the DateTime constructor (`datetime.js:559`, `:579`): NaN ts, or ts+offset outside +-8.64e15 ms; **`null`** when produced by `DateTime.invalid("invalid input")` (`fromJSDate` bad date, `datetime.js:705`) | arithmetic overflow, `set`, `startOf/endOf`, `utc/local` out of range, `fromMillis(NaN)`, `fromSeconds` out of range | ran |
| `Timestamp out of range` | `null` | `fromMillis` when `abs(ms) > 8.64e15` incl. +-Infinity (`datetime.js:736`); NaN is NOT caught here (becomes `invalid input`) | ran |
| `unit out of range` | `you specified <v> (of type <typeof v>) as a <unit>, which is invalid` (units `year, month, day, ordinal, weekYear, week, weekday, hour, minute, second, millisecond`) | `conversions.js` validators | ran |
| `mismatched weekday` | `you can't specify both a weekday of <w> and a date of <toISO>` | `fromObject` with weekday + Gregorian fields | ran |
| `missing Intl.DateTimeFormat.formatToParts support` | `null` | `fromFormat` when a macro token cannot be expanded (`tokenParser.js:9,194`) | src |
| `the 12-hour value "<h>" is not in the [1, 12] range` | `null` (the reason text itself carries the data) | `fromFormat` with `h` + `a` (`tokenParser.js:377`) | ran |
| any user string | optional | `DateTime.invalid(reason, explanation)` | ran |

Duration reasons: `unparsable` (`the input "<text>" can't be parsed as ISO 8601`, from `fromISO` and `fromISOTime`), `created by diffing an invalid DateTime` (explanation `null`, from `DateTime#diff`/`diffNow`), and, from `Interval#toDuration` on an invalid interval, the interval's reason with **no explanation** (`Duration.invalid(this.invalidReason)`, `interval.js:679`; ran: `end before start`, `null`).
Interval reasons: `missing or invalid start` (null), `missing or invalid end` (null), `end before start` (`The end of an interval must be after its start, but you had start=<iso> and end=<iso>`), `unparsable` (ISO 8601). All ran. The string `ISO 8601 Interval end` is passed as the "format" in an inner `parseDataToDateTime` call (`interval.js:156`) but that inner invalid DateTime is never exposed (src only).
The report mentions only some of these (the missing ones: `missing or invalid start/end`, `missing Intl.DateTimeFormat.formatToParts support`, the SQL/HTTP/RFC format names in `unparsable`, and the `undefined` vs `null` explanation distinction).

### M2. Error messages absent from inventory 1.18 / the report
- `InvalidArgumentError`: `fromSeconds requires a numerical input`; `fromFormat requires an input string and a format`; `fromFormatParser requires an input string and a format parser`; `fromFormatParser called with a locale of <l>, but the format parser was created for <l2>` (the last one is in §7.5 row 26 but the first three are not); `min requires all arguments be DateTimes` / `max requires ...`; `need to specify a reason the Duration is invalid` and `...the Interval is invalid` (only the DateTime variant is listed).
- `ZoneIsAbstractError` message is `Zone is an abstract class` (src only).
- Non-Luxon `RangeError`s: `Value rounding <x> is out of range` (util.js:178) and `Value format <x> is out of range for property format` (util.js:330). Only the first is hinted at (§3.11).
- `InvalidUnitError` for a missing unit prints `Invalid unit undefined` (ran: `startOf()`, `endOf()`, `diff(x, [])`).

### M3. Behaviour rules not in 1.23 (all verified, see edge-case tables)
1. **`throwOnInvalid` is not applied to every invalid** (see Correction C1).
2. **Intermediate overflow invalidates**: `plus` and `set` call `objToLocalTS` on the *calendar part first*; if that intermediate local time is outside +-8.64e15 ms the DateTime is invalid even when the final result (after adding exact ms) would be in range (`utc(275760,9,12).plus({days:2,hours:-24})` is invalid). A Rust port using wide integers would silently differ.
3. **`endOf(unit)` is `plus({unit:1}).startOf().minus(1)`, so `endOf` fails near the limits**: `fromMillis(8.64e15,{zone:"utc"}).endOf("day")` is invalid, and `.endOf("month")`, `.endOf("year")` too. `startOf("month")` at the same instant is valid.
4. **Valid ts is not enough**: a DateTime is valid only if ts and ts+offset are both within +-8.64e15 (Correction C2).
5. **`ts` may be fractional**: `fromMillis(-1.5)` keeps `toMillis() == -1.5` while fields show `...59.999` (Correction C5).
6. **Key-precedence rules in `set` and `fromObject`** (no error, silently dropped fields): in `set`, any of `weekYear/weekNumber/weekday` makes year/month/day/ordinal keys ignored (`set({year:2018, weekday:1})` on 2017-05-25 gives 2017-05-22); an `ordinal` key makes month/day an error but year is kept. Conflict checks use truthiness of `weekYear || weekNumber`, so `weekNumber:0` and `weekYear:0` bypass the conflict error. In `fromObject`, `weekday:0` together with Gregorian fields skips the weekday validation (`normalized.weekday && ...` is falsy), while `weekday:8` and the string `"4"` report `mismatched weekday`.
7. **Numeric coercion (`asNumber`)** for every object-style API: strings go through `Number()`, so `"5"` works, `" "` becomes 0 (`fromObject({year:" "})` is year 0000), `""`, booleans, NaN and +-Infinity throw `InvalidArgumentError: Invalid unit value <v>`, `null`/`undefined` values are skipped (as if absent).
8. **`set` with fractional or out-of-range month** (see edge cases): the clamp uses `daysInMonth` on the un-normalised month, so `set({month:14})` on Jan 31 clamps to Feb 28 of the next year, and a fractional month with no `day` gives an invalid DateTime (the clamp computes NaN) instead of truncating.
9. **`plus` argument edge cases**: `plus(Duration.invalid(...))` throws `InvalidArgumentError: Invalid unit value NaN` (not an invalid DateTime); `plus({months:NaN})` throws the same; a number argument is milliseconds; `plus("x")` throws `Unknown duration argument x of type string`.
10. **`diff` edge cases**: `diff(x, [])` throws `InvalidUnitError: Invalid unit undefined`; a calendar unit diff across the whole representable range throws `InvalidArgumentError: Invalid unit value NaN` (the inner `plus` goes invalid, NaN reaches `Duration.fromObject`); duplicate units are collapsed (`["months","months"]` gives `{months:2}`); invalid receivers short-circuit before unit validation (`invalid.diff(x,"fortnight")` is an invalid Duration, no throw), but `valid.diff(invalid,"fortnight")` also returns invalid without throwing.
11. **Invalid-DateTime short-circuits skip argument validation**: `invalid.startOf("fortnight")`, `invalid.endOf("fortnight")`, `invalid.plus("junk")`, `invalid.set({blorp:1})`, `invalid.set({year:2017, weekNumber:3})` all return the invalid object without throwing; the same calls on a valid DateTime throw.
12. **`hasSame` uses `this`'s locale and zone semantics asymmetrically**: with `useLocaleWeeks` only the receiver's week settings count (`en-US.hasSame(de-DE) == true`, reverse `false`); and `a.hasSame(a.setZone("Asia/Tokyo"), "day")` can be `false` for the very same instant because `a`'s wall clock is re-anchored in the other zone.
13. **`wasHole` is sticky through the calendar part of `plus`**: `fromISO("2017-03-11T02:30",NY).plus({days:1,minutes:-30})` is `2017-03-12T03:00:00.000-04:00` with `wasHole == true` even though 03:00 is not a hole time (the flag comes from the calendar step; ran).
14. **`getPossibleOffsets` works for overlaps longer than 1 h and for 30-minute DST** (Antarctica/Troll 2 h: `[120, 0]`; Lord Howe 30 min: `[+11:00, +10:30]`); it compares only h/m/s/ms of the two candidates, not the date.
15. `fromFormatParser` also passes `specificOffset` (the report says only `fromFormat`); with both `z` and `Z` tokens the zone is the IANA zone and `Z` only acts as the overlap hint (`tokenParser.js:355-366`).
16. `DateTime.min/max` with invalid members (Correction C6).

## Corrections

**C1. `throwOnInvalid` scope** (report line 515, inventory L418: "`Settings.throwOnInvalid` converts invalid creation into exceptions"; also §7.1 #21).
Imprecise. It only throws when the invalid object is created through `DateTime.invalid()` (`datetime.js:1051-1062`). DateTimes made directly by the constructor (`datetime.js:556-581`) are never thrown, so these return invalid objects even with `throwOnInvalid = true`: results of `plus/minus/set/startOf/endOf` that overflow, `DateTime.local/utc` out of range (quickDT does not call `DateTime.invalid` for `invalid input`), `fromMillis(0,{zone:"bogus"})`, `fromSeconds` out of range. Evidence (now=Jul, `Settings.throwOnInvalid=true` inside the expression):
- `DateTime.utc(2017).plus({years:1e9})` -> `INVALID reason="invalid input" explanation=undefined` (no throw)
- `DateTime.fromObject({year:275761},U)` -> `THROWS InvalidDateTimeError: Invalid DateTime: invalid input`
- `DateTime.fromMillis(0,{zone:"bogus"})` -> invalid `unsupported zone`, no throw; `DateTime.fromMillis(9e15)` -> throws `Invalid DateTime: Timestamp out of range`; `DateTime.utc(275760,9,14)` -> invalid `invalid input`, no throw; `DateTime.utc(2017).setZone("bogus")` -> throws.
A port wanting parity must replicate the split or document the deviation.

**C2. Range validity depends on ts+offset** (report line 894, §3.12): "A non-UTC zone can make a valid ts render as local fields just outside (e.g. NY at 8.64e15 -> `+275760-09-12T20:00:00.000-04:00`, valid)."
Wrong direction and incomplete. NY at +8.64e15 is *inside* the range (local time is earlier). The constructor (`datetime.js:575-581`) marks the DateTime **invalid** (`invalid input`, explanation `undefined`) whenever `new Date(ts + offset*60000)` is NaN, so a ts within +-8.64e15 can still be invalid:
- `DateTime.fromMillis(8.64e15,T)` (Asia/Tokyo) -> `INVALID reason="invalid input" explanation=undefined`
- `DateTime.fromMillis(8.64e15-9*3600e3,T)` -> `+275760-09-13T00:00:00.000+09:00` (valid); `...+1` ms -> invalid (ran, t13)
- `DateTime.fromMillis(-8.64e15,NY)` and `{zone:"UTC-5"}` -> invalid; `{zone:"Asia/Tokyo"}` at the minimum is valid (`-271821-04-20T09:18:59.000+09:18`, LMT).
- `fromMillis(8.64e15,{zone:"UTC+5"})` invalid, `8.64e15-5*3600e3` valid.
So the rule is: valid iff `abs(ts) <= 8.64e15` (only `fromMillis` pre-checks this) **and** `abs(ts + offset*60000) <= 8.64e15`.

**C3. diff: `highWater != cursor`** (report lines 755-756, §3.8 pseudo-code: "`if highWater != cursor:    // object identity in JS; effectively "if a high unit was processed"`").
The gloss is wrong. In `src/impl/diff.js:81` the test is `highWater !== cursor` on DateTime objects, i.e. reference identity. `highWater` and `cursor` are the same object exactly when the last high-order step took the non-overshoot branch (`cursor = highWater`) *and* `highWater < later` was false, i.e. the last high-order step landed exactly on `later` (no remainder). That is the only case where the fractional step is skipped. A "high unit was processed" is true in almost every call. A port that compares by value, or always adds the fraction, hits `0 / 0 = NaN`. Proof: a copy of `diff.js` with `if (true)` instead of the identity test (script `t14.mjs`, `a`=2017-01-01, `b`=2017-01-03 UTC):
- original: identical instants `["days"]` -> `{"days":0}`; exact 2 days -> `{"days":2}`; 2d12h -> `{"days":2.5}`
- no identity guard: `THROWS InvalidArgumentError: Invalid unit value NaN` (from `Duration.fromObject({days:NaN})`).
Rust equivalent: skip the fraction when `remaining_ms == 0` (equivalently when highWater was never recomputed). The rest of the §3.8 pseudo-code (highWater always rebuilt from the original `earlier` with all results so far, double backtrack, `dayDiff`, weeks truncation) matches the source.

**C4. `set()` "no range validation"** (report line 664 and §9 quirk 1, line 1613: "`set()` does not validate ranges; overflow rolls over ... Only creation APIs validate").
Substantially right (all quoted examples reproduce), but too absolute:
- values go through `asNumber`, so non-numeric input still throws: `set({hour:"abc"})` -> `InvalidArgumentError: Invalid unit value abc`; `set({hour:Infinity})` and `set({hour:""})` throw likewise.
- the result can be an invalid DateTime: `DateTime.utc(2017,5,25).set({year:275760,month:9,day:13,hour:1})` -> invalid `invalid input`; `set({year:1e9})` too.
- a fractional `month` with no `day` is **not** truncated: `DateTime.utc(2017,1,31).set({month:1.5})` -> `INVALID reason="invalid input"` (the clamp `Math.min(daysInMonth(2017,1.5), 31)` is NaN). With `day` given it truncates: `DateTime.utc(2017,5,25).set({month:0.5,day:10})` -> `2017-01-10T00:00:00.000Z`. Fractional `day` truncates (as reported).
- the clamp also applies to out-of-range months: `DateTime.utc(2017,1,31).set({month:14})` -> `2018-02-28T00:00:00.000Z` (not Mar 3).
- `set({ordinal:400})` rolls (`2018-02-04`), `set({weekNumber:60})` rolls (`2018-02-22`), `set({weekday:0})` -> `2017-05-21`, `set({weekday:8})` -> `2017-05-29` (all ran, base 2017-05-25 NY).

**C5. `ts` is an f64 integer** (report line 33, §0.2: "`ts` | epoch ms (f64 integer)").
`fromMillis` and `fromSeconds` store the number as given. Ran: `DateTime.fromMillis(-1.5,U)` -> `["1969-12-31T23:59:59.999Z", -1.5, 999]` (ISO, `toMillis()`, `millisecond`); `DateTime.fromSeconds(1.0005,U).toMillis()` -> `1000.5`; `DateTime.fromMillis(1.5,U).toMillis()` -> `1.5`. Fields use truncation toward zero (`new Date(ts)` TimeClip) while `valueOf`, `toMillis`, `equals`, comparisons and `diff` use the fractional value. A Rust port should either keep f64 or document truncating at construction.

**C6. `DateTime.min/max` with invalid members** (report line 901: "result for `min(valid, invalid)` is not meaningful; observed `undefined`-ish/null in JSON; treat as unspecified").
It is deterministic. `bestBy` (`util.js:65-79`) keeps `best` only if `compare(best, next) === best`; with a NaN `valueOf` that is false, so `next` always replaces `best` when either side is NaN. Ran: `min(a, inv)` -> the invalid DateTime; `min(inv, a)` -> `a`; `max(a, inv)` -> invalid; `max(inv, a)` -> `a`; `min(a, inv, b)` -> `b`; `max(a, b, inv)` -> invalid. Rule: an invalid argument survives only if it is last, otherwise it is dropped by the next element.

**C7. Invalid-DateTime getter table** (report line 1436, §7.1 #24: "`year`/`month`/`offset`... NaN").
`daysInMonth` is `undefined` on an invalid DateTime (`datetime.js:1504` has no validity guard; `DateTime.invalid("x").daysInMonth` -> `undefined`), unlike `daysInYear` (NaN). Also `invalidExplanation` is `undefined` (not `null`) for constructor-made invalids (M1).

**C8. Minor, §3.2 table row for `fromObject` (report line 613)**: "(only fromFormat passes it, from a `Z` token)": `fromFormatParser` passes it as well (`datetime.js:2437-2444`). Behaviour is the same.

Checked and correct, no change needed: the `fixOffset` transcription (§3.2); the table of offset guesses (verified with now pinned Jan and Jul, `resetCache` semantics read in `datetime.js:1097-1100`); the fractional-unit rule in `plus` (§3.6): integer part by calendar math, fraction of years/quarters/months/weeks/days converted with the casual matrix and added as exact ms after `fixOffset`, hours..ms taken whole, `Duration` with `conversionAccuracy:"longterm"` still uses casual for this step (ran: `plus(Duration.fromObject({years:0.5},{conversionAccuracy:"longterm"}))` on 2017-01-01 NY -> `2017-07-02T13:00:00.000-04:00`, same as plain `{years:0.5}`); the day clamp before adding days; the diff `highWater/cursor/double-backtrack` pseudo-code apart from C3; weeks/`dayDiff` formulas; `hasSame` formula; `isInDST`; `getPossibleOffsets` transcription; ISO and local week arithmetic; validators and their order; `endOf = plus(1 unit).startOf().minus(1)`.

## Extra edge cases

Legend: `NY={zone:"America/New_York"}`, `U={zone:"utc"}`, `T={zone:"Asia/Tokyo"}`, `LH={zone:"Australia/Lord_Howe"}`; `DateTime.utc(...)` etc. as in Luxon; "now=Jul/Jan" as defined above; `TZ=America/New_York`; output is exactly what the script printed (strings are JSON-quoted, `INVALID` lines come from `invalidReason`/`invalidExplanation`).

| area | expression | expected |
|---|---|---|
| Validity/Math | now=Jul: `(d=>d.toISO()+" wasHole="+d.wasHole)(DateTime.fromISO("2020-10-04T02:15",LH))` (Lord Howe 30-minute gap) | `"2020-10-04T02:45:00.000+11:00 wasHole=true"` |
| Validity/Math | now=Jul: `(d=>d.toISO()+" wasHole="+d.wasHole)(DateTime.fromISO("2020-10-04T02:30",LH))` | `"2020-10-04T02:30:00.000+11:00 wasHole=false"` |
| Validity/Math | now=Jul: `DateTime.fromISO("2020-04-05T01:45",LH).getPossibleOffsets().map(x=>x.toISO())` | `["2020-04-05T01:45:00.000+11:00","2020-04-05T01:45:00.000+10:30"]` |
| Validity/Math | now=Jul: `DateTime.fromISO("2020-04-05T01:45",LH).toISO()` | `"2020-04-05T01:45:00.000+10:30"` |
| Validity/Math | now=Jan: `DateTime.fromISO("2020-04-05T01:45",LH).toISO()` | `"2020-04-05T01:45:00.000+11:00"` |
| Validity/Math | now=Jul: `DateTime.fromISO("2020-04-05T00:45",LH).plus({hours:2}).toISO()` | `"2020-04-05T02:15:00.000+10:30"` |
| Validity/Math | now=Jul: `DateTime.fromISO("2020-04-05T02:30",{zone:"Australia/Sydney"}).toISO()` | `"2020-04-05T02:30:00.000+10:00"` |
| Validity/Math | now=Jan: `DateTime.fromISO("2020-04-05T02:30",{zone:"Australia/Sydney"}).toISO()` | `"2020-04-05T02:30:00.000+11:00"` |
| Validity/Math | now=Jul: `(d=>d.toISO()+" wasHole="+d.wasHole)(DateTime.fromISO("2020-03-29T01:30",{zone:"Antarctica/Troll"}))` (2-hour gap) | `"2020-03-29T03:30:00.000+02:00 wasHole=true"` |
| Validity/Math | now=Jul: `DateTime.fromISO("2020-10-25T02:30",{zone:"Antarctica/Troll"}).toISO()` (2-hour overlap) | `"2020-10-25T02:30:00.000+02:00"` |
| Validity/Math | now=Jan: `DateTime.fromISO("2020-10-25T02:30",{zone:"Antarctica/Troll"}).toISO()` | `"2020-10-25T02:30:00.000+00:00"` |
| Validity/Math | now=Jul: `DateTime.fromISO("2011-12-30T12:00",{zone:"Pacific/Apia"}).toISO()` (skipped calendar day) | `"2011-12-31T12:00:00.000+14:00"` |
| Validity/Math | now=Jul: `DateTime.fromISO("2017-10-15T12:00",{zone:"America/Sao_Paulo"}).endOf("day").toISO()` (midnight gap day) | `"2017-10-15T23:59:59.999-02:00"` |
| Validity/Math | now=Jul: `DateTime.fromISO("2017-11-06",NY).diff(DateTime.fromISO("2017-11-05",NY),"hours")` (fall-back day) | `{"hours":25}` |
| Validity/Math | now=Jul: `DateTime.fromISO("2017-11-06",NY).diff(DateTime.fromISO("2017-11-05",NY),["days","hours"])` | `{"days":1,"hours":0}` |
| Validity/Math | now=Jul: `DateTime.fromISO("2017-03-11T01:30",NY).plus({days:1,hours:1})` (calendar then exact) | `2017-03-12T03:30:00.000-04:00` |
| Validity/Math | now=Jul: `DateTime.fromISO("2022-05-10T00:00",{zone:"Europe/Madrid"}).diff(DateTime.fromISO("2022-05-05T23:00",U),"days")` (double backtrack) | `{"days":3.9583333333333335}` |
| Validity/Math | now=Jul: `DateTime.fromISO("2021-03-01",U).diff(DateTime.fromISO("2020-02-29",U),"years")` | `{"years":1.0027397260273974}` |
| Validity/Math | now=Jul: `DateTime.fromISO("2020-03-01",U).diff(DateTime.fromISO("2020-01-31",U),"months")` | `{"months":1.032258064516129}` |
| Validity/Math | now=Jul: `DateTime.fromISO("2017-01-02T01:00",U).diff(DateTime.fromISO("2017-01-01T23:00",U),"days")` (dayDiff 1, backtracked to 0 + fraction) | `{"days":0.08333333333333333}` |
| Validity/Math | now=Jul: `DateTime.utc(2017,3,1).diff(DateTime.utc(2017,1,1),[])` | `THROWS InvalidUnitError: Invalid unit undefined` |
| Validity/Math | now=Jul: `DateTime.utc(0,2,29).plus({years:1})` (year 0 is leap) | `0001-02-28T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(-4,2,29)` | `-000004-02-29T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(-1,2,29)` | `INVALID reason="unit out of range" explanation="you specified 29 (of type number) as a day, which is invalid"` |
| Validity/Math | now=Jul: `DateTime.utc(99,12,1).set({day:32})` (0..99 year fix, rolls into year 100) | `0100-01-01T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.fromISO("0099-12-31",U).plus({day:61})` (year 100 not leap) | `0100-03-02T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(275760,9,12).plus({days:2,hours:-24})` (intermediate overflow) | `INVALID reason="invalid input" explanation=undefined` |
| Validity/Math | now=Jul: `DateTime.fromMillis(8.64e15,T)` | `INVALID reason="invalid input" explanation=undefined` |
| Validity/Math | now=Jul: `DateTime.fromMillis(-8.64e15,NY)` | `INVALID reason="invalid input" explanation=undefined` |
| Validity/Math | now=Jul: `DateTime.fromMillis(8.64e15,U).startOf("month")` | `+275760-09-01T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.fromMillis(8.64e15,U).endOf("day")` | `INVALID reason="invalid input" explanation=undefined` |
| Validity/Math | now=Jul: `DateTime.fromMillis(8.64e15,U).diff(DateTime.fromMillis(-8.64e15,U),"years")` | `THROWS InvalidArgumentError: Invalid unit value NaN` |
| Validity/Math | now=Jul: `(()=>{Settings.throwOnInvalid=true;try{return DateTime.utc(2017).plus({years:1e9})}finally{Settings.throwOnInvalid=false}})()` | `INVALID reason="invalid input" explanation=undefined` |
| Validity/Math | now=Jul: `DateTime.fromObject({weekNumber:0},U)` (0 is falsy, no week path, equals now) | `2020-07-15T12:34:56.789Z` |

Supplementary cases, same legend, all verified in the same run (`edge.out`):

| area | expression | expected |
|---|---|---|
| Validity/Math | now=Jul: `(()=>{Settings.throwOnInvalid=true;try{return DateTime.fromObject({year:275761},U)}finally{Settings.throwOnInvalid=false}})()` | `THROWS InvalidDateTimeError: Invalid DateTime: invalid input` |
| Validity/Math | now=Jul: `DateTime.fromObject({year:2017,month:1,day:5,weekday:0},U)` | `2017-01-05T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.fromObject({year:2017,month:1,day:5,weekday:"4"},U)` | `INVALID reason="mismatched weekday" explanation="you can't specify both a weekday of 4 and a date of 2017-01-05T00:00:00.000Z"` |
| Validity/Math | now=Jul: `DateTime.fromObject({year:" "},U)` | `0000-01-01T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(2017,5,25).set({year:2018,weekday:1})` | `2017-05-22T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(2017,1,31).set({month:14})` | `2018-02-28T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(2017,1,31).set({month:1.5})` | `INVALID reason="invalid input" explanation=undefined` |
| Validity/Math | now=Jul: `DateTime.utc(2017,5,25).set({month:0.5,day:10})` | `2017-01-10T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(2017,5,25).set({ordinal:400})` | `2018-02-04T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.utc(2017,5,25).set({weekNumber:0,year:2018})` (year silently dropped) | `2016-12-29T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.fromISO("2023-01-02",{zone:"utc",locale:"en-US"}).startOf("week",{useLocaleWeeks:true})` | `2023-01-01T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.fromISO("2021-01-01",{zone:"utc",locale:"en-US"}).startOf("week",{useLocaleWeeks:true})` | `2020-12-27T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.fromISO("2014-08-05",{zone:"utc",locale:"en-US",weekSettings:{firstDay:3,minimalDays:4,weekend:[6,7]}}).startOf("week",{useLocaleWeeks:true})` | `2014-07-30T00:00:00.000Z` |
| Validity/Math | now=Jul: `DateTime.fromISO("2022-12-31T13:00:00Z",{setZone:true,locale:"de-DE"}).endOf("week",{useLocaleWeeks:true})` | `2023-01-01T23:59:59.999Z` |
| Validity/Math | now=Jul: `(a=>a.hasSame(a.setZone("Asia/Tokyo"),"day"))(DateTime.fromISO("2017-05-15T23:00",NY))` | `false` |
| Validity/Math | now=Jul: `(a=>a.hasSame(a.setZone("Asia/Tokyo"),"year"))(DateTime.fromISO("2017-01-01T00:30",NY))` | `true` |
| Validity/Math | now=Jul: `(x=>[x[0].hasSame(x[1],"week",{useLocaleWeeks:true}), x[1].hasSame(x[0],"week",{useLocaleWeeks:true})])([DateTime.fromISO("2023-06-11T03:00:00Z",{setZone:true,locale:"en-US"}),DateTime.fromISO("2023-06-14T03:00:00Z",{setZone:true,locale:"de-DE"})])` | `[true,false]` |
| Validity/Math | now=Jul: `DateTime.invalid("x").daysInMonth` | `undefined` |
| Validity/Math | now=Jul: `(inv=>[DateTime.min(DateTime.utc(2017),inv).isValid, DateTime.min(inv,DateTime.utc(2017)).isValid])(DateTime.invalid("x"))` | `[false,true]` |
| Validity/Math | now=Jul: `DateTime.utc(2017).plus(Duration.invalid("zzz"))` | `THROWS InvalidArgumentError: Invalid unit value NaN` |
| Validity/Math | now=Jul: `(i=>[i.invalidReason,i.invalidExplanation])(Interval.fromDateTimes(DateTime.utc(2017),DateTime.invalid("x")))` | `["missing or invalid end",null]` |
| Validity/Math | now=Jul: `(d=>[d.toISO(),d.offset])(DateTime.fromObject({year:1800},NY))` (LMT) | `["1800-01-01T00:00:00.000-04:56",-296.03333333333336]` |
| Validity/Math | now=Jul: `DateTime.fromISO("1883-11-18T12:01",NY).getPossibleOffsets().map(x=>x.offset)` (LMT to EST overlap) | `[-296.03333333333336,-300]` |
| Validity/Math | now=Jul: `(d=>[d.toISO(),d.toMillis(),d.millisecond])(DateTime.fromMillis(-1.5,U))` | `["1969-12-31T23:59:59.999Z",-1.5,999]` |
| Validity/Math | now=Jul: `DateTime.utc(2017,1,31).plus({months:1.5})` (clamp to Feb 28, then +15 days) | `2017-03-15T00:00:00.000Z` |
