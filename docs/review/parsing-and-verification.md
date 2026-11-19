# Package review: parsing and verification assets

Reviewer: independent (did not write the code). Worktree head: "Merge security review fixes" (c2da098) after `git merge --no-edit claude/busy-lovelace-we9qee`. No library code was changed and nothing was committed; all probes were temporary and are removed (`git status` is clean apart from this file).

## Verdict

**Approve with fixes.** The parsers are correct: 264,000 fresh differential cases against the Luxon oracle produced no unexplained mismatch. The parity matrix is honest in its test values. The fixes needed are in the verification tooling and the docs that describe it: `tools/check.sh` can be passed with exactly the constructs `docs/security.md` says it refuses.

**Oracle caveat.** The Luxon clone used here (and by the project) is `moment/luxon` master f427515, which is post-3.7.2 and unreleased; its `package.json` still says 3.7.2. Every "matches Luxon" statement below means "matches that commit". I could not diff it against the published 3.7.2 tag offline.

## What I verified as correct

| Area | Method | Cases | Result |
|---|---|---|---|
| `from_iso`, `from_rfc2822`, `from_http`, `from_sql` | New random and mutated inputs, 6 option zones, `setZone` on/off, `strict_offset(false)` + `LuxonCompat` | 124,000 | No unexplained mismatch |
| `from_format` | Random token strings (49 tokens, 15 macros, adjacent tokens to force backtracking), matching and mutated inputs, 10 locales, 7 numbering systems | 140,000 | No unexplained mismatch |
| Fraction truncation vs Luxon's float formula | All 2- and 3-digit fractions, 14,286 five-digit ones | 15,386 | Identical |
| Parity test expectations | Re-computed 140 groups of asserted values (about 135 rows) in real Luxon | 140 | 138 identical; 2 differ (L140 documented, L384 not) |
| README | Extracted all 6 Rust blocks and ran them as tests | 6 | All pass |
| Whole suite | `cargo test` | 487 doc tests + all integration tests | All pass |
| Packaging | `cargo package --offline` | 78 files, 365 KiB | Builds; contents match `include` |

Every mismatch class in the differential runs was traced to one of:

- documented deviations S-1 to S-6, quirk 13 (`z` accepts digits), quirk 24 (`[+05:30]`);
- three undocumented differences (findings 4 to 6 below);
- two Luxon bugs where xtime is right (finding 7);
- zone data (`EST`, finding 9).

Lines read: about 10,400. That is all of `src/parse/*` (3,683), all of `tests/parity.rs`, `tests/parity/*.rs` and `docs/parity.md` (about 5,000), `tools/check.sh`, `src/lib.rs`, `README.md`, `Cargo.toml`, `deviations.md`, proposal §7.13–7.14 and §8.2, `tests/parse_vectors.rs`, `tests/parse_support/mod.rs`, and section 7 plus the threat table of `docs/security.md`.

**Not read line by line:** `tests/never_panic.rs`, `tests/roundtrip.rs`, `tests/security_regressions.rs`, the body of `tests/api_surface.rs`, and `tests/parse_format.rs`, `parse_iso.rs`, `parse_technical.rs`, `parse_never_panic.rs`. For these I checked only the test inventory, the harness head of `never_panic.rs`, and that they pass. I did not skim the full rustdoc output for DX beyond the name-coverage scan in finding 11.

## Confirmed findings

### 1. Medium: `tools/check.sh` passes with forbidden constructs in library code
`tools/check.sh:139-177, 219-221`; claims in `docs/security.md:161-169` (rules 2, 4, 7) and rows T2, T3.

Reproducer (temporary, reverted): I added this to `src/parse/http.rs` and ran the full `tools/check.sh` (build, tests, doc, clippy, fmt, greps).

```rust
#[allow(
    dead_code,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) fn zz_bad(x: Option<u8>, a: &[u8], i: usize) -> u8 {
    use std::env::{var as zz_var, var_os as zz_os};
    use std::process::{abort as zz_abort, exit as zz_exit};
    if zz_var("ZZ").is_ok() || zz_os("ZY").is_some() { zz_exit(3); }
    if a.is_empty() { zz_abort(); }
    Option::unwrap(x) + a[i + 1]
}
```

Output: `check.sh: all checks passed`. The allowance count stayed at 7.

Why each check missed it:
- `\.unwrap\(\)` does not match the path form `Option::unwrap(x)`.
- `env::(var|…)` and `process::(exit|abort)` do not match a braced `use` list with two or more items (rustfmt keeps those).
- An item-level `#[allow(clippy::…)]` is only counted as "info", never refused.
- The count regex `allow\(clippy::` misses a multi-line attribute and one whose first entry is not a clippy lint.
- The range-proof check only matches the exact text `allow(clippy::arithmetic_side_effects)`, so the lint inside a list needs no proof.

Fix:
- Fail on any `allow(`/`expect(` attribute naming a `clippy::` lint outside a short allowlist. Join lines before matching.
- Grep for `\bunwrap\b`, `\bexpect\b`, `\bexit\b`, `\babort\b` and for `std::env` / `std::process` outside `util`.
- Alternatively add a `clippy.toml` `disallowed-methods` list.
- Reword `docs/security.md` §7 until then.

### 2. Medium: the lint-set check only looks for lint names
`tools/check.sh:158-162`.

- Changing `deny(` to `allow(` (or `warn(`) on `src/lib.rs:48` still prints `ok lib.rs carries the lint set of proposal 10.2` and `all checks passed` under `--no-cargo`. With `allow`, clippy then accepts every violation.
- Deleting a lint prints `FAIL lib.rs does not deny clippy::string_slice` followed by `ok lib.rs carries the lint set…`. The exit status is right; the "ok" line is wrong.

Fix: match the `deny(` block itself, and print the pass line only when no lint was missing.

### 3. Low: other `check.sh` weaknesses
- **Fake test module.** A block `#[rustfmt::skip]` / `#[cfg(test)]` / `mod zz {` / indented `}` followed by a normal function hides that function from every grep. `code_after_tests` ends the module at the first column-0 `}`, which is the function's own. Ran it: `ok the test module is the last item`, `ok no unwrap()`, fmt passes. Clippy still caught the `.unwrap()`, unless combined with finding 1.
- **Dependency grep.** An indented `[dependencies]` header, or a dotted key `dependencies.x = {…}`, passes "Cargo.toml declares no dependencies". Only the `Cargo.lock` count after a real cargo run catches it; `--no-cargo` does not.
- **Missing tools.** When clippy or rustfmt is absent the script prints "info" and still ends with "all checks passed". `docs/security.md` says it fails.
- **Working as claimed:** code after a test module is refused (tested); a changed `tzdb.bin` byte is refused (tested).

### 4. Low: `ru` macro tokens reject the text Luxon prints in UTC
`src/parse/tokens.rs:413-443` (literal parts of a macro expansion must match exactly).

| Input, format `DD`, locale `ru` | xtime | Luxon |
|---|---|---|
| `"7 дек. 1990\u{202f}г."` | `ERR unparsable` | valid |
| `"7 дек. 1990 г."` (U+0020) | valid | `unparsable` |

Luxon's expansion is `d MMM yyyyy<202f>г.`; xtime's is `d MMM yyyyy г.` with a plain space. This is a host/ICU detail: Luxon itself prints U+202F in UTC and U+0020 in IANA zones. The parity header covers the AM/PM case only.

Fix: inside macro-expanded literal parts, let each white-space character match any non-newline white space. Add the case to the L382 note.

### 5. Low: weekday names of both forms are accepted, with no note
`src/parse/tokens.rs:192-205`.

`from_format("Fr., 17. Juli 2020", "EEE, d. MMM yyyy", de)` is valid in xtime and `unparsable` in Luxon. Luxon's `EEE` parser only knows the stand-alone form `Fr`, although its own formatter prints `Fr.`. The xtime behaviour is the better one and round-trips. It is described only in a code comment; L375 has no note.

The comment "only input Luxon would reject is affected" is true for every case I generated, but it is not strictly guaranteed for adjacent ambiguous tokens.

### 6. Low: fractions that Luxon's float rounds up to 1000 ms
`src/parse/mod.rs:304-319`.

`from_iso("2020-01-01T00:00:00.99999999999999999999Z")` gives `…00.999Z` in xtime and `unit out of range` in Luxon. The test header of `tests/parse_vectors.rs` knows this and the generator filters such inputs out. `docs/parity.md` L398 and the README do not mention it.

### 7. Nit: two Luxon bugs where xtime is right are not noted in L384
- `fullwide` digits 8 and 9: Luxon parses `１９８２` as year 12. The L384 case comment says the expected value is Luxon's; for `fullwide` it is not.
- `u` / `uu` with a non-Latin numbering system: Luxon yields 0 ms; xtime yields the real fraction.

### 8. Low: `from_format_explain` reports no error for a `z` + `Z` mismatch
`src/parse/datetime.rs:353-365`.

`from_format_explain("2020-01-01 Europe/Paris +09:00", "yyyy-MM-dd z Z", …).error` is `None`, while `from_format` on the same input returns `offset mismatch`. The doc of `Explain::error` says field ranges are not checked, but does not mention the S-3 check.

Fix: document it, or run the check in explain.

### 9. Nit (zone data, outside this package): `[EST]` before standard time
`from_iso("1850-01-01T00:00[EST]")` has offset −18000 s in xtime and −19088 s in the oracle (its ICU links `EST` to `America/Panama` local mean time). `TZDB_VERSION` is `2026e`, so the embedded build seems to use a different backward-compatibility packaging from ICU's. This affects only dates before 1908.

### 10. Low: README examples are hand-copied, not mechanically tied
`README.md:32` says every example is also a test in `tests/api_surface.rs`. They are separate copies and already differ: the quick-start test has an `or_else` fallback the README lacks. Nothing fails if the README changes.

Fix: have a test read `README.md` and compare the blocks, or drop "cannot drift" from the test header.

### 11. Nit: public surface and metadata
- `tests/api_surface.rs` claims one use of every public item. A scan of the rustdoc output against the file found these names missing: `Duration::from_milliseconds`, field `FormatOptions::hour12`, variants `TzDataError::LeapSecondsUnsupported` and `TzDataError::NoDatabase`.
- `src/lib.rs:82` hard-codes `VERSION = "2026.11.0"` next to `Cargo.toml`. Only the L001 parity case ties the two.
- `Cargo.toml` has no `repository`, `documentation` or `homepage`; `cargo package` warns.
- The README links `docs/security.md` and `docs/security-review.md`, which are not in the package (`include` lists only `docs/parity.md`).
- Rust 1.85 as minimum is not checked by any tool. I found no let-chains in `src`.

## Suspected (not confirmed)

- **Oracle version.** Behaviours I do not recall in the published 3.7.2 tag, and which the project took from master f427515:
  - the 12-hour validation message (L372, L035);
  - the abbreviated interval ends via `parseISOIntervalEnd` (L231, L409);
  - possibly `toRelative` `rounding` (L168) and `signMode` (L222).

  If any of these is absent from the tag, the phrase "Luxon 3.7.2" in `docs/parity.md:1,10`, `README.md:5`, `LUXON_PARITY_VERSION` and `tests/parse_vectors/gen.mjs:1` is inaccurate for those rows. Recommendation: name the commit in `docs/parity.md` and the research report.
- The pattern text for `hanidec` (`[〇一二…]`) differs from Luxon's class, which contains `|` characters. Cosmetic.

## Parity audit

**Rows sampled:** all 419 rows with cases were read against their test cases; about 135 rows had their asserted values re-computed in the oracle (138 of 140 value groups identical).

**Are the cases meaningful?** Yes. Every case asserts concrete values (ISO strings, millisecond counts, exact messages) and would fail if the feature broke. Two structural limits:
- a row needs only one case;
- a skipped case (no zone data or no optional locales) still counts as "has a case". The count of skips is printed.

**Statuses I judge too generous:**

| ID | Now | Proposed | Why |
|---|---|---|---|
| L010 | A | V | "`InvalidZone` export → an unknown zone is an `Err`" is the validity model. L293 describes the same thing and is V. |
| L302 | A | V | `throwOnInvalid` cannot be switched off. L418 describes the same thing and is V. |
| L223 | D | P | Of the number-format options only `maximum_fraction_digits` exists; that is missing behaviour even for `en-US`. No strict effect. |

**Recomputed scores if applied:**

| Reading | Now | After |
|---|---|---|
| Strict | 92.3% (389.5 / 422) | 92.1% (388.5 / 422) |
| Nominal | 98.2% | 98.1% |
| Conservative | 94.2% | 94.2% |

The strict score stays above the 90% floor.

**Sensitivity.** Six F rows carry a security-default difference with no way to get Luxon's answer: L399 (offset minutes), L022, L396, L377 (weekday or week 0), L231, L409 (second `/`). The matrix keeps them F under a rule that names only the proposal §8.2 quirks; S-4 to S-6 are not in that list. If all six were P the strict score would be 91.4% (385.5 / 422). I do not propose that change, but the rule text at `docs/parity.md:39-41` should name the S-table.

**Notes that are missing or stale (no score effect):**
- L029 and L033: no note, although their defaults differ (S-1, S-2, S-3, S-5, S-6).
- L022, L375, L377, L396: weekday or week 0 is refused.
- L375: both name forms are accepted (finding 5).
- L382: finding 4.
- L384: finding 7.
- L398: finding 6.
- L231: second `/`.
- L411 is A, but it is a changed default rather than a shape adaptation. The score is the same.

## Parsing source: reasoning checks

- The greedy-only reading of the ISO, SQL and RFC 2822 grammars is sound. For each optional group I checked that the following character cannot start the group. The differential agrees.
- The `from_format` search is correct: choice order, the failure memo, trailing-dot give-back, the lazy `z`, the offset shapes and insertion-order key handling all match the oracle (`"H h H"`, `q` overriding `M`), including with adjacent tokens.
- Error precedence matches: unparsable, then the `a` + `H` conflict, then the 12-hour range, then the zone error.
- `Explain` on input that is too long or a format that is too long returns an error value without panicking.
