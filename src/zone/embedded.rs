// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP1
//! Reader for the embedded time zone database (`src/zone/data/tzdb.bin`,
//! feature `embedded-tzdb`).
//!
//! The blob is written by `tools/tzgen` from a zoneinfo directory. Every
//! integer is big-endian:
//!
//! ```text
//! offset  size  field
//!      0     8  magic "XTZDB\0\0\x01"
//!      8    16  tzdata version, ASCII, padded with NUL
//!     24     4  N: number of names (zones and aliases)
//!     28     4  Z: number of distinct TZif blocks
//!     32     4  length of the name text
//!     36     4  length of the TZif data
//!     40   8*N  name index, sorted by ASCII-lowercase name:
//!               u32 offset into the name text, u16 length, u16 block number
//!          8*Z  block index: u32 offset into the TZif data, u32 length
//!               name text (canonical case)
//!               TZif data
//! ```
//!
//! The reader trusts nothing: every access is bounds-checked and a damaged
//! blob only makes lookups return `None`. The TZif blocks then go through
//! the same hardened parser as files from disk.

/// The blob header magic.
const MAGIC: &[u8; 8] = b"XTZDB\0\0\x01";
/// Bytes before the name index.
const HEADER_LEN: usize = 40;
/// Bytes of one index record (both indexes).
const RECORD_LEN: usize = 8;
/// Sanity cap on the number of names and blocks.
const MAX_ENTRIES: usize = 16_384;

#[cfg(feature = "embedded-tzdb")]
static BLOB: &[u8] = include_bytes!("data/tzdb.bin");
#[cfg(not(feature = "embedded-tzdb"))]
static BLOB: &[u8] = &[];

/// Version of the embedded tzdata snapshot (such as `"2026a"`); `None`
/// without the `embedded-tzdb` feature. Re-exported as `xtime::TZDB_VERSION`.
///
/// The value repeats the blob header; a unit test keeps the two equal.
#[cfg(feature = "embedded-tzdb")]
pub(crate) const TZDB_VERSION: Option<&str> = Some("2026e");
/// Version of the embedded tzdata snapshot; `None` without the
/// `embedded-tzdb` feature.
#[cfg(not(feature = "embedded-tzdb"))]
pub(crate) const TZDB_VERSION: Option<&str> = None;

/// A validated view of a blob: the four sections.
struct Db<'a> {
    /// Read only by the test that compares it with `TZDB_VERSION`.
    #[cfg_attr(not(test), allow(dead_code))]
    version: &'a str,
    name_index: &'a [u8],
    block_index: &'a [u8],
    names: &'a [u8],
    data: &'a [u8],
}

fn be_u32(bytes: &[u8], at: usize) -> Option<usize> {
    let raw = bytes.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_be_bytes(<[u8; 4]>::try_from(raw).ok()?)).ok()
}

fn be_u16(bytes: &[u8], at: usize) -> Option<usize> {
    let raw = bytes.get(at..at.checked_add(2)?)?;
    Some(usize::from(u16::from_be_bytes(
        <[u8; 2]>::try_from(raw).ok()?,
    )))
}

impl<'a> Db<'a> {
    /// Splits a blob into its sections; `None` unless the lengths add up
    /// exactly.
    fn open(blob: &'a [u8]) -> Option<Db<'a>> {
        let (header, rest) = blob.split_at_checked(HEADER_LEN)?;
        if header.get(..8)? != MAGIC {
            return None;
        }
        let version_raw = header.get(8..24)?;
        let version_len = version_raw.iter().position(|&b| b == 0).unwrap_or(16);
        let version = std::str::from_utf8(version_raw.get(..version_len)?).ok()?;
        let name_count = be_u32(header, 24)?;
        let block_count = be_u32(header, 28)?;
        let names_len = be_u32(header, 32)?;
        let data_len = be_u32(header, 36)?;
        if name_count > MAX_ENTRIES || block_count > MAX_ENTRIES {
            return None;
        }
        let (name_index, rest) = rest.split_at_checked(name_count.checked_mul(RECORD_LEN)?)?;
        let (block_index, rest) = rest.split_at_checked(block_count.checked_mul(RECORD_LEN)?)?;
        let (names, data) = rest.split_at_checked(names_len)?;
        if data.len() != data_len {
            return None;
        }
        Some(Db {
            version,
            name_index,
            block_index,
            names,
            data,
        })
    }

    fn name_count(&self) -> usize {
        self.name_index.len() / RECORD_LEN
    }

    /// The name and block number of entry `i` of the name index.
    fn entry(&self, i: usize) -> Option<(&'a str, usize)> {
        let at = i.checked_mul(RECORD_LEN)?;
        let offset = be_u32(self.name_index, at)?;
        let len = be_u16(self.name_index, at.checked_add(4)?)?;
        let block = be_u16(self.name_index, at.checked_add(6)?)?;
        let raw = self.names.get(offset..offset.checked_add(len)?)?;
        Some((std::str::from_utf8(raw).ok()?, block))
    }

    /// The TZif bytes of block `i`.
    fn block(&self, i: usize) -> Option<&'a [u8]> {
        let at = i.checked_mul(RECORD_LEN)?;
        let offset = be_u32(self.block_index, at)?;
        let len = be_u32(self.block_index, at.checked_add(4)?)?;
        self.data.get(offset..offset.checked_add(len)?)
    }

    /// Binary search by ASCII-lowercase name.
    fn find(&self, name: &str) -> Option<(&'a str, &'a [u8])> {
        let wanted = || name.bytes().map(|b| b.to_ascii_lowercase());
        let mut lo = 0usize;
        let mut hi = self.name_count();
        // The range halves every round: at most 15 rounds for MAX_ENTRIES.
        for _ in 0..usize::BITS {
            if lo >= hi {
                return None;
            }
            let mid = lo.checked_add(hi.checked_sub(lo)? / 2)?;
            let (candidate, block) = self.entry(mid)?;
            let have = candidate.bytes().map(|b| b.to_ascii_lowercase());
            match have.cmp(wanted()) {
                std::cmp::Ordering::Equal => return Some((candidate, self.block(block)?)),
                std::cmp::Ordering::Less => lo = mid.checked_add(1)?,
                std::cmp::Ordering::Greater => hi = mid,
            }
        }
        None
    }

    fn names(&self, max: usize) -> Vec<&'a str> {
        (0..self.name_count().min(max))
            .filter_map(|i| self.entry(i).map(|(name, _)| name))
            .collect()
    }
}

/// The TZif bytes of a zone in the embedded database, with its canonical name.
pub(crate) fn find(name: &str) -> Option<(&'static str, &'static [u8])> {
    Db::open(BLOB)?.find(name)
}

/// Names in the embedded database, at most `max`.
pub(crate) fn names(max: usize) -> Vec<&'static str> {
    Db::open(BLOB).map(|db| db.names(max)).unwrap_or_default()
}

/// `true` when a database is compiled in and readable.
pub(crate) fn is_available() -> bool {
    Db::open(BLOB).is_some()
}

/// The tzdata version recorded in the blob header.
#[cfg(all(test, feature = "embedded-tzdb"))]
pub(crate) fn blob_version() -> Option<&'static str> {
    Db::open(BLOB).map(|db| db.version)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a blob from `(name, block number)` pairs and blocks.
    fn build(names: &[(&str, u16)], blocks: &[&[u8]]) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        let mut version = [0u8; 16];
        version[..5].copy_from_slice(b"2099z");
        out.extend_from_slice(&version);
        let names_len: usize = names.iter().map(|(n, _)| n.len()).sum();
        let data_len: usize = blocks.iter().map(|b| b.len()).sum();
        for n in [names.len(), blocks.len(), names_len, data_len] {
            out.extend_from_slice(&(n as u32).to_be_bytes());
        }
        let mut at = 0u32;
        for (name, block) in names {
            out.extend_from_slice(&at.to_be_bytes());
            out.extend_from_slice(&(name.len() as u16).to_be_bytes());
            out.extend_from_slice(&block.to_be_bytes());
            at += name.len() as u32;
        }
        let mut at = 0u32;
        for block in blocks {
            out.extend_from_slice(&at.to_be_bytes());
            out.extend_from_slice(&(block.len() as u32).to_be_bytes());
            at += block.len() as u32;
        }
        for (name, _) in names {
            out.extend_from_slice(name.as_bytes());
        }
        for block in blocks {
            out.extend_from_slice(block);
        }
        out
    }

    #[test]
    fn finds_names_ignoring_case() {
        let blob = build(
            &[
                ("Asia/Calcutta", 0),
                ("Asia/Kolkata", 0),
                ("Etc/UTC", 1),
                ("UTC", 1),
            ],
            &[b"kolkata", b"utc"],
        );
        let db = Db::open(&blob).unwrap();
        assert_eq!(db.version, "2099z");
        assert_eq!(
            db.find("asia/kolkata"),
            Some(("Asia/Kolkata", &b"kolkata"[..]))
        );
        assert_eq!(
            db.find("ASIA/CALCUTTA"),
            Some(("Asia/Calcutta", &b"kolkata"[..]))
        );
        assert_eq!(db.find("utc"), Some(("UTC", &b"utc"[..])));
        assert_eq!(db.find("Etc/UTC"), Some(("Etc/UTC", &b"utc"[..])));
        assert_eq!(db.find("Etc/UT"), None);
        assert_eq!(db.find(""), None);
        assert_eq!(db.find("zzz"), None);
        assert_eq!(
            db.names(3),
            vec!["Asia/Calcutta", "Asia/Kolkata", "Etc/UTC"]
        );
        assert_eq!(db.names(usize::MAX).len(), 4);
    }

    #[test]
    fn damaged_blobs_only_fail_lookups() {
        let blob = build(&[("A/B", 0), ("C/D", 1)], &[b"one", b"two"]);
        // Truncated at every length.
        for len in 0..blob.len() {
            assert!(Db::open(blob.get(..len).unwrap()).is_none(), "length {len}");
        }
        // Extra bytes.
        let mut longer = blob.clone();
        longer.push(0);
        assert!(Db::open(&longer).is_none());
        // Every single-byte change: opening or looking up never panics.
        for i in 0..blob.len() {
            for value in [0u8, 1, 0x7F, 0xFF] {
                let mut copy = blob.clone();
                copy[i] = value;
                if let Some(db) = Db::open(&copy) {
                    let _ = db.find("a/b");
                    let _ = db.find("c/d");
                    let _ = db.names(10);
                }
            }
        }
        // Huge counts.
        let mut copy = blob.clone();
        copy[24..28].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(Db::open(&copy).is_none());
        assert!(Db::open(&[]).is_none());
    }

    #[cfg(feature = "embedded-tzdb")]
    #[test]
    fn embedded_blob_is_complete() {
        assert!(is_available());
        assert_eq!(blob_version(), TZDB_VERSION);
        let all = names(usize::MAX);
        assert!(all.len() > 400, "{} names", all.len());
        // Sorted by lowercase name, without duplicates.
        for pair in all.windows(2) {
            assert!(pair[0].to_ascii_lowercase() < pair[1].to_ascii_lowercase());
        }
        for name in &all {
            crate::zone::db::validate_zone_name(name).unwrap();
            let (canonical, bytes) = find(name).unwrap();
            assert_eq!(canonical, *name);
            let info =
                crate::zone::tzif::parse_tzif(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(info.version >= 2, "{name}");
        }
        assert_eq!(find("america/new_york").unwrap().0, "America/New_York");
        assert_eq!(
            find("Asia/Calcutta").unwrap().1,
            find("Asia/Kolkata").unwrap().1
        );
        assert!(find("localtime").is_none());
        assert!(find("posixrules").is_none());
    }

    #[cfg(feature = "embedded-tzdb")]
    #[test]
    fn table_and_footer_agree() {
        // Where the table of a zone runs into the years its footer rule
        // describes, both must give the same offsets.
        const Y2027: i64 = 1_798_761_600;
        // Tables that run past 2040 spell out irregular years (Ramadan
        // rules in Gaza, Hebron, Casablanca, El Aaiun); their footer only
        // describes the time after the table.
        const Y2040: i64 = 2_208_988_800;
        let mut compared = 0u32;
        for name in names(usize::MAX) {
            let (_, bytes) = find(name).unwrap();
            let info = crate::zone::tzif::parse_tzif(bytes).unwrap();
            let Some(footer) = &info.footer else {
                continue;
            };
            let n = info.transitions.len();
            for i in 0..n {
                let t = info.transitions[i];
                let ty = info.types[usize::from(info.type_idx[i])];
                if i + 1 == n {
                    // The footer continues the last table entry.
                    assert_eq!(footer.offset_at(t).utoff, ty.utoff, "{name} last");
                }
                if t < Y2027 || info.transitions[n - 1] > Y2040 {
                    continue;
                }
                let at = footer.offset_at(t);
                assert_eq!(
                    (at.utoff, at.is_dst),
                    (ty.utoff, ty.is_dst),
                    "{name} at {t}"
                );
                if i > 0 {
                    let prev = info.types[usize::from(info.type_idx[i - 1])];
                    assert_eq!(
                        footer.offset_at(t - 1).utoff,
                        prev.utoff,
                        "{name} before {t}"
                    );
                }
                compared += 1;
            }
        }
        assert!(compared > 500, "only {compared} transitions compared");
    }

    #[cfg(not(feature = "embedded-tzdb"))]
    #[test]
    fn nothing_without_the_feature() {
        assert!(!is_available());
        assert_eq!(TZDB_VERSION, None);
        assert!(find("UTC").is_none());
        assert!(names(10).is_empty());
    }
}
