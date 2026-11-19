// English long names of time zone offsets, from the Intl implementation of
// the running Node. Development-time only; see gen.mjs.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";

const ZONEINFO = process.env.ZONEINFO ?? "/usr/share/zoneinfo";

/** Link name → target, from the system's tzdata.zi. */
const LINKS = new Map();

// Zone names: the ones Intl lists, plus every zone and link of the system's
// tzdata.zi when there is one (Intl lists canonical names only, and its
// canonical names are sometimes the old ones, such as Asia/Calcutta).
function zoneNames() {
  const names = new Set(Intl.supportedValuesOf("timeZone"));
  const zi = process.env.TZDATA_ZI ?? `${ZONEINFO}/tzdata.zi`;
  if (existsSync(zi)) {
    for (const line of readFileSync(zi, "utf8").split("\n")) {
      const f = line.split(/\s+/);
      if (f[0] === "Z") names.add(f[1]);
      if (f[0] === "L") {
        names.add(f[2]);
        LINKS.set(f[2], f[1]);
      }
    }
  }
  names.add("UTC");
  names.add("Etc/UTC");
  return [...names].filter((name) => {
    try {
      new Intl.DateTimeFormat("en-US", { timeZone: name });
      return /^[A-Za-z0-9_+\-/]+$/.test(name);
    } catch {
      return false;
    }
  });
}

function offsetSeconds(text) {
  if (text === "GMT") return 0;
  const m = /^GMT([+-])(\d\d):(\d\d)(?::(\d\d))?$/.exec(text);
  if (!m) throw new Error(`unexpected offset ${text}`);
  const secs = Number(m[2]) * 3600 + Number(m[3]) * 60 + Number(m[4] ?? 0);
  return m[1] === "-" ? -secs : secs;
}

/** Zones without a system file: their flags are taken as "standard time". */
export const missing = [];

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

// The daylight-saving flag tzdata gives each instant, from `zdump -V`
// (every transition between 1960 and 2030 with the state on both sides).
// Returns a function from epoch milliseconds to `true`, `false`, or `null`
// when the zone has no transition in that window.
function dstFlags(name) {
  // A link the system does not install (an old name) is read through its
  // target; zdump prints nothing, without an error, for a missing file.
  let file = name;
  for (let hops = 0; hops < 4 && !existsSync(`${ZONEINFO}/${file}`) && LINKS.has(file); hops++) file = LINKS.get(file);
  if (!existsSync(`${ZONEINFO}/${file}`)) {
    missing.push(name);
    return () => null;
  }
  const run = spawnSync("zdump", ["-V", "-c", "1960,2030", `${ZONEINFO}/${file}`], { encoding: "utf8" });
  if (run.error || run.status !== 0) throw new Error(`zdump failed for ${name}; it is needed for the daylight-saving flags`);
  const points = [];
  for (const line of run.stdout.split("\n")) {
    const m = /^\S+\s+\w{3} (\w{3})\s+(\d+) (\d\d):(\d\d):(\d\d) (-?\d+) UT = .* isdst=(\d) gmtoff=(-?\d+)$/.exec(line);
    if (!m) continue;
    const t = Date.UTC(Number(m[6]), MONTHS.indexOf(m[1]), Number(m[2]), Number(m[3]), Number(m[4]), Number(m[5]));
    points.push([t, m[7] === "1"]);
  }
  points.sort((a, b) => a[0] - b[0]);
  return (t) => {
    if (points.length === 0) return null;
    // zdump prints the last second before and the first second of each
    // transition: the state at `t` is that of the nearest point on the
    // same side of the transition.
    let state = points[0][1];
    for (const [at, dst] of points) {
      if (at > t) break;
      state = dst;
    }
    if (t < points[0][0]) state = points[0][1];
    return state;
  };
}

/**
 * For every zone: the `(offset, daylight-saving flag)` pairs it has used
 * since 1970 that have an English long name, with that name. When a pair
 * had two names over the years, the latest one wins. Pairs whose long name
 * is ICU's `GMT+hh:mm` fallback are left out (xtime produces that form
 * itself).
 */
export function zoneLongNames() {
  const instants = [];
  for (let year = 1970; year <= 2027; year++) {
    for (let month = 0; month < 12; month++) instants.push(Date.UTC(year, month, 15, 12));
  }
  const out = new Map();
  for (const name of zoneNames()) {
    const part = (style) => {
      const fmt = new Intl.DateTimeFormat("en-US", { timeZone: name, timeZoneName: style, year: "numeric" });
      return (t) => fmt.formatToParts(t).find((p) => p.type === "timeZoneName").value;
    };
    const long = part("long");
    const offset = part("longOffset");
    const flag = dstFlags(name);
    const byKey = new Map();
    for (const t of instants) {
      const text = long(t);
      const secs = offsetSeconds(offset(t));
      const dst = flag(t) ?? false;
      const key = `${secs}/${dst}`;
      if (/^GMT([+-]|$)/.test(text)) byKey.delete(key);
      else byKey.set(key, [secs, dst, text]);
    }
    if (byKey.size > 0) out.set(name, [...byKey.values()].sort((a, b) => a[0] - b[0] || Number(a[1]) - Number(b[1])));
  }
  return out;
}
