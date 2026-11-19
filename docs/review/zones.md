# Package review: time zone engine

Reviewer: independent agent, full line-by-line read (about 7,900 lines). Verdict: **approve with fixes**.

## Verified correct
- Offsets against `zdump` (tzdata 2026e): all 447 zones, every transition 1800–2200 plus far-future years; 143,044 reference rows through both embedded and system sources. Zero mismatches.
- `resolve_local` against a brute-force oracle: 1,287,396 wall times around every transition. Zero mismatches (covers Apia, Kiritimati, Lord Howe, odd-second LMT, Dublin negative DST).
- POSIX TZ rules against glibc: 30 rule strings, 10.6 M samples. Differences only where glibc itself is wrong near year ends.
- Zone spec parsing and offset formatting match Luxon. All feature builds pass.

## Findings to fix
1. **Medium** — zones built from a POSIX TZ string (`IanaZone::from_posix_tz`, or `TZ=CET-1CEST`) print an unparsable bracket in extended ISO (`[<+03>-3]`). `src/zone/iana.rs:360-375`. Fix: `iana_name()` for user zones whose name fails `validate_zone_name` prints the numeric offset form (as fixed zones do); document; add round-trip test. Same for `Etc/Unknown`.
2. **Medium (tests)** — without `embedded-tzdb`, real-zone tests skip even when system tzdata exists; the system-file path is thinly tested. `tests/common/mod.rs:39-75`. Fix: `tz_or_skip!`/`fixed_ctx` fall back to the system source; add an "all zones, both sources agree" test.
3. **Low** — long offset names keyed by (zone, offset) only; docs say (zone, DST flag) and "since 1970". 3,959 of 50,844 samples differ from ICU. `src/zone/names.rs:1276-1292`. Fix: key on (zone, utoff, is_dst) via the generator, or correct the docs and parity notes.
4. **Low** — stale comments and dead code: `names.rs:13-15` blanket `allow(dead_code)`; `iana.rs:209-219` `has_dst_rule`; `mod.rs:950-958` stale test comment and loose assertion; "at most six" calls comment (actual four).
5. **Low** — `TzSource::Auto` hides a corrupt system file behind embedded data and loses the `Malformed` error. `src/zone/db.rs:472-482`. Fix: fall back to embedded only on `NotFound`/`NoDatabase`.
6. **Low (perf)** — non-canonical spelling (`america/new_york`) lists directories on every call (~45 µs). Fix: bounded alias map keyed by (source, exact requested spelling), cleared by `reset_cache`. Fixed-zone equality formats two strings; compare minutes instead.
7. **Low** — `Factory` is accepted and listed as a zone; ICU/Luxon reject it. Reserve it in `validate_zone_name` and in tzgen.
8. **Low** — a set but unusable `TZ` falls through to `/etc/localtime`; libc gives UTC. Decide and document, or add a detection variant.
9. **Nit** — fixed-zone names with minutes 1–9 (`UTC+1:5`) do not parse back (exact Luxon parity). Document on `name()`/`FromStr`.
10. **Nit** — public `Zone::resolve_local` clamps out-of-range input silently; document.

## Suspected
- S2 (low): an indirect `/etc/localtime` symlink chain, or a copied file, loses the zone name. Fix: also try `canonicalize` and strip the zoneinfo root.
- S1, S3–S5 (nits): `initial_type` simplification; detection cache key omits `TZDIR`; `list_zones` truncation order; tzgen duplicates the name grammar without the device-name rule.
