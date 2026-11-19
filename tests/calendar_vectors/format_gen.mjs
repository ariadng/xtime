#!/usr/bin/env node
// Formatting vectors for the output calendars, produced by real Luxon on
// top of `Intl` of the running Node. Development-time only; nothing in
// `cargo build` or `cargo test` runs it. The checked-in vectors were made
// with Luxon 3.7.2 (the published npm package) on Node 22.23.5 (ICU 78.3,
// CLDR 48.0, tzdata 2026e).
//
//   npm install luxon@3.7.2      # anywhere outside this repository
//   node tests/calendar_vectors/format_gen.mjs <path to luxon/src/luxon.js> > cases.tsv
//   XTIME_CAL_IN=cases.tsv XTIME_CAL_OUT=tests/calendar_vectors/format.tsv \
//     cargo test --test calendar_format regenerate -- --ignored
//
// The second step adds the last column: what xtime prints where that is
// not what Luxon prints (empty when the two agree).
//
// Columns: kind, locale, calendar, numbering system or `-`, zone, epoch
// milliseconds, argument, what Luxon gives.
//
//   P  toLocaleString(DateTime.<argument>)
//   T  toFormat(<argument>)
//   R  toLocaleParts(DateTime.<argument>), as `type=value` joined by U+001F
//   I  Info.months / Info.monthsFormat (`<function>:<length>`), joined by U+001F
//   G  the getter <argument> (monthShort, monthLong)
//   V  Interval#toLocaleString: argument `<preset>|<end in epoch ms>`; the
//      value keeps the white space of `formatRange` (U+2009, U+202F,
//      U+00A0), written as `\u{…}`
//
// A calendar written as `tag:<name>` is given to Luxon inside the locale
// tag (`fr-u-ca-<name>`); otherwise it is the `outputCalendar` option.
// U+202F and U+00A0 are written as a plain space (xtime prints plain
// spaces; see docs/plan/deviations.md).

import { pathToFileURL } from "node:url";

const { DateTime, Info, Interval, Settings } = await import(pathToFileURL(process.argv[2]).href);
Settings.defaultLocale = "en-US";
Settings.defaultZone = "utc";

const LOCALES = ["en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id"];
const CALENDARS = ["islamic", "islamic-civil", "islamic-tbla", "islamic-umalqura", "islamic-rgsa", "buddhist", "roc"];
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
  "y|yy|yyyy|yyyyyy",
  "M|MM|MMM|MMMM|MMMMM",
  "L|LL|LLL|LLLL|LLLLL",
  "d|dd|G|GG|GGGGG",
  "o|ooo|q|W|kkkk|E|EEE|cccc|n|ii",
  "D|DD|DDD|DDDD",
  "ff|FFF",
  "EEEE d MMMM y G 'x' HH:mm",
];
const PART_PRESETS = ["DATE_SHORT", "DATE_HUGE", "DATETIME_MED", "DATETIME_FULL_WITH_SECONDS"];
// The zone whose name Luxon writes itself, the same in every locale (the
// names of other zones are a difference of their own, not of calendars).
const PLAIN_ZONES = ["utc"];
const ALL_ZONES = ["utc", "UTC+7", "America/New_York", "Asia/Jakarta"];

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

// 1300 AH to 1600 AH, the years of the Umm al-Qura table.
const RANGE = [Date.UTC(1882, 10, 12), Date.UTC(2174, 10, 26)];
const FIXED = [
  Date.UTC(2014, 7, 6, 13, 7, 4, 54),
  Date.UTC(2009, 0, 5, 3, 4, 5),
  Date.UTC(1905, 1, 23, 21, 59, 30), // before the Republic of China
  Date.UTC(700, 5, 1, 12, 0, 0), // the first Hijri century
  Date.UTC(300, 2, 9, 8, 15, 0), // before the Hijra
  Date.UTC(2600, 11, 31, 23, 59, 59), // after the Umm al-Qura table
];
const instant = () => (rnd() < 0.2 ? pick(FIXED) : Math.floor(RANGE[0] + rnd() * (RANGE[1] - RANGE[0])));

const SEP = "\x1f";
const clean = (text) => String(text).replace(/[\u202f\u00a0]/g, " ");
const escaped = (text) => String(text).replace(/[\u2009\u202f\u00a0]/g, (c) => `\\u{${c.codePointAt(0).toString(16)}}`);
const RANGE_PRESETS = ["DATE_SHORT", "DATE_MED", "DATE_MED_WITH_WEEKDAY", "DATE_FULL", "DATE_HUGE", "DATETIME_SHORT", "DATETIME_MED", "TIME_SIMPLE"];
const RANGE_STEPS = [{ hours: 3 }, { hours: 14 }, { days: 3 }, { days: 40 }, { months: 14 }, { minutes: 20 }];
const rows = [];
function row(kind, locale, cal, nu, zone, ms, arg, value) {
  const text = kind === "V" ? escaped(value) : clean(value);
  if (/[\t\n]/.test(text)) throw new Error("tab in output");
  rows.push([kind, locale, cal, nu ?? "-", zone, ms, arg, text].join("\t"));
}

/** A DateTime in the locale, calendar and numbering system of a row. */
function make(locale, cal, nu, zone, ms) {
  const opts = cal.startsWith("tag:") ? { locale: `${locale}-u-ca-${cal.slice(4)}` } : { locale, outputCalendar: cal };
  if (nu) opts.numberingSystem = nu;
  const dt = DateTime.fromMillis(ms, { zone }).reconfigure(opts);
  if (!dt.isValid) throw new Error(`invalid: ${zone} ${ms}`);
  return dt;
}

function localeOpts(locale, cal, nu) {
  const opts = cal.startsWith("tag:") ? { locale: `${locale}-u-ca-${cal.slice(4)}` } : { locale, outputCalendar: cal };
  if (nu) opts.numberingSystem = nu;
  return opts;
}

function block(locale, calName, nu, counts) {
  // Every other row gives the calendar inside the tag.
  const how = () => (rnd() < 0.5 ? calName : `tag:${calName}`);
  for (const preset of PRESETS) {
    for (let i = 0; i < counts.presets; i++) {
      const cal = how();
      const zone = pick(ZONED.has(preset) ? PLAIN_ZONES : ALL_ZONES);
      const ms = instant();
      row("P", locale, cal, nu, zone, ms, preset, make(locale, cal, nu, zone, ms).toLocaleString(DateTime[preset]));
    }
  }
  for (const fmt of FORMATS) {
    for (let i = 0; i < counts.formats; i++) {
      const cal = how();
      // The macro tokens print zone names in the long forms.
      const zone = pick(/[DfF]/.test(fmt) ? PLAIN_ZONES : ALL_ZONES);
      const ms = instant();
      row("T", locale, cal, nu, zone, ms, fmt, make(locale, cal, nu, zone, ms).toFormat(fmt));
    }
  }
  for (const preset of PART_PRESETS) {
    for (let i = 0; i < counts.parts; i++) {
      const cal = how();
      const zone = pick(PLAIN_ZONES);
      const ms = instant();
      const parts = make(locale, cal, nu, zone, ms).toLocaleParts(DateTime[preset]);
      row("R", locale, cal, nu, zone, ms, preset, parts.map((p) => `${p.type}=${p.value}`).join(SEP));
    }
  }
  for (let i = 0; i < (counts.ranges ?? 0); i++) {
    const cal = how();
    const preset = pick(RANGE_PRESETS);
    const ms = Math.floor(RANGE[0] + rnd() * (RANGE[1] - RANGE[0]));
    const start = make(locale, cal, nu, "utc", ms);
    const end = start.plus(pick(RANGE_STEPS));
    row("V", locale, cal, nu, "utc", ms, `${preset}|${end.toMillis()}`, Interval.fromDateTimes(start, end).toLocaleString(DateTime[preset]));
  }
  if (counts.info) {
    for (const fn of ["months", "monthsFormat"]) {
      for (const length of ["numeric", "2-digit", "narrow", "short", "long"]) {
        const cal = how();
        row("I", locale, cal, nu, "-", 0, `${fn}:${length}`, Info[fn](length, localeOpts(locale, cal, nu)).join(SEP));
      }
    }
    for (const getter of ["monthShort", "monthLong"]) {
      const cal = how();
      const zone = pick(ALL_ZONES);
      const ms = instant();
      row("G", locale, cal, nu, zone, ms, getter, make(locale, cal, nu, zone, ms)[getter]);
    }
  }
}

for (const locale of LOCALES) {
  for (const cal of CALENDARS) block(locale, cal, null, { presets: 3, formats: 3, parts: 2, info: true, ranges: 10 });
}
// Numbering systems together with a calendar.
for (const locale of ["en-US", "id", "fr", "ja"]) {
  for (const cal of ["islamic-umalqura", "islamic-civil", "islamic", "buddhist"]) {
    for (const nu of ["arab", "arabext", "beng", "hanidec"]) block(locale, cal, nu, { presets: 1, formats: 1, parts: 0, info: nu === "arab" });
  }
}
console.log(rows.join("\n"));
