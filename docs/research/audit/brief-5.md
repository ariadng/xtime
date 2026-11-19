# BRIEF 5 — Formatting and parsing (tokens and grammars)

You are auditing a research report on the JavaScript date library Luxon 3.7.2, written so that a team can build a Rust port. Your area is **formatting and parsing**: the toFormat and fromFormat tokens, macro tokens, and the ISO, RFC 2822, HTTP and SQL grammars.

**Setup**
1. Get the Luxon source at version 3.7.2. If `/tmp/claude-0/-home-user-xtime/83f67569-4fbf-5168-9b7f-28f7015c8618/scratchpad/src/luxon` exists and is readable, use it. Otherwise clone it into a new empty directory under your own scratchpad: `git clone --depth 1 --branch 3.7.2 https://github.com/moment/luxon.git`. Confirm that `src/luxon.js` contains `VERSION = "3.7.2"`.
2. Use Node at `/opt/node22/bin/node`. Write each test script as an `.mjs` file in a separate directory of your own. Import from `<clone>/src/luxon.js` and run with `TZ=America/New_York`. Pin "now" with `Settings.now = () => Date.UTC(2020,6,15,12,34,56,789)`.

**Read**
- `src/impl/formatter.js`, `src/impl/tokenParser.js`, `src/impl/regexParser.js`, `src/impl/english.js`, `src/impl/formats.js` and `src/impl/digits.js`.
- The parsing and formatting parts of `src/datetime.js`: fromISO, fromRFC2822, fromHTTP, fromSQL, fromFormat, fromFormatExplain, buildFormatParser, fromFormatParser, parseFormatForOpts, expandFormat, toFormat, toLocaleString, toRFC2822, toHTTP, the toSQL methods, and toISOWeekDate.
- The tests in `test/datetime/format.test.js`, `toFormat.test.js`, `tokenParse.test.js`, `regexParse.test.js` and `degrade.test.js`.
- `docs/formatting.md` and `docs/parsing.md`, including their token tables.

**Compare against the report** at `/home/user/xtime/docs/research/luxon-research.md`. The relevant parts are:
- inventory groups 1.19, 1.20 and 1.22;
- sections 5.1–5.9 and 5.13;
- section 7.5 (parsing) and 7.6 (formatting), and quirks 13, 14, 16 and 17 in section 9.

Check every token row of both token tables against the source, one by one. Check every regex in sections 5.5, 5.7, 5.8 and 5.9 against `regexParser.js` character by character.

**Report three things.**

(a) **Missing items.** List any token, macro, option or accepted input form missing from the inventory, for example parse tokens such as `yyyyy` and `ooo`, the special `" "` macro token, the `TokenParser` properties, and the `allowZ` behaviour.

(b) **Wrong statements.** For each, quote the report and give the correct statement with evidence (source line plus Node snippet and exact output).

(c) **Extra edge cases.** Give 25–40 cases taken from `regexParse.test.js`, `tokenParse.test.js` and `toFormat.test.js` that a port could plausibly get wrong. Include accepted and rejected ISO strings (with exact `toISO()` output or invalid reason), RFC 2822 inputs with comments and obsolete zones, HTTP formats, SQL with zones, fromFormat with locales, numbering systems, meridiems, quotes and macros, and toFormat outputs for negative and extended years. Give each as an exact expression with its exact output, verified by running it.

**Output.** Write `/home/user/xtime/docs/research/audit/area-5.md` with these sections:
- `## Missing items`;
- `## Corrections`;
- `## Extra edge cases`, as a table `| area | expression | expected |` with area = "Format/Parse".

Do not modify the report. Do not commit. Only include outputs you actually ran.
