#!/usr/bin/env node
// Long offset-name vectors, produced by `Intl.DateTimeFormat` of the
// running Node with `timeZoneName: "long"` in en-US. Development-time
// only. The checked-in vectors were made with Node 22 (ICU 78.3, CLDR 48,
// tzdata 2026e).
//
//   node tests/zone_vectors/gen.mjs            > tests/zone_vectors/long_names.tsv
//   node tests/zone_vectors/gen.mjs --full     > all.tsv   (measurement)
//
// Each line is: zone, epoch milliseconds, the long name ICU prints.
// The default output has four instants per zone (January and July of 1975
// and 2024); `--full` has January and July of every year from 1970 to 2026.

const full = process.argv.includes("--full");
const years = full ? Array.from({ length: 57 }, (_, i) => 1970 + i) : [1975, 2024];
const zones = Intl.supportedValuesOf("timeZone");
for (const zone of zones) {
  if (!/^[A-Za-z0-9_+\-/]+$/.test(zone)) continue;
  const fmt = new Intl.DateTimeFormat("en-US", { timeZone: zone, timeZoneName: "long", year: "numeric" });
  for (const year of years) {
    for (const month of [0, 6]) {
      const ms = Date.UTC(year, month, 15, 12);
      const name = fmt.formatToParts(ms).find((p) => p.type === "timeZoneName").value;
      console.log([zone, ms, name].join("\t"));
    }
  }
}
