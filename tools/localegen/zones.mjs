// English long names of time zone offsets, from the Intl implementation of
// the running Node. Development-time only; see gen.mjs.
import { existsSync, readFileSync } from "node:fs";

// Zone names: the ones Intl lists, plus every zone and link of the system's
// tzdata.zi when there is one (Intl lists canonical names only, and its
// canonical names are sometimes the old ones, such as Asia/Calcutta).
function zoneNames() {
  const names = new Set(Intl.supportedValuesOf("timeZone"));
  const zi = process.env.TZDATA_ZI ?? "/usr/share/zoneinfo/tzdata.zi";
  if (existsSync(zi)) {
    for (const line of readFileSync(zi, "utf8").split("\n")) {
      const f = line.split(/\s+/);
      if (f[0] === "Z") names.add(f[1]);
      if (f[0] === "L") names.add(f[2]);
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

/**
 * For every zone: the offsets it has used since 1970 that have an English
 * long name, with that name. When an offset had two names over the years,
 * the latest one wins. Offsets whose long name is ICU's `GMT+hh:mm` fallback
 * are left out (xtime produces that form itself).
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
    const byOffset = new Map();
    for (const t of instants) {
      const text = long(t);
      const secs = offsetSeconds(offset(t));
      if (/^GMT([+-]|$)/.test(text)) byOffset.delete(secs);
      else byOffset.set(secs, text);
    }
    if (byOffset.size > 0) out.set(name, [...byOffset.entries()].sort((a, b) => a[0] - b[0]));
  }
  return out;
}
