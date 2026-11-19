#!/usr/bin/env node
// Vectors for the Indonesian locale (`id`), produced by real Luxon on top
// of `Intl` of the running Node. Development-time only; nothing in
// `cargo build` or `cargo test` runs it. The checked-in vectors were made
// with Luxon master f427515 (the reference of this project; it reports
// version 3.7.2) on Node 22.23.5 (ICU 78.3,
// CLDR 48.0).
//
//   git clone https://github.com/moment/luxon && git -C luxon checkout f427515
//   node tests/locale_vectors/id_gen.mjs <path to luxon/src/luxon.js> > tests/locale_vectors/id.tsv
//
// Columns: kind, locale tag, zone, epoch milliseconds, argument, what Luxon
// gives.
//
//   P    toLocaleString(DateTime.<argument>)
//   T    toFormat(<argument>)
//   R    toLocaleParts(DateTime.<argument>), `type=value` joined by U+001F
//   REL  toRelative: argument `base ms|style|unit or -`
//   CAL  toRelativeCalendar: argument `base ms|unit or -`
//   HUM  Duration#toHuman: argument `unit=value,…|listStyle|unitDisplay`
//   INF  Info: argument `function` or `function:length`; lists joined by U+001F
//   EXP  DateTime.expandFormat(<argument>)
//   PFO  DateTime.parseFormatForOpts(DateTime.<argument>)
//
// The tags are `id`, `id-ID` and the old tag `in`, which `Intl` reads as
// `id`. Zone names are left out (only UTC is used where a preset prints
// one): they are English in xtime for every locale. U+202F and U+00A0 are
// written as a plain space.

import { pathToFileURL } from "node:url";

const { DateTime, Duration, Info, Settings } = await import(pathToFileURL(process.argv[2]).href);
Settings.defaultLocale = "en-US";
Settings.defaultZone = "utc";

const TAGS = ["id", "id", "id", "id-ID", "in"];
const PRESETS = [
  "DATE_SHORT",
  "DATE_MED",
  "DATE_MED_WITH_WEEKDAY",
  "DATE_FULL",
  "DATE_HUGE",
  "TIME_SIMPLE",
  "TIME_WITH_SECONDS",
  "TIME_WITH_SHORT_OFFSET",
  "TIME_WITH_LONG_OFFSET",
  "TIME_24_SIMPLE",
  "TIME_24_WITH_SECONDS",
  "TIME_24_WITH_SHORT_OFFSET",
  "TIME_24_WITH_LONG_OFFSET",
  "DATETIME_SHORT",
  "DATETIME_SHORT_WITH_SECONDS",
  "DATETIME_MED",
  "DATETIME_MED_WITH_SECONDS",
  "DATETIME_MED_WITH_WEEKDAY",
  "DATETIME_FULL",
  "DATETIME_FULL_WITH_SECONDS",
  "DATETIME_HUGE",
  "DATETIME_HUGE_WITH_SECONDS",
];
const ZONED = new Set(PRESETS.filter((p) => /OFFSET|FULL|HUGE/.test(p) && /TIME/.test(p)));
const FORMATS = [
  "EEEE|EEE|EEEEE|cccc|ccc|ccccc",
  "MMMM|MMM|MMMMM|LLLL|LLL|LLLLL",
  "a|G|GG|GGGGG|y|M|d",
  "D|DD|DDD|DDDD",
  "t|tt|T|TT",
  "f|ff|F|FF",
  "n|nn|ii|iiii|W|kkkk",
  "d MMMM yyyy 'pukul' HH.mm",
];
const SEP = "\x1f";

let seed = 20261119;
function rnd() {
  // mulberry32
  seed |= 0;
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];
const int = (lo, hi) => lo + Math.floor(rnd() * (hi - lo + 1));

const FIXED = [Date.UTC(2014, 7, 6, 13, 7, 4, 54), Date.UTC(2009, 0, 5, 3, 4, 5), Date.UTC(1983, 9, 14, 13, 30, 23), Date.UTC(-43, 2, 15, 0, 0, 0)];
const instant = () => (rnd() < 0.3 ? pick(FIXED) : Math.floor(Date.UTC(1900, 0, 1) + rnd() * (Date.UTC(2100, 0, 1) - Date.UTC(1900, 0, 1))));

const clean = (text) => String(text).replace(/[\u202f\u00a0]/g, " ");
const rows = [];
function row(kind, tag, zone, ms, arg, value) {
  const text = clean(value);
  if (/[\t\n]/.test(text)) throw new Error("tab in output");
  rows.push([kind, tag, zone, ms, arg, text].join("\t"));
}

for (const preset of PRESETS) {
  for (let i = 0; i < 8; i++) {
    const tag = pick(TAGS);
    const zone = pick(ZONED.has(preset) ? ["utc"] : ["utc", "Asia/Jakarta", "America/New_York"]);
    const ms = instant();
    row("P", tag, zone, ms, preset, DateTime.fromMillis(ms, { zone, locale: tag }).toLocaleString(DateTime[preset]));
  }
}
for (const fmt of FORMATS) {
  for (let i = 0; i < 12; i++) {
    const tag = pick(TAGS);
    const zone = pick(["utc", "Asia/Jakarta"]);
    const ms = instant();
    row("T", tag, zone, ms, fmt, DateTime.fromMillis(ms, { zone, locale: tag }).toFormat(fmt));
  }
}
for (const preset of ["DATE_SHORT", "DATE_HUGE", "TIME_SIMPLE", "DATETIME_MED_WITH_SECONDS", "DATETIME_FULL"]) {
  for (let i = 0; i < 3; i++) {
    const ms = instant();
    const parts = DateTime.fromMillis(ms, { zone: "utc", locale: "id" }).toLocaleParts(DateTime[preset]);
    row("R", "id", "utc", ms, preset, parts.map((p) => `${p.type}=${p.value}`).join(SEP));
  }
}

// Relative times around a fixed base.
const BASE = Date.UTC(2020, 6, 15, 12, 34, 56, 789);
const UNITS = ["years", "quarters", "months", "weeks", "days", "hours", "minutes", "seconds"];
const base = DateTime.fromMillis(BASE, { zone: "utc" });
const offsets = [];
for (const unit of UNITS) for (const n of [-25, -5, -2, -1, 1, 2, 3, 12]) offsets.push({ [unit]: n });
offsets.push({ seconds: 0 }, { hours: 36 }, { days: -1, hours: -12 }, { months: 1, days: 10 }, { milliseconds: 500 });
for (const offset of offsets) {
  const tag = pick(TAGS);
  const dt = base.plus(offset).setLocale(tag);
  for (const style of ["long", "short", "narrow"]) {
    row("REL", tag, "utc", dt.toMillis(), `${BASE}|${style}|-`, dt.toRelative({ base, style }));
  }
  const unit = pick(UNITS);
  row("REL", tag, "utc", dt.toMillis(), `${BASE}|long|${unit}`, dt.toRelative({ base, unit }));
  row("CAL", tag, "utc", dt.toMillis(), `${BASE}|-`, dt.toRelativeCalendar({ base }));
  const calUnit = pick(["years", "quarters", "months", "weeks", "days"]);
  row("CAL", tag, "utc", dt.toMillis(), `${BASE}|${calUnit}`, dt.toRelativeCalendar({ base, unit: calUnit }));
}

// Durations.
const HUMAN_UNITS = ["years", "months", "weeks", "days", "hours", "minutes", "seconds", "milliseconds"];
for (let i = 0; i < 80; i++) {
  const obj = {};
  const count = int(1, 4);
  for (let k = 0; k < count; k++) {
    const r = rnd();
    obj[pick(HUMAN_UNITS)] = r < 0.15 ? 1 : r < 0.25 ? 0 : r < 0.4 ? Number((rnd() * 20).toFixed(int(1, 3))) : r < 0.5 ? int(1000, 2000000) : int(-3, 60);
  }
  const listStyle = pick(["long", "short", "narrow"]);
  const unitDisplay = pick(["long", "short", "narrow"]);
  const tag = pick(TAGS);
  const text = Duration.fromObject(obj, { locale: tag }).toHuman({ listStyle, unitDisplay });
  const spec = HUMAN_UNITS.filter((u) => u in obj)
    .map((u) => `${u}=${obj[u]}`)
    .join(",");
  row("HUM", tag, "-", 0, `${spec}|${listStyle}|${unitDisplay}`, text);
}

// Info.
for (const tag of ["id", "id-ID", "in"]) {
  const opts = { locale: tag };
  for (const length of ["numeric", "2-digit", "narrow", "short", "long"]) {
    row("INF", tag, "-", 0, `months:${length}`, Info.months(length, opts).join(SEP));
    row("INF", tag, "-", 0, `monthsFormat:${length}`, Info.monthsFormat(length, opts).join(SEP));
  }
  for (const length of ["narrow", "short", "long"]) {
    row("INF", tag, "-", 0, `weekdays:${length}`, Info.weekdays(length, opts).join(SEP));
    row("INF", tag, "-", 0, `weekdaysFormat:${length}`, Info.weekdaysFormat(length, opts).join(SEP));
    row("INF", tag, "-", 0, `eras:${length === "narrow" ? "short" : length}`, Info.eras(length === "narrow" ? "short" : length, opts).join(SEP));
  }
  row("INF", tag, "-", 0, "meridiems", Info.meridiems(opts).join(SEP));
  row("INF", tag, "-", 0, "startOfWeek", Info.getStartOfWeek(opts));
  row("INF", tag, "-", 0, "minimumDays", Info.getMinimumDaysInFirstWeek(opts));
  row("INF", tag, "-", 0, "weekend", Info.getWeekendWeekdays(opts).join(SEP));
}

for (const fmt of ["D", "DD", "DDD", "DDDD", "t", "tt", "T", "TT", "f", "ff", "F", "FF", "yyyy 'x' D t"]) {
  row("EXP", "id", "-", 0, fmt, DateTime.expandFormat(fmt, { locale: "id" }));
}
for (const preset of ["DATE_SHORT", "DATE_MED", "DATE_FULL", "DATE_HUGE", "TIME_SIMPLE", "TIME_24_WITH_SECONDS", "DATETIME_MED", "DATETIME_SHORT_WITH_SECONDS"]) {
  row("PFO", "id", "-", 0, preset, DateTime.parseFormatForOpts(DateTime[preset], { locale: "id" }));
}
console.log(rows.join("\n"));
