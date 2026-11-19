// Skeleton patterns, range patterns and a few single values that the
// preset patterns do not cover, from the Intl implementation of the running
// Node. Development-time only; see gen.mjs.
//
// A *skeleton* names the fields of an option bag, in a fixed order:
//
//   date:  G | GGGG | GGGGG   era short, long, narrow
//          y | yy             year numeric, 2-digit
//          M | MM | MMM | MMMM | MMMMM   month numeric, 2-digit, short, long, narrow
//          d | dd             day numeric, 2-digit
//          E | EEEE | EEEEE   weekday short, long, narrow
//   time:  j | jj             hour in the locale's clock, numeric, 2-digit
//          h | hh             hour, 12-hour clock forced (hour12, or cycle h12)
//          H | HH             hour, 24-hour clock forced (hour12 off, or h23)
//          K | KK             hour cycle h11 (0 to 11)
//          k | kk             hour cycle h24 (1 to 24)
//          m | mm, s | ss     minute, second
//          z | zzzz           zone name short, long
//
// A weekday on its own next to a time has patterns of its own in CLDR
// (`Ejm`); those are stored in the date table under the weekday letters
// followed by the time skeleton.
//
// The *base* skeleton of a request has every number at its numeric width
// and the era at its short width. `derive` is the rule xtime applies to a
// base pattern to get the other widths; only the requests for which that
// rule gives something else than Intl are stored under their own key.

import { CHECK_DATES, TZ, calFields, calOf, eraToken, notes, tok, toSyntax, tokenize, yearToken } from "./extract.mjs";

const n = "numeric";
const ERA = [
  ["", null],
  ["G", "short"],
  ["GGGG", "long"],
  ["GGGGG", "narrow"],
];
const YEAR = [
  ["", null],
  ["y", n],
  ["yy", "2-digit"],
];
const MONTH = [
  ["", null],
  ["M", n],
  ["MM", "2-digit"],
  ["MMM", "short"],
  ["MMMM", "long"],
  ["MMMMM", "narrow"],
];
const DAY = [
  ["", null],
  ["d", n],
  ["dd", "2-digit"],
];
const WEEKDAY = [
  ["", null],
  ["E", "short"],
  ["EEEE", "long"],
  ["EEEEE", "narrow"],
];
const HOUR = [
  ["", null],
  ["j", { hour: n }],
  ["jj", { hour: "2-digit" }],
  ["h", { hour: n, hour12: true }],
  ["hh", { hour: "2-digit", hour12: true }],
  ["H", { hour: n, hourCycle: "h23" }],
  ["HH", { hour: "2-digit", hourCycle: "h23" }],
  ["K", { hour: n, hourCycle: "h11" }],
  ["KK", { hour: "2-digit", hourCycle: "h11" }],
  ["k", { hour: n, hourCycle: "h24" }],
  ["kk", { hour: "2-digit", hourCycle: "h24" }],
];
const MINUTE = [
  ["", null],
  ["m", n],
  ["mm", "2-digit"],
];
const SECOND = [
  ["", null],
  ["s", n],
  ["ss", "2-digit"],
];
const ZONE = [
  ["", null],
  ["z", "short"],
  ["zzzz", "long"],
];

/** Every date request: `{ key, base, opts }`. */
function dateRequests() {
  const out = [];
  for (const [e, era] of ERA)
    for (const [y, year] of YEAR)
      for (const [m, month] of MONTH)
        for (const [d, day] of DAY)
          for (const [w, weekday] of WEEKDAY) {
            const key = e + y + m + d + w;
            if (key === "") continue;
            const opts = {};
            if (era) opts.era = era;
            if (year) opts.year = year;
            if (month) opts.month = month;
            if (day) opts.day = day;
            if (weekday) opts.weekday = weekday;
            const base = (e ? "G" : "") + (y ? "y" : "") + (m === "MM" ? "M" : m) + (d ? "d" : "") + w;
            out.push({ key, base, opts });
          }
  return out;
}

/** Every time request with at least one of hour, minute and second. */
function timeRequests() {
  const out = [];
  for (const [h, hour] of HOUR)
    for (const [m, minute] of MINUTE)
      for (const [s, second] of SECOND)
        for (const [z, zone] of ZONE) {
          if (h + m + s === "") continue;
          const key = h + m + s + z;
          const opts = { ...(hour ?? {}) };
          if (minute) opts.minute = minute;
          if (second) opts.second = second;
          if (zone) opts.timeZoneName = zone;
          const base = (h ? h[0] : "") + (m ? "m" : "") + (s ? "s" : "") + z;
          out.push({ key, base, opts });
        }
  return out;
}

/** A weekday on its own with a time that has an hour and no zone name. */
function mixedRequests() {
  const out = [];
  for (const [w, weekday] of WEEKDAY.slice(1))
    for (const t of timeRequests()) {
      if (!/^[jhHKk]/.test(t.key) || /z/.test(t.key)) continue;
      out.push({ key: w + t.key, base: w + t.base, opts: { weekday, ...t.opts } });
    }
  return out;
}

/** The options of a skeleton pair, for the range patterns. */
function optsOf(dateKey, timeKey) {
  const d = dateKey === "" ? {} : dateRequests().find((r) => r.key === dateKey)?.opts;
  const t = timeKey === "" ? {} : timeRequests().find((r) => r.key === timeKey)?.opts;
  if (!d || !t) throw new Error(`unknown skeleton ${dateKey} ${timeKey}`);
  return { ...d, ...t };
}

// The rule xtime applies to a base pattern for the other widths
// (`raise_widths` in src/format/presets.rs).
function derive(canon, opts) {
  let out = canon;
  const swap = (from, to) => {
    out = out.split(tok(from)).join(tok(to));
  };
  if (opts.era === "long") swap("G", "GG");
  if (opts.era === "narrow") swap("G", "GGGGG");
  if (opts.year === "2-digit") swap("y", "yy");
  if (opts.month === "2-digit") {
    swap("M", "MM");
    swap("L", "LL");
  }
  if (opts.day === "2-digit") swap("d", "dd");
  if (opts.hour === "2-digit") {
    swap("h", "hh");
    swap("H", "HH");
  }
  if (opts.minute === "2-digit") swap("m", "mm");
  if (opts.second === "2-digit") swap("s", "ss");
  return out;
}

// ---------------------------------------------------------------- fields

/** The wall-clock fields of a date in the sample zone, in the calendar of the tag; weekday 0 = Monday. */
function fieldsOf(date, tag) {
  return calFields(date, calOf(tag), TZ);
}

const formCache = new Map();

// Whether a name request prints the format or the standalone form: decided
// over all twelve months (or seven weekdays), because the two forms are
// often equal for some of them (Russian `янв.` but `мая` / `май`).
function nameForm(tag, nm, opts, type) {
  const cacheKey = `${tag}|${type}|${JSON.stringify(opts)}`;
  if (formCache.has(cacheKey)) return formCache.get(cacheKey);
  const fmt = new Intl.DateTimeFormat(tag, { ...opts, timeZone: "UTC" });
  const count = type === "month" ? 12 : 7;
  const table = type === "month" ? nm.months : nm.weekdays;
  const width = opts[type];
  let format = true;
  let standalone = true;
  for (let i = 0; i < count; i++) {
    const date = type === "month" ? new Date(Date.UTC(2009, i, 5, 12)) : new Date(Date.UTC(2016, 10, 14 + i, 12));
    if (type === "month" && calFields(date, calOf(tag), "UTC").month !== i + 1) throw new Error(`${tag}: 2009-${i + 1}-05 is in another month`);
    const value = fmt.formatToParts(date).find((p) => p.type === type)?.value;
    if (table.format[width][i] !== value) format = false;
    if (table.standalone[width][i] !== value) standalone = false;
  }
  const form = format ? "format" : standalone ? "standalone" : null;
  formCache.set(cacheKey, form);
  return form;
}

function numberToken(tag, letter, value, type) {
  if (!/^\d+$/.test(value)) throw new Error(`${tag}: ${type} ${JSON.stringify(value)} is not Latin digits`);
  if (value.length > 2) throw new Error(`${tag}: ${type} ${value} is too wide`);
  return tok(letter.repeat(value.length));
}

// The token of a name inside a range, where ICU may print another width
// than the one asked for (Russian `пн, 30 – вт, 31 марта`): the first
// table that has the value at the index of the date.
function rangeNameToken(nm, type, value, index, wanted) {
  const table = type === "month" ? nm.months : nm.weekdays;
  const letters = type === "month" ? ["M", "L"] : ["E", "c"];
  const widths = [wanted, "long", "short", "narrow"].filter((w, i, all) => w && all.indexOf(w) === i);
  for (const w of widths) {
    const count = w === "long" ? 4 : w === "narrow" ? 5 : 3;
    if (table.format[w][index] === value) return tok(letters[0].repeat(count));
    if (table.standalone[w][index] === value) return tok(letters[1].repeat(count));
  }
  return null;
}

/** The token of one non-literal part, formatted for the fields `f`. */
function partToken(tag, nm, opts, hc, p, f, inRange = false) {
  const count = (w) => (w === "long" ? 4 : w === "narrow" ? 5 : 3);
  if (inRange && (p.type === "month" || p.type === "weekday") && !/^\d+$/.test(p.value)) {
    const token = rangeNameToken(nm, p.type, p.value, p.type === "month" ? f.month - 1 : f.weekday, opts[p.type]);
    if (!token) throw new Error(`${tag}: ${p.type} ${p.value} is in no name table`);
    return token;
  }
  switch (p.type) {
    case "year": {
      const token = yearToken(p.value, f.year, opts.year);
      if (!token) throw new Error(`${tag}: year ${p.value}`);
      return tok(token);
    }
    case "month": {
      if (/^\d+$/.test(p.value)) return numberToken(tag, "M", p.value, "month");
      const form = nameForm(tag, nm, opts, "month");
      if (!form) throw new Error(`${tag}: month ${p.value} is in no name table`);
      return tok((form === "format" ? "M" : "L").repeat(count(opts.month)));
    }
    case "day":
      return numberToken(tag, "d", p.value, "day");
    case "weekday": {
      const form = nameForm(tag, nm, opts, "weekday");
      if (!form) throw new Error(`${tag}: weekday ${p.value} is in no name table`);
      return tok((form === "format" ? "E" : "c").repeat(count(opts.weekday)));
    }
    case "era": {
      const token = eraToken(nm, p.value, f.era, opts.era, tag, opts);
      if (!token) throw new Error(`${tag}: era ${p.value} is not in the era table`);
      return tok(token);
    }
    case "hour":
      if (hc === "h12" || hc === "h11") return numberToken(tag, "h", p.value, "hour");
      if (hc === "h23" || hc === "h24") return numberToken(tag, "H", p.value, "hour");
      throw new Error(`${tag}: hour cycle ${hc} has no token`);
    case "minute":
      return numberToken(tag, "m", p.value, "minute");
    case "second":
      return numberToken(tag, "s", p.value, "second");
    case "dayPeriod":
      return tok("a");
    case "timeZoneName":
      return tok(opts.timeZoneName === "short" ? "ZZZZ" : "ZZZZZ");
    default:
      throw new Error(`${tag}: unexpected part ${p.type}`);
  }
}

// A sample with one-digit fields everywhere: Monday 2009-01-05 03:04:05 in
// New York.
const START = new Date(Date.UTC(2009, 0, 5, 8, 4, 5));

// Midnight in New York, where the four hour cycles print different numbers.
const MIDNIGHT = new Date(Date.UTC(2015, 5, 9, 4, 7, 8));

/** The canonical pattern of a single-value request. */
function patternFor(tag, nm, opts) {
  const fmt = new Intl.DateTimeFormat(tag, { ...opts, timeZone: TZ });
  const hc = fmt.resolvedOptions().hourCycle;
  // Literals are read from `format`, as in extract.mjs.
  const formatted = fmt.format(START);
  const f = fieldsOf(START, tag);
  let at = 0;
  let out = "";
  for (const p of fmt.formatToParts(START)) {
    const text = formatted.slice(at, at + p.value.length);
    at += p.value.length;
    out += p.type === "literal" ? text : partToken(tag, nm, opts, hc, p, f);
  }
  if (at !== formatted.length) throw new Error(`${tag}: format and formatToParts disagree`);
  return out;
}

/** Formats a pattern in token syntax the way xtime will. */
function renderAt(data, pattern, date, zoneName, hc) {
  const f = fieldsOf(date, data.tag);
  const nm = data.names;
  const pad = (v, len) => String(v).padStart(len, "0");
  // The hour cycles h11 and h24 change the number, not the token.
  const h12 = hc === "h11" ? f.hour % 12 : f.hour % 12 === 0 ? 12 : f.hour % 12;
  const h24 = hc === "h24" && f.hour === 0 ? 24 : f.hour;
  const table = {
    y: f.year,
    yy: pad(f.year % 100, 2),
    M: f.month,
    MM: pad(f.month, 2),
    L: f.month,
    LL: pad(f.month, 2),
    MMM: nm.months.format.short[f.month - 1],
    MMMM: nm.months.format.long[f.month - 1],
    MMMMM: nm.months.format.narrow[f.month - 1],
    LLL: nm.months.standalone.short[f.month - 1],
    LLLL: nm.months.standalone.long[f.month - 1],
    LLLLL: nm.months.standalone.narrow[f.month - 1],
    d: f.day,
    dd: pad(f.day, 2),
    EEE: nm.weekdays.format.short[f.weekday],
    EEEE: nm.weekdays.format.long[f.weekday],
    EEEEE: nm.weekdays.format.narrow[f.weekday],
    ccc: nm.weekdays.standalone.short[f.weekday],
    cccc: nm.weekdays.standalone.long[f.weekday],
    ccccc: nm.weekdays.standalone.narrow[f.weekday],
    G: nm.eras[0][f.era],
    GG: nm.eras[1][f.era],
    GGGGG: nm.eras[2][f.era],
    h: h12,
    hh: pad(h12, 2),
    H: h24,
    HH: pad(h24, 2),
    m: f.minute,
    mm: pad(f.minute, 2),
    s: f.second,
    ss: pad(f.second, 2),
    a: nm.meridiems[f.hour < 12 ? 0 : 1],
    ZZZZ: zoneName,
    ZZZZZ: zoneName,
  };
  let out = "";
  for (const t of tokenize(pattern)) {
    if (t.literal) out += t.val;
    else if (t.val in table) out += table[t.val];
    else if (/[A-Za-z]/.test(t.val)) throw new Error(`unknown token ${t.val} in ${pattern}`);
    else out += t.val;
  }
  return out;
}

const isJa = (tag) => tag === "ja" || tag.startsWith("ja-");

const plain = (text) => text.replace(/[   ]/g, " ");

function zoneNameOf(fmt, date) {
  return fmt.formatToParts(date).find((x) => x.type === "timeZoneName")?.value ?? "";
}

/** `true` when the pattern prints what Intl prints for a dozen dates. */
function verifySingle(data, opts, pattern) {
  const fmt = new Intl.DateTimeFormat(data.tag, { ...opts, timeZone: TZ });
  const hc = fmt.resolvedOptions().hourCycle;
  const ja = isJa(data.tag);
  for (const date of [...CHECK_DATES, MIDNIGHT]) {
    let got;
    try {
      got = renderAt(ja ? jaData(data) : data, pattern, date, zoneNameOf(fmt, date), hc);
    } catch {
      return false;
    }
    // The stored meridiems keep U+202F (`a. m.`); `format` has a plain space.
    if (plain(got) !== plain(fmt.format(date))) return false;
  }
  return true;
}

// xtime prints Japanese month-name tokens as the bare number (the stored
// names, `8月`, are for `Info` and the parser). Mirror that here.
const jaCache = new WeakMap();
function jaData(data) {
  if (!jaCache.has(data)) {
    const numbers = Array.from({ length: 12 }, (_, i) => String(i + 1));
    const widths = { long: numbers, short: numbers, narrow: numbers };
    jaCache.set(data, { ...data, names: { ...data.names, months: { format: widths, standalone: widths } } });
  }
  return jaCache.get(data);
}

// --------------------------------------------------------- single values

const DATE_PRESET_KEYS = {
  yMd: "date_short",
  yMMMd: "date_med",
  yMMMdE: "date_med_with_weekday",
  yMMMMd: "date_full",
  yMMMMdEEEE: "date_huge",
};
const TIME_PRESET_KEYS = {
  jm: (p) => p.time_simple,
  jms: (p) => p.time_with_seconds,
  Hm: (p) => p.time_24_simple,
  Hms: (p) => p.time_24_with_seconds,
  hm: (p) => p.time_12_simple,
  hms: (p) => p.time_12_with_seconds,
  jmz: (p) => zoned(p, p.time_simple, "ZZZZ"),
  jmzzzz: (p) => zoned(p, p.time_simple, "ZZZZZ"),
  jmsz: (p) => zoned(p, p.time_with_seconds_zoned, "ZZZZ"),
  jmszzzz: (p) => zoned(p, p.time_with_seconds_zoned, "ZZZZZ"),
  Hmsz: (p) => zoned(p, p.time_24_with_seconds_zoned, "ZZZZ"),
  Hmszzzz: (p) => zoned(p, p.time_24_with_seconds_zoned, "ZZZZZ"),
};
const zoned = (p, time, zone) => p.zone_join.replace("{0}", time).replace("{1}", zone);

function singles(data, requests, presetOf, kind) {
  const tag = data.tag;
  const nm = data.names;
  const ja = isJa(tag);
  const base = new Map();
  // Base skeletons that are left to the preset patterns: their other
  // widths are stored one by one, so that xtime never has to derive a
  // width from a pattern the table does not hold.
  const omitted = new Set();
  const out = [];
  let failed = 0;
  const actualOf = (r) => {
    try {
      // The month part of a Japanese date is a bare number; `names` holds
      // the whole string. Use number tables while reading the parts.
      const canon = patternFor(tag, ja ? jaData(data).names : nm, r.opts);
      const pattern = toSyntax(tag, canon);
      return verifySingle(data, r.opts, pattern) ? { canon, pattern } : null;
    } catch {
      return null;
    }
  };
  for (const r of requests.filter((x) => x.key === x.base)) {
    const actual = actualOf(r);
    if (!actual) {
      failed += 1;
      continue;
    }
    base.set(r.key, actual.canon);
    const preset = presetOf(r.key);
    if (preset !== undefined && preset === actual.pattern) {
      omitted.add(r.key);
      continue;
    }
    out.push([r.key, actual.pattern]);
  }
  for (const r of requests.filter((x) => x.key !== x.base)) {
    const actual = actualOf(r);
    if (!actual) {
      failed += 1;
      continue;
    }
    const from = base.get(r.base);
    if (from !== undefined && !omitted.has(r.base) && derive(from, r.opts) === actual.canon) continue;
    out.push([r.key, actual.pattern]);
  }
  if (failed > 0) notes.push(`${tag}: ${failed} ${kind} skeletons could not be reproduced and are left to the best fit`);
  return out;
}

export function dateSkeletons(data) {
  const dates = singles(data, dateRequests(), (key) => (key in DATE_PRESET_KEYS ? data.patterns[DATE_PRESET_KEYS[key]] : undefined), "date");
  return [...dates, ...singles(data, mixedRequests(), () => undefined, "weekday-and-time")];
}

export function timeSkeletons(data) {
  return singles(data, timeRequests(), (key) => (key in TIME_PRESET_KEYS ? TIME_PRESET_KEYS[key](data.patterns) : undefined), "time");
}

// ---------------------------------------------------------------- ranges

// The skeletons range patterns are stored for: the 22 presets and a few
// common shorter requests.
const RANGE_SKELETONS = [
  ["yMd", ""],
  ["yMMMd", ""],
  ["yMMMdE", ""],
  ["yMMMMd", ""],
  ["yMMMMdEEEE", ""],
  ["", "jm"],
  ["", "jms"],
  ["", "jmsz"],
  ["", "jmszzzz"],
  ["", "Hm"],
  ["", "Hms"],
  ["", "Hmsz"],
  ["", "Hmszzzz"],
  ["yMd", "jm"],
  ["yMd", "jms"],
  ["yMMMd", "jm"],
  ["yMMMd", "jms"],
  ["yMMMdE", "jm"],
  ["yMMMMd", "jmz"],
  ["yMMMMd", "jmsz"],
  ["yMMMMdEEEE", "jmzzzz"],
  ["yMMMMdEEEE", "jmszzzz"],
  ["y", ""],
  ["yM", ""],
  ["yMMM", ""],
  ["yMMMM", ""],
  ["Md", ""],
  ["MMMd", ""],
  ["MMMMd", ""],
  ["MMMdE", ""],
  ["", "j"],
  ["", "H"],
];

// Greatest differing field → the end of a sample pair, as offsets from the
// start in (years, months, days, hours, minutes, seconds).
const CLASSES = {
  y: [2, 2, 2, 2, 4, 4],
  M: [0, 2, 2, 2, 4, 4],
  d: [0, 0, 2, 2, 4, 4],
  a: [0, 0, 0, 12, 4, 4],
  h: [0, 0, 0, 2, 4, 4],
  m: [0, 0, 0, 0, 4, 4],
  s: [0, 0, 0, 0, 0, 4],
};

// Starts (UTC components; the zone is New York): 2009-01-05 03:04:05,
// 2014-08-06 09:07:04 and 2021-02-03 01:02:03 local.
const RANGE_STARTS = [
  [2009, 0, 5, 8, 4, 5],
  [2014, 7, 6, 13, 7, 4],
  [2021, 1, 3, 6, 2, 3],
];

function pairOf(start, cls) {
  const [y, mo, d, h, mi, s] = start;
  const [dy, dmo, dd, dh, dmi, ds] = CLASSES[cls];
  return [new Date(Date.UTC(y, mo, d, h, mi, s)), new Date(Date.UTC(y + dy, mo + dmo, d + dd, h + dh, mi + dmi, s + ds))];
}

const samplePairs = new Map();

// The pair a range pattern is read from: the first start whose two ends
// have one-digit months and days in the calendar of the tag (the digits
// show the padding of the pattern) and differ in exactly the fields the
// class says. For the Gregorian calendar that is the first of RANGE_STARTS
// itself; the Islamic calendars need a start some days later.
function samplePair(tag, cls) {
  const key = `${calOf(tag)}|${cls}`;
  if (!samplePairs.has(key)) {
    const [y, mo, d, h, mi, s] = RANGE_STARTS[0];
    let found = null;
    for (let shift = 0; shift < 60 && !found; shift++) {
      const [a, b] = pairOf([y, mo, d + shift, h, mi, s], cls);
      const fa = fieldsOf(a, tag);
      const fb = fieldsOf(b, tag);
      const oneDigit = [fa, fb].every((f) => f.month < 10 && f.day < 10);
      const sameYear = fa.year === fb.year && fa.era === fb.era;
      const sameMonth = sameYear && fa.month === fb.month;
      const sameDay = sameMonth && fa.day === fb.day;
      const fits = cls === "y" ? !sameYear : cls === "M" ? sameYear && !sameMonth : cls === "d" ? sameMonth && !sameDay : sameDay;
      if (oneDigit && fits) found = [a, b];
    }
    if (!found) throw new Error(`${tag}: no sample pair for the range class ${cls}`);
    samplePairs.set(key, found);
  }
  return samplePairs.get(key);
}

function rangeParts(fmt, a, b) {
  const text = fmt.formatRange(a, b);
  const parts = fmt.formatRangeToParts(a, b);
  if (parts.map((p) => p.value).join("") !== text) throw new Error("formatRange and its parts disagree");
  return parts;
}

/** `[before, end, after]` in canonical form, or null when it has no such shape. */
function rangeCanon(tag, nm, opts, a, b) {
  const fmt = new Intl.DateTimeFormat(tag, { ...opts, timeZone: TZ });
  const hc = fmt.resolvedOptions().hourCycle;
  const fa = fieldsOf(a, tag);
  const fb = fieldsOf(b, tag);
  const out = ["", "", ""];
  let at = 0;
  for (const p of rangeParts(fmt, a, b)) {
    const isEnd = p.source === "endRange";
    if (isEnd && at === 0) at = 1;
    if (!isEnd && at === 1) at = 2;
    if (isEnd && at === 2) return null;
    out[at] += p.type === "literal" ? p.value : partToken(tag, nm, opts, hc, p, isEnd ? fb : fa, true);
  }
  return at === 0 ? null : out;
}

function verifyRange(data, opts, pattern, cls) {
  const fmt = new Intl.DateTimeFormat(data.tag, { ...opts, timeZone: TZ });
  const d = isJa(data.tag) ? jaData(data) : data;
  for (const start of RANGE_STARTS) {
    const [a, b] = pairOf(start, cls);
    if (zoneNameOf(fmt, a) !== zoneNameOf(fmt, b)) continue;
    // Inside a range ICU may name the zone in another form than on its
    // own; the check is about the pattern, so it uses the name of the
    // range.
    const za = fmt.formatRangeToParts(a, b).find((x) => x.type === "timeZoneName")?.value ?? "";
    let got;
    try {
      const hc = fmt.resolvedOptions().hourCycle;
      got = renderAt(d, pattern[0], a, za, hc) + renderAt(d, pattern[1], b, za, hc) + renderAt(d, pattern[2], a, za, hc);
    } catch {
      return false;
    }
    if (got !== fmt.formatRange(a, b)) return false;
  }
  return true;
}

/**
 * Range patterns: `[key, [before, end, after]]` with key
 * `<date skeleton><time skeleton>/<greatest differing field>`. `before`
 * and `after` are formatted with the start, `end` with the end.
 */
export function rangePatterns(data) {
  const tag = data.tag;
  const nm = isJa(tag) ? jaData(data).names : data.names;
  const out = [];
  let failed = 0;
  for (const [dateKey, timeKey] of RANGE_SKELETONS) {
    const opts = optsOf(dateKey, timeKey);
    const fmt = new Intl.DateTimeFormat(tag, { ...opts, timeZone: TZ });
    for (const cls of Object.keys(CLASSES)) {
      const dateClass = "yMd".includes(cls);
      const [a, b] = samplePair(tag, cls);
      // Nothing that is shown differs: Intl prints one value.
      if (fmt.format(a) === fmt.format(b)) continue;
      let canon;
      try {
        canon = rangeCanon(tag, nm, opts, a, b);
      } catch {
        canon = null;
      }
      const pattern = canon && canon.map((c) => toSyntax(tag, c));
      if (!pattern || !verifyRange(data, opts, pattern, cls)) {
        if (process.env.SKEL_DEBUG) console.error("range fail", tag, dateKey, timeKey, cls, JSON.stringify(pattern), JSON.stringify(fmt.formatRange(a, b)));
        failed += 1;
        continue;
      }
      if (dateClass && dateKey !== "") {
        // `A – B` with both values in full is what xtime prints without a
        // pattern; such entries are left out. (Times on different days
        // gain a date, and always have their pattern.)
        let single;
        try {
          single = patternFor(tag, nm, opts);
        } catch {
          single = null;
        }
        const fallback = single && [single + data.patterns.range_separator, single, ""];
        if (fallback && fallback.every((x, i) => plain(x) === plain(canon[i]))) continue;
      }
      out.push([`${dateKey}${timeKey}/${cls}`, pattern]);
    }
  }
  if (failed > 0) notes.push(`${tag}: ${failed} range patterns could not be reproduced and are left to the generic range`);
  return out;
}

// ----------------------------------------------------------- small values

/** Words for "two days ago" and "in two days": `[long, short, narrow] × [-2, +2]`, null where Intl has a number. */
export function twoDayWords(tag) {
  return ["long", "short", "narrow"].map((style) => {
    const rtf = new Intl.RelativeTimeFormat(tag, { style, numeric: "auto" });
    return [-2, 2].map((v) => {
      const parts = rtf.formatToParts(v, "day");
      return parts.some((p) => p.unit !== undefined) ? null : parts.map((p) => p.value).join("");
    });
  });
}

/** The minus and plus signs `Intl.NumberFormat` writes with the `arab` digits. */
export function arabSigns(tag) {
  const nf = new Intl.NumberFormat(`${tag}-u-nu-arab`, { signDisplay: "always" });
  // The sign and the direction mark ICU puts next to it: everything in
  // front of the number.
  return [-1, 1].map((v) => {
    const parts = nf.formatToParts(v);
    const at = parts.findIndex((p) => p.type === "integer");
    if (at < 1 || at !== parts.length - 1) throw new Error(`${tag}: unexpected shape of a signed arab number`);
    return parts
      .slice(0, at)
      .map((p) => p.value)
      .join("");
  });
}

/** Every language Intl has locale data for, with its likely region. */
export function likelyRegions() {
  const out = [];
  const A = "abcdefghijklmnopqrstuvwxyz";
  const candidates = [];
  for (const a of A) for (const b of A) candidates.push(a + b);
  for (const a of A) for (const b of A) for (const c of A) candidates.push(a + b + c);
  for (const language of candidates) {
    if (Intl.DateTimeFormat.supportedLocalesOf(language).length === 0) continue;
    let max;
    try {
      max = new Intl.Locale(language).maximize();
    } catch {
      continue;
    }
    if (max.language !== language || !max.region) continue;
    out.push([language, max.region]);
  }
  out.sort((x, y) => (x[0] < y[0] ? -1 : 1));
  return out;
}

