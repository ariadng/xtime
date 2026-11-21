// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP1
//! TZif (RFC 8536/9636) parser, versions 1 to 4.
//!
//! The input is untrusted. Every read is bounds-checked, every count is
//! compared with its cap before anything is sized by it, every size
//! computation is checked, and the result is fully validated: a `TzInfo`
//! that leaves this module cannot make a lookup go out of bounds or return
//! an out-of-range offset.
#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects))]

use super::iana::{LocalType, TzInfo};
use super::posix::{MAX_ABBR, parse_posix_tz};
use crate::error::TzDataError;
use crate::limits::{
    MAX_TZIF_ABBREV_BYTES, MAX_TZIF_FILE, MAX_TZIF_FOOTER, MAX_TZIF_TRANSITIONS, MAX_TZIF_TYPES,
};

/// Smallest `utoff` RFC 8536 allows (−25 hours, exclusive).
const MIN_UTOFF: i32 = -89_999;
/// Largest `utoff` RFC 8536 allows (26 hours, exclusive).
const MAX_UTOFF: i32 = 93_599;
/// Leap-second records are only ever skipped; this bounds the skip.
const MAX_LEAP_RECORDS: usize = 4096;

const TRUNCATED: TzDataError = TzDataError::Malformed("truncated");

/// A forward-only, bounds-checked reader.
struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], TzDataError> {
        let (head, tail) = self.rest.split_at_checked(n).ok_or(TRUNCATED)?;
        self.rest = tail;
        Ok(head)
    }

    fn byte(&mut self) -> Result<u8, TzDataError> {
        self.take(1)?.first().copied().ok_or(TRUNCATED)
    }

    fn u32(&mut self) -> Result<u32, TzDataError> {
        let raw = <[u8; 4]>::try_from(self.take(4)?).map_err(|_| TRUNCATED)?;
        Ok(u32::from_be_bytes(raw))
    }

    /// A count field, compared with its cap before it is used for anything.
    fn count(&mut self, max: usize, what: &'static str) -> Result<usize, TzDataError> {
        let n = usize::try_from(self.u32()?).map_err(|_| TzDataError::Malformed(what))?;
        if n > max {
            return Err(TzDataError::Malformed(what));
        }
        Ok(n)
    }
}

/// The counts of one TZif header, each already within its cap.
struct Header {
    version: u8,
    isutcnt: usize,
    isstdcnt: usize,
    leapcnt: usize,
    timecnt: usize,
    typecnt: usize,
    charcnt: usize,
}

impl Header {
    fn read(r: &mut Reader<'_>) -> Result<Header, TzDataError> {
        if r.take(4)? != b"TZif" {
            return Err(TzDataError::Malformed("bad magic"));
        }
        let version = match r.byte()? {
            0 => 1,
            b'2' => 2,
            b'3' => 3,
            b'4' => 4,
            _ => return Err(TzDataError::Malformed("unsupported version")),
        };
        r.take(15)?;
        let isutcnt = r.count(MAX_TZIF_TYPES, "isutcnt out of range")?;
        let isstdcnt = r.count(MAX_TZIF_TYPES, "isstdcnt out of range")?;
        let leapcnt = r.count(MAX_LEAP_RECORDS, "leapcnt out of range")?;
        let timecnt = r.count(MAX_TZIF_TRANSITIONS, "timecnt out of range")?;
        let typecnt = r.count(MAX_TZIF_TYPES, "typecnt out of range")?;
        let charcnt = r.count(MAX_TZIF_ABBREV_BYTES, "charcnt out of range")?;
        if typecnt == 0 {
            return Err(TzDataError::Malformed("typecnt out of range"));
        }
        if charcnt == 0 {
            return Err(TzDataError::Malformed("charcnt out of range"));
        }
        if isutcnt != 0 && isutcnt != typecnt {
            return Err(TzDataError::Malformed("isutcnt out of range"));
        }
        if isstdcnt != 0 && isstdcnt != typecnt {
            return Err(TzDataError::Malformed("isstdcnt out of range"));
        }
        Ok(Header {
            version,
            isutcnt,
            isstdcnt,
            leapcnt,
            timecnt,
            typecnt,
            charcnt,
        })
    }

    /// Length in bytes of the data block that follows this header, for
    /// transition times of `time_size` bytes (4 or 8).
    fn body_len(&self, time_size: usize) -> Option<usize> {
        let times = self.timecnt.checked_mul(time_size)?;
        let types = self.typecnt.checked_mul(6)?;
        let leaps = self.leapcnt.checked_mul(time_size.checked_add(4)?)?;
        times
            .checked_add(self.timecnt)?
            .checked_add(types)?
            .checked_add(self.charcnt)?
            .checked_add(leaps)?
            .checked_add(self.isstdcnt)?
            .checked_add(self.isutcnt)
    }
}

/// Parses and fully validates a TZif file.
pub(crate) fn parse_tzif(bytes: &[u8]) -> Result<TzInfo, TzDataError> {
    if bytes.len() > MAX_TZIF_FILE {
        return Err(TzDataError::TooLarge);
    }
    let mut r = Reader { rest: bytes };
    let first = Header::read(&mut r)?;
    if first.version == 1 {
        let info = parse_body(&mut r, &first, 4)?;
        if !r.rest.is_empty() {
            return Err(TzDataError::Malformed("trailing bytes"));
        }
        return Ok(info);
    }
    // Version 2 and later: the 32-bit block is skipped, the 64-bit block is
    // the data.
    let skip = first.body_len(4).ok_or(TRUNCATED)?;
    r.take(skip)?;
    let second = Header::read(&mut r)?;
    if second.version != first.version {
        return Err(TzDataError::Malformed("version mismatch"));
    }
    let mut info = parse_body(&mut r, &second, 8)?;
    if r.byte()? != b'\n' {
        return Err(TzDataError::Malformed("footer"));
    }
    let end = r
        .rest
        .iter()
        .take(MAX_TZIF_FOOTER.saturating_add(1))
        .position(|&b| b == b'\n')
        .ok_or(TzDataError::Malformed("footer"))?;
    let footer = r.take(end)?;
    r.take(1)?;
    if !r.rest.is_empty() {
        return Err(TzDataError::Malformed("trailing bytes"));
    }
    if !footer.is_empty() {
        let rule = parse_posix_tz(footer).map_err(|_| TzDataError::Malformed("footer"))?;
        info.footer = Some(rule);
    }
    Ok(info)
}

/// Reads and validates one data block.
fn parse_body(r: &mut Reader<'_>, h: &Header, time_size: usize) -> Result<TzInfo, TzDataError> {
    if h.leapcnt != 0 {
        return Err(TzDataError::LeapSecondsUnsupported);
    }
    // The whole block must be present before anything is allocated.
    let need = h.body_len(time_size).ok_or(TRUNCATED)?;
    if r.rest.len() < need {
        return Err(TRUNCATED);
    }
    let times_raw = r.take(h.timecnt.checked_mul(time_size).ok_or(TRUNCATED)?)?;
    let idx_raw = r.take(h.timecnt)?;
    let types_raw = r.take(h.typecnt.checked_mul(6).ok_or(TRUNCATED)?)?;
    let abbrev_raw = r.take(h.charcnt)?;
    let isstd_raw = r.take(h.isstdcnt)?;
    let isut_raw = r.take(h.isutcnt)?;

    // Transition times: strictly ascending. The capacity is at most
    // MAX_TZIF_TRANSITIONS.
    let mut transitions: Vec<i64> = Vec::with_capacity(h.timecnt);
    for chunk in times_raw.chunks_exact(time_size) {
        let t = if let Ok(raw) = <[u8; 8]>::try_from(chunk) {
            i64::from_be_bytes(raw)
        } else if let Ok(raw) = <[u8; 4]>::try_from(chunk) {
            i64::from(i32::from_be_bytes(raw))
        } else {
            return Err(TRUNCATED);
        };
        if transitions.last().is_some_and(|&prev| prev >= t) {
            return Err(TzDataError::Malformed("transitions not ascending"));
        }
        transitions.push(t);
    }

    if idx_raw.iter().any(|&i| usize::from(i) >= h.typecnt) {
        return Err(TzDataError::Malformed("type index out of range"));
    }

    if !abbrev_raw.is_ascii() {
        return Err(TzDataError::Malformed("abbreviation"));
    }
    // At most MAX_TZIF_TYPES entries.
    let mut types: Vec<LocalType> = Vec::with_capacity(h.typecnt);
    for chunk in types_raw.chunks_exact(6) {
        let &[a, b, c, d, isdst, abbr_idx] = chunk else {
            return Err(TRUNCATED);
        };
        let utoff = i32::from_be_bytes([a, b, c, d]);
        if !(MIN_UTOFF..=MAX_UTOFF).contains(&utoff) {
            return Err(TzDataError::Malformed("utoff out of range"));
        }
        if isdst > 1 {
            return Err(TzDataError::Malformed("isdst out of range"));
        }
        let tail = abbrev_raw
            .get(usize::from(abbr_idx)..)
            .filter(|t| !t.is_empty())
            .ok_or(TzDataError::Malformed("abbreviation index out of range"))?;
        let len = tail
            .iter()
            .position(|&byte| byte == 0)
            .ok_or(TzDataError::Malformed("abbreviation not terminated"))?;
        let text = tail.get(..len).unwrap_or(&[]);
        if len > MAX_ABBR || !text.iter().all(u8::is_ascii_graphic) {
            return Err(TzDataError::Malformed("abbreviation"));
        }
        types.push(LocalType {
            utoff,
            is_dst: isdst == 1,
            abbr_start: u16::from(abbr_idx),
            abbr_len: u8::try_from(len).map_err(|_| TzDataError::Malformed("abbreviation"))?,
        });
    }

    if isstd_raw.iter().chain(isut_raw).any(|&flag| flag > 1) {
        return Err(TzDataError::Malformed("indicator out of range"));
    }

    let abbrevs = String::from_utf8(abbrev_raw.to_vec())
        .map_err(|_| TzDataError::Malformed("abbreviation"))?;
    let initial_type = initial_type(idx_raw, &types);
    Ok(TzInfo {
        transitions: transitions.into_boxed_slice(),
        type_idx: idx_raw.to_vec().into_boxed_slice(),
        types: types.into_boxed_slice(),
        abbrevs: abbrevs.into_boxed_str(),
        footer: None,
        version: h.version,
        initial_type,
    })
}

/// The type in effect before the first transition: type 0 when no
/// transition uses it (RFC 8536 section 3.2), else the first standard-time
/// type, else type 0. Files written by old compilers need the second rule.
fn initial_type(type_idx: &[u8], types: &[LocalType]) -> u8 {
    if !type_idx.contains(&0) {
        return 0;
    }
    types
        .iter()
        .position(|t| !t.is_dst)
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(0)
}

#[cfg(test)]
pub(crate) mod testdata {
    //! A small TZif writer for the unit tests.

    /// `(utoff, isdst, abbreviation)`.
    pub(crate) type Ty = (i32, u8, &'static str);

    fn block(times: &[(i64, u8)], types: &[Ty], wide: bool) -> Vec<u8> {
        let mut abbrevs: Vec<u8> = Vec::new();
        let mut starts = Vec::new();
        for (_, _, name) in types {
            starts.push(abbrevs.len() as u8);
            abbrevs.extend_from_slice(name.as_bytes());
            abbrevs.push(0);
        }
        let mut out = Vec::new();
        for (t, _) in times {
            if wide {
                out.extend_from_slice(&t.to_be_bytes());
            } else {
                out.extend_from_slice(&(*t as i32).to_be_bytes());
            }
        }
        for (_, i) in times {
            out.push(*i);
        }
        for ((utoff, isdst, _), start) in types.iter().zip(&starts) {
            out.extend_from_slice(&utoff.to_be_bytes());
            out.push(*isdst);
            out.push(*start);
        }
        out.extend_from_slice(&abbrevs);
        let mut full = header(
            if wide { b'2' } else { 0 },
            [
                0,
                0,
                0,
                times.len() as u32,
                types.len() as u32,
                abbrevs.len() as u32,
            ],
        );
        full.extend_from_slice(&out);
        full
    }

    /// A 44-byte header with the given version byte and the six counts in
    /// file order (`isutcnt, isstdcnt, leapcnt, timecnt, typecnt, charcnt`).
    pub(crate) fn header(version: u8, counts: [u32; 6]) -> Vec<u8> {
        let mut out = b"TZif".to_vec();
        out.push(version);
        out.extend_from_slice(&[0; 15]);
        for c in counts {
            out.extend_from_slice(&c.to_be_bytes());
        }
        out
    }

    /// A version 1 file.
    pub(crate) fn v1(times: &[(i64, u8)], types: &[Ty]) -> Vec<u8> {
        block(times, types, false)
    }

    /// A version 2 file with an empty 32-bit block.
    pub(crate) fn v2(times: &[(i64, u8)], types: &[Ty], footer: &str) -> Vec<u8> {
        let mut out = header(b'2', [0, 0, 0, 0, 1, 1]);
        out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&block(times, types, true));
        out.push(b'\n');
        out.extend_from_slice(footer.as_bytes());
        out.push(b'\n');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::testdata::{header, v1, v2};
    use super::*;

    const TYPES: &[testdata::Ty] = &[
        (-17_762, 0, "LMT"),
        (-18_000, 0, "EST"),
        (-14_400, 1, "EDT"),
    ];

    #[test]
    fn parses_version_1() {
        let info = parse_tzif(&v1(&[(-100, 1), (100, 2), (200, 1)], TYPES)).unwrap();
        assert_eq!(info.version, 1);
        assert_eq!(&*info.transitions, &[-100, 100, 200]);
        assert_eq!(&*info.type_idx, &[1, 2, 1]);
        assert_eq!(info.types.len(), 3);
        assert!(info.footer.is_none());
        assert_eq!(info.initial_type, 0);
        assert_eq!(info.offset_at(-101).abbr, "LMT");
        assert_eq!(info.offset_at(150).abbr, "EDT");
    }

    #[test]
    fn parses_version_2_with_footer() {
        let info = parse_tzif(&v2(
            &[(-5_000_000_000, 1), (100, 2), (200, 1)],
            TYPES,
            "EST5EDT,M3.2.0,M11.1.0",
        ))
        .unwrap();
        assert_eq!(info.version, 2);
        assert_eq!(info.transitions.first(), Some(&-5_000_000_000));
        assert!(info.footer.is_some());
        let empty = parse_tzif(&v2(&[], TYPES, "")).unwrap();
        assert!(empty.footer.is_none());
    }

    #[test]
    fn version_bytes() {
        for (version, ok) in [
            (b'3', true),
            (b'4', true),
            (b'1', false),
            (b'5', false),
            (255, false),
        ] {
            let mut file = v2(&[(1, 1)], TYPES, "EST5");
            *file.get_mut(4).unwrap() = version;
            let second = 44 + 7 + 4;
            *file.get_mut(second).unwrap() = version;
            assert_eq!(parse_tzif(&file).is_ok(), ok, "version {version}");
        }
        // The two headers must agree.
        let mut file = v2(&[(1, 1)], TYPES, "EST5");
        *file.get_mut(4).unwrap() = b'3';
        assert!(parse_tzif(&file).is_err());
    }

    #[test]
    fn rejects_structural_damage() {
        assert_eq!(parse_tzif(b""), Err(TRUNCATED));
        assert!(parse_tzif(b"TZif").is_err());
        assert!(parse_tzif(b"NOPE").is_err());
        assert!(parse_tzif(&vec![0u8; 4096]).is_err());
        assert!(parse_tzif(&vec![0xFFu8; 4096]).is_err());
        assert_eq!(
            parse_tzif(&vec![0u8; MAX_TZIF_FILE + 1]),
            Err(TzDataError::TooLarge)
        );
        // Trailing bytes.
        let mut file = v1(&[(1, 1)], TYPES);
        file.push(0);
        assert_eq!(
            parse_tzif(&file),
            Err(TzDataError::Malformed("trailing bytes"))
        );
        let mut file = v2(&[(1, 1)], TYPES, "EST5");
        file.push(b'\n');
        assert_eq!(
            parse_tzif(&file),
            Err(TzDataError::Malformed("trailing bytes"))
        );
    }

    #[test]
    fn rejects_bad_counts() {
        let max = u32::MAX;
        for counts in [
            [0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 1, 0],
            [0, 0, 0, 4097, 1, 1],
            [0, 0, 0, 0, 257, 1],
            [0, 0, 0, 0, 1, 1025],
            [0, 0, 4097, 0, 1, 1],
            [2, 0, 0, 0, 1, 1],
            [0, 2, 0, 0, 1, 1],
            [max, 0, 0, 0, 1, 1],
            [0, max, 0, 0, 1, 1],
            [0, 0, max, 0, 1, 1],
            [0, 0, 0, max, 1, 1],
            [0, 0, 0, 0, max, 1],
            [0, 0, 0, 0, 1, max],
            [max, max, max, max, max, max],
        ] {
            let mut file = header(0, counts);
            file.extend_from_slice(&[0; 64]);
            assert!(parse_tzif(&file).is_err(), "{counts:?}");
            let mut file = header(b'2', counts);
            file.extend_from_slice(&[0; 64]);
            assert!(parse_tzif(&file).is_err(), "{counts:?}");
        }
        // Counts at their limits with no data behind them: truncated, and
        // nothing is allocated for them.
        let file = header(0, [256, 256, 0, 4096, 256, 1024]);
        assert_eq!(parse_tzif(&file), Err(TRUNCATED));
    }

    #[test]
    fn rejects_leap_seconds() {
        let mut file = header(0, [0, 0, 1, 0, 1, 1]);
        file.extend_from_slice(&[0; 7]);
        file.extend_from_slice(&[0; 8]);
        assert_eq!(parse_tzif(&file), Err(TzDataError::LeapSecondsUnsupported));
    }

    #[test]
    fn rejects_semantic_damage() {
        // Unsorted and duplicate transitions.
        assert!(parse_tzif(&v1(&[(5, 1), (4, 2)], TYPES)).is_err());
        assert!(parse_tzif(&v1(&[(5, 1), (5, 2)], TYPES)).is_err());
        // Type index out of range.
        assert!(parse_tzif(&v1(&[(5, 3)], TYPES)).is_err());
        // Offsets out of range.
        for utoff in [i32::MIN, i32::MAX, -90_000, 93_600] {
            assert!(
                parse_tzif(&v1(&[], &[(utoff, 0, "XXX")])).is_err(),
                "{utoff}"
            );
        }
        assert!(parse_tzif(&v1(&[], &[(-89_999, 0, "XXX")])).is_ok());
        assert!(parse_tzif(&v1(&[], &[(93_599, 0, "XXX")])).is_ok());
        // isdst = 2.
        assert!(parse_tzif(&v1(&[], &[(0, 2, "XXX")])).is_err());
        // Abbreviation index past the table: patch the index byte.
        let mut file = v1(&[], &[(0, 0, "XXX")]);
        *file.get_mut(44 + 5).unwrap() = 4;
        assert!(parse_tzif(&file).is_err());
        // Missing NUL.
        let mut file = v1(&[], &[(0, 0, "XXX")]);
        *file.last_mut().unwrap() = b'Y';
        assert_eq!(
            parse_tzif(&file),
            Err(TzDataError::Malformed("abbreviation not terminated"))
        );
        // Control and non-ASCII characters.
        assert!(parse_tzif(&v1(&[], &[(0, 0, "X\u{7}X")])).is_err());
        assert!(parse_tzif(&v1(&[], &[(0, 0, "X X")])).is_err());
        assert!(parse_tzif(&v1(&[], &[(0, 0, "Xé")])).is_err());
        // Over-long abbreviation.
        assert!(parse_tzif(&v1(&[], &[(0, 0, "ABCDEFGHIJKLMNOPQ")])).is_err());
        assert!(parse_tzif(&v1(&[], &[(0, 0, "ABCDEFGHIJKLMNOP")])).is_ok());
    }

    #[test]
    fn rejects_bad_footers() {
        let good = v2(&[(1, 1)], TYPES, "EST5EDT,M3.2.0,M11.1.0");
        assert!(parse_tzif(&good).is_ok());
        // No closing newline.
        let cut = good.get(..good.len() - 1).unwrap();
        assert!(parse_tzif(cut).is_err());
        // No opening newline.
        let mut file = v2(&[(1, 1)], TYPES, "EST5");
        let at = file.len() - 6;
        *file.get_mut(at).unwrap() = b'X';
        assert!(parse_tzif(&file).is_err());
        // Wrong syntax, non-ASCII and over-long footers.
        assert!(parse_tzif(&v2(&[(1, 1)], TYPES, "nonsense")).is_err());
        assert!(parse_tzif(&v2(&[(1, 1)], TYPES, "ESTé5")).is_err());
        let long = format!("EST5EDT{}", ",".repeat(300));
        assert!(parse_tzif(&v2(&[(1, 1)], TYPES, &long)).is_err());
    }

    #[test]
    fn v1_block_length_past_the_end() {
        // A version 2 header whose 32-bit block claims more than the file has.
        let mut file = header(b'2', [0, 0, 0, 4096, 256, 1024]);
        file.extend_from_slice(&[0; 100]);
        assert_eq!(parse_tzif(&file), Err(TRUNCATED));
    }

    #[test]
    fn truncation_at_every_offset() {
        let file = v2(
            &[(-5_000_000_000, 1), (100, 2), (200, 1)],
            TYPES,
            "EST5EDT,M3.2.0,M11.1.0",
        );
        for len in 0..file.len() {
            assert!(
                parse_tzif(file.get(..len).unwrap()).is_err(),
                "length {len}"
            );
        }
        let file = v1(&[(-100, 1), (100, 2)], TYPES);
        for len in 0..file.len() {
            assert!(
                parse_tzif(file.get(..len).unwrap()).is_err(),
                "length {len}"
            );
        }
    }

    #[test]
    fn initial_type_rules() {
        // Type 0 unused by transitions: it is the initial type even if DST.
        let info = parse_tzif(&v1(&[(5, 1)], &[(3600, 1, "DDD"), (0, 0, "SSS")])).unwrap();
        assert_eq!(info.initial_type, 0);
        // Type 0 used and DST: the first standard type.
        let info = parse_tzif(&v1(&[(5, 0), (9, 1)], &[(3600, 1, "DDD"), (0, 0, "SSS")])).unwrap();
        assert_eq!(info.initial_type, 1);
        assert_eq!(info.offset_at(0).abbr, "SSS");
    }
}
