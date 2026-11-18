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
