# BRIEF 4 — Zones, Settings, Info

You are auditing a research report on the JavaScript date library Luxon 3.7.2, written so that a team can build a Rust port. Your area is **Zones, Settings, Info and locale resolution**.

**Setup**
1. Get the Luxon source at version 3.7.2. If `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/src/luxon` exists and is readable, use it. Otherwise clone it into a new empty directory under your own scratchpad: `git clone --depth 1 --branch 3.7.2 https://github.com/moment/luxon.git`. Confirm that `src/luxon.js` contains `VERSION = "3.7.2"`.
2. Use Node at `/opt/node22/bin/node`. Write each test script as an `.mjs` file in a separate directory of your own. Import from `<clone>/src/luxon.js` and run with `TZ=America/New_York`. Record `process.versions.icu` and `process.versions.tz` in your output, because locale results depend on ICU.

**Read**
- `src/zone.js` and `src/zones/*.js`.
- `src/impl/zoneUtil.js`, `src/settings.js`, `src/info.js`.
- `src/impl/locale.js` (Locale.create, clone, listingMode, isEnglish, the week settings functions, parseLocaleString, PolyDateFormatter's handling of fixed and custom zones).
- From `src/impl/util.js`: `formatOffset`, `signedOffset`, `parseZoneInfo`, `validateWeekSettings`.
- The tests in `test/zones/*.test.js`, `test/info/*.test.js`, `test/datetime/zone.test.js` and `test/datetime/localeWeek.test.js`.
- `docs/zones.md` and `docs/intl.md`.

**Compare against the report** at `/home/user/xtime/docs/research/luxon-research.md`. The relevant parts are:
- inventory groups 1.15–1.17;
- section 2.4 (Settings defaults) and section 2.5 (locale resolution);
- section 3.3 (zone offsets, including the claim that pre-1900 local-mean-time offsets are fractional minutes, such as −296.0333… for New York in 1800);
- section 6 (6.1 zone specifier table, 6.2 Info);
- section 8 (the runtime-dependency table) and section 9 quirks 19, 24 and 25.

**Report three things.**

(a) **Missing items.** List any API item, option or behaviour rule missing from the inventory, for example: `Info.normalizeZone` cases; the exact getter/setter semantics of `Settings.defaultZone`; the effects of `Settings.resetCaches`; the `Zone` base class throwing `ZoneIsAbstractError`; IANAZone's `isValid`, `ianaName` and `name` canonicalization.

(b) **Wrong statements.** For each, quote the report and give the correct statement with evidence (source line plus Node snippet and exact output).

(c) **Extra edge cases.** Give 15–30 cases from the tests that a port could plausibly get wrong, for example:
- zone strings such as `"UTC+0:30"`, `"utc-00:30"`, `"Etc/GMT+12"`, empty string, and numeric offsets;
- `FixedOffsetZone.parseSpecifier` inputs;
- `formatOffset` for negative half-hour offsets;
- `offsetName` for fixed and IANA zones;
- `Info.months` and `Info.weekdays` with different locales and lengths;
- `Settings.twoDigitCutoffYear`;
- week settings validation errors.

Give each as an exact expression with its exact output, verified by running it, and note any result that depends on the ICU version.

**Output.** Write `/home/user/xtime/docs/research/audit/area-4.md` with these sections:
- `## Missing items`;
- `## Corrections`;
- `## Extra edge cases`, as a table `| area | expression | expected |` with area = "Zones/Settings/Info".

Do not modify the report. Do not commit. Only include outputs you actually ran.
