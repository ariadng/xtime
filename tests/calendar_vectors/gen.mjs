#!/usr/bin/env node
// Conversion vectors for the Islamic calendars, produced by
// `Intl.DateTimeFormat` of the running Node (ICU), which is what Luxon
// prints for `outputCalendar: "islamic…"`. Development-time only; nothing
// in `cargo build` or `cargo test` runs it. The checked-in vectors were
// made with Node 22.23.5 (ICU 78.3, CLDR 48.0).
//
//   node tests/calendar_vectors/gen.mjs days    > tests/calendar_vectors/days.tsv
//   node tests/calendar_vectors/gen.mjs samples > tests/calendar_vectors/samples.tsv
//
// `days.tsv` covers every day from 40 days before 1 Muharram 1300 AH to 40
// days after the end of 1600 AH (1882-10-03 to 2175-01-05), the years of
// ICU's Umm al-Qura table. A line stands for a run of consecutive days in
// one month:
//
//   calendar, time of day (ms after 00:00 UTC), first day (days from
//   1970-01-01), year, month, day of the month of the first day, number
//   of days
//
// The tabular calendars are sampled at 00:00 UTC. ICU's astronomical
// calendar (`islamic`, and `islamic-rgsa`, which ICU 78 computes the same
// way) looks at the instant as well as the day, so it is sampled at 00:00,
// 12:00 and 23:59:59.999 UTC.
//
// `samples.tsv` has single instants: calendar, epoch milliseconds, year,
// month, day. They are the 800 days on either side of the epoch (July
// 622), the limits of the supported range (±8.64e15 ms) and the days next
// to them, and seeded random instants over the whole range.

const DAY = 86400000;
const CALENDARS = ["islamic", "islamic-civil", "islamic-tbla", "islamic-umalqura", "islamic-rgsa"];
const formats = new Map(
  CALENDARS.map((cal) => [
    cal,
    new Intl.DateTimeFormat(`en-US-u-ca-${cal}`, { timeZone: "UTC", year: "numeric", month: "numeric", day: "numeric" }),
  ]),
);

function fields(cal, ms) {
  const p = Object.fromEntries(
    formats
      .get(cal)
      .formatToParts(new Date(ms))
      .filter((x) => x.type !== "literal")
      .map((x) => [x.type, Number(x.value)]),
  );
  if (![p.year, p.month, p.day].every(Number.isInteger)) throw new Error(`${cal} ${ms}: ${JSON.stringify(p)}`);
  return [p.year, p.month, p.day];
}

let seed = 20261119;
function rnd() {
  // mulberry32
  seed |= 0;
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

const out = [];
const mode = process.argv[2];
if (mode === "days") {
  const FIRST = -31826 - 40;
  const LAST = 74839 + 40;
  for (const cal of CALENDARS) {
    const times = cal === "islamic" || cal === "islamic-rgsa" ? [0, 43200000, DAY - 1] : [0];
    for (const time of times) {
      let run = null;
      for (let day = FIRST; day <= LAST; day++) {
        const [y, m, d] = fields(cal, day * DAY + time);
        if (run && run.y === y && run.m === m && run.d + run.n === d) {
          run.n += 1;
          continue;
        }
        if (run) out.push([cal, time, run.day, run.y, run.m, run.d, run.n]);
        run = { day, y, m, d, n: 1 };
      }
      out.push([cal, time, run.day, run.y, run.m, run.d, run.n]);
    }
  }
} else if (mode === "samples") {
  const EPOCH = -492148;
  const LIMIT = 8.64e15;
  for (const cal of CALENDARS) {
    const instants = [];
    for (let day = EPOCH - 800; day <= EPOCH + 800; day++) instants.push(day * DAY);
    for (let i = 0; i < 4; i++) instants.push(-LIMIT + i * DAY, LIMIT - i * DAY, -LIMIT + i * DAY + DAY - 1, LIMIT - i * DAY - 1);
    for (let i = 0; i < 1200; i++) instants.push(Math.round((rnd() * 2 - 1) * LIMIT));
    // Denser around the present: 1 CE to 4000 CE.
    for (let i = 0; i < 1200; i++) instants.push(Math.round(-62135596800000 + rnd() * 4000 * 365.2425 * DAY));
    for (const ms of instants) out.push([cal, ms, ...fields(cal, ms)]);
  }
} else {
  console.error("usage: gen.mjs days|samples");
  process.exit(1);
}
console.log(out.map((row) => row.join("\t")).join("\n"));
