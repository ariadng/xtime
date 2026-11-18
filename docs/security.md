# xtime security notes

This file says what xtime protects against, how, where the protection stops, and how to use the crate when its input comes from people you do not trust.

Version described: xtime 2026.11.0.

## 1. What is protected

- **Availability of your process.** No input should make xtime crash, hang, or use memory without limit.
- **Correct results.** No input should make xtime return a date that silently wrapped around or is out of range.

## 2. Who the attacker is

The attacker is assumed to control any of these:

- every string, number, format string, zone name, and locale tag you pass to xtime;
- the bytes you pass to `IanaZone::from_tzif_bytes`, and the files under the directory named by `TZDIR`;
- the environment variables `TZ`, `TZDIR`, `LANG`, `LC_ALL`, `LC_TIME`.

Code that you write yourself and hand to xtime (a custom zone, a custom clock, a closure, a registered locale) is "semi-trusted". xtime checks the values it returns, but it cannot stop it from panicking, blocking, or returning very large strings.

## 3. Threats and what the code does

Each row was checked against the source. "Tested by" names the test file that exercises it.

| # | Threat | What the code does | Tested by |
|---|---|---|---|
| T1 | Memory unsafety | `#![forbid(unsafe_code)]` in `src/lib.rs`. No dependencies, no FFI, no build script, no procedural macros. | `tools/check.sh` |
| T2 | Panic on hostile input | Library code has no `unwrap`, `expect`, `panic!`, `unreachable!`, slice indexing, or string slicing. Clippy lints deny them and `tools/check.sh` also greps for them. Parsers read through a bounds-checked byte cursor. | `tests/never_panic.rs`, `tests/parse_never_panic.rs` |
| T3 | Integer overflow giving a wrong date | Every `DateTime` holds an instant within ±8 640 000 000 000 000 ms and an offset within ±100 h. Local fields are assembled in `i128` and range-checked. `clippy::arithmetic_side_effects` is denied in `zone/tzif.rs`, `zone/posix.rs`, `parse/*` and `datetime/resolve.rs`. Tests run with overflow checks on. See gap G4. | `tests/never_panic.rs`, `tests/roundtrip.rs`, `tests/math.rs` |
| T4 | Float abuse (NaN, infinity, 1e308) | `Duration` values are always finite: constructors, `plus`, `minus`, `set` and `map_units` refuse a NaN or infinite result. There is one float-to-integer helper, and it refuses anything beyond ±9.0e15. No narrowing `as` casts. | `tests/never_panic.rs` |
| T5 | CPU exhaustion by a date string | A length cap is checked before any parsing (1 024 bytes; see section 5). The ISO, RFC 2822, HTTP, SQL, duration and POSIX TZ parsers are hand-written, single pass, without a regular-expression engine. | `tests/never_panic.rs` (`worst_case_fixed_grammars_are_bounded`) |
| T6 | CPU exhaustion by a format string in `from_format` | Caps on the format (1 024 bytes), the token count (256) and the input (2 048 bytes). The search is memoized and stops after 4 000 000 steps. The slowest case found took about 0.1 s in a debug build. | `tests/never_panic.rs` (`worst_case_from_format_is_bounded`) |
| T7 | Output much larger than the input | `to_format` cuts the format at 1 024 bytes. Each token writes a bounded amount. Macro tokens expand once. See gap G5 for the size of the bound. | `tests/never_panic.rs` (`format_strings_never_panic`) |
| T8 | Memory exhaustion by interval splitting | `split_by` and `divide_equally` are declared as lazy iterators. See gap G8. | `tests/never_panic.rs` (`interval_entry_points_never_panic`) |
| T9 | Hostile TZif data | The size is capped at 1 MiB before parsing. Every count is limited before memory is reserved. Transitions must be sorted, indexes in range, offsets within ±100 h. Files with leap-second records are refused. The footer is capped at 256 bytes. | `tests/tzif_hostile.rs`, `tests/never_panic.rs` |
| T10 | Path traversal through a zone name | Every name goes through `zone::db::validate_zone_name` before any file or index access: 1 to 255 bytes, at most 4 components, each 1 to 64 bytes of `[A-Za-z0-9._+-]`, not starting with `.` or `-`. So no `..`, no absolute path, no backslash, no colon, no NUL. `localtime`, `posixrules`, `posix/…`, `right/…`, `*.tab`, `*.zi`, `*.list` are refused. | `tests/tzif_hostile.rs`, `tests/never_panic.rs` |
| T11 | Symbolic link out of the zoneinfo directory, or a special file inside it | The canonical path of every directory on the way and of the file must stay under the canonical root. Only a regular file is opened; its size is checked before and after opening; the read is bounded. See residual risk R1. | `tests/tzif_hostile.rs` |
| T12 | Hostile environment | The environment is read in one helper (`util::env_var`), which refuses values over 4 096 bytes, values that are not UTF-8, and values with a NUL. `TZ` and `TZDIR` are read only to find zones; `LANG`, `LC_ALL`, `LC_TIME` only when you call `Settings::set_default_locale_from_env()`. `TZDIR` must be an absolute, existing directory. A `TZ` value goes through the zone-name check or the POSIX TZ parser. See gap G1. | `tests/zone_system.rs` |
| T13 | Caches that grow without limit | Zone cache: successful loads only, at most 2 048 entries, then it stops growing. Locale registry: at most 1 024 entries. System-zone cache: 16 entries, then cleared. Scoped settings: at most 1 024 nested scopes per thread. See gaps G2 and G3. | `tests/never_panic.rs` |
| T14 | Custom zone or clock that misbehaves | Every offset from a zone is checked against ±100 h; a bad one gives `Error::InvalidZoneOffset`. The clock value is clamped to the valid range. Local-time resolution makes at most six zone calls and never loops on their results. No lock is held while your code runs, so it may call xtime again. Locks recover from poisoning. A clock that asks xtime for the time is answered by the system clock after eight nested calls, so it cannot exhaust the stack. See residual risk R2. | `tests/never_panic.rs` (`to_zone_with_a_hostile_zone`, `clocks_that_misbehave`, `panics_in_user_code_do_not_poison_the_crate`) |
| T15 | Data races on settings | Process settings are behind an `RwLock`; scoped overrides are thread-local. Each public call takes one snapshot. | `tests/send_sync.rs`, `src/settings.rs` unit tests |
| T16 | Log or terminal injection through error text | Errors repeat at most 120 characters of input, escaped with `escape_debug`, so control characters never appear raw. This includes zone names from a custom zone. | `tests/never_panic.rs` (`check_error`) |
| T17 | Unicode traps | ASCII grammars use the byte cursor. Strings are cut only at character boundaries (`clippy::string_slice` is denied). Digits are matched against the configured numbering system only. | `tests/never_panic.rs` |
| T18 | Stack exhaustion | No function in library code calls itself (checked by a scan of the source; mutual recursion was not checked by a tool). Parsers and the `from_format` search use loops and an explicit stack. | `tests/never_panic.rs` |
| T19 | Old or altered embedded tzdata | The blob is made by `tools/tzgen`, carries its version (`xtime::TZDB_VERSION`, now `2026e`), and is read by an independent reader in the tests. By default the system database is tried first. | `tests/tzdb_blob.rs`, `tests/roundtrip.rs` |
| T20 | Supply chain | `Cargo.lock` lists one package. The generators in `tools/` are not part of the package. | `tools/check.sh` |
| T21 | Timing side channels | Out of scope. xtime is not constant-time. Do not use it to compare secrets. | — |

## 4. Gaps found while writing these notes

These are places where the code does less than the design documents say, or where a limit is wider than you might expect.

| # | Gap | Effect | What to do |
|---|---|---|---|
| G1 | `TzSource::Embedded` still reads `TZ`. The design calls this mode "no environment access", but system-zone detection reads `TZ` in every mode (a zone name or a POSIX TZ string; a path is ignored). | Someone who controls `TZ` chooses the default zone, even in the embedded mode. No file is read and no crash is possible. | Set a default zone as well (section 6). |
| G2 | Failed zone lookups are not cached (by design, so that an attacker cannot fill the cache). With the system source, each unknown name costs up to four directory listings. | Many unknown names mean many small reads of the zoneinfo directory. | Use `TzSource::Embedded`, or limit how many zone names one request may carry. |
| G3 | `Locale::register` checks only the tag. The strings inside the data may be any size, and a registered locale replaces a built-in one with the same tag for the whole process. | A component that may register locales controls the output of every other component, and its size. | Register locales only from your own code, at start-up. |
| G4 | `clippy::arithmetic_side_effects` is not denied in `math.rs` (the design says it is), nor in `duration/*`, `datetime/arith.rs`, `datetime/diff.rs` and `format/*`. The arithmetic there relies on range comments and on `i128`, `f64` or checked operations. | A missed case would show as a panic in a debug build and as a wrapped value in a release build with overflow checks off. The never-panic and round-trip tests found none in 400 000 iterations per property. | If you want certainty in release builds, set `overflow-checks = true` in your profile. |
| G5 | The output of `Duration::to_format` is linear in the format length, but the factor is large: a value such as 1e308 prints 309 digits per token. | A 1 024-byte format with extreme values can produce about 1.3 MB. `DateTime::to_format` stays under about 200 bytes per format byte. | Cap durations you accept from outside, or cap the format length yourself. |
| G6 | Every parser and field constructor asks the clock for "now" (as Luxon does), even when the input gives every field. | A custom clock runs on each of these calls. If it panics, the call panics. | Keep custom clocks cheap and panic-free. |
| G7 | A default locale with an unsupported calendar (for example `ja-u-ca-japanese`) makes every parser and fallible constructor return `UnsupportedCalendar`. | If the default locale is set from user input, one bad tag stops all parsing. | Do not set the process default locale from untrusted input. Pass the locale per call instead. |
| G8 | `Interval` and `Info` were not yet implemented in the tree these notes were written against. | Row T8 could not be checked against code. The never-panic tests already call every `Interval` entry point and assert that splitting is lazy and always advances. | Re-run `tests/never_panic.rs` after the interval package is merged. |

## 5. Limits

All limits are constants in `src/limits.rs` (the last four rows are local constants in the named file). Input over a text limit gives `Error::InputTooLong` or `Error::Unparsable`. It is never truncated silently, with one exception: `to_format` cuts its format string at the limit.

| Limit | Value | Applies to |
|---|---|---|
| `MAX_TS` | ±8 640 000 000 000 000 ms | every instant (years −271 821 to 275 760) |
| `MAX_OFFSET_SECS` | ±359 999 s (under 100 h) | every UTC offset any zone may report |
| `MAX_FIXED_OFFSET_MIN` | ±5 999 min (`UTC+99:59`) | fixed-offset zones |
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
| `MAX_ENV_VALUE` | 4 096 bytes | one environment variable |
| `MAX_ERROR_ECHO` | 120 characters | input repeated in an error |
| `MAX_DURATION_UNIT_FOR_MATH` | 9.0e15 | a duration value added to a `DateTime` |
| `MAX_MATH_YEAR` | ±400 000 | year accepted by the day-number functions |
| `STEP_BUDGET` (`parse/tokens.rs`) | 4 000 000 steps | one `from_format` search |
| `MAX_SCOPE_DEPTH` (`settings.rs`) | 1 024 | nested `Settings::scoped` guards per thread |
| `MAX_CLOCK_DEPTH` (`settings.rs`) | 8 | nested calls of a custom clock per thread |
| `MAX_DIR_ENTRIES` (`zone/db.rs`) | 4 096 | entries read from one zoneinfo directory |

## 6. Running without files and environment

For a service that handles untrusted input, pin everything at start-up:

```rust
use xtime::{Settings, TzSource};

fn main() -> Result<(), xtime::Error> {
    Settings::set_tz_source(TzSource::Embedded); // no zoneinfo files, no TZDIR
    Settings::set_default_zone("utc")?;          // no TZ lookup (gap G1)
    Settings::set_default_locale(Some("en-US")); // no host locale (the default anyway)
    // … start serving …
    Ok(())
}
```

With these three lines xtime reads no file and no environment variable. This needs the `embedded-tzdb` feature (on by default); without it only UTC and fixed offsets exist in this mode.

Tests can do the same for one thread with `Settings::scoped(SettingsOverride::builtin().tz_source(TzSource::Embedded).zone("utc")?)`.

Do not call `Settings::set_default_locale_from_env()` in such a service.

## 7. Rules the build enforces

`tools/check.sh` fails when any of these is broken:

1. No `unsafe`, no dependencies, no build script. `Cargo.lock` lists one package.
2. No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, `assert!`, slice indexing, or string slicing in library code.
3. No narrowing `as` casts (`cast_possible_truncation`, `cast_sign_loss`, `cast_possible_wrap` are denied). One exception exists, in the float-to-integer helper, with a range proof.
4. The environment is read only through `util::env_var`, and only from `settings.rs`, `zone/system.rs` and `zone/db.rs`.
5. `include_bytes!` appears only in `zone/embedded.rs`; `include!` and `include_str!` do not appear.
6. `cargo build`, `cargo test`, `cargo doc` (warnings denied), `cargo clippy --all-targets` (warnings denied) and `cargo fmt --check` pass with and without default features.

Rules that are kept by review and by tests, not by a tool:

7. Every integer step on a value that comes from input is checked, or done in `i128` with a final range check, or carries a one-line range proof.
8. Every text entry point checks its length limit first.
9. No recursion on input. Every loop is bounded by a limit or by the input length.
10. No allocation sized by an unchecked input number.
11. Zone names pass `validate_zone_name` before any file or index access.
12. Locks recover from poisoning and are never held across a callback or a file read.
13. Errors repeat at most 120 escaped characters of input.
14. Every new public function gets an entry in `tests/never_panic.rs` and in `tests/api_surface.rs`.

## 8. Residual risks

| # | Risk | Why it remains |
|---|---|---|
| R1 | A race on the zoneinfo directory: someone who can write there may swap a file between the check and the read. | That person already has administrator-level control of time zone data. `TzSource::Embedded` removes the file system. |
| R2 | Your own callbacks. A custom zone, clock, `map_units` closure or plural rule may panic, block, or return huge strings. | xtime checks numbers it gets back, and recovers its locks after a panic, but the panic still reaches your caller, and text from a custom zone or a registered locale is written out as it is. |
| R3 | CPU cost per call is bounded, not small. One worst-case `from_format` call uses up to 4 000 000 search steps. | Use a prepared `TokenParser` with formats you wrote yourself. Limit request rates when callers may choose the format. |
| R4 | Stale time zone data. The embedded snapshot is as old as the release. | The default source tries the system database first. A new tzdata release is published as a patch release. |
| R5 | Results that differ from what a person expects around clock changes. By default a wall time that happens twice gives the earlier instant, and a wall time that does not exist moves forward. | Use `Disambiguation::Reject` where a wrong guess would matter. |
| R6 | Timing. Run time depends on the input. | Out of scope (T21). |

## 9. How to test this yourself

```sh
bash tools/check.sh                       # everything, as CI runs it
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
