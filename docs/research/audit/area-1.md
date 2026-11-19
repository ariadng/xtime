# Audit area 1: DateTime API (Luxon 3.7.2)

Scope: report sections 0.2, inventory 1.1 to 1.8 (L001 to L177), sections 3.1 to 3.11, 3.13 and 5.12, checked against `src/datetime.js` and its helpers, `test/datetime/*.test.js` and `docs/{tour,formatting,intl}.md`.

Method and conventions.
- Source: `scratchpad/src/luxon` (`src/luxon.js` has `VERSION = "3.7.2"`). Node 22.23.5, run with `TZ=America/New_York`. Every output quoted below was produced by running the code.
- All snippets run with `Settings.now = () => Date.UTC(2020,6,15,12,34,56,789)`, default locale `en-US`, and these shorthands: `NY = {zone:"America/New_York"}`, `U = {zone:"utc"}`, `base` as written in each snippet.
- ICU/tzdata-dependent outputs are flagged (ICU).
- Source references are `src/<file>:<line>` for the checkout above.
- Nothing in the report's public-method inventory is absent. Every DateTime static, getter, method and preset in `datetime.js` maps to an L-line. The gaps below are option-level and behaviour-level rules.

## Missing items

- **Fractional `ts` is legal and has no inventory line or rule.** `fromMillis` has no integer check (`datetime.js:731-746`), `fromSeconds` multiplies by 1000 (`:759-768`), and `adjustTime` adds fractional ms (`:181-185`). Field extraction goes through `new Date(ts+offset*60000)`, which truncates toward zero (`tsToObj`, `:131-145`). `toJSDate` truncates, `toSeconds` does not, `equals` compares `ts` exactly, and any calendar op (`set`, calendar part of `plus`) rebuilds `ts` from fields and drops the fraction. See Corrections 1 and edge cases 6 and 7.
- **Years 0 to 99 lose carried days when a time field overflows** (`src/impl/util.js:209-228`, `objToLocalTS`). This affects `fromObject`/`fromISO` with hour 24, and `set` with hour, minute, second or millisecond overflow. See Corrections 5 and 6.
- **`set({ordinal})` and large negative `weekNumber` can return an invalid DateTime ("invalid input")** because of `uncomputeOrdinal` (`src/impl/conversions.js:40-46`). L127 says out-of-range values "roll over". See Correction 4.
- **`fromObject` and `set` disagree on what counts as "week keys present".** `fromObject` uses truthiness (`datetime.js:823`, `:841`: `normalized.weekYear || normalized.weekNumber`, `normalized.weekday && !containsGregor`). `set` uses `isUndefined` (`:1658-1661`). So `fromObject({weekday:0})`, `({weekYear:0})` and `({localWeekday:0})` silently ignore the key and return "now", while `weekday:8` is invalid. The report notes truthiness only for `definiteWeekDef`. See edge cases 11 and 12.
- **`set` with week keys ignores `year`/`month`/`day` entirely** (`:1679-1684`: `weekToGregorian({...gregorianToWeek(c), ...normalized})`). `set({year:2000, weekday:1})` changes the weekday and keeps the old year. Only `weekYear`/`weekNumber` plus a Gregorian key throws. See edge case 13.
- **`plus`/`minus` argument rules not listed.**
  - An invalid `Duration` argument throws `InvalidArgumentError: Invalid unit value NaN`, because `adjustTime` rebuilds a Duration from `dur.years` etc., which are NaN on invalid Durations (`:166-176`, `duration.js:952`).
  - Keys that normalise to the same unit (`{day:1, days:2}`, `{Days:1, DAY:2}`) use the last one (`util.js:297-307`).
  - `null` throws `Duration.fromObject: argument expected to be an object, got null`.
  - Array arguments throw `InvalidUnitError: Invalid unit 0`.
  - The fractional part always uses the casual matrix even if a `longterm` Duration is passed.
- **`DateTime.min`/`max` ordering when an invalid DateTime is present** is fully deterministic (`util.js:65-79`, `bestBy`). The report calls it "unspecified". See Correction 8.
- **`local()`/`utc()` argument handling** (`datetime.js:503-513`, `:656-693`, `:440-470`).
  - Options are recognised only as the last argument and only if `typeof === "object"` (so `null` throws `TypeError`).
  - A 9th argument or any non-object trailing value means options are ignored.
  - There is no string coercion in `quickDT`: `local("2017")` and `local(2017,"5")` are invalid ("unit out of range ... of type string"), unlike `fromObject`.
  - `utc()` always overrides `opts.zone` with UTC (and mutates the options object it was given), so `utc(2017,5,25,{zone:"Asia/Tokyo"}).zoneName` is `"UTC"`.
- **`toISO`/`toISODate`/`toISOTime` option rules beyond the inventory** (`:1897-1996`, `toISODate` helper `:220-237`, `toISOTime` helper `:239-304`).
  - `format` is `extended` only when it is exactly `"extended"`. Any other string, including `"BASIC"` or `"bogus"`, is treated as basic.
  - `precision` goes through DateTime `normalizeUnit` (`:1909`, `:1940`, `:1982`), which also accepts `quarter`, `weekday`, `ordinal`, `weeknumber`, `weekyear`. These behave like the default precision, and `toISO` omits the `T` because `orderedUnits.indexOf(precision) >= 3` fails (`:1913`). The result is malformed.
  - `precision: null` throws `TypeError`, and a bad unit name throws `InvalidUnitError`.
  - `toISODate` with `precision` of hour or finer behaves as `day`.
  - `toISOTime` with `precision` of year/month/day returns the offset only, and `includePrefix` is dropped.
  - `precision` and `suppressSeconds` combine: `precision:"second"` at 09:08:00.000 with `suppressSeconds:true` gives `09:08Z`.
- **Tech formats ignore the DateTime's locale, numbering system and `Settings.defaultLocale`.** `toISOWeekDate`, `toRFC2822`, `toHTTP` and `toSQL*` all go through `toTechFormat` (`:211-218`) with `Locale.create("en-US")`, `forceSimple`, ASCII digits. `toHTTP` first calls `toUTC()` (`:2017`). Years use `kkkk`/`yyyy` padding, not the six-digit extended ISO year. The report states this only for `toRFC2822`. See edge cases 18 and 19.
- **`toLocaleString` / `toLocaleParts` / `resolvedLocaleOptions` argument roles** (`:1855-1878`, `:1551-1557`).
  - `toLocaleString(formatOpts, opts)`: only the second argument is cloned into the Locale. `locale`, `numberingSystem` or `outputCalendar` inside `formatOpts` are passed to Intl and silently have no effect. `docs/intl.md` claims `dt.toLocaleString({locale:"es", ...DATE_FULL})` gives Spanish; it gives `"September 25, 2017"`.
  - `toLocaleParts(opts)` and `resolvedLocaleOptions(opts)` use their single argument both as Intl options and as the config override. `toLocaleParts({locale:"fr"})` therefore gives French order and `toLocaleParts({}, {locale:"fr"})` ignores the second argument.
- **Fixed-offset formatting in `toLocaleString`** (`src/impl/locale.js:230-252`).
  - The `Etc/GMT±N` trick applies only when the offset is a non-zero whole hour and `Etc/GMT±N` is a valid IANA name. That means −12:00 … +14:00.
  - Offset 0 uses `timeZone:"UTC"` with no substitution.
  - Other fixed offsets, including ±13h or ±15h, are formatted in UTC after shifting the instant, and the `timeZoneName` part is replaced by `zone.offsetName(ts, {format: opts.timeZoneName})`.
  - An explicit `timeZone` in `formatOpts` disables all workarounds.
  - The `system` type passes no `timeZone`, and `iana` passes `zone.name`.
- **`toRelative` / `toRelativeCalendar` option-level behaviours with no L-line** (only `rounding` has one, L168): `base`, `style`, `unit` (string vs array), `round`, `padding`, `locale`, `numberingSystem`. Details not in the report (`datetime.js:472-501`, `:2288-2328`, `locale.js:309-332`, `:528-534`, `english.js:127-166`):
  - `padding` is added with the sign rule even when `this == base`.
  - `unit` is not validated. In the English built-in path only the plural keys years/quarters/months/weeks/days/hours/minutes/seconds exist, so `unit:"day"` throws `TypeError`, and `unit:"milliseconds"` prints `N milliseconds ago` but throws for N = 1 or `style` short/narrow. In the Intl path, singular units work and `milliseconds` throws `RangeError`.
  - `numberingSystem` is ignored in the English built-in path. `isEnglish()` is true only for `locale === "en"` or case-insensitive `"en-us"`. `locale:"en-US-u-nu-arab"` goes through Intl.
  - An invalid or non-DateTime `base` gives `"in 0 seconds"`.
  - `style` has no validation in the English path (any value other than `"long"` means narrow), but throws `RangeError` through Intl.
  - `toRelativeCalendar` also honours `style`.
- **`diff` option surface.** `diff(other, unit, opts)` builds `durOpts = {locale: this.locale, numberingSystem: this.numberingSystem, ...opts}` (`:2199`) and passes it to `Duration.fromObject`/`fromMillis`, so `locale`, `numberingSystem`, `conversionAccuracy` and `matrix` all apply. L170 lists only `conversionAccuracy`. An empty unit array throws `InvalidUnitError: Invalid unit undefined`. Duplicate units are harmless.
- **`toUTC`/`setZone` with unusual offsets.** `FixedOffsetZone.instance` has no range check (`+24:01` and `+16666:40` are accepted). A non-integer offset gives a `FixedOffsetZone` with `isValid === false`, hence an invalid DateTime ("unsupported zone", explanation names the zone as `UTC+0` for 0.5 and `UTC+0:1` for 1.5). Fixed-zone names pad no minutes: `toUTC(5).zoneName` is `"UTC+0:5"` (`zones/fixedOffsetZone.js:25-60`, `:149-151`).
- **Missing JS-protocol facts (low value for a port).** There is no `Symbol.toPrimitive`, so `dt + ""` is the millisecond string while `` `${dt}` `` and `String(dt)` give ISO; relational operators use `valueOf`. `get(unit)` returns any property, including methods.

## Corrections

### 1. `ts` is an integer
- Report quote (section 0 notation, and 0.2 `ts` row): "`ts` = epoch milliseconds (JS number, i.e. f64 holding an integer)".
- Correct: `ts` can be fractional. `fromMillis`/`fromSeconds` store whatever number they get. `plus`/`minus` add fractional millisecond amounts. Local fields are derived by truncating `ts + offset*60000` toward zero (`new Date(...)`), so negative fractions read as the previous millisecond bucket (`-1.5` renders `.999`, not `.998`). Rebuilding from fields (`set`, calendar part of `plus`) drops the fraction. A Rust port with an `i64` ms field either diverges here or needs an explicit rule.
- Evidence (`datetime.js:131-145`, `:731-746`, `:759-768`, `:181-185`):
  - `DateTime.fromMillis(1.5,U).toMillis()` prints `1.5`.
  - `DateTime.utc(2020,1,1).plus(0.5).toMillis()` prints `1577836800000.5`.
  - `DateTime.fromMillis(-1.5,U).toISO()` prints `"1969-12-31T23:59:59.999Z"` and `.toMillis()` prints `-1.5`.
  - `DateTime.fromMillis(1.5,U).plus(1).toMillis()` prints `2`.
  - `DateTime.fromMillis(2.7,U).toJSDate().getTime()` prints `2`, and `.toSeconds()` prints `0.0027`.
  - `DateTime.fromMillis(1.5,U).equals(DateTime.fromMillis(1,U))` prints `false`.

### 2. Zone of an invalid DateTime
- Report quote (0.2): "`_zone` | Zone object (invalid DTs keep the zone passed, default zone otherwise)". Related, 7.1 #24: "`zone` still set".
- Correct: validation failures (`fromObject`, `local`, `utc`, `fromISO`, bad zone and so on) go through `DateTime.invalid(...)`, which constructs with no zone, so the default zone is used and the passed zone is lost. Only the constructor-detected invalid (NaN `ts`, such as `fromMillis(NaN, {zone})`), and `setZone` on an already-invalid DateTime, carry a chosen zone. The two paths also differ in `invalidExplanation`: `undefined` for the constructor path (`new Invalid("invalid input")`, `:557-559`, `:579`) and `null` for `DateTime.invalid(reason)` (`:1051`).
- Evidence:
  - `DateTime.fromObject({month:13},{zone:"Asia/Tokyo"}).zone.name` prints `"America/New_York"`.
  - `DateTime.fromMillis(NaN,{zone:"Asia/Tokyo"}).zone.name` prints `"Asia/Tokyo"`.
  - `DateTime.invalid("x").setZone("Asia/Tokyo").zone.name` prints `"Asia/Tokyo"`.
  - `DateTime.fromMillis(NaN).invalidExplanation` prints `undefined`.
  - `DateTime.fromJSDate(new Date(NaN)).invalidExplanation` prints `null`.

### 3. Invalid-DateTime getters
- Report quote (L114): "Invalid DT getters return NaN (numbers) / null (strings, config) / false (booleans)".
- Correct: `daysInMonth` on an invalid DateTime returns `undefined`, not NaN (`datetime.js:1504-1506` calls `daysInMonth(NaN, NaN)`, whose table lookup yields `undefined`, `util.js:197-206`). `daysInYear`, `weeksInWeekYear` and `weeksInLocalWeekYear` do return NaN. `isOffsetFixed` is `null` (the report's 7.1 #24 has this one right).
- Evidence:
  - `DateTime.invalid("x").daysInMonth` prints `undefined`.
  - `DateTime.invalid("x").daysInYear` prints `NaN`.
  - `DateTime.invalid("x").isInLeapYear` prints `false`.

### 4. "No observable difference" for the ordinal inverse; `set` rollover
- Report quote (3.1): "A Rust port should implement the correct inverse (largest month whose ladder entry < ordinal); no observable difference." Also L127: "`set` overflow semantics (no validation; out-of-range values roll over)", and 3.5: "No range validation: values overflow via Date.UTC normalization".
- Correct: there is an observable difference. `uncomputeOrdinal` does `table.findIndex(i => i < ordinal)` (`conversions.js:40-46`). For `ordinal <= 0` the result is `-1`, so `day` is NaN and the DateTime becomes invalid ("invalid input", explanation `undefined`). This is reachable only through `set` (the `fromObject` path validates the ordinal first). Positive overflow does roll over. A week-number overflow so negative that `weekToGregorian` is still below 1 after the one-year shift hits the same branch.
- Evidence:
  - `DateTime.utc(2020,7,15).set({ordinal:0}).invalidReason` prints `"invalid input"`, and so does `set({ordinal:-5})`.
  - `DateTime.utc(2020,7,15).set({weekNumber:-60}).invalidReason` prints `"invalid input"`.
  - `DateTime.utc(2020,7,15).set({weekNumber:0}).toISO()` prints `"2019-12-25T00:00:00.000Z"` (rolls over).
  - `DateTime.utc(2021,7,15).set({ordinal:366}).toISO()` prints `"2022-01-01T00:00:00.000Z"`.
  - `DateTime.utc(2021,7,15).set({ordinal:1000}).toISO()` prints `"2023-09-27T00:00:00.000Z"`.

### 5. `objToLocalTS` for years 0 to 99
- Report quote (3.1): "`objToLocalTS(obj)`: `Date.UTC(...)` ... normalizes overflow in every field ... JS quirk fix: if `0 <= year < 100`, re-apply with `setUTCFullYear(year, month-1, day)`. A Rust implementation should implement a days-from-civil function that accepts out-of-range month/day/time and normalizes exactly like `Date.UTC`".
- Correct: the "fix" re-applies year, month and day to a Date that has already absorbed any carry from the time fields, so a carry out of hour/minute/second/millisecond is lost and the result lands up to one day too early (`util.js:220-227`). A straightforward days-from-civil port will therefore differ from Luxon for years 0 to 99 with time overflow (`set({hour:25})`, `{minute:75}`, `{millisecond:-1}`, hour 24). Day/month overflow (`day:0`, `month:13`) is handled correctly. The port must decide whether to replicate or fix.
- Evidence (year 50 vs 2050, same code):
  - `DateTime.utc(50,5,25).set({hour:25}).toISO()` prints `"0050-05-25T01:00:00.000Z"`, while `DateTime.utc(2050,5,25).set({hour:25}).toISO()` prints `"2050-05-26T01:00:00.000Z"`.
  - `DateTime.utc(99,12,31,23).set({minute:75}).toISO()` prints `"0099-12-31T00:15:00.000Z"`, while 2099 gives `"2100-01-01T00:15:00.000Z"`.
  - `DateTime.utc(50,5,25).set({millisecond:-1}).toISO()` prints `"0050-05-25T23:59:59.999Z"`.
  - `DateTime.utc(50,5,25).set({day:0}).toISO()` prints `"0050-04-30T00:00:00.000Z"` (correct).
  - `startOf`/`endOf` and `plus` with hours are unaffected because they use exact-ms arithmetic.

### 6. Hour 24 ("end of day") for years 0 to 99
- Report quote (3.12): "hour | integer 0..23, **or 24 iff minute = second = millisecond = 0** (→ next day 00:00)". Also 7.1 #8 and 7.5 #4 (`fromISO("2016-05-25T24:00")` → `2016-05-26T00:00`).
- Correct: true for years outside 0 to 99. For years 0 to 99 (consequence of Correction 5) the DateTime is valid but stays on the same day at 00:00.
- Evidence:
  - `DateTime.fromObject({year:50,hour:24},U).toISO()` prints `"0050-01-01T00:00:00.000Z"`.
  - `DateTime.fromISO("0050-01-01T24:00",U).toISO()` prints `"0050-01-01T00:00:00.000Z"`.
  - `DateTime.fromObject({year:2050,hour:24},U).toISO()` prints `"2050-01-02T00:00:00.000Z"`.
  - `DateTime.utc(99,12,31,24).toISO()` prints `"0099-12-31T00:00:00.000Z"`.

### 7. Range-bound examples depend on the zone
- Report quote (7.1 #13): "`fromMillis(8.64e15)` / `fromMillis(-8.64e15)` | `+275760-09-13T00:00:00.000Z` / `-271821-04-20T00:00:00.000Z`" (the report states all examples run with the NY system zone).
- Correct: those two strings are the UTC results. In the default zone (NY) the positive bound is `+275760-09-12T20:00:00.000-04:00` (the report's own 3.12 says this), and the negative bound is invalid, because the local wall time falls outside the Date range (offset at that time is LMT −4:56:02).
- Evidence:
  - `DateTime.fromMillis(8.64e15).toISO()` prints `"+275760-09-12T20:00:00.000-04:00"`.
  - `DateTime.fromMillis(-8.64e15).invalidReason` prints `"invalid input"`.
  - `DateTime.fromMillis(-8.64e15,U).toISO()` prints `"-271821-04-20T00:00:00.000Z"`.

### 8. `DateTime.min` / `max` with an invalid DateTime
- Report quote (3.13): "invalid DTs have NaN → `Math.min` with NaN returns NaN, the reduction keeps the earlier 'best' — result for `min(valid, invalid)` is not meaningful; observed `undefined`-ish/null in JSON; treat as unspecified".
- Correct: the reduction does not keep the earlier best. It keeps `best` only if `compare(best, next) === best` (`util.js:69-77`). With a NaN on either side `Math.min`/`Math.max` returns NaN, which never equals `best`, so `next` replaces `best`. The rule is "any comparison involving an invalid DateTime picks the later argument". The result is a real DateTime (valid or invalid), never `undefined`, except for the empty call.
- Evidence:
  - `DateTime.min(DateTime.utc(2020), DateTime.invalid("x")).isValid` prints `false`.
  - `DateTime.max(DateTime.invalid("x"), DateTime.utc(2020)).isValid` prints `true`.
  - `DateTime.max(DateTime.utc(2020), DateTime.invalid("x")).isValid` prints `false`.
  - `DateTime.min(DateTime.invalid("x"), DateTime.utc(2020), DateTime.utc(2019)).toISO()` prints `"2019-01-01T00:00:00.000Z"`.

### 9. `toRelative` option defaults use `isUndefined`, not `??`
- Report quote (3.11): "`round = opts.round ?? true; rounding = opts.rounding ?? "trunc"`".
- Correct: source is `isUndefined(opts.round) ? true : opts.round` and `isUndefined(opts.rounding) ? "trunc" : opts.rounding` (`datetime.js:473-474`). Only `undefined` takes the default. `round: null` or `0` is falsy, so 2 decimals are kept. `rounding: null` throws `RangeError`. Also, `padding` that is not a number throws (it goes to `plus`).
- Evidence:
  - `DateTime.utc(2020,7,15,5,30).toRelative({round:null, base:DateTime.utc(2020,7,15)})` prints `"in 5.5 hours"`.
  - Same with `round:undefined` prints `"in 5 hours"`.
  - `{rounding:null}` throws `RangeError: Value rounding null is out of range`.
  - `{padding:"60000"}` throws `InvalidArgumentError: Unknown duration argument 60000 of type string`.

### 10. ISO `precision` and `format`
- Report quote (5.12): "Precision accepts any DateTime unit name (normalized; default "milliseconds"); toISODate default precision "day"." and L142 "`toISO` option `format: "basic"|"extended"`".
- Correct: only year, month, day, hour, minute, second and millisecond (singular, plural and any case) are meaningful. The other names `normalizeUnit` accepts (`quarter`, `weekday`, `ordinal`, `weeknumber`, `weekyear`) give a malformed string without the `T`. `format` is `extended` only for the exact string `"extended"`, and anything else is basic.
- Evidence:
  - `DateTime.utc(2016,5,25,9,8,7,6).toISO({precision:"weekday"})` prints `"2016-05-2509:08:07.006Z"`.
  - `{precision:"quarter"}` prints the same string.
  - `{format:"bogus"}` prints `"20160525T090807.006Z"`, and `{format:"BASIC"}` prints the same.
  - `{precision:"bogus"}` throws `InvalidUnitError: Invalid unit bogus`.
  - `{precision:null}` throws `TypeError`.
  - `toISODate({precision:"hour"})` prints `"2016-05-25"`.

### 11. Fixed-offset `toLocaleString`: "whole-hour offsets"
- Report quote (5.13): "Luxon passes `timeZone: "Etc/GMT∓H"` for whole-hour offsets (→ `GMT+3` labels...); for non-whole-hour offsets it formats in UTC after shifting the wall time and substitutes the zone's own `offsetName`".
- Correct: the `Etc/GMT` path needs a whole-hour offset that is also a valid IANA name, so −12:00 to +14:00 and non-zero (`locale.js:232-247`). Whole-hour offsets outside that range, such as +15h or −13h, take the shift-and-substitute path.
- Evidence (ICU):
  - `DateTime.utc(2014,8,6,13,7).toUTC(60).toLocaleString(DateTime.TIME_WITH_SHORT_OFFSET)` prints `"2:07:00 PM GMT+1"`.
  - `.toUTC(15*60)` prints `"4:07:00 AM UTC+15"`.
  - `.toUTC(-13*60)` prints `"12:07:00 AM UTC-13"`.
  - `.toUTC(330)` prints `"6:37:00 PM UTC+5:30"`.

### 12. English `toRelative`: built-in path scope (clarification)
- Report quote (3.11): "if locale is English (en / en-US) the built-in `formatRelativeTime(...)` is used; else `Intl.RelativeTimeFormat`".
- Correct, but incomplete in ways that change output: the decision is `isEnglish()` only (`locale.js:528-534`), with no check of numbering system or calendar. So an `en-US` DateTime with `numberingSystem:"arab"` still produces ASCII digits, while `locale:"en-US-u-nu-arab"` is not recognised as English (the Intl-resolved check compares case-sensitively against `"en-us"`) and produces Arabic digits.
- Evidence:
  - `DateTime.utc(2020,1,4).toRelative({base:DateTime.utc(2020,1,1), numberingSystem:"arab"})` prints `"in 3 days"`.
  - With `locale:"fr"` added it prints `"dans ٣ jours"` (ICU).
  - `DateTime.utc(2020,1,4).toRelative({base:DateTime.utc(2020,1,1), locale:"en-US-u-nu-arab"})` prints `"in ٣ days"`.

## Extra edge cases

Preamble as above (`Settings.now` pinned, `TZ=America/New_York`, `NY`, `U`). Rows 21, 26 and 27 depend on ICU or tzdata. None of these expressions appears in report section 7.

| area | expression | expected |
|---|---|---|
| DateTime | `DateTime.fromObject({year:50,hour:24},U).toISO()` | `"0050-01-01T00:00:00.000Z"` (same call with year 2050 gives `"2050-01-02T00:00:00.000Z"`) |
| DateTime | `DateTime.fromISO("0050-01-01T24:00",U).toISO()` | `"0050-01-01T00:00:00.000Z"` |
| DateTime | `DateTime.utc(50,5,25).set({hour:25}).toISO()` | `"0050-05-25T01:00:00.000Z"` |
| DateTime | `DateTime.utc(99,12,31,23).set({minute:75}).toISO()` | `"0099-12-31T00:15:00.000Z"` |
| DateTime | `[DateTime.utc(2020,7,15).set({ordinal:0}).isValid, DateTime.utc(2020,7,15).set({ordinal:0}).invalidReason, DateTime.utc(2020,7,15).set({weekNumber:-60}).invalidReason, DateTime.utc(2020,7,15).set({weekNumber:0}).toISO()]` | `[false,"invalid input","invalid input","2019-12-25T00:00:00.000Z"]` |
| DateTime | `[DateTime.fromMillis(-1.5,U).toISO(), DateTime.fromMillis(-1.5,U).toMillis(), DateTime.fromSeconds(-1.9999,U).toISO()]` | `["1969-12-31T23:59:59.999Z",-1.5,"1969-12-31T23:59:58.001Z"]` |
| DateTime | `[DateTime.utc(2020,1,1).plus(0.5).toMillis(), DateTime.fromMillis(1.5,U).plus(1).toMillis()]` | `[1577836800000.5,2]` |
| DateTime | `DateTime.utc(2020,1,1).plus({day:1, days:2}).toISODate()` | `"2020-01-03"` (the last duplicate key wins) |
| DateTime | `DateTime.utc(2020,1,1).plus(Duration.invalid("x"))` | throws `InvalidArgumentError: Invalid unit value NaN` |
| DateTime | `[DateTime.min(DateTime.utc(2020), DateTime.invalid("x")).isValid, DateTime.max(DateTime.invalid("x"), DateTime.utc(2020)).isValid, DateTime.max(DateTime.utc(2020), DateTime.invalid("x")).isValid]` | `[false,true,false]` |
| DateTime | `DateTime.fromObject({weekday:0},U).toISO()` | `"2020-07-15T12:34:56.789Z"` (weekday 0 is ignored; `weekday:8` is invalid "unit out of range") |
| DateTime | `[DateTime.fromObject({weekYear:0},U).toISO(), DateTime.fromObject({weekYear:0, weekday:1},U).toISO()]` | `["2020-07-15T12:34:56.789Z","0000-01-03T00:00:00.000Z"]` |
| DateTime | `DateTime.utc(2020,7,15).set({year:2000, weekday:1}).toISODate()` | `"2020-07-13"` (year ignored when a week key is set) |
| DateTime | `DateTime.local("2017").invalidExplanation` | `"you specified 2017 (of type string) as a year, which is invalid"` (no string coercion, unlike `fromObject({year:"2017"})`) |
| DateTime | `DateTime.fromISO("2017-03-12T12:00",NY).toRelative({base:DateTime.fromISO("2017-03-11T12:00",NY)})` | `"in 1 day"` (only 23 h elapsed; the days unit counts calendar days) |
| DateTime | `DateTime.utc(2016,5,25,9,8,7,6).toISO({precision:"weekday"})` | `"2016-05-2509:08:07.006Z"` (malformed, no `T`) |
| DateTime | `DateTime.utc(2016,5,25,9,8,7,6).toISO({format:"bogus"})` | `"20160525T090807.006Z"` (basic format) |
| DateTime | `[DateTime.utc(-5,1,1).toISOWeekDate(), DateTime.utc(12345,1,1).toISOWeekDate(), DateTime.utc(-10,7,13).toRFC2822()]` | `["-0006-W52-7","12345-W01-1","Fri, 13 Jul -0010 00:00:00 +0000"]` (4-digit `kkkk`/`yyyy`, not ISO six-digit years) |
| DateTime | `[DateTime.utc(2020,1,1,12).toUTC(0.5).invalidReason, DateTime.utc(2020,1,1,12).toUTC(0.5).invalidExplanation, DateTime.utc(2020,1,1,12).toUTC(5).zoneName]` | `["unsupported zone","the zone \"UTC+0\" is not supported","UTC+0:5"]` |
| DateTime | `[DateTime.utc(2014,8,6,13,7).toUTC(60).toLocaleString(DateTime.TIME_WITH_SHORT_OFFSET), DateTime.utc(2014,8,6,13,7).toUTC(15*60).toLocaleString(DateTime.TIME_WITH_SHORT_OFFSET), DateTime.utc(2014,8,6,13,7).toUTC(-13*60).toLocaleString(DateTime.TIME_WITH_SHORT_OFFSET)]` | `["2:07:00 PM GMT+1","4:07:00 AM UTC+15","12:07:00 AM UTC-13"]` (ICU) |
| DateTime | `[DateTime.utc(2020,1,4).toRelative({base:DateTime.utc(2020,1,1), numberingSystem:"arab"}), DateTime.utc(2020,1,4).toRelative({base:DateTime.utc(2020,1,1), locale:"fr", numberingSystem:"arab"})]` | `["in 3 days","dans ٣ jours"]` (ICU for the second) |
| DateTime | `DateTime.utc(2020,1,2).toRelative({base:DateTime.utc(2020,1,1), unit:"day"})` | throws `TypeError: Cannot read properties of undefined (reading '0')` (English path knows only plural unit names) |
| DateTime | `DateTime.utc(2020,1,2).toRelative({base:DateTime.invalid("x")})` | `"in 0 seconds"` |
| DateTime | `DateTime.utc(2020,1,1).toRelative({base:DateTime.utc(2020,1,1), padding:3600000})` | `"in 1 hour"` (padding applies when `this == base`) |
| DateTime | `DateTime.utc(2020,7,15,5,30).toRelative({round:null, base:DateTime.utc(2020,7,15)})` | `"in 5.5 hours"` (`round:undefined` gives `"in 5 hours"`) |
| DateTime | `(d=>[d.toISO(), d.wasHole])(DateTime.fromISO("2017-03-11T02:30",NY).plus({days:1, hours:-1}))` | `["2017-03-12T01:30:00.000-05:00",true]` (`wasHole` reflects only the calendar step) |
| DateTime | `[DateTime.local(2020,1,15,{zone:"Africa/Casablanca"}).isInDST, DateTime.local(2020,4,25,{zone:"Africa/Casablanca"}).isInDST]` | `[true,false]` (tzdata; the Jan 1 / May same-day heuristic fails for negative-DST zones) |
| DateTime | `[DateTime.fromISO("2017-11-05T01:30",{zone:"Pacific/Honolulu"}).setZone("America/New_York",{keepLocalTime:true}).toISO(), DateTime.fromISO("2017-11-05T01:30",{zone:"Asia/Tokyo"}).setZone("America/New_York",{keepLocalTime:true}).toISO()]` | `["2017-11-05T01:30:00.000-05:00","2017-11-05T01:30:00.000-04:00"]` (overlap guess is the target zone's offset at the source instant) |
| DateTime | `DateTime.fromISO("2021-01-04",{zone:"utc",locale:"en-US"}).startOf("week",{useLocaleWeeks:true}).toISO()` | `"2021-01-03T00:00:00.000Z"` (goes through `weekNumber: 0`) |
| DateTime | `[DateTime.fromMillis(-8.64e15).invalidReason, DateTime.fromMillis(-8.64e15,U).toISO(), DateTime.fromMillis(8.64e15).toISO()]` | `["invalid input","-271821-04-20T00:00:00.000Z","+275760-09-12T20:00:00.000-04:00"]` |
| DateTime | `(Settings.now = () => Date.UTC(2020,1,10,12), DateTime.fromObject({day:31},U))` | invalid, reason `unit out of range`, explanation `you specified 31 (of type number) as a day, which is invalid` (year and month fill from the pinned "now", February; restore `Settings.now` afterwards) |
