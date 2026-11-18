# Luxon v3.x research report (for a Rust port with >90% feature parity)

## 0. Scope, sources, conventions

- **Subject:** Luxon **3.7.2** (latest 3.x as of this research, `moment/luxon` `master`, `src/luxon.js` exports `VERSION = "3.7.2"`).
- **Sources used:** the real repository was cloned (`git clone --depth 1 https://github.com/moment/luxon`) and **every file in `src/` was read** (`datetime.js` 2642 lines, `duration.js`, `interval.js`, `info.js`, `settings.js`, `zone.js`, `zones/*`, `impl/*`), plus `docs/*.md` (math, zones, validity, parsing, formatting, intl, calendars) and the test suite (`test/**`). Algorithms below are transcribed from the source, not from memory.
- **Verification:** all "expected output" values in this report were produced by **running the actual Luxon source** under Node 22.23.5 (ICU 78.3, tzdata 2026e) with `TZ=America/New_York`, system locale `en-US`, unless stated otherwise. Values marked *(doc)* are quoted from Luxon docs/tests.
- "now" in examples where it matters was pinned with `Settings.now = () => Date.UTC(2020,6,15,12,34,56,789)` (2020-07-15T12:34:56.789Z) unless noted.
- Notation: `ts` = epoch milliseconds (JS number, i.e. f64 holding an integer). `o`/offset = minutes east of UTC (JS number; can be fractional for LMT, see 3.3). "Local TS" = the wall-clock time encoded as if it were UTC (`Date.UTC(y,m-1,d,h,mi,s,ms)`).
- Section 1 is the **numbered parity checklist**. Sections 2-6 are the exact rules; section 7 is the edge-case catalogue; section 8 lists runtime (Intl/tzdata) dependencies; section 9 lists quirks/bugs a port must consciously replicate or reject.

### Contents
1. Feature inventory checklist (L001–L422)
2. Units, normalization, global defaults, locale resolution
3. DateTime core algorithms (calendar primitives, DST/offset resolution, zone offsets, fromObject, set, plus/minus, startOf/endOf, diff, comparisons, week numbering, relative time, validity)
4. Duration algorithms (matrices, shiftTo, normalize/rescale, toISO, toFormat, toHuman) and 4B Interval algorithms
5. Formatting and parsing (tokenizer, toFormat/fromFormat token tables, ISO/RFC 2822/HTTP/SQL/duration/interval grammars, ISO output, locale strings)
6. Zones, Settings, Info reference
7. Edge-case catalogue with expected outputs
8. Runtime (Intl/tzdata) dependencies and what a Rust port must supply
9. Quirks and bugs
10. Implementation notes

### 0.1 Architecture in one paragraph

Luxon has three immutable value classes: **DateTime** (an instant + zone + locale config), **Duration** (an unanchored bag of unit quantities + locale + conversion matrix), **Interval** (half-open `[start, end)` pair of DateTimes). **Zones** are objects implementing `offset(ts)`; concrete classes are `IANAZone` (backed by `Intl.DateTimeFormat`), `FixedOffsetZone`, `SystemZone`, `InvalidZone`. **Settings** holds process-global defaults; **Info** offers static locale/zone queries. Internally a `Locale` object wraps `locale`, `numberingSystem`, `outputCalendar`, `weekSettings` and produces Intl formatters; English output is hard-coded (`impl/english.js`) when the locale is `en`/`en-US` with Latin digits and Gregorian calendar. Nothing ever mutates: every "setter" returns a new object. Invalid objects are values (not exceptions) unless `Settings.throwOnInvalid` is set.

### 0.2 Internal data model (what a Rust struct must hold)

**DateTime**
| field | meaning |
|---|---|
| `ts` | epoch ms (f64 integer). For invalid DTs it is `Settings.now()` at creation (irrelevant). |
| `_zone` | Zone object (invalid DTs keep the zone passed, default zone otherwise) |
| `o` | offset in minutes valid at `ts` (cached; may be fractional) |
| `c` | calendar object `{year, month, day, hour, minute, second, millisecond}` in local wall time (= `tsToObj(ts, o)`) |
| `loc` | Locale (`locale`, `numberingSystem`, `outputCalendar`, `weekSettings`, `specifiedLocale`) |
| `invalid` | `null` or `{reason, explanation}` |
| `weekData`, `localWeekData` | lazily cached ISO/local week objects |
| `_wasHole` | bool, true if created from a nonexistent (DST gap) local time |
| `isLuxonDateTime` | brand flag (`true`) |

**Duration**: `values` (map unit->number, only units that were given; insertion order preserved), `loc`, `conversionAccuracy` (`"casual"`/`"longterm"`), `matrix` (conversion table), `invalid`, `isLuxonDuration`.

**Interval**: `s`, `e` (DateTimes), `invalid`, `isLuxonInterval`.

**Locale**: `locale` (BCP-47 string, `-x-` private part stripped, `-u-` extensions resolved), `numberingSystem` (string|null), `outputCalendar` (string|null), `weekSettings` ({firstDay, minimalDays, weekend}|null), `specifiedLocale` (what the user explicitly gave, or null), `intl` (locale string with `-u-ca-…-nu-…` appended). `Locale.equals` compares **only** `locale`, `numberingSystem`, `outputCalendar` (not weekSettings).

## 1. Feature inventory checklist (parity scoring list)

**422 items (L001–L422).** Each line is one scoreable item, IDs are stable (`L###`). "→" gives the return type / key semantics; details live in later sections. Options are listed as separate items because they are separately implementable.

### 1.1 Module exports
- **L001** `VERSION` constant (string "3.7.2")
- **L002** `DateTime` class export
- **L003** `Duration` class export
- **L004** `Interval` class export
- **L005** `Info` class export
- **L006** `Settings` class export
- **L007** `Zone` abstract base class export (subclassable for custom zones)
- **L008** `FixedOffsetZone` export
- **L009** `IANAZone` export
- **L010** `InvalidZone` export
- **L011** `SystemZone` export

### 1.2 DateTime — static constructors
- **L012** `DateTime.now()` → current instant in `Settings.defaultZone`, default locale
- **L013** `DateTime.local()` with no args → now (default zone)
- **L014** `DateTime.local(year, month?, day?, hour?, minute?, second?, millisecond?)` positional components, missing lower units default to min (month/day=1, time=0)
- **L015** `DateTime.local(..., opts)` trailing options object (`zone`, `locale`, `numberingSystem`, `outputCalendar`, `weekSettings`)
- **L016** `DateTime.utc()` no args → now in UTC
- **L017** `DateTime.utc(year, ...ms, opts?)` positional components interpreted in UTC, result zone UTC
- **L018** `DateTime.fromJSDate(date, {zone, ...locOpts})` (Rust: from SystemTime / epoch) ; invalid date → invalid "invalid input"
- **L019** `DateTime.fromMillis(ms, opts)`; throws InvalidArgumentError on non-number; `|ms| > 8.64e15` → invalid "Timestamp out of range"
- **L020** `DateTime.fromSeconds(seconds, opts)` (fractional seconds allowed; throws on non-number; no range pre-check)
- **L021** `DateTime.fromObject(obj, opts)` Gregorian keys (year, month, day, hour, minute, second, millisecond)
- **L022** `fromObject` ISO-week keys (weekYear, weekNumber, weekday)
- **L023** `fromObject` ordinal keys (year, ordinal)
- **L024** `fromObject` locale-week keys (localWeekYear, localWeekNumber, localWeekday)
- **L025** `fromObject` "fill higher units from now, lower units with minimum" rule
- **L026** `fromObject` weekday + Gregorian date = validation only ("mismatched weekday")
- **L027** `fromObject` unit-name normalization (singular/plural, case-insensitive) and value coercion (numeric strings ok, booleans/""/non-finite throw)
- **L028** `fromObject` conflict errors (week + gregorian/ordinal; ordinal + month/day; ISO-week + locale-week) → ConflictingSpecificationError
- **L029** `DateTime.fromISO(text, opts)` (grammar §5.5)
- **L030** `DateTime.fromRFC2822(text, opts)` (grammar §5.7)
- **L031** `DateTime.fromHTTP(text, opts)` RFC 1123 / RFC 850 / asctime (§5.8)
- **L032** `DateTime.fromSQL(text, opts)` (§5.9)
- **L033** `DateTime.fromFormat(text, fmt, opts)` (token parser §5.3); throws if text or fmt missing
- **L034** `DateTime.fromString` deprecated alias of fromFormat
- **L035** `DateTime.fromFormatExplain(text, fmt, opts)` → debug object `{input, tokens, regex, rawMatches, matches, result, zone, specificOffset, invalidReason}`
- **L036** `DateTime.fromStringExplain` deprecated alias
- **L037** `DateTime.buildFormatParser(fmt, opts)` → reusable TokenParser (`locale`, `format`, `tokens`, `units`, `isValid`, `invalidReason`)
- **L038** `DateTime.fromFormatParser(text, parser, opts)` (throws if locale differs from parser's)
- **L039** `DateTime.invalid(reason, explanation?)` → invalid DT (throws if no reason; throws InvalidDateTimeError if throwOnInvalid)
- **L040** Parse option `zone` (interpretation zone when string has no offset AND target zone)
- **L041** Parse option `setZone` (keep the zone/offset found in the string)
- **L042** Parse/creation options `locale`, `numberingSystem`, `outputCalendar`, `weekSettings` set on the result
- **L043** `fromFormat`/`fromSQL` default to `en-US` locale when none specified (and no Settings.defaultLocale)

### 1.3 DateTime — static utilities
- **L044** `DateTime.isDateTime(o)` brand check
- **L045** `DateTime.min(...dts)` (throws if any arg not a DateTime; empty → undefined/None)
- **L046** `DateTime.max(...dts)`
- **L047** `DateTime.parseFormatForOpts(formatOpts, localeOpts)` → token string equivalent of Intl options (e.g. `"M/d/yyyyy"`)
- **L048** `DateTime.expandFormat(fmt, localeOpts)` → expands macro tokens to token string (e.g. `"D t"` → `"M/d/yyyyy h:m a"`)
- **L049** `DateTime.resetCache()` (zone-offset guess cache)

### 1.4 DateTime — preset format constants (Intl option objects)
- **L050** `DATE_SHORT` {year:numeric, month:numeric, day:numeric}
- **L051** `DATE_MED` {year:numeric, month:short, day:numeric}
- **L052** `DATE_MED_WITH_WEEKDAY` {+weekday:short}
- **L053** `DATE_FULL` {year:numeric, month:long, day:numeric}
- **L054** `DATE_HUGE` {+weekday:long}
- **L055** `TIME_SIMPLE` {hour:numeric, minute:numeric}
- **L056** `TIME_WITH_SECONDS` {hour, minute, second: numeric}
- **L057** `TIME_WITH_SHORT_OFFSET` {+timeZoneName:short}
- **L058** `TIME_WITH_LONG_OFFSET` {+timeZoneName:long}
- **L059** `TIME_24_SIMPLE` {hour, minute, hourCycle:h23}
- **L060** `TIME_24_WITH_SECONDS`
- **L061** `TIME_24_WITH_SHORT_OFFSET`
- **L062** `TIME_24_WITH_LONG_OFFSET`
- **L063** `DATETIME_SHORT`
- **L064** `DATETIME_SHORT_WITH_SECONDS`
- **L065** `DATETIME_MED`
- **L066** `DATETIME_MED_WITH_SECONDS`
- **L067** `DATETIME_MED_WITH_WEEKDAY`
- **L068** `DATETIME_FULL`
- **L069** `DATETIME_FULL_WITH_SECONDS`
- **L070** `DATETIME_HUGE`
- **L071** `DATETIME_HUGE_WITH_SECONDS`

### 1.5 DateTime — getters / accessors
- **L072** `get(unit)` generic accessor (returns property by exact name; unknown → undefined)
- **L073** `isValid`
- **L074** `invalidReason`
- **L075** `invalidExplanation`
- **L076** `locale` (null if invalid)
- **L077** `numberingSystem` (null if invalid)
- **L078** `outputCalendar` (null if invalid)
- **L079** `zone` (Zone object, also on invalid DTs)
- **L080** `zoneName` (null if invalid)
- **L081** `wasHole`
- **L082** `year`
- **L083** `quarter` (ceil(month/3))
- **L084** `month` (1-12)
- **L085** `day`
- **L086** `hour`
- **L087** `minute`
- **L088** `second`
- **L089** `millisecond`
- **L090** `weekYear` (ISO)
- **L091** `weekNumber` (ISO)
- **L092** `weekday` (ISO, 1=Mon..7=Sun)
- **L093** `isWeekend` (locale weekend days)
- **L094** `localWeekday` (1..7 relative to locale first day)
- **L095** `localWeekNumber`
- **L096** `localWeekYear`
- **L097** `ordinal` (day of year)
- **L098** `monthShort` (localized)
- **L099** `monthLong`
- **L100** `weekdayShort`
- **L101** `weekdayLong`
- **L102** `offset` (minutes)
- **L103** `offsetNameShort` (e.g. "EDT"; Intl)
- **L104** `offsetNameLong` (e.g. "Eastern Daylight Time"; Intl)
- **L105** `isOffsetFixed` (zone.isUniversal)
- **L106** `isInDST`
- **L107** `getPossibleOffsets()` → 1 or 2 DateTimes for ambiguous wall time
- **L108** `isInLeapYear`
- **L109** `daysInMonth`
- **L110** `daysInYear`
- **L111** `weeksInWeekYear` (52/53)
- **L112** `weeksInLocalWeekYear`
- **L113** `resolvedLocaleOptions(opts)` → {locale, numberingSystem, outputCalendar}
- **L114** Invalid DT getters return NaN (numbers) / null (strings, config) / false (booleans)

### 1.6 DateTime — transformations
- **L115** `toUTC(offset = 0, opts)` → setZone(FixedOffsetZone(offset), opts)
- **L116** `toLocal()` → setZone(Settings.defaultZone)
- **L117** `setZone(zone)` keep instant
- **L118** `setZone(zone, {keepLocalTime: true})` keep wall time
- **L119** `setZone(zone, {keepCalendarTime: true})` alias of keepLocalTime
- **L120** `setZone` invalid zone → invalid DT "unsupported zone"; same zone → returns same object
- **L121** `reconfigure({locale, numberingSystem, outputCalendar, weekSettings})`
- **L122** `setLocale(locale)`
- **L123** `set(values)` Gregorian units (with day clamping when day not given)
- **L124** `set` ISO week units (weekYear, weekNumber, weekday)
- **L125** `set` ordinal
- **L126** `set` locale week units (localWeekYear, localWeekNumber, localWeekday)
- **L127** `set` overflow semantics (no validation; out-of-range values roll over)
- **L128** `plus(DurationLike)` (Duration | object | number of ms)
- **L129** `minus(DurationLike)`
- **L130** `plus` calendar math for years/quarters/months/weeks/days (wall-clock preserving, DST-aware)
- **L131** `plus` time math for hours/minutes/seconds/ms (exact ms)
- **L132** `plus` month-end clamping
- **L133** `plus` fractional units (fractions of calendar units converted to ms via casual matrix)
- **L134** `startOf(unit)` for year, quarter, month, week, day, hour, minute, second, millisecond
- **L135** `startOf(unit, {useLocaleWeeks})`
- **L136** `endOf(unit, opts)` (last millisecond)

### 1.7 DateTime — output
- **L137** `toFormat(fmt, opts)` token formatting (§5.2)
- **L138** `toFormat` quote escaping, `''` literal quote
- **L139** `toLocaleString(formatOpts = DATE_SHORT, opts)` Intl formatting incl. raw Intl options (`timeZone`, `hourCycle`, `hour12`, `weekday`, `era`, …)
- **L140** `toLocaleParts(opts)` → [{type, value}]
- **L141** `toISO(opts)`
- **L142** `toISO` option `format: "basic"|"extended"`
- **L143** `toISO` option `suppressSeconds`
- **L144** `toISO` option `suppressMilliseconds`
- **L145** `toISO` option `includeOffset`
- **L146** `toISO` option `extendedZone` (`[Zone/Name]` suffix)
- **L147** `toISO` option `precision` (year…millisecond)
- **L148** `toISO` extended-year output (`+010000`, `-000001`)
- **L149** `toISODate({format, precision})`
- **L150** `toISOWeekDate()` ("kkkk-'W'WW-c")
- **L151** `toISOTime({suppressMilliseconds, suppressSeconds, includeOffset, includePrefix, extendedZone, format, precision})`
- **L152** `toRFC2822()`
- **L153** `toHTTP()`
- **L154** `toSQLDate()`
- **L155** `toSQLTime({includeOffset, includeZone, includeOffsetSpace})`
- **L156** `toSQL(opts)`
- **L157** `toString()` (= toISO or "Invalid DateTime")
- **L158** `inspect` representation `DateTime { ts: <iso>, zone: <name>, locale: <loc> }` / `DateTime { Invalid, reason: <r> }`
- **L159** `valueOf()` (= toMillis; enables `<`/`>` comparisons)
- **L160** `toMillis()`
- **L161** `toSeconds()` (fractional)
- **L162** `toUnixInteger()` (floor)
- **L163** `toJSON()` (= toISO)
- **L164** `toBSON()` (= JS Date)
- **L165** `toObject({includeConfig})`
- **L166** `toJSDate()`
- **L167** `toRelative({base, style, unit, round, rounding, padding, locale, numberingSystem})`
- **L168** `toRelative` option `rounding` ("trunc" default, "expand", "round", "floor", "ceil")
- **L169** `toRelativeCalendar({base, locale, unit, numberingSystem})`

### 1.8 DateTime — comparison
- **L170** `diff(other, unit|units = "milliseconds", {conversionAccuracy})` → Duration
- **L171** `diffNow(unit, opts)`
- **L172** `until(other)` → Interval (invalid DT returns itself)
- **L173** `hasSame(other, unit, {useLocaleWeeks})`
- **L174** `equals(other)` (same ms + same zone + same locale/numbering/calendar, both valid)
- **L175** ordering via `valueOf` (Rust: `Ord`/`PartialOrd` on ts)

### 1.9 Duration — static
- **L176** `Duration.fromMillis(count, opts)`
- **L177** `Duration.fromObject(obj, opts)` (units years, quarters, months, weeks, days, hours, minutes, seconds, milliseconds; singular accepted; throws on non-object)
- **L178** Duration creation option `locale`
- **L179** Duration creation option `numberingSystem`
- **L180** Duration creation option `conversionAccuracy` ("casual" | "longterm")
- **L181** Duration creation option `matrix` (custom conversion matrix)
- **L182** `Duration.fromDurationLike(x)` (number → ms, Duration → itself, object → fromObject, else throw)
- **L183** `Duration.fromISO(text, opts)` (§5.10)
- **L184** `Duration.fromISOTime(text, opts)`
- **L185** `Duration.invalid(reason, explanation)`
- **L186** `Duration.normalizeUnit(unit)` (throws InvalidUnitError)
- **L187** `Duration.isDuration(o)`

### 1.10 Duration — getters
- **L188** `locale`
- **L189** `numberingSystem`
- **L190** `conversionAccuracy` (public field)
- **L191** `years`
- **L192** `quarters`
- **L193** `months`
- **L194** `weeks`
- **L195** `days`
- **L196** `hours`
- **L197** `minutes`
- **L198** `seconds`
- **L199** `milliseconds`
- **L200** `isValid`
- **L201** `invalidReason`
- **L202** `invalidExplanation`

### 1.11 Duration — methods
- **L203** `get(unit)` (normalized unit; missing → 0)
- **L204** `set(values)` (merge)
- **L205** `reconfigure({locale, numberingSystem, conversionAccuracy, matrix})`
- **L206** `plus(DurationLike)` (per-unit addition, union of keys)
- **L207** `minus(DurationLike)`
- **L208** `negate()` (0 stays 0)
- **L209** `mapUnits(fn(value, unit))`
- **L210** `as(unit)` (shiftTo(unit).get(unit))
- **L211** `shiftTo(...units)` (4-pass algorithm §4.4)
- **L212** `shiftToAll()` (years, months, weeks, days, hours, minutes, seconds, milliseconds — no quarters)
- **L213** `normalize()` (= shiftTo(current units))
- **L214** `rescale()` (shiftToAll then drop zeros)
- **L215** `removeZeros()`
- **L216** `toObject()`
- **L217** `toISO()`
- **L218** `toISOTime({suppressMilliseconds, suppressSeconds, includePrefix, format})` (null if <0 or ≥24h)
- **L219** `toJSON()` / `toString()` (= toISO)
- **L220** `toMillis()` / `valueOf()`
- **L221** `toFormat(fmt, {floor, round, signMode})` (§5.4)
- **L222** `toFormat` option `signMode` ("negative" default, "all", "negativeLargestOnly")
- **L223** `toHuman({listStyle, showZeros, unitDisplay, …Intl.NumberFormat opts})`
- **L224** `equals(other)`
- **L225** inspect representation `Duration { values: {...} }`
- **L226** casual conversion matrix
- **L227** longterm conversion matrix

### 1.12 Interval — static
- **L228** `Interval.fromDateTimes(start, end)` (accepts DateTime | JS Date | object); end<start → invalid "end before start"
- **L229** `Interval.after(start, DurationLike)`
- **L230** `Interval.before(end, DurationLike)`
- **L231** `Interval.fromISO(text, opts)` `<start>/<end>` (incl. abbreviated end forms)
- **L232** `Interval.fromISO` `<start>/<duration>`
- **L233** `Interval.fromISO` `<duration>/<end>`
- **L234** `Interval.invalid(reason, explanation)`
- **L235** `Interval.isInterval(o)`
- **L236** `Interval.merge(intervals)`
- **L237** `Interval.xor(intervals)`

### 1.13 Interval — getters
- **L238** `start`
- **L239** `end`
- **L240** `lastDateTime` (end − 1 ms)
- **L241** `isValid`
- **L242** `invalidReason`
- **L243** `invalidExplanation`

### 1.14 Interval — methods
- **L244** `length(unit = "milliseconds")`
- **L245** `count(unit = "milliseconds", {useLocaleWeeks})`
- **L246** `hasSame(unit)`
- **L247** `isEmpty()`
- **L248** `isAfter(dt)`
- **L249** `isBefore(dt)`
- **L250** `contains(dt)`
- **L251** `set({start, end})`
- **L252** `splitAt(...dts)`
- **L253** `splitBy(DurationLike)`
- **L254** `divideEqually(n)`
- **L255** `overlaps(other)`
- **L256** `abutsStart(other)`
- **L257** `abutsEnd(other)`
- **L258** `engulfs(other)`
- **L259** `equals(other)`
- **L260** `intersection(other)` (null when empty)
- **L261** `union(other)`
- **L262** `difference(...others)`
- **L263** `toString()` "[s – e)"
- **L264** inspect representation
- **L265** `toLocaleString(formatOpts, opts)` (Intl formatRange)
- **L266** `toISO(opts)`
- **L267** `toISODate()`
- **L268** `toISOTime(opts)`
- **L269** `toFormat(fmt, {separator = " – "})`
- **L270** `toDuration(unit|units, opts)`
- **L271** `mapEndpoints(fn)`

### 1.15 Zones
- **L272** Zone interface: `type`
- **L273** Zone interface: `name`
- **L274** Zone interface: `ianaName` (defaults to name)
- **L275** Zone interface: `isUniversal`
- **L276** Zone interface: `offsetName(ts, {format: "short"|"long", locale})`
- **L277** Zone interface: `formatOffset(ts, "narrow"|"short"|"techie")`
- **L278** Zone interface: `offset(ts)` (minutes)
- **L279** Zone interface: `equals(other)`
- **L280** Zone interface: `isValid`
- **L281** Custom user zones accepted anywhere a zone is (duck-typed: object with `offset` function)
- **L282** `IANAZone.create(name)` (cached; case-normalized name)
- **L283** `IANAZone.isValidZone(name)`
- **L284** `IANAZone.isValidSpecifier(name)` (deprecated alias)
- **L285** `IANAZone.normalizeZone(name)` → canonical-cased name or null
- **L286** `IANAZone.resetCache()`
- **L287** IANAZone `type` "iana", `isUniversal` false, offsetName via Intl, `equals` by type+name
- **L288** `FixedOffsetZone.utcInstance`
- **L289** `FixedOffsetZone.instance(offsetMinutes)`
- **L290** `FixedOffsetZone.parseSpecifier("UTC±H[:MM]")`
- **L291** FixedOffsetZone `name` ("UTC", "UTC+5:30"), `ianaName` ("Etc/UTC", "Etc/GMT-3"), offsetName = name, `isUniversal` true, `isValid` iff integer offset
- **L292** `SystemZone.instance` (type "system", name = host IANA zone, offset from host)
- **L293** `InvalidZone` (type "invalid", offset NaN, isValid false, equals always false, formatOffset "", offsetName null)
- **L294** Zone specifier parsing (`normalizeZone`): null/undefined→default, Zone→itself, "default", "local"/"system", "utc"/"gmt", "utc±h[:mm]", IANA names, numbers (minutes), duck-typed objects, else InvalidZone

### 1.16 Settings
- **L295** `Settings.now` get/set (clock function)
- **L296** `Settings.defaultZone` get (Zone) / set (string|Zone; "system" resets)
- **L297** `Settings.defaultLocale` get/set
- **L298** `Settings.defaultNumberingSystem` get/set
- **L299** `Settings.defaultOutputCalendar` get/set
- **L300** `Settings.defaultWeekSettings` get/set (validated)
- **L301** `Settings.twoDigitCutoffYear` get/set (stored mod 100; default 60)
- **L302** `Settings.throwOnInvalid` get/set
- **L303** `Settings.resetCaches()`

### 1.17 Info
- **L304** `Info.hasDST(zone)`
- **L305** `Info.isValidIANAZone(name)`
- **L306** `Info.normalizeZone(input)`
- **L307** `Info.getStartOfWeek({locale, locObj})`
- **L308** `Info.getMinimumDaysInFirstWeek({locale, locObj})`
- **L309** `Info.getWeekendWeekdays({locale, locObj})`
- **L310** `Info.months(length = "long", {locale, numberingSystem, locObj, outputCalendar})` lengths numeric, 2-digit, narrow, short, long (standalone)
- **L311** `Info.monthsFormat(...)` (format/genitive forms)
- **L312** `Info.weekdays(length = "long", {locale, numberingSystem, locObj})` lengths narrow, short, long (standalone)
- **L313** `Info.weekdaysFormat(...)`
- **L314** `Info.meridiems({locale})`
- **L315** `Info.eras(length = "short", {locale})` short/long/narrow
- **L316** `Info.features()` → {relative, localeWeek}

### 1.18 Errors (thrown, not returned)
- **L317** `InvalidDateTimeError` ("Invalid DateTime: <reason>: <explanation>")
- **L318** `InvalidIntervalError`
- **L319** `InvalidDurationError`
- **L320** `ConflictingSpecificationError`
- **L321** `InvalidUnitError` ("Invalid unit <u>")
- **L322** `InvalidArgumentError`
- **L323** `ZoneIsAbstractError`

### 1.19 toFormat tokens (DateTime)
- **L324** `S` millisecond unpadded
- **L325** `SSS` millisecond padded 3
- **L326** `u` fractional seconds (= SSS)
- **L327** `uu` hundredths, padded 2
- **L328** `uuu` tenths
- **L329** `s` / `ss` second
- **L330** `m` / `mm` minute
- **L331** `h` / `hh` 12-hour
- **L332** `H` / `HH` 24-hour
- **L333** `Z` narrow offset (+5, +5:30, `Z` never used in toFormat)
- **L334** `ZZ` short offset (+05:00)
- **L335** `ZZZ` techie offset (+0500)
- **L336** `ZZZZ` short offset name (EST)
- **L337** `ZZZZZ` long offset name
- **L338** `z` zone name
- **L339** `a` meridiem
- **L340** `d` / `dd` day of month
- **L341** `c` / `E` weekday number
- **L342** `ccc` / `EEE` short weekday (standalone / format)
- **L343** `cccc` / `EEEE` long weekday
- **L344** `ccccc` / `EEEEE` narrow weekday
- **L345** `L` / `M` month number
- **L346** `LL` / `MM` month padded
- **L347** `LLL` / `MMM` short month name
- **L348** `LLLL` / `MMMM` long month name
- **L349** `LLLLL` / `MMMMM` narrow month name
- **L350** `y` year unpadded
- **L351** `yy` 2-digit year
- **L352** `yyyy` year padded 4
- **L353** `yyyyyy` year padded 6
- **L354** `G` / `GG` / `GGGGG` era short/long/narrow
- **L355** `kk` / `kkkk` ISO week year
- **L356** `W` / `WW` ISO week number
- **L357** `ii` / `iiii` local week year
- **L358** `n` / `nn` local week number
- **L359** `o` / `ooo` ordinal
- **L360** `q` / `qq` quarter
- **L361** `X` unix seconds
- **L362** `x` unix ms
- **L363** macro `D` `DD` `DDD` `DDDD`
- **L364** macro `t` `tt` `ttt` `tttt`
- **L365** macro `T` `TT` `TTT` `TTTT`
- **L366** macro `f` `ff` `fff` `ffff`
- **L367** macro `F` `FF` `FFF` `FFFF`
- **L368** unknown token runs emitted verbatim (e.g. `yyyyy`, `Q`)

### 1.20 fromFormat tokens (parser)
- **L369** `S`, `SSS` milliseconds (integer)
- **L370** `u`, `uu`, `uuu` fractional seconds
- **L371** `s`, `ss`, `m`, `mm`, `h`, `hh`, `H`, `HH`
- **L372** `a` meridiem (case-insensitive) with 12-hour validation
- **L373** `d`, `dd`, `o`, `ooo`
- **L374** `M`, `MM`, `L`, `LL` numeric month; `MMM`/`MMMM`/`LLL`/`LLLL` month names (dots optional)
- **L375** `E`, `c` weekday number; `EEE`/`EEEE`/`ccc`/`cccc` weekday names
- **L376** `y` (1-6 digits), `yy` (2-4 digits, untruncated), `yyyy` (4), `yyyyy` (4-6), `yyyyyy` (6)
- **L377** `kk` (untruncated), `kkkk` week year; `W`, `WW` week number
- **L378** `q`, `qq` quarter (sets month to first month of quarter)
- **L379** `G`, `GG` era (BC negates year)
- **L380** `Z`/`ZZ` offset `±H[H][:MM]`, `ZZZ` offset `±H[H][MM]`
- **L381** `z` IANA zone name
- **L382** macro tokens expanded via Intl (D, DD, DDD, DDDD, t, tt, T, TT, f, ff, F, FF; offset-name macros unsupported)
- **L383** literal/quoted text (case-insensitive match)
- **L384** numbering-system digits (arab, arabext, bali, beng, deva, fullwide, gujr, hanidec, khmr, knda, laoo, limb, mlym, mong, mymr, orya, tamldec, telu, thai, tibt, latn)
- **L385** Two-digit year cutoff (`Settings.twoDigitCutoffYear`)

### 1.21 Duration toFormat tokens
- **L386** `S` milliseconds
- **L387** `s` seconds
- **L388** `m` minutes
- **L389** `h` hours
- **L390** `d` days
- **L391** `w` weeks
- **L392** `M` months
- **L393** `y` years
- **L394** repeat count = zero-padding width; quote escaping; shiftTo the used units before formatting

### 1.22 Parsing grammars (technical formats)
- **L395** ISO calendar date: `YYYY`, `YYYY-MM`, `YYYYMM`, `YYYY-MM-DD`, `YYYYMMDD`, extended `±YYYYYY`
- **L396** ISO week date: `YYYY-Www`, `YYYY-Www-D`, `YYYYWwwD`
- **L397** ISO ordinal date: `YYYY-DDD`, `YYYYDDD`
- **L398** ISO time: `hh`, `hh:mm`, `hhmm`, `hh:mm:ss`, `hhmmss`, fraction `.`/`,` 1-30 digits, `T`/`t` separator, time-only strings
- **L399** ISO offset: `Z`/`z`, `±hh`, `±hh:mm`, `±hhmm`
- **L400** ISO zone extension `[Area/Location]`
- **L401** ISO `24:00` end-of-day
- **L402** RFC 2822 incl. optional weekday, 2-4 digit year, optional seconds, comments, folding whitespace, obsolete zones UT/GMT/EST/EDT/CST/CDT/MST/MDT/PST/PDT, `Z`
- **L403** HTTP RFC 1123 (`Sun, 06 Nov 1994 08:49:37 GMT`)
- **L404** HTTP RFC 850 (`Sunday, 06-Nov-94 08:49:37 GMT`)
- **L405** HTTP asctime (`Sun Nov  6 08:49:37 1994`)
- **L406** SQL date, datetime, time, with offset or IANA zone
- **L407** ISO duration `PnYnMnWnDTnHnMnS` (fractions, per-component and global negative sign)
- **L408** ISO time-as-duration (`fromISOTime`)
- **L409** ISO interval end abbreviations (`2007-12-14T13:30/15:30`, `2008-02-15/03-14`, `2009-W01-1/7`, ...)

### 1.23 Behavioural rules (scored as features)
- **L410** DST gap (nonexistent local time) → shifted forward by gap size, `wasHole = true`
- **L411** DST overlap (ambiguous local time) → resolution by "offset guess" (§3.2)
- **L412** Higher-units-first application order in `plus`
- **L413** Month-end clamping in plus/minus and in set (when day not set)
- **L414** `diff` calendar algorithm with fractional lowest unit (§3.8)
- **L415** ISO week numbering (min 4 days, Monday) and locale week numbering (firstDay, minimalDays)
- **L416** Proleptic Gregorian calendar, year 0 exists, negative years, range ±8.64e15 ms
- **L417** Validity model (invalid values propagate instead of throwing)
- **L418** `Settings.throwOnInvalid` converts invalid creation into exceptions
- **L419** Locale-aware weekend (`isWeekend`) and week settings override (`weekSettings`)
- **L420** Output calendars (formatting only) via Intl
- **L421** Numbering systems in formatting/parsing
- **L422** English built-in strings for `en`/`en-US` (months, weekdays, meridiems, eras, relative time)

## 2. Units, normalization and global defaults

### 2.1 DateTime unit names (`normalizeUnit`, case-insensitive)
| input (lowercased) | canonical |
|---|---|
| year, years | year |
| quarter, quarters | quarter |
| month, months | month |
| day, days | day |
| hour(s), minute(s), second(s), millisecond(s) | singular |
| weekday, weekdays | weekday |
| weeknumber, weeksnumber, weeknumbers | weekNumber |
| weekyear, weekyears | weekYear |
| ordinal | ordinal |
| localweekday(s), localweeknumber(s), localweekyear(s) | localWeekday / localWeekNumber / localWeekYear (only in fromObject/set) |
| anything else | throw `InvalidUnitError("Invalid unit X")` |

`toISO({precision})` also goes through this normalizer (so `"days"`, `"Day"` work). Note `quarter` is accepted by `set()` but **ignored** (it is not in any unit list: `set({quarter:1})` returns the same date).

### 2.2 Duration unit names (`Duration.normalizeUnit`)
`year(s) quarter(s) month(s) week(s) day(s) hour(s) minute(s) second(s) millisecond(s)` (case-insensitive) → plural canonical. Anything else (incl. empty) throws `InvalidUnitError`. Order (`orderedUnits`): years, quarters, months, weeks, days, hours, minutes, seconds, milliseconds. `startOf`/`endOf`/`diff`/`hasSame`/`count` use this normalizer, so they accept `"week"`/`"weeks"` but not `"weekNumber"`.

### 2.3 Object normalization (`normalizeObject`)
For each own key: skip if value is `undefined` or `null`; key → normalizer (may throw); value → `asNumber(v)`: `Number(v)`, but throw `InvalidArgumentError("Invalid unit value X")` if `v` is boolean, `""`, or result is non-finite (NaN/±Infinity). So `{hours: "2"}` is accepted as 2.

### 2.4 Settings defaults
| setting | default | notes |
|---|---|---|
| `now` | `() => Date.now()` | used for all "current time" needs |
| `defaultZone` | `"system"` | getter returns `normalizeZone(value, SystemZone.instance)` every call |
| `defaultLocale` | `null` | null → system locale (or en-US for fromFormat/fromSQL/toFormat) |
| `defaultNumberingSystem` | `null` | |
| `defaultOutputCalendar` | `null` | |
| `defaultWeekSettings` | `null` | validated on set |
| `twoDigitCutoffYear` | `60` | setter stores `value % 100` (`2050` → 50) |
| `throwOnInvalid` | `undefined` (falsy) | |

`Settings.resetCaches()` clears Locale caches (Intl objects, system locale), IANA zone caches, the DateTime offset-guess cache, digit-regex cache.

### 2.5 Locale resolution (`Locale.create(locale, numberingSystem, outputCalendar, weekSettings, defaultToEN=false)`)
1. `specifiedLocale = locale || Settings.defaultLocale` (may be null).
2. `localeR = specifiedLocale || (defaultToEN ? "en-US" : systemLocale())`; systemLocale = `new Intl.DateTimeFormat().resolvedOptions().locale`.
3. numbering = `numberingSystem || Settings.defaultNumberingSystem`; calendar = `outputCalendar || Settings.defaultOutputCalendar`; week = `validateWeekSettings(weekSettings) || Settings.defaultWeekSettings`.
4. Locale string parsing: strip everything from `-x-`; if it contains `-u-`, resolve it with Intl to extract `numberingSystem`/`calendar` (`"en-US-u-nu-arab-ca-islamic"` → locale kept as given, numberingSystem "arab", outputCalendar "islamic"); explicit args win over `-u-` values.
5. `intl` string = locale + `-u` (if not already) + `-ca-<cal>` + `-nu-<ns>` when set.

`clone(alts)` (used by `reconfigure`, `setLocale`, toFormat/toLocaleString overrides): empty alts → same object; else `Locale.create(alts.locale || this.specifiedLocale, alts.numberingSystem || this.numberingSystem, alts.outputCalendar || this.outputCalendar, validateWeekSettings(alts.weekSettings) || this.weekSettings, alts.defaultToEN || false)`. Consequence: **`toFormat` uses en-US unless a locale was explicitly specified** (on the DT, in opts, or via Settings.defaultLocale), while `toLocaleString`, month/weekday getters, `toRelative` use the system locale in that case. Macro tokens inside `toFormat` (`D`, `t`, `f` …) are rendered with `redefaultToSystem` (system locale if none specified).

`listingMode()` = `"en"` iff `isEnglish()` (locale === "en", or lowercase === "en-us", or Intl-resolved locale starts with "en-us" — effectively only en / en-US) **and** numberingSystem ∈ {null,"latn"} **and** outputCalendar ∈ {null,"gregory"}; else `"intl"`. In "en" mode all names come from the built-in English tables (§5.11) and relative time uses the built-in English formatter.

`validateWeekSettings(s)`: null/undefined → null; non-object → throw "Week settings must be an object"; require `firstDay` integer 1..7, `minimalDays` integer 1..7, `weekend` array of integers 1..7, else throw `InvalidArgumentError("Invalid week settings")`.

Week settings lookup (`getWeekSettings`): explicit `weekSettings` → else if no `Intl.Locale.prototype.getWeekInfo/weekInfo` → fallback `{firstDay:1, minimalDays:4, weekend:[6,7]}` → else Intl week info for the locale (if Intl omits `minimalDays`, fallback fills it with 4). Observed values (Node 22/ICU 78): en-US firstDay 7, minimalDays 1, weekend [6,7]; de-DE 1/4/[6,7]; he weekend [5,6]; ar-EG firstDay 6.

---

## 3. DateTime core algorithms

### 3.1 Calendar primitives
- **Leap year**: `y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)` (proleptic Gregorian, works for negative years; year 0 is leap).
- **daysInMonth(y, m)** tolerates out-of-range months: `modMonth = floorMod(m-1, 12)+1; modYear = y + (m - modMonth)/12`; Feb → 28/29 by modYear; table `[31,_,31,30,31,30,31,31,30,31,30,31]`. `floorMod(x,n) = x - n*floor(x/n)`.
- **daysInYear** 365/366.
- **objToLocalTS(obj)**: `Date.UTC(year, month-1, day, hour, minute, second, millisecond)` — this **normalizes overflow** in every field (month 13 → next year, day 0 → last day of previous month, minute 75 → +1h15, etc.; fractional values are truncated toward zero by Date.UTC's ToIntegerOrInfinity). JS quirk fix: if `0 <= year < 100`, re-apply with `setUTCFullYear(year, month-1, day)` because `Date.UTC` maps 0..99 to 1900..1999. A Rust implementation should implement a **days-from-civil** function that accepts out-of-range month/day/time and normalizes exactly like `Date.UTC` (i.e. `MakeDay(year + floor(month/12), month mod 12, 1) + day - 1`, then `MakeTime` with integer-truncated components).
- **tsToObj(ts, offset)**: `d = new Date(ts + offset*60000)` read with UTC getters → {year, month, day, hour, minute, second, millisecond}. If the result is NaN (outside ±8.64e15) the DateTime becomes invalid "invalid input". Note: offset may be fractional (LMT), then `ts + offset*60000` is fractional ms and JS Date truncates it (TimeClip → ToIntegerOrInfinity).
- **dayOfWeek(y, m, d)**: ISO 1..7 from `Date.UTC` (with the same 0..99 fix).
- **Ordinal**: `ordinal = day + ladder[month-1]`, non-leap ladder `[0,31,59,90,120,151,181,212,243,273,304,334]`, leap `[0,31,60,91,121,152,182,213,244,274,305,335]`.
- **Inverse (`uncomputeOrdinal`)** — source quirk: `month0 = table.findIndex(i => i < ordinal)` is always 0 for ordinal ≥ 1, so it returns `{month: 1, day: ordinal}` (e.g. "January 200"). This only works because every consumer passes the result through `objToLocalTS` (`Date.UTC` overflow normalization) **after** range validation was done on the ordinal/week fields. Observable results equal the mathematically correct inverse: `fromISO("2016-200")` → `2016-07-18`, `fromISO("2000-366")` → `2000-12-31`, `{year:2005, ordinal:234}` → `2005-08-22`. A Rust port should implement the correct inverse (largest month whose ladder entry < ordinal); no observable difference.

### 3.2 Local time → instant: offset resolution, DST gaps and overlaps (`fixOffset`)

All conversions from wall-clock fields to an instant go through:

```
fixOffset(localTS, o, tz):            // o = offset GUESS in minutes
  utcGuess = localTS - o*60000
  o2 = tz.offset(utcGuess)
  if o == o2: return [utcGuess, o, wasHole=false]       // guess consistent
  utcGuess -= (o2 - o)*60000
  o3 = tz.offset(utcGuess)
  if o2 == o3: return [utcGuess, o2, false]             // second guess consistent
  // inconsistent both ways => the local time does not exist (DST gap)
  return [localTS - min(o2,o3)*60000, max(o2,o3), wasHole=true]
```

Consequences (exact):
- **Gap (spring forward)**: local time inside the gap is interpreted with the *pre-transition (smaller) offset* and displayed with the *post-transition (larger) offset*, i.e. it is moved forward by the gap length. `America/New_York 2017-03-12 02:30` → `2017-03-12T03:30:00.000-04:00`, `wasHole = true`. Same for `fromISO`, `fromObject`, `local`, `set({hour:2})`, `plus({days:1})` from `2017-03-11T02:30`, `minus({days:1})` from `2017-03-13T02:30`.
  - America/Sao_Paulo 2017-10-15 (midnight gap 00:00→01:00): `fromObject({year:2017,month:10,day:15})` and `.startOf("day")` → `2017-10-15T01:00:00.000-02:00`.
- **Overlap (fall back)**: both candidate offsets are self-consistent, so **whichever offset is the guess `o` wins** (if the guess is one of the two valid offsets; otherwise the first correction lands on one of them). Which guess is used depends on the API:

| API path | offset guess `o` |
|---|---|
| `DateTime.local(...)`, `DateTime.utc(...)` (quickDT) | `guessOffsetForZone(zone)`: for IANA zones the offset at a **process-wide cached timestamp** (first `Settings.now()` seen after last `resetCache`), cached per zone name; other zones: `zone.offset(cachedTs)` |
| `fromObject`, and therefore `fromISO`/`fromRFC2822`/`fromHTTP`/`fromSQL`/`fromFormat` | `opts.specificOffset` if given (only fromFormat passes it, from a `Z` token), else `zone.offset(Settings.now())` (overridable via internal `overrideNow`, used by Interval.fromISO) |
| `set(...)` | the DateTime's current offset `this.o` |
| `plus`/`minus` calendar part | the DateTime's current offset (`inst.o`) |
| `setZone(z, {keepLocalTime})` | `z.offset(this.ts)` |

  Verified (NY, fall back 2017-11-05 01:00-01:59 occurs twice):
  - `fromISO("2017-11-05T01:30")` with "now" in winter → `-05:00`; with now in summer → `-04:00` (doc test "Ambiguous dates pick the one with the current offset").
  - `fromISO("2017-11-04T01:30").plus({days:1})` → `01:30-04:00` (keeps the EDT offset it came from); `fromISO("2017-11-06T01:30").minus({days:1})` → `01:30-05:00`.
  - `fromISO("2017-11-05T00:30").set({hour:1})` → `-04:00`; `fromISO("2017-11-05T03:30").set({hour:1})` → `-05:00`.
- After `fixOffset`, `plus` adds the **time part in exact ms** and then recomputes the offset as `zone.offset(ts)` (no wall-clock preservation), see 3.6.
- `getPossibleOffsets()` lets callers enumerate both (3.9).

`wasHole` is set only when a creation/`set`/`plus` (calendar part)/`setZone keepLocalTime` conversion went through the hole branch of `fixOffset`; every new DateTime produced by such an operation recomputes it, `setZone` (instant-preserving) resets it to false, and `reconfigure`/`setLocale` keep it. Verified: `local(2017,3,12,2,NY)`: wasHole true; `.plus({hours:1}).wasHole` false (adjustTime recomputes and the calendar part was not a hole); `.reconfigure({locale:"fr"}).wasHole` true; `.setZone("utc").wasHole` false; `.set({hour:2}).wasHole` true; `.set({hour:5}).wasHole` false.

### 3.3 Zone offsets
- **FixedOffsetZone.offset(ts)** = fixed minutes.
- **SystemZone.offset(ts)** = `-new Date(ts).getTimezoneOffset()` (host rules).
- **IANAZone.offset(ts)**: format `new Date(ts)` with `Intl.DateTimeFormat("en-US", {hour12:false, timeZone, year:"numeric", month:"2-digit", day:"2-digit", hour:"2-digit", minute:"2-digit", second:"2-digit", era:"short"})`, read parts; if era is "BC" → `year = 1 - year`; hour 24 → 0; `asUTC = objToLocalTS({...parts, millisecond:0})`; `asTS = ts` truncated down to the whole second (`ts - (ts mod 1000)` with floor semantics for negatives); `offset = (asUTC - asTS)/60000`. Hence:
  - offsets are minutes but **can be fractional** when the zone's offset has seconds (LMT). `IANAZone("America/New_York").offset(1800-01-01)` = **-296.03333333333336** (LMT −4:56:02). `fromObject({year:1800},{zone:"America/New_York"}).toISO()` → `"1800-01-01T00:00:00.000-04:56"` (ISO output truncates the minutes). `Europe/Amsterdam` 1800 → `+00:17`, `toFormat("Z ZZ ZZZ")` → `"+0:17 +00:17 +0017"`.
  - invalid IANA zone → NaN; NaN ts → NaN.
  - A Rust port must supply a tzdata engine (e.g. compiled TZif / `chrono-tz`-like tables) returning **offset in seconds**, and expose minutes as `seconds/60` (f64) to replicate fractional LMT, or round to minutes as a documented deviation.
- `IANAZone.create(name)` caches by exact input string; `valid` = Intl accepts it; `name` = Intl-canonicalized name **only if it differs from input by case** (`"america/new_york"` → `"America/New_York"`, but `"EST5EDT"` stays `"EST5EDT"` and `"Asia/Calcutta"` stays as given). `IANAZone.normalizeZone(name)` returns Intl's canonical id (`"EST5EDT"` → in this ICU `"EST5EDT"`; docs example says `"America/New_York"` — runtime dependent).
- `isUniversal`: Fixed → true, IANA/System/Invalid → false.

### 3.4 `fromObject(obj, opts)` algorithm
1. `zone = normalizeZone(opts.zone, Settings.defaultZone)`; invalid → `DateTime.invalid("unsupported zone", 'the zone "X" is not supported')`.
2. `loc = Locale.fromObject(opts)`; `normalized = normalizeObject(obj, normalizeUnitWithLocalWeeks)`.
3. `usesLocalWeekValues`: if any localWeek* key present: if any ISO week key also present → throw ConflictingSpecificationError("Cannot mix locale-based week fields with ISO-based week fields"); move local keys onto weekday/weekNumber/weekYear and use `(minDays, startOfWeek) = (loc.getMinDaysInFirstWeek(), loc.getStartOfWeek())`; otherwise (4, 1).
4. `tsNow = opts.overrideNow ?? Settings.now()`; `offsetProvis = opts.specificOffset ?? zone.offset(tsNow)`.
5. `containsOrdinal`, `containsGregorYear`, `containsGregorMD` (month or day), `definiteWeekDef = weekYear || weekNumber` (truthiness! 0 counts as absent).
6. If (Gregorian or ordinal) and definiteWeekDef → throw ConflictingSpecificationError("Can't mix weekYear/weekNumber units with year/month/day or ordinals"). If month/day and ordinal → throw ("Can't mix ordinal dates with month/day").
7. `useWeekData = definiteWeekDef || (weekday && !containsGregor)`.
8. Choose unit list & defaults:
   - week: units `[weekYear, weekNumber, weekday, hour, minute, second, millisecond]`, defaults `{weekNumber:1, weekday:1, time 0}`, objNow = week data of now (with the chosen week settings)
   - ordinal: `[year, ordinal, hour, minute, second, millisecond]`, defaults `{ordinal:1, time 0}`
   - Gregorian: `[year, month, day, hour, minute, second, millisecond]`, defaults `{month:1, day:1, time 0}`; objNow = `tsToObj(tsNow, offsetProvis)`.
9. **Fill rule**: walk units from largest; before the first specified unit, missing units take **now's value**; after it, missing units take the **default (minimum)**. E.g. with now = 2020-07-15T12:34:56.789Z (UTC): `{hour:10}` → `2020-07-15T10:00:00.000Z`; `{day:3}` → `2020-07-03T00:00`; `{month:2}` → `2020-02-01`; `{minute:5, millisecond:1}` → `2020-07-15T12:05:00.001`; `{}` → now exactly; `{weekday:1}` → `2020-07-13` (Monday of current ISO week); `{weekNumber:5}` → `2020-01-27`; `{ordinal:5}` → `2020-01-05`.
10. Validate (3.14): week → `hasInvalidWeekData`; ordinal → `hasInvalidOrdinalData`; else `hasInvalidGregorianData`; then `hasInvalidTimeData`. Failure → invalid "unit out of range".
11. Convert to Gregorian (weekToGregorian/ordinalToGregorian), then `[ts, o, wasHole] = fixOffset(objToLocalTS(greg), offsetProvis, zone)`.
12. If `weekday` given together with Gregorian fields and `obj.weekday !== inst.weekday` → invalid `"mismatched weekday"`, explanation `you can't specify both a weekday of W and a date of <toISO>`. Note: `containsGregor` is true whenever `year`, `month` or `day` is present, so `{year:2017, ordinal:5, weekday:3}` takes the ordinal path and the weekday only validates → invalid "mismatched weekday … 2017-01-05T00:00:00.000Z" (Jan 5 2017 is a Thursday). `{ordinal:5, weekday:3}` without year instead takes the week path: weekday applied to the current ISO week, ordinal silently ignored (now = 2020-07-15 → `2020-07-15T00:00Z`). The comparison uses the raw `obj.weekday`, so a numeric-string weekday (`"4"`) always mismatches (quirk).
13. If the resulting instance is invalid (out of range ts) → invalid.

`DateTime.local/utc` (quickDT) is a fast path: if `year` given, missing lower units default to minimum (month 1, day 1, time 0 — `utc(2017, undefined, 5)` → `2017-01-05`), validate Gregorian+time, then `fixOffset` with the cached guess; if `year` absent → `Settings.now()` (other positional args ignored).

### 3.5 `set(values)` algorithm
1. Invalid → return this. Normalize (same normalizer as fromObject), local-week handling, same two conflict checks (throw).
2. If any of weekYear/weekNumber/weekday present: `mixed = weekToGregorian({...gregorianToWeek(this.c, minDays, sow), ...normalized}, minDays, sow)`.
3. Else if ordinal present: `mixed = ordinalToGregorian({...gregorianToOrdinal(this.c), ...normalized})`.
4. Else `mixed = {...this.toObject(), ...normalized}`; **if `day` was not set**, `mixed.day = min(daysInMonth(mixed.year, mixed.month), mixed.day)` (clamp: `2017-01-31.set({month:2})` → `2017-02-28`; `2016-02-29.set({year:2017})` → `2017-02-28`).
5. `[ts, o, wasHole] = fixOffset(objToLocalTS(mixed), this.o, this.zone)`.

**No range validation**: values overflow via `Date.UTC` normalization. Verified: `set({hour:25})` → next day 01:00; `set({month:13})` on 2017-05-25 → `2018-01-25`; `set({day:0})` → `2017-04-30`; `set({minute:75})` → `01:15`; `set({millisecond:-1})` → previous day 23:59:59.999; `set({month:2, day:31})` on 2017-01-31 → `2017-03-03`; `set({day:1.5})` → day 1 (truncated); `set({hour:24})` → next day 00:00. `set({quarter:1})` has no effect. `set({weekday:7})` on Thu 2017-05-25 → Sun 2017-05-28; `set({weekNumber:1})` → 2017-01-05 (same weekday); `set({weekYear:2016})` → 2016-05-26; `set({localWeekday:1})` with en-US → 2017-05-21 (Sunday).

### 3.6 `plus(dur)` / `minus(dur)` (`adjustTime`)
`minus(d)` = `plus(Duration.fromDurationLike(d).negate())`. `plus` with invalid this → this. Argument: Duration, object (→ fromObject, may throw on bad units/values), or number (→ milliseconds); anything else throws InvalidArgumentError("Unknown duration argument X of type T").

```
adjustTime(inst, dur):
  oPre = inst.o
  year  = c.year  + trunc(dur.years)
  month = c.month + trunc(dur.months) + 3*trunc(dur.quarters)
  day   = min(c.day, daysInMonth(year, month)) + trunc(dur.days) + 7*trunc(dur.weeks)
  cal   = {...c, year, month, day}                 // month may be out of 1..12, day may overflow: objToLocalTS normalizes
  millisToAdd = Duration.fromObject({
        years: frac(years), quarters: frac(quarters), months: frac(months),
        weeks: frac(weeks), days: frac(days),
        hours, minutes, seconds, milliseconds }).as("milliseconds")   // casual matrix ALWAYS (new Duration)
  [ts, o, wasHole] = fixOffset(objToLocalTS(cal), oPre, inst.zone)
  if millisToAdd != 0: ts += millisToAdd; o = zone.offset(ts)
  return {ts, o, wasHole}
```
where `frac(x) = x - trunc(x)`.

Rules that fall out of this (all verified):
- **Higher units first, single step**: years/quarters/months are applied, then the day is clamped to the target month length **before** adding days/weeks. `2017-04-30 + {months:1, days:1}` → `2017-05-31`; but `.plus({days:1}).plus({months:1})` → `2017-06-01`. `2017-01-31 + {months:1, days:1}` → `2017-03-01` (Feb 28 + 1).
- **Month-end clamp**: `2017-01-31 + 1 month` → `2017-02-28`; `2016-01-31 + 1 month` → `2016-02-29`; `+13 months` → `2018-02-28`; `2017-03-31 − 1 month` → `2017-02-28`; `2016-02-29 + 1 year` → `2017-02-28`; `+4 years` → `2020-02-29`; `2017-05-31 + 1 quarter` → `2017-08-31`.
- Clamp is computed against `(year, month)` **before normalization** — `daysInMonth` handles month 13/-1 via floorMod, so it is correct.
- **Mixed signs** allowed: `2017-01-31 + {months:1, days:-1}` → `2017-02-27`; `2017-01-01 + {hours:25, days:-1}` → `2017-01-01T01:00`.
- **Calendar vs time math across DST** (NY spring forward 2017-03-12): `2017-03-11T10:00 + {days:1}` → `2017-03-12T10:00-04:00`; `+ {hours:24}` → `2017-03-12T11:00-04:00`; `+{days:1, hours:0}` → 10:00.
- Hours across fall back: `2017-11-05T00:00-04:00 + 1h` → `01:00-04:00`, `+2h` → `01:00-05:00`, `+3h` → `02:00-05:00`. `local(2017,11,5,3).minus({hour:2})` → `01:00-05:00`, then `.minus({hour:1})` → `01:00-04:00` (doc test).
- **Fractional units**: integer part is calendar math; fraction converted with casual matrix (1 year = 365 d, 1 month = 30 d, 1 week = 7 d, 1 day = 24 h) and added as exact ms. `2017-01-01T00:00 (NY) + {days:1.5}` → `2017-01-02T12:00`; `{months:1.5}` → `2017-02-16T00:00` (Feb 1 + 15 days); `{years:0.5}` → `2017-07-02T13:00:00-04:00` (182.5 days of ms, DST shifts wall time); `{weeks:1.5}` → `2017-01-11T12:00`; `{days:-1.5}` → `2016-12-30T12:00`.
- Out of range results become invalid "invalid input" (e.g. `fromMillis(8.64e15).plus({days:1})`).
- `plus(1000)` adds 1000 ms.

### 3.7 `startOf(unit, {useLocaleWeeks})` / `endOf(unit, opts)`
`startOf`: invalid → this. `u = Duration.normalizeUnit(unit)` (throws on unknown). Build object `o` by fall-through: years → month=1; quarters/months → day=1; weeks/days → hour=0; hours → minute=0; minutes → second=0; seconds → millisecond=0; milliseconds → nothing. Then:
- weeks: if `useLocaleWeeks`: `sow = loc.getStartOfWeek()`; if `this.weekday < sow` → `o.weekNumber = this.weekNumber - 1`; `o.weekday = sow` (ISO weekday numbers, ISO week path in `set`). Else `o.weekday = 1` (Monday).
- quarters: `o.month = (ceil(month/3) - 1)*3 + 1`.
- return `this.set(o)` (so DST gaps resolve forward, overlaps keep the current offset).

`endOf(unit, opts)` = `this.plus({[unit]: 1}).startOf(unit, opts).minus(1)` (1 ms). Note `plus` uses the raw unit string so "week"/"weeks"/"Week" all work.

Verified for `2014-08-06T13:07:04.054` NY:
startOf: year `2014-01-01T00:00:00.000-05:00`, quarter `2014-07-01T00:00-04:00`, month `2014-08-01`, week `2014-08-04` (Mon), day `2014-08-06T00:00`, hour `13:00:00.000`, minute `13:07:00.000`, second `13:07:04.000`, millisecond unchanged.
endOf: year `2014-12-31T23:59:59.999-05:00`, quarter `2014-09-30T23:59:59.999`, month `2014-08-31T23:59:59.999`, week `2014-08-10T23:59:59.999`, day `2014-08-06T23:59:59.999`, hour `13:59:59.999`, minute `13:07:59.999`, second `13:07:04.999`, millisecond unchanged.
Locale weeks (en-US, Sunday start): `2014-08-06` → `2014-08-03`; `2014-08-03` → `2014-08-03`; endOf → `2014-08-09T23:59:59.999Z`; ar-EG (Saturday start) → `2014-08-02`; `2021-01-02` en-US → `2020-12-27`; custom `weekSettings {firstDay:3}` on Wed → same day.

### 3.8 `diff(other, units = "milliseconds", opts)` algorithm
```
diff(this, other, unit, opts):
  if !this.isValid || !other.isValid: return Duration.invalid("created by diffing an invalid DateTime")
  durOpts = {locale: this.locale, numberingSystem: this.numberingSystem, ...opts}
  units = maybeArray(unit).map(Duration.normalizeUnit)       // throws on bad unit
  otherIsLater = other.valueOf() > this.valueOf()
  earlier, later = otherIsLater ? (this, other) : (other, this)
  d = diffImpl(earlier, later, units, durOpts)
  return otherIsLater ? d.negate() : d
```
`diffImpl(earlier, later, units, opts)`:
```
differs (in order):
  years:    b.year - a.year
  quarters: (b.quarter - a.quarter) + (b.year - a.year)*4
  months:   (b.month - a.month) + (b.year - a.year)*12
  weeks:    days = dayDiff(a,b); (days - days % 7)/7      // trunc toward zero
  days:     dayDiff(a,b)
dayDiff(a,b) = floor( (utcDayStart(b) - utcDayStart(a)) / 86400000 )
   where utcDayStart(dt) = dt.toUTC(0,{keepLocalTime:true}).startOf("day").valueOf()   // compares LOCAL calendar dates

highOrderDiffs(cursor=earlier, later, units):
  results = {}; lowestOrder = undefined; highWater = undefined
  for (unit, differ) in differs where unit ∈ units:
     lowestOrder = unit
     results[unit] = differ(cursor, later)
     highWater = earlier.plus(results)          // NOTE: always from the ORIGINAL earlier, with ALL results so far
     if highWater > later:
        results[unit]--
        cursor = earlier.plus(results)
        if cursor > later:                      // can happen across zones
           highWater = cursor
           results[unit]--
           cursor = earlier.plus(results)
     else:
        cursor = highWater
  return [cursor, results, highWater, lowestOrder]

main:
  [cursor, results, highWater, lowestOrder] = highOrderDiffs(earlier, later, units)
  remainingMillis = later - cursor
  lowerOrderUnits = units ∩ {hours, minutes, seconds, milliseconds}
  if lowerOrderUnits is empty:
     if highWater < later: highWater = cursor.plus({[lowestOrder]: 1})
     if highWater != cursor:    // object identity in JS; effectively "if a high unit was processed"
        results[lowestOrder] = (results[lowestOrder] || 0) + remainingMillis / (highWater - cursor)
  duration = Duration.fromObject(results, opts)
  if lowerOrderUnits non-empty:
     return Duration.fromMillis(remainingMillis, opts).shiftTo(...lowerOrderUnits).plus(duration)
  return duration
```
Key consequences:
- **Fraction of the lowest calendar unit is relative to that specific unit's length** (the span from cursor to cursor+1 unit). `diff(2020-03-27, 2018-03-28, "years")` = `1 + 365/366` = 1.9972677595628414; `diff(2018-02-24, 2017-12-25, "months")` = `1 + 30/31`.
- Only one fractional unit; units that are not requested are skipped; result keys appear in Duration order (years…ms) and include zeros for requested units (`{years:0, days:0}` for identical instants with ["years","days"]; `{milliseconds:0}` default).
- Lower-order (time) units are exact ms, computed after calendar units, via `shiftTo` (so `["days","hours"]` gives integral days + fractional hours).
- Sign: computed on the absolute ordering then negated (`i1.diff(i2, ["months","days"])` → `{months:-16, days:-19.03125}`).
- `durOpts.conversionAccuracy` sets the resulting Duration's accuracy (affects later `as`/`shiftTo`, not the diff values).

Verified examples (NY):
| expression | result |
|---|---|
| `1983-10-14T10:30 − 1982-05-25T09:45` default | `{milliseconds: 43807500000}` |
| … `"hours"` | `{hours: 12168.75}` |
| … `["months","days"]` | `{months:16, days:19.03125}` |
| … `["months","days","hours"]` | `{months:16, days:19, hours:0.75}` |
| … `"years"` | `{years: 1.388063524590164}` |
| … all units | `{years:1, months:4, days:19, hours:0, minutes:45, seconds:0, milliseconds:0}` |
| … `"quarters"` | `{quarters: 5.543571751923947}` |
| … `"weeks"` | `{weeks: 72.43303571428571}` |
| `2017-03-13 − 2017-02-13`, months | `{months:1}` (and `days` → `{days:28}`) |
| `2017-03-13 − 2017-02-11`, [months,days] | `{months:1, days:2}` |
| `2017-02-28 − 2017-01-31`, months | `{months:1}` (Jan 31 + 1 month clamps to Feb 28) |
| `2017-03-31 − 2017-02-28`, months | `{months: 1.096774193548387}` (= 1 + 3/31) |
| `2017-03-01 − 2017-01-31`, [months,days] | `{months:1, days:1}` |
| `2021-04-01 − 2020-02-29`, [years,months,days] | `{years:1, months:1, days:3}` and `left.plus(diff).equals(right)` |
| `2021-02-28 − 2020-02-29`, years | `{years:1}` |
| NY `2017-03-13 − 2017-03-12` hours / days / ms | `{hours:23}` / `{days:1}` / `{milliseconds:82800000}` |
| `2017-03-13T00:00 − 2017-03-11T12:00`, [days,hours] | `{days:1, hours:12}` |
| `2017-06-07T21:00 − 2017-06-01T22:00`, [weeks,days,hours] | `{weeks:0, days:5, hours:23}` |
| UTC `2022-05-05T23:00` → Madrid `2022-05-10T00:00`, [days,hours,minutes] | `{days:3, hours:23, minutes:0}`; `"days"` → `3.9583333333333335` |
| `2019-04-01T12:42:07.128Z − 2019-03-31T12:42:07.038Z` [months,days,hours] | months 0, days 1 (doc test) |
`diffNow(unit, opts)` = `this.diff(DateTime.now(), unit, opts)`.

### 3.9 Comparisons & DST queries
- `equals(o)`: both valid && same ms && `zone.equals` && `loc.equals` (locale, numberingSystem, outputCalendar; weekSettings ignored). `iso.equals(iso.setZone("utc"))` → false; `.setLocale("fr")` → false.
- `hasSame(other, unit, opts)`: invalid this → false; `adj = this.setZone(other.zone, {keepLocalTime:true})`; return `adj.startOf(unit,opts) <= other.ms <= adj.endOf(unit,opts)`. I.e. compares **this DT's local calendar fields** against other's local fields (zones ignored). `NY 2017-05-15T23:00` vs `Tokyo 2017-05-15T23:00` same day → true. Weeks use ISO Monday weeks unless useLocaleWeeks (uses this DT's locale).
- `isInDST`: fixed zone → false; else `offset > set({month:1, day:1}).offset || offset > set({month:5}).offset` (Jan 1 and May same-day comparisons handle both hemispheres). Sydney January → true.
- `getPossibleOffsets()`: invalid or fixed → `[this]`. `localTS = objToLocalTS(c)`; `oEarlier = zone.offset(localTS − 1 day)`; `oLater = zone.offset(localTS + 1 day)`; `o1 = zone.offset(localTS − oEarlier min)`, `o2 = zone.offset(localTS − oLater min)`; if `o1 == o2` → `[this]`; `ts1 = localTS − o1 min`, `ts2 = localTS − o2 min`; if both map back to the same wall time (h/m/s/ms) → `[clone(ts1), clone(ts2)]` (earlier-offset-first means the **pre-transition offset first**: NY `01:30` → `[-04:00, -05:00]`; Berlin `2023-10-29T02:30` → `[+02:00, +01:00]`), else `[this]` (gaps return just this).
- `Info.hasDST(zone = default)`: `proto = DateTime.now().setZone(zone).set({month:12})`; `!zone.isUniversal && proto.offset !== proto.set({month:6}).offset`.
- Ordering: `valueOf()` → ms; Rust should implement `Ord` on ms (and `PartialEq` must NOT be ms-only if mirroring `equals`; provide both).

### 3.10 Week numbering (ISO and locale)
Parameters: `minDays` (ISO 4), `sow` start-of-week ISO weekday (ISO 1 = Monday).
```
isoWeekdayToLocal(isoWd, sow) = ((isoWd - sow + 7) % 7) + 1
firstWeekOffset(year, minDays, sow) = -isoWeekdayToLocal(dayOfWeek(year, 1, minDays), sow) + minDays - 1
weeksInWeekYear(wy, minDays=4, sow=1) = (daysInYear(wy) - firstWeekOffset(wy) + firstWeekOffset(wy+1)) / 7

gregorianToWeek({year,month,day}, minDays=4, sow=1):
  ordinal = computeOrdinal(y,m,d)
  weekday = isoWeekdayToLocal(dayOfWeek(y,m,d), sow)
  weekNumber = floor((ordinal - weekday + 14 - minDays) / 7)
  if weekNumber < 1: weekYear = y-1; weekNumber = weeksInWeekYear(weekYear, minDays, sow)
  elif weekNumber > weeksInWeekYear(y, minDays, sow): weekYear = y+1; weekNumber = 1
  else weekYear = y

weekToGregorian({weekYear, weekNumber, weekday}, minDays=4, sow=1):
  wdRef = isoWeekdayToLocal(dayOfWeek(weekYear, 1, minDays), sow)   // weekday of Jan <minDays>
  ordinal = weekNumber*7 + weekday - wdRef - 7 + minDays
  if ordinal < 1: year = weekYear-1; ordinal += daysInYear(year)
  elif ordinal > daysInYear(weekYear): year = weekYear+1; ordinal -= daysInYear(weekYear)
  else year = weekYear
  → uncomputeOrdinal(year, ordinal)
```
For local weeks, `weekday` here is the *local* weekday (1 = locale's first day). `localWeekday`/`localWeekNumber`/`localWeekYear` getters use `(loc.getMinDaysInFirstWeek(), loc.getStartOfWeek())`.

ISO examples (verified): 2005-01-01 → 2004-W53-6; 2005-01-02 → 2004-W53-7; 2007-01-01 → 2007-W01-1; 2007-12-31 → 2008-W01-1; 2008-12-29 → 2009-W01-1; 2009-12-31 → 2009-W53-4; 2010-01-03 → 2009-W53-7; 2010-01-04 → 2010-W01-1; 2014-12-31 → 2015-W01-3; 2020-12-31 → 2020-W53-4; 2021-01-03 → 2020-W53-7. weeksInWeekYear: 2004 → 53, 2013 → 52, 2009 → 53, 2015 → 53, 2020 → 53. `fromObject({weekYear:2016, weekNumber:2, weekday:3})` → 2016-01-13; `{weekYear:2009, weekNumber:53, weekday:7}` → 2010-01-03.
en-US local weeks (Sunday start, minDays 1): 2022-01-01 → localWeekYear 2022, localWeekNumber 1, localWeekday 7 (ISO: 2021-W52-6); 2005-01-02 → 2005/2/1; 2007-12-30 → 2008/1/1; `fromObject({localWeekYear:2022, localWeekNumber:1, localWeekday:1},{locale:"en-US"})` → 2021-12-26. `weeksInLocalWeekYear` for 2020-06: en-US 52, de-DE 53. de-DE 2014-12-31 → 2015/1/3.
Format tokens: `kkkk-'W'WW-c` = ISO week date; `n`/`nn`/`ii`/`iiii` local.

### 3.11 toRelative / toRelativeCalendar
```
toRelative(options):
  if invalid: return null
  base = options.base || DateTime.fromObject({}, {zone: this.zone})    // now, in this DT's zone
  padding = options.padding ? (this < base ? -options.padding : options.padding) : 0
  units = ["years","months","days","hours","minutes","seconds"]; unit = options.unit
  if options.unit is an array: units = options.unit; unit = undefined
  return diffRelative(base, this.plus(padding), {...options, numeric:"always", units, unit})

toRelativeCalendar(options):
  if invalid: return null
  return diffRelative(options.base || DateTime.fromObject({}, {zone:this.zone}), this,
                      {...options, numeric:"auto", units:["years","months","days"], calendary:true})

diffRelative(start, end, opts):
  round = opts.round ?? true; rounding = opts.rounding ?? "trunc"
  format(c, unit):
     c = roundTo(c, (round || opts.calendary) ? 0 : 2, opts.calendary ? "round" : rounding)
     return end.loc.clone(opts).relFormatter(opts).format(c, unit)
  differ(unit):
     if opts.calendary:
        return end.hasSame(start, unit) ? 0 : end.startOf(unit).diff(start.startOf(unit), unit).get(unit)
     return end.diff(start, unit).get(unit)
  if opts.unit: return format(differ(opts.unit), opts.unit)
  for unit in opts.units:
     count = differ(unit)
     if |count| >= 1: return format(count, unit)
  return format(start > end ? -0 : 0, last(opts.units))
```
`roundTo(x, digits, mode)`: factor 10^digits; trunc/round (`Math.round`, i.e. half toward +∞)/floor/ceil/expand (away from zero); unknown → RangeError.
Formatter: if locale is English (en / en-US) the built-in `formatRelativeTime(unit, count, numeric, narrow = style !== "long")` is used; else `Intl.RelativeTimeFormat(intl, opts).format(count, unit)` (opts include `style`, `numeric`, `localeMatcher`…).

Built-in English `formatRelativeTime(unit, count, numeric="always", narrow=false)`:
```
units = { years:["year","yr."], quarters:["quarter","qtr."], months:["month","mo."], weeks:["week","wk."],
          days:["day","day","days"], hours:["hour","hr."], minutes:["minute","min."], seconds:["second","sec."] }
if numeric == "auto" and unit not in {hours, minutes, seconds}:
   count 1  → days ? "tomorrow"  : "next <singular>"
   count -1 → days ? "yesterday" : "last <singular>"
   count 0  → days ? "today"     : "this <singular>"
isInPast = (count is -0) || count < 0; v = |count|; singular = (v == 1)
fmtUnit = narrow ? (singular ? units[u][1] : (units[u][2] || units[u][1]))
                 : (singular ? units[u][0] : u)            // plural = the unit key itself
return isInPast ? `${v} ${fmtUnit} ago` : `in ${v} ${fmtUnit}`
```
Verified (base 2020-06-15T12:00 NY, en-US): +1d "in 1 day"; −2d "2 days ago"; +36h "in 1 day"; −36h "1 day ago"; −36h round:false "1.5 days ago"; −2d unit:"hours" "48 hours ago"; +0 "in 0 seconds"; −0.5 s "0 seconds ago"; −1 ms "0 seconds ago"; +13 months "in 1 year"; −1y−1d "1 year ago"; +2 weeks "in 14 days" (weeks not in default list); unit:"weeks" "in 2 weeks"; style short +1d "in 1 day"; narrow +2d "in 2 days"; short +2h "in 2 hr."; +59m50s "in 59 minutes"; with padding 60000 → "in 1 hour"; +1d12h rounding round/expand "in 2 days"; −1d12h floor "2 days ago", ceil "1 day ago"; quarters unit "in 1 quarter"; −30s "30 seconds ago"; +1m59s "in 1 minute"; +29d "in 29 days"; +31d "in 1 month"; +31d unit weeks "in 4 weeks". Locales via Intl: es "dentro de 1 día", fr "dans 1 jour", de −2d "vor 2 Tagen", fr short "dans 1 j".
toRelativeCalendar (en-US): +1d "tomorrow"; −1d "yesterday"; 0 "today"; −2d "2 days ago"; +13h from noon "tomorrow"; +1mo "next month"; −1mo "last month"; +1y "next year"; −3y "3 years ago"; +20d (crossing month) "next month"; −20d "last month"; unit weeks +7d "next week"; unit weeks +1d (same week) "this week"; +200d "next year"; +1mo unit days "in 30 days"; style short +3d "in 3 days". Intl: es "mañana", fr "demain", fr +2d "après-demain".

### 3.12 Validity rules (creation validators)
| check | rule |
|---|---|
| year | integer (any sign) |
| month | integer 1..12 |
| day | integer 1..daysInMonth(year, month) |
| ordinal | integer 1..daysInYear(year) |
| weekYear | integer |
| weekNumber | integer 1..weeksInWeekYear(weekYear, minDays, sow) |
| weekday | integer 1..7 |
| hour | integer 0..23, **or 24 iff minute = second = millisecond = 0** (→ next day 00:00) |
| minute, second | integer 0..59 (no leap seconds: `utc(2016,12,31,23,59,60)` invalid) |
| millisecond | integer 0..999 |
Order of reporting: year, month, day (or week/ordinal checks) then hour, minute, second, millisecond. Reason `"unit out of range"`, explanation ``you specified ${value} (of type ${typeof value}) as a ${unit}, which is invalid`` with unit names `year, month, day, ordinal, weekYear, week, weekday, hour, minute, second, millisecond`.
Range: valid instants are `|ts| <= 8.64e15` ms (−271821-04-20T00:00Z … +275760-09-13T00:00Z); anything producing a NaN date → invalid "invalid input". `fromMillis` pre-checks and returns "Timestamp out of range". A non-UTC zone can make a valid ts render as local fields just outside (e.g. NY at 8.64e15 → `+275760-09-12T20:00:00.000-04:00`, valid).

### 3.13 Other DateTime behaviour details
- **Constructor/`clone` caching**: when a new DateTime has the same ts and an equal zone as the source, `c` and `o` are copied; otherwise `o = zone.offset(ts)` (or the precomputed offset from fixOffset) and `c = tsToObj(ts, o)`.
- **`setZone(zone, {keepLocalTime|keepCalendarTime})`**: normalize zone; if `zone.equals(this.zone)` → return this (no change, even with keepLocalTime); invalid zone → invalid DT "unsupported zone"; else if keepLocalTime: `[ts,_,wasHole] = fixOffset(objToLocalTS(this.toObject()), zone.offset(this.ts), zone)`; clone with new ts/zone/wasHole. NY `2017-05-15T09:10:23` → Paris keepLocalTime `09:10:23+02:00`; plain → `15:10:23+02:00`. `toUTC()` → `13:10:23Z`; `toUTC(60)` → `14:10:23+01:00`; `toUTC(0,{keepLocalTime:true})` → `09:10:23Z`.
- **`toLocal()`** = `setZone(Settings.defaultZone)` (the *default* zone, not necessarily the system zone).
- **`until(other)`**: invalid this → returns **this** (a DateTime, not an Interval); else `Interval.fromDateTimes(this, other)`.
- **`min/max`**: all args must be DateTimes (else throw); empty → undefined; ties keep the first; comparison by `valueOf()` (invalid DTs have NaN → `Math.min` with NaN returns NaN, the reduction keeps the earlier "best" — result for `min(valid, invalid)` is not meaningful; observed `undefined`-ish/null in JSON; treat as unspecified).
- **`toObject({includeConfig})`**: `{year, month, day, hour, minute, second, millisecond}` (+ `outputCalendar`, `numberingSystem`, `locale` when includeConfig); invalid → `{}`.
- **`toMillis` / `valueOf`** → ts or NaN; `toSeconds` → ts/1000 (fractional); `toUnixInteger` → `floor(ts/1000)` (`fromMillis(-1500).toUnixInteger()` = −2); `toJSON` → toISO (null if invalid); `toBSON` → JS Date; `toJSDate` → Date(ts or NaN).
- **`toString()`** → `toISO()` or `"Invalid DateTime"`.
- **`get(unit)`** → `this[unit]` literally (no normalization: `get("months")` is undefined; `get("weekday")` works).
- **`resolvedLocaleOptions(opts)`** → `{locale, numberingSystem, outputCalendar}` from `Intl.DateTimeFormat.resolvedOptions()` (en-US → `{locale:"en-US", numberingSystem:"latn", outputCalendar:"gregory"}`).

---

## 4. Duration algorithms

### 4.1 Representation
`values` holds only the units that were specified (in insertion order of the source object; operations that rebuild values use canonical order). Getters return `values[u] || 0` (NaN if invalid). Values may be fractional and of mixed sign. `toObject()` returns a shallow copy of `values` (`{}` if invalid).

### 4.2 Conversion matrices (exact)
Casual (default):
| from \ to | quarters | months | weeks | days | hours | minutes | seconds | milliseconds |
|---|---|---|---|---|---|---|---|---|
| years | 4 | 12 | 52 | 365 | 8760 | 525600 | 31536000 | 31536000000 |
| quarters | | 3 | 13 | 91 | 2184 | 131040 | 7862400 | 7862400000 |
| months | | | 4 | 30 | 720 | 43200 | 2592000 | 2592000000 |
| weeks | | | | 7 | 168 | 10080 | 604800 | 604800000 |
| days | | | | | 24 | 1440 | 86400 | 86400000 |
| hours | | | | | | 60 | 3600 | 3600000 |
| minutes | | | | | | | 60 | 60000 |
| seconds | | | | | | | | 1000 |

Longterm (`conversionAccuracy: "longterm"`), with `Y = 146097/400 = 365.2425` days, `M = 146097/4800 = 30.436875` days:
| from \ to | quarters | months | weeks | days | hours | minutes | seconds | milliseconds |
|---|---|---|---|---|---|---|---|---|
| years | 4 | 12 | Y/7 = 52.1775 | Y | Y·24 | Y·1440 | Y·86400 | Y·86400000 = 31556952000 |
| quarters | | 3 | Y/28 = 13.044375 | Y/4 = 91.310625 | Y·24/4 | Y·1440/4 | Y·86400/4 | Y·86400000/4 |
| months | | | M/7 = 4.348125 | M | M·24 | M·1440 | M·86400 | M·86400000 = 2629746000 |
| weeks…seconds | same as casual | | | | | | | |
(The Luxon docs table says quarter→weeks 13.04435; the code computes 13.044375.)

Notes: casual is internally inconsistent (months→weeks 4 = 28 days vs months→days 30; `Duration.fromObject({years:1}).shiftTo("months").shiftTo("days").as("years")` = 0.9863013698630136). Custom matrix: any object with the same shape (`matrix[bigger][smaller]` multipliers; must contain every pair used) passed via `opts.matrix`; e.g. a 10-hour day matrix makes `{days:1}.as("hours")` = 10.

**Matrix ownership quirk**: the matrix is chosen at construction (`opts.matrix` or by accuracy) and copied by every derived Duration. `reconfigure({conversionAccuracy:"longterm"})` sets `conversionAccuracy` to "longterm" but **keeps the old matrix** (because `clone` passes the existing matrix explicitly) → `Duration.fromObject({years:1}).reconfigure({conversionAccuracy:"longterm"}).as("days")` = **365** in 3.7.2 (docs claim this produces a longterm duration). Decide whether to replicate (recommended: fix, document).

### 4.3 `toMillis()`
`sum = values.milliseconds ?? 0; for unit in [seconds, minutes, hours, days, weeks, months, quarters, years]: if values[unit]: sum += values[unit] * matrix[unit].milliseconds`. Casual: `{months:1}` = 2592000000, `{years:1}` = 31536000000; longterm year = 31556952000.

### 4.4 `shiftTo(...units)` (also used by `as`, `normalize`, `rescale`, `shiftToAll`, `toFormat`, `diff`)
Invalid → this. If no units given, use `Object.keys(values)` (current units); else normalize each (throws on unknown). Work on `accumulated = toObject()`; `built = {}`.

```
Pass 1 (largest → smallest over orderedUnits):
  lastUnit = undefined; lastUnitTotal = 0
  for i, k in orderedUnits:
    if k not in units: continue
    if lastUnit: lastUnitTotal *= matrix[lastUnit][k]          // keep running total in unit k
    lastUnit = k
    own = 0
    for (ak, av) in accumulated:                              // iteration in object key order
      if ak == k: own += av
      elif i > index(ak):        // ak is bigger than k: down-convert everything left of it
        own += matrix[ak][k] * av; accumulated[ak] = 0
      else:                      // ak smaller: pull whole k-units out of it
        conv = matrix[k][ak]; toConvert = trunc(av / conv)
        accumulated[ak] -= toConvert * conv; own += toConvert
    own = snapFloatingPoint(own)          // round to nearest int if within 4*EPSILON*max(1,|r|)
    accumulated[k] = own % 1              // fractional part kept for later (JS % keeps sign)
    built[k] = trunc(own); lastUnitTotal += built[k]
  for key in accumulated with value != 0:              // leftovers into the smallest target unit
    toAdd = key == lastUnit ? accumulated[key] : accumulated[key] / matrix[lastUnit][key]
    built[lastUnit] += toAdd; lastUnitTotal += toAdd

Pass 2 (sign consistency): overallSign = sign(lastUnitTotal)
  if overallSign != 0:
    for unit in reverse(orderedUnits) (smallest → largest) that is in built:
      if sign(built[unit]) not in {0, overallSign}:
        find next larger unit h in built:
          conv = matrix[h][unit]
          toBorrow = trunc((built[unit] + (conv-1)*sign(built[unit])) / conv)   // integer divide rounding away from 0
          built[h] += toBorrow; built[unit] -= toBorrow*conv

Pass 3 (push fractions down): for unit in orderedUnits (largest → smallest), unit != lastUnit, in built,
     if built[unit] not integer: move fractional part (value % 1) * matrix[unit][nextSmallerInBuilt] into next smaller built unit; built[unit] = trunc

Pass 4 (carry overflow up): for unit in reverse(orderedUnits) (smallest → largest) that is in units:
     for ak in built where ak is smaller than unit:
        conv = matrix[unit][ak]; toConvert = trunc(built[ak]/conv)
        built[unit] += toConvert; built[ak] -= toConvert*conv
return clone(values = built, replacing)
```
Result: only target units, fractions only in the smallest target unit, all signs consistent with the overall sign.

Verified:
| expression | result |
|---|---|
| `{hours:1, seconds:30}.shiftTo("minutes","milliseconds")` | `{minutes:60, milliseconds:30000}` |
| `{days:396}.shiftTo("years","months","hours")` | `{years:1, months:1, hours:24}` |
| `{years:1, days:-1}.shiftTo("months","days")` | `{months:11, days:29}` |
| `{months:4, weeks:2, days:6}.shiftTo("weeks","hours")` | `{weeks:18, hours:144}` |
| `{hours:2.5}.shiftTo("hours","minutes")` | `{hours:2, minutes:30}` |
| `{minutes:-125}.shiftTo("hours","minutes")` | `{hours:-2, minutes:-5}` |
| `{hours:3, minutes:-122}.shiftTo("hours","minutes")` | `{hours:0, minutes:58}` |
| `{years:2.5}.shiftTo("years","months")` | `{years:2, months:6}` |
| `{milliseconds:1}.shiftTo("years")` | `{years: 3.1709791983764586e-11}` |
| `{minutes:61}.shiftTo("hours")` | `{hours: 1.0166666666666666}` |
| `{minutes:0.3}.shiftTo("seconds")` | `{seconds:18}` (snapFloatingPoint) |
| `{days:1.1}.shiftTo("days","hours")` | `{days:1, hours:2.400000000000002}` (float noise is NOT snapped in leftovers) |

`as(unit)` = `shiftTo(unit).get(unit)`: `{years:1}.as("days")` 365; `.as("months")` 12; `{hours:60}.as("days")` 2.5; `{months:4,weeks:2,days:6}.as("days")` 140; `{quarters:1}.as("days")` 91; `{weeks:1}.as("months")` 0.25; `{years:1}.as("weeks")` 52; longterm `{years:1}.as("days")` 365.2425, `.as("weeks")` 52.1775; `{months:1}.as("weeks")` 4; `{weeks:5}.as("months")` 1.25.

### 4.5 normalize / rescale / shiftToAll / removeZeros
- `normalize()` = `shiftTo()` with current keys. `{years:2, days:5000}` → `{years:15, days:255}`; `{days:5000}` → unchanged; `{hours:12, minutes:-45}` → `{hours:11, minutes:15}`; `{years:2.5, days:0, hours:0}` → `{years:2, days:182, hours:12}`; `{hours:-12, minutes:45}` → `{hours:-11, minutes:-15}`; `{years:1, months:-13}` → `{years:0, months:-1}`; `{seconds:-0.5, minutes:1}` → `{minutes:1, seconds:-0.5}` (mixed sign survives: Pass 2 computes `toBorrow = trunc((-0.5 + 59·(-1))/60) = trunc(-0.99) = 0`, so a fractional opposite-sign remainder smaller than one unit is never fixed; replicate by implementing the passes exactly).
- `shiftToAll()` = `shiftTo("years","months","weeks","days","hours","minutes","seconds","milliseconds")` (**no quarters**; quarters are converted into months): `{milliseconds:90000}` → `{years:0, months:0, weeks:0, days:0, hours:0, minutes:1, seconds:30, milliseconds:0}`; `{quarters:1}` → months 3.
- `rescale()` = `shiftToAll()` then drop keys whose value === 0: `{milliseconds:90000}` → `{minutes:1, seconds:30}`; `{hours:25, minutes:-1}` → `{days:1, minutes:59}`; `{days:400}` → `{years:1, months:1, days:5}`; `{}` → `{}`.
- `removeZeros()` drops zero-valued keys (`{years:2, days:0}` → `{years:2}`).

### 4.6 Arithmetic & misc
- `plus(x)`: `dur = fromDurationLike(x)`; for each unit in canonical order present in either: `result[u] = dur.get(u) + this.get(u)`; values replaced (key order canonical). `{hours:1}.plus(1000)` → `{hours:1, milliseconds:1000}`; no normalization (`{hours:1,minutes:5}.minus({hours:2})` → `{hours:-1, minutes:5}`). Float addition as JS (`0.1 h + 0.2 h` = 0.30000000000000004).
- `minus(x)` = `plus(fromDurationLike(x).negate())`.
- `negate()`: each value → `v === 0 ? 0 : -v` (avoids −0).
- `mapUnits(fn)`: `result[k] = asNumber(fn(v, k))` for existing keys (throws if fn returns non-finite/boolean/"").
- `set(values)`: merge normalized values into existing (keeps others).
- `reconfigure({locale, numberingSystem, conversionAccuracy, matrix})`: see matrix quirk 4.2.
- `get(unit)` = getter of normalized unit (throws on unknown unit).
- `equals(other)`: both valid, `loc.equals`, and for every unit `eq(a,b)` where undefined ≡ 0. `{hours:1}` equals `{hours:1, minutes:0}` → true; `{hours:1}` vs `{minutes:60}` → false; different locale → false. (conversionAccuracy/matrix not compared.)
- `fromObject(obj)`: obj must be a non-null object else throw `InvalidArgumentError("Duration.fromObject: argument expected to be an object, got <type|null>")`; empty object → empty duration (toISO "PT0S", toMillis 0).
- `fromMillis(n, opts)` = `fromObject({milliseconds:n}, opts)`.
- Duration default locale = system locale (`Locale.fromObject(opts)`), used by toFormat numbers and toHuman.
- `Duration.invalid(reason, explanation)`: invalid durations return NaN for numbers, null for toISO/toJSON/toString? — **toString returns null** (it is `toISO()`), `toFormat`/`toHuman` return `"Invalid Duration"`, `toObject` `{}`, operations return the same invalid duration.

### 4.7 `toISO()`
```
if invalid: null
s = "P"
if years != 0:               s += num(years) + "Y"
if months != 0 || quarters != 0: s += num(months + 3*quarters) + "M"
if weeks != 0:               s += num(weeks) + "W"
if days != 0:                s += num(days) + "D"
if hours||minutes||seconds||milliseconds != 0: s += "T"
if hours != 0:               s += num(hours) + "H"
if minutes != 0:             s += num(minutes) + "M"
if seconds != 0 || milliseconds != 0: s += num(roundTo(seconds + milliseconds/1000, 3)) + "S"
if s == "P": s += "T0S"
num(v) = String(v) unless it contains "e", then v.toFixed(20) with trailing zeros/point stripped
```
Examples: `{years:3, seconds:45}` → `P3YT45S`; `{months:4, seconds:45}` → `P4MT45S`; `{milliseconds:6}` → `PT0.006S`; `{}` → `PT0S`; `{quarters:1, months:1}` → `P4M`; `{seconds:1, milliseconds:-500}` → `PT0.5S`; `{hours:-1, minutes:30}` → `PT-1H30M`; `{seconds:1e21}` → `PT1e+21S` (toFixed returns exponent form ≥1e21); `{seconds:1e-7}` → `PT0S`; `{milliseconds:1234567}` → `PT1234.567S`; `{weeks:2, days:3}` → `P2W3D` (weeks combined with other units — not strictly ISO). Mixed signs are emitted per component; the leading `-P` form is never produced.

### 4.8 `toISOTime(opts)`
Invalid → null; `ms = toMillis()`; if `ms < 0 || ms >= 86400000` → null; else `DateTime.fromMillis(ms, {zone:"UTC"}).toISOTime({suppressMilliseconds:false, suppressSeconds:false, includePrefix:false, format:"extended", ...opts, includeOffset:false})`. `{hours:11}` → `11:00:00.000`; suppressMilliseconds → `11:00:00`; suppressSeconds → `11:00`; includePrefix → `T11:00:00.000`; basic → `110000.000`; `{hours:24}` → null; `{days:0.5, minutes:3}` → `12:03:00.000`.

### 4.9 `toFormat(fmt, {floor = true, round, signMode = "negative"})`
1. `floor = opts.round !== false && opts.floor !== false`.
2. Tokenize `fmt` with the shared tokenizer (§5.1). Token → unit by **first letter**: `S` ms, `s` seconds, `m` minutes, `h` hours, `d` days, `w` weeks, `M` months, `y` years; anything else is output verbatim (e.g. `q`, `Q`, `x`).
3. `collapsed = dur.shiftTo(<units of all non-literal tokens>)` (so the duration is re-expressed in exactly the used units, larger units absorb smaller ones; e.g. `"M S"` on `{years:1, days:6, seconds:2}` → `12 518402000`).
4. `isNegativeDuration = collapsed.toMillis() < 0`; `largestUnit` = first key of collapsed values.
5. Each token prints `value` with `minimumIntegerDigits = token.length`, no grouping, via the locale's number formatter (Intl.NumberFormat; max 3 fraction digits), `floor` → `Math.floor(value)` first (so `{hours:-1.5}` "h" → `-2`; `{hours:1.5}` "h" → `1`, with `floor:false` → `1.5`).
   - signMode "negative" (default): `signDisplay:"auto"` → minus on every negative unit (`{days:-6, seconds:-2}` "d s" → `-6 -2`).
   - "all": `signDisplay:"always"` (`+6 +2`, `-6 -2`).
   - "negativeLargestOnly": for a negative duration, non-largest units are multiplied by −1 and printed with `signDisplay:"never"`; the largest unit printed with "auto", and if it is 0 it is printed as `-0` so the sign survives: `{days:-6, seconds:-2}` → `-6 2`; `{minutes:-1, seconds:-30}` "m:ss" → `-1:30`; `{seconds:-30}` "m:ss" → `-0:30`.
Verified: `{years:1, days:6, seconds:2}`: `"y d s"` → `1 6 2`; `"yy dd sss"` → `01 06 002`; `{minutes:90}` `"hh:mm:ss"` → `01:30:00`; `{milliseconds:1500}` `"s.SSS"` → `1.500`; `{days:1}` `"w d 'days'"` → `0 1 days`; `{hours:2}` `"q Q x"` → `q Q x`; numbering system arab `{hours:1,minutes:2}` `"hh:mm"` → `٠١:٠٢`.

### 4.10 `toHuman(opts)`
```
if invalid: "Invalid Duration"
showZeros = opts.showZeros !== false
parts = for unit in orderedUnits:
   if unit == "quarters": skip
   val = values[unit]
   if unit == "months" and values.quarters: val = (val ?? 0) + quarters*3       // quarters folded into months
   if val undefined or (val == 0 and !showZeros): skip
   Intl.NumberFormat(locale, {style:"unit", unitDisplay:"long", ...opts, unit: unit without trailing "s"}).format(val)
Intl.ListFormat(locale, {type:"conjunction", style: opts.listStyle || "narrow", ...opts}).format(parts)
```
en-US: `{months:1, weeks:0, hours:5, minutes:6}` → `"1 month, 0 weeks, 5 hours, 6 minutes"`; listStyle long → `"1 month, 0 weeks, 5 hours, and 6 minutes"`; unitDisplay short → `"1 mth, 0 wks, 5 hr, 6 min"`; showZeros false → `"1 month, 5 hours, 6 minutes"`; `{quarters:2, months:1}` → `"7 months"`; `{}` → `""`; `{seconds:1.5}` → `"1.5 seconds"`; `{days:-2}` → `"-2 days"`; fr `{hours:1, minutes:2}` → `"1 heure, 2 minutes"`. No normalization is done (it prints the units as stored). **Needs Intl unit + list formatting even for English** (no built-in fallback).

### 4.11 ISO parsing for durations — see §5.10.

---

## 4B. Interval algorithms
- Construction (`fromDateTimes(start, end)`): each endpoint via `friendlyDateTime` (DateTime → itself; object with numeric `valueOf()` such as a JS Date → `fromJSDate`; other object → `fromObject`; else throw InvalidArgumentError "Unknown datetime argument"). Validation: start missing/invalid → invalid "missing or invalid start"; end → "missing or invalid end"; `end < start` → "end before start" with explanation `The end of an interval must be after its start, but you had start=<ISO> and end=<ISO>`. Empty intervals (start == end) are valid. Endpoints may be in different zones/locales.
- `after(start, dur)` = `fromDateTimes(dt, dt.plus(dur))`; `before(end, dur)` = `fromDateTimes(dt.minus(dur), dt)`. `after(2017-01-31, {months:1})` → `2017-01-31/2017-02-28`; `before(2017-03-31, {months:1})` → `2017-02-28/2017-03-31`.
- `start`, `end` (null if invalid), `lastDateTime` = `e.minus(1)`.
- `length(unit="milliseconds")` = `toDuration(unit).get(unit)` (i.e. `e.diff(s, unit)`; calendar-aware with fractional part). `[2017-01-01, 2017-03-15T12:00)` UTC: ms 6350400000, days 73.5, months 2.467741935483871, years 0.20136986301369864.
- `count(unit="milliseconds", opts)`: `start = s.startOf(unit, opts)`; `end = (opts.useLocaleWeeks ? e.reconfigure({locale: start.locale}) : e).startOf(unit, opts)`; return `floor(end.diff(start, unit).get(unit)) + (end.ms !== this.e.ms ? 1 : 0)`. Counts calendar units touched: example above → days 74, months 3, years 1, weeks 12, ms 6350400000; `[Jan 1, Jan 2)` days → 1; empty `[Jan 1, Jan 1)` days → 0.
- `hasSame(unit)`: invalid → false; empty → `s.hasSame(e, unit)`; else `e.minus(1).hasSame(s, unit)`.
- `isEmpty()` = `s.ms === e.ms`. `isAfter(dt)` = `s > dt`; `isBefore(dt)` = `e <= dt`; `contains(dt)` = `s <= dt && e > dt` (half-open). All false when invalid.
- `set({start, end})` → `fromDateTimes(start || s, end || e)`.
- `splitAt(...dts)`: map through friendlyDateTime, keep those with `contains(d)`, sort ascending by ms; walk from s producing `[s, next)` pieces ending with e. `[Jan 1, Mar 15 12:00)` split at Feb 1, 2016-01-01 (ignored), Jan 15 → `[Jan 1–Jan 15, Jan 15–Feb 1, Feb 1–Mar 15]`.
- `splitBy(dur)`: invalid or dur invalid or `dur.as("milliseconds") === 0` → `[]`; else pieces end at `start.plus(dur.mapUnits(x => x*idx))` for idx = 1,2,… (multiples from the ORIGINAL start, avoiding clamp drift), last piece clipped at e. `[2017-01-31, 2017-05-01)` by 1 month → `01-31/02-28, 02-28/03-31, 03-31/04-30, 04-30/05-01`.
- `divideEqually(n)` = `splitBy(length() / n).slice(0, n)` (ms-based; `[0ms, 10ms)` / 3 → 3.33 ms steps → pieces end at 3, 6, 10 ms (the plus of fractional ms truncates)).
- `overlaps(o)` = `e > o.s && s < o.e`; `abutsStart(o)` = `+e === +o.s`; `abutsEnd(o)` = `+o.e === +s`; `engulfs(o)` = `s <= o.s && e >= o.e`; `equals(o)` = both valid && `s.equals(o.s) && e.equals(o.e)` (DateTime equality: zone + locale matter).
- `intersection(o)`: `s' = max(s, o.s)`, `e' = min(e, o.e)`; `s' >= e'` → **null**; else new interval. (Abutting intervals → null.)
- `union(o)`: `[min(s), max(e))` (even if disjoint — fills the gap).
- `Interval.merge(list)`: sort by start (mutates input array in JS!), fold: if `current.overlaps(item) || current.abutsStart(item)` → `current.union(item)`, else push current. Returns ascending minimal set.
- `Interval.xor(list)`: endpoints `{time, type:s|e}` flattened, stable-sorted by time; running count += 1 for s, −1 for e; when count becomes 1 set `start = time`; otherwise, if `start` set and `start != time` push `[start, time)`, then `start = null`; finally `merge(results)`. a=[01,10), b=[05,15) → `[01,05), [10,15)`; with c=[03,12) also → `[01,03), [12,15)`.
- `difference(...others)` = `xor([this, ...others]).map(i => this.intersection(i)).filter(i => i && !i.isEmpty())`. a − b → `[01,05)`; a − [03,04) → `[01,03), [04,10)`.
- Output: `toString()` → `"[<s.toISO()> – <e.toISO()>)"` (U+2013 with spaces); `toISO(opts)` → `s.toISO(opts) + "/" + e.toISO(opts)`; `toISODate()`, `toISOTime(opts)` similarly; `toFormat(fmt, {separator = " – "})`; `toLocaleString(formatOpts = DATE_SHORT, opts)` → `Intl.DateTimeFormat(...).formatRange(s, e)` using start's locale & zone (`11/7/2022 – 11/8/2022`; DATE_FULL `November 7 – 8, 2022`; TIME_SIMPLE (UTC) `5:00 – 7:00 PM` — note ICU puts U+2009 thin spaces around the dash and U+202F before AM/PM in ranges); invalid → `"Invalid Interval"` for all string outputs.
- `toDuration(unit, opts)` = `e.diff(s, unit, opts)` (invalid → `Duration.invalid(invalidReason)`).
- `mapEndpoints(fn)` = `fromDateTimes(fn(s), fn(e))`.
- Invalid interval: start/end/lastDateTime null, length/count NaN, splitAt/splitBy/divideEqually `[]`, predicates false, set/intersection/union return this.
- inspect: `Interval { start: <iso>, end: <iso> }` / `Interval { Invalid, reason: <r> }`.

---

## 5. Formatting and parsing

### 5.1 Format-string tokenizer (`Formatter.parseFormat`, shared by toFormat, fromFormat, Duration.toFormat)
```
current = null; currentFull = ""; bracketed = false; splits = []
for c in fmt:
  if c == "'":
     if currentFull.length > 0 || bracketed:
        splits.push({ literal: bracketed || /^\s+$/.test(currentFull),
                      val: currentFull == "" ? "'" : currentFull })     // '' (empty quoted) => literal quote
     current = null; currentFull = ""; bracketed = !bracketed
  elif bracketed: currentFull += c
  elif c == current: currentFull += c                                  // runs of the same char = one token
  else:
     if currentFull.length > 0: splits.push({literal: /^\s+$/.test(currentFull), val: currentFull})
     currentFull = c; current = c
if currentFull.length > 0: splits.push({literal: bracketed || /^\s+$/.test(currentFull), val: currentFull})
```
- Any run of identical characters is a token candidate (`"yyyy"`, `"-"`, `"::"`). Non-letter runs like `-` are *not* marked literal but, being unknown tokens, are output verbatim by toFormat and matched literally by fromFormat (`default: literal`).
- Whitespace-only runs are literal. Text inside quotes is literal. `''` yields a literal `'` (`"MMM d ''yy"` → `Aug 6 '14`). An unterminated quote makes the rest literal (`"yyyy 'abc"` → `2014 abc`).
- Quirk: `''` *inside* a quoted section just closes and reopens the quote and emits nothing: `"'it''s'"` → `its` (not `it's`). Only `''` outside quotes yields a `'`.

### 5.2 `DateTime#toFormat(fmt, opts)` token table
`toFormat` uses `this.loc.redefaultToEN(opts)` (en-US unless a locale is specified). Numbers: if the locale's numbering system is Latin ("fast numbers": numberingSystem latn, or no locale, or locale starts with "en", or Intl-resolved numbering is latn) → `padStart(n, width)` (sign-aware: `-` then zero-padded abs). Otherwise Intl.NumberFormat with `useGrouping:false, minimumIntegerDigits: width`. Names (months/weekdays/meridiem/era) come from built-in English tables in "en" listing mode, else from Intl `formatToParts` extraction (§5.11). If `outputCalendar` is set and not "gregory", the numeric `d dd L LL M MM y yy yyyy yyyyyy` tokens are taken from Intl in that calendar.

Example DT: `2014-08-06T13:07:04.054` America/New_York (EDT), en-US. Verified outputs.

| token | meaning | implementation | example |
|---|---|---|---|
| `S` | millisecond | num(ms) | `54` |
| `SSS` | millisecond padded 3 | num(ms,3) | `054` |
| `u` | fractional seconds (=SSS) | num(ms,3) | `054` |
| `uu` | hundredths | num(floor(ms/10),2) | `05` |
| `uuu` | tenths | num(floor(ms/100)) | `0` |
| `s` / `ss` | second | num / pad 2 | `4` / `04` |
| `m` / `mm` | minute | | `7` / `07` |
| `h` / `hh` | hour 1-12 | `hour%12 == 0 ? 12 : hour%12` | `1` / `01` |
| `H` / `HH` | hour 0-23 | | `13` / `13` |
| `Z` | narrow offset | formatOffset narrow; **`Z` only if `opts.allowZ`** (never in user toFormat) | `-4` (`+5:30`, UTC `+0`) |
| `ZZ` | short offset | `±HH:MM` | `-04:00` |
| `ZZZ` | techie offset | `±HHMM` | `-0400` |
| `ZZZZ` | short offset name | `zone.offsetName(ts,{format:"short", locale})` | `EDT` (UTC → `UTC`; fixed → `UTC+5:30`) |
| `ZZZZZ` | long offset name | format long | `Eastern Daylight Time` |
| `z` | zone name | `dt.zoneName` | `America/New_York` |
| `a` | meridiem | English `AM`/`PM` (hour<12 → AM) or Intl dayPeriod with `{hour:"numeric", hourCycle:"h12"}` | `PM` |
| `d` / `dd` | day of month | | `6` / `06` |
| `c` / `E` | ISO weekday number | | `3` |
| `ccc` / `EEE` | short weekday (standalone / format) | | `Wed` |
| `cccc` / `EEEE` | long weekday | | `Wednesday` |
| `ccccc` / `EEEEE` | narrow weekday | | `W` |
| `L` / `M` | month number | | `8` |
| `LL` / `MM` | month padded | | `08` |
| `LLL` / `MMM` | short month (standalone / format) | | `Aug` |
| `LLLL` / `MMMM` | long month | | `August` (ru: `август` / `августа`) |
| `LLLLL` / `MMMMM` | narrow month | | `A` |
| `y` | year | num(year) | `2014` (−44 → `-44`) |
| `yy` | 2-digit year | `num(String(year).slice(-2), 2)` | `14` (5 → `05`, −44 → `44`) |
| `yyyy` | year padded 4 | | `2014` (5 → `0005`, −44 → `-0044`) |
| `yyyyyy` | year padded 6 | | `002014` (−44 → `-000044`) |
| `G` / `GG` / `GGGGG` | era short/long/narrow | English: year < 0 → BC else AD (year 0 = AD) | `AD` / `Anno Domini` / `A` |
| `kk` | ISO week year 2-digit | | `14` |
| `kkkk` | ISO week year padded 4 | | `2014` |
| `W` / `WW` | ISO week number | | `32` |
| `ii` / `iiii` | local week year | | `14` / `2014` |
| `n` / `nn` | local week number | | `32` |
| `o` / `ooo` | ordinal | | `218` |
| `q` / `qq` | quarter | | `3` / `03` |
| `X` | unix seconds | num(floor(ts/1000)) | `1407344824` |
| `x` | unix ms | num(ts) | `1407344824054` |
| `D` `DD` `DDD` `DDDD` | macros = DATE_SHORT / DATE_MED / DATE_FULL / DATE_HUGE via Intl (system locale default) | | `8/6/2014`, `Aug 6, 2014`, `August 6, 2014`, `Wednesday, August 6, 2014` |
| `t` `tt` `ttt` `tttt` | TIME_SIMPLE / WITH_SECONDS / WITH_SHORT_OFFSET / WITH_LONG_OFFSET | | `1:07 PM`, `1:07:04 PM`, `1:07:04 PM EDT`, `1:07:04 PM Eastern Daylight Time` |
| `T` `TT` `TTT` `TTTT` | 24-hour variants | | `13:07`, `13:07:04`, `13:07:04 EDT`, `13:07:04 Eastern Daylight Time` |
| `f` `ff` `fff` `ffff` | DATETIME_SHORT / MED / FULL / HUGE | | `8/6/2014, 1:07 PM`, `Aug 6, 2014, 1:07 PM`, `August 6, 2014 at 1:07 PM EDT`, `Wednesday, August 6, 2014 at 1:07 PM Eastern Daylight Time` |
| `F` `FF` `FFF` `FFFF` | *_WITH_SECONDS variants | | `8/6/2014, 1:07:04 PM`, `Aug 6, 2014, 1:07:04 PM`, `August 6, 2014 at 1:07:04 PM EDT`, `Wednesday, August 6, 2014 at 1:07:04 PM Eastern Daylight Time` |
| anything else | emitted verbatim | | `yyyyy`→`yyyyy`, `SS`→`SS`, `sss`→`sss`, `HHH`, `Q`, `ww`, `b`, `j` verbatim |

Other verified outputs: UTC DT `"Z ZZ ZZZ ZZZZ ZZZZZ z"` → `+0 +00:00 +0000 UTC UTC UTC`; `UTC+5:30` → `+5:30 +05:30 +0530 UTC+5:30 UTC+5:30 UTC+5:30`; `UTC-9` → `-9 -09:00 -0900 UTC-9 UTC-9 UTC-9`; hour 0 `"h hh a H"` → `12 12 AM 0`; hour 12 → `12 12 PM`; fr `"cccc EEEE LLLL MMMM LLL MMM a G"` → `mercredi mercredi août août août août PM ap. J.-C.`; invalid DT → `"Invalid DateTime"`.

`formatOffset(offsetMinutes, format)`: `hours = trunc(|o|/60)`, `minutes = trunc(|o| % 60)`, `sign = o >= 0 ? "+" : "-"`; narrow `±H` + (`:M` if minutes > 0, minutes NOT padded: −330 → `-5:30`, 307 → `+5:7`); short `±HH:MM`; techie `±HHMM`; other → RangeError.

### 5.3 `DateTime.fromFormat(text, fmt, opts)` parser
1. Locale: `Locale.fromOpts({locale, numberingSystem, defaultToEN: true})` (en-US unless specified or Settings.defaultLocale set).
2. Tokenize (5.1) then **expand macro tokens**: for each non-literal token whose value is a macro (`D`…`FFFF`), call Intl `formatToParts` on a fixed dummy date (`DateTime.fromMillis(1555555555555)`) with the macro's options and map each part to a token (`partTypeStyleToTokenVal`): year 2-digit→`yy`, numeric→`yyyyy`; month numeric→`M`, 2-digit→`MM`, short→`MMM`, long→`MMMM`; day numeric→`d`, 2-digit→`dd`; weekday short→`EEE`, long→`EEEE`; dayPeriod→`a`; hour → `h`/`hh` (12h) or `H`/`HH` (24h) depending on explicit hour12/hourCycle else resolved `hour12`; minute→`m`/`mm`; second→`s`/`ss`; timeZoneName short→`ZZZ`, long→`ZZZZZ`; literal parts → literal tokens, **except whitespace-only literals which become the special `" "` token** (matches one non-newline whitespace char `[^\S\n\r]`, so U+202F/NBSP work). If any part has no token mapping, the macro is left unexpanded (then treated as literal text).
   - en-US expansions: `D` → `M/d/yyyyy`, `DD` → `MMM d, yyyyy`, `DDD` → `MMMM d, yyyyy`, `DDDD` → `EEEE, MMMM d, yyyyy`, `t` → `h:m a`, `T` → `H:m`, `f` → `M/d/yyyyy, h:m a`, `fff` → `MMMM d, yyyyy 'at' h:m a ZZZ` (parseable only if the offset is numeric, so practically never), en-GB `DDDD` → `EEEE, d MMMM yyyyy`. (`DateTime.expandFormat` / `parseFormatForOpts` return these strings; note minutes map to `m` since presets use `minute:"numeric"`.)
3. Each token → `{regex, deser}` (table below); build `^(r1)(r2)...$` with flag **`i`** (case-insensitive).
4. Match; for each non-literal handler store `matches[token.val[0]] = deser(groups)` (keyed by the **first letter** — `L`/`M` separate keys, last one wins per letter).
5. Post-processing (`dateTimeFromMatches`):
   - `z` → `zone = IANAZone.create(z)` (invalid name → final DT invalid "unsupported zone").
   - `Z` → if no `z` zone: `zone = FixedOffsetZone(Z)`; always `specificOffset = Z` (used as the offset guess, i.e. disambiguates DST overlaps when `z` also given).
   - `q` → `M = (q-1)*3 + 1` (overrides a parsed month).
   - `h` with `a`: if h ∉ [1,12] → invalid reason `the 12-hour value "13" is not in the [1, 12] range` (reason text itself; explanation null); h<12 && PM → h+12; h==12 && AM → 0. `h` without `a` accepts 0-23 as-is (`"13:07"` with `h:mm` → 13:07).
   - `G` == 0 (BC) && y → `y = -y` (so `BC 44` → year −44, not −43).
   - `u` → `S = parseMillis(u)` = `floor(parseFloat("0." + u) * 1000)`.
   - Field map: S→millisecond, s→second, m→minute, h/H→hour, d→day, o→ordinal, L/M→month, y→year, E/c→weekday, W→weekNumber, k→weekYear (q handled above; a, G, Z, z, u consumed).
   - If both `a` and `H` matched → **throw** ConflictingSpecificationError("Can't include meridiem when specifying 24-hour format").
6. No match → invalid "unparsable", explanation `the input "<text>" can't be parsed as format <fmt>`. Otherwise `parseDataToDateTime` (5.6): `fromObject(vals, {...opts, zone: parsedZone || opts.zone, specificOffset})`, then `setZone(opts.zone)` unless `setZone:true`. If vals is empty and no zone → "unparsable".

Token regexes (digits = `\d` for latn, or the numbering system's digit class):
| token | regex | value |
|---|---|---|
| `G` / `GG` | alternation of era names short/long (en: `BC|AD`, `Before Christ|Anno Domini`) | index 0/1 |
| `y` | `\d{1,6}` | int |
| `yy` | `\d{2,4}` | untruncateYear |
| `yyyy` | `\d{4}` | int |
| `yyyyy` | `\d{4,6}` | int |
| `yyyyyy` | `\d{6}` | int |
| `M`, `L` | `\d{1,2}` | |
| `MM`, `LL` | `\d{2}` | |
| `MMM` / `MMMM` | format month names short/long | index+1 |
| `LLL` / `LLLL` | standalone month names short/long | index+1 |
| `d` / `dd` | `\d{1,2}` / `\d{2}` | |
| `o` / `ooo` | `\d{1,3}` / `\d{3}` | |
| `H`, `h`, `m`, `s`, `q`, `W` | `\d{1,2}` | |
| `HH`, `hh`, `mm`, `ss`, `qq`, `WW` | `\d{2}` | |
| `S` | `\d{1,3}` | int ms ("5" → 5 ms) |
| `SSS` | `\d{3}` | |
| `u` | `\d{1,9}` | fraction |
| `uu` | `\d{1,2}` | fraction |
| `uuu` | `\d` | int (then parseMillis of that int string → tenths) |
| `a` | meridiem names (en `AM|PM`) | index 0/1 |
| `kkkk` | `\d{4}` | |
| `kk` | `\d{2,4}` | untruncateYear |
| `E`, `c` | `\d` | |
| `EEE` / `EEEE` | format weekday names short/long | index+1 |
| `ccc` / `cccc` | standalone weekday names | index+1 |
| `Z`, `ZZ` | `([+-]\d{1,2})(?::(\d{2}))?` | signedOffset |
| `ZZZ` | `([+-]\d{1,2})(\d{2})?` | signedOffset |
| `z` | `[a-z_+-/]{1,256}?` (case-insens.; **no digits**, so `Etc/GMT+5` cannot be parsed) | zone name |
| `" "` (macro whitespace) | `[^\S\n\r]` | – |
| anything else (incl. `X`, `x`, `ZZZZ`, `ZZZZZ`, `ccccc`, `EEEEE`, `LLLLL`, `MMMMM`, `GGGGG`, `n`, `i`, unknown) | the token text itself, regex-escaped, matched literally (case-insensitive) | – |
Name lists: regex built as alternation of the names with `.` made optional+literal (`\.?`) and whitespace → `\s`; deserialization compares names after removing dots, normalizing whitespace and lowercasing. So `"Sep."` matches `LLL.`... and `"may"` matches `LLL`; `"Sept"` does not. Alternation order = list order (Jan..Dec), first match wins.
`untruncateYear(y)`: `y > 99 ? y : (y > Settings.twoDigitCutoffYear ? 1900 + y : 2000 + y)` — default cutoff 60: `"60"` → 2060, `"61"` → 1961, `"1960"` → 1960.
`signedOffset(h, m)`: `h = parseInt(h)` (NaN → 0), `m = parseInt(m) || 0`, minutes take the sign of hours **including −0** (`-00:30` → −30).
Digit parsing (`parseDigits`): `parseInt(str,10)`; if NaN, map each char from the numbering-system Unicode ranges (arab U+0660–0669, arabext U+06F0–06F9, bali U+1B50–1B59, beng U+09E6–09EF, deva U+0966–096F, fullwide U+FF10–FF19, gujr U+0AE6–0AEF, hanidec 〇一二三四五六七八九, khmr U+17E0–17E9, knda U+0CE6–0CEF, laoo U+0ED0–0ED9, limb U+1946–194F, mlym U+0D66–0D6F, mong U+1810–1819, mymr U+1040–1049, orya U+0B66–0B6F, tamldec U+0BE6–0BEF, telu U+0C66–0C6F, thai U+0E50–0E59, tibt U+0F20–0F29) to digits.

`fromFormatExplain` returns `{input, tokens, regex, rawMatches, matches, result, zone, specificOffset, invalidReason}` (if the parser is invalid: `{input, tokens, invalidReason}`). Example: `fromFormatExplain("Aug 6 1982","MMMM d yyyy")` → regex `/^(January|February|…|December)(\ )(\d{1,2})(\ )(\d{4})$/i`, rawMatches null, matches `{}`, result `{}`, zone null; `"August 32 1982"` → matches `{M:8, d:32, y:1982}`, result `{month:8, day:32, year:1982}` (then invalid "unit out of range" on creation).

### 5.4 Duration toFormat tokens — see §4.9 (`S s m h d w M y`, width = repeat count, quotes for literals).

### 5.5 `fromISO` grammar (exact regexes)
```
offset      = (?:([Zz])|([+-]\d\d)(?::?(\d\d))?)
iana        = [A-Za-z_+-]{1,256}(?::?\/[A-Za-z0-9_+-]{1,256}(?:\/[A-Za-z0-9_+-]{1,256})?)?
zoneExt     = (?:offset?(?:\[(iana)\])?)?
timeBase    = (\d\d)(?::?(\d\d)(?::?(\d\d)(?:[.,](\d{1,30}))?)?)?
time        = timeBase zoneExt
timeExt     = (?:[Tt] time)?
ymd         = ([+-]\d{6}|\d{4})(?:-?(\d\d)(?:-?(\d\d))?)?
week        = (\d{4})-?W(\d\d)(?:-?(\d))?
ordinal     = (\d{4})-?(\d{3})
Tried in order, each anchored ^…$:
  1. ymd timeExt        → {year, month=1, day=1, time}
  2. week timeExt       → {weekYear, weekNumber, weekday (undefined→ default 1 via fromObject), time}
  3. ordinal timeExt    → {year, ordinal, time}
  4. time               → time only; date = today in the target zone
```
Extraction: hours/minutes/seconds default 0 when the date part matched; milliseconds = `floor(parseFloat("0."+fraction)*1000)` (truncation, max 30 digits). Offset → `FixedOffsetZone(signedOffset)`; `[iana]` → `IANAZone.create(name)` and **overrides** any numeric offset (the numeric offset is ignored entirely — wall time is interpreted in the IANA zone). No offset → wall time in `opts.zone` (default zone). Then `setZone(opts.zone)` unless `setZone: true` (with setZone the parsed fixed/IANA zone is kept).
Notes:
- Separators `-` and `:` are independently optional (`2016-0525`, `09:2415` accepted).
- `YYYYMM` (6 digits) parses as year+month; `0924` parses as **year 924** (ymd is tried before time-only).
- `T09:24` (leading T without date) is **unparsable**; `2016-05-25 09:24` (space) unparsable; `2016-5-25` unparsable; week dates do not support extended years; `W` must be uppercase; fraction only on seconds.
- `24:00`/`24:00:00` → next day 00:00; `24:00:01` → invalid "unit out of range".
- Errors: no match → invalid "unparsable", explanation `the input "<text>" can't be parsed as ISO 8601`; match but bad values → "unit out of range" (e.g. `2016-02-30`, `2016-W53-1`, `1999-366`).

Verified (zone utc unless noted): `2016`→`2016-01-01T00:00:00.000Z`; `2016-05`, `201605` → May 1; `20160525`; `2016-05-25T09` → `09:00`; `2016-05-25T0924`; `2016-05-25T092415.123`; `2016-05-25T09:24:15,123456` → `.123`; `2016-W21-3` / `2016W213` → `2016-05-25`; `2016-W21` → `2016-05-23`; `2016-200`/`2016200` → `2016-07-18`; `09:24` → today 09:24; `09` → today 09:00; `+002016-05-25` → 2016-05-25; `-000001-01-01` → year −1; `2016-05-25t09:24z` ok; `…+0530` → `03:54:15Z`; `…-05` → `14:24:15Z`; `…+05:30[Europe/Paris]` → `07:24:15Z` (Paris CEST wins); `2015-W53-7` → `2016-01-03`; `2000-366` → `2000-12-31`; `20160525T0924Z` ok; `.1234567890123` → `.123`. `setZone:true` with `+05:30` → `2016-05-25T09:24:15.000+05:30`, zoneName `UTC+5:30`; with `[Europe/Paris]` → `+02:00`, zone Europe/Paris.

### 5.6 Zone handling of all string parsers (`parseDataToDateTime`)
```
if parsed has any key OR a zone was parsed:
   interpretationZone = parsedZone || opts.zone
   inst = fromObject(parsed, {...opts, zone: interpretationZone, specificOffset})
   return opts.setZone ? inst : inst.setZone(opts.zone)       // opts.zone undefined → default zone
else invalid("unparsable", `the input "${text}" can't be parsed as ${format}`)
```
Docs examples (NY system zone): `fromISO("2017-05-15T09:10:23-09:00")` → `2017-05-15T14:10:23.000-04:00`; with `{zone:"Europe/Paris"}` → `20:10:23+02:00`; with `{setZone:true}` → `09:10:23-09:00`, zoneName `UTC-9`; `fromFormat("2017-05-15T09:10:23 Europe/Paris", "yyyy-MM-dd'T'HH:mm:ss z")` → `03:10:23-04:00`; with setZone → `09:10:23+02:00` in Europe/Paris.

### 5.7 RFC 2822 (`fromRFC2822`)
Preprocess: replace parenthesized comments (no nesting) and `\n`/`\t` with a space, collapse runs of whitespace to one space, trim. Regex:
```
^(?:(Mon|Tue|Wed|Thu|Fri|Sat|Sun),\s)?(\d{1,2})\s(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s(\d{2,4})\s(\d\d):(\d\d)(?::(\d\d))?\s(?:(UT|GMT|[ECMP][SD]T)|([Zz])|(?:([+-]\d\d)(\d\d)))$
```
(case-sensitive names). Year: 2 digits → untruncateYear, 3-4 digits literal. Zone: obsolete names map `GMT 0, UT 0, EDT −240, EST −300, CDT −300, CST −360, MDT −360, MST −420, PDT −420, PST −480`; `Z`/`z` → 0; `±hhmm` → offset (−0000 = 0). Zone is always a FixedOffsetZone. Weekday (if present) validated against the date → "mismatched weekday". Other military letters are not supported.
Verified (→ UTC): `Fri, 25 Nov 2016 13:23:12 +0600` → `07:23:12Z`; `25 Nov 2016 13:23:12 GMT`; `25 Nov 2016 13:23 Z`; `Tue, 01 Nov 2016 13:23:12 EDT` → `17:23:12Z`; `1 Nov 16 13:23:12 PST` → `2016-11-01T21:23:12Z`; `… +0630 (comment)` ok; `Tue,  01 Nov …` (double space) ok; `Wed, 01 Nov 2016 …` → invalid "mismatched weekday".
Output `toRFC2822()` = `toFormat("EEE, dd LLL yyyy HH:mm:ss ZZZ")` in en-US with forceSimple, `allowZ=false`: `Sun, 13 Jul 2014 00:00:00 +0000` (UTC), `Wed, 06 Aug 2014 13:07:04 -0400`.

### 5.8 HTTP dates (`fromHTTP`, always UTC)
```
rfc1123: ^(Mon|Tue|Wed|Thu|Fri|Sat|Sun), (\d\d) (Jan|…|Dec) (\d{4}) (\d\d):(\d\d):(\d\d) GMT$
rfc850:  ^(Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday), (\d\d)-(Jan|…|Dec)-(\d\d) (\d\d):(\d\d):(\d\d) GMT$
asctime: ^(Mon|…|Sun) (Jan|…|Dec) ( \d|\d\d) (\d\d):(\d\d):(\d\d) (\d{4})$
```
2-digit years via untruncateYear. Weekday validated. `Sun, 06 Nov 1994 08:49:37 GMT`, `Sunday, 06-Nov-94 08:49:37 GMT`, `Sun Nov  6 08:49:37 1994` → `1994-11-06T08:49:37.000Z`; `Sun Nov 16 08:49:37 1994` → mismatched weekday.
Output `toHTTP()` = `toUTC().toFormat("EEE, dd LLL yyyy HH:mm:ss 'GMT'")` en-US: `Sun, 13 Jul 2014 00:00:00 GMT`.

### 5.9 SQL (`fromSQL`, `toSQL*`)
```
sqlYmd  = (\d{4})-(\d\d)-(\d\d)
sqlTime = timeBase ' '?(?:offset|(iana))?            // timeBase/offset/iana as in ISO
^sqlYmd(?: sqlTime)?$     or     ^sqlTime$
```
Verified: `2017-05-15`; `2017-05-15 09:12:34`; `… .342`; `…342+06:00` and `…342 +06:00` → `03:12:34.342Z`; `… America/Los_Angeles` → `16:12:34.342Z` (setZone keeps LA, `-07:00`); `…342Z`; `09:12:34.342` / `09:12` → today; `2017-05-15 09:12:34 UTC` (UTC as IANA name) ok; `2017-05-15T09:12:34` → unparsable.
Output: `toSQLDate()` = ISO extended date (`2014-07-13`; extended years as ISO). `toSQLTime({includeOffset=true, includeZone=false, includeOffsetSpace=true})` = `toFormat("HH:mm:ss.SSS" + (zone||offset ? (space? " ":"") + (includeZone ? "z" : "ZZ") : ""))` with `allowZ=true` → UTC gives ` Z`. `toSQL(opts)` = `toSQLDate() + " " + toSQLTime(opts)`. Examples: UTC `2014-07-13 00:00:00.000 Z`; NY `2014-07-13 00:00:00.000 -04:00`; includeZone `… America/New_York`; includeOffsetSpace false `…000-04:00`; includeOffset false `00:00:00.000`.

### 5.10 ISO durations (`Duration.fromISO`, `fromISOTime`)
```
^-?P(?:(?:(-?\d{1,20}(?:\.\d{1,20})?)Y)?(?:(-?\d{1,20}(?:\.\d{1,20})?)M)?(?:(-?\d{1,20}(?:\.\d{1,20})?)W)?(?:(-?\d{1,20}(?:\.\d{1,20})?)D)?(?:T(?:(-?\d{1,20}(?:\.\d{1,20})?)H)?(?:(-?\d{1,20}(?:\.\d{1,20})?)M)?(?:(-?\d{1,20})(?:[.,](-?\d{1,20}))?S)?)?)$
```
- Case-sensitive (`pt1m` unparsable). Fractions with `.` only for Y/M/W/D/H/M; seconds accept `.` or `,`; seconds fraction becomes `milliseconds = floor(0.<frac> * 1000)` (sub-ms truncated: `PT0.0001S` → `{seconds:0, milliseconds:0}`; `PT1.23456S` → `{seconds:1, milliseconds:234}`).
- Leading `-` negates every **non-zero** component; per-component `-` also allowed (`-P-1Y` → +1 year). Negative seconds sign propagates to the ms part; `"-0"` seconds forces negation.
- `P`, `PT`, `P1YT` are accepted (empty/odd forms). Values: `{years, months, weeks, days, hours, minutes, seconds, milliseconds}` with undefined ones dropped.
- Verified: `P3Y6M1W4DT12H30M5S` → `{years:3, months:6, weeks:1, days:4, hours:12, minutes:30, seconds:5}`; `PT0.5S` → `{seconds:0, milliseconds:500}`; `-P1Y2M` → `{years:-1, months:-2}`; `P-1Y2M` → `{years:-1, months:2}`; `PT1,5S` → `{seconds:1, milliseconds:500}`; `PT-0.5S` → `{seconds:0, milliseconds:-500}`; `-PT1.5S` → `{seconds:-1, milliseconds:-500}`; `P0D` → `{days:0}`; `P1.5W` → `{weeks:1.5}`.
- Failure → invalid Duration "unparsable", explanation `the input "<text>" can't be parsed as ISO 8601`.
`fromISOTime`: `^T?(\d\d)(?::?(\d\d)(?::?(\d\d)(?:[.,](\d{1,30}))?)?)?$` → `{hours, minutes:0-default, seconds:0-default, milliseconds?}`; **no range checks** (`25:00` → `{hours:25, minutes:0, seconds:0}`, `11:60` accepted). `11:22:33.444` → `{hours:11, minutes:22, seconds:33, milliseconds:444}`; `T1100`, `1100`, `11` → `{hours:11, minutes:0, seconds:0}`.

### 5.11 Interval ISO (`Interval.fromISO(text, opts)`)
```
[s, e] = text.split("/", 2)        // NOTE: "/" inside a bracketed IANA zone breaks this (quirk)
if s && e:
   start = DateTime.fromISO(s, {...rest, zone, setZone:true})      (exceptions → invalid)
   end   = parseISOIntervalEnd(e) interpreted with {overrideNow: start.ms (if start valid), zone: start.zone (if valid) else zone, setZone:true}
   if !opts.setZone: start = start.setZone(zone); end = end.setZone(zone)
   if both valid: return fromDateTimes(start, end)
   if start valid: dur = Duration.fromISO(e, opts); if valid return after(start, dur)
   elif end valid: dur = Duration.fromISO(s, opts); if valid return before(end, dur)
return invalid("unparsable", `the input "${text}" can't be parsed as ISO 8601`)
```
End-part grammar tries first an abbreviated date `(?:(?:(\d\d)-)?(\d\d)?|(?:W(\d\d)-)?(\d)|(\d{3}))` + timeExt (fields month, day, weekNumber, weekday, ordinal), then the full ISO forms of 5.5. Missing higher units of the end are filled **from the start** (fromObject's "now" = start instant, in start's zone; also the start's offset/zone is reused when the end has none).
Verified (zone utc): `2007-03-01T13:00:00Z/2008-05-11T15:30:00Z`; `2007-03-01T13:00:00Z/P1Y2M10DT2H30M` → end `2008-05-11T15:30Z`; `P1Y2M10DT2H30M/2008-05-11T15:30:00Z` → start `2007-03-01T13:00Z`; `2007-12-14T13:30/15:30`; `2008-02-15/03-14`; `2007-11-13/15`; `2009-W01-1/W01-7` and `2009-W01-1/7` → `2008-12-29/2009-01-04`; `2009-001/100` → `2009-01-01/2009-04-10`; `2007-11-13T09:00+05:00/11-15T12:00` → `04:00Z / 2007-11-15T07:00Z` (end inherits +05:00); with setZone → `2007-11-13T09:00:00.000+05:00/2007-11-13T12:00:00.000+05:00`; `P1D/P2D` unparsable; `2008/2007` → invalid "end before start"; `--` separator, trailing `/`, and `…T09:00[Europe/Paris]/12:00` → unparsable.

### 5.12 ISO output (`toISO`, `toISODate`, `toISOTime`, `toISOWeekDate`)
```
toISODate(dt, extended, precision):
  long = year > 9999 || year < 0
  s = (long && year >= 0 ? "+" : "") + padStart(year, long ? 6 : 4)      // padStart: "-" + zero-padded abs
  if precision == year: return s
  s += (extended ? "-" : "") + pad2(month); if precision == month: return s
  s += (extended ? "-" : "") + pad2(day)

toISOTime(dt, extended, suppressSeconds, suppressMilliseconds, includeOffset, extendedZone, precision):
  showSeconds = !suppressSeconds || ms != 0 || second != 0
  if precision not in {day, month, year}:
     s = pad2(hour); if precision == hour: goto offset
     s += (ext ? ":" : "") + pad2(minute); if precision == minute: goto offset
     if showSeconds: s += (ext ? ":" : "") + pad2(second)
     if precision == second: goto offset
     if showSeconds && (!suppressMilliseconds || ms != 0): s += "." + pad3(ms)
  offset:
  if includeOffset:
     if zone.isUniversal && offset == 0 && !extendedZone: s += "Z"
     else s += sign + pad2(trunc(|o|/60)) + (ext ? ":" : "") + pad2(trunc(|o| % 60))
  if extendedZone: s += "[" + zone.ianaName + "]"
toISO = toISODate(...) + (precision index >= hour ? "T" : "") + toISOTime(...)
```
Precision accepts any DateTime unit name (normalized; default "milliseconds"); toISODate default precision "day". Note offsets are appended even at year/month/day precision (`toISO({precision:"day"})` → `2016-05-25Z`).
Verified (UTC 2016-05-25T09:08:07.006): precision year `2016Z`, month `2016-05Z`, day `2016-05-25Z`, hour `2016-05-25T09Z`, minute `2016-05-25T09:08Z`, second `…T09:08:07Z`, ms `…T09:08:07.006Z`; basic with UTC−4:30 → `20160525T090807.006-0430`; suppressSeconds at 09:08:00 → `2016-05-25T09:08Z`; suppressSeconds with seconds 7 → `…09:08:07.000Z` (seconds still shown); suppressMilliseconds `…09:08:07Z`, with ms 5 → `.005Z` kept; extendedZone Paris `2016-05-25T09:24:15.000+02:00[Europe/Paris]`; fixed +3 `…+03:00[Etc/GMT-3]`; UTC + extendedZone `2016-05-25T00:00:00.000+00:00[Etc/UTC]` (no `Z`); years: 10000 → `+010000-01-01T00:00:00.000Z`, −1 → `-000001-…`, 0 → `0000-…`, 99 → `0099-…`. `toISOTime({includePrefix:true})` → `T09:08:07.000Z`; precision hour `09Z`; `toISODate({format:"basic", precision:"month"})` → `201605`. `toISOWeekDate()` = `toFormat("kkkk-'W'WW-c")` en-US: 2014-12-31 → `2015-W01-3`, 2021-01-03 → `2020-W53-7`. Invalid DT → null for all ISO methods.

### 5.13 Locale-dependent string sources (§8 details the runtime side)
- **English tables** (used in "en" listing mode and by technical formats): monthsLong `January…December`, monthsShort `Jan…Dec`, monthsNarrow `J F M A M J J A S O N D`, months numeric `"1".."12"`, 2-digit `"01".."12"`; weekdaysLong `Monday…Sunday`, short `Mon…Sun`, narrow `M T W T F S S`, numeric `"1".."7"`; meridiems `AM, PM`; eras long `Before Christ, Anno Domini`, short `BC, AD`, narrow `B, A`.
- **Intl extraction** (other locales): months: format each month of 2009 (UTC, 1st day) with `{month: length}` (standalone) or `{month: length, day: "numeric"}` (format) and take the `month` part (for `ja*` take the whole formatted string); weekdays: dates 2016-11-14..20 with `{weekday}` or `{weekday, year, month:"long", day}`; meridiems: 09:00 and 19:00 on 2016-11-13 with `{hour:"numeric", hourCycle:"h12"}` → `dayPeriod` part; eras: years −40 and 2017 with `{era: length}`.
- en-US `toLocaleString` preset outputs (1983-10-14T13:30:23 NY), with modern ICU: DATE_SHORT `10/14/1983`; DATE_MED `Oct 14, 1983`; DATE_MED_WITH_WEEKDAY `Fri, Oct 14, 1983`; DATE_FULL `October 14, 1983`; DATE_HUGE `Friday, October 14, 1983`; TIME_SIMPLE `1:30 PM`; TIME_WITH_SECONDS `1:30:23 PM`; TIME_WITH_SHORT_OFFSET `1:30:23 PM EDT`; TIME_WITH_LONG_OFFSET `1:30:23 PM Eastern Daylight Time`; TIME_24_SIMPLE `13:30`; TIME_24_WITH_SECONDS `13:30:23`; TIME_24_WITH_SHORT_OFFSET `13:30:23 EDT`; TIME_24_WITH_LONG_OFFSET `13:30:23 Eastern Daylight Time`; DATETIME_SHORT `10/14/1983, 1:30 PM`; DATETIME_SHORT_WITH_SECONDS `10/14/1983, 1:30:23 PM`; DATETIME_MED `Oct 14, 1983, 1:30 PM`; DATETIME_MED_WITH_SECONDS `Oct 14, 1983, 1:30:23 PM`; DATETIME_MED_WITH_WEEKDAY `Fri, Oct 14, 1983, 1:30 PM`; DATETIME_FULL `October 14, 1983 at 1:30 PM EDT`; DATETIME_FULL_WITH_SECONDS `October 14, 1983 at 1:30:23 PM EDT`; DATETIME_HUGE `Friday, October 14, 1983 at 1:30 PM Eastern Daylight Time`; DATETIME_HUGE_WITH_SECONDS `Friday, October 14, 1983 at 1:30:23 PM Eastern Daylight Time`. Default `toLocaleString()` = DATE_SHORT (`8/6/2014`; en-GB `06/08/2014`). `toLocaleParts()` en-US → `[{type:"month",value:"8"},{type:"literal",value:"/"},{type:"day",value:"6"},{type:"literal",value:"/"},{type:"year",value:"2014"}]`. Older ICU versions put U+202F (narrow NBSP) before AM/PM and use ", " instead of " at " — outputs are ICU-version dependent.
- `english.formatString(preset)` (present in source, unused at runtime) gives the canonical en-US token skeleton per preset — useful for a dependency-free en-US `toLocaleString`: DATE_SHORT `M/d/yyyy`; DATE_MED `LLL d, yyyy`; DATE_MED_WITH_WEEKDAY `EEE, LLL d, yyyy`; DATE_FULL `LLLL d, yyyy`; DATE_HUGE `EEEE, LLLL d, yyyy`; TIME_SIMPLE `h:mm a`; TIME_WITH_SECONDS `h:mm:ss a`; TIME_WITH_*_OFFSET `h:mm a` (offset dropped); TIME_24_SIMPLE `HH:mm`; TIME_24_WITH_SECONDS `HH:mm:ss`; TIME_24_WITH_*_OFFSET `HH:mm`; DATETIME_SHORT `M/d/yyyy, h:mm a`; DATETIME_MED `LLL d, yyyy, h:mm a`; DATETIME_FULL `LLLL d, yyyy, h:mm a`; DATETIME_HUGE `EEEE, LLLL d, yyyy, h:mm a`; *_WITH_SECONDS add `:ss`; DATETIME_MED_WITH_WEEKDAY `EEE, d LLL yyyy, h:mm a`; default `EEEE, LLLL d, yyyy, h:mm a`. (Real Intl en-US differs: " at " in FULL/HUGE, offset names appended, MED_WITH_WEEKDAY is `Fri, Oct 14, 1983, 1:30 PM`.)
- Fixed-offset zones in `toLocaleString`: Luxon passes `timeZone: "Etc/GMT∓H"` for whole-hour offsets (→ `GMT+3` labels: `August 6, 2014 at 4:00 PM GMT+3`); for non-whole-hour offsets it formats in UTC after shifting the wall time and substitutes the zone's own `offsetName` (`UTC+5:30`): `August 6, 2014 at 6:30 PM UTC+5:30`; UTC → `… UTC`. Custom zones are handled the same way (wall time shifted, `timeZoneName` part replaced by `zone.offsetName`): `August 6, 2014 at 1:00 PM MYZ`. Raw Intl options are passed through, including `timeZone` (`{...DATETIME_FULL, timeZone:"Asia/Tokyo"}` → `August 6, 2014 at 10:07 PM GMT+9`), `hourCycle` (`{hour:"2-digit", minute:"2-digit", hourCycle:"h23"}` → `13:07`).

---

## 6. Zones, Settings and Info (reference)

### 6.1 Zone specifier normalization (`normalizeZone(input, defaultZone)`)
| input | result |
|---|---|
| `undefined` / `null` | `defaultZone` (Settings.defaultZone for most callers) |
| a `Zone` instance | itself |
| string, lowercased == `"default"` | defaultZone |
| `"local"` or `"system"` (any case) | `SystemZone.instance` |
| `"utc"` or `"gmt"` (any case) | `FixedOffsetZone.utcInstance` |
| matches `^utc(?:([+-]\d{1,2})(?::(\d{2}))?)?$` (case-insens.) | `FixedOffsetZone(signedOffset)`: `"UTC+3"`, `"utc-05:30"`, `"UTC+14"`, `"UTC+0"`/`"UTC-0"` → UTC (`"UTC+5:7"` does not match → IANA attempt → invalid) |
| any other string | `IANAZone.create(input)` (valid iff the runtime tz database knows it; `"Z"` invalid; `"EST"`, `"EST5EDT"`, `"Etc/GMT-14"`, `"Asia/Calcutta"` valid; Node/ICU 78 even accepts `"+05:00"` as an IANA-like id — runtime-dependent) |
| number | `FixedOffsetZone.instance(minutes)` (`90` → `UTC+1:30`) |
| object with an `offset` function | itself (duck-typed custom zone) |
| anything else | `new InvalidZone(input)` |

FixedOffsetZone naming: `name` = `"UTC"` for 0 else `"UTC" + formatOffset(o,"narrow")` (`UTC+5:30`, `UTC-9`); `ianaName` = `"Etc/UTC"` or `"Etc/GMT" + formatOffset(-o,"narrow")` (−330 → `Etc/GMT+5:30` — not a real IANA id for non-hour offsets; +180 → `Etc/GMT-3`); `offsetName()` = name; `formatOffset(ts, fmt)` from the fixed offset; `equals` = both fixed with same offset; `isValid` = `Number.isInteger(offset)` (`instance(1.5)` invalid). `instance(0)` returns the UTC singleton. `parseSpecifier("UTC+6:30:00")` → null.

SystemZone: `name` = host `Intl.DateTimeFormat().resolvedOptions().timeZone`; `offsetName(ts, {format, locale})` via Intl without timeZone; `equals` any system zone.

IANAZone `offsetName(ts, {format, locale})`: `Intl.DateTimeFormat(locale, {hourCycle:"h23", year/month/day/hour/minute numeric/2-digit, timeZoneName: format, timeZone: name}).formatToParts(ts)` → `timeZoneName` part. Examples: Europe/Paris at epoch en-US short `GMT+1`, fr long `heure normale d’Europe centrale`; NY short `EST`/`EDT`.

Custom zone contract (what a Rust `trait Zone` needs): `type() -> &str`, `name()`, `iana_name()` (default name), `is_universal()`, `offset_name(ts, format, locale) -> Option<String>`, `format_offset(ts, format) -> String`, `offset(ts) -> f64 minutes`, `equals(&dyn Zone)`, `is_valid()`. Formatting of custom zones in `toLocaleString` uses UTC + substituted `offsetName`.

Default zone: `Settings.defaultZone = "Asia/Tokyo"` → `DateTime.local(2017,1,1)` → `2017-01-01T00:00:00.000+09:00`, `now().zoneName` `Asia/Tokyo`, `toLocal()` and `setZone("default")` → Tokyo, `setZone("system")` → host zone; `Settings.defaultZone = "utc+3"` → `+03:00`, name `UTC+3`. Setting `"system"` resets.

### 6.2 Info details
- `Info.months(length, {locale, numberingSystem, locObj, outputCalendar = "gregory"})` — standalone names; `monthsFormat` — format names (ru: `январь` vs `января`). en lists: long `January…December`, short `Jan…`, narrow `J F M A M J J A S O N D`, numeric `1…12`, 2-digit `01…12`. `Info.months("short",{locale:"fr-CA"})[0]` → `janv.`; `numeric` ar → `1` in this ICU (docs: `١`); `{outputCalendar:"islamic"}` → `Muharram`.
- `Info.weekdays(length, {locale, numberingSystem, locObj})` (Monday first): en long/short/narrow; fr-CA short → `lun.`; `weekdaysFormat`.
- `Info.meridiems({locale})` → `["AM","PM"]` (de also `["AM","PM"]` in ICU 78).
- `Info.eras(length="short", {locale})` → `["BC","AD"]`, long `["Before Christ","Anno Domini"]`, narrow `["B","A"]`; fr long `["avant Jésus-Christ","après Jésus-Christ"]`.
- `Info.features()` → `{relative: !!Intl.RelativeTimeFormat, localeWeek: Intl.Locale has getWeekInfo/weekInfo}`.
- `Info.getStartOfWeek / getMinimumDaysInFirstWeek / getWeekendWeekdays({locale, locObj})`: values in §2.5; `getWeekendWeekdays` returns a copy.
- `Info.isValidIANAZone(s)` → IANAZone.isValidZone (case-insensitive: `"america/new_york"` true; `"Fantasia/Castle"` false; `"UTC"` true).
- `Info.normalizeZone(input)` → normalizeZone(input, Settings.defaultZone).
- `Info.hasDST(zone)`: NY true; Tokyo false; UTC false.

---

## 7. Edge-case catalogue (expected outputs)

All verified by executing Luxon 3.7.2 (Node 22, ICU 78.3, tzdata 2026e, system zone America/New_York) unless marked *(doc)*. "NY" = `{zone:"America/New_York"}`.

### 7.1 Creation & validity
| # | expression | expected |
|---|---|---|
| 1 | `DateTime.fromObject({month:6, day:400}).isValid` | `false`, reason `unit out of range`, explanation `you specified 400 (of type number) as a day, which is invalid` |
| 2 | `DateTime.local(2017, 2, 30).invalidReason` | `unit out of range` |
| 3 | `DateTime.utc(2017, 13).invalidExplanation` | `you specified 13 (of type number) as a month, which is invalid` |
| 4 | `DateTime.utc(2016,12,31,23,59,60).isValid` | `false` (no leap seconds) *(doc)* |
| 5 | `DateTime.local(2017,1,1,{zone:"bogus"})` | invalid `unsupported zone`, `the zone "bogus" is not supported` |
| 6 | `DateTime.now().setZone("America/Blorp").invalidReason` | `unsupported zone` *(doc)* |
| 7 | `fromObject({year:2017, month:5, day:25, weekday:3})` | invalid `mismatched weekday` (`…weekday of 3 and a date of 2017-05-25T00:00:00.000-04:00`) |
| 8 | `fromObject({year:2017, hour:24})` | `2017-01-02T00:00:00.000-05:00` (hour 24 = next midnight) |
| 9 | `fromObject({year:2017, day:1.5})` | invalid, `you specified 1.5 (of type number) as a day, which is invalid` |
| 10 | `fromObject({year:2017, month:"5"})` | valid `2017-05-01T00:00:00.000-04:00` |
| 11 | `fromObject({hours:true})`-style boolean value | throws `InvalidArgumentError: Invalid unit value true` |
| 12 | `DateTime.now().set({blorp:7})` | throws `InvalidUnitError: Invalid unit blorp` |
| 13 | `fromMillis(8.64e15)` / `fromMillis(-8.64e15)` | `+275760-09-13T00:00:00.000Z` / `-271821-04-20T00:00:00.000Z` |
| 14 | `fromMillis(8.64e15+1)` | invalid `Timestamp out of range` |
| 15 | `fromMillis(8.64e15).plus({days:1})` | invalid `invalid input` |
| 16 | `DateTime.utc(275760, 9, 14)` | invalid `invalid input` |
| 17 | `fromMillis("1")` | throws `InvalidArgumentError: fromMillis requires a numerical input, but received a string with value 1` |
| 18 | `fromSeconds(1.5)` (utc) | `1970-01-01T00:00:01.500Z` |
| 19 | `fromJSDate(new Date(NaN))` / `fromJSDate("x")` | invalid `invalid input` |
| 20 | `DateTime.invalid()` | throws `InvalidArgumentError: need to specify a reason the DateTime is invalid` |
| 21 | `Settings.throwOnInvalid = true; fromObject({month:13})` | throws `InvalidDateTimeError: Invalid DateTime: unit out of range: you specified 13 (of type number) as a month, which is invalid` |
| 22 | same with `Duration.fromISO("bad")` | throws `InvalidDurationError: Invalid Duration: unparsable: the input "bad" can't be parsed as ISO 8601` |
| 23 | same with `Interval.fromDateTimes(2017, 2016)` | throws `InvalidIntervalError: Invalid Interval: end before start: The end of an interval must be after its start, but you had start=… and end=…` |
| 24 | invalid DT getters | `year`/`month`/`offset`… NaN, `zoneName`/`locale`/`monthShort`/`offsetNameShort` null, `isOffsetFixed` null, `isInDST` false, `isInLeapYear` false, `toString()` `"Invalid DateTime"`, `toISO()` null, `toFormat()`/`toLocaleString()` `"Invalid DateTime"`, `toLocaleParts()` `[]`, `toObject()` `{}`, `toMillis()` NaN, `toJSON()` null, `plus/set/startOf/setZone/setLocale` → invalid, `until()` → itself, `getPossibleOffsets()` `[this]`, `zone` still set, `wasHole` false |
| 25 | `DateTime.local(2017, 28).diffNow().isValid` | `false` *(doc)*; reason `created by diffing an invalid DateTime` |
| 26 | `DateTime.utc(2017, undefined, 5)` | `2017-01-05T00:00:00.000Z` |
| 27 | `fromObject({ordinal:5, weekday:3})` (now 2020-07-15) | `2020-07-15T00:00:00.000Z` (ordinal ignored) |

### 7.2 DST (America/New_York; spring forward 2017-03-12 02:00→03:00, fall back 2017-11-05 02:00→01:00)
| # | expression | expected |
|---|---|---|
| 1 | `DateTime.local(2017,3,12,2,30,NY)` | `2017-03-12T03:30:00.000-04:00`, `wasHole` true |
| 2 | `fromISO("2017-03-12T02:30",NY)` | same, wasHole true |
| 3 | `fromISO("2017-03-12T01:30",NY).set({hour:2})` | `2017-03-12T03:30:00.000-04:00`, wasHole true |
| 4 | `fromISO("2017-03-11T02:30",NY).plus({days:1})` | `2017-03-12T03:30:00.000-04:00` |
| 5 | `fromISO("2017-03-13T02:30",NY).minus({days:1})` | `2017-03-12T03:30:00.000-04:00` |
| 6 | `local(2017,3,12,1,NY).plus({hour:1})` | hour 3, offset −240 *(test)* |
| 7 | `local(2017,3,12,3,NY).minus({hour:1})` | hour 1, offset −300 *(test)* |
| 8 | `local(2017,11,5,0,NY).plus({hour:2})` | hour 1, offset −300 *(test)* |
| 9 | `fromISO("2017-11-05T01:30",NY)` with now in winter | `-05:00` (with now in summer: `-04:00`) |
| 10 | `fromISO("2017-11-04T01:30",NY).plus({days:1})` | `2017-11-05T01:30:00.000-04:00` |
| 11 | `fromISO("2017-11-06T01:30",NY).minus({days:1})` | `2017-11-05T01:30:00.000-05:00` |
| 12 | `fromISO("2017-11-05T01:30",NY).getPossibleOffsets()` | `[…01:30-04:00, …01:30-05:00]` |
| 13 | `fromISO("2023-10-29T02:30",{zone:"Europe/Berlin"}).getPossibleOffsets()` | `[+02:00, +01:00]` |
| 14 | `getPossibleOffsets()` on a non-ambiguous / gap-shifted time | `[this]` |
| 15 | `fromISO("2017-03-11T10:00",NY).plus({days:1})` / `.plus({hours:24})` | `2017-03-12T10:00-04:00` / `2017-03-12T11:00-04:00` |
| 16 | `fromISO("2017-03-13",NY).diff(fromISO("2017-03-12",NY), "hours")` | `{hours:23}`; `"days"` → `{days:1}` |
| 17 | Sao Paulo `fromObject({year:2017,month:10,day:15}).startOf("day")` | `2017-10-15T01:00:00.000-02:00` *(test: start of day is 1:00)* |
| 18 | `isInDST`: NY July / NY Jan / Sydney Jan / Sydney Jul | `true / false / true / false` |
| 19 | `Info.hasDST("America/New_York")`, `"Asia/Tokyo"`, UTC | `true, false, false` |
| 20 | `wasHole` after `.plus({hours:1})` / `.reconfigure()` / `.setZone("utc")` / `.set({hour:2})` / `.set({hour:5})` | `false / true / false / true / false` |

### 7.3 Calendar math
| # | expression | expected |
|---|---|---|
| 1 | `2017-02-13 + {months:1}` / `+ {days:30}` | `2017-03-13` / `2017-03-15` *(doc)* |
| 2 | `2017-01-31 + {months:1}` | `2017-02-28` |
| 3 | `2016-01-31 + {months:1}` | `2016-02-29` |
| 4 | `2017-01-31 + {months:13}` | `2018-02-28` |
| 5 | `2017-03-31 − {months:1}` | `2017-02-28` |
| 6 | `2016-02-29 + {years:1}` / `+ {years:4}` | `2017-02-28` / `2020-02-29` |
| 7 | `2017-04-30 + {months:1, days:1}` | `2017-05-31` *(doc)* |
| 8 | `2017-04-30 .plus({days:1}).plus({months:1})` | `2017-06-01` *(doc)* |
| 9 | `2017-05-15 + {months:2, days:6}` | `2017-07-21` *(doc)* |
| 10 | `2017-01-31 + {months:1, days:-1}` | `2017-02-27` |
| 11 | `2017-05-31 + {quarters:1}` | `2017-08-31` |
| 12 | `2017-01-01T00:00 NY + {days:1.5}` | `2017-01-02T12:00:00.000-05:00` |
| 13 | `… + {months:1.5}` | `2017-02-16T00:00:00.000-05:00` |
| 14 | `… + {years:0.5}` | `2017-07-02T13:00:00.000-04:00` |
| 15 | `utc(100,1,1).minus({days:1})` | `0099-12-31T00:00:00.000Z` |
| 16 | `utc(99,12,31).plus({days:1})` | `0100-01-01T00:00:00.000Z` |
| 17 | `utc(99,2,28).plus({days:1})` / `utc(100,2,28).plus({days:1})` | `0099-03-01` / `0100-03-01` (year 100 not leap) |
| 18 | `utc(5,6,15).toMillis()` | `-61995110400000` |
| 19 | `fromISO("2017-W23-3").plus({weeks:1, days:2}).toISOWeekDate()` | `2017-W24-5` *(doc)* |
| 20 | `set({month:2})` on 2017-01-31 | `2017-02-28` (clamped) |
| 21 | `set({month:2, day:31})` on 2017-01-31 | `2017-03-03` (overflow, still valid!) |
| 22 | `set({hour:25})` on 2017-05-25 | `2017-05-26T01:00` (valid) |
| 23 | `startOf("week")` on Sunday 2014-08-03 (ISO) | `2014-07-28` (Monday) |
| 24 | `endOf("quarter")` on 2014-11-06 NY | `2014-12-31T23:59:59.999-05:00` |
| 25 | `startOf("fortnight")` | throws `InvalidUnitError` |

### 7.4 diff (see table in §3.8) plus
| # | expression | expected |
|---|---|---|
| 1 | `end.diff(start)` (`2017-03-13` − `2017-02-13` NY) | `{milliseconds: 2415600000}` *(doc)* |
| 2 | `….as("months")` of that ms duration | 0.9319444… (casual) *(doc)* |
| 3 | `Interval(2017-02-13, 2017-03-13).length("days")` / `("months")` | `28` / `1` *(doc)* |
| 4 | `2017-02-13 → 2018-05-25`, `toDuration(["years","months","days"])` | `{years:1, months:3, days:12}` *(doc)* |
| 5 | identical instants, `["years","days"]` | `{years:0, days:0}` |
| 6 | `diff` with invalid other | invalid Duration |
| 7 | `diff(…, "fortnights")` | throws InvalidUnitError |
| 8 | `diff(…, "days", {conversionAccuracy:"longterm"})` | Duration with `conversionAccuracy:"longterm"`, locale of `this` |

### 7.5 Parsing (see §5 for full lists); notable
| # | expression | expected |
|---|---|---|
| 1 | `fromISO("0924")` | year 924 (`0924-01-01`) |
| 2 | `fromISO("T09:24")` | invalid unparsable |
| 3 | `fromISO("2016-05-25 09:24")` | invalid unparsable |
| 4 | `fromISO("2016-05-25T24:00")` | `2016-05-26T00:00` |
| 5 | `fromISO("2016-W53-1")` | invalid unit out of range (`week`) |
| 6 | `fromFormat("13:07 PM","h:mm a")` | invalid, reason `the 12-hour value "13" is not in the [1, 12] range` |
| 7 | `fromFormat("13:07 PM","H:mm a")` | **throws** ConflictingSpecificationError |
| 8 | `fromFormat("Thu 2014-08-06","EEE yyyy-MM-dd")` | invalid mismatched weekday |
| 9 | `fromFormat("Mon","EEE")` (now 2020-07-15) | `2020-07-13` (Monday of current week) |
| 10 | `fromFormat("Q3 2014","'Q'q yyyy")` | `2014-07-01` |
| 11 | `fromFormat("BC 44","G y")` | `-000044-01-01` |
| 12 | `fromFormat("04.5","ss.S")` / `("04.5","ss.u")` | `.005` / `.500` |
| 13 | `fromFormat("2014  08","yyyy MM")` (two spaces) | unparsable (literal single space) |
| 14 | `fromFormat("HELLO 2014","'hello' yyyy")` | valid (case-insensitive) |
| 15 | `fromFormat("1407287224","X")` | unparsable (X/x not parse tokens) |
| 16 | `fromFormat("8/6/2014, 1:07 PM","f")` | `2014-08-06T13:07` |
| 17 | `fromFormat("August 6, 2014 at 1:07 PM EDT","fff")` | unparsable (named offsets unsupported) |
| 18 | `fromFormat("١٩٨٢","yyyy",{numberingSystem:"arab"})` | `1982-01-01` |
| 19 | `fromFormat("25 mai 1982","dd MMMM yyyy",{locale:"fr"})` | `1982-05-25` |
| 20 | `fromFormat("2014-08-06 13:07 Europe/Paris","yyyy-MM-dd HH:mm z",{setZone:true})` | `2014-08-06T13:07:00.000+02:00`, zone Europe/Paris |
| 21 | `fromFormat("2014-08-06 13:07 +0530","… ZZZ",{setZone:true})` | `+05:30`, zone `UTC+5:30` |
| 22 | `fromFormat("24:00","HH:mm")` (now 2020-07-15) | `2020-07-16T00:00` |
| 23 | Settings.twoDigitCutoffYear 60: `"60"`/`"61"` with `yy` | 2060 / 1961; cutoff 2050 → stored 50: `"50"` → 2050, `"51"` → 1951 |
| 24 | `fromRFC2822("1 Nov 16 13:23:12 PST")` | `2016-11-01T21:23:12.000Z` |
| 25 | `Interval.fromISO("2007-11-13T09:00[Europe/Paris]/12:00")` | invalid unparsable (split on "/") |
| 26 | `DateTime.fromFormatParser(text, parserBuiltForFr)` without fr locale | throws InvalidArgumentError (`…called with a locale of Locale(en-US, null, null), but the format parser was created for Locale(fr, null, null)`) |

### 7.6 Formatting
| # | expression | expected |
|---|---|---|
| 1 | `toFormat("yyyyy")` | `"yyyyy"` (verbatim) |
| 2 | `utc(-44,3,15).toFormat("y yy yyyy yyyyyy G GG GGGGG")` | `-44 44 -0044 -000044 BC Before Christ B` |
| 3 | `utc(5,3,15).toFormat("y yy yyyy")` | `5 05 0005` |
| 4 | `toFormat("MMM d ''yy")` | `Aug 6 '14` |
| 5 | `toFormat("'it''s'")` | `its` |
| 6 | `setLocale("ru").toFormat("LLLL | MMMM")` (Aug) | `август | августа` |
| 7 | `reconfigure({numberingSystem:"arab"}).toFormat("yyyy-MM-dd")` | `٢٠١٤-٠٨-٠٦` |
| 8 | `fromISO(…,{locale:"th-TH-u-nu-thai"}).toFormat("yyyy")` | `๒๕๕๗` (numberingSystem `thai` from -u-) |
| 9 | `reconfigure({outputCalendar:"islamic"}).toFormat("yyyy MM dd MMMM")` | `1435 10 11 Shawwal`; `toLocaleString(DATE_FULL)` → `Shawwal 11, 1435 AH` |
| 10 | `reconfigure({outputCalendar:"hebrew"}).toFormat("d MMMM y")` | `10 Av 5774` |
| 11 | `toISO()` of NY 1800-01-01 | `1800-01-01T00:00:00.000-04:56` (LMT) |
| 12 | `Duration.fromObject({hours:1.5}).toFormat("h")` | `1` (floored) ; `{floor:false}` → `1.5` |
| 13 | `Duration.fromObject({hours:-1.5}).toFormat("h")` | `-2` |
| 14 | `toRelative` exactly now | `in 0 seconds` |
| 15 | Interval `toLocaleString(TIME_SIMPLE)` | `5:00 – 7:00 PM` (ICU spacing) |

### 7.7 Duration
| # | expression | expected |
|---|---|---|
| 1 | `Duration.fromObject({years:50000})` added to now vs `.shiftTo("milliseconds")` added | years differ by ~33 (casual year = 365 d) *(doc)* |
| 2 | `{years:1}.shiftTo("months").shiftTo("days").as("years")` | 0.9863013698630136 *(doc)* |
| 3 | `{years:1}.reconfigure({conversionAccuracy:"longterm"}).as("days")` | 365 (matrix not switched — quirk) |
| 4 | `{years:1}` created with longterm `.as("days")` | 365.2425 |
| 5 | `Duration.fromObject(null)` | throws `Duration.fromObject: argument expected to be an object, got null` |
| 6 | `Duration.fromDurationLike("PT1H")` | throws `Unknown duration argument PT1H of type string` |
| 7 | invalid Duration | `toISO()` null, `toString()` null, `toFormat`/`toHuman` `"Invalid Duration"`, `toObject()` `{}`, numbers NaN |
| 8 | `{hours:0}.negate()` | `{hours:0}` (no −0) |
| 9 | `{hours:1,minutes:30}.mapUnits(x=>x*2)` | `{hours:2, minutes:60}` |
| 10 | `{hours:0.1}.plus({hours:0.2}).hours` | 0.30000000000000004 |
| 11 | equality `{hours:1}` vs `{hours:1, minutes:0}` | true |

### 7.8 Interval
See §4B for verified outputs of every method. Additional:
| # | expression | expected |
|---|---|---|
| 1 | `Interval.fromDateTimes(new Date(0), {year:2020})` | valid (Date and object endpoints coerced) |
| 2 | `I(2017-01-01,2017-01-10).intersection(I(2017-01-10,2017-01-12))` | `null` (abutting) |
| 3 | `.union(I(2017-02-01,2017-02-02))` | `2017-01-01/2017-02-02` (gap filled) |
| 4 | `merge([e,b,a,c])` with a=[01-01,01-10), b=[01-05,01-15), c=[01-10,01-12), e=[02-01,02-02) | `[01-01/01-15, 02-01/02-02]` |
| 5 | `Interval.after(2017-01-01, 1000)` | 1 second interval |
| 6 | `splitBy({days:0})` | `[]` |
| 7 | invalid interval `.toString()` / `.toISO()` / `.toFormat()` | `"Invalid Interval"` |
| 8 | `count("weeks", {useLocaleWeeks:true})` on `[2014-08-03 (Sun, en-US), 2014-08-17)` | 2 |

---

## 8. Runtime dependencies (JS / Intl / tzdata) and what a dependency-free Rust port must supply

| Luxon feature | JS runtime facility used | What Rust must provide | Suggested approach / parity notes |
|---|---|---|---|
| Current time (`now`, defaults in fromObject, time-only ISO) | `Date.now()` via `Settings.now` | clock + **overridable clock hook** (global or injected) | `std::time::SystemTime`; keep a settable `now` fn for tests |
| Gregorian arithmetic, field normalization (`Date.UTC`, `new Date(ts).getUTC*`) | JS Date | pure functions: days-from-civil / civil-from-days over ±8.64e15 ms, with Date.UTC overflow semantics (month/day/hour/minute/second/ms out of range roll over, fractional truncation) | Howard Hinnant's algorithms with i64; validate the ±8.64e15 ms TimeClip range to produce "invalid input" |
| IANA zone offsets (`IANAZone.offset`) | `Intl.DateTimeFormat(…, {timeZone}).formatToParts` + ICU tzdata | a **tz database** (transition tables incl. LMT, far-future rules) and an `offset_at(ts) -> seconds` lookup | embed compiled TZif data (e.g. `tzdb`/`chrono-tz`-style generated tables) or read `/usr/share/zoneinfo` optionally; to mirror Luxon keep second-resolution offsets → fractional minutes; note Luxon truncates the instant to the whole second before lookup |
| IANA zone validity & canonical casing (`IANAZone.isValidZone`, `normalizeZone`) | Intl `resolvedOptions().timeZone` | zone-name index with case-insensitive lookup + canonical names + link (alias) table | ICU resolves some links (EST5EDT) differently by version; pick tzdb semantics and document |
| System zone (`SystemZone`) | `Intl…resolvedOptions().timeZone`, `Date#getTimezoneOffset` | detect host zone name (`TZ` env, `/etc/localtime` symlink, Windows registry) and use the tz engine for offsets | provide a fallback to UTC if unknown |
| Offset names `ZZZZ`, `ZZZZZ`, `offsetNameShort/Long`, `timeZoneName` in toLocaleString | Intl `timeZoneName: short/long` (CLDR metazones) | CLDR metazone mapping + localized names (or at least: tzdb abbreviations for short, English long names) | tzdb abbreviations (`EST`, `CEST`) match en-US short names for many US zones but CLDR gives `GMT+1` for Europe/Paris in en-US — exact parity needs CLDR data |
| `toLocaleString`, `toLocaleParts`, macro tokens (`D`, `t`, `f`, …), `Interval#toLocaleString` (formatRange) | `Intl.DateTimeFormat` (format, formatToParts, formatRange, resolvedOptions) | CLDR date/time patterns per locale + skeleton matching for arbitrary option bags + interval formats | Minimum viable: hard-code en-US patterns for the 22 presets (§5.13 lists ICU 78 output) and a token-based fallback; full parity requires ICU4X (`icu_datetime`) — acceptable as optional feature |
| Month/weekday/era/meridiem names for non-English locales (toFormat, fromFormat, Info lists, monthShort…) | Intl formatToParts extraction | CLDR symbols (format & standalone, wide/abbreviated/narrow) | English built-in tables suffice for en/en-US (Luxon itself uses them) |
| Week settings per locale (`getStartOfWeek`, `minimalDays`, weekend) | `Intl.Locale#getWeekInfo` | CLDR `weekData` (firstDay, minDays, weekendStart/End per region) | fallback `{firstDay:1, minimalDays:4, weekend:[6,7]}` when unknown (Luxon does the same when Intl lacks it) |
| Numbering systems (formatting & parsing digits) | Intl.NumberFormat / resolvedOptions `numberingSystem`; parsing uses Luxon's own Unicode digit table | digit tables (Luxon's parse table in §5.3 is self-contained); default numbering system per locale (CLDR) for formatting | |
| Output calendars (islamic, hebrew, japanese, buddhist, persian, …) | Intl `-u-ca-` | calendar conversion algorithms + localized names | low priority; formatting-only feature; could map to ICU4X `icu_calendar` |
| `toRelative` / `toRelativeCalendar` for non-English | `Intl.RelativeTimeFormat` | CLDR relative-time patterns + plural rules | English is built in (§3.11) — port that exactly |
| `Duration#toHuman` | `Intl.NumberFormat` style unit + `Intl.ListFormat` | CLDR unit patterns, plural rules, list patterns | **No English fallback in Luxon**; for en-US implement (ICU 78): long `1 year/2 years` etc.; short `1 yr/2 yrs, mth/mths, wk/wks, day/days, hr, min, sec, ms`; narrow `2y, 1m, 2w, 1d, 5h, 6m, 7s, 8ms`; list style "narrow" (default) = `a, b, c`, "long" = `a, b, and c`, "short" = `a, b, & c` |
| Duration `toFormat` number formatting | Intl.NumberFormat (`useGrouping:false`, `minimumIntegerDigits`, `signDisplay`) | integer padding, max 3 fraction digits, sign display modes | |
| Locale string handling (`-u-` extensions, `-x-` stripping, system locale) | Intl | BCP-47 parsing (subset), system locale detection (`LANG`/`LC_ALL`) | |
| `toJSDate`, `fromJSDate`, `toBSON`, `valueOf` coercion | JS Date / object model | map to `SystemTime` / `i64` ms; implement `Ord`, `PartialOrd` | |
| `Symbol.for("nodejs.util.inspect.custom")` | Node | `Debug` impl with the same text | |
| Caches (`resetCaches`, offset-guess cache) | module state | optional; but note the **offset-guess cache changes DST-overlap results for `local()`/`utc()`** (§3.2) | decide: emulate (cache first-seen now per zone) or use per-call now (document) |

Features that are **fully self-contained** (no Intl): all arithmetic, diff, durations (except toHuman and non-latn digits), intervals (except toLocaleString), ISO/RFC/HTTP/SQL parse & format, `toFormat` in en-US for every non-macro token except `ZZZZ`/`ZZZZZ`, `fromFormat` in en-US for every token except macros, English relative time, ISO weeks, fixed-offset zones, validity, settings.

---

## 9. Quirks and bugs (decide: replicate or fix)
1. `set()` does not validate ranges; overflow rolls over (`set({month:2, day:31})` → Mar 3, valid). Only creation APIs validate.
2. `set({quarter: n})` silently ignored; `get("months")` returns undefined (no normalization).
3. `uncomputeOrdinal` returns `{month:1, day:ordinal}` and relies on Date.UTC overflow (no observable effect).
4. DST overlap resolution depends on the *current time* (fromObject/parsers) or on a process-wide cached timestamp (`local`/`utc`), not on a deterministic rule. Luxon docs say behaviour is "undefined". A port may choose "earlier offset" deterministically but then differs in ~half of cases.
5. IANA offsets can be fractional minutes (LMT); `toISO` truncates; `Z` narrow prints `+0:17`.
6. `Duration#reconfigure({conversionAccuracy})` does not change the matrix (§4.2).
7. `Duration#toFormat` floors by default (negative values floor away from zero: −1.5 → −2).
8. `Duration#toISO` emits `PT1e+21S` for huge numbers; `P`/`PT` parse as empty durations; weeks are mixed with other units in output.
9. `Duration.fromISOTime` performs no range validation.
10. `shiftTo` can leave a fractional opposite-sign remainder (`{minutes:1, seconds:-0.5}` stays mixed).
11. `Interval.fromISO` splits on the first `/`, so bracketed IANA zones (`[Europe/Paris]`) break interval parsing.
12. `Interval.merge` sorts the caller's array in place.
13. `fromFormat`: `G` BC negates the year (BC 44 → −44, whereas formatting treats year 0 as AD and −1 as BC: inconsistent with astronomical numbering); `z` token cannot match digits (`Etc/GMT+5`); `X`/`x`/`ZZZZ` not parseable; `S` is an integer millisecond count while `u` is a fraction; `h` without `a` accepts 0-23.
14. `fromFormat` throws (not invalid) when both `a` and `H` are used.
15. `fromObject` compares `obj.weekday` raw (string `"4"` always mismatches).
16. `toFormat` uses en-US by default, but macro tokens inside it use the system locale.
17. Docs vs code: `toISOTime` doc says `extendedZone` default true — code default is **false**; formatting docs show `DATETIME_MED_WITH_WEEKDAY` as `Fri, 14 Oct 1983, 9:30 AM` — real en-US is `Fri, Oct 14, 1983, 1:30 PM`; longterm quarter→weeks documented 13.04435, actual 13.044375.
18. `toISO({precision:"day"})` still appends the offset (`2016-05-25Z`).
19. `Info.hasDST` accepts strings only because `"str".isUniversal` is undefined.
20. `DateTime#until` on an invalid DateTime returns the DateTime itself, not an Interval.
21. `DateTime.min()`/`max()` with no args return `undefined`.
22. `equals` ignores `weekSettings`; `Duration#equals` ignores conversion accuracy.
23. `fromISO` with both a numeric offset and `[IANA]` ignores the numeric offset entirely (even if inconsistent).
24. `FixedOffsetZone.ianaName` for non-hour offsets yields non-existent ids like `Etc/GMT+5:30`.
25. `isEnglish()` lowercases only the first two checks; `"EN-us"` counts, `"en-GB"` does not (uses Intl even for relative time).

---

## 10. Implementation notes for the Rust planners (non-normative)
- Represent `ts` as `i64` ms (validated to ±8.64e15) and offsets as `i32` seconds internally; expose Luxon-compatible minute values (`f64`) where needed. Luxon semantic outputs depend on ms precision only.
- Keep the **invalid-value model** (`Result`-free API returning values with `is_valid()`), plus an optional strict mode mirroring `throwOnInvalid` (`Result`-returning constructors are more idiomatic; consider offering both).
- Global `Settings` → a `Settings` struct with thread-local or global `RwLock` defaults; zone defaults resolved at call time.
- `Duration` values: use a fixed array of 9 `Option<f64>` (keeps "unit present" semantics required by `toObject`, `plus` key-union, `toHuman`, `shiftTo()` default units, `normalize`). Preserve canonical order; Luxon's insertion order only matters for `toFormat`'s `largestUnit` after `shiftTo` (which already yields canonical order) and for `Object.keys` order in `shiftTo()`/`normalize()` (Pass 1 iterates accumulated keys in insertion order, which can affect float rounding only).
- Floating point: Luxon uses f64 everywhere (durations, fractional offsets, diff fractions). Use f64 for Duration values and fractional diff results to match outputs bit-for-bit (e.g. `1.388063524590164`).
- Tokenizer/regex based parsers can be implemented with hand-written matchers; the `fromFormat` engine needs backtracking semantics equivalent to a single anchored regex with alternations (e.g. `\d{1,2}` greedy with backtracking, lazy `z`), so using the `regex` crate (no backtracking needed except lazy quantifier, which `regex` supports) on the generated pattern is the simplest parity route.
