# Parity with Luxon

**Which Luxon.** By default xtime follows moment/luxon **master at commit
`f427515`** ("Rewrite Duration#shiftTo and normalize…"). That commit is later
than the published 3.7.2 release (tag commit `4262a38`, what
`npm i luxon@3.7.2` installs) and is unreleased; both builds report
`VERSION = "3.7.2"`, which is why `xtime::LUXON_PARITY_VERSION` is `"3.7.2"`.
The two builds differ in nineteen behaviours (D1–D19 in
`docs/research/luxon-research-audit.md`, section 1; summarized in
`docs/plan/deviations.md`).

**The published release is selectable.** The setting
`xtime::LuxonReference` (`Settings::set_luxon_reference`, or
`SettingsOverride::luxon_reference` for one thread) chooses the build xtime
reproduces where the two differ: `Master` (the default) or `Release372`.
Under `Release372` xtime runs the release's own algorithms, ported from the
tag, wherever the release returns a valid answer. It does not copy the
release where it throws, returns an invalid object, prints text nothing reads
back, or accepts what xtime refuses on purpose; those rows are marked `a`
below or are listed as deliberate differences in `docs/plan/deviations.md`.

Wherever this file says "Luxon" without a version it means master
`f427515`; the column "3.7.2" and the readings "against the published
release" say how each row stands against the published release.

This file is the checklist of the 422 inventory items (L001–L422) of
`docs/research/luxon-research.md`, one row each, with what xtime offers for it.
It is read by `tests/parity.rs`: every row whose status is not `N` must have at
least one passing case in `tests/parity/`, and the scores below are computed from
the Status and 3.7.2 columns. Run `cargo test --test parity -- --nocapture` to
print them.

Each case calls the mapped xtime API and compares the result with what real
Luxon master `f427515` (Node 22, ICU 78, tzdata 2026e) returns for the same call
with the clock pinned to 2020-07-15T12:34:56.789Z, the default zone
`America/New_York` and the locale `en-US`. The cases of
`tests/parity/release372.rs` run under `LuxonReference::Release372` and compare
with what the published 3.7.2 returns in the same setup.

## Status codes and scoring

| Code | Meaning | Nominal | Conservative | Strict |
|---|---|---|---|---|
| F | Full: the same observable behaviour as Luxon | 1 | 1 | 1 |
| A | Adapted: the JS-specific shape is replaced by its Rust form with the same capability (`SystemTime` for `Date`, `Err` for a thrown error, a type for a brand check) | 1 | 1 | 1 |
| V | Adapted, validity model: Luxon's invalid objects (`isValid`, `invalidReason`, NaN getters) are `Result`s. The reason and explanation strings are kept on `Error` | 1 | 1 | 0.5 |
| D | Data-limited: complete and exact for the built-in and registered locales; any other locale prints `en-US` text | 1 | 0.5 | 0.5 |
| P | Partial: part of the behaviour is missing or approximated even for `en-US` | 0.5 | 0.5 | 0.5 |
| N | Not offered | 0 | 0 | 0 |

The column **3.7.2** marks the rows on which master `f427515` and the published
release differ observably (39 of the 41 rows the audit lists; on the other two,
L283 and L305, only the implementation changed):

| Mark | Meaning | Effect on the readings against the release |
|---|---|---|
| (empty) | The two Luxon builds agree | none |
| a | xtime gives the published release's answer for everything the release handles validly, and only adds behaviour where the release throws, returns an invalid object, prints text that cannot be read back or has no such API (`wasHole`, the `UT` zone, quarters in `toHuman`, exponent notation in ISO durations) | none |
| b | For input both builds accept, xtime returns master's answer, the published release returns a different valid answer, and no setting gives the release's | the row counts at most 0.5 |
| c | Both available: the default follows master, and `LuxonReference::Release372` reproduces the published release. Proven by a case of `tests/parity/release372.rs` that the driver runs in that mode; the test fails when a `c` row has no such case or the case fails | none (the row counts in full); in the two "default reference only" readings it counts at most 0.5, like `b` |

Every marked row says in its Note, after "3.7.2:", what the published release
does; `tests/parity_published.rs` asserts each of those differences under the
default reference, `tests/parity/release372.rs` asserts the release's answers
under `Release372`, and `tests/release372.rs` replays 29 069 calls recorded
from the published release (random durations, dates and zones) and requires
exact equality, floats bit for bit.

Readings of the same table:

| Reading | What it counts | Score |
|---|---|---|
| Nominal | D and V count in full | 98.1% |
| Conservative | D counts half | 94.2% |
| Strict | D and V count half | 92.1% |
| Against the published 3.7.2 release | Nominal, and the 0 rows marked `b` count half | 98.1% |
| Published and strict together | Strict, and the rows marked `b` count half | 92.1% |
| Published, default reference only | Nominal, and the 24 rows marked `b` or `c` count half | 95.3% |
| Published and strict, default reference only | Strict, and the rows marked `b` or `c` count half | 89.3% |

Counts: 340 full, 18 adapted, 18 validity model, 33 data-limited, 10 partial, 3 not offered.
Marks against the published release: 15 rows `a`, 0 rows `b`, 24 rows `c`.
The test fails when the strict score, the score against the published
release, or the two together are below 90%.

How to read the readings against the release:

- "Against the published 3.7.2 release" and "Published and strict together"
  describe xtime as a library: every behaviour of the release that is a valid
  answer can be had, by setting `LuxonReference::Release372`. No row is left
  on which only master's answer exists, so these two readings equal the
  nominal and the strict one.
- The two "default reference only" readings describe a program that never
  sets the reference and is compared with `luxon@3.7.2` from npm: on the 24
  rows marked `c` it gets master's answer. Counting those rows half, and
  `Result`s and data-limited rows half as well, gives 89.3%; that figure is
  printed and not gated. Set `LuxonReference::Release372` to compare with the
  npm package.
- Two rows changed class when the setting was added: L217 and L219 (ISO
  duration text) were `b` and are `a`. The release differs there only by
  printing JavaScript's exponent notation (`P1e-7Y`), which neither its own
  `Duration.fromISO` nor any other ISO parser reads; xtime prints the plain
  decimal under both references on purpose.

## How to read the rows

- A status describes the code as it is, checked by a test, not the plan.
- F does not mean "bug for bug". The row stays F, and the Note says what
  differs, in two kinds of deliberate difference:
  - a Luxon quirk xtime does not copy (the numbered quirks of
    `docs/plan/proposal.md` section 8.2);
  - a default that the security review changed (rows S-1 to S-6 of the table
    "Behaviour that differs from Luxon" in `docs/plan/deviations.md`): an
    offset next to a `[Zone]` must agree with the zone (S-1, S-2, S-3), a
    second `/` in interval text is an error (S-4), offset minutes stop at 59
    (S-5), and weekday 0 and week 0 are errors (S-6).
  For S-1 to S-3 an option gives Luxon's answer. For S-4 to S-6 there is none:
  six F rows carry such a difference with no way back (L022, L377, L396 for
  S-6; L399 for S-5; L231, L409 for S-4). Counted as P instead, they would put
  the strict score at 91.4%.
- A case that skips itself (no zone data, no optional locales) counts as a
  case only in a build that lacks that feature. With `embedded-tzdb` and
  `locales` compiled in, every claimed row needs a case that ran.
- Luxon takes locale text and zone names from the ICU of the host. xtime has its
  own data. Two host details are not counted as differences: ICU 72 and later
  print U+202F instead of a space before AM/PM in some code paths (Luxon itself
  prints a plain space for IANA zones and U+202F for UTC), and the embedded zone
  database may differ from the host's for dates before 1970.
- Offset names (`EDT`, `Eastern Daylight Time`) are the weakest area: five rows
  are P for the same reason, and every format that prints a zone name inherits it.

## Matrix

| ID | Status | 3.7.2 | Luxon | xtime API | Note |
|---|---|---|---|---|---|
| L001 | F |  | `VERSION` constant (string "3.7.2") | `xtime::LUXON_PARITY_VERSION` ("3.7.2"), `xtime::VERSION` | The crate has its own version; the Luxon version it follows is a second constant |
| L002 | F |  | `DateTime` class export | `DateTime` |  |
| L003 | F |  | `Duration` class export | `Duration` |  |
| L004 | F |  | `Interval` class export | `Interval` |  |
| L005 | F |  | `Info` class export | `Info` |  |
| L006 | F |  | `Settings` class export | `Settings` |  |
| L007 | F |  | `Zone` abstract base class export (subclassable for custom zones) | `trait Zone`, `TimeZone::custom(Arc<dyn Zone>)` |  |
| L008 | F |  | `FixedOffsetZone` export | `FixedOffsetZone` |  |
| L009 | F |  | `IANAZone` export | `IanaZone` |  |
| L010 | V |  | `InvalidZone` export | `Error::UnsupportedZone` | There is no invalid zone object; an unknown zone is an `Err` with Luxon's reason. Scored as the validity model, like L293 |
| L011 | F |  | `SystemZone` export | `SystemZone` |  |
| L012 | F |  | `DateTime.now()` → current instant in `Settings.defaultZone`, default locale | `DateTime::now()` |  |
| L013 | A |  | `DateTime.local()` with no args → now (default zone) | `DateTime::now()` | No argument overloading; `now()` is the form without arguments |
| L014 | F |  | `DateTime.local(year, month?, day?, hour?, minute?, second?, millisecond?)` positional components, missing lower units default to min (month/day=1, time=0) | `DateTime::local(y, mo, d, h, mi, s, ms)`, `local_ymd`, `local_with(DateObject, ..)` | Optional positions are the `DateObject` form |
| L015 | F |  | `DateTime.local(..., opts)` trailing options object (`zone`, `locale`, `numberingSystem`, `outputCalendar`, `weekSettings`) | `DateTime::local_with(DateObject, &DateTimeOptions)` |  |
| L016 | F |  | `DateTime.utc()` no args → now in UTC | `DateTime::utc_now()` |  |
| L017 | F |  | `DateTime.utc(year, ...ms, opts?)` positional components interpreted in UTC, result zone UTC | `DateTime::utc(..)`, `utc_ymd`, `utc_with(DateObject, &LocaleOptions)` |  |
| L018 | A |  | `DateTime.fromJSDate(date, {zone, ...locOpts})` (Rust: from SystemTime / epoch) ; invalid date → invalid "invalid input" | `DateTime::from_system_time`, `TryFrom<SystemTime>` | `SystemTime` stands in for the JS `Date` |
| L019 | F |  | `DateTime.fromMillis(ms, opts)`; throws InvalidArgumentError on non-number; `/ms/ > 8.64e15` → invalid "Timestamp out of range" | `DateTime::from_millis(i64)`, `from_millis_with` | Non-numbers cannot be passed |
| L020 | F |  | `DateTime.fromSeconds(seconds, opts)` (fractional seconds allowed; throws on non-number; no range pre-check) | `DateTime::from_seconds(f64)`, `from_seconds_with` | The instant is a whole number of milliseconds: `from_seconds(1.0005)` is 1000 ms, where Luxon keeps 1000.5 (deviation M-1) |
| L021 | F |  | `DateTime.fromObject(obj, opts)` Gregorian keys (year, month, day, hour, minute, second, millisecond) | `DateTime::from_object(DateObject)`, `from_object_with` |  |
| L022 | F |  | `fromObject` ISO-week keys (weekYear, weekNumber, weekday) | `DateObject::week_year/week_number/weekday` | Weekday 0 and week number 0 are `UnitOutOfRange`; Luxon tests them for truthiness and ignores them (security table S-6, no way back) |
| L023 | F |  | `fromObject` ordinal keys (year, ordinal) | `DateObject::ordinal` |  |
| L024 | F |  | `fromObject` locale-week keys (localWeekYear, localWeekNumber, localWeekday) | `DateObject::local_week_year/local_week_number/local_weekday` |  |
| L025 | F |  | `fromObject` "fill higher units from now, lower units with minimum" rule | `DateTime::from_object_with` |  |
| L026 | F |  | `fromObject` weekday + Gregorian date = validation only ("mismatched weekday") | `DateTime::from_object_with` (`Error::MismatchedWeekday`) | A locale weekday (`local_weekday`) next to a calendar date validates against the locale weekday of the date; Luxon compares it with the ISO weekday and reports a mismatch for every value but a coincidence (deviations, core R-5) |
| L027 | F |  | `fromObject` unit-name normalization (singular/plural, case-insensitive) and value coercion (numeric strings ok, booleans/""/non-finite throw) | `DateObject::from_pairs(&[(&str, f64)])` | Typed builders need no normalization; the dynamic path normalizes names. Strings and booleans cannot be passed; `quarter` is rejected instead of ignored (quirk 2) |
| L028 | F |  | `fromObject` conflict errors (week + gregorian/ordinal; ordinal + month/day; ISO-week + locale-week) → ConflictingSpecificationError | `Error::ConflictingSpecification` | Returned, not thrown, with Luxon's three messages |
| L029 | F |  | `DateTime.fromISO(text, opts)` (grammar §5.5) | `DateTime::from_iso`, `from_iso_with`, `FromStr` | Defaults differ where the security review asked for it: an offset next to a `[Zone]` must agree with the zone (S-1), `Z` before a `[Zone]` is UTC (S-2), offset minutes stop at 59 (S-5), weekday 0 and week 0 are errors (S-6). `strict_offset(false)` or `Disambiguation::LuxonCompat` give Luxon's answer for S-1 and S-2; S-5 and S-6 have no switch |
| L030 | F | a | `DateTime.fromRFC2822(text, opts)` (grammar §5.7) | `DateTime::from_rfc2822`, `from_rfc2822_with` | 3.7.2: the obsolete zone `UT` is invalid in the published release (D17) |
| L031 | F | a | `DateTime.fromHTTP(text, opts)` RFC 1123 / RFC 850 / asctime (§5.8) | `DateTime::from_http`, `from_http_with` | 3.7.2: the published release prints `[object Object]` in the explanation of a failed parse (D4) |
| L032 | F |  | `DateTime.fromSQL(text, opts)` (§5.9) | `DateTime::from_sql`, `from_sql_with` |  |
| L033 | F |  | `DateTime.fromFormat(text, fmt, opts)` (token parser §5.3); throws if text or fmt missing | `DateTime::from_format`, `from_format_with` | Defaults differ where the security review asked for it: `z` together with `Z` must agree (S-3; `strict_offset(false)` gives Luxon's answer), offset minutes stop at 59 (S-5), `E`/`c` 0 and `W` 0 are errors (S-6). `from_format_explain` does not run the S-3 check |
| L034 | N |  | `DateTime.fromString` deprecated alias of fromFormat |  | Deprecated alias of `fromFormat`; use `from_format` |
| L035 | F |  | `DateTime.fromFormatExplain(text, fmt, opts)` → debug object `{input, tokens, regex, rawMatches, matches, result, zone, specificOffset, invalidReason}` | `DateTime::from_format_explain -> Explain` | `regex` is a description string (`pattern`); `invalidReason` is `error` |
| L036 | N |  | `DateTime.fromStringExplain` deprecated alias |  | Deprecated alias of `fromFormatExplain`; use `from_format_explain` |
| L037 | F |  | `DateTime.buildFormatParser(fmt, opts)` → reusable TokenParser (`locale`, `format`, `tokens`, `units`, `isValid`, `invalidReason`) | `TokenParser::new(fmt, &LocaleOptions)`, `format()`, `locale()`, `tokens()`, `units()`, `pattern()` | A format that cannot be used is an `Err` instead of `isValid`/`invalidReason`. `units()` gives one `ParserUnit` per token: the token, the piece of the pattern that reads it and the key of the value it sets |
| L038 | F |  | `DateTime.fromFormatParser(text, parser, opts)` (throws if locale differs from parser's) | `DateTime::from_format_parser(text, &parser, &opts)` |  |
| L039 | V |  | `DateTime.invalid(reason, explanation?)` → invalid DT (throws if no reason; throws InvalidDateTimeError if throwOnInvalid) | `Error::custom(reason, explanation)` | There is no invalid `DateTime`; the caller returns `Err(Error::custom(..))` |
| L040 | F |  | Parse option `zone` (interpretation zone when string has no offset AND target zone) | `DateTimeOptions::zone` |  |
| L041 | F | c | Parse option `setZone` (keep the zone/offset found in the string) | `DateTimeOptions::set_zone(true)` | 3.7.2: `DateTime.fromISO` is the same; in `Interval.fromISO` with `setZone` an end without an offset takes the start's offset on master and in xtime, the zone option in the published release (D5) With `LuxonReference::Release372` both halves are read on their own, as in the release. |
| L042 | F |  | Parse/creation options `locale`, `numberingSystem`, `outputCalendar`, `weekSettings` set on the result | `DateTimeOptions::{locale, numbering_system, output_calendar, week_settings}` |  |
| L043 | F |  | `fromFormat`/`fromSQL` default to `en-US` locale when none specified (and no Settings.defaultLocale) | `from_format`, `from_sql` | There is no host locale: `en-US` unless a default locale is set |
| L044 | A |  | `DateTime.isDateTime(o)` brand check | the type `DateTime` | A static type needs no brand check |
| L045 | F |  | `DateTime.min(...dts)` (throws if any arg not a DateTime; empty → undefined/None) | `DateTime::min(&[DateTime]) -> Option<&DateTime>` | `DateTime::min_of` is the same function under a name that does not collide with `Ord::min` |
| L046 | F |  | `DateTime.max(...dts)` | `DateTime::max(&[DateTime]) -> Option<&DateTime>` | `DateTime::max_of` is the same function under a name that does not collide with `Ord::max` |
| L047 | D |  | `DateTime.parseFormatForOpts(formatOpts, localeOpts)` → token string equivalent of Intl options (e.g. `"M/d/yyyyy"`) | `DateTime::parse_format_for_opts(FormatOptions, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L048 | D |  | `DateTime.expandFormat(fmt, localeOpts)` → expands macro tokens to token string (e.g. `"D t"` → `"M/d/yyyyy h:m a"`) | `DateTime::expand_format(fmt, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L049 | A |  | `DateTime.resetCache()` (zone-offset guess cache) | `DateTime::reset_cache()` | Clears the zone caches; there is no offset-guess cache to clear |
| L050 | F |  | `DATE_SHORT` {year:numeric, month:numeric, day:numeric} | `FormatOptions::DATE_SHORT` |  |
| L051 | F |  | `DATE_MED` {year:numeric, month:short, day:numeric} | `FormatOptions::DATE_MED` |  |
| L052 | F |  | `DATE_MED_WITH_WEEKDAY` {+weekday:short} | `FormatOptions::DATE_MED_WITH_WEEKDAY` |  |
| L053 | F |  | `DATE_FULL` {year:numeric, month:long, day:numeric} | `FormatOptions::DATE_FULL` |  |
| L054 | F |  | `DATE_HUGE` {+weekday:long} | `FormatOptions::DATE_HUGE` |  |
| L055 | F |  | `TIME_SIMPLE` {hour:numeric, minute:numeric} | `FormatOptions::TIME_SIMPLE` |  |
| L056 | F |  | `TIME_WITH_SECONDS` {hour, minute, second: numeric} | `FormatOptions::TIME_WITH_SECONDS` |  |
| L057 | F |  | `TIME_WITH_SHORT_OFFSET` {+timeZoneName:short} | `FormatOptions::TIME_WITH_SHORT_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L058 | F |  | `TIME_WITH_LONG_OFFSET` {+timeZoneName:long} | `FormatOptions::TIME_WITH_LONG_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L059 | F |  | `TIME_24_SIMPLE` {hour, minute, hourCycle:h23} | `FormatOptions::TIME_24_SIMPLE` |  |
| L060 | F |  | `TIME_24_WITH_SECONDS` | `FormatOptions::TIME_24_WITH_SECONDS` |  |
| L061 | F |  | `TIME_24_WITH_SHORT_OFFSET` | `FormatOptions::TIME_24_WITH_SHORT_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L062 | F |  | `TIME_24_WITH_LONG_OFFSET` | `FormatOptions::TIME_24_WITH_LONG_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L063 | F |  | `DATETIME_SHORT` | `FormatOptions::DATETIME_SHORT` |  |
| L064 | F |  | `DATETIME_SHORT_WITH_SECONDS` | `FormatOptions::DATETIME_SHORT_WITH_SECONDS` |  |
| L065 | F |  | `DATETIME_MED` | `FormatOptions::DATETIME_MED` |  |
| L066 | F |  | `DATETIME_MED_WITH_SECONDS` | `FormatOptions::DATETIME_MED_WITH_SECONDS` |  |
| L067 | F |  | `DATETIME_MED_WITH_WEEKDAY` | `FormatOptions::DATETIME_MED_WITH_WEEKDAY` |  |
| L068 | F |  | `DATETIME_FULL` | `FormatOptions::DATETIME_FULL` | The constant is exact. The printed zone name follows L103/L104 |
| L069 | F |  | `DATETIME_FULL_WITH_SECONDS` | `FormatOptions::DATETIME_FULL_WITH_SECONDS` | The constant is exact. The printed zone name follows L103/L104 |
| L070 | F |  | `DATETIME_HUGE` | `FormatOptions::DATETIME_HUGE` | The constant is exact. The printed zone name follows L103/L104 |
| L071 | F |  | `DATETIME_HUGE_WITH_SECONDS` | `FormatOptions::DATETIME_HUGE_WITH_SECONDS` | The constant is exact. The printed zone name follows L103/L104 |
| L072 | F |  | `get(unit)` generic accessor (returns property by exact name; unknown → undefined) | `DateTime::get(DateField) -> i64`, `DateField: FromStr` | Typed field; an unknown name fails to parse instead of giving `undefined` |
| L073 | V |  | `isValid` | `Result::is_ok()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L074 | V |  | `invalidReason` | `Error::reason()`, `Error::kind()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L075 | V |  | `invalidExplanation` | `Error::explanation()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L076 | F |  | `locale` (null if invalid) | `DateTime::locale()` |  |
| L077 | F |  | `numberingSystem` (null if invalid) | `DateTime::numbering_system() -> Option<NumberingSystem>` |  |
| L078 | F |  | `outputCalendar` (null if invalid) | `DateTime::output_calendar() -> Option<Calendar>` |  |
| L079 | F |  | `zone` (Zone object, also on invalid DTs) | `DateTime::zone() -> &TimeZone` |  |
| L080 | F |  | `zoneName` (null if invalid) | `DateTime::zone_name()` |  |
| L081 | F | a | `wasHole` | `DateTime::was_hole()` | 3.7.2: `wasHole` does not exist in the published release (D1) |
| L082 | F |  | `year` | `DateTime::year()` |  |
| L083 | F |  | `quarter` (ceil(month/3)) | `DateTime::quarter()` |  |
| L084 | F |  | `month` (1-12) | `DateTime::month()` |  |
| L085 | F |  | `day` | `DateTime::day()` |  |
| L086 | F |  | `hour` | `DateTime::hour()` |  |
| L087 | F |  | `minute` | `DateTime::minute()` |  |
| L088 | F |  | `second` | `DateTime::second()` |  |
| L089 | F |  | `millisecond` | `DateTime::millisecond()` |  |
| L090 | F |  | `weekYear` (ISO) | `DateTime::week_year()` |  |
| L091 | F |  | `weekNumber` (ISO) | `DateTime::week_number()` |  |
| L092 | F |  | `weekday` (ISO, 1=Mon..7=Sun) | `DateTime::weekday()` |  |
| L093 | F |  | `isWeekend` (locale weekend days) | `DateTime::is_weekend()` |  |
| L094 | F |  | `localWeekday` (1..7 relative to locale first day) | `DateTime::local_weekday()` |  |
| L095 | F |  | `localWeekNumber` | `DateTime::local_week_number()` |  |
| L096 | F |  | `localWeekYear` | `DateTime::local_week_year()` |  |
| L097 | F |  | `ordinal` (day of year) | `DateTime::ordinal()` |  |
| L098 | D |  | `monthShort` (localized) | `DateTime::month_short()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L099 | D |  | `monthLong` | `DateTime::month_long()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L100 | D |  | `weekdayShort` | `DateTime::weekday_short()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L101 | D |  | `weekdayLong` | `DateTime::weekday_long()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L102 | F |  | `offset` (minutes) | `DateTime::offset() -> i32`, `offset_seconds()` | Whole minutes; `offset_seconds()` is exact where Luxon has a fractional minute (LMT) |
| L103 | P |  | `offsetNameShort` (e.g. "EDT"; Intl) | `DateTime::offset_name_short()` | Short names are the tz database abbreviations (`EDT`, `CEST`, `JST`). ICU prints `GMT+2` for most zones outside North America in en-US, and localized forms elsewhere |
| L104 | P |  | `offsetNameLong` (e.g. "Eastern Daylight Time"; Intl) | `DateTime::offset_name_long()` | English long names from a built-in table keyed by zone, offset and daylight-saving flag (the newest name of each key), `GMT+01:00` otherwise; not localized. Measured against ICU for every zone, January and July of 1970–2026: 96.1 % equal (91.5 % with the table keyed on zone and offset). The rest are metazones renamed without a change of offset or flag (Almaty, Greenland) |
| L105 | F |  | `isOffsetFixed` (zone.isUniversal) | `DateTime::is_offset_fixed()` |  |
| L106 | F |  | `isInDST` | `DateTime::is_in_dst()` |  |
| L107 | F |  | `getPossibleOffsets()` → 1 or 2 DateTimes for ambiguous wall time | `DateTime::get_possible_offsets() -> Vec<DateTime>` |  |
| L108 | F |  | `isInLeapYear` | `DateTime::is_in_leap_year()` |  |
| L109 | F |  | `daysInMonth` | `DateTime::days_in_month()` |  |
| L110 | F |  | `daysInYear` | `DateTime::days_in_year()` |  |
| L111 | F |  | `weeksInWeekYear` (52/53) | `DateTime::weeks_in_week_year()` |  |
| L112 | F |  | `weeksInLocalWeekYear` | `DateTime::weeks_in_local_week_year()` |  |
| L113 | F |  | `resolvedLocaleOptions(opts)` → {locale, numberingSystem, outputCalendar} | `DateTime::resolved_locale_options()` | No options argument; `reconfigure(..)` first gives the same answer |
| L114 | V |  | Invalid DT getters return NaN (numbers) / null (strings, config) / false (booleans) | `Result<DateTime>` | Not representable: there is no invalid value to read NaN or null from; the `Err` carries the reason |
| L115 | F | a | `toUTC(offset = 0, opts)` → setZone(FixedOffsetZone(offset), opts) | `DateTime::to_utc()`, `to_utc_offset(minutes)`, `to_utc_keep_local(minutes)` | 3.7.2: `toUTC(0.5)` is valid in the published release and invalid on master; offsets are whole minutes by type here (D19) |
| L116 | F |  | `toLocal()` → setZone(Settings.defaultZone) | `DateTime::to_local()` |  |
| L117 | F |  | `setZone(zone)` keep instant | `DateTime::set_zone(impl ToZone)`, `to_zone(&TimeZone)` |  |
| L118 | F |  | `setZone(zone, {keepLocalTime: true})` keep wall time | `DateTime::set_zone_keep_local(impl ToZone)` |  |
| L119 | F |  | `setZone(zone, {keepCalendarTime: true})` alias of keepLocalTime | `DateTime::set_zone_keep_local(impl ToZone)` | One method serves both option names |
| L120 | F |  | `setZone` invalid zone → invalid DT "unsupported zone"; same zone → returns same object | `DateTime::set_zone` (`Error::UnsupportedZone`) | The same zone gives an equal value, not the same object |
| L121 | F | c | `reconfigure({locale, numberingSystem, outputCalendar, weekSettings})` | `DateTime::reconfigure(&LocaleOptions)` | 3.7.2: the published release silently ignores `weekSettings` in `reconfigure`; master and xtime apply them (D3) With `LuxonReference::Release372` they are ignored here too. |
| L122 | F |  | `setLocale(locale)` | `DateTime::set_locale(tag)` |  |
| L123 | F |  | `set(values)` Gregorian units (with day clamping when day not given) | `DateTime::set(DateObject)` |  |
| L124 | F |  | `set` ISO week units (weekYear, weekNumber, weekday) | `DateTime::set(DateObject)` with week fields |  |
| L125 | F |  | `set` ordinal | `DateTime::set(DateObject)` with `ordinal` |  |
| L126 | F |  | `set` locale week units (localWeekYear, localWeekNumber, localWeekday) | `DateTime::set(DateObject)` with locale week fields |  |
| L127 | F |  | `set` overflow semantics (no validation; out-of-range values roll over) | `DateTime::set` (rolls over), `set_checked` (validates) | `set_checked` is an extension |
| L128 | F |  | `plus(DurationLike)` (Duration / object / number of ms) | `DateTime::plus(impl IntoDuration)`, `+` |  |
| L129 | F |  | `minus(DurationLike)` | `DateTime::minus(impl IntoDuration)`, `-` |  |
| L130 | F |  | `plus` calendar math for years/quarters/months/weeks/days (wall-clock preserving, DST-aware) | `DateTime::plus` |  |
| L131 | F |  | `plus` time math for hours/minutes/seconds/ms (exact ms) | `DateTime::plus` |  |
| L132 | F |  | `plus` month-end clamping | `DateTime::plus` |  |
| L133 | F |  | `plus` fractional units (fractions of calendar units converted to ms via casual matrix) | `DateTime::plus` with fractional `DurationObject` values |  |
| L134 | F |  | `startOf(unit)` for year, quarter, month, week, day, hour, minute, second, millisecond | `DateTime::start_of(Unit)` |  |
| L135 | F |  | `startOf(unit, {useLocaleWeeks})` | `DateTime::start_of_with(Unit, StartOfOptions { use_locale_weeks })` |  |
| L136 | F |  | `endOf(unit, opts)` (last millisecond) | `DateTime::end_of(Unit)`, `end_of_with` | The end of the period the value is in. Luxon's recipe (plus one unit, start of, minus one millisecond) can land in a later period next to a skipped day or a repeated first hour, and its `startOf` returns the second of two repeated first instants; xtime's `start_of` returns the true first instant. `Disambiguation::LuxonCompat` gives Luxon's answers (deviations, core R-1 to R-3) |
| L137 | F |  | `toFormat(fmt, opts)` token formatting (§5.2) | `DateTime::to_format(fmt)`, `to_format_with(fmt, &FormatOverrides)` | Macro tokens use the locale of the value, never a host locale (quirk 16) |
| L138 | F |  | `toFormat` quote escaping, `''` literal quote | `DateTime::to_format` |  |
| L139 | P |  | `toLocaleString(formatOpts = DATE_SHORT, opts)` Intl formatting incl. raw Intl options (`timeZone`, `hourCycle`, `hour12`, `weekday`, `era`, …) | `DateTime::to_locale_string(FormatOptions)`, `to_locale_string_with` | The 22 presets match. Other option bags are looked up in the locale's skeleton tables (generated from `Intl` for the built-in locales) and match `Intl` wherever it answers with a plain pattern: on 20 000 random bags in UTC, 100 % (48.5 % before), and all 5 020 rows of `tests/format_vectors/bags.tsv`, a list of common bags and random ones in the eleven locales, 1 578 of them in the Buddhist, Minguo and Islamic calendars (94.9 % of the earlier list, when those calendars had English era names and the Gregorian patterns). What differs: zone names (L103, L104), and registered locales without tables, which get a best fit. No `timeZone` option. A plain space before AM/PM where ICU 72+ prints U+202F in UTC and fixed zones |
| L140 | D |  | `toLocaleParts(opts)` → [{type, value}] | `DateTime::to_locale_parts(FormatOptions) -> Vec<FormatPart>` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. The literal before AM/PM is a plain space (ICU: U+202F) |
| L141 | F | c | `toISO(opts)` | `DateTime::to_iso()`, `to_iso_with(&IsoOptions)` | 3.7.2: the published release prints basic-format offsets with a colon (`-04:00`); master and xtime print `-0400` (D2) With `LuxonReference::Release372` the colon is printed. |
| L142 | F | c | `toISO` option `format: "basic" / "extended"` | `IsoOptions::format(IsoFormat)` | 3.7.2: the published release prints basic-format offsets with a colon (`-04:00`); master and xtime print `-0400` (D2) With `LuxonReference::Release372` the colon is printed. |
| L143 | F |  | `toISO` option `suppressSeconds` | `IsoOptions::suppress_seconds` |  |
| L144 | F |  | `toISO` option `suppressMilliseconds` | `IsoOptions::suppress_milliseconds` |  |
| L145 | F |  | `toISO` option `includeOffset` | `IsoOptions::include_offset` |  |
| L146 | F |  | `toISO` option `extendedZone` (`[Zone/Name]` suffix) | `IsoOptions::extended_zone` | A fixed offset that is not a whole hour prints `[+05:30]`; Luxon prints the invented `[Etc/GMT-5:30]` (quirk 24) |
| L147 | F |  | `toISO` option `precision` (year…millisecond) | `IsoOptions::precision(DateField)` | A field that is not year … millisecond is an `Err`; Luxon prints a broken string |
| L148 | F |  | `toISO` extended-year output (`+010000`, `-000001`) | `DateTime::to_iso()` |  |
| L149 | F |  | `toISODate({format, precision})` | `DateTime::to_iso_date()`, `to_iso_date_with` |  |
| L150 | F |  | `toISOWeekDate()` ("kkkk-'W'WW-c") | `DateTime::to_iso_week_date()` |  |
| L151 | F | c | `toISOTime({suppressMilliseconds, suppressSeconds, includeOffset, includePrefix, extendedZone, format, precision})` | `DateTime::to_iso_time()`, `to_iso_time_with(&IsoOptions)` | 3.7.2: the published release prints basic-format offsets with a colon (`090807.000-04:00`); master and xtime print `-0400` (D2) With `LuxonReference::Release372` the colon is printed. |
| L152 | F |  | `toRFC2822()` | `DateTime::to_rfc2822()` |  |
| L153 | F |  | `toHTTP()` | `DateTime::to_http()` |  |
| L154 | F |  | `toSQLDate()` | `DateTime::to_sql_date()` |  |
| L155 | F |  | `toSQLTime({includeOffset, includeZone, includeOffsetSpace})` | `DateTime::to_sql_time()`, `to_sql_time_with(SqlOptions)` |  |
| L156 | F |  | `toSQL(opts)` | `DateTime::to_sql()`, `to_sql_with(SqlOptions)` |  |
| L157 | F |  | `toString()` (= toISO or "Invalid DateTime") | `impl Display for DateTime` | There is no "Invalid DateTime" text |
| L158 | F |  | `inspect` representation `DateTime { ts: <iso>, zone: <name>, locale: <loc> }` / `DateTime { Invalid, reason: <r> }` | `impl Debug for DateTime` |  |
| L159 | A |  | `valueOf()` (= toMillis; enables `<`/`>` comparisons) | `impl Ord for DateTime`, `to_millis()` | Comparison operators come from `Ord` |
| L160 | F |  | `toMillis()` | `DateTime::to_millis() -> i64` |  |
| L161 | F |  | `toSeconds()` (fractional) | `DateTime::to_seconds() -> f64` |  |
| L162 | F |  | `toUnixInteger()` (floor) | `DateTime::to_unix_integer() -> i64` |  |
| L163 | F |  | `toJSON()` (= toISO) | `DateTime::to_json()` |  |
| L164 | A |  | `toBSON()` (= JS Date) | `TryFrom<&DateTime> for SystemTime` | `SystemTime` stands in for the JS `Date` |
| L165 | F |  | `toObject({includeConfig})` | `DateTime::to_object() -> DateObject` | `includeConfig` is the three getters `locale()`, `numbering_system()`, `output_calendar()` |
| L166 | A |  | `toJSDate()` | `DateTime::to_system_time()` | `SystemTime` stands in for the JS `Date` |
| L167 | D |  | `toRelative({base, style, unit, round, rounding, padding, locale, numberingSystem})` | `DateTime::to_relative()`, `to_relative_with(&RelativeOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Milliseconds are not a relative unit (Luxon prints them by accident) |
| L168 | F |  | `toRelative` option `rounding` ("trunc" default, "expand", "round", "floor", "ceil") | `RelativeOptions::rounding(Rounding)` |  |
| L169 | D |  | `toRelativeCalendar({base, locale, unit, numberingSystem})` | `DateTime::to_relative_calendar()`, `to_relative_calendar_with` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Outside English, the words for 0 and ±1 ("today", "next month") exist for years to days only |
| L170 | F | c | `diff(other, unit/units = "milliseconds", {conversionAccuracy})` → Duration | `DateTime::diff(&other, units)`, `diff_millis`, `diff_with(.., &DiffOptions)` | `DiffOptions` carries every duration option Luxon passes through `diff`: `locale`, `numbering_system`, `conversion_accuracy` and `matrix` (a custom matrix spreads the part below a day over the time units, as in Luxon). 3.7.2: lower-order units go through `shiftTo`: a fractional minute is `7.15205` here and `7.152049999999974` in the published release (D7) With `LuxonReference::Release372` the release's `shiftTo` runs and the digits are the release's. |
| L171 | F |  | `diffNow(unit, opts)` | `DateTime::diff_now(units)`, `diff_now_with(units, &DiffOptions)` |  |
| L172 | F |  | `until(other)` → Interval (invalid DT returns itself) | `DateTime::until(&other) -> Result<Interval>` |  |
| L173 | F |  | `hasSame(other, unit, {useLocaleWeeks})` | `DateTime::has_same(&other, Unit)`, `has_same_with` |  |
| L174 | F | c | `equals(other)` (same ms + same zone + same locale/numbering/calendar, both valid) | `DateTime::equals(&other)` | 3.7.2: two spellings of one zone (`america/new_york`) are equal here and on master, different in the published release (D18) With `LuxonReference::Release372` the name is kept as typed and the two are different. |
| L175 | F |  | ordering via `valueOf` (Rust: `Ord`/`PartialOrd` on ts) | `impl Ord`, `PartialOrd`, `Eq`, `Hash` for `DateTime` |  |
| L176 | F |  | `Duration.fromMillis(count, opts)` | `Duration::from_millis(i64)` |  |
| L177 | F |  | `Duration.fromObject(obj, opts)` (units years, quarters, months, weeks, days, hours, minutes, seconds, milliseconds; singular accepted; throws on non-object) | `Duration::from_object(DurationObject)`, `DurationObject::from_pairs`, `Duration::from_hours(..)` … |  |
| L178 | F |  | Duration creation option `locale` | `DurationOptions::locale` |  |
| L179 | F |  | Duration creation option `numberingSystem` | `DurationOptions::numbering_system` |  |
| L180 | F |  | Duration creation option `conversionAccuracy` ("casual" / "longterm") | `DurationOptions::conversion_accuracy` |  |
| L181 | F |  | Duration creation option `matrix` (custom conversion matrix) | `DurationOptions::matrix(ConversionMatrix::custom(base, &overrides))` | A matrix is a base table plus overrides and is checked for consistency |
| L182 | F |  | `Duration.fromDurationLike(x)` (number → ms, Duration → itself, object → fromObject, else throw) | `trait IntoDuration` (`Duration`, `DurationObject`, `i64`, `std::time::Duration`) |  |
| L183 | F |  | `Duration.fromISO(text, opts)` (§5.10) | `Duration::from_iso`, `from_iso_with`, `FromStr` |  |
| L184 | F |  | `Duration.fromISOTime(text, opts)` | `Duration::from_iso_time`, `from_iso_time_with` |  |
| L185 | V |  | `Duration.invalid(reason, explanation)` | `Error::custom(reason, explanation)` | There is no invalid `Duration`; the caller returns `Err(Error::custom(..))` |
| L186 | F |  | `Duration.normalizeUnit(unit)` (throws InvalidUnitError) | `impl FromStr for Unit`, `Unit::plural()`, `Unit::singular()` |  |
| L187 | A |  | `Duration.isDuration(o)` | the type `Duration` | A static type needs no brand check |
| L188 | F |  | `locale` | `Duration::locale()` |  |
| L189 | F |  | `numberingSystem` | `Duration::numbering_system()` |  |
| L190 | F |  | `conversionAccuracy` (public field) | `Duration::conversion_accuracy()` |  |
| L191 | F |  | `years` | `Duration::years() -> f64` |  |
| L192 | F |  | `quarters` | `Duration::quarters() -> f64` |  |
| L193 | F |  | `months` | `Duration::months() -> f64` |  |
| L194 | F |  | `weeks` | `Duration::weeks() -> f64` |  |
| L195 | F |  | `days` | `Duration::days() -> f64` |  |
| L196 | F |  | `hours` | `Duration::hours() -> f64` |  |
| L197 | F |  | `minutes` | `Duration::minutes() -> f64` |  |
| L198 | F |  | `seconds` | `Duration::seconds() -> f64` |  |
| L199 | F |  | `milliseconds` | `Duration::milliseconds() -> f64` |  |
| L200 | V |  | `isValid` | `Result::is_ok()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L201 | V |  | `invalidReason` | `Error::reason()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L202 | V |  | `invalidExplanation` | `Error::explanation()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L203 | F |  | `get(unit)` (normalized unit; missing → 0) | `Duration::get(Unit) -> f64`, `has(Unit)` |  |
| L204 | F |  | `set(values)` (merge) | `Duration::set(DurationObject)` |  |
| L205 | F |  | `reconfigure({locale, numberingSystem, conversionAccuracy, matrix})` | `Duration::reconfigure(&DurationOptions)` | A new accuracy also switches the matrix; Luxon keeps the old matrix (quirk 6) |
| L206 | F |  | `plus(DurationLike)` (per-unit addition, union of keys) | `Duration::plus(impl IntoDuration)`, `+` |  |
| L207 | F |  | `minus(DurationLike)` | `Duration::minus(impl IntoDuration)`, `-` |  |
| L208 | F |  | `negate()` (0 stays 0) | `Duration::negate()`, unary `-` |  |
| L209 | F |  | `mapUnits(fn(value, unit))` | `Duration::map_units(FnMut(f64, Unit) -> f64)` |  |
| L210 | F | c | `as(unit)` (shiftTo(unit).get(unit)) | `Duration::as_unit(Unit) -> f64` | Luxon sums in the caller's key order; a `Duration` has no key order and starts from the canonical one, so for `{days: -68, weeks: -68}` the last digit differs (`…213` here, `…215` there). 3.7.2: last digits differ where `shiftTo` differs, and master snaps near-integers (`{years: 1}` longterm as milliseconds is 31556952000 here, 31556951999.999996 there) (D7, D11) With `LuxonReference::Release372` the release's `shiftTo` runs and nothing is snapped. |
| L211 | F | c | `shiftTo(...units)` (4-pass algorithm §4.4) | `Duration::shift_to(units)` | 3.7.2: the published release has the older two-phase algorithm and returns other values (`{days: 396}` to years, months, hours: 144 hours there, 24 here), and `shiftTo()` without units returns the duration unchanged (D7, D8) With `LuxonReference::Release372` the release's algorithm runs (ported from the tag, bit for bit on 3 400 random cases). |
| L212 | F |  | `shiftToAll()` (years, months, weeks, days, hours, minutes, seconds, milliseconds — no quarters) | `Duration::shift_to_all()` |  |
| L213 | F | c | `normalize()` (= shiftTo(current units)) | `Duration::normalize()` | 3.7.2: the published release has a separate algorithm: `{minutes: 1, seconds: -0.5}` is `{minutes: 0, seconds: 59.5}` there and unchanged here (D9) With `LuxonReference::Release372` the release's `normalizeValues` runs. |
| L214 | F | c | `rescale()` (shiftToAll then drop zeros) | `Duration::rescale()` | 3.7.2: the published release normalizes first: `{days: 400}` is `{years: 1, months: 2, weeks: 1, days: 1}` there and `{years: 1, months: 1, days: 5}` here (D10) With `LuxonReference::Release372` the duration is normalized first, as in the release. |
| L215 | F |  | `removeZeros()` | `Duration::remove_zeros()` |  |
| L216 | F |  | `toObject()` | `Duration::to_object() -> DurationObject` |  |
| L217 | F | a | `toISO()` | `Duration::to_iso()` | Huge values print in plain decimal, never `1e+21` (quirk 8). 3.7.2: for a value that JavaScript prints with an exponent (below 1e-6 or from 1e21) the published release writes `P1e-7Y`, text that no ISO parser reads back, its own included; xtime prints `P0.0000001Y` under both references. Every other value prints the same on both builds (D12) |
| L218 | F |  | `toISOTime({suppressMilliseconds, suppressSeconds, includePrefix, format})` (null if <0 or ≥24h) | `Duration::to_iso_time()`, `to_iso_time_with(&IsoOptions) -> Option<String>` |  |
| L219 | F | a | `toJSON()` / `toString()` (= toISO) | `Duration::to_json()`, `impl Display` | 3.7.2: as L217: where the published release prints an exponent (`P1e-7Y`, not readable as ISO) xtime prints the plain decimal under both references; all other values agree (D12) |
| L220 | F |  | `toMillis()` / `valueOf()` | `Duration::to_millis() -> f64`, `TryFrom<&Duration> for std::time::Duration` |  |
| L221 | F | c | `toFormat(fmt, {floor, round, signMode})` (§5.4) | `Duration::to_format(fmt)`, `to_format_with(fmt, DurationFormatOptions { floor, sign_mode })` | `round: false` is `floor: false`. 3.7.2: the values come from `shiftTo`: `{hours: 1.17}` as `h:mm:ss` is `1:10:11` here and `1:10:12` in the published release (D7) With `LuxonReference::Release372` the values are the release's. |
| L222 | F | c | `toFormat` option `signMode` ("negative" default, "all", "negativeLargestOnly") | `DurationFormatOptions::sign_mode` (`SignMode`) | 3.7.2: `negativeLargestOnly` with a zero largest unit prints `-0:30` here and `0:30` in the published release (D13) With `LuxonReference::Release372` it prints `0:30`. |
| L223 | P | a | `toHuman({listStyle, showZeros, unitDisplay, …Intl.NumberFormat opts})` | `Duration::to_human()`, `to_human_with(&HumanOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Offered: `listStyle`, the list `type` (`ListType`: conjunction, disjunction, unit), `unitDisplay`, `showZeros`, `maximumFractionDigits`, `minimumFractionDigits`, `useGrouping` (on or off) and `signDisplay` (`SignDisplay`, all five values); 1 862 calls with these options in the eleven locales and four numbering systems print what Luxon prints (`tests/duration_human_options.rs`). The other `Intl.NumberFormat` options Luxon passes through (`notation`, `roundingMode`, significant digits, `minimumIntegerDigits`, …) are not offered. That is missing behaviour also for `en-US`, hence P. 3.7.2: quarters throw a `RangeError` in the published release; master and xtime fold them into months (D14) |
| L224 | F |  | `equals(other)` | `Duration::equals(&other)` | `PartialEq` is looser: it compares the values only |
| L225 | F |  | inspect representation `Duration { values: {...} }` | `impl Debug for Duration` |  |
| L226 | F |  | casual conversion matrix | `ConversionAccuracy::Casual`, `ConversionMatrix` |  |
| L227 | F |  | longterm conversion matrix | `ConversionAccuracy::Longterm`, `ConversionMatrix` |  |
| L228 | F |  | `Interval.fromDateTimes(start, end)` (accepts DateTime / JS Date / object); end<start → invalid "end before start" | `Interval::from_date_times(&start, &end)` | Takes `DateTime`s only |
| L229 | F |  | `Interval.after(start, DurationLike)` | `Interval::after(&start, impl IntoDuration)` |  |
| L230 | F |  | `Interval.before(end, DurationLike)` | `Interval::before(&end, impl IntoDuration)` |  |
| L231 | F | c | `Interval.fromISO(text, opts)` `<start>/<end>` (incl. abbreviated end forms) | `Interval::from_iso`, `from_iso_with`, `FromStr` | A second `/` is `Unparsable`; Luxon ignores what follows it (S-4, no way back). 3.7.2: the published release parses the end on its own: missing parts come from now and the start's offset is not inherited (`2007-12-14T13:30/15:30` ends today there) (D5) With `LuxonReference::Release372` both halves are read on their own, as in the release (the second `/` stays an error). |
| L232 | F |  | `Interval.fromISO` `<start>/<duration>` | `Interval::from_iso` |  |
| L233 | F |  | `Interval.fromISO` `<duration>/<end>` | `Interval::from_iso` |  |
| L234 | V |  | `Interval.invalid(reason, explanation)` | `Error::custom(reason, explanation)` | There is no invalid `Interval`; the caller returns `Err(Error::custom(..))` |
| L235 | A |  | `Interval.isInterval(o)` | the type `Interval` | A static type needs no brand check |
| L236 | F |  | `Interval.merge(intervals)` | `Interval::merge(&[Interval]) -> Vec<Interval>` | Does not sort the caller's slice (quirk 12) |
| L237 | F |  | `Interval.xor(intervals)` | `Interval::xor(&[Interval]) -> Vec<Interval>` |  |
| L238 | F |  | `start` | `Interval::start()` |  |
| L239 | F |  | `end` | `Interval::end()` |  |
| L240 | F |  | `lastDateTime` (end − 1 ms) | `Interval::last_date_time()` |  |
| L241 | V |  | `isValid` | `Result::is_ok()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L242 | V |  | `invalidReason` | `Error::reason()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L243 | V |  | `invalidExplanation` | `Error::explanation()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L244 | F |  | `length(unit = "milliseconds")` | `Interval::length(Unit) -> Result<f64>`, `length_millis()` |  |
| L245 | F |  | `count(unit = "milliseconds", {useLocaleWeeks})` | `Interval::count(Unit)`, `count_with(Unit, StartOfOptions)` |  |
| L246 | F | c | `hasSame(unit)` | `Interval::has_same(Unit)` | 3.7.2: the published release answers `true` for every empty interval; master and xtime compare the endpoints (D6) With `LuxonReference::Release372` the answer is `true`. |
| L247 | F |  | `isEmpty()` | `Interval::is_empty()` |  |
| L248 | F |  | `isAfter(dt)` | `Interval::is_after(&dt)` |  |
| L249 | F |  | `isBefore(dt)` | `Interval::is_before(&dt)` |  |
| L250 | F |  | `contains(dt)` | `Interval::contains(&dt)` |  |
| L251 | F |  | `set({start, end})` | `Interval::set(Option<&DateTime>, Option<&DateTime>)` |  |
| L252 | F |  | `splitAt(...dts)` | `Interval::split_at(&[DateTime])` |  |
| L253 | F |  | `splitBy(DurationLike)` | `Interval::split_by(impl IntoDuration) -> Result<SplitBy>` | A lazy iterator; a step that never advances is an `Err` (Luxon loops forever). Piece boundaries are whole milliseconds: a step under 1 ms is an `Err`, and a fractional step is cut at each boundary, where Luxon keeps the fraction (`{milliseconds: 0.6}` gives four pieces of a 2 ms interval there) |
| L254 | F |  | `divideEqually(n)` | `Interval::divide_equally(n) -> Result<SplitBy>` | Piece boundaries are cut to whole milliseconds: 10 ms in three parts ends at 3, 6, 10 (Luxon: 3.33, 6.67, 10), and an interval shorter than `n` ms gives some empty pieces. About 28 % of random cases differ from Luxon by that cut |
| L255 | F |  | `overlaps(other)` | `Interval::overlaps(&other)` |  |
| L256 | F |  | `abutsStart(other)` | `Interval::abuts_start(&other)` |  |
| L257 | F |  | `abutsEnd(other)` | `Interval::abuts_end(&other)` |  |
| L258 | F |  | `engulfs(other)` | `Interval::engulfs(&other)` |  |
| L259 | F |  | `equals(other)` | `Interval::equals(&other)` |  |
| L260 | F |  | `intersection(other)` (null when empty) | `Interval::intersection(&other) -> Option<Interval>` |  |
| L261 | F |  | `union(other)` | `Interval::union(&other)` |  |
| L262 | F |  | `difference(...others)` | `Interval::difference(&[Interval])` |  |
| L263 | F |  | `toString()` "[s – e)" | `impl Display for Interval` |  |
| L264 | F |  | inspect representation | `impl Debug for Interval` |  |
| L265 | P |  | `toLocaleString(formatOpts, opts)` (Intl formatRange) | `Interval::to_locale_string(FormatOptions)` | The locale's range patterns are used (`LocaleData::range_patterns`, generated from `Intl` for the built-in locales and the 22 presets): `17:00–19:00`, `17:00–19:00 Uhr`, `Nov 7 – 9, 2022`, `07.–08.11.2022`. Measured on 6 000 random ranges in UTC over all presets and locales: 96.8 % equal to `formatRange` (64.3 % before). The rest are long zone names (`DATETIME_HUGE`: `Intl` prints `Coordinated Universal Time`, translated, where xtime prints `UTC`) and, in a named zone, the short forms ICU uses inside a range (`EST`, `GMT-5`). Other option bags, and registered locales without range patterns, print both ends in full. With an output calendar the patterns are the locale's for that calendar and the differing field is taken from its dates (765 of 770 sampled ranges in the seven calendars equal `formatRange`; the five are Russian ranges in full, with a plain space before `г.`). No locale overrides argument |
| L266 | F | c | `toISO(opts)` | `Interval::to_iso()`, `to_iso_with(&IsoOptions)` | 3.7.2: with `format: basic` the published release prints the offsets with a colon; master and xtime do not (D2) With `LuxonReference::Release372` the colon is printed. |
| L267 | F |  | `toISODate()` | `Interval::to_iso_date()` |  |
| L268 | F | c | `toISOTime(opts)` | `Interval::to_iso_time()`, `to_iso_time_with` | 3.7.2: with `format: basic` the published release prints the offsets with a colon; master and xtime do not (D2) With `LuxonReference::Release372` the colon is printed. |
| L269 | F |  | `toFormat(fmt, {separator = " – "})` | `Interval::to_format(fmt)`, `to_format_with(fmt, separator)` |  |
| L270 | F | c | `toDuration(unit/units, opts)` | `Interval::to_duration(units)`, `to_duration_with(units, &DiffOptions)` | 3.7.2: as L170: the float digits of lower-order units differ from the published release (D7) With `LuxonReference::Release372` the digits are the release's. |
| L271 | F |  | `mapEndpoints(fn)` | `Interval::map_endpoints(FnMut(&DateTime) -> Result<DateTime>)` |  |
| L272 | F |  | Zone interface: `type` | `Zone::kind() -> ZoneKind`, `ZoneKind::as_str()` |  |
| L273 | F |  | Zone interface: `name` | `Zone::name()` |  |
| L274 | F |  | Zone interface: `ianaName` (defaults to name) | `Zone::iana_name()` |  |
| L275 | F |  | Zone interface: `isUniversal` | `Zone::is_universal()` |  |
| L276 | P |  | Zone interface: `offsetName(ts, {format: "short" / "long", locale})` | `Zone::offset_name(ts, OffsetNameFormat, &Locale)` | Short names are the tz database abbreviations (`EDT`, `CEST`, `JST`). ICU prints `GMT+2` for most zones outside North America in en-US, and localized forms elsewhere. English long names from a built-in table keyed by zone, offset and daylight-saving flag (the newest name of each key), `GMT+01:00` otherwise; not localized (96.1 % equal to ICU, see L104) |
| L277 | F |  | Zone interface: `formatOffset(ts, "narrow" / "short" / "techie")` | `Zone::format_offset(ts, OffsetStyle)` |  |
| L278 | F |  | Zone interface: `offset(ts)` (minutes) | `Zone::offset(ts) -> f64`, `Zone::offset_seconds(ts) -> i32` |  |
| L279 | F |  | Zone interface: `equals(other)` | `Zone::equals(&dyn Zone)` |  |
| L280 | F |  | Zone interface: `isValid` | `Zone::is_valid()` | Always `true`: an unusable zone cannot be built |
| L281 | A |  | Custom user zones accepted anywhere a zone is (duck-typed: object with `offset` function) | `impl Zone for T`, `TimeZone::custom(Arc<dyn Zone>)` | A trait implementation instead of duck typing |
| L282 | F | c | `IANAZone.create(name)` (cached; case-normalized name) | `IanaZone::create(name) -> Result<IanaZone>` | 3.7.2: the published release keeps the name as typed (`america/new_york`); master and xtime store the canonical spelling (D18) With `LuxonReference::Release372` the name is kept as typed. |
| L283 | F |  | `IANAZone.isValidZone(name)` | `IanaZone::is_valid_zone(name)` |  |
| L284 | N |  | `IANAZone.isValidSpecifier(name)` (deprecated alias) |  | Deprecated alias of `isValidZone`; use `IanaZone::is_valid_zone` |
| L285 | F | a | `IANAZone.normalizeZone(name)` → canonical-cased name or null | `IanaZone::normalize_zone(name) -> Option<String>` | 3.7.2: `IANAZone.normalizeZone` does not exist in the published release (D18) |
| L286 | F |  | `IANAZone.resetCache()` | `IanaZone::reset_cache()` |  |
| L287 | F | c | IANAZone `type` "iana", `isUniversal` false, offsetName via Intl, `equals` by type+name | `impl Zone for IanaZone` | Offset names follow L276. `equals` also compares the zone data, so two zones with one name and different rules are different. 3.7.2: `equals` of two spellings of one zone is `true` here and on master, `false` in the published release (D18) With `LuxonReference::Release372` the name is kept as typed and the two are different. |
| L288 | F |  | `FixedOffsetZone.utcInstance` | `FixedOffsetZone::UTC`, `TimeZone::UTC` |  |
| L289 | F | a | `FixedOffsetZone.instance(offsetMinutes)` | `FixedOffsetZone::instance(minutes) -> Result<FixedOffsetZone>` | 3.7.2: a fractional offset is valid in the published release and invalid on master; offsets are whole minutes by type here (D19) |
| L290 | F |  | `FixedOffsetZone.parseSpecifier("UTC±H[:MM]")` | `FixedOffsetZone::parse_specifier(text) -> Option<FixedOffsetZone>` |  |
| L291 | F | a | FixedOffsetZone `name` ("UTC", "UTC+5:30"), `ianaName` ("Etc/UTC", "Etc/GMT-3"), offsetName = name, `isUniversal` true, `isValid` iff integer offset | `impl Zone for FixedOffsetZone` | `iana_name()` of an offset that is not a whole hour is `+05:30`; Luxon invents `Etc/GMT-5:30` (quirk 24). 3.7.2: `isValid` is always `true` in the published release; offsets are whole minutes by type here (D19) |
| L292 | P |  | `SystemZone.instance` (type "system", name = host IANA zone, offset from host) | `SystemZone::instance()`, `SystemZone::detection()` | Linux, macOS and BSD read `TZ`, `/etc/localtime` or `/etc/timezone`. Windows without `TZ` reports UTC |
| L293 | V |  | `InvalidZone` (type "invalid", offset NaN, isValid false, equals always false, formatOffset "", offsetName null) | `Error::UnsupportedZone` | There is no invalid zone object; an unknown zone is an `Err` with Luxon's reason and explanation |
| L294 | F | c | Zone specifier parsing (`normalizeZone`): null/undefined→default, Zone→itself, "default", "local"/"system", "utc"/"gmt", "utc±h[:mm]", IANA names, numbers (minutes), duck-typed objects, else InvalidZone | `TimeZone::parse`, `FromStr`, `trait ToZone` (`&str`, `i32`, zone types) | `null` is an absent option. 3.7.2: an IANA name in another case becomes the canonical name here and on master; the published release keeps the input. Fractional minute offsets (valid there, invalid on master) cannot be written here (D18, D19) With `LuxonReference::Release372` the input is kept. |
| L295 | F |  | `Settings.now` get/set (clock function) | `Settings::now()`, `set_now`, `reset_now`, `SettingsOverride::{now, clock}` | Process-wide setters plus thread-scoped overrides (`Settings::scoped`) |
| L296 | F |  | `Settings.defaultZone` get (Zone) / set (string/Zone; "system" resets) | `Settings::default_zone()`, `set_default_zone`, `SettingsOverride::zone` |  |
| L297 | F |  | `Settings.defaultLocale` get/set | `Settings::default_locale()`, `set_default_locale`, `SettingsOverride::locale` |  |
| L298 | F |  | `Settings.defaultNumberingSystem` get/set | `Settings::default_numbering_system()`, `set_default_numbering_system` |  |
| L299 | F |  | `Settings.defaultOutputCalendar` get/set | `Settings::default_output_calendar()`, `set_default_output_calendar` |  |
| L300 | F |  | `Settings.defaultWeekSettings` get/set (validated) | `Settings::default_week_settings()`, `set_default_week_settings`, `WeekSettings::new` |  |
| L301 | F |  | `Settings.twoDigitCutoffYear` get/set (stored mod 100; default 60) | `Settings::two_digit_cutoff_year()`, `set_two_digit_cutoff_year` |  |
| L302 | V |  | `Settings.throwOnInvalid` get/set | `Settings::throw_on_invalid()` (always `true`) | Always on: every invalid value is an `Err`; it cannot be switched off. Scored as the validity model, like L418 |
| L303 | F |  | `Settings.resetCaches()` | `Settings::reset_caches()` |  |
| L304 | F |  | `Info.hasDST(zone)` | `Info::has_dst(impl ToZone) -> Result<bool>` |  |
| L305 | F |  | `Info.isValidIANAZone(name)` | `Info::is_valid_iana_zone(name)` |  |
| L306 | F |  | `Info.normalizeZone(input)` | `Info::normalize_zone(impl ToZone) -> Result<TimeZone>` | An unknown zone is an `Err`, not an invalid zone object |
| L307 | F |  | `Info.getStartOfWeek({locale, locObj})` | `Info::get_start_of_week(&LocaleOptions)` | A `-u-fw-` keyword in the tag sets the first day (`en-US-u-fw-mon` is 1), as `Intl.Locale#getWeekInfo` does |
| L308 | F |  | `Info.getMinimumDaysInFirstWeek({locale, locObj})` | `Info::get_minimum_days_in_first_week(&LocaleOptions)` |  |
| L309 | F |  | `Info.getWeekendWeekdays({locale, locObj})` | `Info::get_weekend_weekdays(&LocaleOptions)` |  |
| L310 | D |  | `Info.months(length = "long", {locale, numberingSystem, locObj, outputCalendar})` lengths numeric, 2-digit, narrow, short, long (standalone) | `Info::months(MonthWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. With an Islamic output calendar (as an option or in the tag) the list is that calendar's months, as in Luxon; without one it is Gregorian whatever the default output calendar is. Luxon's `outputCalendar: null` ("use the default") is spelled by naming the calendar |
| L311 | D |  | `Info.monthsFormat(...)` (format/genitive forms) | `Info::months_format(MonthWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L312 | D |  | `Info.weekdays(length = "long", {locale, numberingSystem, locObj})` lengths narrow, short, long (standalone) | `Info::weekdays(TextWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L313 | D |  | `Info.weekdaysFormat(...)` | `Info::weekdays_format(TextWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L314 | D |  | `Info.meridiems({locale})` | `Info::meridiems(&LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L315 | D |  | `Info.eras(length = "short", {locale})` short/long/narrow | `Info::eras(TextWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. A calendar in the locale tag gives that calendar's eras (`en-u-ca-islamic`: `AH` twice), as in Luxon |
| L316 | F |  | `Info.features()` → {relative, localeWeek} | `Info::features() -> Features` | Two more fields report the available zone data |
| L317 | A |  | `InvalidDateTimeError` ("Invalid DateTime: <reason>: <explanation>") | `Error`, `ErrorKind` (returned from every `DateTime` constructor) | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L318 | A |  | `InvalidIntervalError` | `Error::EndBeforeStart` and the other `Interval` errors | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L319 | A |  | `InvalidDurationError` | `Error` (returned from the `Duration` constructors) | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L320 | A |  | `ConflictingSpecificationError` | `Error::ConflictingSpecification` | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L321 | A |  | `InvalidUnitError` ("Invalid unit <u>") | `Error::InvalidUnit` | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L322 | A |  | `InvalidArgumentError` | `Error::InvalidArgument` | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L323 | A |  | `ZoneIsAbstractError` | required methods of `trait Zone` | A trait cannot be instantiated and an implementation cannot omit a required method |
| L324 | F |  | `S` millisecond unpadded | `DateTime::to_format` |  |
| L325 | F |  | `SSS` millisecond padded 3 | `DateTime::to_format` |  |
| L326 | F |  | `u` fractional seconds (= SSS) | `DateTime::to_format` |  |
| L327 | F |  | `uu` hundredths, padded 2 | `DateTime::to_format` |  |
| L328 | F |  | `uuu` tenths | `DateTime::to_format` |  |
| L329 | F |  | `s` / `ss` second | `DateTime::to_format` |  |
| L330 | F |  | `m` / `mm` minute | `DateTime::to_format` |  |
| L331 | F |  | `h` / `hh` 12-hour | `DateTime::to_format` |  |
| L332 | F |  | `H` / `HH` 24-hour | `DateTime::to_format` |  |
| L333 | F |  | `Z` narrow offset (+5, +5:30, `Z` never used in toFormat) | `DateTime::to_format` |  |
| L334 | F |  | `ZZ` short offset (+05:00) | `DateTime::to_format` |  |
| L335 | F |  | `ZZZ` techie offset (+0500) | `DateTime::to_format` |  |
| L336 | P |  | `ZZZZ` short offset name (EST) | `DateTime::to_format` | Short names are the tz database abbreviations (`EDT`, `CEST`, `JST`). ICU prints `GMT+2` for most zones outside North America in en-US, and localized forms elsewhere |
| L337 | P |  | `ZZZZZ` long offset name | `DateTime::to_format` | English long names from a built-in table keyed by zone, offset and daylight-saving flag (the newest name of each key), `GMT+01:00` otherwise; not localized. Measured against ICU for every zone, January and July of 1970–2026: 96.1 % equal. The rest are metazones renamed without a change of offset or flag |
| L338 | F |  | `z` zone name | `DateTime::to_format` |  |
| L339 | D |  | `a` meridiem | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L340 | F |  | `d` / `dd` day of month | `DateTime::to_format` |  |
| L341 | F |  | `c` / `E` weekday number | `DateTime::to_format` |  |
| L342 | D |  | `ccc` / `EEE` short weekday (standalone / format) | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L343 | D |  | `cccc` / `EEEE` long weekday | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L344 | D |  | `ccccc` / `EEEEE` narrow weekday | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L345 | F |  | `L` / `M` month number | `DateTime::to_format` |  |
| L346 | F |  | `LL` / `MM` month padded | `DateTime::to_format` |  |
| L347 | D |  | `LLL` / `MMM` short month name | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L348 | D |  | `LLLL` / `MMMM` long month name | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L349 | D |  | `LLLLL` / `MMMMM` narrow month name | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L350 | F |  | `y` year unpadded | `DateTime::to_format` |  |
| L351 | F |  | `yy` 2-digit year | `DateTime::to_format` |  |
| L352 | F |  | `yyyy` year padded 4 | `DateTime::to_format` |  |
| L353 | F |  | `yyyyyy` year padded 6 | `DateTime::to_format` |  |
| L354 | D |  | `G` / `GG` / `GGGGG` era short/long/narrow | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L355 | F |  | `kk` / `kkkk` ISO week year | `DateTime::to_format` |  |
| L356 | F |  | `W` / `WW` ISO week number | `DateTime::to_format` |  |
| L357 | F |  | `ii` / `iiii` local week year | `DateTime::to_format` |  |
| L358 | F |  | `n` / `nn` local week number | `DateTime::to_format` |  |
| L359 | F |  | `o` / `ooo` ordinal | `DateTime::to_format` |  |
| L360 | F |  | `q` / `qq` quarter | `DateTime::to_format` |  |
| L361 | F |  | `X` unix seconds | `DateTime::to_format` |  |
| L362 | F |  | `x` unix ms | `DateTime::to_format` |  |
| L363 | D |  | macro `D` `DD` `DDD` `DDDD` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L364 | D |  | macro `t` `tt` `ttt` `tttt` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L365 | D |  | macro `T` `TT` `TTT` `TTTT` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L366 | D |  | macro `f` `ff` `fff` `ffff` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L367 | D |  | macro `F` `FF` `FFF` `FFFF` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L368 | F |  | unknown token runs emitted verbatim (e.g. `yyyyy`, `Q`) | `DateTime::to_format` |  |
| L369 | F |  | `S`, `SSS` milliseconds (integer) | `DateTime::from_format` |  |
| L370 | F |  | `u`, `uu`, `uuu` fractional seconds | `DateTime::from_format` |  |
| L371 | F |  | `s`, `ss`, `m`, `mm`, `h`, `hh`, `H`, `HH` | `DateTime::from_format` |  |
| L372 | D | c | `a` meridiem (case-insensitive) with 12-hour validation | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. 3.7.2: the published release does not check the 12-hour range (`13:07 PM` is 13:07 there, an error here); it also takes only a space or U+00A0 inside a name (D15, D16) With `LuxonReference::Release372` the range is not checked and only a space and U+00A0 are interchangeable. |
| L373 | F |  | `d`, `dd`, `o`, `ooo` | `DateTime::from_format` |  |
| L374 | D | a | `M`, `MM`, `L`, `LL` numeric month; `MMM`/`MMMM`/`LLL`/`LLLL` month names (dots optional) | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. 3.7.2: white space other than a space or U+00A0 inside a name is unparsable in the published release (D16) |
| L375 | D | a | `E`, `c` weekday number; `EEE`/`EEEE`/`ccc`/`cccc` weekday names | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Both the format and the standalone form of a weekday name are accepted (`Fr.` and `Fr` in German); Luxon's `EEE` reads only the standalone form, although it prints the other. `E`/`c` 0 is an error (S-6). 3.7.2: white space other than a space or U+00A0 inside a name is unparsable in the published release (D16) |
| L376 | F |  | `y` (1-6 digits), `yy` (2-4 digits, untruncated), `yyyy` (4), `yyyyy` (4-6), `yyyyyy` (6) | `DateTime::from_format` |  |
| L377 | F |  | `kk` (untruncated), `kkkk` week year; `W`, `WW` week number | `DateTime::from_format` | Week number 0 is `UnitOutOfRange`; Luxon ignores a zero (S-6) |
| L378 | F |  | `q`, `qq` quarter (sets month to first month of quarter) | `DateTime::from_format` |  |
| L379 | D | a | `G`, `GG` era (BC negates year) | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. 3.7.2: `Anno\tDomini` is unparsable in the published release (D16) |
| L380 | F |  | `Z`/`ZZ` offset `±H[H][:MM]`, `ZZZ` offset `±H[H][MM]` | `DateTime::from_format` |  |
| L381 | F |  | `z` IANA zone name | `DateTime::from_format` | Also accepts digits in zone names (`Etc/GMT+5`), which Luxon's `z` rejects (quirk 13) |
| L382 | D |  | macro tokens expanded via Intl (D, DD, DDD, DDDD, t, tt, T, TT, f, ff, F, FF; offset-name macros unsupported) | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, id, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. White space inside the literal text of an expanded macro (the `\u{202f}` or space before `г.` in the Russian `DD`) accepts any one white-space character that is not a line break; Luxon reads back only the one its host ICU printed (deviations, core R-10) |
| L383 | F |  | literal/quoted text (case-insensitive match) | `DateTime::from_format` |  |
| L384 | F |  | numbering-system digits (arab, arabext, bali, beng, deva, fullwide, gujr, hanidec, khmr, knda, laoo, limb, mlym, mong, mymr, orya, tamldec, telu, thai, tibt, latn) | `DateTime::from_format`, `DateTimeOptions::numbering_system` | For `fullwide`, Luxon reads the digits 8 and 9 wrongly (`１９８２` is the year 12 there), and its `u`/`uu` give 0 ms with a non-Latin numbering system; xtime reads the real values |
| L385 | F |  | Two-digit year cutoff (`Settings.twoDigitCutoffYear`) | `DateTime::from_format` |  |
| L386 | F |  | `S` milliseconds | `Duration::to_format` |  |
| L387 | F |  | `s` seconds | `Duration::to_format` |  |
| L388 | F |  | `m` minutes | `Duration::to_format` |  |
| L389 | F |  | `h` hours | `Duration::to_format` |  |
| L390 | F |  | `d` days | `Duration::to_format` |  |
| L391 | F |  | `w` weeks | `Duration::to_format` |  |
| L392 | F |  | `M` months | `Duration::to_format` |  |
| L393 | F |  | `y` years | `Duration::to_format` |  |
| L394 | F | c | repeat count = zero-padding width; quote escaping; shiftTo the used units before formatting | `Duration::to_format` | 3.7.2: the shift before formatting is master's `shiftTo`: `{days: 400}` as `y M d` is `1 1 5` here and `1 1 10` in the published release (D7) With `LuxonReference::Release372` the shift is the release's. |
| L395 | F |  | ISO calendar date: `YYYY`, `YYYY-MM`, `YYYYMM`, `YYYY-MM-DD`, `YYYYMMDD`, extended `±YYYYYY` | `DateTime::from_iso` |  |
| L396 | F |  | ISO week date: `YYYY-Www`, `YYYY-Www-D`, `YYYYWwwD` | `DateTime::from_iso` | Week 0 and weekday 0 are `UnitOutOfRange`; Luxon ignores a zero (S-6) |
| L397 | F |  | ISO ordinal date: `YYYY-DDD`, `YYYYDDD` | `DateTime::from_iso` |  |
| L398 | F |  | ISO time: `hh`, `hh:mm`, `hhmm`, `hh:mm:ss`, `hhmmss`, fraction `.`/`,` 1-30 digits, `T`/`t` separator, time-only strings | `DateTime::from_iso` | A fraction that Luxon's float arithmetic rounds up to 1000 ms (`.99999999999999999999`) is `unit out of range` there; xtime truncates it to 999 ms |
| L399 | F |  | ISO offset: `Z`/`z`, `±hh`, `±hh:mm`, `±hhmm` | `DateTime::from_iso` | Offset minutes are 00–59: `+05:99` is refused (Luxon reads it as +06:39). The same holds for SQL, RFC 2822 and the `Z` tokens |
| L400 | F |  | ISO zone extension `[Area/Location]` | `DateTime::from_iso` | Security default (RFC 9557): an offset beside the zone must be one the zone has at that time, else `offset mismatch`; `Z[Zone]` is the UTC instant. Luxon's reading (the zone wins, the offset is ignored) is `strict_offset(false)` or `Disambiguation::LuxonCompat` |
| L401 | F |  | ISO `24:00` end-of-day | `DateTime::from_iso` |  |
| L402 | F | a | RFC 2822 incl. optional weekday, 2-4 digit year, optional seconds, comments, folding whitespace, obsolete zones UT/GMT/EST/EDT/CST/CDT/MST/MDT/PST/PDT, `Z` | `DateTime::from_rfc2822` | 3.7.2: the obsolete zone `UT` is invalid in the published release (D17) |
| L403 | F |  | HTTP RFC 1123 (`Sun, 06 Nov 1994 08:49:37 GMT`) | `DateTime::from_http` |  |
| L404 | F |  | HTTP RFC 850 (`Sunday, 06-Nov-94 08:49:37 GMT`) | `DateTime::from_http` |  |
| L405 | F |  | HTTP asctime (`Sun Nov  6 08:49:37 1994`) | `DateTime::from_http` |  |
| L406 | F |  | SQL date, datetime, time, with offset or IANA zone | `DateTime::from_sql` |  |
| L407 | F |  | ISO duration `PnYnMnWnDTnHnMnS` (fractions, per-component and global negative sign) | `Duration::from_iso` |  |
| L408 | F |  | ISO time-as-duration (`fromISOTime`) | `Duration::from_iso_time` |  |
| L409 | F | c | ISO interval end abbreviations (`2007-12-14T13:30/15:30`, `2008-02-15/03-14`, `2009-W01-1/7`, ...) | `Interval::from_iso` | Also accepts `/` inside a bracketed zone name, where Luxon splits the string (quirk 11). A second `/` is an error; Luxon ignores what follows it. 3.7.2: the published release reads `2007-12-14T13:30/15:30` with the end on today's date and `2008-02-15/03-14` as a time; the week, ordinal and time-only forms are invalid there (D5) With `LuxonReference::Release372` the end is read on its own, as in the release, and the abbreviated date forms are `Unparsable`. |
| L410 | F | a | DST gap (nonexistent local time) → shifted forward by gap size, `wasHole = true` | creation, `set`, `plus`; `DateTime::was_hole()` | `Disambiguation::Reject` is an extension. 3.7.2: the shifted time is the same; the `wasHole` flag does not exist in the published release (D1) |
| L411 | A |  | DST overlap (ambiguous local time) → resolution by "offset guess" (§3.2) | `Disambiguation::{Earlier, Later, Reject, LuxonCompat}` | Luxon picks the offset in force at the current time. That rule is `Disambiguation::LuxonCompat`; the default is the earlier instant, which does not depend on the clock. `set` and `plus` keep the current offset as in Luxon. This is a changed default, not only a change of shape; it is scored as A because Luxon's rule is one option away |
| L412 | F |  | Higher-units-first application order in `plus` | `DateTime::plus` |  |
| L413 | F |  | Month-end clamping in plus/minus and in set (when day not set) | `DateTime::plus`, `minus`, `set` |  |
| L414 | F |  | `diff` calendar algorithm with fractional lowest unit (§3.8) | `DateTime::diff` |  |
| L415 | F |  | ISO week numbering (min 4 days, Monday) and locale week numbering (firstDay, minimalDays) | `week_year()`, `week_number()`, `local_week_year()`, `local_week_number()` |  |
| L416 | F |  | Proleptic Gregorian calendar, year 0 exists, negative years, range ±8.64e15 ms | `DateTime` range ±8.64e15 ms | The first and last instants also format in zones away from UTC, where Luxon gives an invalid value |
| L417 | V |  | Validity model (invalid values propagate instead of throwing) | `Result<T, Error>` and `?` | Errors propagate through `Result` instead of invalid objects; reasons and explanations are Luxon's |
| L418 | V |  | `Settings.throwOnInvalid` converts invalid creation into exceptions | `Result<T, Error>` | Always on: creation returns `Err` with the text Luxon throws |
| L419 | F |  | Locale-aware weekend (`isWeekend`) and week settings override (`weekSettings`) | `DateTime::is_weekend()`, `WeekSettings`, `LocaleOptions::week_settings` |  |
| L420 | P |  | Output calendars (formatting only) via Intl | `Calendar::{Gregory, Iso8601, Buddhist, Roc, Islamic, IslamicCivil, IslamicTbla, IslamicUmalqura, IslamicRgsa}` | Nine of the eighteen calendars of ICU 78: the Gregorian pair, Buddhist, Minguo and the five Islamic ones, each computed as ICU computes it (`islamic-civil` and `islamic-tbla` tabular, `islamic-umalqura` from ICU's table for 1300–1600 AH and tabular outside it, `islamic` and `islamic-rgsa` ICU's astronomical calendar; Buddhist and Minguo dates before 15 October 1582 are Julian, as in ICU). Every day of 1300–1600 AH and 20 085 sampled instants of the whole range give ICU's date in all five Islamic calendars. Month, weekday and era names and the patterns are the locale's own for the calendar: 10 582 preset, token, parts, `Info` and getter calls in the eleven locales and seven calendars print what Luxon prints, with no difference (`tests/calendar_format.rs`). `hebrew`, `persian`, `japanese`, `chinese`, `dangi`, `coptic`, `ethiopic`, `ethioaa` and `indian` are `Error::UnsupportedCalendar`, hence P. A calendar given both as an option and in the tag: the option wins here, the tag in Luxon |
| L421 | F |  | Numbering systems in formatting/parsing | `NumberingSystem` (21 systems), formatting and parsing |  |
| L422 | F |  | English built-in strings for `en`/`en-US` (months, weekdays, meridiems, eras, relative time) | built-in `en-US` data: names, eras, meridiems, relative time |  |
