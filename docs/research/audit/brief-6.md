# BRIEF 6 — Validity, math and edge cases

You are auditing a research report on the JavaScript date library Luxon 3.7.2, written so that a team can build a Rust port. Your area is **the validity model, date math and edge cases**: DST handling, month clamping, the order units are applied in, diff, startOf/endOf with weeks, the supported year range, and immutability.

**Setup**
1. Get the Luxon source at version 3.7.2. If `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/src/luxon` exists and is readable, use it. Otherwise clone it into a new empty directory under your own scratchpad: `git clone --depth 1 --branch 3.7.2 https://github.com/moment/luxon.git`. Confirm that `src/luxon.js` contains `VERSION = "3.7.2"`.
2. Use Node at `/opt/node22/bin/node`. Write each test script as an `.mjs` file in a separate directory of your own. Import from `<clone>/src/luxon.js` and run with `TZ=America/New_York`. Where the answer depends on "now", pin it with `Settings.now` and say what you pinned it to.

**Read**
- From `src/datetime.js`: `fixOffset`, `adjustTime`, `objToTS`, `quickDT`, `guessOffsetForZone`, `fromObject`, `set`, `startOf`, `endOf`, `hasSame`, `getPossibleOffsets`, `isInDST`, `invalid`, and the constructor.
- `src/impl/diff.js` and `src/impl/conversions.js`.
- From `src/impl/util.js`: `objToLocalTS`, `daysInMonth`, `weeksInWeekYear`.
- `src/impl/invalid.js` and `src/errors.js`.
- The tests in `test/datetime/dst.test.js`, `diff.test.js`, `math.test.js`, `invalid.test.js`, `localeWeek.test.js`, `set.test.js` and `create.test.js`.
- `docs/math.md`, `docs/validity.md` and `docs/zones.md` (the DST sections).

**Compare against the report** at `/home/user/xtime/docs/research/luxon-research.md`. The relevant parts are:
- inventory group 1.23 and group 1.18 (errors);
- section 3.2 (DST gap and overlap resolution, including the table of which offset guess each API uses);
- sections 3.4–3.10 and 3.12;
- section 7.1–7.4;
- section 9 quirks 1–4.

Re-run every row of the diff table in section 3.8 and every row of tables 7.1–7.4.

**Report three things.**

(a) **Missing items.** List any behaviour rule, error class or invalid reason missing from the inventory, and every distinct `invalidReason` string Luxon can produce.

(b) **Wrong statements.** For each, quote the report and give the correct statement with evidence (source line plus Node snippet and exact output). Scrutinise in particular:
- the transcription of `fixOffset`;
- the claim that `set()` doesn't check ranges and rolls values over;
- the fractional-unit rule in `plus`;
- the description of the `diff` highWater/cursor algorithm.

(c) **Extra edge cases.** Give 20–35 cases from the tests that a port could plausibly get wrong, for example:
- DST in Southern-hemisphere zones and in zones with half-hour DST (Australia/Lord_Howe);
- diffs crossing DST and leap years;
- negative and extended years;
- plus/minus near the ±8.64e15 ms limit;
- startOf/endOf with `useLocaleWeeks`;
- `hasSame` across zones;
- `invalid()` propagation.

Give each as an exact expression with its exact output, verified by running it.

**Output.** Write `/home/user/xtime/docs/research/audit/area-6.md` with these sections:
- `## Missing items`;
- `## Corrections`;
- `## Extra edge cases`, as a table `| area | expression | expected |` with area = "Validity/Math".

Do not modify the report. Do not commit. Only include outputs you actually ran.
