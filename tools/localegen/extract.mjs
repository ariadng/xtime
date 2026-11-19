// Extraction of locale data from the Intl implementation of the running
// Node (full ICU). Development-time only; see gen.mjs.

export const LOCALES = [
  { tag: "en-US", ident: "EN_US", plural: "OneOther" },
  { tag: "en-GB", ident: "EN_GB", plural: "OneOther" },
  { tag: "de", ident: "DE", file: "de", keys: ["de"], plural: "OneOther" },
  { tag: "fr", ident: "FR", file: "fr", keys: ["fr"], plural: "ZeroOneIsOne" },
  { tag: "es", ident: "ES", file: "es", keys: ["es"], plural: "OneIsOne" },
  { tag: "it", ident: "IT", file: "it", keys: ["it"], plural: "OneOther" },
  { tag: "pt-BR", ident: "PT_BR", file: "pt_br", keys: ["pt", "pt-br"], plural: "ZeroOneIsOne" },
  { tag: "nl", ident: "NL", file: "nl", keys: ["nl"], plural: "OneOther" },
  { tag: "ru", ident: "RU", file: "ru", keys: ["ru"], plural: "Slavic" },
  { tag: "ja", ident: "JA", file: "ja", keys: ["ja"], plural: "NoPlural" },
  { tag: "id", ident: "ID", file: "id", keys: ["id", "in"], plural: "NoPlural" },
];

export const WIDTHS = ["long", "short", "narrow"];
export const TZ = "America/New_York";

// The calendars with tables of their own, as `[field of CalendarTables, the
// calendar the data is read from]`. ICU has one set of names and patterns
// for the five Islamic calendars (CLDR aliases them to `islamic`); gen.mjs
// checks that.
export const CALENDARS = [
  ["islamic", "islamic-civil"],
  ["buddhist", "buddhist"],
  ["roc", "roc"],
];
export const ISLAMIC_VARIANTS = ["islamic", "islamic-civil", "islamic-tbla", "islamic-umalqura", "islamic-rgsa"];

/** The calendar a tag asks for with `-u-ca-`, or null. */
export function calOf(tag) {
  const m = /-u-ca-([a-z0-9]+(?:-[a-z0-9]{3,8})*)$/.exec(tag);
  return m ? m[1] : null;
}

const fieldFormats = new Map();

/**
 * The fields of a date in a zone and a calendar, as numbers: year (of the
 * era), month, day, hour, minute, second, weekday (0 = Monday) and era
 * (0 = the era before the calendar's epoch, 1 = the current one).
 */
export function calFields(date, cal, timeZone) {
  const key = `${cal}|${timeZone}`;
  if (!fieldFormats.has(key)) {
    const base = { timeZone, hourCycle: "h23", year: n, month: n, day: n, hour: n, minute: n, second: n };
    fieldFormats.set(key, [
      new Intl.DateTimeFormat("en-US", base),
      new Intl.DateTimeFormat(cal ? `en-US-u-ca-${cal}` : "en-US", { ...base, era: "short" }),
    ]);
  }
  const [greg, own] = fieldFormats.get(key);
  const read = (fmt) =>
    Object.fromEntries(
      fmt
        .formatToParts(date)
        .filter((x) => x.type !== "literal")
        .map((x) => [x.type, x.value]),
    );
  const g = read(greg);
  const c = read(own);
  const f = { hour: Number(g.hour), minute: Number(g.minute), second: Number(g.second) };
  f.weekday = (new Date(Date.UTC(Number(g.year), Number(g.month) - 1, Number(g.day))).getUTCDay() + 6) % 7;
  f.year = Number(c.year);
  f.month = Number(c.month);
  f.day = Number(c.day);
  f.era = c.era === "B.R.O.C." || c.era === "BC" || c.era === "B" ? 0 : 1;
  if (![f.year, f.month, f.day].every(Number.isInteger)) throw new Error(`${cal}: fields ${JSON.stringify(c)}`);
  return f;
}

/** The token of a year part, or null. Two digits are told from the whole year by the request when both fit. */
export function yearToken(value, year, wanted) {
  const full = String(year);
  const two = String(((year % 100) + 100) % 100).padStart(2, "0");
  if (wanted === "2-digit" && value === two) return "yy";
  if (value === full) return "y";
  if (value === two) return "yy";
  return null;
}

// A date before the Republic of China, to tell the era widths apart where
// the current era has one name in several widths (German `Minguo`, but
// `BROC` and `v. VR China` before 1912).
const BEFORE_ROC = new Date(Date.UTC(1900, 0, 5, 8, 4, 5));

/**
 * The token of an era part: the requested width when it fits, else the
 * first width with that name. `tag` and `opts` are the request the part
 * comes from.
 */
export function eraToken(nm, value, era, wanted, tag, opts) {
  const order = ["short", "long", "narrow"];
  const tokens = ["G", "GG", "GGGGG"];
  let fits = [0, 1, 2].filter((i) => nm.eras[i][era] === value);
  if (fits.length > 1 && era === 1 && calOf(tag) === "roc") {
    const other = new Intl.DateTimeFormat(tag, { ...opts, timeZone: TZ }).formatToParts(BEFORE_ROC).find((p) => p.type === "era")?.value;
    const both = fits.filter((i) => nm.eras[i][0] === other);
    if (both.length > 0) fits = both;
  }
  const w = order.indexOf(wanted);
  if (fits.includes(w)) return tokens[w];
  return fits.length > 0 ? tokens[fits[0]] : null;
}

/** Problems found while extracting; printed by the caller. */
export const notes = [];
function note(tag, text) {
  notes.push(`${tag}: ${text}`);
}

// ---------------------------------------------------------------- names

function part(tag, opts, date, type) {
  const parts = new Intl.DateTimeFormat(tag, { ...opts, timeZone: "UTC" }).formatToParts(date);
  const found = parts.find((p) => p.type === type);
  if (!found) throw new Error(`${tag}: no ${type} part for ${JSON.stringify(opts)}`);
  return found.value;
}

// Luxon's extraction (research report R 5.13): months of 2009, weekdays of
// 2016-11-14..20, meridiems at 09:00 and 19:00, eras of the years -40 and 2017.
export function names(tag) {
  const ja = tag === "ja" || tag.startsWith("ja-");
  const months = (format) =>
    Object.fromEntries(
      WIDTHS.map((w) => [
        w,
        Array.from({ length: 12 }, (_, m) => {
          const date = new Date(Date.UTC(2009, m, 1));
          // In 2009 the Islamic months begin within days of the Gregorian
          // ones (which is why Luxon samples that year): month m + 1 of
          // either calendar.
          if (calFields(date, calOf(tag), "UTC").month !== m + 1) throw new Error(`${tag}: 2009-${m + 1}-01 is in another month`);
          // Luxon's special case: Japanese month names are the whole
          // formatted string (the month part alone is a bare number).
          if (ja) return new Intl.DateTimeFormat(tag, { month: w, timeZone: "UTC" }).format(date);
          return part(tag, format ? { month: w, day: "numeric" } : { month: w }, date, "month");
        }),
      ]),
    );
  const weekdays = (format) =>
    Object.fromEntries(
      WIDTHS.map((w) => [
        w,
        Array.from({ length: 7 }, (_, d) =>
          part(
            tag,
            format ? { weekday: w, year: "numeric", month: "long", day: "numeric" } : { weekday: w },
            new Date(Date.UTC(2016, 10, 14 + d)),
            "weekday",
          ),
        ),
      ]),
    );
  const meridiems = [9, 19].map((h) =>
    part(tag, { hour: "numeric", hourCycle: "h12" }, new Date(Date.UTC(2016, 10, 13, h)), "dayPeriod"),
  );
  const eras = ["short", "long", "narrow"].map((w) =>
    [-40, 2017].map((y) => {
      const d = new Date(Date.UTC(2000, 0, 1));
      d.setUTCFullYear(y);
      return part(tag, { era: w }, d, "era");
    }),
  );
  return {
    months: { format: months(true), standalone: months(false) },
    weekdays: { format: weekdays(true), standalone: weekdays(false) },
    meridiems,
    eras,
  };
}

// ------------------------------------------------------------- patterns

const n = "numeric";
const DATE_SHORT = { year: n, month: n, day: n };
const DATE_MED = { year: n, month: "short", day: n };
const DATE_MED_WITH_WEEKDAY = { ...DATE_MED, weekday: "short" };
const DATE_FULL = { year: n, month: "long", day: n };
const DATE_HUGE = { ...DATE_FULL, weekday: "long" };
const TIME_SIMPLE = { hour: n, minute: n };
const TIME_WITH_SECONDS = { ...TIME_SIMPLE, second: n };
const H23 = { hourCycle: "h23" };
const ZS = { timeZoneName: "short" };
const ZL = { timeZoneName: "long" };

/** The 22 presets of Luxon, by name. */
export const PRESETS = {
  DATE_SHORT,
  DATE_MED,
  DATE_MED_WITH_WEEKDAY,
  DATE_FULL,
  DATE_HUGE,
  TIME_SIMPLE,
  TIME_WITH_SECONDS,
  TIME_WITH_SHORT_OFFSET: { ...TIME_WITH_SECONDS, ...ZS },
  TIME_WITH_LONG_OFFSET: { ...TIME_WITH_SECONDS, ...ZL },
  TIME_24_SIMPLE: { ...TIME_SIMPLE, ...H23 },
  TIME_24_WITH_SECONDS: { ...TIME_WITH_SECONDS, ...H23 },
  TIME_24_WITH_SHORT_OFFSET: { ...TIME_WITH_SECONDS, ...H23, ...ZS },
  TIME_24_WITH_LONG_OFFSET: { ...TIME_WITH_SECONDS, ...H23, ...ZL },
  DATETIME_SHORT: { ...DATE_SHORT, ...TIME_SIMPLE },
  DATETIME_SHORT_WITH_SECONDS: { ...DATE_SHORT, ...TIME_WITH_SECONDS },
  DATETIME_MED: { ...DATE_MED, ...TIME_SIMPLE },
  DATETIME_MED_WITH_SECONDS: { ...DATE_MED, ...TIME_WITH_SECONDS },
  DATETIME_MED_WITH_WEEKDAY: { ...DATE_MED_WITH_WEEKDAY, ...TIME_SIMPLE },
  DATETIME_FULL: { ...DATE_FULL, ...TIME_SIMPLE, ...ZS },
  DATETIME_FULL_WITH_SECONDS: { ...DATE_FULL, ...TIME_WITH_SECONDS, ...ZS },
  DATETIME_HUGE: { ...DATE_HUGE, ...TIME_SIMPLE, ...ZL },
  DATETIME_HUGE_WITH_SECONDS: { ...DATE_HUGE, ...TIME_WITH_SECONDS, ...ZL },
};

/** How each preset is composed from the stored patterns. */
export const COMPOSITION = {
  DATE_SHORT: { date: "date_short" },
  DATE_MED: { date: "date_med" },
  DATE_MED_WITH_WEEKDAY: { date: "date_med_with_weekday" },
  DATE_FULL: { date: "date_full" },
  DATE_HUGE: { date: "date_huge" },
  TIME_SIMPLE: { time: "time_simple" },
  TIME_WITH_SECONDS: { time: "time_with_seconds" },
  TIME_WITH_SHORT_OFFSET: { time: "time_with_seconds_zoned", zone: "ZZZZ" },
  TIME_WITH_LONG_OFFSET: { time: "time_with_seconds_zoned", zone: "ZZZZZ" },
  TIME_24_SIMPLE: { time: "time_24_simple" },
  TIME_24_WITH_SECONDS: { time: "time_24_with_seconds" },
  TIME_24_WITH_SHORT_OFFSET: { time: "time_24_with_seconds_zoned", zone: "ZZZZ" },
  TIME_24_WITH_LONG_OFFSET: { time: "time_24_with_seconds_zoned", zone: "ZZZZZ" },
  DATETIME_SHORT: { date: "date_short", time: "time_simple", join: "datetime_join_short" },
  DATETIME_SHORT_WITH_SECONDS: { date: "date_short", time: "time_with_seconds", join: "datetime_join_short" },
  DATETIME_MED: { date: "date_med", time: "time_simple", join: "datetime_join_med" },
  DATETIME_MED_WITH_SECONDS: { date: "date_med", time: "time_with_seconds", join: "datetime_join_med" },
  DATETIME_MED_WITH_WEEKDAY: { date: "datetime_med_with_weekday", time: "time_simple", join: "datetime_join_med" },
  DATETIME_FULL: { date: "date_full", time: "time_simple", zone: "ZZZZ", join: "datetime_join_full" },
  DATETIME_FULL_WITH_SECONDS: { date: "date_full", time: "time_with_seconds_zoned", zone: "ZZZZ", join: "datetime_join_full" },
  DATETIME_HUGE: { date: "date_huge", time: "time_simple", zone: "ZZZZZ", join: "datetime_join_huge" },
  DATETIME_HUGE_WITH_SECONDS: { date: "date_huge", time: "time_with_seconds_zoned", zone: "ZZZZZ", join: "datetime_join_huge" },
};

/** Composes the token pattern of a preset from the stored patterns. */
export function compose(patterns, preset) {
  const c = COMPOSITION[preset];
  let time = c.time ? patterns[c.time] : null;
  if (time !== null && c.zone) time = patterns.zone_join.replace("{0}", time).replace("{1}", c.zone);
  if (!c.date) return time;
  if (time === null) return patterns[c.date];
  return patterns[c.join].replace("{1}", patterns[c.date]).replace("{0}", time);
}

// Literal text in xtime token syntax: text with a letter, a digit or a
// non-ASCII character goes inside single quotes.
function quoteLiteral(tag, text) {
  if (text.includes("'") || text.includes("{") || text.includes("}")) {
    throw new Error(`${tag}: literal ${JSON.stringify(text)} cannot be written in token syntax`);
  }
  const chars = Array.from(text);
  const unsafe = (c) => /[A-Za-z0-9]/.test(c) || c.codePointAt(0) > 0x7e;
  const first = chars.findIndex(unsafe);
  if (first < 0) return text;
  const last = chars.findLastIndex(unsafe);
  return `${chars.slice(0, first).join("")}'${chars.slice(first, last + 1).join("")}'${chars.slice(last + 1).join("")}`;
}

// A sample with one-digit fields everywhere, to see the padding:
// Monday 2009-01-05 03:04:05 in New York.
export const SAMPLE = new Date(Date.UTC(2009, 0, 5, 8, 4, 5));

export function digits(tag, value, type) {
  if (!/^\d+$/.test(value)) throw new Error(`${tag}: ${type} ${JSON.stringify(value)} is not Latin digits`);
  return value.length;
}

// Patterns are built in a canonical form first: literal text as it is, each
// token between \x01 and \x02, the placeholders {0} and {1} as \x03 and
// \x04. `toSyntax` turns that into xtime token syntax.
export const tok = (name) => `\x01${name}\x02`;
export const P0 = "\x03";
export const P1 = "\x04";

export function toSyntax(tag, canon) {
  let out = "";
  for (const piece of canon.split(/(\x01[A-Za-z]+\x02|\x03|\x04)/)) {
    if (piece === P0) out += "{0}";
    else if (piece === P1) out += "{1}";
    else if (piece.startsWith("\x01")) out += piece.slice(1, -1);
    else out += quoteLiteral(tag, piece);
  }
  return out;
}

function patternOf(tag, nm, opts) {
  const fmt = new Intl.DateTimeFormat(tag, { ...opts, timeZone: TZ });
  const hc = fmt.resolvedOptions().hourCycle;
  // `format` is what Luxon's toLocaleString prints. V8 writes a plain space
  // there where `formatToParts` has U+202F or U+2009, so literals are read
  // from the formatted string, at the position of their part.
  const formatted = fmt.format(SAMPLE);
  const SAMPLE_FIELDS = calFields(SAMPLE, calOf(tag), TZ);
  let at = 0;
  let out = "";
  for (const p of fmt.formatToParts(SAMPLE)) {
    const text = formatted.slice(at, at + p.value.length);
    at += p.value.length;
    switch (p.type) {
      case "literal":
        out += text;
        break;
      case "year": {
        const token = yearToken(p.value, SAMPLE_FIELDS.year, opts.year);
        if (!token) throw new Error(`${tag}: year ${p.value}`);
        out += tok(token);
        break;
      }
      case "era": {
        const token = eraToken(nm, p.value, SAMPLE_FIELDS.era, opts.era, tag, opts);
        if (!token) throw new Error(`${tag}: era ${p.value} is not in the era table`);
        out += tok(token);
        break;
      }
      case "month": {
        if (/^\d+$/.test(p.value)) {
          out += tok("M".repeat(digits(tag, p.value, "month")));
          break;
        }
        const w = opts.month;
        const i = SAMPLE_FIELDS.month - 1;
        if (nm.months.format[w][i] === p.value) out += tok(w === "long" ? "MMMM" : "MMM");
        else if (nm.months.standalone[w][i] === p.value) out += tok(w === "long" ? "LLLL" : "LLL");
        else throw new Error(`${tag}: month ${p.value} is in no name table`);
        break;
      }
      case "day":
        out += tok("d".repeat(digits(tag, p.value, "day")));
        break;
      case "weekday": {
        const w = opts.weekday;
        const i = SAMPLE_FIELDS.weekday;
        if (nm.weekdays.format[w][i] === p.value) out += tok(w === "long" ? "EEEE" : "EEE");
        else if (nm.weekdays.standalone[w][i] === p.value) out += tok(w === "long" ? "cccc" : "ccc");
        else throw new Error(`${tag}: weekday ${p.value} is in no name table`);
        break;
      }
      case "hour": {
        const len = digits(tag, p.value, "hour");
        if (hc === "h12") out += tok("h".repeat(len));
        else if (hc === "h23") out += tok("H".repeat(len));
        else throw new Error(`${tag}: hour cycle ${hc} has no token`);
        break;
      }
      case "minute":
        out += tok("m".repeat(digits(tag, p.value, "minute")));
        break;
      case "second":
        out += tok("s".repeat(digits(tag, p.value, "second")));
        break;
      case "dayPeriod":
        out += tok("a");
        break;
      case "timeZoneName":
        out += tok(opts.timeZoneName === "short" ? "ZZZZ" : "ZZZZZ");
        break;
      default:
        throw new Error(`${tag}: unexpected part ${p.type}`);
    }
  }
  if (at !== formatted.length) throw new Error(`${tag}: format and formatToParts disagree`);
  return out;
}

function replaceOnce(full, piece, placeholder) {
  const at = full.indexOf(piece);
  if (at < 0 || full.indexOf(piece, at + 1) >= 0) return null;
  return full.slice(0, at) + placeholder + full.slice(at + piece.length);
}

function patterns(tag, nm) {
  const c = {};
  const of = (opts) => patternOf(tag, nm, opts);
  c.date_short = of(DATE_SHORT);
  c.date_med = of(DATE_MED);
  c.date_med_with_weekday = of(DATE_MED_WITH_WEEKDAY);
  c.date_full = of(DATE_FULL);
  c.date_huge = of(DATE_HUGE);
  c.time_simple = of(TIME_SIMPLE);
  c.time_with_seconds = of(TIME_WITH_SECONDS);
  c.time_24_simple = of({ ...TIME_SIMPLE, ...H23 });
  c.time_24_with_seconds = of({ ...TIME_WITH_SECONDS, ...H23 });
  c.time_12_simple = of({ ...TIME_SIMPLE, hour12: true });
  c.time_12_with_seconds = of({ ...TIME_WITH_SECONDS, hour12: true });

  // Zone join and the time next to a zone name, from the times with a short
  // zone name. ICU writes the time differently there in many locales (en-GB:
  // `3:04:05 GMT-5` but `03:04:05`).
  const zoned = (opts) => {
    const full = of(opts);
    const m = /^(.*\x02)([^\x01\x02]*)\x01ZZZZ\x02$/.exec(full);
    if (!m) throw new Error(`${tag}: the zone name is not last in ${toSyntax(tag, full)}`);
    return { time: m[1], join: `${P0}${m[2]}${P1}` };
  };
  const z12 = zoned(PRESETS.TIME_WITH_SHORT_OFFSET);
  const z24 = zoned(PRESETS.TIME_24_WITH_SHORT_OFFSET);
  if (z12.join !== z24.join) throw new Error(`${tag}: two zone joins`);
  c.zone_join = z12.join;
  c.time_with_seconds_zoned = z12.time;
  c.time_24_with_seconds_zoned = z24.time;

  // Date and time joins.
  const need = (preset, date, time, zone) => {
    const full = of(PRESETS[preset]);
    const t = zone ? c.zone_join.replace(P0, time).replace(P1, tok(zone)) : time;
    if (full.indexOf(date) !== 0) {
      throw new Error(`${tag}: ${preset} ${toSyntax(tag, full)} does not start with ${toSyntax(tag, date)}`);
    }
    let j = replaceOnce(full, date, P1);
    j = j && replaceOnce(j, t, P0);
    if (j) return j;
    // The time or zone part is written differently inside this preset: take
    // the literal that follows the date part.
    const m = /^[^\x01]*/.exec(full.slice(date.length));
    return `${P1}${m[0]}${P0}`;
  };
  c.datetime_join_short = need("DATETIME_SHORT", c.date_short, c.time_simple);
  c.datetime_join_med = need("DATETIME_MED", c.date_med, c.time_simple);
  c.datetime_join_full = need("DATETIME_FULL", c.date_full, c.time_simple, "ZZZZ");
  c.datetime_join_huge = need("DATETIME_HUGE", c.date_huge, c.time_simple, "ZZZZZ");

  // Date part of DATETIME_MED_WITH_WEEKDAY: what is left when the medium
  // join and the time are taken away.
  const mww = of(PRESETS.DATETIME_MED_WITH_WEEKDAY);
  const tail = c.datetime_join_med.replace(P1, "").replace(P0, c.time_simple);
  if (!c.datetime_join_med.startsWith(P1) || !mww.endsWith(tail)) {
    throw new Error(`${tag}: DATETIME_MED_WITH_WEEKDAY ${toSyntax(tag, mww)} does not end with ${toSyntax(tag, tail)}`);
  }
  c.datetime_med_with_weekday = mww.slice(0, mww.length - tail.length);

  const p = Object.fromEntries(Object.entries(c).map(([k, v]) => [k, toSyntax(tag, v)]));
  p.range_separator = rangeSeparator(tag);
  return p;
}

// The text between the two dates of a formatted range. Luxon prints
// `formatRange`, which keeps ICU's thin spaces (U+2009).
function rangeSeparator(tag) {
  const fmt = new Intl.DateTimeFormat(tag, { ...DATE_SHORT, timeZone: "UTC" });
  const a = new Date(Date.UTC(2001, 1, 3));
  const b = new Date(Date.UTC(2004, 5, 6));
  const parts = fmt.formatRangeToParts(a, b);
  const lastOfStart = parts.findLastIndex((x) => x.source === "startRange" && x.type !== "literal");
  const firstOfEnd = parts.findIndex((x) => x.source === "endRange" && x.type !== "literal");
  if (lastOfStart < 0 || firstOfEnd <= lastOfStart + 1) throw new Error(`${tag}: unexpected range shape ${JSON.stringify(parts)}`);
  const between = parts.slice(lastOfStart + 1, firstOfEnd);
  if (between.some((x) => x.type !== "literal")) throw new Error(`${tag}: unexpected range shape ${JSON.stringify(parts)}`);
  const sep = between.map((x) => x.value).join("");
  if (parts.map((x) => x.value).join("") !== fmt.formatRange(a, b)) throw new Error(`${tag}: formatRange and its parts disagree`);
  return sep;
}

// --------------------------------------------------- tokenizer and render

/** Port of xtime's (and Luxon's) format-string tokenizer. */
export function tokenize(fmt) {
  let current = null;
  let full = "";
  let bracketed = false;
  const out = [];
  const ws = (t) => /^\s+$/.test(t);
  for (const c of fmt) {
    if (c === "'") {
      if (full.length > 0 || bracketed) {
        out.push({ literal: bracketed || ws(full), val: full === "" ? "'" : full });
      }
      current = null;
      full = "";
      bracketed = !bracketed;
    } else if (bracketed || c === current) {
      full += c;
    } else {
      if (full.length > 0) out.push({ literal: ws(full), val: full });
      full = c;
      current = c;
    }
  }
  if (full.length > 0) out.push({ literal: bracketed || ws(full), val: full });
  return out;
}

/** Formats a pattern with the extracted names, the way `to_format` will. */
export function render(data, pattern, date, zoneName) {
  const f = calFields(date, calOf(data.tag), TZ);
  const wd = f.weekday;
  const pad = (v, len) => String(v).padStart(len, "0");
  const h12 = f.hour % 12 === 0 ? 12 : f.hour % 12;
  const nm = data.names;
  const table = {
    y: f.year,
    yy: pad(f.year % 100, 2),
    M: f.month,
    MM: pad(f.month, 2),
    MMM: nm.months.format.short[f.month - 1],
    MMMM: nm.months.format.long[f.month - 1],
    LLL: nm.months.standalone.short[f.month - 1],
    LLLL: nm.months.standalone.long[f.month - 1],
    d: f.day,
    dd: pad(f.day, 2),
    EEE: nm.weekdays.format.short[wd],
    EEEE: nm.weekdays.format.long[wd],
    ccc: nm.weekdays.standalone.short[wd],
    cccc: nm.weekdays.standalone.long[wd],
    G: nm.eras[0][f.era],
    GG: nm.eras[1][f.era],
    GGGGG: nm.eras[2][f.era],
    h: h12,
    hh: pad(h12, 2),
    H: f.hour,
    HH: pad(f.hour, 2),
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

export const CHECK_DATES = [
  SAMPLE,
  new Date(Date.UTC(1983, 9, 14, 17, 30, 23)),
  new Date(Date.UTC(2014, 7, 6, 17, 7, 4)),
  new Date(Date.UTC(2020, 11, 27, 5, 0, 9)),
  new Date(Date.UTC(1999, 4, 30, 16, 59, 0)),
  new Date(Date.UTC(2024, 1, 29, 23, 15, 45)),
  new Date(Date.UTC(2031, 2, 2, 12, 0, 0)),
  new Date(Date.UTC(2022, 5, 15, 4, 20, 30)),
  new Date(Date.UTC(2023, 8, 9, 21, 5, 5)),
  new Date(Date.UTC(2025, 10, 1, 10, 10, 10)),
  new Date(Date.UTC(2026, 3, 22, 0, 45, 59)),
  new Date(Date.UTC(2027, 6, 4, 19, 1, 1)),
];

/**
 * Compares every preset, composed from the stored patterns, with what Intl
 * prints for a dozen dates. Returns the presets that differ.
 */
export function verifyPatterns(data) {
  const bad = [];
  for (const [preset, opts] of Object.entries(PRESETS)) {
    const pattern = compose(data.patterns, preset);
    const fmt = new Intl.DateTimeFormat(data.tag, { ...opts, timeZone: TZ });
    for (const date of CHECK_DATES) {
      const zone = fmt.formatToParts(date).find((x) => x.type === "timeZoneName")?.value ?? "";
      const want = fmt.format(date);
      const got = render(data, pattern, date, zone);
      if (got !== want) {
        bad.push({ preset, pattern, want, got });
        break;
      }
    }
  }
  return bad;
}

// -------------------------------------------------------------- plurals

export const PLURAL_MODELS = {
  OneOther: (x) => (x === 1 ? "one" : "other"),
  OneIsOne: (x) => (x === 1 ? "one" : "other"),
  ZeroOneIsOne: (x) => (x >= 0 && x < 2 ? "one" : "other"),
  Slavic: (x) => {
    if (!Number.isInteger(x)) return "other";
    const i10 = x % 10;
    const i100 = x % 100;
    if (i10 === 1 && i100 !== 11) return "one";
    if (i10 >= 2 && i10 <= 4 && !(i100 >= 12 && i100 <= 14)) return "few";
    return "many";
  },
  NoPlural: () => "other",
};

/** Sample numbers the Rust tests check the plural rules with. */
export const PLURAL_CHECK_VALUES = [
  0, 0.5, 1, 1.5, 2, 2.5, 3, 4, 5, 10, 11, 12, 14, 15, 20, 21, 22, 25, 100, 101, 102, 111, 112, 121, 1000, 1001,
];

function checkPlural(loc) {
  const rules = new Intl.PluralRules(loc.tag);
  const model = PLURAL_MODELS[loc.plural];
  const values = [];
  for (let i = 0; i <= 300; i++) values.push(i);
  values.push(0.5, 1.5, 2.5, 10.1, 21.3, 1000, 1001, 1002, 1005, 1011, 1111, 12345);
  for (const v of values) {
    const want = rules.select(v);
    const got = model(v);
    if (want !== got) throw new Error(`${loc.tag}: plural(${v}) is ${want}, the ${loc.plural} model says ${got}`);
  }
  // A 1 written with fraction digits (`1.0`): singular only where the rule
  // looks at the value and not at how it is written.
  const written = new Intl.PluralRules(loc.tag, { minimumFractionDigits: 1 }).select(1);
  const singular = loc.plural === "OneIsOne" || loc.plural === "ZeroOneIsOne";
  if ((written === "one") !== singular) throw new Error(`${loc.tag}: plural("1.0") is ${written}, not what ${loc.plural} says`);
  // CLDR gives fr, es, it and pt a "many" category for whole millions. The
  // patterns of that category must equal "other" for the model to be right;
  // pluralForms() checks that.
  return rules.select(1000000) === "many" && model(1000000) !== "many";
}

function pluralSamples(loc) {
  const rules = new Intl.PluralRules(loc.tag);
  const out = {};
  for (const v of [1, 2, 3, 5, 0, 10, 11, 21, 100, 1.5, 0.5, 1000000]) {
    const cat = rules.select(v);
    if (!(cat in out)) out[cat] = v;
  }
  for (const cat of rules.resolvedOptions().pluralCategories) {
    if (!(cat in out)) throw new Error(`${loc.tag}: no sample number for plural category ${cat}`);
  }
  return out;
}

// One pattern per plural category; categories equal to "other" are dropped.
function pluralForms(loc, patternFor) {
  const samples = pluralSamples(loc);
  const forms = { other: patternFor(samples.other) };
  for (const [cat, v] of Object.entries(samples)) {
    if (cat === "other") continue;
    const pattern = patternFor(v);
    if (pattern === forms.other) continue;
    if (cat === "many" && loc.plural !== "Slavic") {
      throw new Error(`${loc.tag}: the "many" pattern ${pattern} differs from "other"; the plural model cannot pick it`);
    }
    forms[cat] = pattern;
  }
  return forms;
}

function numberPattern(tag, parts, isNumber) {
  let out = "";
  let inNumber = false;
  let count = 0;
  for (const p of parts) {
    if (isNumber(p)) {
      if (!inNumber) {
        out += "{0}";
        count += 1;
      }
      inNumber = true;
    } else {
      if (/[{}]/.test(p.value)) throw new Error(`${tag}: brace in ${JSON.stringify(p.value)}`);
      out += p.value;
      inNumber = false;
    }
  }
  if (count !== 1) throw new Error(`${tag}: ${count} numbers in ${JSON.stringify(parts)}`);
  return out;
}

// -------------------------------------------------------- relative time

export const REL_UNITS = ["year", "quarter", "month", "week", "day", "hour", "minute", "second"];

function relative(loc) {
  const data = { future: [], past: [], auto: [] };
  for (const unit of REL_UNITS) {
    const fut = [];
    const past = [];
    for (const style of WIDTHS) {
      const rtf = new Intl.RelativeTimeFormat(loc.tag, { style, numeric: "always" });
      const pat = (v) => numberPattern(loc.tag, rtf.formatToParts(v, unit), (p) => p.unit !== undefined);
      fut.push(pluralForms(loc, (v) => pat(v)));
      past.push(pluralForms(loc, (v) => pat(-v)));
    }
    data.future.push(fut);
    data.past.push(past);
  }
  for (const unit of REL_UNITS.slice(0, 5)) {
    const perStyle = [];
    for (const style of WIDTHS) {
      const rtf = new Intl.RelativeTimeFormat(loc.tag, { style, numeric: "auto" });
      perStyle.push(
        [-1, 0, 1].map((v) => {
          const parts = rtf.formatToParts(v, unit);
          return parts.some((p) => p.unit !== undefined) ? null : parts.map((p) => p.value).join("");
        }),
      );
    }
    data.auto.push(perStyle);
  }
  return data;
}

// Luxon formats English relative times itself (R 3.11, `formatRelativeTime`)
// and never asks Intl; en-US reproduces that text.
function luxonEnglishRelative() {
  const units = {
    year: ["year", "years", "yr.", "yr."],
    quarter: ["quarter", "quarters", "qtr.", "qtr."],
    month: ["month", "months", "mo.", "mo."],
    week: ["week", "weeks", "wk.", "wk."],
    day: ["day", "days", "day", "days"],
    hour: ["hour", "hours", "hr.", "hr."],
    minute: ["minute", "minutes", "min.", "min."],
    second: ["second", "seconds", "sec.", "sec."],
  };
  const forms = (one, other, wrap) => (one === other ? { other: wrap(other) } : { one: wrap(one), other: wrap(other) });
  const data = { future: [], past: [], auto: [] };
  for (const unit of REL_UNITS) {
    const [one, other, narrowOne, narrowOther] = units[unit];
    const row = (wrap) => [forms(one, other, wrap), forms(narrowOne, narrowOther, wrap), forms(narrowOne, narrowOther, wrap)];
    data.future.push(row((u) => `in {0} ${u}`));
    data.past.push(row((u) => `{0} ${u} ago`));
  }
  for (const unit of REL_UNITS.slice(0, 5)) {
    const words = unit === "day" ? ["yesterday", "today", "tomorrow"] : [`last ${unit}`, `this ${unit}`, `next ${unit}`];
    data.auto.push([words, words, words]);
  }
  return data;
}

// ------------------------------------------------------- units and lists

// Unit::ALL order; Intl has no "quarter" unit and to_human never prints one.
const HUMAN_UNITS = ["year", null, "month", "week", "day", "hour", "minute", "second", "millisecond"];
const ENGLISH_QUARTERS = [
  { one: "{0} quarter", other: "{0} quarters" },
  { one: "{0} qtr", other: "{0} qtrs" },
  { other: "{0}q" },
];

function units(loc) {
  return HUMAN_UNITS.map((unit) =>
    WIDTHS.map((unitDisplay, i) => {
      if (unit === null) return loc.tag.startsWith("en") ? ENGLISH_QUARTERS[i] : { other: "{0}" };
      const nf = new Intl.NumberFormat(loc.tag, { style: "unit", unit, unitDisplay });
      return pluralForms(loc, (v) =>
        numberPattern(loc.tag, nf.formatToParts(v), (p) => ["integer", "group", "decimal", "fraction"].includes(p.type)),
      );
    }),
  );
}

function lists(tag, type) {
  return WIDTHS.map((style) => {
    const lf = new Intl.ListFormat(tag, { type, style });
    const shape = (items) => {
      const parts = lf.formatToParts(items);
      // The text between two elements; none at all in a Japanese narrow
      // unit list (`AB`).
      const between = [];
      let seen = 0;
      for (const p of parts) {
        if (p.type === "element") {
          if (p.value !== items[seen]) throw new Error(`${tag}: list shape ${JSON.stringify(parts)}`);
          seen += 1;
          if (seen < items.length) between.push("");
        } else if (seen === 0 || seen === items.length || /[{}]/.test(p.value)) {
          throw new Error(`${tag}: list shape ${JSON.stringify(parts)}`);
        } else {
          between[seen - 1] += p.value;
        }
      }
      if (seen !== items.length) throw new Error(`${tag}: list shape ${JSON.stringify(parts)}`);
      return between.map((text) => `{0}${text}{1}`);
    };
    const [pair] = shape(["A", "B"]);
    const [start, middle, end] = shape(["A", "B", "C", "D"]);
    return { pair, start, middle, end };
  });
}

// --------------------------------------------------------------- numbers

function numbers(tag) {
  const nf = new Intl.NumberFormat(tag);
  if (nf.resolvedOptions().numberingSystem !== "latn") throw new Error(`${tag}: numbering system is not latn`);
  const big = nf.formatToParts(12345.5);
  const group = big.find((p) => p.type === "group")?.value;
  const decimal = big.find((p) => p.type === "decimal")?.value;
  if (!group || !decimal || Array.from(decimal).length !== 1) throw new Error(`${tag}: separators`);
  const small = nf.formatToParts(1234.5).some((p) => p.type === "group");
  return { decimal, group, minGrouping: small ? 1 : 2 };
}

export function weekInfo(tag) {
  const loc = new Intl.Locale(tag);
  const info = typeof loc.getWeekInfo === "function" ? loc.getWeekInfo() : loc.weekInfo;
  if (!info) throw new Error("this Node has no Intl.Locale week information");
  return { firstDay: info.firstDay, minimalDays: info.minimalDays, weekend: [...info.weekend].sort() };
}

// ------------------------------------------------------------------ all

export function extract(loc) {
  const tag = loc.tag;
  const manyIgnored = checkPlural(loc);
  const nm = names(tag);
  const hc = new Intl.DateTimeFormat(tag, { hour: n }).resolvedOptions().hourCycle;
  if (hc !== "h12" && hc !== "h23") throw new Error(`${tag}: hour cycle ${hc}`);
  const data = {
    tag,
    ident: loc.ident,
    plural: loc.plural,
    names: nm,
    week: weekInfo(tag),
    hourCycle: hc === "h12" ? "H12" : "H23",
    numbers: numbers(tag),
    patterns: patterns(tag, nm),
    relative: tag === "en-US" ? luxonEnglishRelative() : relative(loc),
    units: units(loc),
    lists: lists(tag, "conjunction"),
    listsOr: lists(tag, "disjunction"),
    listsUnit: lists(tag, "unit"),
  };
  if (manyIgnored) note(tag, 'the CLDR "many" category (whole millions) has the patterns of "other" and is not modelled');
  data.deviations = verifyPatterns(data);
  for (const d of data.deviations) {
    note(tag, `${d.preset}: Intl prints ${JSON.stringify(d.want)}, the stored patterns give ${JSON.stringify(d.got)}`);
  }
  return data;
}

/**
 * The names and patterns of a locale in another calendar: the same shape as
 * `extract` gives, with the calendar's month and era names, for the tag
 * `<locale>-u-ca-<calendar>`.
 */
export function extractCalendar(loc, cal, quiet = false) {
  const tag = `${loc.tag}-u-ca-${cal}`;
  const nm = names(tag);
  const data = { tag, cal, ident: loc.ident, names: nm, patterns: patterns(tag, nm) };
  if (quiet) return data;
  data.deviations = verifyPatterns(data);
  for (const d of data.deviations) {
    note(tag, `${d.preset}: Intl prints ${JSON.stringify(d.want)}, the stored patterns give ${JSON.stringify(d.got)}`);
  }
  return data;
}
