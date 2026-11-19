# Area 4 audit: Zones, Settings, Info, locale resolution

Source: Luxon 3.7.2 (`src/luxon.js` has `VERSION = "3.7.2"`), run with `/opt/node22/bin/node` v22.23.5, `TZ=America/New_York`.
`process.versions.icu` = **78.3**, `process.versions.tz` = **2026e**. Anything marked [ICU] depends on those versions.
Every output below was produced by test scripts in `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/a4/` (`t1.mjs` to `t7.mjs`).

Overall verdict: the report is accurate on almost everything I checked: normalizeZone table, formatOffset, FixedOffsetZone naming, LMT -296.0333, guess cache, week values, Info outputs. The problems are one wrong quirk (25), one over-stated claim (explicit args win over `-u-`), one inaccurate claim (duck-typed zones), one scoping gap (LMT fraction only for IANA zones), and a long list of omitted behaviour.

---

## Missing items

Zone base class and errors
1. `Zone` base class: **every** getter/method throws `ZoneIsAbstractError` (message `"Zone is an abstract class"`), including `type`, `name`, `isUniversal`, `isValid`, `offset`, `offsetName`, `formatOffset`, `equals`. `ianaName` is the only member with a body (`return this.name`), so on a bare `Zone` it also throws. `ZoneIsAbstractError` extends `LuxonError` and is `instanceof Error`. `Zone` is exported from `luxon.js`, but **no error class is exported** (`Object.keys(luxon)` = `DateTime,Duration,FixedOffsetZone,IANAZone,Info,Interval,InvalidZone,Settings,SystemZone,VERSION,Zone`). The report's 1.18 lists it without saying so.
2. Duck-typed custom zone: `normalizeZone` only checks `typeof input==="object" && "offset" in input && typeof input.offset==="function"`. A plain `{offset(){}}` is returned as-is, but a DateTime built on it is invalid unless `zone.isValid` is truthy (see Corrections C3).
3. `InvalidZone` only comes from `normalizeZone` for non-string, non-number, non-Zone, non-duck input (`true`, `{}`, `[]`, `{offset:1}`, `new Date(0)`, `new String("UTC")`). An unknown **string** gives an IANAZone with `isValid=false`, not an InvalidZone. DateTime reports `invalidReason "unsupported zone"`, explanation `the zone "blorp" is not supported` (for `{}`: `the zone "[object Object]" is not supported`).
4. `normalizeZone(number)` never yields InvalidZone: `NaN`, `Infinity` and `1.5` give a `FixedOffsetZone` with `isValid=false` (names `UTC-NaN`, `UTC+Infinity`, `UTC+0:1`). `0` and `-0` give the `utcInstance` singleton. Any integer is valid with no range check (`1000000` is `UTC+16666:40`).
5. String path of `normalizeZone`: the regex runs on the **lowercased** input; `FixedOffsetZone.parseSpecifier` has no range check (`UTC+24`, `UTC+99` valid; `UTC+1:60` is 120 min; `UTC+1:99` is 159 min); exactly 1-2 hour digits (`UTC+100` falls through to a failing IANA lookup); the minute group needs exactly 2 digits. The result is **always a fresh FixedOffsetZone**, never the `utcInstance` singleton, even for `UTC`, `UTC+0`, `UTC-0`. For `"UTC-0"` the stored offset is `-0` (`Object.is(offset,-0)`), because `signedOffset` preserves the sign of `-0`. `FixedOffsetZone.instance(-0)` returns the singleton because `-0 === 0`.
6. `FixedOffsetZone` constructor accepts anything (`new FixedOffsetZone("CDT").isValid === false`). `name` and `ianaName` of non-integer or NaN offsets still print (`UTC+0:5` / `Etc/GMT-0:5`; `UTC-NaN` / `Etc/GMT-NaN`). `FixedOffsetZone.offset()` and `offsetName()` ignore all arguments. `formatOffset(ts,fmt)` ignores `ts`; a bad or undefined `fmt` throws `RangeError("Value <fmt> is out of range for property format")`.
7. `IANAZone` details not in the inventory:
   - `isValid` is a boolean field set once in the constructor.
   - `ianaName` is inherited: it returns `name`, the input string (case-fixed only), not the canonical id.
   - Falsy names (`""`, `null`, `undefined`, `0`) make `normalizeZone` return `null`, so they are invalid. `IANAZone.isValidZone(4)`, `{}`, `false`, `[]` are false.
   - `IANAZone.normalizeZone` does `new Intl.DateTimeFormat("en-US",{timeZone}).resolvedOptions().timeZone` in try/catch, so it coerces arrays (`["America/New_York"]` becomes `"America/New_York"`), but `new IANAZone([..])` throws `TypeError: name.toLowerCase is not a function` (it calls `name.toLowerCase()`).
   - `create()` caches by exact input string: `create("utc") !== create("UTC")`, but `.equals()` is true when the display names are equal.
   - `equals` compares `type` and `name` strings only: `Asia/Calcutta` vs `Asia/Kolkata` is false, `Etc/GMT` vs `etc/gmt` is false.
   - `offsetName` on an invalid zone **throws** `RangeError: Invalid time zone specified: blorp` (it is not null). An invalid `format` throws a RangeError. An undefined `format` returns `null` (no `timeZoneName` part).
   - `IANAZone.resetCache()` clears two caches: the zone cache and the per-zone `Intl.DateTimeFormat` cache used by `offset()`.
8. IANA name canonicalisation (the rule): `name` = Intl canonical id **iff** it equals the input case-insensitively, otherwise the input unchanged. Examples [ICU]: `utc` becomes `UTC`; `Etc/GMT`, `etc/gmt`, `Asia/Kolkata`, `Europe/Kyiv`, `EST5EDT` and `US/Eastern` stay as typed, while `normalizeZone` returns `UTC`, `UTC`, `Asia/Calcutta`, `Europe/Kiev`, `EST5EDT`, `America/New_York`. Also `CET` normalizes to `Europe/Brussels`, `+0530` to `+05:30`. `Etc/GMT+13` and `Etc/GMT-15` are invalid; `Etc/GMT+12` and `Etc/GMT-14` are valid. `GMT+2` and `GMT-2` are invalid; `GMT+0` and `GMT0` are valid.
9. `SystemZone`: `name` is re-evaluated on every access (live `Intl` read, not cached). `offset(ts)` is `-new Date(ts).getTimezoneOffset()`, which V8 returns as an **integer** number of minutes even for LMT (see C4). `offset(NaN)` is NaN.
10. `Settings.defaultZone` exact semantics:
    - The setter stores the raw value with no validation or normalization.
    - The getter runs `normalizeZone(stored, SystemZone.instance)` on every call. `null`, `undefined`, `"default"` (any case), `"local"` and `"system"` all give `SystemZone.instance`.
    - `0` gives the UTC singleton, `330` a `UTC+5:30` FixedOffsetZone, a Zone object is returned as-is.
    - An unknown string or `""` gives an invalid IANAZone, and `5.5` an invalid FixedOffsetZone. After either, `DateTime.local()`, `DateTime.now()`, `fromMillis(0)`, `fromObject({})` are all **invalid** (`unsupported zone`). The getter never throws.
    - Object identity: IANA strings return the cached IANAZone (same object each call); `"utc+3"`, `330`, `{}` give a new object each call.
11. `Settings.resetCaches()` is exactly: `Locale.resetCache()` (system-locale string, Intl.DateTimeFormat, NumberFormat, RelativeTimeFormat, `resolvedOptions`, week-info caches); `IANAZone.resetCache()`; `DateTime.resetCache()` (`zoneOffsetTs=undefined`, guess-cache cleared); `resetDigitRegexCache()`. It does **not** clear the `Intl.ListFormat` cache (`intlLFCache`), does not reset any Settings value (verified: `defaultLocale` and `twoDigitCutoffYear` survive), and does not clear per-Locale-instance caches (`monthsCache` etc.). After it `IANAZone.create(x)` returns a new object (verified false identity).
12. `Settings.twoDigitCutoffYear` setter is literally `value % 100` with JS semantics: negative stays negative (`-1`), fractions kept (`60.5`), numeric strings coerced (`"70"` to 70), `null` to 0, `true` to 1, `undefined`/`"abc"` to NaN. Parser rule (`untruncateYear`): `y>99 ? y : (y > cutoff ? 1900+y : 2000+y)`.
13. `Settings.defaultWeekSettings` setter (via `validateWeekSettings`):
    - `null`/`undefined` store `null`.
    - Non-object (`""`, `5`, `true`, function) throws `InvalidArgumentError("Week settings must be an object")`.
    - Arrays and objects failing the field checks throw `InvalidArgumentError("Invalid week settings")`.
    - Accepted: `weekend` empty, duplicated or unsorted; `minimalDays` 1..7 inclusive (7 allowed); extra props ignored.
    - It stores a **copy** with only `{firstDay,minimalDays,weekend}` and the weekend array copied, so later mutation of the caller's object has no effect.
    - A failed set leaves the old value.
    - `DateTime.local(...,{weekSettings:<bad>})` **throws** (not an invalid DateTime) because `Locale.create` validates.
14. `Settings.now` must be a function; assigning `5` makes `DateTime.now()` throw `TypeError: Settings.now is not a function`. A fractional return value (1.7) is accepted unchanged (`toMillis()` 1.7).
15. `Info.hasDST`:
    - Invalid zones return **true** (`"blorp"`, `"Europe/Andora"`, `InvalidZone`): the DateTime is invalid, both offsets are NaN, `NaN !== NaN`. The luxon test titled "Europe/Andora returns true" passes only because of this typo.
    - `hasDST(null)` throws `TypeError` (default param only fires for `undefined`).
    - A number or fixed zone gives false; `"system"` evaluates the host zone.
    - The answer depends on `Settings.now()`: it compares December and June of the *current year* only (`America/Sao_Paulo` is true when now is 2010, false in 2026).
16. `Info.getStartOfWeek/getMinimumDaysInFirstWeek/getWeekendWeekdays` use `Locale.create(locale)`, so `Settings.defaultLocale` and `Settings.defaultWeekSettings` apply. An invalid locale throws `RangeError: Incorrect locale information provided`. Week info is read from the *parsed* locale string (without `-x-`), so `-u-fw-` is honoured [ICU]: `en-US-u-fw-mon` gives `[1,1,[6,7]]`.
17. `Info.months/monthsFormat` quirks:
    - For `ja`/`ja-*` locales a special case disables `format` mode and takes the whole `Intl.format()` string, so `months` equals `monthsFormat` and even `numeric`/`2-digit` carry the suffix (`1月`, `01月`).
    - The `outputCalendar` default `"gregory"` is passed explicitly, so it **overrides `Settings.defaultOutputCalendar`** (islamic default ignored); `outputCalendar:null` lets the default through. `weekdays` passes `null`, `eras` forces `"gregory"`, `meridiems` passes nothing.
    - Unknown lengths: English mode returns **null** (`Info.months("blorp",{locale:"en"})`, `Info.weekdays("2-digit")`, `Info.eras("blorp")`); Intl mode throws RangeError (`Value blorp out of range for Intl.DateTimeFormat options property month`).
    - English `Info.weekdays("numeric")` works (`["1",…,"7"]`); Intl mode throws RangeError for it (`weekdays("numeric",{locale:"fr"})`). The inventory lists only narrow/short/long.
18. `Locale.create`/`parseLocaleString` details beyond §2.5:
    - `""` is treated as unspecified (falsy).
    - `-x-` is stripped even without `-u-`; `specifiedLocale` keeps the original string including `-x-`.
    - When `-u-` is present, `resolvedOptions()` **always** supplies a numberingSystem and calendar, so `en-US-u-ca-islamic` yields `numberingSystem "latn"` and `en-US-u-nu-arab` yields `outputCalendar "gregory"` (not null), which makes `listingMode()` `"intl"` even for `en-US-u-ca-gregory`.
    - The `-u-` search is case-sensitive (`EN-US-U-CA-ISLAMIC` is not parsed).
    - If Intl rejects the full string, the code retries with the `-u-…` part cut off (`en-u-ca-gregory-u-nu-latn` becomes locale `en`, ns `latn`, cal `gregory`). If that also fails, creation throws.
    - Locale strings without `-u-` are never validated at creation; the RangeError surfaces on first Intl use (`DateTime.fromMillis(0,{locale:"not a locale"}).isValid === true`, `.toFormat("MMM")` throws).
    - `Locale.clone` empty test is `Object.getOwnPropertyNames(alts).length===0`, so `{locale:undefined}` is *not* empty (builds a new Locale, re-reading `Settings.defaultLocale` when nothing specified). `clone` re-uses `specifiedLocale` (not the resolved system locale), so an unspecified locale stays "unspecified". `equals()` ignores weekSettings.
19. `PolyDateFormatter` fixed-zone rule, precisely: `Etc/GMT±N` is used only when offset is nonzero **and** `IANAZone.create("Etc/GMT"+…).valid`, i.e. whole-hour offsets from -12h to +14h [ICU]. Otherwise (zero offset, half-hours, UTC-13, UTC+15…) format in `"UTC"` after shifting the wall time and replace the `timeZoneName` part with `zone.offsetName(ts,{locale,format})`. With the `Etc/GMT` route the label comes from Intl (`GMT+3` short, `GMT+03:00` long), **not** the zone's own `UTC+3`. An explicit `timeZone` in the options disables all of this.
20. `Intl` week-info fallback fills **all** of `firstDay/minimalDays/weekend` from `fallbackWeekSettings` when `minimalDays` is absent (not only `minimalDays`).

---

## Corrections

**C1. Quirk 25 (and 2.5 wording): "`isEnglish()` lowercases only the first two checks"**
Source `src/impl/locale.js:528-534`:
```
this.locale === "en"                                   // case-sensitive
|| this.locale.toLowerCase() === "en-us"                // only this one lowercases
|| getCachedIntResolvedOptions(this.intl).locale.startsWith("en-us")
```
The third clause compares against lowercase `"en-us"`, but `resolvedOptions().locale` is canonical (`"en-US"`), so it is **dead code** here: `new Intl.DateTimeFormat("en-us").resolvedOptions().locale` is `"en-US"`.
Verified `Locale.create(x).isEnglish()`:
`en` true, `EN` **false**, `en-US` true, `en-us` true, `EN-US` true, `eN-uS` true, `en-US-u-ca-gregory` false, `en-Latn-US` false, `en-GB` false, `en-CA` false, `en-US-posix` false, `en-US-x-foo` true (x-part stripped).
Correct statement: exact `"en"` or case-insensitive `"en-us"` (after `-x-` removal); a plain region-less `EN` fails.

**C2. §2.5 step 4: "explicit args win over `-u-` values"**
True for the stored fields (`numberingSystem`, `outputCalendar`) but **not** for the effective Intl behaviour. `intlConfigString` appends `-ca-X`/`-nu-Y` *after* the locale's own `-u-` section, and ICU takes the first occurrence.
```
Locale.create("en-US-u-nu-arab","latn").intl  = "en-US-u-nu-arab-ca-gregory-nu-latn"
Info.months("numeric",{locale:"en-US-u-nu-arab", numberingSystem:"latn"}).slice(0,3)  = ["١","٢","٣"]
Info.months("long",{locale:"en-US-u-ca-islamic", outputCalendar:"hebrew"}).slice(0,2) = ["Muharram","Safar"]
DateTime.fromMillis(0,{zone:"utc",locale:"en-US-u-nu-arab",numberingSystem:"latn"}).toLocaleString() = "١/١/١٩٧٠"
```
A port that builds the Intl string must keep duplicate keys in the same order and let the first win (or drop later duplicates deliberately and document it).

**C3. §1.15 L281 "Custom user zones accepted anywhere a zone is (duck-typed: object with `offset` function)"**
`normalizeZone` accepts it, but `DateTime` rejects it unless `zone.isValid` is truthy (`datetime.js:560` `!zone.isValid ? unsupportedZone`).
```
DateTime.fromMillis(0,{zone:{offset:()=>60}})              -> isValid false, invalidReason "unsupported zone"
DateTime.fromMillis(0,{zone:{offset:()=>60,isValid:true}}) -> valid, toISO "1970-01-01T01:00:00.000+01:00"
```

**C4. §3.3 / quirk 5: fractional LMT offsets**
Correct for `IANAZone`, but not for the default `SystemZone`: it uses `getTimezoneOffset()`, which V8 rounds to an integer.
```
IANAZone.create("America/New_York").offset(Date.UTC(1800,0,1))   = -296.03333333333336
SystemZone.instance.offset(Date.UTC(1800,0,1))                    = -296        (TZ=America/New_York)
new Date(Date.UTC(1800,0,1)).getTimezoneOffset()                  = 296
DateTime.fromObject({year:1800},{zone:"system"}).toMillis() - DateTime.fromObject({year:1800},{zone:"America/New_York"}).toMillis() = -2000
```
So with system zone = New York, pre-1883 instants differ by 2 s from the same zone named explicitly. A port that implements SystemZone with the tz engine would be *more* exact than Luxon. The report's numbers (-296.0333, Amsterdam `+0:17`) are otherwise confirmed; Amsterdam 1800 is `17.5` here (tz 2026e links Amsterdam to Brussels) [ICU].

**C5. §6.1 table row for `"UTC+0"`/`"UTC-0"` → UTC**
The result is a new `FixedOffsetZone` (name `"UTC"`, `equals(utcInstance)` true) and not `FixedOffsetZone.utcInstance`; for `"UTC-0"` the offset is `-0`. `Info.normalizeZone("UTC+0")===FixedOffsetZone.utcInstance` is `false`; `Info.normalizeZone(0)===utcInstance` is `true`.

**C6. §2.4 `resetCaches` line** says it clears "Locale caches (Intl objects, system locale)". It does not clear the ListFormat cache (see Missing 11).

**C7. §1.17 L312 and §6.2: `Info.weekdays` lengths "narrow, short, long"**
English mode also accepts `numeric` (`["1","2","3","4","5","6","7"]`); see Missing 17.

**C8. §6.2 `Info.hasDST`: "NY true; Tokyo false; UTC false."** correct, but incomplete: invalid zone strings return true (Missing 15). Quirk 19 (a string works only because `"str".isUniversal` is undefined) is also correct.

**C9. §6.1 Custom-zone `toLocaleString` sentence / §5.13 line 1363**: "whole-hour offsets" should read "whole-hour offsets with a valid `Etc/GMT±N` (from -12 to +14)". Outside that, `UTC-13` prints `UTC-13` and `UTC+15` prints `UTC+15` (Missing 19).

Everything else I checked matches: §6.1 table rows (`Z` invalid, `EST`/`EST5EDT`/`Etc/GMT-14`/`Asia/Calcutta` valid, `+05:00` accepted by ICU 78 [ICU], `90` to `UTC+1:30`), `formatOffset` description, FixedOffsetZone naming and `ianaName` (`Etc/GMT+5:30`, quirk 24), `parseSpecifier("UTC+6:30:00")` null, the Settings defaults table, `Settings.defaultZone="utc+3"`, guess-cache behaviour, week values (en-US 7/1/[6,7], de-DE 1/4, he [5,6], ar-EG firstDay 6), `Info.months("short",{locale:"fr-CA"})[0]` = `janv.`, `ar` numeric `1`, islamic `Muharram`, `weekdays fr-CA short` `lun.`, eras en and fr long, meridiems de `["AM","PM"]`, `Info.features()`.

---

## Extra edge cases

In the table `NY` = `IANAZone.create("America/New_York")`. All rows were executed; "expected" is the observed output. [ICU] = depends on ICU 78.3 / tz 2026e. `nz(x)` = `Info.normalizeZone(x)`.

| area | expression | expected |
|---|---|---|
| Zones/Settings/Info | `nz("UTC+0:30")` | FixedOffsetZone, name `"UTC+0:30"`, offset 30 |
| Zones/Settings/Info | `nz("utc-00:30")` | FixedOffsetZone, name `"UTC-0:30"`, offset -30 (minutes take sign of the hours, even `-00`) |
| Zones/Settings/Info | `nz("UTC-0").offset()`, `nz("UTC+0")===FixedOffsetZone.utcInstance` | `-0` (`Object.is(-0)`), name `"UTC"`; identity check `false` |
| Zones/Settings/Info | `nz("UTC+5:07")`, `nz("utc+5:7")`, `nz("utc+")`, `nz("UTC +3")`, `nz("UTC+3:30:00")` | `UTC+5:7` offset 307; the other four are IANAZone with `isValid false`, offset NaN (name = input as typed) |
| Zones/Settings/Info | `nz("UTC+24").offset(0)`, `nz("UTC+99").offset(0)`, `nz("UTC+1:60").offset(0)`, `nz("UTC+1:99").offset(0)`, `nz("UTC+100").isValid` | 1440, 5940, 120, 159, `false` (no range checks; 3-digit hours fail the regex) |
| Zones/Settings/Info | `nz("Etc/GMT+12").offset(0)`, `nz("Etc/GMT-14").offset(0)`, `nz("Etc/GMT+13").isValid`, `nz("Etc/GMT-15").isValid` [ICU] | -720, 840, `false`, `false` |
| Zones/Settings/Info | `nz("")` and `nz("  ")` | IANAZone, `isValid false`, name `""` / `"  "`, offset NaN (not the default zone) |
| Zones/Settings/Info | `nz(0)===FixedOffsetZone.utcInstance`; `nz(90).name`; `nz(1.5)`; `nz(NaN).name`; `nz(3).name` | `true`; `"UTC+1:30"`; FixedOffsetZone `isValid false`, name `"UTC+0:1"`; `"UTC-NaN"`, `isValid false`; `"UTC+0:3"` |
| Zones/Settings/Info | `nz(true).type`, `nz({offset:1}).type`, `nz([]).type`, `nz(new Date(0)).type` | all `"invalid"` (InvalidZone; only an `offset` *function* passes the duck check) |
| Zones/Settings/Info | `FixedOffsetZone.parseSpecifier(x)` for `"UTC"`, `"utc"`, `"UTC-0:30"`, `"UTC+6:30:00"`, `"UTC+5:7"`, `""`, `undefined`, `"foo"` | name `"UTC"` (offset 0, not singleton); `"UTC"`; name `"UTC-0:30"` offset -30; `null`; `null`; `null`; `null`; `null` |
| Zones/Settings/Info | `FixedOffsetZone.instance(o).formatOffset(0, "narrow"/"short"/"techie")` for o = -30, -330, 307, 5.5, 0, -0 | `-0:30 -00:30 -0030`; `-5:30 -05:30 -0530`; `+5:7 +05:07 +0507`; `+0:5 +00:05 +0005`; `+0 +00:00 +0000`; `+0 +00:00 +0000` (negative zero prints `+`) |
| Zones/Settings/Info | `FixedOffsetZone.instance(-296.0333333333336).formatOffset(0,"short")`; `…(60).formatOffset(0,"long")` | `"-04:56"` (truncation); throws `RangeError: Value long is out of range for property format` |
| Zones/Settings/Info | `FixedOffsetZone.instance(o)` then `.name`, `.ianaName`, `.isValid` for o = -30, 330, 180, 5.5 | `UTC-0:30 / Etc/GMT+0:30 / true`; `UTC+5:30 / Etc/GMT-5:30 / true`; `UTC+3 / Etc/GMT-3 / true`; `UTC+0:5 / Etc/GMT-0:5 / false` |
| Zones/Settings/Info | `IANAZone.create(n).offset(Date.UTC(1800,0,1))` for America/New_York, Europe/Amsterdam, Europe/Paris, Europe/London, Asia/Kolkata [ICU/tz] | `-296.03333333333336`, `17.5`, `9.35`, `-1.25`, `353.46666666666664`; `IANAZone.create("Africa/Monrovia").offset(Date.UTC(1950,0,1))` = `-44.5` |
| Zones/Settings/Info | `NY.offset(Date.UTC(1883,10,18,16))` and `NY.offset(Date.UTC(1883,10,18,17))` | `-296.03333333333336`, then `-300` (transition at 17:00:00Z) |
| Zones/Settings/Info | `NY.offset(NaN)`, `NY.offset(8.64e15)`, `NY.offset(8.64e15+1)`; `IANAZone.create("blorp").offset(0)` | NaN, `-240`, NaN; NaN |
| Zones/Settings/Info | `[IANAZone.create(n).name, IANAZone.normalizeZone(n)]` for `"utc"`, `"etc/gmt"`, `"Asia/Kolkata"`, `"Europe/Kyiv"`, `"US/Eastern"`, `"CET"`, `"+0530"` [ICU] | `["UTC","UTC"]`, `["etc/gmt","UTC"]`, `["Asia/Kolkata","Asia/Calcutta"]`, `["Europe/Kyiv","Europe/Kiev"]`, `["US/Eastern","America/New_York"]`, `["CET","Europe/Brussels"]`, `["+0530","+05:30"]` |
| Zones/Settings/Info | `IANAZone.create("utc")===IANAZone.create("UTC")`; `IANAZone.create("Asia/Calcutta").equals(IANAZone.create("Asia/Kolkata"))`; `IANAZone.create("america/new_york").equals(IANAZone.create("America/New_York"))` | `false`; `false`; `true` |
| Zones/Settings/Info | `IANAZone.isValidZone` on `4`, `{}`, `undefined`, `false`, `[]`; `IANAZone.normalizeZone(["America/New_York"])`; `new IANAZone(["America/New_York"])` | all false; `"America/New_York"`; throws `TypeError: name.toLowerCase is not a function` |
| Zones/Settings/Info | `NY.offsetName(Date.UTC(2020,6,1), {format, locale})` for (short,en-US), (long,en-US), (short,fr), (long,fr), (short,de), (long,ja) [ICU] | `EDT`, `Eastern Daylight Time`, `UTC−4` (U+2212 minus), `heure d’été de l’Est nord-américain`, `GMT-4`, `米国東部夏時間` |
| Zones/Settings/Info | `IANAZone.create("Europe/Paris").offsetName(0,{format:"short",locale:"en-US"})`; same with `{format:"long",locale:"fr"}` [ICU] | `GMT+1`; `heure normale d’Europe centrale` |
| Zones/Settings/Info | `DateTime.fromMillis(0,{zone:"utc+5:30"})` `.offsetNameShort`, `.offsetNameLong`; `FixedOffsetZone.instance(330).offsetName(0,{format:"long",locale:"fr"})` | `"UTC+5:30"`, `"UTC+5:30"`; `"UTC+5:30"` (fixed ignores format and locale) |
| Zones/Settings/Info | `IANAZone.create("blorp").offsetName(0,{format:"short",locale:"en-US"})`; `NY.offsetName(0,{format:"blorp",locale:"en-US"})`; `NY.offsetName(0,{locale:"en-US"})` | throws `RangeError: Invalid time zone specified: blorp`; throws `RangeError: Value blorp out of range for Intl.DateTimeFormat options property timeZoneName`; `null` |
| Zones/Settings/Info | `Info.hasDST("blorp")`, `Info.hasDST("Europe/Andora")`, `Info.hasDST(60)`, `Info.hasDST(null)`, `Info.hasDST("Asia/Tokyo")` | `true`, `true`, `false`, throws `TypeError: Cannot read properties of null (reading 'isUniversal')`, `false` |
| Zones/Settings/Info | `Settings.now=()=>Date.UTC(2010,5,1); Info.hasDST("America/Sao_Paulo")` vs. now 2026-11-19 | `true`; `false` (depends on the year of `Settings.now()`) |
| Zones/Settings/Info | after `Settings.defaultZone = v`, `Settings.defaultZone` type/name for v = `"blorp"`, `""`, `null`, `"default"`, `"local"`, `0`, `330`, `5.5`, `{}` | invalid IANAZone; invalid IANAZone; system; system; system; fixed `UTC`; fixed `UTC+5:30`; fixed invalid (`UTC+0:5`); InvalidZone. With `"blorp"`/`""`/`5.5`/`{}`: `DateTime.local().isValid` is `false` (`unsupported zone`) |
| Zones/Settings/Info | `Settings.defaultZone="utc+3"; Settings.defaultZone===Settings.defaultZone`; same with `"Asia/Tokyo"` | `false`; `true` (IANA zones cached, parsed fixed zones rebuilt on each get) |
| Zones/Settings/Info | `Settings.twoDigitCutoffYear = v; Settings.twoDigitCutoffYear` for 2050, 100, 160, -1, "70", 60.5, null, undefined, true | 50, 0, 60, -1, 70, 60.5, 0, NaN, 1 |
| Zones/Settings/Info | `fromFormat(y,"yy",{zone:"utc"}).year` with cutoff 60 for `"59","60","61","00","99"`; with cutoff 0 for `"00","01","99"`; with cutoff 30 for `"29","30","31"` | 2059, 2060, 1961, 2000, 1999; 2000, 1901, 1999; 2029, 2030, 1931 |
| Zones/Settings/Info | `Settings.defaultWeekSettings = v` for `{firstDay:0,minimalDays:1,weekend:[6]}`, `{firstDay:1,minimalDays:0,weekend:[6]}`, `[]`, `{}`, `{firstDay:1,minimalDays:1,weekend:["6"]}`, `{firstDay:1,minimalDays:1,weekend:[8]}`, `{firstDay:1.5,minimalDays:1,weekend:[6]}` | all throw `InvalidArgumentError: Invalid week settings` |
| Zones/Settings/Info | `Settings.defaultWeekSettings = v` for `""`, `5`, `true`, `()=>1`; and for `undefined` | throw `InvalidArgumentError: Week settings must be an object`; `undefined` stores `null` |
| Zones/Settings/Info | `Settings.defaultWeekSettings = v` for `{firstDay:1,minimalDays:7,weekend:[6]}`, `{firstDay:1,minimalDays:1,weekend:[6,6,7]}`, `{firstDay:1,minimalDays:1,weekend:[]}`, `{firstDay:1,minimalDays:1,weekend:[7,6]}` | all accepted and stored unchanged (7 allowed for minimalDays; duplicates, empty and unsorted weekend allowed) |
| Zones/Settings/Info | `DateTime.local(2022,1,1,{locale:"en-US",weekSettings:{firstDay:9,minimalDays:1,weekend:[1]}})` | throws `InvalidArgumentError: Invalid week settings` (not an invalid DateTime) |
| Zones/Settings/Info | `[Info.getStartOfWeek({locale:l}), Info.getMinimumDaysInFirstWeek({locale:l}), Info.getWeekendWeekdays({locale:l})]` for en-US, de-DE, he, ar-EG, fa, en-GB, en-AU, hi-IN, ps-AF, en-US-u-fw-mon [ICU] | `[7,1,[6,7]]`, `[1,4,[6,7]]`, `[7,1,[5,6]]`, `[6,1,[5,6]]`, `[6,1,[5]]`, `[1,4,[6,7]]`, `[1,1,[6,7]]`, `[7,1,[7]]`, `[6,1,[4,5]]`, `[1,1,[6,7]]` |
| Zones/Settings/Info | `Info.getStartOfWeek({locale:"not a locale"})` | throws `RangeError: Incorrect locale information provided` |
| Zones/Settings/Info | `Info.months(len,{locale:"ja"})` for numeric, 2-digit, long; `Info.monthsFormat("long",{locale:"ja"})[0]` | `1月…12月`; `01月…12月`; `1月…12月`; `1月` (same as `months`) |
| Zones/Settings/Info | `Info.months("short",{locale:"fr"})[6]` vs `{locale:"fr-CA"}`; `Info.months("short",{locale:"en-GB"})[8]`; `Info.months("short",{locale:"es"})[8]`; `Info.months("short",{locale:"pt"})[4]` [ICU] | `juil.` vs `juill.`; `Sept`; `sept`; `mai.` |
| Zones/Settings/Info | `Info.months("numeric",{locale:"ar"})[0]`, `…{locale:"ar-EG"}[0]`, `…{locale:"en",numberingSystem:"beng"}[0]`, `…{locale:"ar",numberingSystem:"latn"}[0]` [ICU] | `1`, `١`, `১`, `1` |
| Zones/Settings/Info | `Info.monthsFormat("long",{locale:l})[0]` vs `Info.months("long",{locale:l})[0]` for ru, pl, fi, cs, ca, el [ICU] | `января/январь`, `stycznia/styczeń`, `tammikuuta/tammikuu`, `ledna/leden`, `de gener/gener`, `Ιανουαρίου/Ιανουαρίου` |
| Zones/Settings/Info | `Info.monthsFormat("numeric",{locale:"ru"})[0]`, `Info.monthsFormat("short",{locale:"fi"})[0]`, `Info.monthsFormat("2-digit",{locale:"en"})[0]`, `Info.months("numeric",{locale:"ru"})[0]` [ICU] | `01`, `1`, `01`, `1` |
| Zones/Settings/Info | `Info.weekdays(len,{locale:l})` for (short,ru), (short,de), (short,zh), (narrow,zh), (long,ja), (narrow,fr) | `пн вт ср чт пт сб вс`; `Mo Di Mi Do Fr Sa So`; `周一 … 周日`; `一 二 三 四 五 六 日`; `月曜日 … 日曜日`; `L M M J V S D` |
| Zones/Settings/Info | `Info.weekdaysFormat("long",{locale:"fi"})[0]` vs `Info.weekdays("long",{locale:"fi"})[0]`; `Info.weekdays("numeric",{locale:"en"})`; `Info.weekdays("numeric",{locale:"fr"})`; `Info.weekdays("2-digit",{locale:"en"})` | `maanantaina` vs `maanantai`; `["1","2","3","4","5","6","7"]`; throws RangeError (`Value numeric out of range for Intl.DateTimeFormat options property weekday`); `null` |
| Zones/Settings/Info | `Info.months("blorp",{locale:"en"})`; `Info.months("blorp",{locale:"fr"})`; `Info.eras("blorp",{locale:"en"})` | `null`; throws `RangeError: Value blorp out of range for Intl.DateTimeFormat options property month`; `null` |
| Zones/Settings/Info | `Info.meridiems({locale:l})` for ja, es, hi, sv, en-GB, ar, fi, my [ICU] | `["午前","午後"]`, `["a. m.","p. m."]`, `["am","pm"]`, `["fm","em"]`, `["am","pm"]`, `["ص","م"]`, `["ap.","ip."]`, `["နံနက်","ညနေ"]` |
| Zones/Settings/Info | `Info.eras(len,{locale:l})` for (narrow,en), (short,fr), (narrow,fr), (short,de), (narrow,ja), (short,en-US-u-ca-islamic) [ICU] | `["B","A"]`, `["av. J.-C.","ap. J.-C."]`, `["av. J.-C.","ap. J.-C."]`, `["v. Chr.","n. Chr."]`, `["BC","AD"]`, `["AH","AH"]` |
| Zones/Settings/Info | `Info.months("long",{locale:"en"})[0]` with `Settings.defaultOutputCalendar="islamic"`; same with `outputCalendar:null` | `January` (Info passes `"gregory"` explicitly); `Muharram` |
| Zones/Settings/Info | `Locale.create(l)` for `"en-US-u-ca-islamic"` and `"en-US-u-nu-arab"`: `{numberingSystem, outputCalendar, intl}` | `latn / islamic / en-US-u-ca-islamic-ca-islamic-nu-latn`; `arab / gregory / en-US-u-nu-arab-ca-gregory-nu-arab` |
| Zones/Settings/Info | `Locale.create(l).isEnglish()` for `"EN"`, `"EN-US"`, `"en-US-x-foo"`, `"en-US-u-ca-gregory"`, `"en-GB"` | `false`, `true`, `true`, `false`, `false` |
| Zones/Settings/Info | `Locale.create("EN-US-U-CA-ISLAMIC")`; `Locale.create("en-u-ca-gregory-u-nu-latn")` | locale kept verbatim, ns and cal `null` (uppercase `-U-` not parsed); locale `"en"`, ns `latn`, cal `gregory` (fallback strips the `-u-` part) |
| Zones/Settings/Info | `Locale.create("en_US").isEnglish()`; `DateTime.fromMillis(0,{locale:"not a locale"}).isValid`; `….toFormat("MMM")` | throws `RangeError: Incorrect locale information provided`; `true`; throws the same RangeError |
| Zones/Settings/Info | `DateTime.fromMillis(Date.UTC(2014,7,6,13,7),{zone:z,locale:"en-US"}).toLocaleString(DateTime.DATETIME_FULL)` for z = utc+3, utc-13, utc+14, utc+15, utc+5:30, utc [ICU] | `August 6, 2014 at 4:07 PM GMT+3`; `… 12:07 AM UTC-13`; `August 7, 2014 at 3:07 AM GMT+14`; `August 7, 2014 at 4:07 AM UTC+15`; `August 6, 2014 at 6:37 PM UTC+5:30`; `August 6, 2014 at 1:07 PM UTC` |
| Zones/Settings/Info | same instant, zone `utc+3`, options `{hour:"numeric",timeZoneName:"long"}` and `"short"`; zone `utc+5:30` with `"long"` [ICU] | `4 PM GMT+03:00`; `4 PM GMT+3`; `6 PM UTC+5:30` |
| Zones/Settings/Info | `DateTime.fromMillis(0,{zone:z}).toISO()` for `"utc"`, `"UTC+0"`, `"UTC-0"`, `IANAZone.create("UTC")`, `"Etc/UTC"` | `…Z`, `…Z`, `…Z`, `…+00:00`, `…+00:00`; `isOffsetFixed` is false for the IANA ones (also for `"Etc/GMT-14"`) |
| Zones/Settings/Info | `DateTime.fromMillis(0,{zone:"utc+99"})` | valid, `offset` 5940, `toISO` `1970-01-05T03:00:00.000+99:00` |
| Zones/Settings/Info | `Settings.resetCaches()` timing: `Settings.resetCaches(); Settings.now=()=>Date.UTC(2017,0,15); a=DateTime.local(2017,11,5,1,30,{zone:"America/New_York"}).offset; Settings.now=()=>Date.UTC(2017,6,15); b=(same).offset; Settings.resetCaches(); c=(same).offset` | `a=-300, b=-300, c=-240` (the guess is frozen until a reset) |
| Zones/Settings/Info | `Settings.now = 5; DateTime.now()` | throws `TypeError: Settings.now is not a function` |
