// Generator of tests/release372_vectors/vectors.tsv.
//
// Development-time tool; nothing in `cargo build` or `cargo test` runs it.
//
//   git clone --depth 1 --branch 3.7.2 https://github.com/moment/luxon.git /path/to/luxon
//   TZ=America/New_York node tests/release372_vectors/gen.mjs /path/to/luxon \
//       > tests/release372_vectors/vectors.tsv
//
// The argument is a checkout of the PUBLISHED Luxon 3.7.2 release: tag
// `3.7.2`, commit 4262a38 (the pin below is checked against `git rev-parse`).
// Every line is one call made on that build and what it returned;
// tests/release372.rs replays the call with xtime under
// `LuxonReference::Release372` and requires the same answer, floats bit for
// bit (the sign of zero included).
//
// Produced with Node 22 (ICU 78, tzdata 2026e), TZ=America/New_York, the
// clock pinned to 2020-07-15T12:34:56.789Z, default zone America/New_York.
//
// Line format: fields separated by tabs, the first is the operation.
//   - a number is printed with `String(n)`, and negative zero as `-0`;
//   - duration values are nine comma-separated slots (years, quarters,
//     months, weeks, days, hours, minutes, seconds, milliseconds), `_` for
//     a unit that is not set;
//   - a set of units is the comma-separated list of slot indexes;
//   - text that may hold tabs or non-ASCII characters is JSON-encoded.

import { execFileSync } from "node:child_process";
import path from "node:path";

const PINNED_COMMIT = "4262a38";
const dir = path.resolve(process.argv[2] || "");
const head = execFileSync("git", ["-C", dir, "rev-parse", "HEAD"]).toString().trim();
if (!head.startsWith(PINNED_COMMIT)) {
  console.error(`gen.mjs: ${dir} is at ${head}, expected commit ${PINNED_COMMIT} (tag 3.7.2)`);
  process.exit(1);
}
if (process.env.TZ !== "America/New_York") {
  console.error("gen.mjs: run with TZ=America/New_York");
  process.exit(1);
}

const { DateTime, Duration, Interval, Settings, IANAZone } = await import(
  path.join(dir, "src/luxon.js")
);
Settings.now = () => Date.UTC(2020, 6, 15, 12, 34, 56, 789);
Settings.defaultZone = "America/New_York";
Settings.defaultLocale = "en-US";

// ------------------------------------------------------------- helpers

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const rnd = mulberry32(0x372_2026);
const int = (lo, hi) => lo + Math.floor(rnd() * (hi - lo + 1));
const pick = (list) => list[int(0, list.length - 1)];
const chance = (p) => rnd() < p;

const UNITS = [
  "years",
  "quarters",
  "months",
  "weeks",
  "days",
  "hours",
  "minutes",
  "seconds",
  "milliseconds",
];
const UNIT_NAMES = ["year", "quarter", "month", "week", "day", "hour", "minute", "second", "millisecond"];
const ZONES = [
  "utc",
  "America/New_York",
  "Europe/London",
  "Asia/Tokyo",
  "Australia/Lord_Howe",
  "Asia/Kolkata",
  "America/Sao_Paulo",
  "UTC+5:30",
  "UTC-3",
];

const num = (n) => (Object.is(n, -0) ? "-0" : String(n));
const lines = [];
const counts = {};
function emit(op, ...fields) {
  const line = [op, ...fields].join("\t");
  if (/[\n\r]/.test(line)) throw new Error(`line break in ${op}`);
  lines.push(line);
  counts[op] = (counts[op] || 0) + 1;
}

function slots(values) {
  return UNITS.map((u) => (values[u] === undefined ? "_" : num(values[u]))).join(",");
}
const finite = (values) => Object.values(values).every((v) => Number.isFinite(v));

/// A random amount for one unit.
function amount() {
  const kind = int(0, 9);
  let v;
  if (kind <= 2) v = int(0, 70);
  else if (kind === 3) v = int(0, 5000);
  else if (kind === 4) v = int(0, 2_000_000);
  else if (kind === 5) v = int(0, 400) / 2;
  else if (kind === 6) v = int(0, 4000) / 4;
  else if (kind === 7) v = int(0, 100000) / 1000;
  else if (kind === 8) v = rnd() * 1000;
  else v = int(0, 12) / 10;
  return v;
}

/// A random duration object, keys in the canonical order. `mix`: how the
/// signs are chosen.
function randomValues() {
  const mode = int(0, 5); // 0-2 positive, 3 negative, 4-5 mixed
  const values = {};
  const density = pick([0.15, 0.3, 0.5, 0.8]);
  for (const u of UNITS) {
    if (u === "quarters" ? chance(density / 3) : chance(density)) {
      let v = amount();
      if (mode === 3 || (mode >= 4 && chance(0.5))) v = -v;
      values[u] = v;
    }
  }
  if (Object.keys(values).length === 0) {
    values[pick(UNITS)] = (chance(0.3) ? -1 : 1) * amount();
  }
  return values;
}

function randomUnits(allowQuarters = true) {
  const n = pick([1, 1, 2, 2, 3, 3, 4, 5, 8]);
  const set = new Set();
  while (set.size < n) {
    const i = int(0, 8);
    if (i === 1 && !(allowQuarters && chance(0.3))) continue;
    set.add(i);
  }
  return [...set].sort((a, b) => a - b);
}

const accuracy = () => (chance(0.35) ? "longterm" : "casual");
const dur = (values, acc) => Duration.fromObject(values, { conversionAccuracy: acc });

// ------------------------------------------------- Duration (D7 to D11)

for (let i = 0; i < 3200; i++) {
  const values = randomValues();
  const acc = accuracy();
  const units = randomUnits();
  const out = dur(values, acc).shiftTo(...units.map((u) => UNITS[u])).toObject();
  if (finite(out)) emit("shift", acc, slots(values), units.join(","), slots(out));
}
for (let i = 0; i < 200; i++) {
  const values = randomValues();
  const acc = accuracy();
  emit("shift", acc, slots(values), "", slots(dur(values, acc).shiftTo().toObject()));
}
for (let i = 0; i < 2200; i++) {
  const values = randomValues();
  const acc = accuracy();
  const out = dur(values, acc).normalize().toObject();
  if (finite(out)) emit("normalize", acc, slots(values), slots(out));
}
for (let i = 0; i < 1600; i++) {
  const values = randomValues();
  const acc = accuracy();
  const out = dur(values, acc).rescale().toObject();
  if (finite(out)) emit("rescale", acc, slots(values), slots(out));
}
for (let i = 0; i < 1600; i++) {
  const values = randomValues();
  const acc = accuracy();
  const out = dur(values, acc).shiftToAll().toObject();
  if (finite(out)) emit("shiftall", acc, slots(values), slots(out));
}
for (let i = 0; i < 2600; i++) {
  const values = randomValues();
  const acc = accuracy();
  const unit = int(0, 8);
  const out = dur(values, acc).as(UNITS[unit]);
  if (Number.isFinite(out)) emit("as", acc, slots(values), String(unit), num(out));
}

// ------------------------------------- Duration#toFormat (D7, D8, D13)

const DURATION_FORMATS = [
  "h:mm:ss",
  "y M d",
  "m:ss",
  "m:ss.SSS",
  "d hh mm",
  "w d h",
  "yy MM dd hh mm ss SSS",
  "s",
  "S",
  "hh:mm",
  "M 'months and' d 'days'",
  "y w",
  "d",
  "h m s S",
  "'none'",
];
for (let i = 0; i < 1600; i++) {
  const values = randomValues();
  const acc = accuracy();
  const fmt = pick(DURATION_FORMATS);
  const signMode = pick(["negative", "negative", "all", "negativeLargestOnly", "negativeLargestOnly"]);
  const floor = !chance(0.2);
  const d = dur(values, acc);
  let text;
  try {
    text = d.toFormat(fmt, { signMode, floor });
  } catch {
    continue;
  }
  if (/NaN|∞/.test(text)) continue;
  emit("dfmt", acc, slots(values), JSON.stringify(fmt), signMode, floor ? "1" : "0", JSON.stringify(text));
}
// The audit's case and its neighbours: a zero largest unit.
for (const seconds of [-30, -59, -0.5, -1, 30, 0, -60, -61, -3599, -3600]) {
  for (const fmt of ["m:ss", "h:mm:ss", "h:mm", "d h"]) {
    for (const signMode of ["negative", "all", "negativeLargestOnly"]) {
      const values = { seconds };
      const text = dur(values, "casual").toFormat(fmt, { signMode });
      emit("dfmt", "casual", slots(values), JSON.stringify(fmt), signMode, "1", JSON.stringify(text));
    }
  }
}

// ----------------------------------- DateTime#diff, plus (D7, D11)

const T0 = Date.UTC(1975, 0, 1);
const T1 = Date.UTC(2037, 0, 1);
function instant() {
  const kind = int(0, 3);
  let ms = T0 + Math.floor(rnd() * (T1 - T0));
  if (kind === 0) ms -= ms % 86_400_000;
  else if (kind === 1) ms -= ms % 60_000;
  else if (kind === 2) ms -= ms % 1000;
  return ms;
}
const at = (ms, zone) => DateTime.fromMillis(ms, { zone });

for (let i = 0; i < 3200; i++) {
  const a = instant();
  const b = chance(0.3) ? a + int(-400_000_000, 400_000_000) : instant();
  const za = pick(ZONES);
  const zb = chance(0.7) ? za : pick(ZONES);
  const units = randomUnits();
  const d = at(a, za).diff(at(b, zb), units.map((u) => UNITS[u]));
  if (!d.isValid) continue;
  const out = d.toObject();
  if (finite(out)) emit("diff", String(a), za, String(b), zb, units.join(","), slots(out));
}

for (let i = 0; i < 2200; i++) {
  const ms = instant();
  const zone = pick(ZONES);
  const values = {};
  const density = pick([0.2, 0.4, 0.7]);
  for (const u of UNITS) {
    if (chance(density)) {
      const k = int(0, 4);
      let v = k === 0 ? int(0, 30) : k === 1 ? int(0, 600) / 4 : k === 2 ? int(0, 30000) / 1000 : k === 3 ? rnd() * 50 : int(0, 20) / 10;
      if (chance(0.4)) v = -v;
      values[u] = v;
    }
  }
  if (Object.keys(values).length === 0) values.hours = 1.1;
  const sign = chance(0.25) ? "minus" : "plus";
  const result = at(ms, zone)[sign](values);
  if (!result.isValid) continue;
  emit(sign, String(ms), zone, slots(values), result.toISO(), num(Math.trunc(result.toMillis())));
}

// ---------------------- Interval#toDuration, count, hasSame (D6, D7)

for (let i = 0; i < 1200; i++) {
  const a = instant();
  const b = a + Math.floor(rnd() * pick([86_400_000, 40 * 86_400_000, 3 * 365 * 86_400_000]));
  const zone = pick(ZONES);
  const iv = Interval.fromDateTimes(at(a, zone), at(b, zone));
  const units = randomUnits();
  const out = iv.toDuration(units.map((u) => UNITS[u])).toObject();
  if (finite(out)) emit("ivdur", String(a), String(b), zone, units.join(","), slots(out));
  const unit = int(0, 8);
  emit("ivcount", String(a), String(b), zone, String(unit), String(iv.count(UNITS[unit])));
}
for (let i = 0; i < 1200; i++) {
  const a = instant();
  const empty = chance(0.6);
  const b = empty ? a : a + int(1, pick([1000, 3_600_000, 86_400_000, 40 * 86_400_000]));
  const za = pick(ZONES);
  const zb = pick(ZONES);
  const unit = int(0, 8);
  const iv = Interval.fromDateTimes(at(a, za), at(b, zb));
  emit("hassame", String(a), String(b), za, zb, String(unit), String(iv.hasSame(UNIT_NAMES[unit])));
}

// --------------------------------------- basic-format ISO offsets (D2)

for (let i = 0; i < 1200; i++) {
  const ms = instant();
  const zone = pick(ZONES);
  const opts = {
    format: chance(0.8) ? "basic" : "extended",
    suppressSeconds: chance(0.3),
    suppressMilliseconds: chance(0.3),
    includeOffset: !chance(0.15),
    extendedZone: chance(0.2),
  };
  const dt = at(ms, zone);
  const later = at(ms + int(0, 90_000_000), chance(0.7) ? zone : pick(ZONES));
  // xtime names a fixed offset with minutes `+05:30` in the bracket,
  // Luxon `Etc/GMT-5:30` (a documented difference under both references).
  if (zone === "UTC+5:30" || later.zoneName === "UTC+5:30") opts.extendedZone = false;
  const bits = [
    opts.format === "basic" ? "b" : "e",
    opts.suppressSeconds ? "1" : "0",
    opts.suppressMilliseconds ? "1" : "0",
    opts.includeOffset ? "1" : "0",
    opts.extendedZone ? "1" : "0",
  ].join("");
  const iv = Interval.fromDateTimes(dt, later);
  emit(
    "iso",
    String(ms),
    zone,
    bits,
    dt.toISO(opts),
    dt.toISOTime(opts),
    String(later.toMillis()),
    later.zoneName === "UTC" ? "utc" : later.zoneName,
    iv.toISO(opts),
    iv.toISOTime(opts)
  );
}

// ----------------------------------------------- Interval.fromISO (D5)
//
// Zone names in brackets have no `/` here: Luxon splits the text at the
// first `/` wherever it is, xtime does not split inside brackets (a
// documented difference under both references).

const showInterval = (iv) => (iv.isValid ? iv.toISO() : `INVALID(${iv.invalidReason})`);
const STARTS = [
  "2007-11-13T09:00",
  "2007-11-13T09:00+05:00",
  "2007-11-13T09:00Z",
  "2007-11-13T09:00:10.250-08:00",
  "2007-11-13",
  "2007-11",
  "2007",
  "2009-W01-1",
  "2009-W01-1T10:30",
  "2009-001",
  "2025-132T09",
  "1988-04-15T09",
  "2017-01-31T00:00",
  "2021-06-30T23:59:59.999",
  "20071113T0900",
  "2007-11-13T09:00[Japan]",
  "2007-11-13T09:00+09:00[Japan]",
  "09:00",
  "T09:00",
  "P1D",
  "PT5H",
  "P1Y2M10DT2H30M",
  "garbage",
];
const ENDS = [
  "2007-11-15T12:00",
  "2007-11-15T12:00+02:00",
  "2007-11-15T12:00Z",
  "2030-01-01",
  "2030-06",
  "2031",
  "2030-W05-2",
  "2030-100",
  "12:00",
  "T12",
  "15:30",
  "15:30-07:00",
  "23:59:59.999",
  "11-15",
  "11-15T12:00",
  "15",
  "15T12:00",
  "02",
  "0",
  "8",
  "7",
  "W01-7",
  "W21-3T15:30",
  "100",
  "135T15:30",
  "03-14",
  "2030-01-01T00:00[UTC]",
  "2030-01-01T00:00+09:00[Japan]",
  "P1D",
  "PT36H",
  "P2W",
  "1999-01-01",
  "garbage",
];
const INTERVAL_OPTS = [
  [undefined, false],
  ["utc", false],
  ["utc", true],
  ["Asia/Tokyo", true],
  ["UTC-6", false],
];
for (const s of STARTS) {
  for (const e of ENDS) {
    for (const [zone, setZone] of INTERVAL_OPTS) {
      const text = `${s}/${e}`;
      const opts = {};
      if (zone) opts.zone = zone;
      if (setZone) opts.setZone = true;
      emit("iviso", JSON.stringify(text), zone || "-", setZone ? "1" : "0", showInterval(Interval.fromISO(text, opts)));
    }
  }
}

// --------------------------------- reconfigure with week settings (D3)

const WEEK_LOCALES = ["en-US", "en-GB", "de", "fr"];
for (let i = 0; i < 700; i++) {
  const ms = instant();
  const locale = pick(WEEK_LOCALES);
  const ws = () => {
    const weekend = chance(0.5) ? [6, 7] : [int(1, 7), int(1, 7)];
    return { firstDay: int(1, 7), minimalDays: int(1, 7), weekend: [...new Set(weekend)] };
  };
  const created = chance(0.3) ? ws() : null;
  const given = ws();
  let dt = DateTime.fromMillis(ms, { zone: "utc", locale, ...(created ? { weekSettings: created } : {}) });
  dt = dt.reconfigure({ weekSettings: given });
  const show = (w) => (w ? `${w.firstDay},${w.minimalDays},${w.weekend.join("+")}` : "-");
  emit(
    "reconf",
    String(ms),
    locale,
    show(created),
    show(given),
    dt.startOf("week", { useLocaleWeeks: true }).toISODate(),
    String(dt.localWeekNumber),
    String(dt.localWeekday),
    String(dt.localWeekYear),
    String(dt.isWeekend)
  );
}

// -------------------------------- fromFormat: 12-hour values (D15)

const showDt = (dt) => (dt.isValid ? dt.toISO() : `INVALID(${dt.invalidReason})`);
for (const fmt of ["h a", "hh a", "h:mm a", "hh:mm:ss a", "a h", "yyyy-MM-dd h a", "h", "hh:mm"]) {
  for (let hour = 0; hour <= 26; hour++) {
    for (const meridiem of ["AM", "PM", "am", "pm"]) {
      const two = String(hour).padStart(2, "0");
      const h = fmt.includes("hh") ? two : String(hour);
      let text = fmt
        .replace("yyyy-MM-dd", "2019-03-04")
        .replace("hh", h)
        .replace(/\bh\b/, h)
        .replace("mm", "07")
        .replace("ss", "09");
      text = text.replace(/\ba\b/, meridiem);
      if (!fmt.includes("a") && meridiem !== "AM") continue;
      emit("ff", JSON.stringify(text), JSON.stringify(fmt), "en-US", showDt(DateTime.fromFormat(text, fmt, { zone: "utc" })));
    }
  }
}

// ----------------------- fromFormat: white space inside names (D16)

const SPACES = [" ", " ", "\t", " ", " ", "  ", "　", ""];
const NAME_CASES = [
  ["en-US", "GG yyyy", (sp) => `Anno${sp}Domini 2014`],
  ["en-US", "GG yyyy", (sp) => `Before${sp}Christ 44`],
  ["en-US", "yyyy GG", (sp) => `2014 anno${sp}domini`],
  ["es", "h:mm a", (sp) => `1:07 p.${sp}m.`],
  ["es", "h:mm a", (sp) => `1:07 a.${sp}m.`],
  ["es", "h:mm a", (sp) => `1:07 p${sp}m`],
  ["es", "a h", (sp) => `P.${sp}M. 3`],
  ["fr", "GG yyyy", (sp) => `après${sp}Jésus-Christ 2014`],
  ["fr", "GG yyyy", (sp) => `avant${sp}Jésus-Christ 44`],
  ["pt-BR", "GG yyyy", (sp) => `depois${sp}de${sp}Cristo 2014`],
  ["ru", "d MMMM yyyy", (sp) => `6${sp}августа 2014`],
  ["de", "GG yyyy", (sp) => `n.${sp}Chr. 2014`],
  ["en-US", "h:mm a", (sp) => `1:07${sp}PM`],
];
for (const [locale, fmt, make] of NAME_CASES) {
  for (const sp of SPACES) {
    const text = make(sp);
    emit("ff", JSON.stringify(text), JSON.stringify(fmt), locale, showDt(DateTime.fromFormat(text, fmt, { zone: "utc", locale })));
  }
}

// --------------------------------------------- RFC 2822 zones (D17)

for (const zone of ["UT", "GMT", "EST", "EDT", "CST", "CDT", "MST", "MDT", "PST", "PDT", "Z", "z", "+0000", "-0530", "UTC", "ut", "U"]) {
  for (const head of ["Tue, 01 Nov 2016 13:23:12", "01 Nov 2016 13:23:12", "1 Nov 16 13:23", "Wed, 01 Nov 2016 13:23:12"]) {
    const text = `${head} ${zone}`;
    const dt = DateTime.fromRFC2822(text, { zone: "utc" });
    // The release reports `UT` as invalid with a reason that is an
    // accident of its internals; only the validity is recorded.
    emit("rfc", JSON.stringify(text), dt.isValid ? dt.toISO() : "INVALID");
  }
}

// ------------------------------------------- IANA zone names (D18)

const ZONE_NAMES = [
  "America/New_York",
  "america/new_york",
  "AMERICA/NEW_YORK",
  "America/new_york",
  "Europe/Paris",
  "europe/paris",
  "EUROPE/Paris",
  "Asia/Kolkata",
  "asia/kolkata",
  "Asia/Tokyo",
  "ASIA/TOKYO",
  "Australia/Lord_Howe",
  "australia/lord_howe",
  "America/Argentina/Buenos_Aires",
  "america/argentina/buenos_aires",
  "Etc/UTC",
  "etc/utc",
  "Europe/London",
  "europe/London",
];
const base = DateTime.fromMillis(Date.UTC(2020, 0, 15, 12), { zone: "utc" });
for (const name of ZONE_NAMES) {
  const zone = IANAZone.create(name);
  const dt = base.setZone(name);
  emit(
    "zone",
    name,
    zone.name,
    String(zone.isValid),
    dt.zoneName,
    dt.toISO({ extendedZone: true }),
    dt.toFormat("z"),
    DateTime.fromISO(`2020-01-15T12:00[${name}]`, { setZone: true }).zoneName,
    DateTime.fromFormat(`2020 ${name}`, "yyyy z", { setZone: true }).zoneName
  );
}
for (const a of ZONE_NAMES) {
  for (const b of ZONE_NAMES) {
    emit(
      "zoneeq",
      a,
      b,
      String(IANAZone.create(a).equals(IANAZone.create(b))),
      String(base.setZone(a).equals(base.setZone(b)))
    );
  }
}

// --------------------------------------------------------------- output

process.stdout.write(
  `# Luxon 3.7.2 (tag commit ${head.slice(0, 7)}) answers, generated by tests/release372_vectors/gen.mjs; do not edit.\n`
);
process.stdout.write(
  `# ${Object.entries(counts)
    .map(([k, v]) => `${k}=${v}`)
    .join(" ")} total=${lines.length}\n`
);
process.stdout.write(lines.join("\n") + "\n");
