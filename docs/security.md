# xtime security notes

This file says what xtime protects against, how, where the protection stops, and how to use the crate when its input comes from people you do not trust.

Version described: xtime 2026.11.1 (unreleased). The Windows rules of T12 and T26 are new in it; 2026.11.0 did not have them.

## 1. What is protected

- **Availability of your process.** No input should make xtime crash, hang, or use memory without limit.
- **Correct results.** No input should make xtime return a date that silently wrapped around or is out of range.

## 2. Who the attacker is

The attacker is assumed to control any of these:

- every string, number, format string, zone name, and locale tag you pass to xtime;
- the bytes you pass to `IanaZone::from_tzif_bytes`, and the files under the directory named by `TZDIR`;
- on Windows, every directory that an unprivileged user of the machine can create: the root of a drive (`C:\etc`, `C:\usr`), removable media, a network share;
- the environment variables `TZ`, `TZDIR`, `LANG`, `LC_ALL`, `LC_TIME`.

Code that you write yourself and hand to xtime (a custom zone, a custom clock, a closure, a registered locale) is "semi-trusted". xtime checks the values it returns, checks the shape and size of registered locale data, and never runs your code (not even its `Drop`) while it holds a lock. It cannot stop your code from panicking or blocking, and a custom zone may return a name of any length.

An independent review of the crate is in [`security-review.md`](security-review.md). Its last section maps every finding to what was done about it.

## 3. Threats and what the code does

Each row was checked against the source. "Tested by" names the test file that exercises it.

| # | Threat | What the code does | Tested by |
|---|---|---|---|
| T1 | Memory unsafety | `#![forbid(unsafe_code)]` in `src/lib.rs`. No dependencies, no FFI, no build script, no procedural macros. | `tools/check.sh`, `tools/check-selftest.sh` |
| T2 | Panic on hostile input | Library code has no `unwrap`, `expect`, `panic!`, `unreachable!`, slice indexing, or string slicing. Clippy lints deny all of them. `tools/check.sh` also refuses the words `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, `unreachable` and `assert` anywhere in library code, in any form (method, path, import). Indexing and slicing cannot be found by a text search; for these the script checks instead that clippy is really asked: the `deny(...)` block of `src/lib.rs` must be there unchanged, and every `allow` or `expect` attribute that names a clippy lint must be on a short list. Section 7 says exactly what is checked. Parsers read through a bounds-checked byte cursor. | `tests/never_panic.rs`, `tests/parse_never_panic.rs`, `tools/check.sh`, `tools/check-selftest.sh` |
| T3 | Integer overflow giving a wrong date | Every `DateTime` holds an instant within ±8 640 000 000 000 000 ms and an offset within ±100 h. Local fields are assembled in `i128` and range-checked. `clippy::arithmetic_side_effects` is denied for the whole crate: integer arithmetic is checked or saturating, except in four functions of `math.rs` that carry an `#[allow]` with a `// Range proof:` comment. `tools/check.sh` refuses an allowance of this lint that is not listed in `tools/clippy-allow.txt`, wherever in an attribute it is written, and refuses a listed one without the proof comment. Tests run with overflow checks on. | `tests/never_panic.rs`, `tests/roundtrip.rs`, `tests/math.rs`, `tools/check.sh`, `tools/check-selftest.sh` |
| T4 | Float abuse (NaN, infinity, 1e308) | `Duration` values are always finite: constructors, `plus`, `minus`, `set` and `map_units` refuse a NaN or infinite result. There is one float-to-integer helper, and it refuses anything beyond ±9.0e15. No narrowing `as` casts. | `tests/never_panic.rs` |
| T5 | CPU exhaustion by a date string | A length cap is checked before any parsing (1 024 bytes; see section 5). The ISO, RFC 2822, HTTP, SQL, duration and POSIX TZ parsers are hand-written, single pass, without a regular-expression engine. | `tests/never_panic.rs` (`worst_case_fixed_grammars_are_bounded`) |
| T6 | CPU exhaustion by a format string in `from_format` | Caps on the format (1 024 bytes), the token count (256) and the input (2 048 bytes). The search is memoized and stops after 4 000 000 steps. The slowest case found took about 0.1 s in a debug build. | `tests/never_panic.rs` (`worst_case_from_format_is_bounded`) |
| T7 | Output much larger than the input | `to_format` cuts the format at 1 024 bytes (the fallible `DateTime::to_format_with` returns `InputTooLong` instead). `Interval::to_format_with` uses at most 64 bytes of the separator. Each token writes a bounded amount. Macro tokens expand once. Locale patterns are filled in one pass, each placeholder at most once. See gap G5 for the size of the bound. | `tests/never_panic.rs` (`format_strings_never_panic`), `tests/security_regressions.rs` (`c3_…`, `c12_…`) |
| T8 | Memory exhaustion by interval splitting | `split_by` and `divide_equally` are lazy iterators. | `tests/never_panic.rs` (`interval_entry_points_never_panic`) |
| T9 | Hostile TZif data | The size is capped at 1 MiB before parsing. Every count is limited before memory is reserved. Transitions must be sorted, indexes in range, offsets within ±100 h. Files with leap-second records are refused. The footer is capped at 256 bytes. | `tests/tzif_hostile.rs`, `tests/never_panic.rs` |
| T10 | Path traversal through a zone name | Every name goes through `zone::db::validate_zone_name` before any file or index access: 1 to 255 bytes, at most 4 components, each 1 to 64 bytes of `[A-Za-z0-9._+-]`, not starting with `.` or `-`. So no `..`, no absolute path, no backslash, no colon, no NUL. `localtime`, `posixrules`, `posix/…`, `right/…`, `*.tab`, `*.zi`, `*.list` are refused, and so are the Windows device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, any case, with or without an extension) on every platform. | `tests/tzif_hostile.rs`, `tests/never_panic.rs`, `tests/security_regressions.rs` (`s3_…`) |
| T11 | Symbolic link out of the zoneinfo directory, or a special file inside it | The canonical path of every directory on the way and of the file must stay under the canonical root, and the file must be a regular file within the size cap. After the file is opened the open handle is checked again: it must be a regular file within the cap, the name must still be a canonical, regular, non-link file under the root, on Unix the device and inode of the handle must equal those of the name, and on Linux the path the kernel records for the handle (`/proc/self/fd/N`) must lie under the root. Bytes are read through that handle only. On Linux (x86, x86-64, arm, aarch64, riscv64) files are opened with `O_NONBLOCK`, so a FIFO swapped in for a zone file cannot block the open. See residual risk R1. | `tests/tzif_hostile.rs`, `tests/security_regressions.rs` (`c4_…`: a swap race that ran 150 to 270 escapes in 1.5 s before the fix, none after) |
| T12 | Hostile environment | The value of an environment variable is read in one helper (`util::env_var`), which refuses values over 4 096 bytes, values that are not UTF-8, and values with a NUL. A second helper (`util::env_is_set`) only says whether a variable exists. `TZ` and `TZDIR` are read only to find zones, and never with `TzSource::Embedded`; `LANG`, `LC_ALL`, `LC_TIME` only when you call `Settings::set_default_locale_from_env()`. `TZDIR` must be an absolute, existing directory; on Windows it must also start with a drive letter (T26). A `TZ` value goes through the zone-name check or the POSIX TZ parser. A `TZ` that is set but not usable (empty, unreadable, an unknown name, a path outside the zoneinfo directory, a malformed rule) means UTC, as in the C library; nothing else is consulted then (`SystemZoneDetection::TzEnvUnusable`). A `TZ` value is read as the path of a file on Unix only. | `tests/zone_system.rs`, `tests/security_regressions.rs` (`c5_…`, in a child process with hostile `TZ` and `TZDIR`) |
| T13 | Caches that grow without limit | Zone cache: successful loads only, keyed by the canonical zone name, at most 2 048 entries, then it stops growing. Spelling map (other spellings of a name that resolved): at most 2 048 entries, then it stops growing. Locale registry: at most 1 024 entries, each at most 65 536 bytes of text. System-zone cache: 16 entries, then cleared. Scoped settings: at most 1 024 nested scopes per thread. See section 5a. | `tests/never_panic.rs`, `tests/security_regressions.rs` (`c7_…`, `c9_…`) |
| T14 | Custom zone or clock that misbehaves | Every offset from a zone is checked against ±100 h; a bad one gives `Error::InvalidZoneOffset`. The clock value is clamped to the valid range. Local-time resolution makes at most four zone calls and never loops on their results; `start_of` at a skipped wall time adds a search of at most 40 more. No lock and no borrow of the scope list is held while your code runs or is dropped, so it may call xtime again, also from `Drop`. Locks recover from poisoning. A clock that asks xtime for the time is answered by the system clock after eight nested calls, so it cannot exhaust the stack. The clock is not called at all when the input gives every field that "now" would fill. See residual risk R2. | `tests/never_panic.rs` (`to_zone_with_a_hostile_zone`, `clocks_that_misbehave`, `panics_in_user_code_do_not_poison_the_crate`), `tests/security_global.rs`, `tests/security_regressions.rs` (`c1_…`, `c13_…`, `g6_…`) |
| T15 | Data races on settings | Process settings are behind an `RwLock`; scoped overrides are thread-local, each removed by its own guard only. Each public call takes one snapshot. Setters swap the new value in under the lock and drop the old one after releasing it. | `tests/send_sync.rs`, `src/settings.rs` unit tests, `tests/security_global.rs` |
| T16 | Log or terminal injection through error text | Errors repeat at most 120 characters of input, escaped with `escape_debug`: control characters, the backslash and the double quote never appear raw, so echoed input can neither start a line nor close the quotes a message puts around it. This includes zone names from a custom zone. | `tests/never_panic.rs` (`check_error`), `tests/security_regressions.rs` (`c15_…`) |
| T17 | Unicode traps | ASCII grammars use the byte cursor. Strings are cut only at character boundaries (`clippy::string_slice` is denied). Digits are matched against the configured numbering system only. | `tests/never_panic.rs` |
| T18 | Stack exhaustion | No function in library code calls itself (checked by a scan of the source; mutual recursion was not checked by a tool). Parsers and the `from_format` search use loops and an explicit stack. | `tests/never_panic.rs` |
| T19 | Old or altered embedded tzdata | The blob is made by `tools/tzgen`, carries its version (`xtime::TZDB_VERSION`, now `2026e`), and is read by an independent reader in the tests. By default the system database is tried first. | `tests/tzdb_blob.rs`, `tests/roundtrip.rs` |
| T20 | Supply chain | `Cargo.lock` lists one package. `Cargo.toml` has no dependency, target, patch, workspace or lints table and no build script, however such a table is written. The generators in `tools/` are not part of the package. | `tools/check.sh`, `tools/check-selftest.sh` |
| T21 | Timing side channels | Out of scope. xtime is not constant-time. Do not use it to compare secrets. | — |
| T22 | Two readers disagreeing about one string (parser differential) | ISO text with a numeric offset and a `[Zone]` is accepted only when the zone has that offset at that wall time (RFC 9557); `Z[Zone]` is the UTC instant. The same holds for `z` with `Z` in `from_format`. Offset minutes above 59, weekday 0 and week number 0 are refused. `Interval::from_iso` reads the whole text: a second `/` is an error. The lenient Luxon readings need an explicit `strict_offset(false)` or `Disambiguation::LuxonCompat`. | `tests/parse_iso.rs`, `tests/security_regressions.rs` (`c2_…`, `c8_…`, `c10_…`, `c11_…`) |
| T23 | Hostile locale data | `Locale::register` caps every string (256 bytes) and the text of the locale (65 536 bytes for its Gregorian tables, and the same again for each of its at most three calendar entries, which get the same checks), refuses control characters, refuses list, unit, relative-time and join patterns whose placeholders repeat or are malformed, and refuses the tags of built-in locales. | `src/locale/validate.rs` unit tests, `tests/never_panic.rs` (`hostile_locale_data`), `tests/security_regressions.rs` (`c3_…`, `c16_…`, `g3_…`) |
| T24 | Zone confusion by name | Two `IanaZone` values are equal only when name and zone data are equal, so `set_zone` to a zone of the same name with other rules really changes the zone. The zone cache never serves an entry whose name differs in case from the file that the request resolves to. | `tests/security_regressions.rs` (`c6_…`, `c7_…`) |
| T25 | The output calendars | The three tabular Islamic calendars, the Umm al-Qura table and the Julian dates of the Buddhist and Minguo calendars are integer arithmetic on clamped day numbers (saturating or checked, no indexing: the 301-entry table is walked with an iterator). The two astronomical calendars (`islamic`, `islamic-rgsa`) follow ICU's floating-point rule; their two searches are loops with fixed bounds (2 000 days, 64 months), a search that does not end falls back to the tabular date, and the one float-to-integer conversion is the checked `f64_to_i64_trunc`. No input can make a conversion fail, allocate or run long: the cost is a few hundred evaluations of a closed formula at the limits of the range and a handful near the present. | `src/locale/islamic.rs` and `src/locale/calendar.rs` unit tests, `tests/calendar_islamic.rs` (`never_panics_on_any_input`), `tests/calendar_format.rs` (`formatting_never_panics_at_the_limits`), `tests/never_panic.rs` |
| T26 | Zone files planted where a program looks for them without being told to (Windows) | The paths xtime reads on its own, `/etc/localtime`, `/etc/timezone` and the system zoneinfo directories (`/usr/share/zoneinfo` and three more), exist in the code on Unix only (`cfg(unix)`), where only the administrator can write them. On Windows a path with a root but no drive names a file of the current drive, in a directory any user may create (`C:\etc`, `C:\usr`, or the same on removable media): 2026.11.0 read them there, which let one user set another user's system zone, supply zone rules, or make every lookup fail. Now no file is read for the system zone outside Unix (`TZ`, then UTC), a `TZ` value is never a path there, and there is no system zoneinfo directory unless `TZDIR` names one. On Windows `TZDIR` is used only when its text is a drive letter, a root and a path (`C:\zoneinfo`); UNC paths (`\\server\share`, `\\?\UNC\…`), which would make the program connect to a server, verbatim and device paths (`\\?\…`, `\\.\…`), and the forms that depend on the current drive or directory (`\zoneinfo`, `C:zoneinfo`) are treated as unset. The text decides; nothing is opened to find out. See residual risk R11. | `src/zone/system.rs` and `src/zone/db.rs` (unit tests), `tests/zone_windows.rs` (a child process whose current drive holds planted `\etc` and `\usr\share\zoneinfo` trees) |

## 4. Gaps found while writing these notes, and what became of them

The first version of these notes listed eight places where the code did less than the design said. This is their state now. The findings of the independent review (C1 to C20, S1 to S4) are tracked in the "Resolution" section of [`security-review.md`](security-review.md).

| # | Gap | State |
|---|---|---|
| G1 | `TzSource::Embedded` still read `TZ`. | **Closed.** The embedded source is hermetic: `detect_system_zone` returns before the environment is looked at, `Info::features()` does not look at the disk, and zone loading reads neither `TZDIR` nor a file. The system zone is UTC in this mode and `SystemZone::detection()` returns `SystemZoneDetection::Disabled`. A test runs the crate in a child process with hostile `TZ` and `TZDIR` values. |
| G2 | Failed zone lookups are not cached. With the system source each unknown name costs up to four directory listings. | **Open by design**, see section 5a. An attacker must not be able to fill a cache with names that do not exist. Use `TzSource::Embedded` (no file access at all), or limit how many zone names one request may carry. |
| G3 | `Locale::register` checked only the tag. | **Closed.** See T23. A registered locale can no longer replace a built-in one, and its size is capped. The text of a registered locale is still written to output as it is: register locales from your own code only. |
| G4 | `clippy::arithmetic_side_effects` was denied in a few files only. | **Closed.** It is denied for the whole crate (`src/lib.rs`). Four functions in `math.rs` keep unchecked arithmetic under an `#[allow]` with a range proof: `days_from_civil`, `civil_from_days`, `local_ms_from_raw` (in `i128`) and `local_ms_from_civil`. |
| G5 | The output of `Duration::to_format` is linear in the format length, but the factor is large: a value such as 1e308 prints 309 digits per token. | **Open, documented.** A 1 024-byte format with extreme values can produce about 1.3 MB. `DateTime::to_format` stays under about 200 bytes per format byte. Cap durations you accept from outside, or cap the format length yourself. |
| G6 | Every parser and field constructor asked the clock for "now", even when the input gave every field. | **Closed as far as cheaply possible.** The clock is not called when the largest unit of the reading (year, or week year) is given, unless `Disambiguation::LuxonCompat` needs the current offset of a zone whose offset changes. It is still called when "now" fills a field (`from_iso("09:24")`), and then a panicking clock still panics the call; the nesting counter and the scope list are restored on unwind. |
| G7 | A default locale with an unsupported calendar (for example `ja-u-ca-japanese`) made every parser and fallible constructor return `UnsupportedCalendar`. | **Closed.** `Settings::set_default_locale`, `set_default_locale_from_env` and `SettingsOverride::locale` remove a `-u-ca-` keyword xtime does not have before they store the tag. A per-call locale option still reports the error to the caller that passed it. |
| G8 | `Interval` and `Info` were not implemented when the notes were first written. | **Closed.** Both are implemented and covered by `tests/never_panic.rs`. |

## 5. Limits

All limits are constants in `src/limits.rs` (the last five rows are local constants in the named file). Input over a text limit gives `Error::InputTooLong` or `Error::Unparsable`. It is never truncated silently, with two documented exceptions, both in methods that return a plain `String` and so cannot report it: `DateTime::to_format`, `Duration::to_format`, `Interval::to_format` and `DateTime::expand_format` use the first 1 024 bytes of the format, and `Interval::to_format_with` uses the first 64 bytes of the separator. `DateTime::to_format_with` returns `InputTooLong` instead.

| Limit | Value | Applies to |
|---|---|---|
| `MAX_TS` | ±8 640 000 000 000 000 ms | every instant (years −271 821 to 275 760) |
| `MAX_OFFSET_SECS` | ±359 999 s (under 100 h) | every UTC offset any zone may report |
| `MAX_FIXED_OFFSET_MIN` | ±5 999 min (`UTC+99:59`) | fixed-offset zones; in text the minutes of an offset are 00 to 59 |
| `MAX_LOCAL_MS` | `MAX_TS` + 100 h | local wall-clock values |
| `MAX_TEXT_INPUT` | 1 024 bytes | ISO, RFC 2822, HTTP, SQL, ISO duration, zone specifier |
| `MAX_INTERVAL_INPUT` | 2 049 bytes | ISO interval text |
| `MAX_FORMAT_INPUT` | 2 048 bytes | text given to `from_format` |
| `MAX_FORMAT_STRING` | 1 024 bytes | format string of `from_format`, `to_format`, `TokenParser` |
| `MAX_PARSE_TOKENS` | 256 | tokens in one parse format |
| `MAX_ZONE_NAME` | 255 bytes | IANA zone name |
| `MAX_ZONE_COMPONENTS` | 4 | `/`-separated parts of a zone name |
| `MAX_LOCALE_TAG` | 64 bytes | locale tag |
| `MAX_TZIF_FILE` | 1 048 576 bytes | TZif file or byte slice |
| `MAX_TZIF_TRANSITIONS` | 4 096 | transitions in a TZif block |
| `MAX_TZIF_TYPES` | 256 | local time types in a TZif block |
| `MAX_TZIF_ABBREV_BYTES` | 1 024 bytes | abbreviation text in a TZif block |
| `MAX_TZIF_FOOTER` | 256 bytes | POSIX TZ footer of a TZif file |
| `MAX_ZONE_CACHE` | 2 048 entries | zone cache |
| `MAX_LOCALES` | 1 024 entries | locale registry |
| `MAX_LOCALE_STRING` | 256 bytes | one name or pattern of a registered locale |
| `MAX_LOCALE_DATA` | 65 536 bytes | all text of the Gregorian tables of one registered locale, and of each of its calendar entries (`LocaleData::calendars`, at most three) |
| `MAX_SEPARATOR` | 64 bytes | separator of `Interval::to_format_with` |
| `MAX_ENV_VALUE` | 4 096 bytes | one environment variable |
| `MAX_ERROR_ECHO` | 120 characters | input repeated in an error |
| `MAX_DURATION_UNIT_FOR_MATH` | 9.0e15 | a duration value added to a `DateTime` |
| `MAX_MATH_YEAR` | ±400 000 | year accepted by the day-number functions |
| `STEP_BUDGET` (`parse/tokens.rs`) | 4 000 000 steps | one `from_format` search |
| `MAX_SCOPE_DEPTH` (`settings.rs`) | 1 024 | nested `Settings::scoped` guards per thread |
| `MAX_CLOCK_DEPTH` (`settings.rs`) | 8 | nested calls of a custom clock per thread |
| `MAX_DIR_ENTRIES` (`zone/db.rs`) | 4 096 | entries read from one zoneinfo directory |
| `MAX_SEGMENTS` (`zone/iana.rs`) | 64 | periods of constant offset examined around one local time (see below) |

`MAX_SEGMENTS`: to map a wall time to instants, `IanaZone` walks the periods of constant offset in the 52 hours around it. A real zone has at most three there. A hostile TZif file may have thousands (4 096 transitions one second apart). The walk stops after 64 periods; for such a file the answer may then be `Unique` for a wall time that really occurs more often. Every answer is still in range and self-consistent (the instant it names does show that wall time with that offset), and the cost per lookup stays bounded.

## 5a. Caches

| Cache | Holds | Bound | When it is emptied |
|---|---|---|---|
| Zone cache | parsed zones, one entry per source, directory and canonical zone name | 2 048 entries; when full, further zones are loaded on every use and not stored | `Settings::reset_caches()` or `IanaZone::reset_cache()` |
| Spelling map | for a request in another spelling than the canonical one (`america/new_york`): the canonical name that exact spelling resolved to, per source and directory | 2 048 entries; when full, further spellings are resolved through the directory on every use | the same calls |
| System-zone detection | the detected zone per tz source, `TZ` value and `TZDIR` value | 16 entries, then cleared | the same calls |
| Locale registry | registered locales | 1 024 entries of at most 4 × 65 536 bytes of text (the Gregorian tables and three calendar entries) | never (a tag can be registered again, which replaces its data) |

Things to know:

- **No negative caching.** A name that does not resolve is looked up again every time. With `TzSource::Auto`, `System` or `Dir` that is up to four directory listings per lookup (measured: 2 000 failed lookups in about 0.13 s on the system source, 0.8 ms on the embedded one). This is deliberate: remembering failures would let anyone who can send zone names fill the cache. If zone names come from outside, use `TzSource::Embedded` or cap the number of names per request.
- **Only the canonical spelling is a key of the zone cache.** `Europe/Paris` is answered from the cache at once. `europe/paris` is resolved to its canonical spelling by listing the directories (no file is read or parsed again) the first time; that answer is kept in the spelling map under the exact text that was asked for, and later requests in the same spelling go straight to the cached zone. An entry of the spelling map is written only after the source itself resolved that spelling, and it is used only while the zone it names is cached. So what a name means never depends on what was loaded before, also in a directory whose entries differ only in case: `Zone/ALPHA` and `Zone/Alpha` are two keys, and a third spelling always means the one a fresh resolution picks (the smallest matching entry). Like the zone cache, the map does not notice a change of the directory until the caches are reset.
- **Only successful resolutions are remembered**, in both maps. A spelling that does not resolve is never stored.
- **`TzSource::Auto` does not hide a damaged system file.** The embedded database is asked only when the system has no such zone or no database at all. A system file that is there but malformed, too large or unreadable is the error you get.
- **No refresh.** A cached zone is not re-read when the file changes. A long-running process keeps the rules it loaded until `Settings::reset_caches()` is called; call it after a tzdata update if you rely on system files.
- **A full cache does not evict.** With more than 2 048 distinct zones (a `Dir` source with that many files, or many distinct directories) the later ones are read and parsed on every use. Real databases have about 600 names.
- `Info::available_zones()` walks the directory tree on every call (a few milliseconds); it is not cached.
- Values in these caches are dropped only after the cache lock is released.

## 5b. Scoped settings

`Settings::scoped` pushes an override for the current thread and returns a guard. Each guard removes exactly its own override when dropped, in whatever order guards are dropped. Three hazards remain, all documented on `SettingsGuard`:

- **Depth cap.** At most 1 024 scopes are active per thread. A scope past the cap is not installed; `SettingsGuard::is_active()` returns `false` for it. Code that must not run with the wrong settings should check it.
- **Leaked guards.** `std::mem::forget(guard)` keeps the override on that thread for as long as the thread lives. On a thread pool the next job on that thread inherits the zone, locale, clock and tz source.
- **Async code.** The override belongs to the thread, not to the task. A guard held across an `.await` on a single-threaded executor is seen by every other task that runs on that thread until the guard drops. (The guard is not `Send`, which rules out the multi-threaded case at compile time.) Do not hold a guard across an `.await`; pass `DateTimeOptions` per call.

## 6. Running without files and environment

For a service that handles untrusted input, pin everything at start-up:

```rust
use xtime::{Settings, TzSource};

fn main() -> Result<(), xtime::Error> {
    Settings::set_tz_source(TzSource::Embedded); // no zoneinfo files, no TZ, no TZDIR
    Settings::set_default_zone("utc")?;          // say which zone "local" means
    Settings::set_default_locale(Some("en-US")); // no host locale (the default anyway)
    // … start serving …
    Ok(())
}
```

The first line alone makes xtime hermetic: with `TzSource::Embedded` it opens and lists no file and reads no environment variable, anywhere (zone loading, system-zone detection, `Info::features()`, `Info::available_zones()`). The system zone is then UTC and `SystemZone::detection()` returns `SystemZoneDetection::Disabled`; the second line states the default zone explicitly instead of relying on that. This needs the `embedded-tzdb` feature (on by default); without it only UTC, fixed offsets and zones you build from bytes or POSIX TZ strings exist in this mode.

Keep the strict defaults for text from outside: do not set `strict_offset(false)` or `Disambiguation::LuxonCompat` on such input (T22).

Tests can do the same for one thread with `Settings::scoped(SettingsOverride::builtin().tz_source(TzSource::Embedded).zone("utc")?)`.

Do not call `Settings::set_default_locale_from_env()` in such a service.

## 7. Rules the build enforces

`tools/check.sh` fails when any of these is broken. The list says what the script really looks at, including where a check is a text search and where it relies on clippy.

**What "library code" means.** Every line under `src/` that is not a `//` comment line and not inside a test module. A test module must have exactly this shape, at column 0 and at the end of its file: a blank line, `#[cfg(test)]` alone on its line, `mod <name> {` on the next, lines that are blank or indented, a closing `}`. After it only comments and further such modules may follow. Any other use of a column-0 `#[cfg(test)]`, an unindented line inside the module, code after it, a module that is never closed, and `rustfmt::skip` in or after a test module are failures, so nothing can sit behind a `#[cfg(test)]` line and escape the rules below. (Together with `cargo fmt --check`, which fixes the layout, this makes the boundary sound; without rustfmt the layout rules alone still catch the known tricks.)

1. **No dependencies and no build script.**
   - `Cargo.lock` lists one package.
   - `Cargo.toml`, with comments removed, does not contain the word `dependencies` anywhere (so not as an indented header, a dotted key, a target-specific or dev- or build- table), and has no `target`, `patch`, `replace`, `workspace` or `lints` table.
   - There is no `build.rs`, no `build =` or `links =` key, no `proc-macro`.
   - There is no `.cargo/config(.toml)`, `clippy.toml` or `rustfmt.toml` that could change what the lints or the formatter do.
2. **Forbidden words in library code.** Each is matched as a whole word on the whole line, so it is found as a method call, as a path (`Option::unwrap(x)`), in a `use` list with renames, as a raw identifier, and inside a string too (reword the string): `unsafe`; `unwrap`; `expect` (also as the `#[expect]` attribute); `panic`, `panic_any`, `resume_unwind`; `todo`; `unimplemented`; `unreachable`; `assert`, `assert_eq`, `assert_ne` and their `debug_` forms; `process`, `exit`, `abort`.
3. **The lint block.** `src/lib.rs`, with comments and white space removed, contains `#![forbid(unsafe_code)]` and exactly one `#![cfg_attr(not(test),deny(...))]` whose list holds `clippy::unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `string_slice`, `cast_possible_truncation`, `cast_sign_loss`, `cast_possible_wrap` and `arithmetic_side_effects`. A changed level (`allow(`, `warn(`), a changed condition, a missing or commented-out lint fails, and the pass line is printed only when nothing is missing.
4. **No unlisted lint allowance.** Every `allow(...)` or `expect(...)` in library code that names a `clippy::` lint or group (or `warnings`, `unsafe_code`, `arithmetic_overflow`, `unconditional_panic`) must be listed in `tools/clippy-allow.txt` with its file and count. The attribute is found when it runs over several lines, sits inside `cfg_attr`, applies to a module, or has other lints before the clippy one. The list has three entries (seven attributes): the two seven-argument constructors, the four day-number functions of `math.rs`, and the one float-to-integer conversion. A stale or wrong entry fails as well.
5. **Slice indexing, string slicing, narrowing `as` casts and unchecked integer arithmetic** have no text form to search for. They are denied by the clippy lints of rule 3, and rules 3 and 4 together make sure those lints cannot be switched off quietly. This part therefore needs clippy to run (rule 9).
6. **Range proofs.** Every allowance of `clippy::arithmetic_side_effects` has a `// Range proof:` comment in the comment block directly above it.
7. **The environment.** The word `env` appears only in `src/util/mod.rs` (the one compile-time `env!("CARGO_PKG_VERSION")` of `src/lib.rs` excepted). `util::env_var` and `util::env_is_set` are used only in `settings.rs`, `zone/system.rs` and `zone/db.rs`.
8. **Embedded files.** `include_bytes!` appears only in `zone/embedded.rs`; `include!` and `include_str!` do not appear. `src/zone/data/tzdb.bin` matches the SHA-256 recorded in `src/zone/data/tzdb.bin.sha256`.
9. **Builds, tests and tools.** `cargo build` and `cargo test` pass with and without default features, `cargo doc` with warnings denied, `cargo clippy --all-targets` with warnings denied (both feature sets), and `cargo fmt --check`. A clippy or rustfmt that is not installed is a **failure**. With `--allow-missing-tools` it is reported instead, and the last line of the output then reads "the checks that ran passed; NOT RUN: …" and never "all checks passed". The same holds for `--no-cargo`, which skips this rule altogether.

With `--release` the script also requires that no stub is left and runs **`tools/check-selftest.sh`**. The self-test copies the sources, applies one evasion at a time (more than fifty: the multi-line and nested `allow` attributes, `Option::unwrap(x)`, braced `use std::env::{…}` and `use std::process::{…}` lists, a weakened or shortened lint block, the fake test module, indented and dotted dependency tables, a changed data file, a missing clippy) and requires `check.sh` to fail with the message of the rule in question each time. A rule that stops catching its evasion fails the release check.

What the script does **not** prove: that a word check cannot be defeated by something that is not in the list above (a macro from a dependency cannot exist, since there are no dependencies; a local `macro_rules!` that spells a forbidden name has to contain the name); that code inside a block comment is harmless (it is not compiled); and anything about behaviour. Behaviour is the job of the tests.

Rules that are kept by review and by tests, not by a tool:

10. Every text entry point checks its length limit first.
11. No recursion on input. Every loop is bounded by a limit or by the input length.
12. No allocation sized by an unchecked input number.
13. Zone names pass `validate_zone_name` before any file or index access.
14. Locks recover from poisoning and are never held across a callback or a file read. A user-owned value (clock closure, custom zone, override) is never dropped while a lock or a borrow of the scope list is held: it is swapped out and dropped afterwards.
15. `TzSource::Embedded` reaches neither `util::env_var`, `util::env_is_set` nor `std::fs`.
16. Errors repeat at most 120 escaped characters of input.
17. Every new public function gets an entry in `tests/never_panic.rs` and in `tests/api_surface.rs`.

## 8. Residual risks

| # | Risk | Why it remains |
|---|---|---|
| R1 | A race on the zoneinfo directory. Someone who can write there may swap a file between the checks and the open. | The open handle is verified after opening (T11), which closed the race the review reproduced. What is left: (a) the verification itself compares the handle with the name in several steps, and on a system without `/proc` (macOS, BSD, a Linux without procfs) an attacker who wins two precisely timed swaps of a *parent directory* in a row could pass the name checks while the handle is elsewhere; on Linux with `/proc` the kernel's own path of the handle is checked as well. (b) A hard link inside the root to a file outside it is a regular file inside the root and is read; creating one needs write access to the root and, on most systems, ownership of the target. (c) Outside Linux on x86, x86-64, arm, aarch64 and riscv64, files are opened without `O_NONBLOCK` (the flag's value is not verified for other targets), so a FIFO swapped in between the pre-check and the open blocks that call until a writer appears. (d) On Windows the device and inode comparison does not exist; only the name checks and the handle's file type and size apply. Whoever can do any of this already controls the time zone data. `TzSource::Embedded` removes the file system altogether. |
| R2 | Your own callbacks. A custom zone, clock, `map_units` closure or plural rule may panic, block, or (a custom zone) return a huge name. | xtime checks numbers it gets back, holds no lock while your code runs or is dropped, and recovers its locks after a panic, but the panic still reaches your caller. Text from a registered locale is capped and shape-checked but otherwise written out as it is. |
| R3 | CPU cost per call is bounded, not small. One worst-case `from_format` call uses up to 4 000 000 search steps. | Use a prepared `TokenParser` with formats you wrote yourself. Limit request rates when callers may choose the format. |
| R4 | Stale time zone data. The embedded snapshot is as old as the release. | The default source tries the system database first. A new tzdata release is published as a patch release. |
| R5 | Results that differ from what a person expects around clock changes. By default a wall time that happens twice gives the earlier instant, and a wall time that does not exist moves forward. | Use `Disambiguation::Reject` where a wrong guess would matter. Text that carries its offset (`…-05:00[America/New_York]`) is exact. |
| R6 | Timing. Run time depends on the input. | Out of scope (T21). |
| R7 | Lenient modes. `strict_offset(false)` and `Disambiguation::LuxonCompat` read text the way Luxon does: an offset that contradicts the `[Zone]` is ignored. | They exist for parity and for data written by Luxon. They are never the default; do not enable them for input you do not trust. |
| R8 | Thread-scoped settings leak to whatever shares the thread (a forgotten guard, a guard held across `.await`). | Inherent in thread-local overrides; see section 5b. |
| R10 | The setting `LuxonReference::Release372` makes two parsers more lenient, as the published Luxon 3.7.2 is: `from_format` accepts a 12-hour value outside 1 to 12 next to a meridiem (`13:07 PM` is 13:07), and `Interval::from_iso` fills what the end leaves out from the clock. It also makes zone names case-sensitive for equality (`america/new_york` is not equal to `America/New_York`). | The default is `LuxonReference::Master`. The setting changes none of the security defaults: an offset that contradicts a `[Zone]`, offset minutes above 59, weekday 0, week 0 and a second `/` in interval text are errors under both references; the length limits, the zone-name checks and the bounded parsing time do not depend on it. Do not compare zones by name across the two references. |
| R9 | Luxon-compatible quirks that remain in parsers: ISO durations `P`, `PT`, `-P`, `P1YT` and `PT1.-5S` are accepted, and `Duration::from_iso_time("99:99:99")` is not range-checked. | Parity with Luxon; the results are finite and well defined. Validate ranges yourself if the text comes from outside. |
| R11 | Windows: what a drive letter stands for. `TZDIR` is accepted when it starts with a drive letter, and xtime cannot tell from the text whether that letter is a local disk, a mapped network drive or a `subst` alias. | Telling them apart needs calls std does not offer. Whoever sets `TZDIR` in the environment of a program chooses its zone data anyway (section 2); the check only keeps a value from reaching the network by its own form. Use `TzSource::Embedded`, or `TzSource::Dir` with a path of your own, when the environment is not yours. Also on Windows: the zone setting of the system is not read, so a program without `TZ` and without a default zone works in UTC. |

## 9. How to test this yourself

```sh
bash tools/check.sh --release             # everything, as CI runs it (fails without clippy or rustfmt)
bash tools/check-selftest.sh -v           # the script against every known way around its rules
cargo test --test never_panic             # 20 000 iterations per loop
XTIME_TEST_ITERS=400000 cargo test --test never_panic --test roundtrip
XTIME_TEST_SEED=12345 cargo test --test never_panic --test roundtrip
```

A failure prints the seed, the iteration and the input, so it can be replayed.

## 10. Reporting a vulnerability

Please do not open a public issue for a security problem.

1. Use the private vulnerability reporting feature of the repository host, or the private contact listed in the repository metadata.
2. Include the xtime version, the enabled features, a minimal input that shows the problem, and what you saw (panic message, hang, wrong value).
3. You can expect an acknowledgement, a fix or a mitigation in a patch release, and credit in the release notes if you want it.

A panic, a hang, unbounded memory use, a read outside the zoneinfo directory, or a silently wrong date on any input counts as a vulnerability. Behaviour of your own callbacks (R2) does not.
