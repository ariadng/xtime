// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Helpers shared by the zone integration tests: a TZif writer that can
//! also write broken files, an independent reader of the embedded blob, a
//! temporary directory and a few time helpers.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use xtime::{Error, IanaZone, LocalResolution, TzDataError, Zone};

/// Largest valid instant in epoch milliseconds.
pub const MAX_TS: i64 = 8_640_000_000_000_000;

/// Days since 1970-01-01 of a civil date (proleptic Gregorian).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Epoch milliseconds of a civil time read as UTC.
pub fn utc_ms(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64) -> i64 {
    (days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second) * 1000
}

/// One local time type: `(utoff, isdst, abbreviation index)`.
pub type RawType = (i32, u8, u8);

/// A TZif file described field by field, so tests can break any of them.
#[derive(Debug, Clone)]
pub struct Raw {
    /// The version byte of both headers (`0`, `b'2'`, ...).
    pub version: u8,
    pub times: Vec<i64>,
    pub idx: Vec<u8>,
    pub types: Vec<RawType>,
    pub abbrevs: Vec<u8>,
    /// Number of leap-second records (written as zeros).
    pub leaps: u32,
    pub isstd: Vec<u8>,
    pub isut: Vec<u8>,
    /// The text between the two footer newlines.
    pub footer: Vec<u8>,
    pub footer_open: bool,
    pub footer_close: bool,
    /// Replaces the six counts of the data header
    /// (`isutcnt, isstdcnt, leapcnt, timecnt, typecnt, charcnt`).
    pub counts: Option<[u32; 6]>,
    /// Replaces the six counts of the leading 32-bit header of a
    /// version 2+ file.
    pub v1_counts: Option<[u32; 6]>,
    pub trailing: Vec<u8>,
    pub magic: [u8; 4],
}

impl Raw {
    /// A small valid version 2 file in the style of America/New_York.
    pub fn sample() -> Raw {
        Raw {
            version: b'2',
            times: vec![
                -2_717_650_800, // 1883-11-18T17:00:00Z
                1_583_650_800,  // 2020-03-08T07:00:00Z
                1_604_210_400,  // 2020-11-01T06:00:00Z
            ],
            idx: vec![1, 2, 1],
            types: vec![(-17_762, 0, 0), (-18_000, 0, 4), (-14_400, 1, 8)],
            abbrevs: b"LMT\0EST\0EDT\0".to_vec(),
            leaps: 0,
            isstd: Vec::new(),
            isut: Vec::new(),
            footer: b"EST5EDT,M3.2.0,M11.1.0".to_vec(),
            footer_open: true,
            footer_close: true,
            counts: None,
            v1_counts: None,
            trailing: Vec::new(),
            magic: *b"TZif",
        }
    }

    fn header(&self, counts: [u32; 6]) -> Vec<u8> {
        let mut out = self.magic.to_vec();
        out.push(self.version);
        out.extend_from_slice(&[0; 15]);
        for c in counts {
            out.extend_from_slice(&c.to_be_bytes());
        }
        out
    }

    fn block(&self, wide: bool) -> Vec<u8> {
        let real = [
            self.isut.len() as u32,
            self.isstd.len() as u32,
            self.leaps,
            self.times.len() as u32,
            self.types.len() as u32,
            self.abbrevs.len() as u32,
        ];
        let mut out = self.header(self.counts.unwrap_or(real));
        for t in &self.times {
            if wide {
                out.extend_from_slice(&t.to_be_bytes());
            } else {
                out.extend_from_slice(&(*t as i32).to_be_bytes());
            }
        }
        out.extend_from_slice(&self.idx);
        for (utoff, isdst, abbr) in &self.types {
            out.extend_from_slice(&utoff.to_be_bytes());
            out.push(*isdst);
            out.push(*abbr);
        }
        out.extend_from_slice(&self.abbrevs);
        let leap_size = if wide { 12 } else { 8 };
        out.extend(std::iter::repeat_n(0u8, self.leaps as usize * leap_size));
        out.extend_from_slice(&self.isstd);
        out.extend_from_slice(&self.isut);
        out
    }

    /// The file bytes.
    pub fn build(&self) -> Vec<u8> {
        let mut out;
        if self.version == 0 {
            out = self.block(false);
        } else {
            out = self.header(self.v1_counts.unwrap_or([0, 0, 0, 0, 1, 1]));
            out.extend_from_slice(&[0; 7]);
            out.extend_from_slice(&self.block(true));
            if self.footer_open {
                out.push(b'\n');
            }
            out.extend_from_slice(&self.footer);
            if self.footer_close {
                out.push(b'\n');
            }
        }
        out.extend_from_slice(&self.trailing);
        out
    }
}

/// The reason a zone could not be built from bytes.
pub fn tz_error<T: std::fmt::Debug>(result: Result<T, Error>) -> TzDataError {
    match result {
        Err(Error::UnsupportedZone {
            detail: Some(detail),
            ..
        }) => detail,
        other => panic!("expected an unsupported zone with a detail, got {other:?}"),
    }
}

/// Checks the contract of every zone that parsed, however hostile its
/// data: all offsets in range, and local-time resolution consistent.
pub fn assert_zone_sane(zone: &IanaZone, context: &str) {
    const PROBES: [i64; 17] = [
        i64::MIN,
        -MAX_TS,
        -9_000_000_000_000,
        -2_717_650_800_001,
        -2_717_650_800_000,
        -1,
        0,
        1,
        1_583_650_799_999,
        1_583_650_800_000,
        1_604_210_400_000,
        1_700_000_000_000,
        4_102_444_800_000,
        32_503_680_000_000,
        MAX_TS,
        i64::MAX - 1,
        i64::MAX,
    ];
    let in_range = |offset: i32| (-89_999..=93_599).contains(&offset);
    for ts in PROBES {
        let offset = zone.offset_seconds(ts);
        assert!(in_range(offset), "{context}: offset {offset} at {ts}");
        let local = ts.clamp(-MAX_TS, MAX_TS) + i64::from(offset) * 1000;
        match zone.resolve_local(local) {
            LocalResolution::Unique { ts: t, offset: o } => {
                assert!(in_range(o), "{context}");
                assert_eq!(t, local - i64::from(o) * 1000, "{context}");
            }
            LocalResolution::Ambiguous { earlier, later } => {
                assert!(in_range(earlier.1) && in_range(later.1), "{context}");
                assert_eq!(earlier.0, local - i64::from(earlier.1) * 1000, "{context}");
                assert_eq!(later.0, local - i64::from(later.1) * 1000, "{context}");
                assert!(earlier.0 < later.0, "{context}");
            }
            LocalResolution::Gap {
                offset_before,
                offset_after,
            } => assert!(
                in_range(offset_before) && in_range(offset_after),
                "{context}"
            ),
        }
    }
}

/// Parses hostile bytes: the result must be an error or a sane zone.
/// Returns `true` when the bytes were accepted.
pub fn check_hostile(bytes: &[u8], context: &str) -> bool {
    match IanaZone::from_tzif_bytes("Test/Zone", bytes) {
        Ok(zone) => {
            assert_zone_sane(&zone, context);
            true
        }
        Err(Error::UnsupportedZone {
            detail: Some(_), ..
        }) => false,
        Err(other) => panic!("{context}: unexpected error {other:?}"),
    }
}

static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

/// A directory under the system temp directory, removed on drop.
#[derive(Debug)]
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new(tag: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!(
            "xtime-it-{tag}-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("temp dir");
        TempDir(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Writes a file, creating its parent directories.
    pub fn write(&self, rel: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, bytes).expect("write");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An independent reader of `src/zone/data/tzdb.bin` (layout in
/// `src/zone/embedded.rs`). It panics on any inconsistency.
#[cfg(feature = "embedded-tzdb")]
pub mod blob {
    pub static BYTES: &[u8] = include_bytes!("../../src/zone/data/tzdb.bin");

    #[derive(Debug)]
    pub struct Blob {
        pub version: String,
        /// `(name, block number)` in file order.
        pub names: Vec<(String, usize)>,
        pub blocks: Vec<&'static [u8]>,
    }

    fn u32_at(at: usize) -> usize {
        u32::from_be_bytes(BYTES[at..at + 4].try_into().unwrap()) as usize
    }

    fn u16_at(at: usize) -> usize {
        u16::from_be_bytes(BYTES[at..at + 2].try_into().unwrap()) as usize
    }

    pub fn read() -> Blob {
        assert_eq!(&BYTES[..8], b"XTZDB\0\0\x01", "magic");
        let version_raw = &BYTES[8..24];
        let end = version_raw.iter().position(|&b| b == 0).unwrap_or(16);
        assert!(
            version_raw[end..].iter().all(|&b| b == 0),
            "version padding"
        );
        let version = std::str::from_utf8(&version_raw[..end])
            .unwrap()
            .to_string();
        let (n, z, names_len, data_len) = (u32_at(24), u32_at(28), u32_at(32), u32_at(36));
        let name_index = 40;
        let block_index = name_index + 8 * n;
        let names_at = block_index + 8 * z;
        let data_at = names_at + names_len;
        assert_eq!(BYTES.len(), data_at + data_len, "total length");
        let mut names = Vec::new();
        let mut expected_offset = 0;
        for i in 0..n {
            let at = name_index + 8 * i;
            let (offset, len, block) = (u32_at(at), u16_at(at + 4), u16_at(at + 6));
            assert_eq!(offset, expected_offset, "name text is contiguous");
            expected_offset += len;
            assert!(block < z, "block number in range");
            let raw = &BYTES[names_at + offset..names_at + offset + len];
            names.push((std::str::from_utf8(raw).unwrap().to_string(), block));
        }
        assert_eq!(expected_offset, names_len, "name text fully used");
        let mut blocks = Vec::new();
        let mut expected_offset = 0;
        for i in 0..z {
            let at = block_index + 8 * i;
            let (offset, len) = (u32_at(at), u32_at(at + 4));
            assert_eq!(offset, expected_offset, "data is contiguous");
            expected_offset += len;
            blocks.push(&BYTES[data_at + offset..data_at + offset + len]);
        }
        assert_eq!(expected_offset, data_len, "data fully used");
        Blob {
            version,
            names,
            blocks,
        }
    }

    impl Blob {
        /// The TZif bytes stored for a name (exact case).
        pub fn tzif(&self, name: &str) -> &'static [u8] {
            let (_, block) = self
                .names
                .iter()
                .find(|(n, _)| n == name)
                .unwrap_or_else(|| panic!("{name} is not in the blob"));
            self.blocks[*block]
        }
    }
}
