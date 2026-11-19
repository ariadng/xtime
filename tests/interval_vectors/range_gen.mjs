#!/usr/bin/env node
// Range vectors for `Interval::to_locale_string`, produced by
// `Intl.DateTimeFormat#formatRange` of the running Node (what Luxon's
// `Interval#toLocaleString` calls). Development-time only. The checked-in
// vectors were made with Node 22 (ICU 78.3, CLDR 48).
//
//   node tests/interval_vectors/range_gen.mjs [random-count] [seed] > cases.tsv
//
// Each line is: locale, preset name, start and end in epoch milliseconds,
// and what Intl prints in UTC. White space is kept as Intl prints it
// (U+2009 and U+202F included), written with `\u{…}` escapes.
//
// The sixth column of `ranges.tsv` (what xtime prints where that differs)
// is added by the ignored test `regenerate_ranges` in
// tests/interval_format.rs:
//
//   XTIME_RANGES_IN=cases.tsv XTIME_RANGES_OUT=tests/interval_vectors/ranges.tsv \
//     cargo test --test interval_format regenerate_ranges -- --ignored

const LOCALES = ["en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id"];
const n = "numeric";
const DATE_SHORT = { year: n, month: n, day: n };
const DATE_MED = { year: n, month: "short", day: n };
const DATE_FULL = { year: n, month: "long", day: n };
const DATE_HUGE = { ...DATE_FULL, weekday: "long" };
const T = { hour: n, minute: n };
const TS = { ...T, second: n };
const H23 = { hourCycle: "h23" };
const PRESETS = {
  DATE_SHORT,
  DATE_MED,
  DATE_MED_WITH_WEEKDAY: { ...DATE_MED, weekday: "short" },
  DATE_FULL,
  DATE_HUGE,
  TIME_SIMPLE: T,
  TIME_WITH_SECONDS: TS,
  TIME_24_SIMPLE: { ...T, ...H23 },
  TIME_24_WITH_SECONDS: { ...TS, ...H23 },
  DATETIME_SHORT: { ...DATE_SHORT, ...T },
  DATETIME_SHORT_WITH_SECONDS: { ...DATE_SHORT, ...TS },
  DATETIME_MED: { ...DATE_MED, ...T },
  DATETIME_MED_WITH_SECONDS: { ...DATE_MED, ...TS },
  DATETIME_MED_WITH_WEEKDAY: { ...DATE_MED, weekday: "short", ...T },
  DATETIME_FULL: { ...DATE_FULL, ...T, timeZoneName: "short" },
  DATETIME_HUGE: { ...DATE_HUGE, ...T, timeZoneName: "long" },
};

const count = Number(process.argv[2] ?? 600);
let seed = Number(process.argv[3] ?? 20261119);
function rnd() {
  seed |= 0;
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];

function esc(text) {
  let out = "";
  for (const ch of text) {
    const cp = ch.codePointAt(0);
    if (cp === 0x2009 || cp === 0x202f || cp === 0xa0 || cp === 0x5c) out += `\\u{${cp.toString(16)}}`;
    else out += ch;
  }
  return out;
}

function line(locale, preset, a, b) {
  const fmt = new Intl.DateTimeFormat(locale, { ...PRESETS[preset], timeZone: "UTC" });
  console.log([locale, preset, a, b, esc(fmt.formatRange(new Date(a), new Date(b)))].join("\t"));
}

const MIN = 60000;
const HOUR = 60 * MIN;
const DAY = 24 * HOUR;
// 2022-11-07 17:00 to 19:00 (same half day), 09:00 to 15:30 (across noon),
// to the 9th (same month), to December (same year), to 2023, same instant.
const base = Date.UTC(2022, 10, 7, 17, 0, 0);
const morning = Date.UTC(2022, 10, 7, 9, 0, 0);
const FIXED = [
  [base, base + 2 * HOUR],
  [morning, morning + 6 * HOUR + 30 * MIN],
  [base, base + 2 * DAY],
  [base, Date.UTC(2022, 11, 25, 8, 15, 30)],
  [base, Date.UTC(2023, 0, 3, 8, 15, 30)],
  [base, base],
  [base, base + 20 * MIN],
];
if (!process.argv.includes("--random-only")) {
  for (const locale of LOCALES) for (const preset of Object.keys(PRESETS)) for (const [a, b] of FIXED) line(locale, preset, a, b);
}
for (let i = 0; i < count; i++) {
  const a = Date.UTC(1990, 0, 1) + Math.floor(rnd() * (Date.UTC(2040, 0, 1) - Date.UTC(1990, 0, 1)));
  // Half of the pairs are on one day, the others up to two years apart.
  const span = pick([rnd() * 6 * HOUR, rnd() * 6 * HOUR, rnd() * 20 * DAY, rnd() * 300 * DAY, rnd() * 700 * DAY]);
  let b = a + Math.floor(span);
  if (span < 6 * HOUR) b = Math.min(b, Math.floor(a / DAY) * DAY + DAY - 1);
  line(pick(LOCALES), pick(Object.keys(PRESETS)), a, b);
}
