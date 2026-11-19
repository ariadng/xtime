#!/usr/bin/env node
// Option-bag vectors for `DateTime::to_locale_string`, produced by
// `Intl.DateTimeFormat` of the running Node (the formatter Luxon's
// `toLocaleString` calls). Development-time only; nothing in `cargo build`
// or `cargo test` runs it. The checked-in vectors were made with Node 22
// (ICU 78.3, CLDR 48).
//
//   node tests/format_vectors/gen.mjs [random-count] [seed] > cases.tsv
//
// Each line is: locale, output calendar (or empty), epoch milliseconds, the
// option bag, and what Luxon prints in UTC: the text of `Intl`, with the
// zone name replaced by `UTC` when the bag asks for one (Luxon names a
// fixed-offset zone itself, in every locale and width). U+202F and U+00A0
// are written as a plain space (the documented white-space deviation). The bag is a list
// of `key=value` pairs: w e y M d h m s z (weekday, era, year, month, day,
// hour, minute, second, timeZoneName) with values n(umeric), 2(-digit),
// s(hort), l(ong), a (narrow); hc=h11|h12|h23|h24; h12=t|f.
//
// The sixth column of `bags.tsv` (what xtime prints where that differs) is
// added by the ignored test `regenerate` in tests/format_luxon_bags.rs:
//
//   node tests/format_vectors/gen.mjs > cases.tsv
//   XTIME_BAGS_IN=cases.tsv XTIME_BAGS_OUT=tests/format_vectors/bags.tsv \
//     cargo test --test format_luxon_bags regenerate -- --ignored

const LOCALES = ["en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id"];
const CALENDARS = ["buddhist", "roc", "islamic", "islamic-civil", "islamic-tbla", "islamic-umalqura", "islamic-rgsa"];
const count = Number(process.argv[2] ?? 2000);
let seed = Number(process.argv[3] ?? 20261119);
function rnd() {
  // mulberry32
  seed |= 0;
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];

const VAL = { n: "numeric", 2: "2-digit", s: "short", l: "long", a: "narrow" };
const KEYS = { w: "weekday", e: "era", y: "year", M: "month", d: "day", h: "hour", m: "minute", s: "second", z: "timeZoneName" };

function toIntl(bag) {
  const o = {};
  for (const [k, v] of Object.entries(bag)) {
    if (k === "hc") o.hourCycle = v;
    else if (k === "h12") o.hour12 = v === "t";
    else o[KEYS[k]] = VAL[v];
  }
  return o;
}
const enc = (bag) =>
  Object.entries(bag)
    .map(([k, v]) => `${k}=${v}`)
    .join(",");

function line(locale, cal, ms, bag) {
  const tag = cal ? `${locale}-u-ca-${cal}` : locale;
  const fmt = new Intl.DateTimeFormat(tag, { ...toIntl(bag), timeZone: "UTC" });
  // Luxon names a fixed-offset zone itself: `UTC` in every locale and width.
  const raw = bag.z
    ? fmt
        .formatToParts(new Date(ms))
        .map((p) => (p.type === "timeZoneName" ? "UTC" : p.value))
        .join("")
    : fmt.format(new Date(ms));
  const text = raw.replace(/[  ]/g, " ");
  if (/[\t\n]/.test(text)) throw new Error("tab in output");
  console.log([locale, cal, ms, enc(bag), text].join("\t"));
}

// The common bags: single fields and the usual pairs and triples.
const COMMON = [
  {},
  { y: "n" },
  { y: "2" },
  { M: "l" },
  { M: "s" },
  { M: "n" },
  { M: "2" },
  { M: "a" },
  { d: "n" },
  { d: "2" },
  { w: "l" },
  { w: "s" },
  { w: "a" },
  { y: "n", M: "l" },
  { y: "n", M: "s" },
  { y: "n", M: "n" },
  { y: "n", M: "2" },
  { y: "2", M: "2" },
  { M: "l", d: "n" },
  { M: "s", d: "n" },
  { M: "n", d: "n" },
  { M: "2", d: "2" },
  { w: "l", M: "l", d: "n" },
  { w: "s", M: "s", d: "n" },
  { w: "s", M: "n", d: "n" },
  { w: "l", d: "n" },
  { w: "s", d: "n" },
  { w: "s", y: "n", M: "n", d: "n" },
  { w: "l", y: "n", M: "n", d: "n" },
  { w: "l", y: "n", M: "s", d: "n" },
  { y: "2", M: "2", d: "2" },
  { y: "2", M: "n", d: "n" },
  { y: "n", M: "2", d: "2" },
  { y: "n", M: "a", d: "n" },
  { e: "s", y: "n" },
  { e: "l", y: "n" },
  { e: "a", y: "n" },
  { e: "s", y: "n", M: "l", d: "n" },
  { e: "s", y: "n", M: "n", d: "n" },
  { e: "s" },
  { h: "n" },
  { h: "2" },
  { h: "n", m: "n" },
  { h: "2", m: "2" },
  { h: "n", m: "n", s: "n" },
  { h: "2", m: "2", s: "2" },
  { m: "n", s: "n" },
  { m: "n" },
  { s: "n" },
  { m: "2" },
  { s: "2" },
  { h: "n", hc: "h23" },
  { h: "n", m: "n", hc: "h23" },
  { h: "n", m: "n", h12: "t" },
  { h: "n", m: "n", h12: "f" },
  { h: "n", h12: "t" },
  { h: "n", m: "n", hc: "h11" },
  { h: "n", m: "n", hc: "h24" },
  { h: "n", m: "n", hc: "h12" },
  { h: "n", m: "n", z: "s" },
  { h: "n", z: "s" },
  { z: "s" },
  { z: "l" },
  { h: "n", m: "n", s: "n", z: "l" },
  { y: "n", M: "s", d: "n", h: "n", m: "n", s: "n" },
  { y: "n", M: "a", d: "n", h: "n", m: "n" },
  { M: "s", d: "n", h: "n", m: "n" },
  { M: "l", d: "n", h: "n", m: "n" },
  { w: "s", h: "n", m: "n" },
  { w: "l", M: "l", d: "n", h: "n", m: "n" },
  { y: "n", M: "n", d: "n", h: "n" },
  { M: "n", d: "n", h: "n", m: "n" },
  { y: "n", M: "l", h: "n", m: "n" },
  { d: "n", h: "n", m: "n" },
];
const SAMPLES = [Date.UTC(2014, 7, 6, 13, 7, 4), Date.UTC(2009, 0, 5, 0, 4, 5), Date.UTC(1980, 10, 23, 9, 30, 0)];
const CALENDAR_BAGS = [
  { y: "n", M: "n", d: "n" },
  { y: "n", M: "s", d: "n" },
  { y: "n", M: "l", d: "n" },
  { w: "l", y: "n", M: "l", d: "n" },
  { y: "n", M: "s", d: "n", h: "n", m: "n" },
  { y: "n" },
  { y: "n", M: "l" },
];

if (!process.argv.includes("--random-only")) {
  for (const locale of LOCALES) for (const bag of COMMON) for (const ms of SAMPLES) line(locale, "", ms, bag);
  // Output calendars with the bags that carry a year.
  for (const locale of LOCALES) {
    for (const cal of CALENDARS) {
      for (const bag of CALENDAR_BAGS) {
        line(locale, cal, SAMPLES[0], bag);
        line(locale, cal, Date.UTC(1900, 1, 23, 9, 5, 0), bag);
      }
    }
  }
}
for (let i = 0; i < count; i++) {
  const bag = {};
  const maybe = (k, vals, p) => {
    if (rnd() < p) bag[k] = pick(vals);
  };
  maybe("w", ["s", "l", "a"], 0.3);
  maybe("e", ["s", "l", "a"], 0.1);
  maybe("y", ["n", "2"], 0.5);
  maybe("M", ["n", "2", "s", "l", "a"], 0.55);
  maybe("d", ["n", "2"], 0.5);
  maybe("h", ["n", "2"], 0.45);
  maybe("m", ["n", "2"], 0.4);
  maybe("s", ["n", "2"], 0.25);
  maybe("z", ["s", "l"], 0.1);
  if (rnd() < 0.15) bag.hc = pick(["h11", "h12", "h23", "h24"]);
  else if (rnd() < 0.15) bag.h12 = pick(["t", "f"]);
  const ms = Date.UTC(1900, 0, 1) + Math.floor(rnd() * (Date.UTC(2100, 0, 1) - Date.UTC(1900, 0, 1)));
  // Every third random bag is formatted in another calendar.
  line(pick(LOCALES), i % 3 === 2 ? pick(CALENDARS) : "", ms, bag);
}
