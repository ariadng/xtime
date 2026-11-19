# BRIEF 2 — Duration

You are auditing a research report on the JavaScript date library Luxon 3.7.2, written so that a team can build a Rust port. Your area is the **Duration class**.

**Setup**
1. Get the Luxon source at version 3.7.2. If `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/src/luxon` exists and is readable, use it. Otherwise clone it into a new empty directory under your own scratchpad: `git clone --depth 1 --branch 3.7.2 https://github.com/moment/luxon.git`. Confirm that `src/luxon.js` contains `VERSION = "3.7.2"`.
2. Use Node at `/opt/node22/bin/node`. Write each test script as an `.mjs` file in a separate directory of your own. Import from `<clone>/src/luxon.js` (ES module) and run with `TZ=America/New_York`.

**Read**
- `src/duration.js`, the whole file.
- From `src/impl/formatter.js`: `formatDurationFromString` and `num`.
- From `src/impl/regexParser.js`: `isoDuration`, `extractISODuration`, `parseISOTimeOnly`.
- From `src/impl/locale.js`: `PolyNumberFormatter` and `listFormatter`.
- `src/impl/util.js` (`roundTo`, `snapFloatingPoint`, `asNumber`, `normalizeObject`).
- The tests in `test/duration/*.test.js` (`accuracy`, `create`, `customMatrix`, `equality`, `format`, `getters`, `info`, `invalid`, `math`, `parse`, `proto`, `reconfigure`, `set`, `typecheck`, `units`).
- `docs/math.md` (the duration sections).

**Compare against the report** at `/home/user/xtime/docs/research/luxon-research.md`. The relevant parts are:
- inventory groups 1.9–1.11 and 1.21;
- section 4 (4.1–4.11): the conversion matrices, the four-pass `shiftTo` algorithm, normalize/rescale/shiftToAll, toISO, toISOTime, toFormat with signMode, toHuman;
- section 5.10 (ISO duration grammar);
- the Duration rows in section 7.7 and quirks 6–10 in section 9.

Recompute every number in the casual and longterm matrix tables, and every shiftTo/normalize/rescale/as example, by running them.

**Report three things.**

(a) **Missing items.** List any Duration API item, option, token or behaviour rule missing from the inventory, for example the `round` option, Intl options that toHuman passes through, and `toMillis` versus `valueOf`.

(b) **Wrong statements.** For each, quote the report and give the correct statement with evidence: the source line plus a Node snippet and its exact output. Pay particular attention to the claimed `reconfigure({conversionAccuracy})` matrix bug, which says the matrix is not switched so one year still converts to 365 days. Verify it.

(c) **Extra edge cases.** Give 15–30 cases from `test/duration/*` that a port could plausibly get wrong, such as mixed-sign normalize, shiftTo with fractions, ISO parse and format round-trips, `toFormat` padding and signs, custom matrices, and `toHuman` in en-US. Give each as an exact expression with its exact output, verified by running it.

**Output.** Write `/home/user/xtime/docs/research/audit/area-2.md` with these sections:
- `## Missing items`;
- `## Corrections`;
- `## Extra edge cases`, as a table `| area | expression | expected |` with area = "Duration".

Do not modify the report. Do not commit. Only include outputs you actually ran.
