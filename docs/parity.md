# Parity with Luxon 3.7.2

This file is the checklist of the 422 inventory items (L001–L422) of
`docs/research/luxon-research.md`, one row each, with what xtime offers for it.
It is read by `tests/parity.rs`: every row whose status is not `N` must have at
least one passing case in `tests/parity/`, and the scores below are computed from
the Status column. Run `cargo test --test parity -- --nocapture` to print them.

Each case calls the mapped xtime API and compares the result with what real
Luxon 3.7.2 (Node 22, ICU 78, tzdata 2026e) returns for the same call with the
clock pinned to 2020-07-15T12:34:56.789Z, the default zone `America/New_York`
and the locale `en-US`.

## Status codes and scoring

| Code | Meaning | Nominal | Conservative | Strict |
|---|---|---|---|---|
| F | Full: the same observable behaviour as Luxon | 1 | 1 | 1 |
| A | Adapted: the JS-specific shape is replaced by its Rust form with the same capability (`SystemTime` for `Date`, `Err` for a thrown error, a type for a brand check) | 1 | 1 | 1 |
| V | Adapted, validity model: Luxon's invalid objects (`isValid`, `invalidReason`, NaN getters) are `Result`s. The reason and explanation strings are kept on `Error` | 1 | 1 | 0.5 |
| D | Data-limited: complete and exact for the built-in and registered locales; any other locale prints `en-US` text | 1 | 0.5 | 0.5 |
| P | Partial: part of the behaviour is missing or approximated even for `en-US` | 0.5 | 0.5 | 0.5 |
| N | Not offered | 0 | 0 | 0 |

Three readings of the same table:

| Reading | What it counts | Score |
|---|---|---|
| Nominal | D and V count in full | 98.2% |
| Conservative | D counts half | 94.2% |
| Strict | D and V count half | 92.3% |

Counts: 340 full, 20 adapted, 16 validity model, 34 data-limited, 9 partial, 3 not offered.
The test fails when the strict score is below 90%.

## How to read the rows

- A status describes the code as it is, checked by a test, not the plan.
- F does not mean "bug for bug". Where xtime deliberately does not copy a Luxon
  quirk (the numbered quirks of `docs/plan/proposal.md` section 8.2), the row
  stays F and the Note says what differs.
- Luxon takes locale text and zone names from the ICU of the host. xtime has its
  own data. Two host details are not counted as differences: ICU 72 and later
  print U+202F instead of a space before AM/PM in some code paths (Luxon itself
  prints a plain space for IANA zones and U+202F for UTC), and the embedded zone
  database may differ from the host's for dates before 1970.
- Offset names (`EDT`, `Eastern Daylight Time`) are the weakest area: five rows
  are P for the same reason, and every format that prints a zone name inherits it.

## Matrix

| ID | Status | Luxon | xtime API | Note |
|---|---|---|---|---|
| L001 | F | `VERSION` constant (string "3.7.2") | `xtime::LUXON_PARITY_VERSION` ("3.7.2"), `xtime::VERSION` | The crate has its own version; the Luxon version it follows is a second constant |
| L002 | F | `DateTime` class export | `DateTime` |  |
| L003 | F | `Duration` class export | `Duration` |  |
| L004 | F | `Interval` class export | `Interval` |  |
| L005 | F | `Info` class export | `Info` |  |
| L006 | F | `Settings` class export | `Settings` |  |
| L007 | F | `Zone` abstract base class export (subclassable for custom zones) | `trait Zone`, `TimeZone::custom(Arc<dyn Zone>)` |  |
| L008 | F | `FixedOffsetZone` export | `FixedOffsetZone` |  |
| L009 | F | `IANAZone` export | `IanaZone` |  |
| L010 | A | `InvalidZone` export | `Error::UnsupportedZone` | There is no invalid zone object; an unknown zone is an `Err` with Luxon's reason |
| L011 | F | `SystemZone` export | `SystemZone` |  |
| L012 | F | `DateTime.now()` → current instant in `Settings.defaultZone`, default locale | `DateTime::now()` |  |
| L013 | A | `DateTime.local()` with no args → now (default zone) | `DateTime::now()` | No argument overloading; `now()` is the form without arguments |
| L014 | F | `DateTime.local(year, month?, day?, hour?, minute?, second?, millisecond?)` positional components, missing lower units default to min (month/day=1, time=0) | `DateTime::local(y, mo, d, h, mi, s, ms)`, `local_ymd`, `local_with(DateObject, ..)` | Optional positions are the `DateObject` form |
| L015 | F | `DateTime.local(..., opts)` trailing options object (`zone`, `locale`, `numberingSystem`, `outputCalendar`, `weekSettings`) | `DateTime::local_with(DateObject, &DateTimeOptions)` |  |
| L016 | F | `DateTime.utc()` no args → now in UTC | `DateTime::utc_now()` |  |
| L017 | F | `DateTime.utc(year, ...ms, opts?)` positional components interpreted in UTC, result zone UTC | `DateTime::utc(..)`, `utc_ymd`, `utc_with(DateObject, &LocaleOptions)` |  |
| L018 | A | `DateTime.fromJSDate(date, {zone, ...locOpts})` (Rust: from SystemTime / epoch) ; invalid date → invalid "invalid input" | `DateTime::from_system_time`, `TryFrom<SystemTime>` | `SystemTime` stands in for the JS `Date` |
| L019 | F | `DateTime.fromMillis(ms, opts)`; throws InvalidArgumentError on non-number; `/ms/ > 8.64e15` → invalid "Timestamp out of range" | `DateTime::from_millis(i64)`, `from_millis_with` | Non-numbers cannot be passed |
| L020 | F | `DateTime.fromSeconds(seconds, opts)` (fractional seconds allowed; throws on non-number; no range pre-check) | `DateTime::from_seconds(f64)`, `from_seconds_with` |  |
| L021 | F | `DateTime.fromObject(obj, opts)` Gregorian keys (year, month, day, hour, minute, second, millisecond) | `DateTime::from_object(DateObject)`, `from_object_with` |  |
| L022 | F | `fromObject` ISO-week keys (weekYear, weekNumber, weekday) | `DateObject::week_year/week_number/weekday` |  |
| L023 | F | `fromObject` ordinal keys (year, ordinal) | `DateObject::ordinal` |  |
| L024 | F | `fromObject` locale-week keys (localWeekYear, localWeekNumber, localWeekday) | `DateObject::local_week_year/local_week_number/local_weekday` |  |
| L025 | F | `fromObject` "fill higher units from now, lower units with minimum" rule | `DateTime::from_object_with` |  |
| L026 | F | `fromObject` weekday + Gregorian date = validation only ("mismatched weekday") | `DateTime::from_object_with` (`Error::MismatchedWeekday`) |  |
| L027 | F | `fromObject` unit-name normalization (singular/plural, case-insensitive) and value coercion (numeric strings ok, booleans/""/non-finite throw) | `DateObject::from_pairs(&[(&str, f64)])` | Typed builders need no normalization; the dynamic path normalizes names. Strings and booleans cannot be passed; `quarter` is rejected instead of ignored (quirk 2) |
| L028 | F | `fromObject` conflict errors (week + gregorian/ordinal; ordinal + month/day; ISO-week + locale-week) → ConflictingSpecificationError | `Error::ConflictingSpecification` | Returned, not thrown, with Luxon's three messages |
| L029 | F | `DateTime.fromISO(text, opts)` (grammar §5.5) | `DateTime::from_iso`, `from_iso_with`, `FromStr` |  |
| L030 | F | `DateTime.fromRFC2822(text, opts)` (grammar §5.7) | `DateTime::from_rfc2822`, `from_rfc2822_with` |  |
| L031 | F | `DateTime.fromHTTP(text, opts)` RFC 1123 / RFC 850 / asctime (§5.8) | `DateTime::from_http`, `from_http_with` |  |
| L032 | F | `DateTime.fromSQL(text, opts)` (§5.9) | `DateTime::from_sql`, `from_sql_with` |  |
| L033 | F | `DateTime.fromFormat(text, fmt, opts)` (token parser §5.3); throws if text or fmt missing | `DateTime::from_format`, `from_format_with` |  |
| L034 | N | `DateTime.fromString` deprecated alias of fromFormat |  | Deprecated alias of `fromFormat`; use `from_format` |
| L035 | F | `DateTime.fromFormatExplain(text, fmt, opts)` → debug object `{input, tokens, regex, rawMatches, matches, result, zone, specificOffset, invalidReason}` | `DateTime::from_format_explain -> Explain` | `regex` is a description string (`pattern`); `invalidReason` is `error` |
| L036 | N | `DateTime.fromStringExplain` deprecated alias |  | Deprecated alias of `fromFormatExplain`; use `from_format_explain` |
| L037 | F | `DateTime.buildFormatParser(fmt, opts)` → reusable TokenParser (`locale`, `format`, `tokens`, `units`, `isValid`, `invalidReason`) | `TokenParser::new(fmt, &LocaleOptions)`, `format()`, `locale()`, `tokens()`, `pattern()` | A format that cannot be used is an `Err` instead of `isValid`/`invalidReason` |
| L038 | F | `DateTime.fromFormatParser(text, parser, opts)` (throws if locale differs from parser's) | `DateTime::from_format_parser(text, &parser, &opts)` |  |
| L039 | V | `DateTime.invalid(reason, explanation?)` → invalid DT (throws if no reason; throws InvalidDateTimeError if throwOnInvalid) | `Error::custom(reason, explanation)` | There is no invalid `DateTime`; the caller returns `Err(Error::custom(..))` |
| L040 | F | Parse option `zone` (interpretation zone when string has no offset AND target zone) | `DateTimeOptions::zone` |  |
| L041 | F | Parse option `setZone` (keep the zone/offset found in the string) | `DateTimeOptions::set_zone(true)` |  |
| L042 | F | Parse/creation options `locale`, `numberingSystem`, `outputCalendar`, `weekSettings` set on the result | `DateTimeOptions::{locale, numbering_system, output_calendar, week_settings}` |  |
| L043 | F | `fromFormat`/`fromSQL` default to `en-US` locale when none specified (and no Settings.defaultLocale) | `from_format`, `from_sql` | There is no host locale: `en-US` unless a default locale is set |
| L044 | A | `DateTime.isDateTime(o)` brand check | the type `DateTime` | A static type needs no brand check |
| L045 | F | `DateTime.min(...dts)` (throws if any arg not a DateTime; empty → undefined/None) | `DateTime::min(&[DateTime]) -> Option<&DateTime>` |  |
| L046 | F | `DateTime.max(...dts)` | `DateTime::max(&[DateTime]) -> Option<&DateTime>` |  |
| L047 | D | `DateTime.parseFormatForOpts(formatOpts, localeOpts)` → token string equivalent of Intl options (e.g. `"M/d/yyyyy"`) | `DateTime::parse_format_for_opts(FormatOptions, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L048 | D | `DateTime.expandFormat(fmt, localeOpts)` → expands macro tokens to token string (e.g. `"D t"` → `"M/d/yyyyy h:m a"`) | `DateTime::expand_format(fmt, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L049 | A | `DateTime.resetCache()` (zone-offset guess cache) | `DateTime::reset_cache()` | Clears the zone caches; there is no offset-guess cache to clear |
| L050 | F | `DATE_SHORT` {year:numeric, month:numeric, day:numeric} | `FormatOptions::DATE_SHORT` |  |
| L051 | F | `DATE_MED` {year:numeric, month:short, day:numeric} | `FormatOptions::DATE_MED` |  |
| L052 | F | `DATE_MED_WITH_WEEKDAY` {+weekday:short} | `FormatOptions::DATE_MED_WITH_WEEKDAY` |  |
| L053 | F | `DATE_FULL` {year:numeric, month:long, day:numeric} | `FormatOptions::DATE_FULL` |  |
| L054 | F | `DATE_HUGE` {+weekday:long} | `FormatOptions::DATE_HUGE` |  |
| L055 | F | `TIME_SIMPLE` {hour:numeric, minute:numeric} | `FormatOptions::TIME_SIMPLE` |  |
| L056 | F | `TIME_WITH_SECONDS` {hour, minute, second: numeric} | `FormatOptions::TIME_WITH_SECONDS` |  |
| L057 | F | `TIME_WITH_SHORT_OFFSET` {+timeZoneName:short} | `FormatOptions::TIME_WITH_SHORT_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L058 | F | `TIME_WITH_LONG_OFFSET` {+timeZoneName:long} | `FormatOptions::TIME_WITH_LONG_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L059 | F | `TIME_24_SIMPLE` {hour, minute, hourCycle:h23} | `FormatOptions::TIME_24_SIMPLE` |  |
| L060 | F | `TIME_24_WITH_SECONDS` | `FormatOptions::TIME_24_WITH_SECONDS` |  |
| L061 | F | `TIME_24_WITH_SHORT_OFFSET` | `FormatOptions::TIME_24_WITH_SHORT_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L062 | F | `TIME_24_WITH_LONG_OFFSET` | `FormatOptions::TIME_24_WITH_LONG_OFFSET` | The constant is exact. The printed zone name follows L103/L104 |
| L063 | F | `DATETIME_SHORT` | `FormatOptions::DATETIME_SHORT` |  |
| L064 | F | `DATETIME_SHORT_WITH_SECONDS` | `FormatOptions::DATETIME_SHORT_WITH_SECONDS` |  |
| L065 | F | `DATETIME_MED` | `FormatOptions::DATETIME_MED` |  |
| L066 | F | `DATETIME_MED_WITH_SECONDS` | `FormatOptions::DATETIME_MED_WITH_SECONDS` |  |
| L067 | F | `DATETIME_MED_WITH_WEEKDAY` | `FormatOptions::DATETIME_MED_WITH_WEEKDAY` |  |
| L068 | F | `DATETIME_FULL` | `FormatOptions::DATETIME_FULL` | The constant is exact. The printed zone name follows L103/L104 |
| L069 | F | `DATETIME_FULL_WITH_SECONDS` | `FormatOptions::DATETIME_FULL_WITH_SECONDS` | The constant is exact. The printed zone name follows L103/L104 |
| L070 | F | `DATETIME_HUGE` | `FormatOptions::DATETIME_HUGE` | The constant is exact. The printed zone name follows L103/L104 |
| L071 | F | `DATETIME_HUGE_WITH_SECONDS` | `FormatOptions::DATETIME_HUGE_WITH_SECONDS` | The constant is exact. The printed zone name follows L103/L104 |
| L072 | F | `get(unit)` generic accessor (returns property by exact name; unknown → undefined) | `DateTime::get(DateField) -> i64`, `DateField: FromStr` | Typed field; an unknown name fails to parse instead of giving `undefined` |
| L073 | V | `isValid` | `Result::is_ok()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L074 | V | `invalidReason` | `Error::reason()`, `Error::kind()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L075 | V | `invalidExplanation` | `Error::explanation()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L076 | F | `locale` (null if invalid) | `DateTime::locale()` |  |
| L077 | F | `numberingSystem` (null if invalid) | `DateTime::numbering_system() -> Option<NumberingSystem>` |  |
| L078 | F | `outputCalendar` (null if invalid) | `DateTime::output_calendar() -> Option<Calendar>` |  |
| L079 | F | `zone` (Zone object, also on invalid DTs) | `DateTime::zone() -> &TimeZone` |  |
| L080 | F | `zoneName` (null if invalid) | `DateTime::zone_name()` |  |
| L081 | F | `wasHole` | `DateTime::was_hole()` |  |
| L082 | F | `year` | `DateTime::year()` |  |
| L083 | F | `quarter` (ceil(month/3)) | `DateTime::quarter()` |  |
| L084 | F | `month` (1-12) | `DateTime::month()` |  |
| L085 | F | `day` | `DateTime::day()` |  |
| L086 | F | `hour` | `DateTime::hour()` |  |
| L087 | F | `minute` | `DateTime::minute()` |  |
| L088 | F | `second` | `DateTime::second()` |  |
| L089 | F | `millisecond` | `DateTime::millisecond()` |  |
| L090 | F | `weekYear` (ISO) | `DateTime::week_year()` |  |
| L091 | F | `weekNumber` (ISO) | `DateTime::week_number()` |  |
| L092 | F | `weekday` (ISO, 1=Mon..7=Sun) | `DateTime::weekday()` |  |
| L093 | F | `isWeekend` (locale weekend days) | `DateTime::is_weekend()` |  |
| L094 | F | `localWeekday` (1..7 relative to locale first day) | `DateTime::local_weekday()` |  |
| L095 | F | `localWeekNumber` | `DateTime::local_week_number()` |  |
| L096 | F | `localWeekYear` | `DateTime::local_week_year()` |  |
| L097 | F | `ordinal` (day of year) | `DateTime::ordinal()` |  |
| L098 | D | `monthShort` (localized) | `DateTime::month_short()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L099 | D | `monthLong` | `DateTime::month_long()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L100 | D | `weekdayShort` | `DateTime::weekday_short()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L101 | D | `weekdayLong` | `DateTime::weekday_long()` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L102 | F | `offset` (minutes) | `DateTime::offset() -> i32`, `offset_seconds()` | Whole minutes; `offset_seconds()` is exact where Luxon has a fractional minute (LMT) |
| L103 | P | `offsetNameShort` (e.g. "EDT"; Intl) | `DateTime::offset_name_short()` | Short names are the tz database abbreviations (`EDT`, `CEST`, `JST`). ICU prints `GMT+2` for most zones outside North America in en-US, and localized forms elsewhere |
| L104 | P | `offsetNameLong` (e.g. "Eastern Daylight Time"; Intl) | `DateTime::offset_name_long()` | English long names from a built-in table keyed by zone and DST flag, `GMT+01:00` otherwise; not localized, and wrong for zones that changed their rules (Europe/Istanbul in 2014) |
| L105 | F | `isOffsetFixed` (zone.isUniversal) | `DateTime::is_offset_fixed()` |  |
| L106 | F | `isInDST` | `DateTime::is_in_dst()` |  |
| L107 | F | `getPossibleOffsets()` → 1 or 2 DateTimes for ambiguous wall time | `DateTime::get_possible_offsets() -> Vec<DateTime>` |  |
| L108 | F | `isInLeapYear` | `DateTime::is_in_leap_year()` |  |
| L109 | F | `daysInMonth` | `DateTime::days_in_month()` |  |
| L110 | F | `daysInYear` | `DateTime::days_in_year()` |  |
| L111 | F | `weeksInWeekYear` (52/53) | `DateTime::weeks_in_week_year()` |  |
| L112 | F | `weeksInLocalWeekYear` | `DateTime::weeks_in_local_week_year()` |  |
| L113 | F | `resolvedLocaleOptions(opts)` → {locale, numberingSystem, outputCalendar} | `DateTime::resolved_locale_options()` | No options argument; `reconfigure(..)` first gives the same answer |
| L114 | V | Invalid DT getters return NaN (numbers) / null (strings, config) / false (booleans) | `Result<DateTime>` | Not representable: there is no invalid value to read NaN or null from; the `Err` carries the reason |
| L115 | F | `toUTC(offset = 0, opts)` → setZone(FixedOffsetZone(offset), opts) | `DateTime::to_utc()`, `to_utc_offset(minutes)`, `to_utc_keep_local(minutes)` |  |
| L116 | F | `toLocal()` → setZone(Settings.defaultZone) | `DateTime::to_local()` |  |
| L117 | F | `setZone(zone)` keep instant | `DateTime::set_zone(impl ToZone)`, `to_zone(&TimeZone)` |  |
| L118 | F | `setZone(zone, {keepLocalTime: true})` keep wall time | `DateTime::set_zone_keep_local(impl ToZone)` |  |
| L119 | F | `setZone(zone, {keepCalendarTime: true})` alias of keepLocalTime | `DateTime::set_zone_keep_local(impl ToZone)` | One method serves both option names |
| L120 | F | `setZone` invalid zone → invalid DT "unsupported zone"; same zone → returns same object | `DateTime::set_zone` (`Error::UnsupportedZone`) | The same zone gives an equal value, not the same object |
| L121 | F | `reconfigure({locale, numberingSystem, outputCalendar, weekSettings})` | `DateTime::reconfigure(&LocaleOptions)` |  |
| L122 | F | `setLocale(locale)` | `DateTime::set_locale(tag)` |  |
| L123 | F | `set(values)` Gregorian units (with day clamping when day not given) | `DateTime::set(DateObject)` |  |
| L124 | F | `set` ISO week units (weekYear, weekNumber, weekday) | `DateTime::set(DateObject)` with week fields |  |
| L125 | F | `set` ordinal | `DateTime::set(DateObject)` with `ordinal` |  |
| L126 | F | `set` locale week units (localWeekYear, localWeekNumber, localWeekday) | `DateTime::set(DateObject)` with locale week fields |  |
| L127 | F | `set` overflow semantics (no validation; out-of-range values roll over) | `DateTime::set` (rolls over), `set_checked` (validates) | `set_checked` is an extension |
| L128 | F | `plus(DurationLike)` (Duration / object / number of ms) | `DateTime::plus(impl IntoDuration)`, `+` |  |
| L129 | F | `minus(DurationLike)` | `DateTime::minus(impl IntoDuration)`, `-` |  |
| L130 | F | `plus` calendar math for years/quarters/months/weeks/days (wall-clock preserving, DST-aware) | `DateTime::plus` |  |
| L131 | F | `plus` time math for hours/minutes/seconds/ms (exact ms) | `DateTime::plus` |  |
| L132 | F | `plus` month-end clamping | `DateTime::plus` |  |
| L133 | F | `plus` fractional units (fractions of calendar units converted to ms via casual matrix) | `DateTime::plus` with fractional `DurationObject` values |  |
| L134 | F | `startOf(unit)` for year, quarter, month, week, day, hour, minute, second, millisecond | `DateTime::start_of(Unit)` |  |
| L135 | F | `startOf(unit, {useLocaleWeeks})` | `DateTime::start_of_with(Unit, StartOfOptions { use_locale_weeks })` |  |
| L136 | F | `endOf(unit, opts)` (last millisecond) | `DateTime::end_of(Unit)`, `end_of_with` |  |
| L137 | F | `toFormat(fmt, opts)` token formatting (§5.2) | `DateTime::to_format(fmt)`, `to_format_with(fmt, &FormatOverrides)` | Macro tokens use the locale of the value, never a host locale (quirk 16) |
| L138 | F | `toFormat` quote escaping, `''` literal quote | `DateTime::to_format` |  |
| L139 | P | `toLocaleString(formatOpts = DATE_SHORT, opts)` Intl formatting incl. raw Intl options (`timeZone`, `hourCycle`, `hour12`, `weekday`, `era`, …) | `DateTime::to_locale_string(FormatOptions)`, `to_locale_string_with` | The 22 presets and common bags match. Other field combinations use a best-fit pattern, not CLDR's skeleton matching (`{weekday, hour, minute}` prints `Wednesday, 13:07`, Luxon `Wednesday 13:07`). No `timeZone` option. A plain space before AM/PM where ICU 72+ prints U+202F in UTC and fixed zones |
| L140 | D | `toLocaleParts(opts)` → [{type, value}] | `DateTime::to_locale_parts(FormatOptions) -> Vec<FormatPart>` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. The literal before AM/PM is a plain space (ICU: U+202F) |
| L141 | F | `toISO(opts)` | `DateTime::to_iso()`, `to_iso_with(&IsoOptions)` |  |
| L142 | F | `toISO` option `format: "basic" / "extended"` | `IsoOptions::format(IsoFormat)` |  |
| L143 | F | `toISO` option `suppressSeconds` | `IsoOptions::suppress_seconds` |  |
| L144 | F | `toISO` option `suppressMilliseconds` | `IsoOptions::suppress_milliseconds` |  |
| L145 | F | `toISO` option `includeOffset` | `IsoOptions::include_offset` |  |
| L146 | F | `toISO` option `extendedZone` (`[Zone/Name]` suffix) | `IsoOptions::extended_zone` | A fixed offset that is not a whole hour prints `[+05:30]`; Luxon prints the invented `[Etc/GMT-5:30]` (quirk 24) |
| L147 | F | `toISO` option `precision` (year…millisecond) | `IsoOptions::precision(DateField)` | A field that is not year … millisecond is an `Err`; Luxon prints a broken string |
| L148 | F | `toISO` extended-year output (`+010000`, `-000001`) | `DateTime::to_iso()` |  |
| L149 | F | `toISODate({format, precision})` | `DateTime::to_iso_date()`, `to_iso_date_with` |  |
| L150 | F | `toISOWeekDate()` ("kkkk-'W'WW-c") | `DateTime::to_iso_week_date()` |  |
| L151 | F | `toISOTime({suppressMilliseconds, suppressSeconds, includeOffset, includePrefix, extendedZone, format, precision})` | `DateTime::to_iso_time()`, `to_iso_time_with(&IsoOptions)` |  |
| L152 | F | `toRFC2822()` | `DateTime::to_rfc2822()` |  |
| L153 | F | `toHTTP()` | `DateTime::to_http()` |  |
| L154 | F | `toSQLDate()` | `DateTime::to_sql_date()` |  |
| L155 | F | `toSQLTime({includeOffset, includeZone, includeOffsetSpace})` | `DateTime::to_sql_time()`, `to_sql_time_with(SqlOptions)` |  |
| L156 | F | `toSQL(opts)` | `DateTime::to_sql()`, `to_sql_with(SqlOptions)` |  |
| L157 | F | `toString()` (= toISO or "Invalid DateTime") | `impl Display for DateTime` | There is no "Invalid DateTime" text |
| L158 | F | `inspect` representation `DateTime { ts: <iso>, zone: <name>, locale: <loc> }` / `DateTime { Invalid, reason: <r> }` | `impl Debug for DateTime` |  |
| L159 | A | `valueOf()` (= toMillis; enables `<`/`>` comparisons) | `impl Ord for DateTime`, `to_millis()` | Comparison operators come from `Ord` |
| L160 | F | `toMillis()` | `DateTime::to_millis() -> i64` |  |
| L161 | F | `toSeconds()` (fractional) | `DateTime::to_seconds() -> f64` |  |
| L162 | F | `toUnixInteger()` (floor) | `DateTime::to_unix_integer() -> i64` |  |
| L163 | F | `toJSON()` (= toISO) | `DateTime::to_json()` |  |
| L164 | A | `toBSON()` (= JS Date) | `TryFrom<&DateTime> for SystemTime` | `SystemTime` stands in for the JS `Date` |
| L165 | F | `toObject({includeConfig})` | `DateTime::to_object() -> DateObject` | `includeConfig` is the three getters `locale()`, `numbering_system()`, `output_calendar()` |
| L166 | A | `toJSDate()` | `DateTime::to_system_time()` | `SystemTime` stands in for the JS `Date` |
| L167 | D | `toRelative({base, style, unit, round, rounding, padding, locale, numberingSystem})` | `DateTime::to_relative()`, `to_relative_with(&RelativeOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Milliseconds are not a relative unit (Luxon prints them by accident) |
| L168 | F | `toRelative` option `rounding` ("trunc" default, "expand", "round", "floor", "ceil") | `RelativeOptions::rounding(Rounding)` |  |
| L169 | D | `toRelativeCalendar({base, locale, unit, numberingSystem})` | `DateTime::to_relative_calendar()`, `to_relative_calendar_with` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Outside English, the words for 0 and ±1 ("today", "next month") exist for years to days only |
| L170 | F | `diff(other, unit/units = "milliseconds", {conversionAccuracy})` → Duration | `DateTime::diff(&other, units)`, `diff_millis`, `diff_with(.., &DiffOptions)` |  |
| L171 | F | `diffNow(unit, opts)` | `DateTime::diff_now(units)` |  |
| L172 | F | `until(other)` → Interval (invalid DT returns itself) | `DateTime::until(&other) -> Result<Interval>` |  |
| L173 | F | `hasSame(other, unit, {useLocaleWeeks})` | `DateTime::has_same(&other, Unit)`, `has_same_with` |  |
| L174 | F | `equals(other)` (same ms + same zone + same locale/numbering/calendar, both valid) | `DateTime::equals(&other)` |  |
| L175 | F | ordering via `valueOf` (Rust: `Ord`/`PartialOrd` on ts) | `impl Ord`, `PartialOrd`, `Eq`, `Hash` for `DateTime` |  |
| L176 | F | `Duration.fromMillis(count, opts)` | `Duration::from_millis(i64)` |  |
| L177 | F | `Duration.fromObject(obj, opts)` (units years, quarters, months, weeks, days, hours, minutes, seconds, milliseconds; singular accepted; throws on non-object) | `Duration::from_object(DurationObject)`, `DurationObject::from_pairs`, `Duration::from_hours(..)` … |  |
| L178 | F | Duration creation option `locale` | `DurationOptions::locale` |  |
| L179 | F | Duration creation option `numberingSystem` | `DurationOptions::numbering_system` |  |
| L180 | F | Duration creation option `conversionAccuracy` ("casual" / "longterm") | `DurationOptions::conversion_accuracy` |  |
| L181 | F | Duration creation option `matrix` (custom conversion matrix) | `DurationOptions::matrix(ConversionMatrix::custom(base, &overrides))` | A matrix is a base table plus overrides and is checked for consistency |
| L182 | F | `Duration.fromDurationLike(x)` (number → ms, Duration → itself, object → fromObject, else throw) | `trait IntoDuration` (`Duration`, `DurationObject`, `i64`, `std::time::Duration`) |  |
| L183 | F | `Duration.fromISO(text, opts)` (§5.10) | `Duration::from_iso`, `from_iso_with`, `FromStr` |  |
| L184 | F | `Duration.fromISOTime(text, opts)` | `Duration::from_iso_time`, `from_iso_time_with` |  |
| L185 | V | `Duration.invalid(reason, explanation)` | `Error::custom(reason, explanation)` | There is no invalid `Duration`; the caller returns `Err(Error::custom(..))` |
| L186 | F | `Duration.normalizeUnit(unit)` (throws InvalidUnitError) | `impl FromStr for Unit`, `Unit::plural()`, `Unit::singular()` |  |
| L187 | A | `Duration.isDuration(o)` | the type `Duration` | A static type needs no brand check |
| L188 | F | `locale` | `Duration::locale()` |  |
| L189 | F | `numberingSystem` | `Duration::numbering_system()` |  |
| L190 | F | `conversionAccuracy` (public field) | `Duration::conversion_accuracy()` |  |
| L191 | F | `years` | `Duration::years() -> f64` |  |
| L192 | F | `quarters` | `Duration::quarters() -> f64` |  |
| L193 | F | `months` | `Duration::months() -> f64` |  |
| L194 | F | `weeks` | `Duration::weeks() -> f64` |  |
| L195 | F | `days` | `Duration::days() -> f64` |  |
| L196 | F | `hours` | `Duration::hours() -> f64` |  |
| L197 | F | `minutes` | `Duration::minutes() -> f64` |  |
| L198 | F | `seconds` | `Duration::seconds() -> f64` |  |
| L199 | F | `milliseconds` | `Duration::milliseconds() -> f64` |  |
| L200 | V | `isValid` | `Result::is_ok()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L201 | V | `invalidReason` | `Error::reason()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L202 | V | `invalidExplanation` | `Error::explanation()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L203 | F | `get(unit)` (normalized unit; missing → 0) | `Duration::get(Unit) -> f64`, `has(Unit)` |  |
| L204 | F | `set(values)` (merge) | `Duration::set(DurationObject)` |  |
| L205 | F | `reconfigure({locale, numberingSystem, conversionAccuracy, matrix})` | `Duration::reconfigure(&DurationOptions)` | A new accuracy also switches the matrix; Luxon keeps the old matrix (quirk 6) |
| L206 | F | `plus(DurationLike)` (per-unit addition, union of keys) | `Duration::plus(impl IntoDuration)`, `+` |  |
| L207 | F | `minus(DurationLike)` | `Duration::minus(impl IntoDuration)`, `-` |  |
| L208 | F | `negate()` (0 stays 0) | `Duration::negate()`, unary `-` |  |
| L209 | F | `mapUnits(fn(value, unit))` | `Duration::map_units(FnMut(f64, Unit) -> f64)` |  |
| L210 | F | `as(unit)` (shiftTo(unit).get(unit)) | `Duration::as_unit(Unit) -> f64` |  |
| L211 | F | `shiftTo(...units)` (4-pass algorithm §4.4) | `Duration::shift_to(units)` |  |
| L212 | F | `shiftToAll()` (years, months, weeks, days, hours, minutes, seconds, milliseconds — no quarters) | `Duration::shift_to_all()` |  |
| L213 | F | `normalize()` (= shiftTo(current units)) | `Duration::normalize()` |  |
| L214 | F | `rescale()` (shiftToAll then drop zeros) | `Duration::rescale()` |  |
| L215 | F | `removeZeros()` | `Duration::remove_zeros()` |  |
| L216 | F | `toObject()` | `Duration::to_object() -> DurationObject` |  |
| L217 | F | `toISO()` | `Duration::to_iso()` | Huge values print in plain decimal, never `1e+21` (quirk 8) |
| L218 | F | `toISOTime({suppressMilliseconds, suppressSeconds, includePrefix, format})` (null if <0 or ≥24h) | `Duration::to_iso_time()`, `to_iso_time_with(&IsoOptions) -> Option<String>` |  |
| L219 | F | `toJSON()` / `toString()` (= toISO) | `Duration::to_json()`, `impl Display` |  |
| L220 | F | `toMillis()` / `valueOf()` | `Duration::to_millis() -> f64`, `TryFrom<&Duration> for std::time::Duration` |  |
| L221 | F | `toFormat(fmt, {floor, round, signMode})` (§5.4) | `Duration::to_format(fmt)`, `to_format_with(fmt, DurationFormatOptions { floor, sign_mode })` | `round: false` is `floor: false` |
| L222 | F | `toFormat` option `signMode` ("negative" default, "all", "negativeLargestOnly") | `DurationFormatOptions::sign_mode` (`SignMode`) |  |
| L223 | D | `toHuman({listStyle, showZeros, unitDisplay, …Intl.NumberFormat opts})` | `Duration::to_human()`, `to_human_with(&HumanOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Of the number-format options only `maximum_fraction_digits` is offered |
| L224 | F | `equals(other)` | `Duration::equals(&other)` | `PartialEq` is looser: it compares the values only |
| L225 | F | inspect representation `Duration { values: {...} }` | `impl Debug for Duration` |  |
| L226 | F | casual conversion matrix | `ConversionAccuracy::Casual`, `ConversionMatrix` |  |
| L227 | F | longterm conversion matrix | `ConversionAccuracy::Longterm`, `ConversionMatrix` |  |
| L228 | F | `Interval.fromDateTimes(start, end)` (accepts DateTime / JS Date / object); end<start → invalid "end before start" | `Interval::from_date_times(&start, &end)` | Takes `DateTime`s only |
| L229 | F | `Interval.after(start, DurationLike)` | `Interval::after(&start, impl IntoDuration)` |  |
| L230 | F | `Interval.before(end, DurationLike)` | `Interval::before(&end, impl IntoDuration)` |  |
| L231 | F | `Interval.fromISO(text, opts)` `<start>/<end>` (incl. abbreviated end forms) | `Interval::from_iso`, `from_iso_with`, `FromStr` |  |
| L232 | F | `Interval.fromISO` `<start>/<duration>` | `Interval::from_iso` |  |
| L233 | F | `Interval.fromISO` `<duration>/<end>` | `Interval::from_iso` |  |
| L234 | V | `Interval.invalid(reason, explanation)` | `Error::custom(reason, explanation)` | There is no invalid `Interval`; the caller returns `Err(Error::custom(..))` |
| L235 | A | `Interval.isInterval(o)` | the type `Interval` | A static type needs no brand check |
| L236 | F | `Interval.merge(intervals)` | `Interval::merge(&[Interval]) -> Vec<Interval>` | Does not sort the caller's slice (quirk 12) |
| L237 | F | `Interval.xor(intervals)` | `Interval::xor(&[Interval]) -> Vec<Interval>` |  |
| L238 | F | `start` | `Interval::start()` |  |
| L239 | F | `end` | `Interval::end()` |  |
| L240 | F | `lastDateTime` (end − 1 ms) | `Interval::last_date_time()` |  |
| L241 | V | `isValid` | `Result::is_ok()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L242 | V | `invalidReason` | `Error::reason()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L243 | V | `invalidExplanation` | `Error::explanation()` | An invalid value is an `Err`; the reason and explanation strings are Luxon's |
| L244 | F | `length(unit = "milliseconds")` | `Interval::length(Unit) -> Result<f64>`, `length_millis()` |  |
| L245 | F | `count(unit = "milliseconds", {useLocaleWeeks})` | `Interval::count(Unit)`, `count_with(Unit, StartOfOptions)` |  |
| L246 | F | `hasSame(unit)` | `Interval::has_same(Unit)` |  |
| L247 | F | `isEmpty()` | `Interval::is_empty()` |  |
| L248 | F | `isAfter(dt)` | `Interval::is_after(&dt)` |  |
| L249 | F | `isBefore(dt)` | `Interval::is_before(&dt)` |  |
| L250 | F | `contains(dt)` | `Interval::contains(&dt)` |  |
| L251 | F | `set({start, end})` | `Interval::set(Option<&DateTime>, Option<&DateTime>)` |  |
| L252 | F | `splitAt(...dts)` | `Interval::split_at(&[DateTime])` |  |
| L253 | F | `splitBy(DurationLike)` | `Interval::split_by(impl IntoDuration) -> Result<SplitBy>` | A lazy iterator; a step that never advances is an `Err` (Luxon loops forever) |
| L254 | F | `divideEqually(n)` | `Interval::divide_equally(n) -> Result<SplitBy>` |  |
| L255 | F | `overlaps(other)` | `Interval::overlaps(&other)` |  |
| L256 | F | `abutsStart(other)` | `Interval::abuts_start(&other)` |  |
| L257 | F | `abutsEnd(other)` | `Interval::abuts_end(&other)` |  |
| L258 | F | `engulfs(other)` | `Interval::engulfs(&other)` |  |
| L259 | F | `equals(other)` | `Interval::equals(&other)` |  |
| L260 | F | `intersection(other)` (null when empty) | `Interval::intersection(&other) -> Option<Interval>` |  |
| L261 | F | `union(other)` | `Interval::union(&other)` |  |
| L262 | F | `difference(...others)` | `Interval::difference(&[Interval])` |  |
| L263 | F | `toString()` "[s – e)" | `impl Display for Interval` |  |
| L264 | F | inspect representation | `impl Debug for Interval` |  |
| L265 | P | `toLocaleString(formatOpts, opts)` (Intl formatRange) | `Interval::to_locale_string(FormatOptions)` | Time ranges, same-day collapsing and ranges across years match ICU. Date ranges inside one year are not collapsed (`Nov 7, 2022 – Nov 9, 2022`, ICU `Nov 7 – 9, 2022`). No locale overrides argument |
| L266 | F | `toISO(opts)` | `Interval::to_iso()`, `to_iso_with(&IsoOptions)` |  |
| L267 | F | `toISODate()` | `Interval::to_iso_date()` |  |
| L268 | F | `toISOTime(opts)` | `Interval::to_iso_time()`, `to_iso_time_with` |  |
| L269 | F | `toFormat(fmt, {separator = " – "})` | `Interval::to_format(fmt)`, `to_format_with(fmt, separator)` |  |
| L270 | F | `toDuration(unit/units, opts)` | `Interval::to_duration(units)` |  |
| L271 | F | `mapEndpoints(fn)` | `Interval::map_endpoints(FnMut(&DateTime) -> Result<DateTime>)` |  |
| L272 | F | Zone interface: `type` | `Zone::kind() -> ZoneKind`, `ZoneKind::as_str()` |  |
| L273 | F | Zone interface: `name` | `Zone::name()` |  |
| L274 | F | Zone interface: `ianaName` (defaults to name) | `Zone::iana_name()` |  |
| L275 | F | Zone interface: `isUniversal` | `Zone::is_universal()` |  |
| L276 | P | Zone interface: `offsetName(ts, {format: "short" / "long", locale})` | `Zone::offset_name(ts, OffsetNameFormat, &Locale)` | Short names are the tz database abbreviations (`EDT`, `CEST`, `JST`). ICU prints `GMT+2` for most zones outside North America in en-US, and localized forms elsewhere. English long names from a built-in table keyed by zone and DST flag, `GMT+01:00` otherwise; not localized, and wrong for zones that changed their rules (Europe/Istanbul in 2014) |
| L277 | F | Zone interface: `formatOffset(ts, "narrow" / "short" / "techie")` | `Zone::format_offset(ts, OffsetStyle)` |  |
| L278 | F | Zone interface: `offset(ts)` (minutes) | `Zone::offset(ts) -> f64`, `Zone::offset_seconds(ts) -> i32` |  |
| L279 | F | Zone interface: `equals(other)` | `Zone::equals(&dyn Zone)` |  |
| L280 | F | Zone interface: `isValid` | `Zone::is_valid()` | Always `true`: an unusable zone cannot be built |
| L281 | A | Custom user zones accepted anywhere a zone is (duck-typed: object with `offset` function) | `impl Zone for T`, `TimeZone::custom(Arc<dyn Zone>)` | A trait implementation instead of duck typing |
| L282 | F | `IANAZone.create(name)` (cached; case-normalized name) | `IanaZone::create(name) -> Result<IanaZone>` |  |
| L283 | F | `IANAZone.isValidZone(name)` | `IanaZone::is_valid_zone(name)` |  |
| L284 | N | `IANAZone.isValidSpecifier(name)` (deprecated alias) |  | Deprecated alias of `isValidZone`; use `IanaZone::is_valid_zone` |
| L285 | F | `IANAZone.normalizeZone(name)` → canonical-cased name or null | `IanaZone::normalize_zone(name) -> Option<String>` |  |
| L286 | F | `IANAZone.resetCache()` | `IanaZone::reset_cache()` |  |
| L287 | F | IANAZone `type` "iana", `isUniversal` false, offsetName via Intl, `equals` by type+name | `impl Zone for IanaZone` | Offset names follow L276. `equals` also compares the zone data, so two zones with one name and different rules are different |
| L288 | F | `FixedOffsetZone.utcInstance` | `FixedOffsetZone::UTC`, `TimeZone::UTC` |  |
| L289 | F | `FixedOffsetZone.instance(offsetMinutes)` | `FixedOffsetZone::instance(minutes) -> Result<FixedOffsetZone>` |  |
| L290 | F | `FixedOffsetZone.parseSpecifier("UTC±H[:MM]")` | `FixedOffsetZone::parse_specifier(text) -> Option<FixedOffsetZone>` |  |
| L291 | F | FixedOffsetZone `name` ("UTC", "UTC+5:30"), `ianaName` ("Etc/UTC", "Etc/GMT-3"), offsetName = name, `isUniversal` true, `isValid` iff integer offset | `impl Zone for FixedOffsetZone` | `iana_name()` of an offset that is not a whole hour is `+05:30`; Luxon invents `Etc/GMT-5:30` (quirk 24) |
| L292 | P | `SystemZone.instance` (type "system", name = host IANA zone, offset from host) | `SystemZone::instance()`, `SystemZone::detection()` | Linux, macOS and BSD read `TZ`, `/etc/localtime` or `/etc/timezone`. Windows without `TZ` reports UTC |
| L293 | V | `InvalidZone` (type "invalid", offset NaN, isValid false, equals always false, formatOffset "", offsetName null) | `Error::UnsupportedZone` | There is no invalid zone object; an unknown zone is an `Err` with Luxon's reason and explanation |
| L294 | F | Zone specifier parsing (`normalizeZone`): null/undefined→default, Zone→itself, "default", "local"/"system", "utc"/"gmt", "utc±h[:mm]", IANA names, numbers (minutes), duck-typed objects, else InvalidZone | `TimeZone::parse`, `FromStr`, `trait ToZone` (`&str`, `i32`, zone types) | `null` is an absent option |
| L295 | F | `Settings.now` get/set (clock function) | `Settings::now()`, `set_now`, `reset_now`, `SettingsOverride::{now, clock}` | Process-wide setters plus thread-scoped overrides (`Settings::scoped`) |
| L296 | F | `Settings.defaultZone` get (Zone) / set (string/Zone; "system" resets) | `Settings::default_zone()`, `set_default_zone`, `SettingsOverride::zone` |  |
| L297 | F | `Settings.defaultLocale` get/set | `Settings::default_locale()`, `set_default_locale`, `SettingsOverride::locale` |  |
| L298 | F | `Settings.defaultNumberingSystem` get/set | `Settings::default_numbering_system()`, `set_default_numbering_system` |  |
| L299 | F | `Settings.defaultOutputCalendar` get/set | `Settings::default_output_calendar()`, `set_default_output_calendar` |  |
| L300 | F | `Settings.defaultWeekSettings` get/set (validated) | `Settings::default_week_settings()`, `set_default_week_settings`, `WeekSettings::new` |  |
| L301 | F | `Settings.twoDigitCutoffYear` get/set (stored mod 100; default 60) | `Settings::two_digit_cutoff_year()`, `set_two_digit_cutoff_year` |  |
| L302 | A | `Settings.throwOnInvalid` get/set | `Settings::throw_on_invalid()` (always `true`) | Always on: every invalid value is an `Err`; it cannot be switched off |
| L303 | F | `Settings.resetCaches()` | `Settings::reset_caches()` |  |
| L304 | F | `Info.hasDST(zone)` | `Info::has_dst(impl ToZone) -> Result<bool>` |  |
| L305 | F | `Info.isValidIANAZone(name)` | `Info::is_valid_iana_zone(name)` |  |
| L306 | F | `Info.normalizeZone(input)` | `Info::normalize_zone(impl ToZone) -> Result<TimeZone>` | An unknown zone is an `Err`, not an invalid zone object |
| L307 | F | `Info.getStartOfWeek({locale, locObj})` | `Info::get_start_of_week(&LocaleOptions)` |  |
| L308 | F | `Info.getMinimumDaysInFirstWeek({locale, locObj})` | `Info::get_minimum_days_in_first_week(&LocaleOptions)` |  |
| L309 | F | `Info.getWeekendWeekdays({locale, locObj})` | `Info::get_weekend_weekdays(&LocaleOptions)` |  |
| L310 | D | `Info.months(length = "long", {locale, numberingSystem, locObj, outputCalendar})` lengths numeric, 2-digit, narrow, short, long (standalone) | `Info::months(MonthWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L311 | D | `Info.monthsFormat(...)` (format/genitive forms) | `Info::months_format(MonthWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L312 | D | `Info.weekdays(length = "long", {locale, numberingSystem, locObj})` lengths narrow, short, long (standalone) | `Info::weekdays(TextWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L313 | D | `Info.weekdaysFormat(...)` | `Info::weekdays_format(TextWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L314 | D | `Info.meridiems({locale})` | `Info::meridiems(&LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L315 | D | `Info.eras(length = "short", {locale})` short/long/narrow | `Info::eras(TextWidth, &LocaleOptions)` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L316 | F | `Info.features()` → {relative, localeWeek} | `Info::features() -> Features` | Two more fields report the available zone data |
| L317 | A | `InvalidDateTimeError` ("Invalid DateTime: <reason>: <explanation>") | `Error`, `ErrorKind` (returned from every `DateTime` constructor) | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L318 | A | `InvalidIntervalError` | `Error::EndBeforeStart` and the other `Interval` errors | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L319 | A | `InvalidDurationError` | `Error` (returned from the `Duration` constructors) | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L320 | A | `ConflictingSpecificationError` | `Error::ConflictingSpecification` | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L321 | A | `InvalidUnitError` ("Invalid unit <u>") | `Error::InvalidUnit` | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L322 | A | `InvalidArgumentError` | `Error::InvalidArgument` | One `Error` enum returned in `Err`; `Display` is `<reason>: <explanation>` |
| L323 | A | `ZoneIsAbstractError` | required methods of `trait Zone` | A trait cannot be instantiated and an implementation cannot omit a required method |
| L324 | F | `S` millisecond unpadded | `DateTime::to_format` |  |
| L325 | F | `SSS` millisecond padded 3 | `DateTime::to_format` |  |
| L326 | F | `u` fractional seconds (= SSS) | `DateTime::to_format` |  |
| L327 | F | `uu` hundredths, padded 2 | `DateTime::to_format` |  |
| L328 | F | `uuu` tenths | `DateTime::to_format` |  |
| L329 | F | `s` / `ss` second | `DateTime::to_format` |  |
| L330 | F | `m` / `mm` minute | `DateTime::to_format` |  |
| L331 | F | `h` / `hh` 12-hour | `DateTime::to_format` |  |
| L332 | F | `H` / `HH` 24-hour | `DateTime::to_format` |  |
| L333 | F | `Z` narrow offset (+5, +5:30, `Z` never used in toFormat) | `DateTime::to_format` |  |
| L334 | F | `ZZ` short offset (+05:00) | `DateTime::to_format` |  |
| L335 | F | `ZZZ` techie offset (+0500) | `DateTime::to_format` |  |
| L336 | P | `ZZZZ` short offset name (EST) | `DateTime::to_format` | Short names are the tz database abbreviations (`EDT`, `CEST`, `JST`). ICU prints `GMT+2` for most zones outside North America in en-US, and localized forms elsewhere |
| L337 | P | `ZZZZZ` long offset name | `DateTime::to_format` | English long names from a built-in table keyed by zone and DST flag, `GMT+01:00` otherwise; not localized, and wrong for zones that changed their rules (Europe/Istanbul in 2014) |
| L338 | F | `z` zone name | `DateTime::to_format` |  |
| L339 | D | `a` meridiem | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L340 | F | `d` / `dd` day of month | `DateTime::to_format` |  |
| L341 | F | `c` / `E` weekday number | `DateTime::to_format` |  |
| L342 | D | `ccc` / `EEE` short weekday (standalone / format) | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L343 | D | `cccc` / `EEEE` long weekday | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L344 | D | `ccccc` / `EEEEE` narrow weekday | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L345 | F | `L` / `M` month number | `DateTime::to_format` |  |
| L346 | F | `LL` / `MM` month padded | `DateTime::to_format` |  |
| L347 | D | `LLL` / `MMM` short month name | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L348 | D | `LLLL` / `MMMM` long month name | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L349 | D | `LLLLL` / `MMMMM` narrow month name | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L350 | F | `y` year unpadded | `DateTime::to_format` |  |
| L351 | F | `yy` 2-digit year | `DateTime::to_format` |  |
| L352 | F | `yyyy` year padded 4 | `DateTime::to_format` |  |
| L353 | F | `yyyyyy` year padded 6 | `DateTime::to_format` |  |
| L354 | D | `G` / `GG` / `GGGGG` era short/long/narrow | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L355 | F | `kk` / `kkkk` ISO week year | `DateTime::to_format` |  |
| L356 | F | `W` / `WW` ISO week number | `DateTime::to_format` |  |
| L357 | F | `ii` / `iiii` local week year | `DateTime::to_format` |  |
| L358 | F | `n` / `nn` local week number | `DateTime::to_format` |  |
| L359 | F | `o` / `ooo` ordinal | `DateTime::to_format` |  |
| L360 | F | `q` / `qq` quarter | `DateTime::to_format` |  |
| L361 | F | `X` unix seconds | `DateTime::to_format` |  |
| L362 | F | `x` unix ms | `DateTime::to_format` |  |
| L363 | D | macro `D` `DD` `DDD` `DDDD` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L364 | D | macro `t` `tt` `ttt` `tttt` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L365 | D | macro `T` `TT` `TTT` `TTTT` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L366 | D | macro `f` `ff` `fff` `ffff` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L367 | D | macro `F` `FF` `FFF` `FFFF` | `DateTime::to_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text. Zone names inside `ttt`/`TTT`/`fff`/`FFF` forms follow L103/L104 |
| L368 | F | unknown token runs emitted verbatim (e.g. `yyyyy`, `Q`) | `DateTime::to_format` |  |
| L369 | F | `S`, `SSS` milliseconds (integer) | `DateTime::from_format` |  |
| L370 | F | `u`, `uu`, `uuu` fractional seconds | `DateTime::from_format` |  |
| L371 | F | `s`, `ss`, `m`, `mm`, `h`, `hh`, `H`, `HH` | `DateTime::from_format` |  |
| L372 | D | `a` meridiem (case-insensitive) with 12-hour validation | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L373 | F | `d`, `dd`, `o`, `ooo` | `DateTime::from_format` |  |
| L374 | D | `M`, `MM`, `L`, `LL` numeric month; `MMM`/`MMMM`/`LLL`/`LLLL` month names (dots optional) | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L375 | D | `E`, `c` weekday number; `EEE`/`EEEE`/`ccc`/`cccc` weekday names | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L376 | F | `y` (1-6 digits), `yy` (2-4 digits, untruncated), `yyyy` (4), `yyyyy` (4-6), `yyyyyy` (6) | `DateTime::from_format` |  |
| L377 | F | `kk` (untruncated), `kkkk` week year; `W`, `WW` week number | `DateTime::from_format` |  |
| L378 | F | `q`, `qq` quarter (sets month to first month of quarter) | `DateTime::from_format` |  |
| L379 | D | `G`, `GG` era (BC negates year) | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L380 | F | `Z`/`ZZ` offset `±H[H][:MM]`, `ZZZ` offset `±H[H][MM]` | `DateTime::from_format` |  |
| L381 | F | `z` IANA zone name | `DateTime::from_format` | Also accepts digits in zone names (`Etc/GMT+5`), which Luxon's `z` rejects (quirk 13) |
| L382 | D | macro tokens expanded via Intl (D, DD, DDD, DDDD, t, tt, T, TT, f, ff, F, FF; offset-name macros unsupported) | `DateTime::from_format` | Exact for the built-in locales (en-US, en-GB, de, es, fr, it, ja, nl, pt-BR, ru) and registered ones; other locales print en-US text |
| L383 | F | literal/quoted text (case-insensitive match) | `DateTime::from_format` |  |
| L384 | F | numbering-system digits (arab, arabext, bali, beng, deva, fullwide, gujr, hanidec, khmr, knda, laoo, limb, mlym, mong, mymr, orya, tamldec, telu, thai, tibt, latn) | `DateTime::from_format`, `DateTimeOptions::numbering_system` |  |
| L385 | F | Two-digit year cutoff (`Settings.twoDigitCutoffYear`) | `DateTime::from_format` |  |
| L386 | F | `S` milliseconds | `Duration::to_format` |  |
| L387 | F | `s` seconds | `Duration::to_format` |  |
| L388 | F | `m` minutes | `Duration::to_format` |  |
| L389 | F | `h` hours | `Duration::to_format` |  |
| L390 | F | `d` days | `Duration::to_format` |  |
| L391 | F | `w` weeks | `Duration::to_format` |  |
| L392 | F | `M` months | `Duration::to_format` |  |
| L393 | F | `y` years | `Duration::to_format` |  |
| L394 | F | repeat count = zero-padding width; quote escaping; shiftTo the used units before formatting | `Duration::to_format` |  |
| L395 | F | ISO calendar date: `YYYY`, `YYYY-MM`, `YYYYMM`, `YYYY-MM-DD`, `YYYYMMDD`, extended `±YYYYYY` | `DateTime::from_iso` |  |
| L396 | F | ISO week date: `YYYY-Www`, `YYYY-Www-D`, `YYYYWwwD` | `DateTime::from_iso` |  |
| L397 | F | ISO ordinal date: `YYYY-DDD`, `YYYYDDD` | `DateTime::from_iso` |  |
| L398 | F | ISO time: `hh`, `hh:mm`, `hhmm`, `hh:mm:ss`, `hhmmss`, fraction `.`/`,` 1-30 digits, `T`/`t` separator, time-only strings | `DateTime::from_iso` |  |
| L399 | F | ISO offset: `Z`/`z`, `±hh`, `±hh:mm`, `±hhmm` | `DateTime::from_iso` | Offset minutes are 00–59: `+05:99` is refused (Luxon reads it as +06:39). The same holds for SQL, RFC 2822 and the `Z` tokens |
| L400 | F | ISO zone extension `[Area/Location]` | `DateTime::from_iso` | Security default (RFC 9557): an offset beside the zone must be one the zone has at that time, else `offset mismatch`; `Z[Zone]` is the UTC instant. Luxon's reading (the zone wins, the offset is ignored) is `strict_offset(false)` or `Disambiguation::LuxonCompat` |
| L401 | F | ISO `24:00` end-of-day | `DateTime::from_iso` |  |
| L402 | F | RFC 2822 incl. optional weekday, 2-4 digit year, optional seconds, comments, folding whitespace, obsolete zones UT/GMT/EST/EDT/CST/CDT/MST/MDT/PST/PDT, `Z` | `DateTime::from_rfc2822` |  |
| L403 | F | HTTP RFC 1123 (`Sun, 06 Nov 1994 08:49:37 GMT`) | `DateTime::from_http` |  |
| L404 | F | HTTP RFC 850 (`Sunday, 06-Nov-94 08:49:37 GMT`) | `DateTime::from_http` |  |
| L405 | F | HTTP asctime (`Sun Nov  6 08:49:37 1994`) | `DateTime::from_http` |  |
| L406 | F | SQL date, datetime, time, with offset or IANA zone | `DateTime::from_sql` |  |
| L407 | F | ISO duration `PnYnMnWnDTnHnMnS` (fractions, per-component and global negative sign) | `Duration::from_iso` |  |
| L408 | F | ISO time-as-duration (`fromISOTime`) | `Duration::from_iso_time` |  |
| L409 | F | ISO interval end abbreviations (`2007-12-14T13:30/15:30`, `2008-02-15/03-14`, `2009-W01-1/7`, ...) | `Interval::from_iso` | Also accepts `/` inside a bracketed zone name, where Luxon splits the string (quirk 11). A second `/` is an error; Luxon ignores what follows it |
| L410 | F | DST gap (nonexistent local time) → shifted forward by gap size, `wasHole = true` | creation, `set`, `plus`; `DateTime::was_hole()` | `Disambiguation::Reject` is an extension |
| L411 | A | DST overlap (ambiguous local time) → resolution by "offset guess" (§3.2) | `Disambiguation::{Earlier, Later, Reject, LuxonCompat}` | Luxon picks the offset in force at the current time. That rule is `Disambiguation::LuxonCompat`; the default is the earlier instant, which does not depend on the clock. `set` and `plus` keep the current offset as in Luxon |
| L412 | F | Higher-units-first application order in `plus` | `DateTime::plus` |  |
| L413 | F | Month-end clamping in plus/minus and in set (when day not set) | `DateTime::plus`, `minus`, `set` |  |
| L414 | F | `diff` calendar algorithm with fractional lowest unit (§3.8) | `DateTime::diff` |  |
| L415 | F | ISO week numbering (min 4 days, Monday) and locale week numbering (firstDay, minimalDays) | `week_year()`, `week_number()`, `local_week_year()`, `local_week_number()` |  |
| L416 | F | Proleptic Gregorian calendar, year 0 exists, negative years, range ±8.64e15 ms | `DateTime` range ±8.64e15 ms | The first and last instants also format in zones away from UTC, where Luxon gives an invalid value |
| L417 | V | Validity model (invalid values propagate instead of throwing) | `Result<T, Error>` and `?` | Errors propagate through `Result` instead of invalid objects; reasons and explanations are Luxon's |
| L418 | V | `Settings.throwOnInvalid` converts invalid creation into exceptions | `Result<T, Error>` | Always on: creation returns `Err` with the text Luxon throws |
| L419 | F | Locale-aware weekend (`isWeekend`) and week settings override (`weekSettings`) | `DateTime::is_weekend()`, `WeekSettings`, `LocaleOptions::week_settings` |  |
| L420 | P | Output calendars (formatting only) via Intl | `Calendar::{Gregory, Iso8601, Buddhist, Roc}` | Four calendars. `islamic`, `hebrew`, `japanese`, `persian` and the others are `Error::UnsupportedCalendar`. Era names of the two non-Gregorian calendars are English |
| L421 | F | Numbering systems in formatting/parsing | `NumberingSystem` (21 systems), formatting and parsing |  |
| L422 | F | English built-in strings for `en`/`en-US` (months, weekdays, meridiems, eras, relative time) | built-in `en-US` data: names, eras, meridiems, relative time |  |
