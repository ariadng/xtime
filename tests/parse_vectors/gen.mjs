// Differential vectors for the parsers of xtime, produced by real Luxon.
//
// The Luxon to run this against is the project's reference: the `master`
// branch of moment/luxon at commit f427515. That is later than the
// published 3.7.2 release (its package.json still says 3.7.2) and is not
// released; the checked-in vectors are its answers, not those of the npm
// package luxon@3.7.2.
//
// Development-time tool only: nothing in `cargo build` or `cargo test` runs it.
// The tests read the checked-in `*.tsv` files.
//
//   node tests/parse_vectors/gen.mjs <path to luxon/src/luxon.js> <out-dir>
//
// SEED and SCALE (environment) give other and larger sets for bug hunting.
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const { DateTime, Settings, Info } = await import(pathToFileURL(path.resolve(process.argv[2])).href);

Settings.defaultZone = "utc";
Settings.now = () => 1594816496789;

// --- deterministic PRNG (SplitMix-like on BigInt) -------------------------
let state = BigInt(process.env.SEED ?? "0x5eed20261100");
const SCALE = Number(process.env.SCALE ?? "1");
function next() {
  state = (state + 0x9e3779b97f4a7c15n) & 0xffffffffffffffffn;
  let z = state;
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & 0xffffffffffffffffn;
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & 0xffffffffffffffffn;
  return z ^ (z >> 31n);
}
const below = (n) => Number(next() % BigInt(n));
const pick = (a) => a[below(a.length)];
const chance = (p) => below(1000) < p * 1000;
const int = (lo, hi) => lo + below(hi - lo + 1);
const pad = (n, w) => String(n).padStart(w, "0");

function esc(s) {
  return s
    .replace(/\\/g, "\\\\")
    .replace(/\t/g, "\\t")
    .replace(/\n/g, "\\n")
    .replace(/\r/g, "\\r");
}

const ZONES = [
  "Europe/Paris",
  "America/New_York",
  "Asia/Kolkata",
  "Australia/Lord_Howe",
  "America/Los_Angeles",
  "Asia/Tokyo",
  "UTC",
  "Etc/GMT+5",
  "America/Argentina/Buenos_Aires",
];
const BAD_ZONES = ["Fantasia/Castle", "Europe/Pariss", "Nowhere", "a/b/c"];

function describe(fn) {
  try {
    const dt = fn();
    if (dt.isValid) {
      return ["OK", String(dt.toMillis()), String(dt.offset), dt.zoneName];
    }
    return ["ERR", dt.invalidReason, dt.invalidExplanation ?? ""];
  } catch (e) {
    return ["THROW", e.message];
  }
}

// A vector is dropped when it would depend on a documented difference.
function usable(result) {
  if (result[0] === "OK") {
    const off = Number(result[2]);
    if (!Number.isInteger(off) || Math.abs(off) > 5999) return false;
    // Luxon lets a fixed offset push an instant past the largest valid one.
    if (Math.abs(Number(result[1])) > 8.64e15) return false;
  }
  // Out-of-range years with a weekday: Luxon reports a weekday mismatch against "null".
  if (result[0] === "ERR" && /date of null$/.test(result[2])) return false;
  return true;
}

function fractionSafe(text) {
  // xtime truncates fractions digit-wise; Luxon goes through a float.
  for (const m of text.matchAll(/[.,](\d+)/g)) {
    const f = m[1].slice(0, 30);
    const lux = Math.floor(parseFloat("0." + f) * 1000);
    const tr = parseInt((f + "000").slice(0, 3), 10);
    if (lux !== tr) return false;
  }
  return true;
}

function offsetSafe(text) {
  // Offsets beyond +-99:59 are an error in xtime.
  for (const m of text.matchAll(/[+-](\d\d):?(\d\d)?/g)) {
    if (Number(m[1]) * 60 + Number(m[2] ?? 0) > 5999) return false;
  }
  return true;
}

function yearSafeForZones(text) {
  // Named zones: stay where every tz database agrees and offsets are whole minutes.
  if (!/[A-Za-z]{3,}\//.test(text) && !/\[/.test(text)) return true;
  const m = /^[+-]?(\d{4,6})/.exec(text);
  if (!m) return true;
  const y = Number(m[1]);
  return y >= 1975 && y <= 2024 && !/^[+-]/.test(text);
}

function mutate(s, alphabet) {
  const chars = Array.from(s);
  const n = 1 + below(2);
  for (let i = 0; i < n; i++) {
    const kind = below(4);
    const at = below(chars.length + 1);
    if (kind === 0 && chars.length > 0) chars.splice(Math.min(at, chars.length - 1), 1);
    else if (kind === 1) chars.splice(at, 0, pick(alphabet));
    else if (kind === 2 && chars.length > 0) chars[Math.min(at, chars.length - 1)] = pick(alphabet);
    else if (chars.length > 1) {
      const j = Math.min(at, chars.length - 2);
      [chars[j], chars[j + 1]] = [chars[j + 1], chars[j]];
    }
  }
  return chars.join("");
}

// --- ISO ------------------------------------------------------------------
function isoTime() {
  let t = pad(int(0, 24), 2);
  const colon = chance(0.6) ? ":" : "";
  if (chance(0.85)) {
    t += colon + pad(int(0, 60), 2);
    if (chance(0.7)) {
      t += (chance(0.9) ? colon : colon ? "" : ":") + pad(int(0, 60), 2);
      if (chance(0.5)) {
        let frac = "";
        const n = pick([1, 2, 3, 3, 4, 6, 9, 12, 30, 31]);
        for (let i = 0; i < n; i++) frac += below(10);
        t += pick([".", ".", ","]) + frac;
      }
    }
  }
  return t;
}
function isoOffset() {
  const k = below(10);
  if (k < 3) return "";
  if (k < 5) return pick(["Z", "z"]);
  const sign = pick(["+", "-"]);
  const h = pad(pick([0, 0, 1, 5, 9, 12, 14, 23, 30]), 2);
  if (k < 6) return sign + h;
  return sign + h + pick([":", ""]) + pad(pick([0, 0, 30, 45, 59, 60]), 2);
}
function isoZone() {
  if (chance(0.8)) return "";
  return "[" + (chance(0.85) ? pick(ZONES) : pick(BAD_ZONES)) + "]";
}
function isoDate() {
  const k = below(12);
  const y = pick([2016, 2016, 1999, 2000, 2020, 1975, 2024, 1, 99, 9999, 1582, 1900]);
  const year = pad(y, 4);
  const dash = chance(0.7) ? "-" : "";
  if (k < 5) {
    let d = year;
    if (chance(0.9)) {
      d += dash + pad(int(0, 13), 2);
      if (chance(0.85)) d += (chance(0.9) ? dash : dash ? "" : "-") + pad(int(0, 32), 2);
    }
    return d;
  }
  if (k < 7) {
    const sign = pick(["+", "-"]);
    const ey = pick([0, 1, 2016, 10000, 271821, 275760, 275761, 123456]);
    return sign + pad(ey, 6) + "-" + pad(int(1, 12), 2) + "-" + pad(int(1, 28), 2);
  }
  if (k < 10) {
    let d = year + dash + "W" + pad(int(0, 54), 2);
    if (chance(0.7)) d += dash + int(0, 8);
    return d;
  }
  return year + dash + pad(int(0, 367), 3);
}
function isoText() {
  const k = below(10);
  if (k < 2) return isoTime() + isoOffset() + isoZone();
  let s = isoDate();
  if (chance(0.75)) s += pick(["T", "T", "T", "t", " "]) + isoTime() + isoOffset() + isoZone();
  return s;
}
const ISO_ALPHABET = Array.from("0123456789-:TtWwZz+.,[]/ aé");

const ISO_CURATED = [
  "2016", "2016-05", "201605", "20160525", "2016-05-25", "2016-05-25T09", "2016-05-25T09:24",
  "2016-05-25T0924", "2016-05-25T09:24:15", "2016-05-25T092415", "2016-05-25T092415.123",
  "2016-05-25T09:24:15,123456", "2016-W21-3", "2016W213", "2016-W21", "2016-200", "2016200",
  "09:24", "09", "0924", "092415", "+002016-05-25", "-000001-01-01", "2016-05-25t09:24z",
  "2016-05-25T09:24:15+0530", "2016-05-25T09:24:15-05", "2016-05-25T09:24:15+05:30[Europe/Paris]",
  "2015-W53-7", "2000-366", "20160525T0924Z", "2016-05-25T09:24:15.1234567890123", "T09:24",
  "2016-05-25 09:24", "2016-5-25", "2016-05-25T24:00", "2016-05-25T24:00:00", "2016-05-25T24:00:01",
  "2016-05-25T24:01", "2016-02-30", "2016-W53-1", "1999-366", "2016-05-25T09:24:60", "2016-12-31T23:59:60Z",
  "2016-05-25T09:60", "2016-05-25T25:00", "2016-13-01", "2016-00-10", "2016-01-00", "2016-000", "2016-W00-1",
  "2016-W01-0", "2016-W01-8", "", " ", "2016-05-25T09:24:15[Fantasia/Castle]", "2016-05-25T09:24:15[UTC]",
  "2016-05-25T09:24:15Z[America/New_York]", "2016-11-06T01:30:00[America/New_York]",
  "2016-03-13T02:30:00[America/New_York]", "2016-05-25T09:24:15[Etc/GMT+5]", "2016-05-25T09:24:15+01:00[]",
  "2016-05-25T09:24:15[Europe/Paris", "2016-05-25T09:24:15 Z", "2016-05-25T09:24:15.Z", "2016-05-25T09:24Z",
  "2016-05-25T09Z", "2016-05-25T09+01", "-271821-04-20T00:00:00Z", "-271821-04-19T23:59:59.999Z",
  "+275760-09-13T00:00:00Z", "+275760-09-13T00:00:00.001Z", "+275760-09-13T00:00:00+01:00",
  "+275760-09-12T23:00:00-01:00", "0000-01-01", "0000", "0001-01-01T00:00Z",
  "2016-05-25T09:24:15+05:30[America:/New_York]", "2016-05-25T09:24:15[America/Argentina/Buenos_Aires]",
  "2016-05-25T09:24:15[a/b/c/d]", "１９８２", "2016-05-25T09:24:15\n", "\t2016-05-25", "2016-05-25T09:24:15-00:00",
  "2016-05-25T09:24:15-00:30", "2016-05-25T09:24:15+00", "W21", "2016-W21-3T09:24", "2016-200T09:24:15.5+02",
  "2016W21T0924", "2016200T09", "24:00", "24", "2400", "24:00:00.000", "24:00:00.001", "00:00:60",
];

// --- RFC 2822 -----------------------------------------------------------------
const WD = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const WDL = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const MON = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
function rfcText() {
  const y = pick([2016, 1994, 2000, 1970, 2038, 16, 60, 61, 99, 0, 160, 999]);
  const mo = int(1, 12);
  const d = int(1, 31);
  let wd = "";
  if (chance(0.6)) {
    const real = DateTime.utc(y < 100 ? (y > 60 ? 1900 + y : 2000 + y) : y, mo, Math.min(d, 28)).weekday;
    wd = (chance(0.8) && d <= 28 ? WD[real - 1] : pick(WD)) + "," + pick([" ", " ", "  ", "\t"]);
  }
  const ys = y < 100 ? pick([pad(y, 2), pad(y, 2), pad(y, 3), pad(y, 4)]) : String(y);
  let s = wd + (chance(0.5) ? pad(d, 2) : String(d)) + " " + MON[mo - 1] + " " + ys + " ";
  s += pad(int(0, 24), 2) + ":" + pad(int(0, 60), 2);
  if (chance(0.7)) s += ":" + pad(int(0, 60), 2);
  s += " ";
  const k = below(10);
  if (k < 4) s += pick(["+", "-"]) + pad(pick([0, 0, 1, 5, 6, 12, 14]), 2) + pad(pick([0, 0, 30, 45]), 2);
  else if (k < 8) s += pick(["UT", "GMT", "EST", "EDT", "CST", "CDT", "MST", "MDT", "PST", "PDT", "Z", "z"]);
  else s += pick(["UTC", "A", "BST", "+06:00", "gmt", "+06", ""]);
  if (chance(0.15)) s += pick([" (comment)", " (a (b) c)", "(x)", " ( ", "\n"]);
  if (chance(0.1)) s = s.replace(" ", pick(["  ", " (c) ", "\t", "\n ", " "]));
  return s;
}
const RFC_ALPHABET = Array.from("0123456789:,+-() \tMonJaZGTU");
const RFC_CURATED = [
  "Fri, 25 Nov 2016 13:23:12 +0600", "25 Nov 2016 13:23:12 GMT", "25 Nov 2016 13:23 Z",
  "Tue, 01 Nov 2016 13:23:12 EDT", "1 Nov 16 13:23:12 PST", "Tue, 01 Nov 2016 13:23:12 +0630 (comment)",
  "Tue,  01 Nov 2016 13:23:12 +0630", "Wed, 01 Nov 2016 13:23:12 +0600", "01 Nov 2016 13:23:12 -0000",
  "01 Nov 2016 13:23:12 -0030", "", "Tue, 01 Nov 2016 24:00:00 +0000", "Tue, 31 Nov 2016 13:23:12 +0000",
  "(c) Tue, 01 Nov 2016 13:23:12 +0000 (d)", "Tue,\t01 Nov 2016\n 13:23:12 +0000",
  "Tue, 01 Nov 2016 13:23:12 +0000 (a (nested) b)", "Tue, 01 Nov 2016 13:23:60 +0000",
];

// --- HTTP -----------------------------------------------------------------------
function httpText() {
  const y = pick([1994, 2016, 2000, 1970, 2038]);
  const mo = int(1, 12);
  const d = int(1, 28);
  const real = DateTime.utc(y, mo, d).weekday;
  const wdi = chance(0.85) ? real - 1 : below(7);
  const t = pad(int(0, 24), 2) + ":" + pad(int(0, 60), 2) + ":" + pad(int(0, 60), 2);
  const k = below(3);
  if (k === 0) return `${WD[wdi]}, ${pad(d, 2)} ${MON[mo - 1]} ${y} ${t} GMT`;
  if (k === 1) return `${WDL[wdi]}, ${pad(d, 2)}-${MON[mo - 1]}-${pad(y % 100, 2)} ${t} GMT`;
  return `${WD[wdi]} ${MON[mo - 1]} ${d < 10 ? pick([" " + d, " " + d, "0" + d]) : d} ${t} ${y}`;
}
const HTTP_CURATED = [
  "Sun, 06 Nov 1994 08:49:37 GMT", "Sunday, 06-Nov-94 08:49:37 GMT", "Sun Nov  6 08:49:37 1994",
  "Sun Nov 16 08:49:37 1994", "", "Sun, 06 Nov 1994 08:49:37 UTC", "Sunday, 06-Nov-60 08:49:37 GMT",
  "Monday, 06-Nov-61 08:49:37 GMT", "Sun, 06 Nov 1994 24:00:00 GMT", "Sun Nov 06 08:49:37 1994",
];

// --- SQL ------------------------------------------------------------------------
function sqlText() {
  const k = below(10);
  let time = isoTime();
  const z = below(10);
  if (z < 3) time += "";
  else if (z < 6) time += pick(["", " "]) + isoOffset();
  else if (z < 9) time += " " + (chance(0.85) ? pick(ZONES) : pick(BAD_ZONES));
  else time += pick([" Zulu", " UTC ", "  UTC", " +abc", " z"]);
  if (k < 2) return time;
  const y = pick([2017, 1999, 2000, 2020, 1975, 2024]);
  const date = pad(y, 4) + "-" + pad(int(0, 13), 2) + "-" + pad(int(0, 32), 2);
  if (k < 4) return date;
  return date + pick([" ", " ", " ", "T", "  "]) + time;
}
const SQL_CURATED = [
  "2017-05-15", "2017-05-15 09:12:34", "2017-05-15 09:12:34.342", "2017-05-15 09:12:34.342+06:00",
  "2017-05-15 09:12:34.342 +06:00", "2017-05-15 09:12:34.342 America/Los_Angeles", "2017-05-15 09:12:34.342Z",
  "09:12:34.342", "09:12", "2017-05-15 09:12:34 UTC", "2017-05-15T09:12:34", "", "2017-05-15 09:12:34 Fantasia/Castle",
  "2017-05-15 24:00:00", "2017-02-30 00:00:00", "2017-05-15 09:12:34 ", "2017-05-15 09:12:34 Z", "2017-05-15 09:12:34 z",
  "2017-05-15 09:12:34 Zulu", "2017-05-15 0912", "2017-05-15 09:12:34 -05",
];

// --- fromFormat -----------------------------------------------------------------
const DIGIT_TOKENS = [
  "y", "yy", "yyyy", "yyyyy", "yyyyyy", "M", "MM", "L", "LL", "d", "dd", "o", "ooo", "H", "HH", "h", "hh",
  "m", "mm", "s", "ss", "S", "SSS", "u", "uu", "uuu", "q", "qq", "W", "WW", "kk", "kkkk", "E", "c",
];
const NAME_TOKENS = ["MMM", "MMMM", "LLL", "LLLL", "EEE", "EEEE", "ccc", "cccc", "a", "G", "GG"];
const OFFSET_TOKENS = ["Z", "ZZ", "ZZZ"];
const SEPARATORS = [" ", "-", "/", ":", ".", ", ", "'T'", "' at '", "", "", "_", "'x'", "''", " '' "];
const LOCALES = ["en-US", "en-GB", "de", "fr", "es", "it", "pt-BR", "nl", "ru", "ja", "id"];
const NUMBERINGS = [
  "arab", "arabext", "bali", "beng", "deva", "fullwide", "gujr", "hanidec", "khmr", "knda", "laoo", "limb",
  "mlym", "mong", "mymr", "orya", "tamldec", "telu", "thai", "tibt", "latn",
];

function weekdayFormsDiffer(locale) {
  for (const len of ["short", "long"]) {
    const a = Info.weekdays(len, { locale });
    const b = Info.weekdaysFormat(len, { locale });
    if (a.join("|") !== b.join("|")) return true;
  }
  return false;
}

function randomDt() {
  return DateTime.utc(int(1975, 2024), int(1, 12), int(1, 28), int(0, 23), int(0, 59), int(0, 59), int(0, 999));
}

function formatVector() {
  const kind = below(10);
  const opts = { setZone: true };
  const flags = [];
  let fmt = "";
  let text;
  if (kind < 3) {
    // Adjacent digit tokens against digit strings: backtracking priority.
    const n = int(1, 5);
    for (let i = 0; i < n; i++) {
      fmt += pick(DIGIT_TOKENS);
      fmt += chance(0.25) ? pick([" ", "-", ":", "."]) : "";
      if (chance(0.15)) fmt += pick(OFFSET_TOKENS);
    }
    text = "";
    const len = int(0, 16);
    for (let i = 0; i < len; i++) text += chance(0.85) ? String(below(10)) : pick([" ", "-", ":", ".", "+", "-"]);
    // No same-letter runs created by accident are a problem: Luxon sees the same format.
  } else {
    const n = int(1, 6);
    const used = [];
    for (let i = 0; i < n; i++) {
      const group = below(10);
      const tok = group < 6 ? pick(DIGIT_TOKENS) : group < 9 ? pick(NAME_TOKENS) : pick(OFFSET_TOKENS.concat(["z"]));
      used.push(tok);
      fmt += tok + (i < n - 1 ? pick(SEPARATORS) : chance(0.2) ? pick(SEPARATORS) : "");
    }
    const hasZone = used.includes("z");
    const hasOffsetOrFraction = used.some((t) => /^[Zu]/.test(t));
    if (chance(0.5)) {
      const loc = pick(LOCALES);
      if (loc !== "en-US") {
        opts.locale = loc;
        flags.push("loc=" + loc);
      }
    }
    if (!hasOffsetOrFraction && chance(0.2)) {
      const nu = pick(NUMBERINGS);
      opts.numberingSystem = nu;
      flags.push("nu=" + nu);
    }
    let dt = randomDt();
    if (hasZone) {
      dt = dt.setZone(pick(ZONES.filter((z) => !/\d/.test(z))));
      flags.push("tz");
    } else if (chance(0.3)) {
      dt = dt.setZone(pick(["UTC+5:30", "UTC-3", "UTC+14", "UTC-0:30"]));
    }
    text = dt.reconfigure({ locale: opts.locale ?? "en-US", numberingSystem: opts.numberingSystem }).toFormat(fmt);
    const m = below(10);
    if (m < 2 && !hasZone) text = mutate(text, Array.from("0123456789 -/:.aAmMpP+é"));
    else if (m === 2) text = text.toUpperCase();
    else if (m === 3) text = text.toLowerCase();
    else if (m === 4) text = text.replace(/\./g, "");
  }
  return [fmt, text, opts, flags];
}

const FORMAT_CURATED = [
  ["13:07 PM", "h:mm a"], ["13:07 PM", "H:mm a"], ["Thu 2014-08-06", "EEE yyyy-MM-dd"], ["Mon", "EEE"],
  ["Q3 2014", "'Q'q yyyy"], ["BC 44", "G y"], ["04.5", "ss.S"], ["04.5", "ss.u"], ["2014  08", "yyyy MM"],
  ["HELLO 2014", "'hello' yyyy"], ["1407287224", "X"], ["24:00", "HH:mm"], ["60", "yy"], ["61", "yy"],
  ["2014-08-06 13:07 +0530", "yyyy-MM-dd HH:mm ZZZ"], ["2014-08-06 13:07 +05:30", "yyyy-MM-dd HH:mm ZZ"],
  ["2014-08-06 13:07 -5", "yyyy-MM-dd HH:mm Z"], ["Aug 6 1982", "MMMM d yyyy"], ["August 32 1982", "MMMM d yyyy"],
  ["may 25 1982", "LLL d yyyy"], ["Sept 25 1982", "LLL d yyyy"], ["12:00 AM", "h:mm a"], ["12:00 PM", "h:mm a"],
  ["0:30 AM", "h:mm a"], ["13:07", "h:mm"], ["", ""], ["", "yyyy"], ["x", "'x'"], ["AM", "a"], ["AD", "G"],
  ["3", "q"], ["2014-W33-3", "kkkk-'W'WW-E"], ["14-33-3", "kk-WW-E"], ["2014 200", "yyyy ooo"],
  ["2014 200 8", "yyyy ooo M"], ["2014 33 8", "yyyy WW M"], ["1 2", "d d"], ["1 2", "h H"], ["1 2", "H h"],
  ["Anno Domini 2014", "GG yyyy"], ["before christ 2014", "GG yyyy"], ["5", "E"], ["0", "E"], ["8", "E"],
  ["123456", "yyyyyy"], ["12345", "yyyyy"], ["0044", "yyyy"], ["999", "S"], ["1000", "S"], ["123456789", "u"],
  ["-0:30", "Z"], ["+14:00", "ZZ"], ["-00:30", "ZZ"], ["-0030", "ZZZ"], ["2014 +1", "yyyy ZZZ"],
  ["it's 2014", "'it''s' yyyy"], ["2014'", "yyyy''"], ["2014 abc", "yyyy 'abc"], ["2014 ABC", "yyyy 'abc"],
  ["2014年8月6日", "yyyy年M月d日"], ["8/6/14", "M/d/yy"], ["8/6/2014", "M/d/yy"], ["8/6/114", "M/d/yy"],
  ["20140806", "yyyyMMdd"], ["1232014", "dMyyyy"], ["12122014", "dMyyyy"], ["122014", "dMyyyy"],
  ["2014-08-06T13:07:04.054", "yyyy-MM-dd'T'HH:mm:ss.SSS"],
  ["wednesday, august 6", "EEEE, MMMM d"], ["Tuesday, August 6 2014", "EEEE, MMMM d yyyy"],
  ["12 PM 13", "h a H"], ["2 3", "d H"], ["29 Feb 2015", "d MMM yyyy"], ["31 4 2015", "d M yyyy"],
];
const FORMAT_CURATED_TZ = [
  ["2014-08-06 13:07 Europe/Paris", "yyyy-MM-dd HH:mm z"], ["2014-08-06 13:07 europe/paris +01:00", "yyyy-MM-dd HH:mm z ZZ"],
  ["2014-08-06 13:07 Fantasia/Castle", "yyyy-MM-dd HH:mm z"], ["2016-11-06 01:30 America/New_York -05:00", "yyyy-MM-dd HH:mm z ZZ"],
  ["2016-11-06 01:30 America/New_York -04:00", "yyyy-MM-dd HH:mm z ZZ"], ["2016-11-06 01:30 America/New_York", "yyyy-MM-dd HH:mm z"],
  ["2016-03-13 02:30 America/New_York", "yyyy-MM-dd HH:mm z"], ["America/New_York", "z"], ["UTC", "z"],
  ["2014 America/Argentina/Buenos_Aires 5", "yyyy z d"],
];

// --- emit -----------------------------------------------------------------------
const outDir = process.argv[3];
const lines = { iso: [], rfc2822: [], http: [], sql: [], format: [], macro: [] };

function add(api, flags, input, fmt, fn) {
  const r = describe(fn);
  if (!usable(r)) return;
  lines[api].push([api, flags.join(","), esc(input), esc(fmt), ...r.map(esc)].join("\t"));
}
function tzFlag(text) {
  return /[A-Za-z_]{2,}\/|\[|UTC|Zulu/.test(text) ? ["tz"] : [];
}
function technical(api, parse, text) {
  if (!fractionSafe(text) || !offsetSafe(text) || !yearSafeForZones(text)) return;
  // Luxon loses the day rollover of hour 24 in the years 0-99 (a bug in its year fix-up).
  if (/^(00|[+-]0000)\d\d.*[Tt]24/.test(text)) return;
  add(api, tzFlag(text), text, "", () => parse(text, { setZone: true }));
}

const seen = new Set();
function once(api, text) {
  const k = api + "\u0000" + text;
  if (seen.has(k)) return false;
  seen.add(k);
  return true;
}

for (const t of ISO_CURATED) if (once("iso", t)) technical("iso", DateTime.fromISO, t);
for (let i = 0; i < 2600 * SCALE; i++) {
  let t = isoText();
  if (chance(0.25)) t = mutate(t, ISO_ALPHABET);
  if (once("iso", t)) technical("iso", DateTime.fromISO, t);
}
for (const t of RFC_CURATED) if (once("rfc", t)) technical("rfc2822", DateTime.fromRFC2822, t);
for (let i = 0; i < 1000 * SCALE; i++) {
  let t = rfcText();
  if (chance(0.2)) t = mutate(t, RFC_ALPHABET);
  if (once("rfc", t)) technical("rfc2822", DateTime.fromRFC2822, t);
}
for (const t of HTTP_CURATED) if (once("http", t)) technical("http", DateTime.fromHTTP, t);
for (let i = 0; i < 600 * SCALE; i++) {
  let t = httpText();
  if (chance(0.3)) t = mutate(t, RFC_ALPHABET);
  if (once("http", t)) technical("http", DateTime.fromHTTP, t);
}
for (const t of SQL_CURATED) if (once("sql", t)) technical("sql", DateTime.fromSQL, t);
for (let i = 0; i < 1200 * SCALE; i++) {
  let t = sqlText();
  if (chance(0.2)) t = mutate(t, ISO_ALPHABET);
  if (once("sql", t)) technical("sql", DateTime.fromSQL, t);
}
for (const [text, fmt] of FORMAT_CURATED) {
  add("format", [], text, fmt, () => DateTime.fromFormat(text, fmt, { setZone: true }));
}
for (const [text, fmt] of FORMAT_CURATED_TZ) {
  add("format", ["tz"], text, fmt, () => DateTime.fromFormat(text, fmt, { setZone: true }));
}
for (let i = 0; i < 5000 * SCALE; i++) {
  const [fmt, text, opts, flags] = formatVector();
  if (/[\t\n\r]/.test(fmt)) continue;
  if (!once("format", fmt + "\u0001" + text + "\u0001" + flags.join(","))) continue;
  if (!offsetSafe(text)) continue;
  // Luxon's digit table for fullwide stops at 7 (a bug): 8 and 9 are dropped.
  if (opts.numberingSystem === "fullwide" && /[８９]/.test(text)) continue;
  // Luxon reads EEE with the stand-alone names and ccc with the format names; xtime
  // accepts both forms for both. Where the forms differ, Luxon's rejections do not apply.
  if (/EEE|ccc/.test(fmt) && weekdayFormsDiffer(opts.locale ?? "en-US")) {
    const r = describe(() => DateTime.fromFormat(text, fmt, opts));
    if (r[0] === "ERR" && r[1] === "unparsable") continue;
  }
  add("format", flags, text, fmt, () => DateTime.fromFormat(text, fmt, opts));
}

// Macro tokens (expanded through Intl by Luxon, through the locale patterns by xtime).
const MACROS = ["D", "DD", "DDD", "DDDD", "t", "tt", "T", "TT", "f", "ff", "F", "FF"];
const MACRO_CURATED = [
  ["8/6/2014, 1:07 PM", "f", "en-US"], ["August 6, 2014 at 1:07 PM EDT", "fff", "en-US"],
  ["8/6/2014", "D", "en-US"], ["Aug 6, 2014", "DD", "en-US"], ["August 6, 2014", "DDD", "en-US"],
  ["Wednesday, August 6, 2014", "DDDD", "en-US"], ["1:07 PM", "t", "en-US"], ["13:07", "T", "en-US"],
  ["1:07:04 PM", "tt", "en-US"], ["13:07:04", "TT", "en-US"], ["2014-08-06T13:07:04.054", "yyyy-MM-ddTHH:mm:ss.SSS", "en-US"],
  ["2014-08-06T13:07", "yyyy-MM-ddT", "en-US"], ["Wednesday, 6 August 2014", "DDDD", "en-GB"],
  ["06/08/2014, 13:07", "f", "en-GB"], ["8/6/2014,\u00a01:07\u202fPM", "f", "en-US"], ["8/6/2014, 1:07PM", "f", "en-US"],
  ["8/6/14", "D", "en-US"], ["08/06/2014", "D", "en-US"], ["1:07 pm", "t", "en-US"], ["13:07 PM", "t", "en-US"],
].map(([a, b, c]) => [a.replace(/\\u([0-9a-f]{4})/g, (_, h) => String.fromCharCode(parseInt(h, 16))), b, c]);
for (const [text, fmt, loc] of MACRO_CURATED) {
  const flags = loc === "en-US" ? [] : ["loc=" + loc];
  add("macro", flags, text, fmt, () => DateTime.fromFormat(text, fmt, { setZone: true, locale: loc }));
}
for (let i = 0; i < 500 * SCALE; i++) {
  const loc = pick(["en-US", "en-US", "en-GB"]);
  let fmt = pick(MACROS);
  if (chance(0.3)) fmt = pick(["D", "DD", "DDD", "DDDD"]) + pick([" ", " 'at' ", ", "]) + pick(["t", "tt", "T", "TT"]);
  if (chance(0.15)) fmt = pick(["yyyy ", "'x' ", "EEE "]) + fmt;
  let text = randomDt().setLocale(loc).toFormat(fmt);
  const m = below(10);
  if (m < 2) text = mutate(text, Array.from("0123456789 -/:.,aAmMpP\u202f\u00a0"));
  else if (m === 2) text = text.toUpperCase();
  else if (m === 3) text = text.replace(/\s/g, " ");
  if (!once("macro", fmt + "\u0001" + text + "\u0001" + loc)) continue;
  const flags = loc === "en-US" ? [] : ["loc=" + loc];
  add("macro", flags, text, fmt, () => DateTime.fromFormat(text, fmt, { setZone: true, locale: loc }));
}

fs.mkdirSync(outDir, { recursive: true });
for (const [api, ls] of Object.entries(lines)) {
  fs.writeFileSync(`${outDir}/${api}.tsv`, ls.join("\n") + "\n");
  console.log(api, ls.length);
}
