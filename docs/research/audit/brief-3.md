# BRIEF 3 — Interval

You are auditing a research report on the JavaScript date library Luxon 3.7.2, written so that a team can build a Rust port. Your area is the **Interval class**.

**Setup**
1. Get the Luxon source at version 3.7.2. If `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/src/luxon` exists and is readable, use it. Otherwise clone it into a new empty directory under your own scratchpad: `git clone --depth 1 --branch 3.7.2 https://github.com/moment/luxon.git`. Confirm that `src/luxon.js` contains `VERSION = "3.7.2"`.
2. Use Node at `/opt/node22/bin/node`. Write each test script as an `.mjs` file in a separate directory of your own. Import from `<clone>/src/luxon.js` and run with `TZ=America/New_York`.

**Read**
- `src/interval.js`, the whole file.
- From `src/impl/regexParser.js`: `parseISOIntervalEnd` and `partialIsoIntervalEndDate`.
- From `src/datetime.js`: `parseDataToDateTime`, `friendlyDateTime`, `diff`.
- From `src/impl/formatter.js`: `formatInterval`.
- The tests in `test/interval/*.test.js` (`create`, `format`, `getters`, `info`, `localeWeek`, `many`, `parse`, `proto`, `setter`, `typecheck`).

**Compare against the report** at `/home/user/xtime/docs/research/luxon-research.md`. The relevant parts are:
- inventory groups 1.12–1.14;
- section 4B (Interval algorithms);
- section 5.11 (Interval ISO parsing);
- section 7.8, plus the Interval items in section 7.4 and in section 9 (quirks 11 and 12).

Re-run every verified example in sections 4B and 5.11.

**Report three things.**

(a) **Missing items.** List every Interval method, getter, static, option or behaviour rule missing from the inventory, for example `toISO` options, `toISOTime` options, `count`'s `useLocaleWeeks`, and the `opts` for `toDuration`.

(b) **Wrong statements.** For each, quote the report and give the correct statement with evidence (source line plus Node snippet and exact output). Check in particular these algorithms: xor (including tie ordering when endpoints coincide), merge, difference, count, splitBy and divideEqually.

(c) **Extra edge cases.** Give 15–30 cases from `test/interval/*` that a port could plausibly get wrong, for example: empty intervals in overlaps/engulfs/contains; endpoints in different zones; `fromISO` with abbreviated ends, offsets and setZone; `count` across DST; `splitAt` with out-of-range points; `xor` of identical intervals; `toFormat` with a separator. Give each as an exact expression with its exact output, verified by running it.

**Output.** Write `/home/user/xtime/docs/research/audit/area-3.md` with these sections:
- `## Missing items`;
- `## Corrections`;
- `## Extra edge cases`, as a table `| area | expression | expected |` with area = "Interval".

Do not modify the report. Do not commit. Only include outputs you actually ran.
