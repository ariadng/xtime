# Area 5 audit: formatting and parsing (tokens and grammars)

Source checked: Luxon 3.7.2 (`src/luxon.js` has `VERSION = "3.7.2"`), read from the scratchpad clone. All outputs below were produced by running that source with `/opt/node22/bin/node` (Node 22.23.5, ICU 78.3), `TZ=America/New_York`, `Settings.now = () => Date.UTC(2020,6,15,12,34,56,789)`, system locale `en-US` unless stated. Test scripts live in `.../scratchpad/a5t/` (`run.mjs` evaluates one expression per line; `gen.mjs` produced the edge-case table).

Result of the token-by-token check: every row of the 5.2 (toFormat) table and the 5.3 (fromFormat) regex table matches the source, and so do the regexes in 5.5, 5.7, 5.8 and 5.9 (character by character against `regexParser.js`: `offsetRegex`, `ianaRegex`, `isoTimeBaseRegex`, `isoYmdRegex`, `isoWeekRegex`, `isoOrdinalRegex`, `sqlYmdRegex`, `sqlTimeRegex`, `rfc2822`, `rfc1123`, `rfc850`, `ascii`, plus the 5.10/5.11 ones I spot-checked). The problems are omissions and a handful of wrong or incomplete statements, listed below.

## Missing items

1. **`TokenParser` surface is incomplete (inventory L037).** Source properties and methods: `locale`, `format`, `tokens` (after macro expansion), `units`, `disqualifyingUnit`, `regex` (a `RegExp` with flag `i`, only set when valid), `handlers` (= the `units` array again), `isValid`, `invalidReason`, `explainFromTokens(input)`. The report lists only `locale, format, tokens, units, isValid, invalidReason`. A parser is invalid only when a unit has `invalidReason`, which happens only when `oneOf(...)` got `null` lists (`MISSING_FTP = "missing Intl.DateTimeFormat.formatToParts support"`); then `explain` returns `{input, tokens, invalidReason}` and `fromFormat` returns an invalid DateTime whose reason is that string. Unit shape: `{regex, deser, groups?, literal?, token}`; `groups` is 2 for `Z`/`ZZ`/`ZZZ` (cursor advances `groups+1`).
2. **`quarter` stays in the parsed values.** `dateTimeFromMatches.toField` maps `q` to `"quarter"`, so `result` contains both `quarter` and the derived `month`: `DateTime.fromFormatExplain("2014 3","yyyy q").result` is `{"year":2014,"quarter":3,"month":7}` and `matches` is `{"y":2014,"q":3,"M":7}`. Report 5.3 says "`q` handled above" and omits `quarter` from the field map.
3. **Intl macro expansion details missing from 5.3 step 2** (`formatOptsToTokens`, `tokenForPart`, `expandMacroTokens`):
   - non-whitespace literal parts (`", "`, `" at "`, `"年"`) become literal tokens that include their surrounding spaces and must match exactly (case-insensitive, whitespace char matched literally, not `\s`). Only whitespace-only literals become the special `" "` token (`[^\S\n\r]`). So `fromFormat("8/6/2014,1:07 PM","f")` is unparsable (see edge table).
   - hour token choice: explicit `hour12` wins, then `hourCycle` (`h11`/`h12` give 12-hour, otherwise 24-hour), then the resolved locale `hour12`. `parseFormatForOpts({hour:"2-digit",hour12:false})` is `"HH"`; `{hour:"numeric",minute:"2-digit",hourCycle:"h23"}` is `"H:mm"`.
   - the dummy date is `DateTime.fromMillis(1555555555555)` in the system zone.
   - `parseFormatForOpts` returns `null` for a falsy `formatOpts`; parts with no mapping (e.g. `era`, or the default `{}` date parts) are emitted as `null` and `join("")` prints them as nothing: `DateTime.parseFormatForOpts({era:"short"})` is `"// "` and `({})` is `"//"`. `DateTime.expandFormat` drops quotes and literal flags (`DateTime.expandFormat("D 'D' DDDDD",{locale:"de"})` is `d.M.yyyyy D DDDDD`) so its output is not re-parseable as written.
   - `expandFormat` and `parseFormatForOpts` build their locale with `Locale.fromObject(localeOpts)` (system locale default), whereas `fromFormat` uses `defaultToEN`. With `LC_ALL=fr_FR.UTF-8`, `DateTime.expandFormat("D")` is `d/M/yyyyy` while `fromFormat` still parses with en-US names.
4. **`toFormat(fmt, opts)` only forwards `opts` to `loc.redefaultToEN(opts)`**, so only `locale`, `numberingSystem`, `outputCalendar`, `weekSettings` matter; `allowZ`/`forceSimple` passed by a user are ignored (`toFormat("Z",{allowZ:true})` on UTC is `+0`). `Settings.defaultLocale` beats the `en-US` default in `toFormat` (with `Settings.defaultLocale="fr"`, `toFormat("MMMM")` gives `août`). The report only says "en-US unless a locale is specified".
5. **`allowZ` condition is incomplete (5.2 row `Z`, 5.7, 5.9).** Source `formatOffset` returns `"Z"` only when `dt.isOffsetFixed && dt.offset === 0 && opts.allowZ`. So an IANA zone at +00:00 never prints `Z`: `fromISO("2014-01-06T13:07",{zone:"Europe/London"}).toSQL()` is `2014-01-06 13:07:00.000 +00:00`, and `{zone:"Etc/UTC"}` also gives `+00:00`; only fixed-offset zero (`UTC`, `UTC+0`, parsed `Z`/`+00:00`) gives ` Z`. Note `allowZ` is affected by `toTechFormat` default `allowZ = true` (toSQL*, toHTTP, toISOWeekDate) and `false` only for toRFC2822.
6. **ISO offset sign for zero hours.** `extractISOOffset` treats `-00` as offset 0 and produces the UTC instance (`fromISO("2016-05-25T09:24:15-00",{setZone:true})` is `...000Z`, zone `UTC`), while `-00:30` keeps the sign (`-00:30`, zone `UTC-0:30`). The report covers the `fromFormat` `-0` rule but not this ISO case.
7. **`fromISO` time-only grammar accepts a zone extension** (`isoTimeCombinedRegex = ^timeBase zoneExt$`): `fromISO("09:24[Europe/Paris]",{setZone:true})` and `fromISO("09:24:15+05:30",{setZone:true})` work (report mentions only the 5.5 step list, not that offsets/IANA suffixes are allowed on bare times). `isoTimeOnly` (`^T?timeBase$`) is a different regex used only by `Duration.fromISOTime`.
8. **Offsets are not range-checked.** `+99:99` parses to a fixed zone `UTC+100:39` (ISO and RFC 2822 `+9999`). Not stated in 5.5/5.7.
9. **`fromFormat` input type behaviour.** `fromFormat(null,"yyyy")` throws `TypeError: Cannot read properties of null (reading 'match')`, a number input throws `TypeError: input.match is not a function`; only `undefined` text/fmt throws `InvalidArgumentError`. `fromISO(null)` is an invalid DateTime with explanation `the input "null" can't be parsed as ISO 8601`. `fromFormat` with only literals or only non-field tokens (`"x"` with `'x'`, `"PM"` with `a`, `"AD"` with `G`) is `unparsable` because the parsed value map is empty (report 5.3 step 6 states the rule but not these consequences).
10. **Docs token tables differ from code** (informational, since the task says to check both tables): `docs/parsing.md` lists `GGGGG` as parseable, but code has no `GGGGG` case (it is a literal; `fromFormat("A","GGGGG")` is `unparsable`); the same table omits `qq` and `ZZZZ` rows (code: `qq` supported, `ZZZZ` literal). `docs/formatting.md` table examples are wrong for `H` (`9`; real `13`), `D` (`9/4/2017`), `t` (`9:07 AM`), and `fff`/`ffff`/`FFF`/`FFFF` (docs `August 6, 2014, 1:07 PM EDT`; real `August 6, 2014 at 1:07 PM EDT`). The report already uses real values, but should record that the doc tables are unreliable.
11. **Escape of regex-special literals in `fromFormat`**: `escapeToken` escapes `- [ ] { } ( ) * + ? . , \ ^ $ | #` and any whitespace character, so `[z]`, `[[z]]` and `'t'` literals work (tests: `yyyy-MM-dd'T'HH-mm[z]`). Not in the report.

## Corrections

**C1. Quirk 16, "toFormat uses en-US by default, but macro tokens inside it use the system locale" (section 9).** Incomplete. `toFormat` builds `Formatter.create(this.loc.redefaultToEN(opts))` and macro tokens go through `formatWithSystemDefault`, i.e. `this.loc.redefaultToSystem()` = `clone({defaultToEN:false})`, which keeps any explicitly specified locale (`alts.locale || this.specifiedLocale`). So the system locale is used only when the DateTime has no explicit locale. Evidence (`locale.js` lines 425-431, 411-423):
```
NY.setLocale("fr").toFormat("D DD t")   => "06/08/2014 6 août 2014 13:07"
NY.toFormat("D",{locale:"fr"})           => "06/08/2014"
NY.toFormat("D")                         => "8/6/2014"   (system en-US)
```
and with `LC_ALL=fr_FR.UTF-8` (`sys.mjs`): `fromFormat("2014-08-06","yyyy-MM-dd",{zone:"utc"}).toFormat("MMMM D")` is `August 06/08/2014`.

**C2. Inventory L043, "`fromFormat`/`fromSQL` default to `en-US` locale when none specified".** Wrong for `fromSQL` and misleading for `fromFormat`. Only the locale used to build the *parser* (`Locale.fromOpts({... defaultToEN:true})` in `fromFormat`, `fromFormatExplain`, `buildFormatParser`) defaults to en-US. The resulting DateTime is built by `fromObject(vals, opts)` which uses `Locale.fromObject(opts)` (system locale). `fromSQL`/`fromISO`/`fromRFC2822`/`fromHTTP` never use en-US at all. Evidence with `LC_ALL=fr_FR.UTF-8`: `a=fromFormat("2014-08-06","yyyy-MM-dd",{zone:"utc"})` and `b=fromSQL("2014-08-06",{zone:"utc"})` both have `locale` `fr-FR`; `fromFormat("6 août 2014","d MMMM yyyy")` is invalid (parsed as en-US), `fromFormat("August 6 2014","MMMM d yyyy")` is valid. (With `LANG=de_DE.UTF-8`: locale `de-DE`.) In the default test environment the system locale is en-US, so this difference does not show.

**C3. Section 5.2, row `Z` ("`Z` only if `opts.allowZ`").** Incomplete: the code is `dt.isOffsetFixed && dt.offset === 0 && opts.allowZ` (`formatter.js` line 152). See Missing item 5 for the Europe/London and `Etc/UTC` outputs.

**C4. Section 5.3 table, row `z`: "`[a-z_+-/]{1,256}?` (case-insens.; no digits ...)".** The regex is quoted correctly (`tokenParser.js` line 183), but `+-/` inside the class is a *range* U+002B..U+002F, so `z` also accepts `,`, `-` and `.`; only digits and spaces are impossible. Evidence:
```
fromFormat("13:07 Foo.Bar","HH:mm z",{setZone:true}) => invalid: unsupported zone / the zone "Foo.Bar" is not supported
fromFormat("13:07 Foo,Bar","HH:mm z",{setZone:true}) => invalid: unsupported zone / the zone "Foo,Bar" is not supported
fromFormat("13:07 Foo5","HH:mm z",{setZone:true})    => invalid: unparsable
```
That is the difference between "regex rejected" (unparsable) and "regex accepted, zone unknown" (unsupported zone). Also `Etc/GMT-5` and `EST5EDT` are unparsable, `PST` and `UTC` parse (valid IANA ids in ICU).

**C5. Section 5.3 numbering-system digits (and inventory L384).** Three silent bugs the report lists as plain features:
- `fullwide`: the regex class is `[０-９]` but `parseDigits` uses range `[65296, 65303]` (U+FF10..U+FF17), so digits 8 and 9 are silently dropped. `fromFormat("１９８２","yyyy",{numberingSystem:"fullwide",zone:"utc"})` gives year 12 (`0012-01-01T00:00:00.000Z`); `"２０２９"` gives 202. (`digits.js` line 31.) The report's range list says `fullwide U+FF10–FF19`.
- `hanidec`: the regex class is `[〇|一|二|三|四|五|六|七|八|九]` and includes a literal `|`; `parseDigits` maps it to index -1, so `"|九八二"` parses to year -1982 (`-001982-01-01T00:00:00.000Z`).
- Offsets and fractions do not go through `parseDigits`: `Z/ZZ/ZZZ` deserialize with `signedOffset` (`parseInt`) and `u`/`uu` with `parseMillis` (`parseFloat`), so with a non-Latin numbering system the offset silently becomes 0 and fraction digits become NaN/0: `fromFormat("+٠٥:٣٠","ZZ",{numberingSystem:"arab",setZone:true,zone:"utc"})` is `2020-07-15T12:34:56.789Z` (offset 0, hours/minutes defaulted from "now"); `fromFormat("٠٤.٥","ss.u",{numberingSystem:"arab",zone:"utc"})` has millisecond 0 (`...04.000Z`). Only `uuu` (an `intUnit`) works: `fromFormat("٠٤.٥","ss.uuu",{numberingSystem:"arab",zone:"utc"})` is `...04.500Z`.
- Also, an unknown `numberingSystem` string (`"bogus"`, `"hant"`) builds the regex `undefined{4}` and nothing parses (`fromFormat("1982","yyyy",{numberingSystem:"hant"})` is `unparsable`).

**C6. Section 5.3 step 2, en-US expansions shown with quotes (`MMMM d, yyyyy 'at' h:m a ZZZ`).** `DateTime.expandFormat("fff")` returns `MMMM d, yyyyy at h:m a ZZZ` (no quotes); internally `" at "` is one non-whitespace literal token with its spaces (see Missing item 3). The inventory also says macro offset-name tokens are "unsupported" (L382): `ttt`, `TTT`, `fff`, `FFF` expand to `ZZZ` and parse when the input has a numeric offset (`fromFormat("August 6, 2014 at 1:07 PM +0000","fff",{zone:"utc"})` is `2014-08-06T13:07:00.000Z`), while `tttt`, `TTTT`, `ffff`, `FFFF` expand to `ZZZZZ`, which is a literal and so never matches realistic input. The report text in 5.3 is right; L382 is the overstatement.

**C7. Quirk 17, "formatting docs show `DATETIME_MED_WITH_WEEKDAY` as `Fri, 14 Oct 1983, 9:30 AM`".** The string comes from the JSDoc comment in `src/datetime.js` line 2587, not from `docs/formatting.md`. The docs table in this version already says `Fri, Oct 14, 1983, 1:30 PM`.

**C8. Section 5.13, "Older ICU versions put U+202F (narrow NBSP) before AM/PM and use ", " instead of " at "".** Not reproducible and probably reversed: with ICU 78.3 here, `toFormat("t")` is `1:07 PM` with U+0020 (code points `31 3a 30 37 20 50 4d`) and `toLocaleString(DATETIME_FULL)` contains `at` and U+0020. U+202F before AM/PM is the *newer* ICU/CLDR (72+) behaviour as I recall, but I could not run an older ICU, so treat the direction as unverified. The parser accepts U+202F, U+00A0 and tab for the `" "` token, rejects `\n`: `fromFormat("1:07\tPM","t")` is valid, `fromFormat("1:07\nPM","t")` is `unparsable`.

**C9. Section 5.2 (`y`, `yyyy` ... under `outputCalendar`).** The statement "numeric tokens are taken from Intl in that calendar" hides one failure: for `outputCalendar:"chinese"` the Intl year part has type `relatedYear`, so `toFormat("y")` yields the literal string `null` (see edge table). `yyyyyy` under non-gregorian calendars is not padded (`islamic`: `toFormat("yyyyyy y")` is `1435 1435`). `LLLLL` under islamic prints the number (`LLL MMM LLLLL` is `Shaw. Shaw. 10`).

**C10. Section 5.2 `a` row and 7.6.** "English `AM`/`PM` ... or Intl dayPeriod" is right, but the English path applies only to locales `en` / `en-US` (`isEnglish`), so `toFormat("a",{locale:"en-GB"})` and `{locale:"en-au"}` give lowercase `pm` from Intl, `{locale:"EN-us"}` gives `PM`; this affects `fromFormat` too (en-GB meridiems are `am`/`pm`, still matched case-insensitively). Worth stating next to quirk 25.

**C11. Report 5.1 note on `''` inside quotes, "emits nothing".** Correct but add the doubled-quote cases verified: `"''''"` is `''`, `"'' ''"` is `' '`, `"'a'''b"` is `a'b`, `"'"` is empty (`toFormat("''''|'' ''|'a'''b|'it''s'|'")` is `''|' '|a'b|its|`). No correction to the pseudo-code, which matches `formatter.js` lines 49-88.

Everything else I compared matched the source: 5.1-5.9, 5.13, the 1.19/1.20/1.22 inventory lines (apart from L043/L382/L384 above), 7.5 rows 1-24 and 26 and 7.6 rows 1-10 (I re-ran those and got the stated outputs; 7.5 #25 and 7.6 #11-#15 were not re-run). 1.20 L376/L377 use the word "untruncated" for `yy`/`kk`, which reads as the opposite of what happens (`untruncateYear` is applied: `"82"` gives 1982, `"196"` gives year 196, `"1960"` gives 1960).

## Extra edge cases

Notation: `NY` = `DateTime.fromISO("2014-08-06T13:07:04.054",{zone:"America/New_York"})`, `U` = `DateTime.utc`, `r(dt)` prints `dt.toISO()` plus ` (zone <zoneName>)`, or `invalid: <reason> / <explanation>`; "throws" means the call itself threw. `\r \n \t` inside expressions are the real characters. `<U+061C>` marks an Arabic letter mark in the output.

| area | expression | expected |
|---|---|---|
| Format/Parse | `r(DateTime.fromISO("092415"))` | `invalid: unit out of range / you specified 15 (of type number) as a month, which is invalid` |
| Format/Parse | `r(DateTime.fromISO("-000000-01-01",{zone:"utc"}))` | `0000-01-01T00:00:00.000Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromISO("+10000-01-01",{zone:"utc"}))` | `invalid: unparsable / the input "+10000-01-01" can't be parsed as ISO 8601` |
| Format/Parse | `r(DateTime.fromISO("2016-05-25T09:24:15-00",{setZone:true}))` | `2016-05-25T09:24:15.000Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromISO("2016-05-25T24:00:00.001",{zone:"utc"}))` | `invalid: unit out of range / you specified 24 (of type number) as a hour, which is invalid` |
| Format/Parse | `r(DateTime.fromISO("2016-05-25T09:24:15.123456789012345678901234567890123",{zone:"utc"}))` | `invalid: unparsable / the input "2016-05-25T09:24:15.123456789012345678901234567890123" can't be parsed as ISO 8601` |
| Format/Parse | `r(DateTime.fromISO("2016-W21-0",{zone:"utc"}))` | `invalid: unit out of range / you specified 0 (of type number) as a weekday, which is invalid` |
| Format/Parse | `r(DateTime.fromISO("2016-05-14T10:23:54+01:00[Europe/Paris]",{setZone:true}))` | `2016-05-14T10:23:54.000+02:00 (zone Europe/Paris)` |
| Format/Parse | `r(DateTime.fromISO("09:24[Europe/Paris]",{setZone:true}))` | `2020-07-15T09:24:00.000+02:00 (zone Europe/Paris)` |
| Format/Parse | `r(DateTime.fromRFC2822("Tue, 01 Nov 2016 (c1) 13:23:12 (c2 (nested)) +0630",{setZone:true}))` | `invalid: unparsable / the input "Tue, 01 Nov 2016 (c1) 13:23:12 (c2 (nested)) +0630" can't be parsed as RFC 2822` |
| Format/Parse | `r(DateTime.fromRFC2822("Tue, 01 Nov 2016 13:23:12 -0000",{setZone:true}))` | `2016-11-01T13:23:12.000Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromRFC2822("Tue, 01 Nov 2016 13:23:12 UTC"))` | `invalid: unparsable / the input "Tue, 01 Nov 2016 13:23:12 UTC" can't be parsed as RFC 2822` |
| Format/Parse | `r(DateTime.fromRFC2822("1 Nov 016 13:23:12 PST",{setZone:true}))` | `0016-11-01T13:23:12.000-08:00 (zone UTC-8)` |
| Format/Parse | `r(DateTime.fromRFC2822("Tue, 01 Nov 2016 24:00:00 +0000"))` | `invalid: mismatched weekday / you can't specify both a weekday of 2 and a date of 2016-11-02T00:00:00.000Z` |
| Format/Parse | `r(DateTime.fromHTTP("Sunday, 06-Nov-59 08:49:37 GMT"))` | `invalid: mismatched weekday / you can't specify both a weekday of 7 and a date of 2059-11-06T08:49:37.000Z` |
| Format/Parse | `r(DateTime.fromHTTP("Sun Nov 6 08:49:37 1994"))` | `invalid: unparsable / the input "Sun Nov 6 08:49:37 1994" can't be parsed as HTTP` |
| Format/Parse | `r(DateTime.fromSQL("2017-05-15 09:12:34.342  +06:00",{zone:"utc"}))` | `invalid: unparsable / the input "2017-05-15 09:12:34.342  +06:00" can't be parsed as SQL` |
| Format/Parse | `r(DateTime.fromSQL("2017-05-15 09:12:34 EST",{setZone:true}))` | `2017-05-15T09:12:34.000-05:00 (zone EST)` |
| Format/Parse | `r(DateTime.fromFormat("2014 3 05","yyyy q MM",{zone:"utc"}))` | `2014-07-01T00:00:00.000Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromFormat("00 AM","hh a",{zone:"utc"}))` | `invalid: the 12-hour value "0" is not in the [1, 12] range` |
| Format/Parse | `r(DateTime.fromFormat("04.0123","ss.u",{zone:"utc"}))` | `2020-07-15T12:34:04.012Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromFormat("１９８２","yyyy",{numberingSystem:"fullwide",zone:"utc"}))` | `0012-01-01T00:00:00.000Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromFormat("+٠٥:٣٠","ZZ",{numberingSystem:"arab",setZone:true,zone:"utc"}))` | `2020-07-15T12:34:56.789Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromFormat("\|九八二","yyyy",{numberingSystem:"hanidec",zone:"utc"}))` | `-001982-01-01T00:00:00.000Z (zone UTC)` |
| Format/Parse | `r(DateTime.fromFormat("13:07 Foo.Bar","HH:mm z",{setZone:true}))` | `invalid: unsupported zone / the zone "Foo.Bar" is not supported` |
| Format/Parse | `r(DateTime.fromFormat("2014-11-02 01:30 America/New_York -0500","yyyy-MM-dd HH:mm z ZZZ",{setZone:true}))` | `2014-11-02T01:30:00.000-05:00 (zone America/New_York)` |
| Format/Parse | `r(DateTime.fromFormat("25 mai. 1982","dd MMM yyyy",{locale:"fr",zone:"utc"}))` | `invalid: unparsable / the input "25 mai. 1982" can't be parsed as format dd MMM yyyy` |
| Format/Parse | `r(DateTime.fromFormat("2014 08 218","yyyy MM ooo",{zone:"utc"}))` | `throws ConflictingSpecificationError: Can't mix ordinal dates with month/day` |
| Format/Parse | `r(DateTime.fromFormat("8/6/2014,1:07 PM","f",{zone:"utc"}))` | `invalid: unparsable / the input "8/6/2014,1:07 PM" can't be parsed as format f` |
| Format/Parse | `r(DateTime.fromFormat("August 6, 2014 at 1:07 PM +0000","fff",{zone:"utc"}))` | `2014-08-06T13:07:00.000Z (zone UTC)` |
| Format/Parse | `U(-44,3,15).toFormat("y yy yyyy yyyyyy G GG GGGGG kk kkkk")` | `-44 44 -0044 -000044 BC Before Christ B 44 -0044` |
| Format/Parse | `U(-1,3,15).toFormat("y yy yyyy yyyyyy G")` | `-1 -01 -0001 -000001 BC` |
| Format/Parse | `NY.toFormat("''''\|'' ''\|'a'''b\|'it''s'\|'")` | `''\|' '\|a'b\|its\|` |
| Format/Parse | `U(-44,3,15).reconfigure({numberingSystem:"arab"}).toFormat("y yy yyyy yyyyyy")` | `<U+061C>-٤٤ ٤٤ <U+061C>-٠٠٤٤ <U+061C>-٠٠٠٠٤٤` |
| Format/Parse | `NY.toFormat("a",{locale:"en-GB"})` | `pm` |
| Format/Parse | `NY.reconfigure({outputCalendar:"chinese"}).toFormat("y MM dd")` | `null 07 11` |
| Format/Parse | `DateTime.fromISO("1800-01-01",{zone:"America/New_York"}).toFormat("Z ZZ ZZZ ZZZZ")` | `-4:56 -04:56 -0456 GMT-4:56:02` |
| Format/Parse | `DateTime.fromISO("2014-01-06T13:07",{zone:"Europe/London"}).toSQL()` | `2014-01-06 13:07:00.000 +00:00` |
| Format/Parse | `U(-44,7,13).toRFC2822()` | `Fri, 13 Jul -0044 00:00:00 +0000` |
| Format/Parse | `DateTime.expandFormat("D 'D' DDDDD",{locale:"de"})` | `d.M.yyyyy D DDDDD` |
