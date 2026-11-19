# xtime security review

Independent review of the tree at "Merge Interval and Info" (`e958033`), Linux x86-64, rustc/clippy 1.97.
Nothing in `src/` was changed. Probe code is in `docs/security-review-probes/` (copy a file into `tests/` to run it; `zz_probe7.rs` and `zz_probe11.rs` deliberately hang or abort the test process).

## Summary

No memory-safety problem, no panic and no arithmetic overflow was found from any text, byte or number input. A 400 000-iteration extreme-value run over the DateTime, Duration and Interval APIs in a debug build (overflow checks on) produced no panic and no call slower than 50 ms. The TZif parser, POSIX TZ evaluator, zone-name check and path checks held up against every hostile input tried, except for one race (C4).

What was found is mostly at the edges where user code, global state or lenient Luxon-compatible parsing meet:

| ID | Severity | Finding |
|----|----------|---------|
| C1 | Medium | Replacing a custom clock or default zone drops user code under the settings write lock; a re-entrant `Drop` hangs every thread of the process for good |
| C2 | Medium | ISO text with both an offset and a `[zone]` silently ignores the offset by default: valid RFC 9557 strings give an instant that is off by an hour or more |
| C3 | Low–Medium | A registered locale's list pattern expands exponentially in `Duration::to_human`: a 25-byte pattern gives 11.9 MB, a slightly longer one aborts the process (OOM) |
| C4 | Low | Symlink-swap race lets a zone file outside the `TzSource::Dir` / `TZDIR` root be read |
| C5 | Low | `TzSource::Embedded` is documented as "no file access, no environment access" but reads `TZ`; `Info::features()` reads `TZDIR` and stats the disk |
| C6 | Low | Zones compare by kind and name only: `set_zone` to a different zone with the same name is a silent no-op |
| C7 | Low | Zone cache key is lower-cased while the directory lookup prefers exact case: with case-colliding files the zone returned depends on load order |
| C8 | Low | `Interval::from_iso` ignores everything after a second `/` |
| C9 | Low | `Settings::scoped` guards dropped out of order silently remove live inner scopes; scopes past depth 1024 are silently ignored; a forgotten guard leaks |
| C10 | Low | Offsets accept minutes 60–99 and hours to 99 (`+05:99` is read as +06:39) |
| C11–C20 | Info | See below |

## Confirmed findings

### C1 (Medium) User `Drop` code runs under the global settings write lock: permanent process-wide hang

Location: `src/settings.rs:252` (`set_now`), `:261` (`reset_now`), `:290` (`set_default_zone`), `:488` (`reset`).

Each of these assigns into `write_lock(&GLOBAL)`; the previous `Clock::Custom(Arc<dyn Fn>)` or custom `TimeZone` is dropped while the guard is alive. If dropping it runs code that reads the settings (anything: `Settings::now()`, `DateTime::now()`, a log line with a timestamp), that thread blocks on the lock it holds. Every other thread then blocks on its next xtime call, because nearly every entry point calls `ctx()`.

Reproducer (`zz_probe11.rs`, debug and release, same output):

```rust
struct CallsBackOnDrop;
impl Drop for CallsBackOnDrop { fn drop(&mut self) { let _ = Settings::now(); } }
// thread A
let guard = CallsBackOnDrop;
Settings::set_now(move || { let _keep = &guard; 1_000 });
Settings::reset_now();                       // never returns
// thread B, afterwards
DateTime::utc(2020, 1, 1, 0, 0, 0, 0)        // never returns
```

```
thread A (replacing the setting): Err(Timeout)
thread B (DateTime::utc(2020,1,1,...)): Err(Timeout)
RESULT: both threads are blocked forever on the settings lock
```

The same happens with a custom `Zone` whose field has a `Drop` that calls `DateTime::now()` when `Settings::set_default_zone` replaces it.

Why it matters: PLAN §7 rule 10 says locks are never held across a callback. This path breaks it and turns a harmless-looking pattern into a total, unrecoverable denial of service.

Fix: swap under the lock, drop outside it.

```rust
let old = std::mem::replace(&mut write_lock(&GLOBAL).clock, Clock::System);
drop(old); // the guard is gone by now
```

Do the same for `zone` and for `reset()` (`mem::replace(&mut *guard, BUILTIN)`). The thread-local path has a milder form of the same issue: `SettingsGuard::drop` (`:775`) truncates the scope vector while it is mutably borrowed, so a re-entrant `Drop` there sees the global settings only, and a `Settings::scoped` inside it is silently discarded. Take the removed scopes out of the `RefCell` first (`split_off`), then drop them.

### C2 (Medium) Offset next to a bracketed zone is ignored by default

Location: `src/parse/iso.rs:255-271` (`finish`), applied in `src/parse/mod.rs:68-97`; default of `DateTimeOptions::strict_offset` in `src/options.rs:231`.

Reproducer (`zz_probe8.rs::strict_and_leap`, debug):

```
2016-11-06T01:30:00-05:00[America/New_York]   lax=Ok("2016-11-06T01:30:00.000-04:00")   strict=Ok("...-05:00")
2016-11-06T01:30:00Z[America/New_York]        lax=Ok("2016-11-06T01:30:00.000-04:00")   strict=Err("offset mismatch ...")
2016-05-25T09:24+05:00[Europe/Paris]          lax=Ok("2016-05-25T09:24:00.000+02:00")   strict=Err("offset mismatch ...")
```

The first line is a fully valid RFC 9557 string whose offset exists precisely to pick the second 01:30 of the autumn overlap; the default parse returns the other one, an hour earlier. The second and third lines carry contradicting information and are accepted with the offset thrown away (the instant moves by 4 to 5 hours against what an offset-only parser reads).

Why it matters: two components that read the same string disagree about the instant. That is the classic parser-differential setup for expiry, not-before and audit-time checks. It is Luxon's behaviour, so it is parity, but it is the unsafe default.

Fix: make `strict_offset` the default (keep the lax form as the opt-in parity mode). At the least, when the offset is one of the zone's valid offsets for that local time, use it to disambiguate even in lax mode.

### C3 (Low–Medium) Exponential blow-up from a locale list pattern in `Duration::to_human`

Location: `src/duration/human.rs:213-239` (`fill` substitutes every occurrence of `{1}`), `:253-266` (`join_list` nests the accumulated text once per unit); no size or shape validation in `Locale::register` (`src/locale/mod.rs`, `register`).

Reproducer (`zz_probe9.rs`, release): a locale whose three list patterns are `{0} ` followed by k copies of `{1}`, and a duration with all nine units.

```
list pattern "{0} {1}" (7 bytes):                    to_human() output 67 bytes
list pattern "{0} {1}{1}" (10 bytes):                to_human() output 2741 bytes
list pattern "{0} {1}{1}{1}{1}" (16 bytes):          to_human() output 261403 bytes
list pattern "{0} {1}{1}{1}{1}{1}{1}{1}" (25 bytes): to_human() output 11935441 bytes in 6.75 ms
```

Growth is k^8. With a 2 000-pair pattern the debug run died with `memory allocation of 4864896256 bytes failed` (abort, not a panic) at `human.rs:230`.

Why it matters: locale data is trusted input, but it is the kind that gets loaded from translation files. The format-side join (`src/format/presets.rs:273`, `join_items`) already uses each placeholder once; this path does not.

Fix: use each placeholder at most once in `fill` (as `join_items` does), and validate `LocaleData` in `Locale::register`: cap every string (a few hundred bytes), reject list and join patterns with more than one `{0}` or `{1}`.

### C4 (Low) Symlink-swap race escapes the zone directory

Location: `src/zone/db.rs:219-223` (canonicalize and prefix check, then `read_bounded(&real)` re-opens by path), `:143-167` (`read_bounded`: `fs::metadata` then `File::open`).

Reproducer (`zz_probe12.rs::symlink_swap_race`, release): one thread renames a regular file and a symlink to `../outside/Secret` over `root/Race`; another loads `Race` through `TzSource::Dir(root)`.

```
swaps=9 loads: inside=35 refused=31 other=0 ESCAPED (file outside the root was read)=5
```

Why it matters: the file header promises "a file is read only when its canonical path lies under the canonical root". An attacker who can write inside the root (or point `TZDIR` at a directory they own) can get a file outside it parsed; valid TZif content is then served as a zone, and for other files the distinct errors (`not found`, `too large`, `bad magic`, `truncated`) reveal existence, size class and first bytes. Impact is small because write access to the root is needed.

Fix: check the thing that was opened, not the name. Open the file, then require that `symlink_metadata(real)` is a regular file (not a link) and that its device and inode equal those of the open handle (`std::os::unix::fs::MetadataExt`); on Linux, canonicalizing `/proc/self/fd/N` is an alternative. Opening with `O_NOFOLLOW | O_NONBLOCK` (`OpenOptionsExt::custom_flags`, per-target constants) also closes the related FIFO case (S1).

### C5 (Low) Hermetic mode still reads the environment and the disk

Location: `src/zone/system.rs:51` and `:87` (`TZ` is read and honoured before the source is looked at), `src/info.rs:349` (`fs_root(&TzSource::System)` reads `TZDIR` and stats the system directories). Doc claim: `src/zone/mod.rs:193`, "The embedded database only: no file access, no environment access."

Reproducer (`zz_probe5.rs::system_zone_env`, `zz_probe6.rs` under `strace`):

```
TZ=Europe/Paris:            embedded: system zone "Europe/Paris" via TzEnv
TZ=EST5EDT,M3.2.0,M11.1.0:  embedded: system zone "EST5EDT,M3.2.0,M11.1.0" via TzEnv
strace, TzSource::Embedded, Info::features():  statx(AT_FDCWD, "/usr/share/zoneinfo", ...) = 0
```

No other file access was seen in embedded mode (system zone, `now`, ISO with `[zone]`, failed lookups, `available_zones`, formatting).

Why it matters: a service that selects the embedded source for reproducibility still has its local time decided by whoever controls `TZ`.

Fix: in `detect_with`, skip `TZ` when the source is `Embedded` (system zone is then UTC unless a default zone is set), or change the doc to say exactly what is read. Make `Info::features().system_tzdb` not touch the disk when the active source is `Embedded`.

### C6 (Low) Zone equality ignores the data

Location: `src/zone/mod.rs:91-93` (default `equals`: kind and name), used by `src/datetime/arith.rs:139-144` and `:149-152`.

Reproducer (`zz_probe8.rs::same_name_zones`, release):

```
real == fake: true (offsets 3600 vs -36000)
set_zone(fake) -> 1970-01-01T01:00:00.000+01:00 offset 3600 (zone data swapped? false)
posix UTC0 == tzif named UTC0: true
```

`fake` is `IanaZone::from_tzif_bytes("Europe/Paris", …)` with a −10 h offset. `set_zone` and `set_zone_keep_local` return the value unchanged. The same applies to one name loaded from two `TzSource::Dir` roots, or before and after `reset_cache()` with new tzdata.

Fix: for `IanaZone`, compare the data as well (`Arc::ptr_eq` on the `TzInfo`, falling back to `==`), or at least name plus `TzDataSource`.

### C7 (Low) Zone cache key and directory lookup disagree on case

Location: `src/zone/db.rs:251-255` (key is `name.to_ascii_lowercase()`) against `:172-191` (`find_entry`: exact match first, else smallest case-insensitive match).

Reproducer (`zz_probe8.rs::cache_key_case_confusion`): a directory with `Zone/Alpha` (+3600) and `Zone/ALPHA` (−3600).

```
order 1: Zone/Alpha -> Zone/Alpha 3600 ; Zone/ALPHA -> Zone/Alpha 3600
order 2: Zone/Alpha -> Zone/ALPHA -3600 ; Zone/ALPHA -> Zone/ALPHA -3600
```

Real tzdata has no such pair, so this needs a hostile or odd directory.

Fix: store under the canonical name the lookup returned and consult the cache with the exact requested spelling first; or refuse a directory component that matches more than one entry ignoring case.

### C8 (Low) `Interval::from_iso` accepts trailing garbage

Location: `src/interval/iso.rs:22-51` (`split_interval` stops at the second `/` and drops the rest).

Reproducer (`zz_probe11.rs::interval_trailing_garbage`):

```
Interval::from_iso("2016-05-25/2016-05-26/'; DROP TABLE users; --") -> Ok("2016-05-25T00:00:00.000Z/2016-05-26T00:00:00.000Z")
Interval::from_iso("2016-05-25/P1D/\0\n<script>")                   -> Ok(...)
```

Luxon does the same (`split("/", 2)`); the doc comment does not mention it. A parser used as a validator should not pass text it did not read.

Fix: reject a second unbracketed `/`.

### C9 (Low) Scoped settings can be silently wrong

Location: `src/settings.rs:511-528` (`scoped`), `:771-780` (`Drop`).

Reproducer (`zz_probe7.rs::scope_misuse`):

```
after dropping outer guard first: now=false (b alive, wanted 2)
after dropping stale guard b: now==4? false (d alive)
depth 1030: now=1023 (wanted 1029)
after mem::forget(guard): now=77
```

Dropping an outer guard truncates away live inner scopes; a later stale guard truncates scopes pushed after it; past depth 1024 the override is not applied and nothing says so; a leaked guard pins the override on that thread (thread pools reuse threads). A guard held across an `.await` on a single-threaded executor leaks one task's zone, locale, clock or `tz_source` into the others (the guard is `!Send`, which only stops the multi-threaded case).

Fix: give each scope an id and remove by id (or mark as dead and pop only dead tails), return an error or panic-free signal at the depth cap instead of ignoring it, and document the single-thread executor hazard.

### C10 (Low) Lenient numeric offsets

Location: `src/parse/mod.rs:124-136` (`signed_offset`), `:252-264` (`offset`), `src/zone/fixed.rs:71-85`.

Reproducer (`zz_probe2.rs`):

```
iso "2016-05-25T09:24+05:99"  => OK  2016-05-25T02:45:00.000Z      (read as +06:39)
iso "2016-05-25T09:24+99:59"  => OK  2016-05-21T05:25:00.000Z
```

The same holds for SQL, RFC 2822 (`+9959`), the `Z`/`ZZ`/`ZZZ` tokens and `UTC+5:99`. Parity with Luxon, but no real offset has minutes above 59 or hours above 14 (18 historically).

Fix: reject minutes above 59 in every parser; consider an option that caps hours at 18 or 23.

### Informational

- **C11** `from_format("0", "E")` and `("0", "W")` succeed and the field is ignored (`src/datetime/create.rs:70-72`, Luxon's truthiness test). `"8"` for `E` is an error, `"0"` is not.
- **C12** Two documented silent fallbacks: `DateTime::to_zone` returns the value in its old zone when the target zone misbehaves (`src/datetime/arith.rs:134-136`; seen with a custom zone reporting 360 000 s), and `to_format` uses only the first 1024 bytes of the format (`src/format/datetime.rs:45-58`; a 1029-byte format lost its trailing `yyyy`). `Interval::to_format_with` puts no cap on the separator.
- **C13** Re-entrancy is unguarded: a custom clock that calls an xtime function that needs "now" (for example `DateTime::from_iso`) recurses until the stack overflows, which aborts the process (`zz_probe7.rs::clock_reentrancy`). Document it or add a thread-local depth guard.
- **C14** Costs an attacker can choose: a failed `[zone]` lookup under the default source does directory reads every time (2 000 failed lookups: 126 ms, against 0.8 ms with the embedded source); there is no negative cache, which is the right call for memory but worth a note. `from_format` with attacker-chosen format and text tops out near 8 ms per call in release (255 alternating `u`/`y` tokens, 2 048 digits; the 4 000 000-step budget works). `Info::available_zones()` walks the tree on every call (3 ms here). The zone cache never refreshes, so a long-running process keeps old rules after a tzdata update until `reset_cache()`.
- **C15** `echo` (`src/error.rs:215-226`) leaves `"` unescaped, so input can close the quotes in messages such as `the zone "…" is not supported`. Length cap and control-character escaping work everywhere tested (17 error paths, plus `Explain`'s `Debug`).
- **C16** `Locale::register` accepts built-in tags. After registering an `en-US` with other month names, `set_locale("en-US")` prints them while the default locale still prints English: inconsistent, and any code in the process can change what `en-US` means for everyone.
- **C17** `src/zone/data/tzdb.bin` (335 KB, shipped in the package) has no recorded hash and no reproducibility check; tests verify structure and version string only. Record a SHA-256 next to `TZDB_VERSION` and check it in `tools/check.sh`.
- **C18** Duration ISO quirks accepted: `P`, `PT`, `-P` (zero), `P1YT`, `PT1.-5S` (reads as 1 s); `Duration::from_iso_time("99:99:99")` is accepted.
- **C19** `resolve_local` examines at most 64 offset periods (`src/zone/iana.rs:19`). In a hostile file with 4 096 transitions one second apart it reports `Unique` for local times that occur many times. Results stay self-consistent; such a file could simply be rejected by the parser (minimum spacing, or a cap on transitions per 52 hours).
- **C20** `ConversionMatrix::custom` accepts subnormal ratios (`(Year, Month, 5e-324)`); `shift_to_all()` of a 1.5-year duration then prints `PT0S` while `to_millis()` is 1 003 456 000 001. Trusted input; a sane lower bound would do.
- **Tooling** `tools/check.sh` treats everything after the first column-0 `#[cfg(test)]` in a file as test code, so library code placed after a test module escapes every grep. Today no file has that shape. `clippy::arithmetic_side_effects` is denied in only a handful of files; running it crate-wide flags 61 sites, all of which I checked and found bounded.

## Suspected, not reproduced

- **S1** `read_bounded` checks `fs::metadata` and then opens: a FIFO swapped in between makes `File::open` block forever. Same window as C4 (which did reproduce); needs write access to the root.
- **S2** Guard held across `.await` on a current-thread executor (see C9); reasoned from the thread-local design, no async runtime here to show it.
- **S3** Windows: the name check refuses `:` and `\`, and device names such as `CON` or `NUL` pass it but should fail in `find_entry` because they are not directory entries. Not run on Windows; `canonicalize` verbatim paths and case-insensitive volumes were not exercised.
- **S4** The zone cache stops growing at 2 048 entries. Real databases have about 600 names, so text input cannot fill it; a `Dir` source with more zone files, or many distinct `Dir`/`TZDIR` values, would leave later zones uncached (re-read and re-parsed on every use).

## Examined and found sound

- **Lints and build**: `#![forbid(unsafe_code)]`, no `unsafe` anywhere, the full deny set in `lib.rs`, no dependencies, no build script, one package in `Cargo.lock`, `tools/` and `tests/` outside the package (`cargo package --list`: 68 source files, the blob, manifest, licence files). Three `allow(clippy::…)` in library code, each justified (`util/num.rs:48` has a range proof; two `too_many_arguments`).
- **Arithmetic**: integer paths are checked, saturating or done in `i128` with a final range test; float-to-int goes through one guarded helper. The hidden `__internal` wrappers took every combination of extreme arguments without a panic.
- **Extreme values**: 400 000 random operations (plus, minus, set, start_of, end_of, diff, shift, normalize, rescale, to_human, formatting, relative, interval count/split/merge/xor/difference) with `i64`/`f64` extremes, NaN, infinities, range-edge instants and twelve zones: no panic, results in range.
- **Parsers**: ISO, SQL, RFC 2822, HTTP and Duration ISO are single-pass with length caps checked first; no recursion. Trailing garbage, NUL, newlines, full-width digits and Unicode hyphens are rejected. 24:00, leap seconds (rejected by default; `Clamp` opt-in), two-digit years (cutoff 60), range edges (±8.64e15 ms exact) behave as documented. `from_format`'s search is memoised per (token, position) and budgeted; I could not defeat the memo.
- **TZif and POSIX TZ**: counts capped before use, sizes checked, indices validated, trailing bytes refused, leap records refused, footer parsed with bounds on every field. Fifteen adversarial rules (rule times at ±167:59:59, both rules on one day, offsets at ±24:59:59, inverted seasons) round-trip instant → local → instant with zero failures over four years at 15-minute steps; extreme instants (`i64::MIN`/`MAX`) return in-range offsets.
- **Zone names and paths**: every entry point (API, ISO `[zone]`, SQL, the `z` token, `TZ`, `/etc/timezone`, the `/etc/localtime` link, absolute `TZ` paths) goes through `validate_zone_name`. Traversal, absolute paths, NUL, backslash, drive letters, alternate data stream syntax, leading dot or dash, look-alike Unicode, `posix/`, `right/`, `localtime`, `.tab`/`.zi` are refused. Symlinks out of the root (file, directory, relative, prefix-sibling directory, `/dev/zero`, loop) are refused in the non-racing case; FIFO, directory, 8 GiB sparse file and 1 MiB + 1 file are refused without blocking or reading.
- **Environment**: read only through `util::env_var` (length cap, UTF-8, no NUL), only for `TZ`, `TZDIR` and the opt-in locale call. Hostile `TZ` values (`/etc/passwd`, `..` paths, `posix/…`, garbage, trailing newline) are ignored.
- **Custom zones**: offsets of `i32::MAX`/`MIN`, alternating answers, time-dependent sawtooth, million-character names with control characters: no panic, no loop; out-of-range offsets become `InvalidZoneOffset`.
- **Caches**: only successful zone loads are cached, keys are bounded by what the database holds, the locale registry is capped (1 017 of 1 352 extra registrations accepted, then refused), locks recover from poisoning, no lock is held during file reads.
- **Locale data**: empty names, 2 000-character names, 14 KB date/time/join patterns, NUL decimal separator, custom plural rule: no panic, bounded output (apart from C3).
- **Equality and hashing**: `DateTime` and `Interval` `Eq`/`Ord`/`Hash` agree (instant only).

## Not examined

- Windows and macOS behaviour (paths, `canonicalize`, case-insensitive volumes); 32-bit targets.
- `tools/tzgen` and `tools/localegen` beyond confirming they are outside the package; whether `tzdb.bin` matches upstream tzdata 2026e byte for byte.
- `src/zone/names.rs` (zone display-name tables) and the per-locale data files were only covered by the lint run and the formatting probes, not read line by line.
- Coverage-guided fuzzing; all randomised runs here used fixed seeds and hand-picked extremes.

## Resolution

Added after the review, by the maintainers. The review above is unchanged. All changes described here are in one commit, "Fix security review findings", made on top of "Add independent security review report and probes".

"Fixed" means the behaviour changed and a regression test fails without the change. "Documented" means the behaviour stays and is now stated where a user will read it. "Accepted" means the behaviour stays as a known, bounded risk. Two findings were already fixed between the reviewed tree and this commit and were only verified: C13, and the part of C2 in which a valid offset disambiguates.

The reviewer's probes became permanent tests in `tests/security_regressions.rs`, named after the finding (`c1_…`, `c2_…`), and `tests/security_global.rs` for the one that needs the process-wide settings. Tests that would hang on a regression run on a worker thread and are awaited with a timeout.

### Confirmed findings

| ID | State | What was done | Where | Test |
|----|-------|---------------|-------|------|
| C1 | Fixed | Every `Settings` setter goes through `swap_global`: the new value is swapped in under the write lock and the old one is returned and dropped after the lock is released. This covers `set_now`, `reset_now`, `set_default_zone`, `set_default_locale`, `set_default_locale_from_env`, `set_tz_source`, `reset` and the plain-value setters. `SettingsGuard::drop` takes its scope out of the list and drops it after the borrow ends; `Settings::scoped` drops a rejected override outside the borrow; the per-call snapshot (`effective`) only clones under the lock and the borrow. The zone cache, the system-zone detection cache and the locale registry hand replaced values out of the lock before dropping them. | `src/settings.rs`, `src/zone/db.rs`, `src/zone/system.rs`, `src/locale/mod.rs` | `tests/security_global.rs` (fails with "reset_now never returned" when the fix is reverted), `c1_scope_drop_…`, unit tests in `settings.rs` |
| C2 | Fixed | The secure reading is the default. With a `[Zone]`, a numeric offset must be one the zone has at that wall time, else `offset mismatch`; a valid offset picks the instant. `Z[Zone]` is the UTC instant, expressed in the zone. A wall time the zone skips matches no offset. The same rule covers both ends of `Interval::from_iso` (one function, `parse::parse_data_to_date_time`, decides for all ISO text) and `z` with `Z` in `from_format`. Luxon's lenient reading is `DateTimeOptions::strict_offset(false)`; `Disambiguation::LuxonCompat` without an explicit choice ignores the offset as Luxon does. | `src/options.rs`, `src/parse/mod.rs`, `src/parse/datetime.rs`, `src/parse/iso.rs` | `c2_…`, `tests/parse_iso.rs` (`offset_and_zone_follow_rfc_9557_by_default`, `bracketed_zones`), `tests/roundtrip.rs` |
| C3 | Fixed | `Duration::to_human` fills each placeholder of a list pattern at most once (one shared helper, `util::fill_pattern`, also used for the interval date-time glue). `Locale::register` validates the data: 256 bytes per string, 65 536 bytes per locale, no control characters, list patterns with `{0}` and `{1}` exactly once each, unit and relative-time patterns with at most one `{0}`, join patterns without repeats. Every other place that fills a locale pattern was audited: `format/presets.rs::join_items` and `format/relative.rs` already filled once. | `src/util/mod.rs`, `src/duration/human.rs`, `src/interval/locale_string.rs`, `src/locale/validate.rs`, `src/locale/mod.rs`, `src/limits.rs` | `c3_…`, `g3_…`, unit tests in `locale/validate.rs` (every built-in locale passes the validator), `tests/never_panic.rs` (`hostile_locale_data`) |
| C4 | Fixed, with a residual risk | A zone file is opened and then verified by its handle: regular file within the size cap; the name still canonical, under the root, and a regular non-link file; on Unix the same device and inode as the handle; on Linux the kernel's path of the handle under the root. The bytes are read through the handle. The directory listing uses the same routine. | `src/zone/db.rs` (`open_regular`, `verify_opened`, `open_inside`, `Found::load`) | `c4_symlink_swap_race_…` (1.5 s; 150 to 270 escapes per run with the verification switched off, none with it), `c4_links_and_special_files_…`. Residual risk R1 in `docs/security.md` |
| C5 | Fixed | `TzSource::Embedded` is hermetic. `detect_system_zone` returns `(UTC, Disabled)` before `TZ` is read; `Info::features()` reports `system_tzdb: false` without touching the disk; zone loading reads neither `TZDIR` nor a file. New variant `SystemZoneDetection::Disabled`. The documentation of `TzSource::Embedded`, `SystemZone::detection`, the README and `docs/security.md` say the same. | `src/zone/system.rs`, `src/zone/mod.rs`, `src/zone/db.rs`, `src/info.rs` | `c5_embedded_source_ignores_a_hostile_environment` (re-runs the test binary as a child with hostile `TZ` and `TZDIR`, and first shows that the other sources obey them), unit test `embedded_source_reads_no_files` |
| C6 | Fixed | `IanaZone` implements `PartialEq`/`Eq` as name plus zone data (`Arc::ptr_eq`, else `TzInfo` equality), and its `Zone::equals` uses it through a hidden trait hook (`Zone::__iana`). `TimeZone` equality, `set_zone`, `to_zone` and `set_zone_keep_local` follow. | `src/zone/iana.rs`, `src/zone/mod.rs` | `c6_…` |
| C7 | Fixed | The cache key is the canonical name the source resolved. A request spelled exactly like a cached canonical name is answered at once; any other spelling is located first (listings only) and the cache is asked for the canonical name before the file is read. | `src/zone/db.rs` (`load_zone`) | `c7_…` (four orders of first use, two rounds each) |
| C8 | Fixed | `Interval::from_iso` returns `Unparsable` for a second unbracketed `/`. Deviation from Luxon, row S-4 of `docs/plan/deviations.md`. | `src/interval/iso.rs` | `c8_…`, `tests/interval_iso.rs` (the Luxon vectors with a second `/` must now be refused) |
| C9 | Fixed and documented | Each scope has an id that is never reused; a guard removes the scope with its id and nothing else. Past the depth cap of 1 024 the override is not installed and `SettingsGuard::is_active()` returns `false`. The leak through `mem::forget` and the single-threaded executor hazard (S2) are documented on `SettingsGuard`, in the README and in `docs/security.md` §5b. | `src/settings.rs` | `c9_…`, unit tests in `settings.rs` |
| C10 | Fixed | One function, `parse::signed_offset`, turns the parts of a numeric offset into minutes and refuses minutes above 59 (hours stay within 0..=99, the range of a fixed zone). It serves ISO, SQL, RFC 2822, the bracketed offset and the `Z`/`ZZ`/`ZZZ` tokens; the token matcher and `FixedOffsetZone::parse_specifier` make the same check. Deviation from Luxon, row S-5. | `src/parse/mod.rs`, `src/parse/iso.rs`, `src/parse/rfc2822.rs`, `src/parse/tokens.rs`, `src/zone/fixed.rs` | `c10_…`, `tests/parse_iso.rs`, `tests/parse_format.rs`, `tests/parse_technical.rs`, `tests/parse_vectors.rs` (72 ISO and 12 SQL vectors from Luxon now require `unparsable`) |

### Informational findings

| ID | State | What was done | Where | Test |
|----|-------|---------------|-------|------|
| C11 | Fixed | A week field that is given counts whatever its value. Weekday 0 and week number 0 are `UnitOutOfRange` in `from_object`, `from_format` and ISO week dates. Deviation from Luxon, row S-6. | `src/datetime/create.rs` | `c11_…`, `tests/datetime_create.rs`, `tests/parse_vectors.rs` (2 `from_format` vectors now require `unit out of range`) |
| C12 | Fixed in part, rest documented | `Interval::to_format_with` uses at most 64 bytes of the separator (`MAX_SEPARATOR`). `DateTime::to_format_with`, which returns a `Result`, now returns `InputTooLong` for a format over 1 024 bytes. `DateTime::to_format`, `Duration::to_format`, `Interval::to_format` and `DateTime::expand_format` return a plain `String`; they still cut at 1 024 bytes and their documentation says so plainly. `DateTime::to_zone` returning the value unchanged for a misbehaving custom zone was already documented on the method; `set_zone` is the fallible form. | `src/interval/iso.rs`, `src/format/datetime.rs`, `src/duration/format.rs`, `src/limits.rs` | `c12_…`, `tests/format_edge.rs` |
| C13 | Already fixed, verified | A custom clock that calls back into xtime is answered by the system clock after eight nested calls (`MAX_CLOCK_DEPTH`); the counter is released on unwind. | `src/settings.rs` | `c13_…`, unit test `clock_that_asks_for_the_time_does_not_recurse_forever` |
| C14 | Documented | Cache behaviour and costs are written down: no negative caching and why, the cost of a failed lookup, the cap, no refresh, `reset_caches`. | `docs/security.md` §5a, `IanaZone::create` | `c7_s4_cache_serves_canonical_names_and_can_be_reset` |
| C15 | Fixed | `error::echo` escapes the double quote as well as the backslash and control characters. | `src/error.rs` | `c15_…` |
| C16 | Fixed | `Locale::register` refuses the tags of built-in locales (`en`, `en-US`, `en-GB` and the shipped locale files) with `InvalidArgument`. | `src/locale/mod.rs` | `c16_…` |
| C17 | Fixed | The SHA-256 of the embedded database is recorded in `src/zone/data/tzdb.bin.sha256` and `tools/check.sh` compares it. Whether the blob equals upstream tzdata 2026e byte for byte is still not verified by a tool (see "Left open"). | `src/zone/data/tzdb.bin.sha256`, `tools/check.sh` | `tools/check.sh` |
| C18 | Accepted | The ISO duration quirks (`P`, `PT`, `-P`, `P1YT`, `PT1.-5S`, `from_iso_time("99:99:99")`) are Luxon's grammar and give finite, well-defined values. Listed as residual risk R9. | `docs/security.md` §8 | covered by the existing Luxon vectors |
| C19 | Documented | The 64-period bound and its effect on a hostile file are described on `MAX_SEGMENTS`, on `IanaZone::resolve_local` and in `docs/security.md` §5. Results stay in range and self-consistent. | `src/zone/iana.rs` | `c19_…` |
| C20 | Fixed | `ConversionMatrix::custom` accepts ratios from 1e-9 to 1e18 only, for given and for derived pairs. That excludes zero, negative, subnormal, non-finite and overflowing ratios. | `src/duration/matrix.rs` | `c20_…`, unit test `custom_tables` |
| Tooling | Fixed | `tools/check.sh` fails when any code follows a file's test module (so nothing can hide from the greps), requires `clippy::arithmetic_side_effects` in the crate lint set, and requires a `// Range proof:` comment above every allowance of it. The lint is denied for the whole crate: the 61 sites now use checked or saturating operations, except four functions of `math.rs` (`days_from_civil`, `civil_from_days`, `local_ms_from_raw`, `local_ms_from_civil`) that keep plain arithmetic under an allowance with its proof. | `tools/check.sh`, `src/lib.rs`, `src/math.rs` and the files named by the lint | `tools/check.sh` |

### Suspected findings

| ID | State | What was done | Where | Test |
|----|-------|---------------|-------|------|
| S1 | Fixed on common Linux targets, documented elsewhere | Files are opened with `O_NONBLOCK` on Linux for x86, x86-64, arm, aarch64 and riscv64 (the value 0o4000 of `asm-generic/fcntl.h`, which these architectures use), so a FIFO swapped in for a zone file does not block the open; it is then refused as "not a regular file". Other targets keep the check before opening and the window after it; residual risk R1 (c) says so. | `src/zone/db.rs` (`open_for_reading`) | `c4_symlink_swap_race_…` rotates a FIFO into the swapped name and fails if the loader hangs |
| S2 | Documented | See C9. | `src/settings.rs`, `docs/security.md` §5b, README | — |
| S3 | Fixed | `validate_zone_name` refuses `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9` in any case, with or without an extension, in any component, on every platform. Not run on Windows. | `src/zone/db.rs` (`is_device_name`) | `s3_…` |
| S4 | Documented | See C14. | `docs/security.md` §5a | — |

### Gaps of `docs/security.md` closed in the same commit

G1 (see C5), G3 (see C3 and C16), G4 (see Tooling), G6 (the clock is not called when the year or week year is given and no `LuxonCompat` guess is needed; tests `g6_…`), G7 (a default locale loses a `-u-ca-` calendar xtime does not have when it is set; tests `g7_…`). G2 and G5 stay open and documented.

### Public API changes

All additive except where marked.

- `SettingsGuard::is_active(&self) -> bool` (new).
- `SystemZoneDetection::Disabled` (new variant of a `#[non_exhaustive]` enum).
- `impl PartialEq for IanaZone`, `impl Eq for IanaZone` (new).
- `Zone::__iana(&self) -> Option<&IanaZone>` (new provided trait method, hidden from the documentation; custom zones need not implement it).
- `DateTimeOptions::strict_offset(bool)`: same signature; the default is now strict.
- Behaviour changes of existing functions, each listed in `docs/plan/deviations.md` ("Changes made after the security review"): C2, C5, C6, C8, C10, C11, C12 (`DateTime::to_format_with`), C15, C16 and C3 (`Locale::register`), C20, G7.

### Verification

`bash tools/check.sh --release` passes: build, tests and clippy with and without default features, documentation with warnings denied, formatting, the rule greps, no stubs. `tests/never_panic.rs` and `tests/roundtrip.rs` were also run with `XTIME_TEST_ITERS=200000`, ten times the default.

That longer run found one failure that is older than this commit and not a fault of the library: the property test `start_of_and_end_of_bracket_the_value` assumed that the span of an hour is never longer than one hour. In Pacific/Chatham the clocks go back at 03:45, so the span from the first 02:00 to the second 02:59:59.999 is two hours (Luxon gives the same). The test's bound was corrected; the library is unchanged there.

### Left open

- Residual risks R1 to R9 of `docs/security.md` §8, in particular what remains of the directory race on systems without `/proc` and the blocking open of a FIFO outside the listed Linux targets.
- Windows and macOS were not run. The Windows device-name rule and the non-Unix path of `verify_opened` are untested there.
- `tzdb.bin` is pinned by hash but not reproduced from upstream tzdata in CI.
- No coverage-guided fuzzing; the randomised tests use fixed seeds (`XTIME_TEST_SEED`, `XTIME_TEST_ITERS`).
- `src/zone/names.rs` and the per-locale data files were still not read line by line by a second person.
