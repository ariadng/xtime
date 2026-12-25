# xtime

Dates, times, durations and intervals for Rust, with time zones and locales.

xtime follows [Luxon](https://moment.github.io/luxon/): the same names (in `snake_case`), the same rules, the same output. It is built on the Rust standard library only.

> **Which Luxon.** By default the reference is the `master` branch of `moment/luxon` at commit `f427515` (`xtime::LUXON_PARITY_COMMIT`). That commit is later than the published 3.7.2 release (tag commit `4262a38`, what `npm i luxon@3.7.2` installs), still calls itself 3.7.2, and has not been released. The two builds differ in nineteen behaviours, listed in `docs/research/luxon-research-audit.md`. The published release is selectable: with `Settings::set_luxon_reference(LuxonReference::Release372)`, or `SettingsOverride::new().luxon_reference(LuxonReference::Release372)` for one thread, xtime gives the answers of the npm package wherever the package returns a valid one (see "Deliberate differences from Luxon" below). Every "as in Luxon" in this README, in the API documentation and in [`docs/parity.md`](docs/parity.md) means the commit unless it says otherwise.
>
> **Parity.** Of the 422 items of Luxon's API and behaviour that [`docs/parity.md`](docs/parity.md) lists, the score is 98.1% nominal, 94.2% conservative and 92.1% strict. Against the published release the same scores hold (98.1%, and 92.1% strict), because every row on which the two builds give different valid answers has both available: 24 rows, each proven by a test run under `LuxonReference::Release372`. A program that never sets the reference and is compared with the npm package scores 95.3%, or 89.3% on the strict weights.

- **Zero dependencies.** No crates, no build script, no `unsafe`.
- **No panics.** Every function that can fail returns `Result<_, xtime::Error>`.
- **Time zones included.** A hardened reader for the system time zone database, plus an embedded copy of the IANA database (tzdata 2026e).
- **Locales included.** `en-US`, `en-GB`, `de`, `fr`, `es`, `it`, `pt-BR`, `nl`, `ru`, `ja`, `id`; you can register more.
- **Calendars for output.** Gregorian, Buddhist, Minguo and the five Islamic calendars of ICU (civil, tabular, Umm al-Qura, astronomical), with each locale's own month and era names.
- **Deterministic.** The clock, the default zone and the default locale can be pinned per thread, so tests give the same answer everywhere.

## Install

```toml
[dependencies]
xtime = "2026.12"
```

Minimum Rust version: 1.85 (edition 2024).

### Versions

xtime uses calendar versions: `YEAR.MONTH.PATCH`. The first release is `2026.11.0`.

- Within one calendar year, releases only add things. `xtime = "2026.12"` is safe to update through all of 2026.
- A breaking change can only come with the first release of a new year.
- A new tzdata or locale-data snapshot is a patch release.
- [`CHANGELOG.md`](CHANGELOG.md) lists what each release holds.

### Platform support

**2026.12.0 is tested on Linux only.** macOS and Windows are expected to work, because the embedded time zone database needs nothing from the host, but they are untested in this release. They will be tested in CI and supported in a later release.

- macOS: the system zone files and the system zone (`TZ`, `/etc/localtime`) are read as on Linux; untested.
- Windows: for time zones, xtime reads exactly three things there.
  - `TZ`, for the system zone: an IANA zone name or a POSIX TZ string, never the path of a file. Without a usable `TZ` the system zone is UTC. Windows' own zone setting is not read yet; set a default zone (`Settings::set_default_zone`) if you need local time.
  - `TZDIR`, for zone files: a zoneinfo directory of your own. It is accepted only as an absolute path that starts with a drive letter (`C:\zoneinfo`). A network path (`\\server\share\…`, `\\?\UNC\…`), a device or verbatim path (`\\.\…`, `\\?\…`), a path without a drive (`\zoneinfo`) and a path without a root (`C:zoneinfo`) are treated as if `TZDIR` were not set.
  - The embedded database, for every zone that `TZDIR` does not supply.

  No other file or variable is read for them. In particular no Unix path is tried (`/etc/localtime`, `/etc/timezone`, `/usr/share/zoneinfo`): on Windows such a path names a directory of the current drive, which any user may create. 2026.11.0 did try them; that is fixed in 2026.12.0 (see the [changelog](CHANGELOG.md)). Without the `embedded-tzdb` feature and without `TZDIR`, Windows has no named zones at all: only UTC, fixed offsets and POSIX rules work. The tests of the hardening against symbolic links and races in a zoneinfo directory run on Unix only; on Windows the check of an opened file resolves its path once more and checks its type, and cannot compare device and inode.

## Quick start

Every example in this file is also a test: `tests/readme.rs` holds the same code and a test compares the two files, so neither can change alone.

```rust
use xtime::{DateTime, Duration, Unit};

let dt = DateTime::from_iso("2017-05-15T09:10:23+02:00")?
    .set_zone("Europe/Paris")?
    .plus(Duration::from_months(1))?
    .start_of(Unit::Day)?;
assert_eq!(dt.to_format("yyyy LLL dd"), "2017 Jun 15");
assert_eq!(dt.to_iso(), "2017-06-15T00:00:00.000+02:00");

let new_year = DateTime::utc_ymd(2016, 1, 1)?;
let diff = dt.diff(&new_year, Unit::Year | Unit::Month | Unit::Day)?;
assert_eq!((diff.years(), diff.months()), (1.0, 5.0));
```

### Creating values

```rust
use xtime::{DateObject, DateTime, DateTimeOptions, ErrorKind};

let utc = DateTimeOptions::new().zone("utc");
let a = DateTime::utc(2024, 2, 29, 12, 30, 0, 0)?;
let b = DateTime::from_millis_with(1_709_209_800_000, &utc)?;
let c = DateTime::from_object_with(DateObject::ymd(2024, 2, 29).hms(12, 30, 0), &utc)?;
let d = DateTime::from_format_with("29/02/2024 12:30", "dd/MM/yyyy HH:mm", &utc)?;
let e = DateTime::from_sql_with("2024-02-29 12:30:00", &utc)?;
assert!(a == b && b == c && c == d && d == e);

// A date that does not exist is an error, with Luxon's wording.
let err = DateTime::utc_ymd(2023, 2, 29).unwrap_err();
assert_eq!(err.kind(), ErrorKind::UnitOutOfRange);
assert_eq!(err.reason(), "unit out of range");
assert_eq!(
    err.explanation().as_deref(),
    Some("you specified 29 (of type number) as a day, which is invalid")
);
```

### Formatting

```rust
use xtime::{DateTime, FormatOptions};

let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 54)?;
assert_eq!(dt.to_iso(), "2014-08-06T13:07:04.054Z");
assert_eq!(dt.to_format("EEEE, d MMMM yyyy 'at' h:mm a"), "Wednesday, 6 August 2014 at 1:07 PM");
assert_eq!(dt.to_locale_string(FormatOptions::DATE_FULL), "August 6, 2014");
assert_eq!(dt.to_rfc2822(), "Wed, 06 Aug 2014 13:07:04 +0000");
assert_eq!(dt.to_http(), "Wed, 06 Aug 2014 13:07:04 GMT");
assert_eq!(dt.to_sql(), "2014-08-06 13:07:04.054 Z");
assert_eq!(dt.set_locale("fr").to_locale_string(FormatOptions::DATE_FULL), "6 août 2014");
```

### Math and time zones

```rust
use xtime::{DateTime, DateTimeOptions, Disambiguation, Duration, ErrorKind};

let new_york = DateTimeOptions::new().zone("America/New_York");

// The night the clocks go forward in New York.
let before = DateTime::from_iso_with("2024-03-09T12:00:00", &new_york)?;
let next_day = before.plus(Duration::from_days(1))?;    // same wall time
let day_later = before.plus(Duration::from_hours(24))?; // 24 real hours
assert_eq!(next_day.to_iso(), "2024-03-10T12:00:00.000-04:00");
assert_eq!(day_later.to_iso(), "2024-03-10T13:00:00.000-04:00");

// Month ends are clamped.
let jan31 = DateTime::utc_ymd(2024, 1, 31)?;
assert_eq!(jan31.plus(Duration::from_months(1))?.to_iso_date(), "2024-02-29");

// A wall time that happens twice: the earlier instant by default.
let twice = "2024-11-03T01:30:00";
assert_eq!(DateTime::from_iso_with(twice, &new_york)?.offset(), -240);
let later = new_york.clone().disambiguation(Disambiguation::Later);
assert_eq!(DateTime::from_iso_with(twice, &later)?.offset(), -300);
let reject = new_york.clone().disambiguation(Disambiguation::Reject);
assert_eq!(
    DateTime::from_iso_with(twice, &reject).unwrap_err().kind(),
    ErrorKind::AmbiguousTime
);

// A wall time that does not exist moves forward; `was_hole` tells.
let skipped = DateTime::from_iso_with("2024-03-10T02:30:00", &new_york)?;
assert_eq!(skipped.to_iso(), "2024-03-10T03:30:00.000-04:00");
assert!(skipped.was_hole());
```

### Durations

```rust
use xtime::{Duration, DurationObject, Unit};

let d = Duration::from_object(DurationObject::new().hours(2).minutes(90))?;
assert_eq!(d.to_iso(), "PT2H90M");
assert_eq!(d.normalize().to_iso(), "PT3H30M");
assert_eq!(d.as_unit(Unit::Minute), 210.0);
assert_eq!(d.shift_to(Unit::Hour | Unit::Minute).to_format("h:mm"), "3:30");
assert_eq!(Duration::from_iso("P1Y2M3DT4H")?.months(), 2.0);
assert_eq!(d.to_human(), "2 hours, 90 minutes");
```

### Calendars and locales

A locale and an output calendar change what is printed, never the value: the fields stay Gregorian.

```rust
use xtime::{Calendar, DateTime, FormatOptions, LocaleOptions};

let dt = DateTime::utc(2014, 8, 6, 13, 7, 4, 0)?;
let hijri = dt.reconfigure(&LocaleOptions::new().output_calendar(Calendar::IslamicUmalqura))?;
assert_eq!(hijri.to_locale_string(FormatOptions::DATE_MED), "Shaw. 10, 1435 AH");
assert_eq!(hijri.to_format("d MMMM y G"), "10 Shawwal 1435 AH");
assert_eq!(hijri.year(), 2014); // the fields stay Gregorian

let id = dt.set_locale("id");
assert_eq!(id.to_locale_string(FormatOptions::DATE_HUGE), "Rabu, 6 Agustus 2014");
assert_eq!(id.to_locale_string(FormatOptions::TIME_SIMPLE), "13.07");
let both = dt.set_locale("id-u-ca-islamic-civil");
assert_eq!(both.to_locale_string(FormatOptions::DATE_FULL), "9 Syawal 1435 H");
```

### Deterministic tests

`Settings::scoped` overrides settings for the current thread until the guard is dropped. Tests stay parallel.

```rust
use xtime::{DateTime, FormatOptions, Settings, SettingsOverride, TzSource};

let _guard = Settings::scoped(
    SettingsOverride::builtin()
        .now(1_594_816_496_789) // 2020-07-15T12:34:56.789Z
        .tz_source(TzSource::Embedded)
        .zone("utc")?
        .locale("en-GB"),
);
assert_eq!(DateTime::now().to_iso(), "2020-07-15T12:34:56.789Z");
assert_eq!(DateTime::now().to_locale_string(FormatOptions::DATE_SHORT), "15/07/2020");
let earlier = DateTime::utc_ymd(2020, 7, 12)?;
assert_eq!(earlier.to_relative()?, "3 days ago");
```

## From Luxon to xtime

Names are Luxon's in `snake_case`. A method that takes an options object in Luxon exists twice: `m(args)` and `m_with(args, &options)`.

### DateTime: creating

| Luxon | xtime |
|---|---|
| `DateTime.now()` | `DateTime::now()` |
| `DateTime.local(y, m, d, …)` | `DateTime::local(y, m, d, h, mi, s, ms)`, `DateTime::local_ymd(y, m, d)` |
| `DateTime.utc(y, m, d, …)` | `DateTime::utc(…)`, `DateTime::utc_ymd(y, m, d)`, `DateTime::utc_now()` |
| `DateTime.fromMillis(ms, opts)` | `DateTime::from_millis(ms)`, `from_millis_with(ms, &opts)` |
| `DateTime.fromSeconds(s)` | `DateTime::from_seconds(s)` |
| `DateTime.fromJSDate(date)` | `DateTime::from_system_time(t)` |
| `DateTime.fromObject(obj, opts)` | `DateTime::from_object(DateObject)`, `from_object_with` |
| `DateTime.fromISO(s, opts)` | `DateTime::from_iso(s)`, `from_iso_with`, `s.parse::<DateTime>()` |
| `DateTime.fromRFC2822`, `fromHTTP`, `fromSQL` | `from_rfc2822`, `from_http`, `from_sql` |
| `DateTime.fromFormat(s, fmt, opts)` | `DateTime::from_format(s, fmt)`, `from_format_with` |
| `DateTime.fromFormatExplain` | `DateTime::from_format_explain` |
| `DateTime.buildFormatParser`, `fromFormatParser` | `TokenParser::new`, `DateTime::from_format_parser` |
| `DateTime.invalid(reason)` | `Err(Error::custom(reason, explanation))` |
| `{ zone, setZone, locale, numberingSystem, outputCalendar }` | `DateTimeOptions::new().zone(…).set_zone(true).locale(…)…` |

### DateTime: reading

| Luxon | xtime |
|---|---|
| `dt.year`, `month`, `day`, `hour`, `minute`, `second`, `millisecond` | `dt.year()`, `dt.month()`, … |
| `dt.weekYear`, `weekNumber`, `weekday`, `ordinal`, `quarter` | `dt.week_year()`, `dt.week_number()`, … |
| `dt.localWeekday`, `localWeekNumber`, `localWeekYear` | `dt.local_weekday()`, … |
| `dt.get(unit)` | `dt.get(DateField::…)` |
| `dt.zone`, `zoneName`, `offset` | `dt.zone()`, `dt.zone_name()`, `dt.offset()` (minutes), `dt.offset_seconds()` |
| `dt.offsetNameShort`, `offsetNameLong` | `dt.offset_name_short()`, `dt.offset_name_long()` |
| `dt.isInDST`, `isOffsetFixed`, `isInLeapYear`, `isWeekend` | `dt.is_in_dst()`, `dt.is_offset_fixed()`, … |
| `dt.daysInMonth`, `daysInYear`, `weeksInWeekYear` | `dt.days_in_month()`, … |
| `dt.getPossibleOffsets()` | `dt.get_possible_offsets()` |
| `dt.isValid`, `invalidReason`, `invalidExplanation` | not needed: a `DateTime` is always valid. See `Error::reason()`, `Error::explanation()` |
| `dt.toMillis()`, `toSeconds()`, `toUnixInteger()`, `valueOf()` | `dt.to_millis()`, `dt.to_seconds()`, `dt.to_unix_integer()` |
| `dt.toObject()`, `toJSDate()` | `dt.to_object()`, `dt.to_system_time()` |

### DateTime: changing and comparing

| Luxon | xtime |
|---|---|
| `dt.set(values)` | `dt.set(DateObject)` (rolls over, like Luxon), `dt.set_checked(…)` (validates) |
| `dt.plus(dur)`, `dt.minus(dur)` | `dt.plus(d)`, `dt.minus(d)`, also `(dt + d)?` |
| `dt.startOf(unit, opts)`, `endOf` | `dt.start_of(unit)`, `dt.end_of(unit)`, `…_with(unit, StartOfOptions)` |
| `dt.toUTC(offset, opts)` | `dt.to_utc()`, `dt.to_utc_offset(min)`, `dt.to_utc_keep_local(min)` |
| `dt.toLocal()`, `dt.setZone(z, { keepLocalTime })` | `dt.to_local()`, `dt.set_zone(z)`, `dt.set_zone_keep_local(z)`, `dt.to_zone(&zone)` |
| `dt.reconfigure(opts)`, `dt.setLocale(tag)` | `dt.reconfigure(&LocaleOptions)`, `dt.set_locale(tag)` |
| `dt.diff(other, units, opts)`, `diffNow` | `dt.diff(&other, units)`, `diff_with(&other, units, &DiffOptions)`, `diff_now`, `diff_now_with`, `diff_millis` |
| `dt.until(other)` | `dt.until(&other)` |
| `dt.hasSame(other, unit)`, `dt.equals(other)` | `dt.has_same(&other, unit)`, `dt.equals(&other)` |
| `dt1 < dt2`, `+dt1 === +dt2` | `dt1 < dt2`, `dt1 == dt2` (compare the instant) |
| `DateTime.min(…)`, `DateTime.max(…)` | `DateTime::min_of(&[…])`, `DateTime::max_of(&[…])`; for two values `a.min(b)` or `std::cmp::min(a, b)` |

### DateTime: text out

| Luxon | xtime |
|---|---|
| `dt.toISO(opts)`, `toISODate`, `toISOWeekDate`, `toISOTime` | `dt.to_iso()`, `to_iso_with(&IsoOptions)`, `to_iso_date()`, … |
| `dt.toRFC2822()`, `toHTTP()`, `toSQL()`, `toSQLDate()`, `toSQLTime()` | `dt.to_rfc2822()`, `to_http()`, `to_sql()`, … |
| `dt.toFormat(fmt, opts)` | `dt.to_format(fmt)`, `to_format_with(fmt, &FormatOverrides)` |
| `dt.toLocaleString(DateTime.DATE_FULL)` | `dt.to_locale_string(FormatOptions::DATE_FULL)` |
| `dt.toLocaleParts(opts)` | `dt.to_locale_parts(opts)` |
| `dt.toRelative(opts)`, `toRelativeCalendar` | `dt.to_relative()`, `to_relative_with(&RelativeOptions)`, `to_relative_calendar()` |
| `dt.toString()`, `toJSON()` | `dt.to_string()` (`Display`), `dt.to_json()` |
| `DateTime.expandFormat`, `parseFormatForOpts` | `DateTime::expand_format`, `DateTime::parse_format_for_opts` |

### Duration

| Luxon | xtime |
|---|---|
| `Duration.fromObject(obj, opts)` | `Duration::from_object(DurationObject)`, `from_object_with` |
| `Duration.fromMillis(n)` | `Duration::from_millis(n)`; also `from_days(n)`, `from_hours(n)`, … |
| `Duration.fromISO`, `fromISOTime` | `Duration::from_iso`, `from_iso_time`, `s.parse::<Duration>()` |
| `d.years` … `d.milliseconds`, `d.get(unit)` | `d.years()` … `d.milliseconds()`, `d.get(Unit::…)` |
| `d.plus`, `minus`, `negate`, `mapUnits`, `set` | `d.plus`, `d.minus`, `d.negate()`, `d.map_units`, `d.set` |
| `d.as(unit)`, `shiftTo(…units)`, `shiftToAll`, `normalize`, `rescale`, `removeZeros` | `d.as_unit(unit)`, `d.shift_to(units)`, `d.shift_to_all()`, … |
| `d.toMillis()`, `toObject()`, `toISO()`, `toISOTime()`, `toJSON()` | `d.to_millis()`, `d.to_object()`, `d.to_iso()`, … |
| `d.toFormat(fmt, opts)`, `toHuman(opts)` | `d.to_format(fmt)`, `to_format_with`, `d.to_human()`, `to_human_with` |
| `d.reconfigure(opts)`, `d.equals(other)` | `d.reconfigure(&DurationOptions)`, `d.equals(&other)` |
| `conversionAccuracy: "longterm"`, custom `matrix` | `ConversionAccuracy::Longterm`, `ConversionMatrix::custom` |

### Interval

| Luxon | xtime |
|---|---|
| `Interval.fromDateTimes`, `after`, `before`, `fromISO` | `Interval::from_date_times`, `after`, `before`, `from_iso` |
| `i.start`, `i.end`, `i.length(unit)`, `i.count(unit)`, `i.toDuration(units, opts)` | `i.start()`, `i.end()`, `i.length(unit)`, `i.count(unit)`, `i.to_duration(units)`, `to_duration_with(units, &DiffOptions)` |
| `i.contains`, `isBefore`, `isAfter`, `isEmpty`, `hasSame` | `i.contains`, `i.is_before`, `i.is_after`, `i.is_empty()`, `i.has_same` |
| `i.overlaps`, `abutsStart`, `abutsEnd`, `engulfs`, `equals` | `i.overlaps`, `i.abuts_start`, `i.abuts_end`, `i.engulfs`, `i.equals` |
| `i.splitAt`, `splitBy`, `divideEqually` | `i.split_at(&[…])`, `i.split_by(d)` and `i.divide_equally(n)` (lazy iterators) |
| `i.union`, `intersection`, `difference`, `Interval.merge`, `Interval.xor` | same names |
| `i.set`, `mapEndpoints` | `i.set(start, end)`, `i.map_endpoints(f)` |
| `i.toISO`, `toISODate`, `toISOTime`, `toFormat`, `toLocaleString` | `i.to_iso()`, `i.to_iso_date()`, … |

### Zones, settings, info

| Luxon | xtime |
|---|---|
| `IANAZone.create(name)`, `isValidZone` | `IanaZone::create(name)`, `IanaZone::is_valid_zone` |
| `FixedOffsetZone.instance(min)`, `utcInstance`, `parseSpecifier` | `FixedOffsetZone::instance(min)`, `FixedOffsetZone::UTC`, `parse_specifier` |
| `SystemZone.instance` | `SystemZone::instance()`, `TimeZone::system()` |
| a zone given as string, number or `Zone` | anything that implements `ToZone`: `"Europe/Paris"`, `"utc+2"`, `120`, `TimeZone`, … |
| `class MyZone extends Zone` | `impl Zone for MyZone`, then `TimeZone::custom(Arc::new(MyZone))` |
| `Settings.now = fn` | `Settings::set_now(fn)`; per thread: `SettingsOverride::new().clock(fn)` or `.now(ms)` |
| `Settings.defaultZone`, `defaultLocale`, `defaultNumberingSystem`, `defaultOutputCalendar`, `defaultWeekSettings`, `twoDigitCutoffYear` | `Settings::default_zone()` / `set_default_zone(…)`, and so on |
| `Settings.throwOnInvalid` | always `true` in spirit: errors are `Err` values |
| `Settings.resetCaches()` | `Settings::reset_caches()` |
| `Info.months`, `weekdays`, `meridiems`, `eras`, `hasDST`, `features`, … | `Info::months`, `Info::weekdays`, `Info::meridiems`, `Info::eras`, `Info::has_dst`, `Info::features`, … |

## Time zone data

xtime reads compiled time zone files (TZif) and POSIX TZ rules. `Settings::set_tz_source` chooses where the files come from:

| `TzSource` | Meaning |
|---|---|
| `Auto` (default) | the system zoneinfo directory first; the embedded copy when the system has no such zone or no database. A system file that is there but damaged is an error, not a reason to use the copy. |
| `System` | the system zoneinfo directory only: `TZDIR`, or on Unix `/usr/share/zoneinfo` and similar. On Windows there is one only when `TZDIR` names it. |
| `Embedded` | the embedded copy only; no file and no environment variable is read, and the system zone is UTC |
| `Dir(path)` | a directory you name |

- The embedded copy is tzdata **2026e** (`xtime::TZDB_VERSION`). It adds about 0.3 MB.
- UTC and fixed offsets (`"utc+5:30"`) always work, with or without data.
- With `Auto`, `System` and `Dir`, the system zone on Unix comes from `TZ`, then `/etc/localtime`, then `/etc/timezone`, then UTC. A `TZ` that is set decides alone: if its value names no usable zone, the system zone is UTC, as in the C library. With `Embedded` nothing is detected: the system zone is UTC until you set a default zone. `SystemZone::detection()` says which one was used.
- On Windows the system zone comes from `TZ`, then UTC. No file is read for it, a `TZ` value is a zone name or a POSIX TZ string and never a path, and Windows' own zone setting is not read. Zone files are read from `TZDIR` only, and only when it is an absolute path with a drive letter (`C:\zoneinfo`, not `\\server\share` and not `\zoneinfo`); every other zone comes from the embedded copy. See "Platform support".
- You can also build a zone from bytes (`IanaZone::from_tzif_bytes`) or from a POSIX rule (`IanaZone::from_posix_tz`). A zone built from a POSIX rule has no name a reader could look up, so extended ISO output names it by its numeric offset (`[+02:00]`).
- `Factory`, the placeholder entry of the database, is not a zone.
- Zone names are checked strictly before any file is touched. See `docs/security.md`.

## Locales

- `en-US` and `en-GB` are always built in. With the `locales` feature: `de`, `fr`, `es`, `it`, `pt-BR`, `nl`, `ru`, `ja`, `id` (Indonesian; `id-ID` and the old tag `in` resolve to it).
- The default locale is `en-US`. xtime never reads the host locale unless you call `Settings::set_default_locale_from_env()`.
- An unknown locale falls back to `en-US` data. `Locale::is_available(tag)` tells you in advance.
- `Locale::register(data)` adds your own locale under a tag of your own. Start from a copy of an existing one: `Locale::resolve("en-US").data().clone()`. Built-in tags cannot be replaced, strings are capped at 256 bytes, and a pattern may use each of its placeholders once.
- 21 numbering systems (`arab`, `deva`, `thai`, `hanidec`, …) work with every locale and every calendar.
- The `-u-` keywords `nu` (numbering system), `ca` (calendar) and `fw` (first day of the week) of a tag are read: `en-GB-u-ca-islamic-umalqura-nu-arab`, `en-US-u-fw-mon`.

### Calendars

Output calendars change how a date is printed (`to_locale_string`, `to_locale_parts`, the date tokens of `to_format`, `Info::months`, `Interval::to_locale_string`). Set one with `LocaleOptions::output_calendar`, `Settings::set_default_output_calendar` or `-u-ca-` in the locale tag. `Calendar` reads and writes the BCP-47 names (`"islamic-civil".parse()`, `to_string()`).

| `Calendar` | Name | Rule |
|---|---|---|
| `Gregory`, `Iso8601` | `gregory`, `iso8601` | the Gregorian calendar |
| `Buddhist` | `buddhist` | Gregorian year + 543, era `BE` |
| `Roc` | `roc` | Minguo: Gregorian year − 1911, with an era before 1912 |
| `IslamicCivil` | `islamic-civil` | tabular, 30-year cycle; 1 Muharram 1 is Friday 16 July 622 (Julian) |
| `IslamicTbla` | `islamic-tbla` | the same table, epoch Thursday 15 July 622 (Julian) |
| `IslamicUmalqura` | `islamic-umalqura` | the Umm al-Qura calendar of Saudi Arabia: ICU's table for 1300–1600 AH, `islamic-civil` outside it |
| `Islamic`, `IslamicRgsa` | `islamic`, `islamic-rgsa` | ICU's astronomical calendar (a simulated moon; ICU 78 uses the same rule for both names) |

- Every calendar is computed as ICU 78 computes it, because `Intl` is what Luxon prints: all five Islamic calendars give ICU's date for every day of 1300–1600 AH and for sampled instants over the whole supported range. Like ICU, the Buddhist and Minguo calendars are Julian before 15 October 1582, and the Islamic calendars count the years before the Hijra down through zero in their one era.
- Each built-in locale has its own names and patterns for these calendars (`Syawal 1435 H` in Indonesian, `E. B.` in French, `AH1435年10月9日` in Japanese): `LocaleData::calendars`. A registered locale without them prints the English names with its Gregorian patterns.
- Other calendars (`hebrew`, `persian`, `japanese`, `chinese`, `coptic`, `ethiopic`, `indian`) are `Error::UnsupportedCalendar`.
- Parsing reads Gregorian dates only: `from_format` does not read the month names or years of another calendar.

## Features

| Feature | Default | What it adds |
|---|---|---|
| `embedded-tzdb` | on | the embedded IANA time zone database |
| `locales` | on | the nine locales besides English |

Both only add data. `default-features = false` gives a smaller build with UTC, fixed offsets, system zone files and English.

## Deliberate differences from Luxon

- **Errors, not invalid objects.** Where Luxon returns an invalid `DateTime`, xtime returns `Err(Error)`. `Error::reason()` and `Error::explanation()` give Luxon's exact strings.
- **Repeated wall times are deterministic.** When clocks go back, a wall time happens twice. Creating and parsing pick the earlier instant, every time. Choose another rule with `Disambiguation::{Later, Reject, LuxonCompat}`. `set`, `plus`, `minus` and `set_zone_keep_local` keep the current offset when it is still valid, like Luxon; when it is not, or when the new wall time does not exist, `Disambiguation::Reject` (as a setting) makes them return an error instead of choosing, and `Later` picks the later instant.
- **`start_of` is the first instant of the unit.** On a day whose first hour repeats, the day starts at the first midnight; Luxon can return the second one. Where midnight is skipped, the day starts at the jump. `has_same` is symmetric as a result. `Disambiguation::LuxonCompat` gives Luxon's own answer.
- **The default locale is `en-US`**, not the locale of the machine.
- **Offset names are simpler.** `ZZZZ` and `ZZZZZ` use the abbreviations of the time zone database (`EST`, `CEST`) and an English table of long names, not the full CLDR names for every locale.
- **`dt.offset()` is whole minutes** (`i32`). `dt.offset_seconds()` is exact, for the old zones whose offset has seconds.
- **`end_of` is right next to a skipped day.** A few zones skipped a whole calendar day; xtime returns the end of the period the value is in.
- **Times that carry into the next day carry in every year.** `from_object` with `hour: 24`, and `set` with an hour of 25 or a minute of −1, move the date in the years 0 to 99 as in any other year. Luxon loses the carry in those hundred years.
- **`has_same` at the ends of the time line** is `false` whenever the start or the end of the unit cannot be represented, at both ends, as in Luxon.
- **An ISO offset next to a `[Zone]` must fit the zone** (RFC 9557). `2016-11-06T01:30-05:00[America/New_York]` is the second 01:30 of that night; `…+05:00[Europe/Paris]` is an error ("offset mismatch"); `…Z[Europe/Paris]` is that UTC instant, shown in Paris time. Luxon ignores the offset in all three. The same rule applies to `z` next to `Z` in `from_format`. For Luxon's reading pass `DateTimeOptions::strict_offset(false)`; `Disambiguation::LuxonCompat` implies it.
- **Offset minutes are 00 to 59.** `+05:99` and `UTC+5:99` are not parsed. Luxon reads them as +06:39.
- **Weekday 0 and week number 0 are out of range.** Luxon ignores them (`fromFormat("0", "E")` succeeds there).
- **`Interval::from_iso` reads the whole text.** A second `/` is an error. Luxon ignores everything after it.
- **Master by default, the published release on request.** Where Luxon `master` (`f427515`) and the published 3.7.2 differ, xtime follows `master`. `LuxonReference::Release372` (a setting, process-wide or per thread) switches to the release's behaviour: its older `Duration::shift_to`, `normalize`, `rescale` and `as_unit` (and with them the float digits of `diff`, `Interval::to_duration` and `Duration::to_format`), `shift_to` with no units returning the duration, `0:30` instead of `-0:30` for `SignMode::NegativeLargestOnly`, `Interval::has_same` answering `true` for every empty interval, basic-format ISO offsets with a colon (`-04:00`), `Interval::from_iso` reading both halves on their own (no abbreviated ends), `reconfigure` ignoring week settings, `from_format` accepting `13:07 PM`, only a space and U+00A0 being interchangeable inside a parsed name, no RFC 2822 zone `UT`, and IANA zone names kept as typed. `tests/release372.rs` replays 29 069 calls recorded from the release and requires the same answer, floats bit for bit.
- **What `Release372` does not copy.** Where the release throws, returns an invalid object or prints text that cannot be read back, xtime keeps its own behaviour under both references: `was_hole` and `IanaZone::normalize_zone` exist, `to_human` folds quarters into months, ISO durations never print exponents (the release prints `P1e-7Y`), the explanation of a failed `from_http` names the input, and fixed offsets are whole minutes. The security defaults below (offset next to a `[Zone]`, offset minutes, weekday 0, a second `/`) hold under both references too.
- **Some Luxon quirks are fixed.** For example `DateObject::from_pairs` refuses `quarter`, and durations never print exponents in ISO text.
- **The full list** of differences, with the reason for each, is in [`docs/plan/deviations.md`](docs/plan/deviations.md).
- **Timestamps are whole milliseconds.** `from_seconds(1.0005)` is 1000 ms and `plus` of half a millisecond adds nothing; Luxon keeps the fraction.
- **Not included:** the deprecated aliases, calendars beyond the Gregorian, Buddhist, Minguo and Islamic ones, and free-form `Intl` option bags beyond the fields of `FormatOptions`.

## Security

xtime is written for input you do not trust: length limits on every text input, checked arithmetic, bounded parsing time, strict zone-name checks, a hardened TZif reader, and strict defaults where two readers could disagree about a string. With `TzSource::Embedded` it reads no file and no environment variable.

- The threat model, the limits, the cache behaviour and the residual risks are in [`docs/security.md`](docs/security.md).
- An independent review, with what was done about each finding, is in [`docs/security-review.md`](docs/security-review.md).

Two things to keep in mind when you use the crate:

- `Settings::scoped` is per thread. Do not hold its guard across an `.await`, and do not `mem::forget` it. `SettingsGuard::is_active()` tells you whether the override was installed (at most 1 024 can be nested).
- `to_format` uses the first 1 024 bytes of a format string and cannot report that it cut one; `DateTime::to_format_with` returns an error instead.

## Checks

```sh
bash tools/check.sh             # build, tests (with and without default features), docs, clippy, fmt, rule checks
bash tools/check.sh --release   # the same, plus: no stubs, and the self-test of the script itself
```

The script fails when clippy or rustfmt is not installed (pass `--allow-missing-tools` to get a report instead; the last line then names what did not run). What exactly it enforces is listed in [`docs/security.md`](docs/security.md), section 7. `tools/check-selftest.sh` applies each known way around a rule to a copy of the sources and requires the script to refuse it.

## Licence

Mozilla Public License 2.0 (`MPL-2.0`). See [`LICENSE`](LICENSE). You can use xtime in any program, open or closed; if you change xtime's own files and distribute the result, you publish those files under the same licence. Notices for the bundled time zone and locale data are in [`NOTICE`](NOTICE).
