# Changelog

xtime uses calendar versions: `YEAR.MONTH.PATCH`. Within one calendar year releases only add things; a breaking change can only come with the first release of a new year; a new tzdata or locale-data snapshot is a patch release.

## Planned: 2026.11.1

- **macOS and Windows, tested in CI.** 2026.11.0 is tested on Linux only. The other two are expected to work already, because the embedded time zone database needs nothing from the host, but no test run on them stands behind this release. 2026.11.1 adds both to the test matrix and makes them supported platforms.
- **System zone on Windows.** Status in 2026.11.0: Windows has no zoneinfo files, so zones come from the embedded database (`TzSource::Auto` falls back to it), and the system zone is the `TZ` environment variable or, without one, UTC. Windows' own time zone setting is not read. `SystemZone::detection()` says which was used, and `Settings::set_default_zone` sets the zone a program wants. 2026.11.1 will state, with tests, what is detected on Windows.
- **System zone on macOS.** `TZ`, `/etc/localtime` and the system zoneinfo directory are read by the same code as on Linux; 2026.11.1 will test it there.

## 2026.11.0

The first release.

### What it is

- Dates, times, durations and intervals for Rust: `DateTime`, `Duration`, `Interval`, `Info`, `Settings`, time zones and locales. No dependencies, no build script, no `unsafe`; Rust 1.85, edition 2024.
- The API and the behaviour follow [Luxon](https://moment.github.io/luxon/), with Luxon's names in `snake_case`: creation and parsing (ISO 8601, RFC 2822, HTTP, SQL, format strings), getters, `set`, `plus`, `minus`, `start_of`, `end_of`, `diff`, zones, formatting (ISO, technical formats, format tokens, `to_locale_string`, relative times), durations with conversion matrices, `shift_to`, `normalize`, `rescale` and `to_human`, and intervals with the set operations, splitting and ISO text.
- Where Luxon returns an invalid object, xtime returns `Err(Error)` with Luxon's reason and explanation strings. No public function panics.

### Luxon reference

- The default reference is the `master` branch of `moment/luxon` at commit `f427515`, which is later than the published 3.7.2 release and still reports version 3.7.2.
- The published release is selectable: `LuxonReference::Release372`, process-wide or per thread, gives the answers of `luxon@3.7.2` from npm wherever the release returns a valid one.
- Of the 422 items of Luxon's API and behaviour in [`docs/parity.md`](docs/parity.md): 98.1% nominal, 94.2% conservative, 92.1% strict, against either build. Every deliberate difference is listed, with its reason, in [`docs/plan/deviations.md`](docs/plan/deviations.md).

### Time zones

- A hardened reader for the system time zone database, and an embedded copy of the IANA database (tzdata 2026e, about 0.3 MB, feature `embedded-tzdb`).
- UTC, fixed offsets, IANA zones, the system zone, zones from TZif bytes or a POSIX rule, and custom zones through the `Zone` trait.
- A deterministic rule for wall times that happen twice or not at all (`Disambiguation`).

### Locales

- Built in: `en-US`, `en-GB`, and with the feature `locales`: `de`, `fr`, `es`, `it`, `pt-BR`, `nl`, `ru`, `ja`, `id` (Indonesian; `id-ID` and the old tag `in` resolve to it). More can be registered (`Locale::register`).
- For each: month, weekday, era and meridiem names in all widths; the 22 format presets; skeleton tables for other option bags; range patterns; relative-time and unit patterns; list patterns (conjunction, disjunction, unit); plural rules; week data; number separators.
- All of it is generated at development time from ICU 78.3 (CLDR 48.0) and checked in. Building and testing the crate needs no Node and no ICU.
- 21 numbering systems. The tag keywords `-u-nu-` (numbering system), `-u-ca-` (calendar) and `-u-fw-` (first day of the week) are read.
- The default locale is `en-US`; the host locale is read only on request.

### Calendars

- Output calendars for formatting: Gregorian (`gregory`, `iso8601`), Buddhist (`buddhist`), Minguo (`roc`) and the five Islamic calendars of ICU: `islamic-civil` and `islamic-tbla` (tabular), `islamic-umalqura` (Umm al-Qura, from ICU's table for 1300–1600 AH), `islamic` and `islamic-rgsa` (ICU's astronomical calendar).
- Each is computed as ICU 78 computes it. The Islamic calendars give ICU's date for every day of 1300–1600 AH and for sampled instants over the whole supported range.
- Each built-in locale has its own month, weekday and era names and patterns for these calendars; presets, format tokens, parts and `Info` lists print what Luxon prints in all of them.
- The fields of a `DateTime` stay Gregorian, and parsing reads Gregorian dates only. Other calendars (`hebrew`, `persian`, `japanese`, `chinese`, …) are `Error::UnsupportedCalendar`.

### Security posture

- Written for input that is not trusted: a length cap on every text input, checked arithmetic, parsing time bounded by the input length, strict zone-name checks before any file access, a hardened TZif reader, and strict defaults where two readers could disagree about a string (an ISO offset next to a `[Zone]`, offset minutes, a second `/` in an interval).
- `TzSource::Embedded` reads no file and no environment variable.
- The library code has no `unsafe`, no `unwrap`, `expect` or `panic!`, no slice indexing and no string slicing; `tools/check.sh` enforces it, with clippy and a self-test of the script.
- The threat model, the limits and the residual risks are in [`docs/security.md`](docs/security.md); an independent review and what was done about each finding is in [`docs/security-review.md`](docs/security-review.md).

### Licence

- Mozilla Public License 2.0 (`MPL-2.0`). xtime can be used in any program, open or closed; changes to xtime's own files are published under the same licence when distributed.

### Platform support

- **Tested on Linux only.** macOS and Windows are expected to work through the embedded time zone database but are untested in this release; see "Planned: 2026.11.1" above.
