# Final review record

This is the orchestrator's sign-off for xtime 2026.11.0. Every package that was merged got a full, line-by-line review by an independent reviewer who did not write it, plus a separate security review of the whole crate. Each finding was fixed with a regression test, documented as a deliberate choice, or listed as open below. The orchestrator checked each merge with the full test run and the check script, read the riskiest code directly, and ran acceptance probes against the finished library.

## Review coverage

| Package | Reviewer report | Lines read | Compared with real Luxon | Verdict |
|---|---|---|---|---|
| Time zone engine | `zones.md` | about 7,900 | 143,044 reference rows from `zdump`, 1.29 M wall times, 10.6 M POSIX-rule samples; zero mismatches | Approved after fixes |
| Foundation and DateTime core | `datetime-core.md` | about 11,700 | 470,067 cases; 108,378 DST policy cases over 4,014 transitions | Approved after fixes |
| Duration, Interval, Info | `duration-interval-info.md` | 4,906 | about 1.1 M comparisons | Approved after fixes |
| Formatting and locale | `format-locale.md` | about 8,000 | about 995,000 cases | Approved after fixes |
| Parsing, parity matrix, tests, tooling, docs | `parsing-and-verification.md` | about 10,400 | 264,000 fresh parse cases; 140 parity values recomputed | Approved after fixes |
| Whole crate, security | `../security-review.md` | whole crate | targeted attacks and probes | 10 confirmed findings, all resolved |

## What the reviews changed

- **Security review:** 2 medium and 8 low findings. All fixed with regression tests (`tests/security_regressions.rs`, `tests/security_global.rs`). Resolution table is in `../security-review.md`.
- **Hardening tests:** 4 library bugs found and fixed before the reviews (clock recursion, `end_of` next to a skipped day, ISO round trip in an overlap, precision loss in a conversion).
- **Package reviews:** 1 real logic bug (negative zero under one rounding mode), about 50 smaller findings (edge cases, documentation that did not match the code, test gaps, DX). All fixed or documented; see the "Review round" sections of `../plan/deviations.md`.
- **Check script:** the review showed `tools/check.sh` could be passed with forbidden constructs written in unusual forms. It was rewritten, and `tools/check-selftest.sh` now proves each known evasion is caught (56 cases).
- **Luxon version:** the research had used Luxon's upstream master (commit `f427515`), which is newer than the published 3.7.2 release. The 19 behaviour differences are listed in `../research/luxon-research-audit.md`. xtime follows master by default and reproduces the published release under `LuxonReference::Release372`, proven by 29,000 vectors generated from the published tag.
- **Research audit:** six helper agents re-checked the research report area by area; the research lead verified and merged the results. 271 extra edge cases became tests (`tests/audit_cases.rs`, `tests/audit_cases_core.rs`); one more bug was found and fixed that way.

## Orchestrator checks

- After every merge: full `cargo test` and `tools/check.sh`; nothing was pushed with a failing test.
- Read directly: DST resolution (`src/datetime/resolve.rs`), zone-name validation and path handling (`src/zone/db.rs`), a sample of parity cases for substance.
- Acceptance probes on the final build, run as an outside user of the crate: zone math, DST gap and overlap rules, offset checks, limits of the range, hostile zone names, over-long input, both Luxon references, locale output.

## Final state

- 1,406 tests pass, with and without default features. `tools/check.sh --release` passes, including its self-test.
- Parity, computed by `tests/parity.rs`: 98.1% plain, 94.2% conservative, 92.1% strict. Against the published 3.7.2 release with the reference setting available: the same. For a program that never changes the setting, against the published release: 95.3% plain, 89.3% on the strictest count (printed, not gated).
- One package in `Cargo.lock`. No `unsafe`. No build script.

## Still open

- Not run on Windows or macOS.
- No coverage-guided fuzzing.
- Buddhist and Minguo calendars use English era names; other calendars are not supported.
- About 4% of long zone names in text still differ from ICU.
- The zone-file race has a narrow residue on systems without `/proc` (see `../security.md`, R1).
- Embedded zone data is pinned by checksum but not rebuilt from upstream in CI.
