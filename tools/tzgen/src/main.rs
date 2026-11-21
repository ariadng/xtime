// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Builds the embedded time zone database of xtime from a zoneinfo
//! directory (std only, no dependencies).
//!
//! Usage: `tzgen [zoneinfo directory] [output file]`. The defaults are
//! `/usr/share/zoneinfo` and `src/zone/data/tzdb.bin` of the repository.
//!
//! What goes in:
//!
//! - every TZif file of the directory whose relative path is a valid zone
//!   name (the trees `posix/` and `right/`, the files `localtime` and
//!   `posixrules` and the placeholder zone `Factory` are left out);
//! - every link (`L target name`) of `tzdata.zi` whose name has no file of
//!   its own, as an alias of its target (distributions often ship these
//!   "backward" names in a separate package).
//!
//! Each file is stored as TZif version 2 or later with its 32-bit block
//! replaced by an empty one (the 64-bit block and the footer carry all the
//! data, byte for byte). Identical blocks are stored once.
//!
//! The output is deterministic. Its layout is described in
//! `src/zone/embedded.rs`. After running the tool, set `TZDB_VERSION` in
//! that file to the version this tool prints.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const MAGIC: &[u8; 8] = b"XTZDB\0\0\x01";
const MAX_FILE: u64 = 1 << 20;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("tzgen: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(
        args.next()
            .unwrap_or_else(|| "/usr/share/zoneinfo".to_string()),
    );
    let out = args.next().map(PathBuf::from).unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/zone/data/tzdb.bin")
    });

    let version = read_version(&root)?;
    if version.len() > 15 || !version.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(format!("unexpected tzdata version {version:?}"));
    }

    // Canonical name -> slim TZif bytes.
    let mut zones: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    collect(&root, &root, 1, &mut zones)?;
    if zones.is_empty() {
        return Err(format!("no TZif files under {}", root.display()));
    }
    let files = zones.len();

    // Aliases from tzdata.zi. A link may point at another link, so resolve
    // in rounds until nothing changes (bounded by the number of links).
    let mut links = read_links(&root);
    let mut aliases = 0usize;
    for _ in 0..links.len() + 1 {
        let before = links.len();
        links.retain(|(target, name)| {
            if zones.contains_key(name) {
                return false;
            }
            match zones.get(target).cloned() {
                Some(bytes) => {
                    zones.insert(name.clone(), bytes);
                    aliases += 1;
                    false
                }
                None => true,
            }
        });
        if links.len() == before {
            break;
        }
    }

    // Distinct blocks, in order of first use by sorted name.
    let mut order: Vec<&String> = zones.keys().collect();
    order.sort_by_key(|name| name.to_ascii_lowercase());
    for pair in order.windows(2) {
        if pair[0].eq_ignore_ascii_case(pair[1]) {
            return Err(format!(
                "names differ only by case: {} {}",
                pair[0], pair[1]
            ));
        }
    }
    let mut block_of: BTreeMap<&[u8], u16> = BTreeMap::new();
    let mut blocks: Vec<&[u8]> = Vec::new();
    let mut name_index = Vec::new();
    let mut names = Vec::new();
    for name in &order {
        let bytes = zones[*name].as_slice();
        let block = match block_of.get(bytes) {
            Some(&i) => i,
            None => {
                let i = u16::try_from(blocks.len()).map_err(|_| "too many blocks")?;
                block_of.insert(bytes, i);
                blocks.push(bytes);
                i
            }
        };
        let offset = u32::try_from(names.len()).map_err(|_| "names too long")?;
        let len = u16::try_from(name.len()).map_err(|_| "name too long")?;
        name_index.extend_from_slice(&offset.to_be_bytes());
        name_index.extend_from_slice(&len.to_be_bytes());
        name_index.extend_from_slice(&block.to_be_bytes());
        names.extend_from_slice(name.as_bytes());
    }
    let mut block_index = Vec::new();
    let mut data = Vec::new();
    for block in &blocks {
        let offset = u32::try_from(data.len()).map_err(|_| "data too long")?;
        let len = u32::try_from(block.len()).map_err(|_| "block too long")?;
        block_index.extend_from_slice(&offset.to_be_bytes());
        block_index.extend_from_slice(&len.to_be_bytes());
        data.extend_from_slice(block);
    }

    let mut blob = MAGIC.to_vec();
    let mut version_field = [0u8; 16];
    version_field[..version.len()].copy_from_slice(version.as_bytes());
    blob.extend_from_slice(&version_field);
    for n in [order.len(), blocks.len(), names.len(), data.len()] {
        let n = u32::try_from(n).map_err(|_| "section too long")?;
        blob.extend_from_slice(&n.to_be_bytes());
    }
    blob.extend_from_slice(&name_index);
    blob.extend_from_slice(&block_index);
    blob.extend_from_slice(&names);
    blob.extend_from_slice(&data);

    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(&out, &blob).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("tzdata version : {version}");
    println!("zone files     : {files}");
    println!("aliases added  : {aliases}");
    println!("links skipped  : {} (target not installed)", links.len());
    println!("distinct blocks: {}", blocks.len());
    println!("output         : {} ({} bytes)", out.display(), blob.len());
    println!("now set TZDB_VERSION in src/zone/embedded.rs to {version:?}");
    Ok(())
}

/// The tzdata version: the first line of `tzdata.zi` (`# version 2026a`),
/// else the content of `+VERSION`.
fn read_version(root: &Path) -> Result<String, String> {
    if let Ok(text) = fs::read_to_string(root.join("tzdata.zi")) {
        if let Some(version) = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("# version "))
        {
            return Ok(version.trim().to_string());
        }
    }
    if let Ok(text) = fs::read_to_string(root.join("+VERSION")) {
        return Ok(text.trim().to_string());
    }
    Err(format!(
        "no tzdata version found in {} (tzdata.zi or +VERSION)",
        root.display()
    ))
}

/// `(target, name)` of every link line of `tzdata.zi`.
fn read_links(root: &Path) -> Vec<(String, String)> {
    let Ok(text) = fs::read_to_string(root.join("tzdata.zi")) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split_ascii_whitespace();
            if parts.next()? != "L" {
                return None;
            }
            let target = parts.next()?;
            let name = parts.next()?;
            (valid_name(target) && valid_name(name)).then(|| (target.to_string(), name.to_string()))
        })
        .collect()
}

/// The names Windows reserves for devices (`is_device_name` in
/// `src/zone/db.rs`): `CON`, `PRN`, `AUX`, `NUL`, `COM1`-`COM9`,
/// `LPT1`-`LPT9`, in any case, with or without an extension.
fn is_device_name(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or(component)
        .to_ascii_lowercase();
    if matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") {
        return true;
    }
    let bytes = stem.as_bytes();
    bytes.len() == 4
        && (stem.starts_with("com") || stem.starts_with("lpt"))
        && matches!(bytes[3], b'1'..=b'9')
}

/// The zone-name grammar of xtime (`validate_zone_name` in `src/zone/db.rs`).
/// The two must accept the same names: the library has a unit test that
/// checks every name of the blob against its own grammar, and the test
/// below keeps the device-name and reserved-name rules in step.
fn valid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 255 {
        return false;
    }
    let mut components = 0;
    for component in name.split('/') {
        components += 1;
        if components > 4
            || component.is_empty()
            || component.len() > 64
            || component.starts_with(['.', '-'])
            || !component
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
            || is_device_name(component)
        {
            return false;
        }
    }
    let lower = name.to_ascii_lowercase();
    !(matches!(
        lower.as_str(),
        "localtime" | "posixrules" | "leapseconds" | "posix" | "right" | "factory"
    ) || lower.starts_with("posix/")
        || lower.starts_with("right/")
        || lower.ends_with(".tab")
        || lower.ends_with(".zi")
        || lower.ends_with(".list"))
}

/// Walks the directory (at most four levels) and collects the zones.
fn collect(
    root: &Path,
    dir: &Path,
    depth: usize,
    zones: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = entry.path();
        let Some(name) = path
            .strip_prefix(root)
            .ok()
            .and_then(|rel| rel.to_str())
            .map(|rel| rel.replace(std::path::MAIN_SEPARATOR, "/"))
        else {
            continue;
        };
        // Follows links: a linked zone is stored under its own name.
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            let is_link = entry.file_type().map(|t| t.is_symlink()).unwrap_or(true);
            if depth < 4 && !is_link && valid_name(&format!("{name}/x")) {
                collect(root, &path, depth + 1, zones)?;
            }
            continue;
        }
        if !meta.is_file() || meta.len() > MAX_FILE || !valid_name(&name) {
            continue;
        }
        let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !bytes.starts_with(b"TZif") {
            continue;
        }
        let slim = slim(&bytes).map_err(|why| format!("{}: {why}", path.display()))?;
        zones.insert(name, slim);
    }
    Ok(())
}

fn be_u32(bytes: &[u8], at: usize) -> Result<usize, String> {
    let raw: [u8; 4] = bytes
        .get(at..at + 4)
        .and_then(|s| s.try_into().ok())
        .ok_or("truncated header")?;
    Ok(u32::from_be_bytes(raw) as usize)
}

/// Replaces the 32-bit block of a version 2+ file by an empty one (one
/// UTC type, no transitions). Everything from the second header on is
/// copied byte for byte.
fn slim(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let version = *bytes.get(4).ok_or("truncated header")?;
    if !matches!(version, b'2' | b'3' | b'4') {
        return Err(format!("TZif version byte {version:#x} is not 2, 3 or 4"));
    }
    let isutcnt = be_u32(bytes, 20)?;
    let isstdcnt = be_u32(bytes, 24)?;
    let leapcnt = be_u32(bytes, 28)?;
    let timecnt = be_u32(bytes, 32)?;
    let typecnt = be_u32(bytes, 36)?;
    let charcnt = be_u32(bytes, 40)?;
    if leapcnt != 0 {
        return Err("leap-second data is not supported".to_string());
    }
    let v1_len = timecnt * 5 + typecnt * 6 + charcnt + leapcnt * 8 + isstdcnt + isutcnt;
    let rest = bytes.get(44 + v1_len..).ok_or("truncated 32-bit block")?;
    if !rest.starts_with(b"TZif") {
        return Err("second header not found".to_string());
    }
    let mut out = b"TZif".to_vec();
    out.push(version);
    out.extend_from_slice(&[0; 15]);
    for count in [0u32, 0, 0, 0, 1, 1] {
        out.extend_from_slice(&count.to_be_bytes());
    }
    // One local time type (UTC, not DST, abbreviation 0) and one NUL.
    out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0]);
    out.extend_from_slice(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_grammar_matches_the_library() {
        for name in [
            "UTC",
            "America/New_York",
            "America/Argentina/Buenos_Aires",
            "Etc/GMT+12",
            "EST5EDT",
            "GB-Eire",
            "a/b/c/d",
        ] {
            assert!(valid_name(name), "{name}");
        }
        for name in [
            "",
            "/etc/passwd",
            "../x",
            "a/b/c/d/e",
            ".hidden",
            "-rf",
            "localtime",
            "posixrules",
            "posix/UTC",
            "right/UTC",
            "zone.tab",
            "tzdata.zi",
            "leap-seconds.list",
            "Factory",
            "factory",
            "NUL",
            "nul.txt",
            "Europe/CON",
            "com1",
            "LPT9.zone",
            "Asia/aux.x",
        ] {
            assert!(!valid_name(name), "{name}");
        }
        // Not device names.
        for name in ["COM0", "COM10", "LPT", "Console", "Aux1"] {
            assert!(valid_name(name), "{name}");
        }
    }
}
