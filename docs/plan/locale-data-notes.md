# How to use the locale data (notes from the locale package)

`tests/locale_support/mod.rs` is a working reference for everything below (`preset_pattern`, `render`, `relative`, `unit`, `list`, `human`). Copy its logic.

## Names
- `months` and `weekdays` each have `.format` and `.standalone`, with `.long`, `.short`, `.narrow`. Months are January-first, weekdays Monday-first.
- Tokens `MMM`/`MMMM`/`EEE`/`EEEE` use the format form; `LLL`/`LLLL`/`ccc`/`cccc` use standalone.
- `meridiems` is `[AM, PM]`. `eras` is `[short, long, narrow] x [BC, AD]`.
- Japanese month names are the whole string (`1月`), following Luxon's special case.

## Preset patterns (`data.patterns`, xtime token syntax, literals in single quotes)
- Tokens used: `y yy M MM MMM MMMM LLL LLLL d dd EEE EEEE ccc cccc h hh H HH m mm s ss a`.
- Numeric year is `y` (unpadded, as Intl prints it). `expand_format` / `parse_format_for_opts` must apply their own parse-oriented substitutions.
- Date: `date_short`, `date_med`, `date_med_with_weekday`, `date_full`, `date_huge`.
- Time: `time_simple`, `time_with_seconds` (locale default hour cycle); `time_24_simple`, `time_24_with_seconds` (H23); `time_12_simple`, `time_12_with_seconds` (hour12 forced).
- `time_with_seconds_zoned` and `time_24_with_seconds_zoned`: use these instead of `*_with_seconds` whenever a preset has both seconds and a zone name (the four `TIME_*_OFFSET` presets, `DATETIME_FULL_WITH_SECONDS`, `DATETIME_HUGE_WITH_SECONDS`). ICU drops the hour's leading zero there in most 24-hour locales.
- Zone: `zone_join` (`"{0} {1}"`), `{0}` = time pattern, `{1}` = token `ZZZZ` or `ZZZZZ`.
- Date plus time: `datetime_join_short`, `_med`, `_full`, `_huge` (`"{1} 'at' {0}"`), `{1}` = date pattern, `{0}` = time pattern (already zone-joined if there is a zone).
- `DATETIME_MED_WITH_WEEKDAY` uses `datetime_med_with_weekday` as its date with `datetime_join_med`.
- Composition is plain text substitution.
- `range_separator` is ICU's (en dash with thin spaces in most locales, `～` in ja).

## Relative time (`data.relative`)
- `future` and `past` are indexed `[unit][style]`. Units: years, quarters, months, weeks, days, hours, minutes, seconds. Styles: long, short, narrow.
- Pick the form with `plural_category(data.plural, |count|)`; a missing category falls back to `other`. Replace `{0}` with the formatted absolute value.
- Use `past` when the count is negative or negative zero.
- `auto[unit 0..5][style][0|1|2]` holds the words for -1, 0, +1. `None` means fall back to the numeric pattern.
- en-US relative text is Luxon's own English text (`in 2 hr.`, `tomorrow`), not ICU's.

## Units for `to_human` (`data.units.units[Unit index][style]`)
- Same plural selection; `{0}` is the signed, formatted number. Format numbers with `decimal_separator`, `group_separator`, `min_grouping_digits`.

## Lists (`data.lists[long, short, narrow]`)
- Two items use `pair`. Three or more: `end` on the last two, `middle` folded right to left, then `start`.

## Other functions
- `plural_category(rule, n)`.
- `week_settings_for_region(Some("US"))`. Unknown region returns the world default (Monday, 1 minimal day, Sat/Sun); `None` returns ISO.
- `calendar_date(cal, year, month, day, utc_ms)` (the date in an output calendar), `calendar_year(cal, gregorian_year)`, `calendar_era_name(cal, year, width, data, names, zero_is_bc)`.
- `locale::islamic::{hijri_from_day_number, hijri_to_day_number}` for the five Islamic calendars.
- `zone::names::offset_name(zone_name, &OffsetInfo, format, &locale)`: short = tz abbreviation when alphabetic and not `LMT`, else `GMT+3` / `GMT+5:30` / `GMT`; long = English table name when known, else `GMT+03:00` / `GMT`.

## Other calendars (`data.calendars`)
- `calendars.islamic`, `.buddhist`, `.roc`: optional `CalendarData` with `months`, `weekdays`, `eras` (`[short, long, narrow] x [before, current]`) and `patterns` in the layout of the fields of the same name above, and `date_skeletons`, `time_skeletons`, `range_patterns` as packed strings: one entry per line, the cells separated by tabs (`skeleton`, `pattern`; for ranges `key`, `before`, `end`, `after`).
- In code use `LocaleConfig::{patterns, date_skeletons, time_skeletons, range_patterns, months, weekdays}`: they return the tables of the output calendar when the locale has them and the Gregorian ones otherwise (`SkeletonTable` and `RangeTable` hide the two layouts behind `find`). `calendar_names()` falls back to the English tables for names.
- Patterns of a calendar carry the era token (`G`, `GG`, `GGGGG`) where the locale writes the era; a skeleton without era letters maps to such a pattern.
- One set of tables serves the five Islamic calendars (ICU has one; the generator checks it).

## Known gaps
- es and ja long zone-name presets differ slightly from ICU. Offset names are English only.
- Relative `auto` words exist only for -1, 0, +1 and only for year through day (`two_day_words` holds -2 and +2 days).
- `from_format` does not read the month names or years of another calendar.
