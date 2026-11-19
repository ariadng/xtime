// Differential vectors for `Interval::from_iso`, produced by real Luxon.
//
// Reference build: moment/luxon master at commit f427515 ("Rewrite
// Duration#shiftTo and normalize..."), which is later than the published
// 3.7.2 release and unreleased; its `VERSION` still says "3.7.2". The
// checked-in vectors are the answers of that commit. Regenerate them from a
// checkout of exactly that commit:
//
//   git clone https://github.com/moment/luxon && git -C luxon checkout f427515
//
// Development-time tool only: nothing in `cargo build` or `cargo test` runs it.
// The test reads the checked-in `from_iso.tsv`.
//
//   node tests/interval_vectors/gen.mjs <path to luxon/src/luxon.js> > tests/interval_vectors/from_iso.tsv
//
// Columns: default zone, options, input, result. The result is the ISO text
// of the interval, or `!<reason>|<explanation>` for an invalid one.
import { pathToFileURL } from "node:url";

const { Interval, Settings } = await import(pathToFileURL(process.argv[2]).href);
Settings.now = () => 1594816496789;
Settings.defaultLocale = "en-US";

const inputs = [
  // The verified list of the research report (R 5.11).
  "2007-03-01T13:00:00Z/2008-05-11T15:30:00Z",
  "2007-03-01T13:00:00Z/P1Y2M10DT2H30M",
  "P1Y2M10DT2H30M/2008-05-11T15:30:00Z",
  "2007-12-14T13:30/15:30",
  "2008-02-15/03-14",
  "2007-11-13/15",
  "2009-W01-1/W01-7",
  "2009-W01-1/7",
  "2009-001/100",
  "2007-11-13T09:00+05:00/11-15T12:00",
  "2007-11-13T09:00+05:00/12:00",
  "P1D/P2D",
  "2008/2007",
  "2007--2008",
  "2007-03-01/",
  "/2007-03-01",
  "",
  "/",
  "//",
  // Luxon keeps the first two pieces.
  "2007-03-01/2008-05-11/2009-01-01",
  "2007-03-01T13:00:00Z/2008-05-11T15:30:00Z/garbage",
  "garbage/2008-05-11",
  "2007-03-01/garbage",
  // Full forms on both sides.
  "2016-05-25/2016-05-25",
  "2016-05-25T09:08:34.123/2016-05-25T09:08:34.123",
  "2016-W21-3/2016-W22-3",
  "2016-200/2016-201",
  "2016-12-31/2017-01-01",
  "2016/2017",
  "2016-05/2016-06",
  "20160525/20160526",
  "+010000-01-01/+010001-01-01",
  "-000001-01-01/0000-01-01",
  "2016-05-25T09:00:00Z/2016-05-25T09:00:00Z",
  "2016-05-25T09:00Z/2016-05-25T10:00+00:00",
  "2016-05-25T09:00-04:00/2016-05-25T10:00+02:00",
  "2016-05-25T09:00+02:00/2016-05-25T10:00-04:00",
  // Durations.
  "2016-05-25T09:00/PT1H",
  "PT1H/2016-05-25T09:00",
  "2016-05-25T09:00/P1M",
  "2016-01-31/P1M",
  "P1M/2016-03-31",
  "2016-05-25/P0D",
  "2016-05-25/-P1D",
  "-P1D/2016-05-25",
  "2016-05-25T09:00/P1W",
  "2016-05-25T09:00/PT0.5S",
  "2016-05-25T09:00/P1Y2M3W4DT5H6M7.008S",
  "2016-02-29/P1Y",
  "P1Y/2016-02-29",
  "2016-05-25/P",
  "2016-05-25/PT",
  "P/2016-05-25",
  "1970-01-01T00:00Z/P1D",
  // Abbreviated ends.
  "2016-05-25T09:00Z/10:00",
  "2016-05-25T23:00/01:00",
  "2016-05-25T23:00/26T01:00",
  "2016-12-31/01-01",
  "2016-05/06",
  "2016-05-25/26T10:00",
  "2016-05-25T10/11",
  "2016-05-25T10:00:00/10:00:01.5",
  "20160525T0900/1000",
  "2016-05-25/W23-1",
  "2016-05-25/150",
  "2016-W21-3/5",
  "2016-W21-3/W22-1",
  "2016-145/150",
  "2016-05-25T09:00/T10:00",
  "2016-05-25T09:00+01/10:00",
  // Not intervals.
  "2016-05-25T09:00,5/2016-05-25T10:00",
  "2016-05-25 09:00/2016-05-25 10:00",
  " 2016-05-25/2016-05-26",
  "2016-05-25/2016-05-26 ",
  "2016-05-25T25:00/2016-05-26",
  "2016-05-25/2016-13-01",
  "2016-05-25",
  "P1D",
  // Around the New York transitions of 2016.
  "2016-03-13T01:30/PT1H",
  "2016-03-12T02:30/P1D",
  "2016-11-06T00:30/PT2H",
  "2016-11-06T01:30-04:00/01:30-05:00",
  "2016-03-13T00:00/2016-03-14T00:00",
  "2016-11-06T00:00/2016-11-07T00:00",
];

const configs = [
  ["utc", "-", undefined],
  ["utc", "setZone", { setZone: true }],
  ["America/New_York", "-", undefined],
  ["America/New_York", "setZone", { setZone: true }],
  ["America/New_York", "zone=Asia/Tokyo", { zone: "Asia/Tokyo" }],
  ["utc", "zone=Europe/Paris,setZone", { zone: "Europe/Paris", setZone: true }],
];

for (const [zone, code, opts] of configs) {
  Settings.defaultZone = zone;
  for (const input of inputs) {
    const i = Interval.fromISO(input, opts);
    const result = i.isValid ? i.toISO() : `!${i.invalidReason}|${i.invalidExplanation}`;
    console.log([zone, code, input, result].join("\t"));
  }
}
