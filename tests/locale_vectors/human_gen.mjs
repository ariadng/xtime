#!/usr/bin/env node
// Vectors for the options of `Duration::to_human_with`, produced by real
// Luxon on top of `Intl` of the running Node. Development-time only;
// nothing in `cargo build` or `cargo test` runs it. The checked-in vectors
// were made with Luxon master f427515 (the reference of this project; it
// reports version 3.7.2) on Node 22.23.5 (ICU 78.3, CLDR 48.0).
//
//   git clone https://github.com/moment/luxon && git -C luxon checkout f427515
//   node tests/locale_vectors/human_gen.mjs <path to luxon/src/luxon.js> > tests/locale_vectors/human.tsv
//
// Columns: locale, numbering system or `-`, the duration as
// `unit=value,…`, then the options given to `toHuman` (`-` where one is
// left out): `type`, `listStyle`, `unitDisplay`, `useGrouping` (t or f),
// `minimumFractionDigits`, `maximumFractionDigits`, `signDisplay`; and
// what Luxon prints. U+202F and U+00A0 are kept, written as they are.

import { pathToFileURL } from "node:url";

const { Duration, Settings } = await import(pathToFileURL(process.argv[2]).href);
Settings.defaultLocale = "en-US";

const LOCALES = ["en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id"];
const UNITS = ["years", "months", "weeks", "days", "hours", "minutes", "seconds", "milliseconds"];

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
const maybe = (p, xs) => (rnd() < p ? pick(xs) : undefined);

function value() {
  const r = rnd();
  if (r < 0.12) return 1;
  if (r < 0.2) return 0;
  if (r < 0.26) return -1;
  if (r < 0.4) return Number((rnd() * 30 - 5).toFixed(int(1, 4)));
  if (r < 0.6) return int(1000, 98765432) * (rnd() < 0.2 ? -1 : 1);
  if (r < 0.65) return Number((int(1000, 999999) + rnd()).toFixed(2));
  return int(-5, 120);
}

const rows = [];
function row(locale, nu, obj, opts) {
  const creation = nu ? { locale, numberingSystem: nu } : { locale };
  const text = Duration.fromObject(obj, creation).toHuman(opts);
  if (/[\t\n]/.test(text)) throw new Error("tab in output");
  const spec = UNITS.filter((u) => u in obj)
    .map((u) => `${u}=${Object.is(obj[u], -0) ? "-0" : obj[u]}`)
    .join(",");
  const cell = (v) => (v === undefined ? "-" : v === true ? "t" : v === false ? "f" : String(v));
  rows.push(
    [
      locale,
      nu ?? "-",
      spec,
      cell(opts.type),
      cell(opts.listStyle),
      cell(opts.unitDisplay),
      cell(opts.useGrouping),
      cell(opts.minimumFractionDigits),
      cell(opts.maximumFractionDigits),
      cell(opts.signDisplay),
      text,
    ].join("\t"),
  );
}

// Every list type and style, with two, three and four units.
for (const locale of LOCALES) {
  for (const type of ["conjunction", "disjunction", "unit"]) {
    for (const listStyle of ["long", "short", "narrow"]) {
      row(locale, null, { hours: 1, minutes: 2 }, { type, listStyle });
      row(locale, null, { days: 3, hours: 1, minutes: 2 }, { type, listStyle });
      row(locale, null, { months: 5, days: 3, hours: 1, minutes: 2 }, { type, listStyle, unitDisplay: pick(["long", "short", "narrow"]) });
    }
  }
  row(locale, null, { hours: 1234 }, { useGrouping: true });
  row(locale, null, { hours: 1234 }, {});
  row(locale, null, { hours: 1234567.5 }, { useGrouping: true });
  row(locale, null, { hours: 1.5 }, { minimumFractionDigits: 2 });
  row(locale, null, { hours: 1 }, { minimumFractionDigits: 1 });
  for (const signDisplay of ["auto", "always", "never", "exceptZero", "negative"]) {
    row(locale, null, { hours: 3, minutes: 0, seconds: -3 }, { signDisplay });
    row(locale, null, { hours: -0, seconds: -0.0001 }, { signDisplay });
  }
}

// Random combinations.
for (let i = 0; i < 1400; i++) {
  const obj = {};
  const count = int(1, 4);
  for (let k = 0; k < count; k++) obj[pick(UNITS)] = value();
  const opts = {};
  const set = (key, v) => {
    if (v !== undefined) opts[key] = v;
  };
  set("type", maybe(0.6, ["conjunction", "disjunction", "unit"]));
  set("listStyle", maybe(0.6, ["long", "short", "narrow"]));
  set("unitDisplay", maybe(0.6, ["long", "short", "narrow"]));
  set("useGrouping", maybe(0.6, [true, true, false]));
  set("minimumFractionDigits", maybe(0.4, [0, 1, 2, 3, 5]));
  set("maximumFractionDigits", maybe(0.3, [0, 1, 2, 4, 6]));
  set("signDisplay", maybe(0.5, ["auto", "always", "never", "exceptZero", "negative"]));
  // Intl refuses a minimum above the maximum.
  if (opts.maximumFractionDigits !== undefined && (opts.minimumFractionDigits ?? 0) > opts.maximumFractionDigits) delete opts.minimumFractionDigits;
  if (opts.minimumFractionDigits !== undefined && opts.maximumFractionDigits === undefined && opts.minimumFractionDigits > 3) opts.maximumFractionDigits = opts.minimumFractionDigits;
  const nu = rnd() < 0.12 ? pick(["arab", "arabext", "beng", "hanidec"]) : null;
  row(pick(LOCALES), nu, obj, opts);
}
console.log(rows.join("\n"));
