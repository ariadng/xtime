# BRIEF 1 — DateTime API

You are auditing a research report on the JavaScript date library Luxon 3.7.2, written so that a team can build a Rust port. Your area is the **DateTime class API**.

**Setup**
1. Get the Luxon source at version 3.7.2. If `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/src/luxon` exists and is readable, use it. Otherwise clone it into a new empty directory under your own scratchpad: `git clone --depth 1 --branch 3.7.2 https://github.com/moment/luxon.git`. Confirm that `src/luxon.js` contains `VERSION = "3.7.2"`.
2. Use Node at `/opt/node22/bin/node`. Write each test script as an `.mjs` file in a separate directory of your own (not inside the clone). Import with an absolute path: `import { DateTime, Duration, Interval, Info, Settings, IANAZone, FixedOffsetZone, SystemZone, InvalidZone, Zone } from "<clone>/src/luxon.js";`. Always run with `TZ=America/New_York`.
3. To make "now" deterministic, set `Settings.now = () => Date.UTC(2020,6,15,12,34,56,789)`.

**Read**
- `src/datetime.js`, the whole file.
- The tests in `test/datetime/*.test.js`, especially `create`, `getters`, `set`, `transform`, `reconfigure`, `relative`, `misc`, `proto`, `typecheck`, `equality`, `many`.
- `docs/tour.md`, `docs/formatting.md` (the toLocaleString sections) and `docs/intl.md`.

**Compare against the report** at `/home/user/xtime/docs/research/luxon-research.md`. The relevant parts for you are:
- section 0.2;
- inventory groups 1.1–1.8 (IDs L001–L177 or so);
- sections 3.1–3.11 and 3.13 (constructors, getters, setZone, reconfigure, set, plus/minus, startOf/endOf, toRelative, output methods);
- section 5.12 (ISO output).

**Report three things.**

(a) **Missing items.** List every public DateTime static method, instance method, getter, option or behaviour rule that does not appear as an inventory line. Use the class's methods and their JSDoc as ground truth. Check every option of every method one by one, for example `toRelative`'s `padding`/`rounding`/`numberingSystem` and `setZone`'s `keepCalendarTime`.

(b) **Wrong statements.** For each one, quote the report sentence, then give the correct behaviour with evidence: the source line, plus a Node snippet and its exact printed output.

(c) **Extra edge cases.** Find 15–30 cases from `test/datetime/*` (or ones you construct) that a Rust port could plausibly get wrong and that are not already in the report's section 7. Give each one as an exact JS expression with the exact expected output, verified by running it. Leave out anything that depends on the current wall clock unless `Settings.now` is pinned.

**Output.** Write exactly one Markdown file, `/home/user/xtime/docs/research/audit/area-1.md`, creating the directory if needed. Use these sections:
- `## Missing items`, as a bullet list, each bullet with a source reference;
- `## Corrections`, each with: report quote, correct statement, evidence;
- `## Extra edge cases`, as a table `| area | expression | expected |` with area = "DateTime".

Do not modify the report. Do not commit to git. Only include outputs you actually ran.
