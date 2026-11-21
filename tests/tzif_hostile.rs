// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Hostile TZif files and hostile zone names (proposal section 9.6).
//!
//! Every file built here must give `Err(UnsupportedZone)` with a
//! `TzDataError`, or a zone whose every lookup returns an in-range offset.
//! Nothing may panic, hang or allocate in proportion to a count field.

#[macro_use]
mod common;
mod zone_support;

use xtime::{
    Error, ErrorKind, IanaZone, Settings, SettingsOverride, TzDataError, TzDataSource, TzSource,
    Zone,
};
use zone_support::{Raw, TempDir, assert_zone_sane, check_hostile, tz_error};

fn parse(bytes: &[u8]) -> Result<IanaZone, Error> {
    IanaZone::from_tzif_bytes("Test/Zone", bytes)
}

/// Real zones to damage: from the embedded database when it is compiled
/// in, plus hand-built files that are always there.
fn real_zones() -> Vec<(String, Vec<u8>)> {
    let mut out = vec![("sample v2".to_string(), Raw::sample().build())];
    let mut v1 = Raw::sample();
    v1.version = 0;
    v1.times = vec![-1_000_000, 1_583_650_800, 1_604_210_400];
    out.push(("sample v1".to_string(), v1.build()));
    #[cfg(feature = "embedded-tzdb")]
    {
        let blob = zone_support::blob::read();
        for name in [
            "America/New_York",
            "Australia/Lord_Howe",
            "Pacific/Apia",
            "Asia/Gaza",
            "Europe/Dublin",
            "Etc/UTC",
            "Asia/Kolkata",
        ] {
            out.push((name.to_string(), blob.tzif(name).to_vec()));
        }
    }
    out
}

#[test]
fn the_sample_file_is_valid() {
    let zone = parse(&Raw::sample().build()).unwrap();
    assert_eq!(zone.name(), "Test/Zone");
    assert_eq!(zone.source(), TzDataSource::User);
    assert_eq!(zone.offset_seconds(-3_000_000_000_000), -17_762);
    assert_eq!(zone.offset_seconds(0), -18_000);
    assert_eq!(zone.offset_seconds(1_583_650_800_000), -14_400);
    assert_eq!(zone.offset_seconds(1_604_210_400_000), -18_000);
    // After the table the footer rule applies: July 2030.
    assert_eq!(zone.offset_seconds(1_909_000_000_000), -14_400);
    assert_zone_sane(&zone, "sample");
    for (name, bytes) in real_zones() {
        assert!(check_hostile(&bytes, &name), "{name} must parse");
    }
}

#[test]
fn truncated_at_every_byte_offset() {
    for (name, bytes) in real_zones() {
        for len in 0..bytes.len() {
            let result = parse(&bytes[..len]);
            let detail = tz_error(result);
            assert!(
                matches!(detail, TzDataError::Malformed(_)),
                "{name} cut at {len}: {detail:?}"
            );
        }
    }
}

#[test]
fn wrong_magic() {
    for magic in [
        *b"TZiF",
        *b"tzif",
        *b"\0\0\0\0",
        *b"ZTif",
        *b"\x7fELF",
        *b"PK\x03\x04",
    ] {
        let mut raw = Raw::sample();
        raw.magic = magic;
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("bad magic")
        );
    }
    // Only the second header is damaged.
    let mut bytes = Raw::sample().build();
    bytes[44 + 7] = b'X';
    assert_eq!(tz_error(parse(&bytes)), TzDataError::Malformed("bad magic"));
}

#[test]
fn version_bytes() {
    // A version 1 file is a single 32-bit block.
    let mut v1 = Raw::sample();
    v1.version = 0;
    v1.times = vec![-1_000_000, 1_583_650_800, 1_604_210_400];
    let zone = parse(&v1.build()).unwrap();
    assert_eq!(zone.offset_seconds(1_583_650_800_000), -14_400);
    // Without a footer the last type stays in effect.
    assert_eq!(zone.offset_seconds(1_909_000_000_000), -18_000);

    for version in *b"234" {
        let mut raw = Raw::sample();
        raw.version = version;
        assert!(parse(&raw.build()).is_ok(), "version {version}");
    }
    for version in [b'1', b'5', b'9', 1, 2, 5, 255] {
        let mut raw = Raw::sample();
        raw.version = version;
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("unsupported version"),
            "version {version}"
        );
    }
    // A version 2 layout that claims to be version 1 has trailing bytes.
    let mut bytes = Raw::sample().build();
    bytes[4] = 0;
    assert!(parse(&bytes).is_err());
    // The two headers must carry the same version.
    let mut bytes = Raw::sample().build();
    bytes[4] = b'3';
    assert_eq!(
        tz_error(parse(&bytes)),
        TzDataError::Malformed("version mismatch")
    );
}

#[test]
fn every_count_at_its_edges() {
    // Index into the counts: isutcnt, isstdcnt, leapcnt, timecnt, typecnt, charcnt.
    let limits: [u32; 6] = [256, 256, 4096, 4096, 256, 1024];
    let real: [u32; 6] = [0, 0, 0, 3, 3, 12];
    for field in 0..6 {
        for value in [
            0,
            1,
            limits[field] - 1,
            limits[field],
            limits[field] + 1,
            u32::MAX - 1,
            u32::MAX,
        ] {
            for in_v1_header in [false, true] {
                let mut raw = Raw::sample();
                if in_v1_header {
                    let mut counts = [0, 0, 0, 0, 1, 1];
                    counts[field] = value;
                    raw.v1_counts = Some(counts);
                } else {
                    let mut counts = real;
                    counts[field] = value;
                    raw.counts = Some(counts);
                }
                let context = format!("count {field} = {value} (v1 header: {in_v1_header})");
                let accepted = check_hostile(&raw.build(), &context);
                if value > limits[field] {
                    assert!(!accepted, "{context} must be rejected");
                }
                // The same counts in a version 1 file.
                if !in_v1_header {
                    raw.version = 0;
                    let accepted = check_hostile(&raw.build(), &context);
                    if value > limits[field] {
                        assert!(!accepted, "{context} (v1) must be rejected");
                    }
                }
            }
        }
    }
}

#[test]
fn counts_at_the_limits_with_real_data_parse() {
    // 4096 transitions, 256 types, 1024 abbreviation bytes: the largest
    // file the reader accepts.
    let mut raw = Raw::sample();
    raw.times = (0..4096).map(|i| i * 86_400).collect();
    raw.idx = (0..4096).map(|i| (i % 256) as u8).collect();
    raw.types = (0..256i32)
        .map(|i| (i * 60 - 7200, (i % 2) as u8, (i % 64) as u8 * 4))
        .collect();
    raw.abbrevs = b"ABC\0".repeat(256);
    raw.isstd = vec![1; 256];
    raw.isut = vec![1; 256];
    let zone = parse(&raw.build()).unwrap();
    assert_zone_sane(&zone, "limits");
    assert_eq!(zone.offset_seconds(86_400_000 * 300), 300 % 256 * 60 - 7200);

    // One more of each is refused.
    let mut more = raw.clone();
    more.times.push(4096 * 86_400);
    more.idx.push(0);
    assert_eq!(
        tz_error(parse(&more.build())),
        TzDataError::Malformed("timecnt out of range")
    );
    let mut more = raw.clone();
    more.types.push((0, 0, 0));
    more.isstd.clear();
    more.isut.clear();
    assert_eq!(
        tz_error(parse(&more.build())),
        TzDataError::Malformed("typecnt out of range")
    );
    let mut more = raw.clone();
    more.abbrevs.push(0);
    assert_eq!(
        tz_error(parse(&more.build())),
        TzDataError::Malformed("charcnt out of range")
    );
}

#[test]
fn counts_whose_products_overflow() {
    for counts in [
        [u32::MAX; 6],
        [0, 0, 0, u32::MAX, u32::MAX, u32::MAX],
        [0, 0, u32::MAX, 0, 1, 1],
        [0, 0, 0, 0x8000_0000, 1, 1],
        [0, 0, 0, 0x2000_0000, 0x2AAA_AAAB, 1],
    ] {
        for version in [0, b'2'] {
            let mut raw = Raw::sample();
            raw.version = version;
            raw.counts = Some(counts);
            assert!(!check_hostile(&raw.build(), "overflow"), "{counts:?}");
            let mut raw = Raw::sample();
            raw.version = b'2';
            raw.v1_counts = Some(counts);
            assert!(!check_hostile(&raw.build(), "overflow"), "{counts:?}");
        }
    }
    // The 32-bit block of a version 2 file claims more than the file has.
    let mut raw = Raw::sample();
    raw.v1_counts = Some([256, 256, 0, 4096, 256, 1024]);
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("truncated")
    );
}

#[test]
fn bad_transitions() {
    let mut raw = Raw::sample();
    raw.times = vec![10, 5, 20];
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("transitions not ascending")
    );
    let mut raw = Raw::sample();
    raw.times = vec![10, 10, 20];
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("transitions not ascending")
    );
    // Extreme but sorted instants are data, not damage.
    let mut raw = Raw::sample();
    raw.times = vec![i64::MIN, 0, i64::MAX];
    let zone = parse(&raw.build()).unwrap();
    assert_zone_sane(&zone, "extreme transitions");
    let mut raw = Raw::sample();
    raw.times = vec![i64::MAX, i64::MIN, 0];
    assert!(parse(&raw.build()).is_err());
}

#[test]
fn bad_type_indexes() {
    for index in [3u8, 4, 127, 128, 255] {
        let mut raw = Raw::sample();
        raw.idx = vec![1, index, 1];
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("type index out of range"),
            "index {index}"
        );
    }
}

#[test]
fn bad_abbreviations() {
    // Index past the table.
    for index in [12u8, 13, 200, 255] {
        let mut raw = Raw::sample();
        raw.types[1].2 = index;
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("abbreviation index out of range"),
            "index {index}"
        );
    }
    // No NUL after the last abbreviation.
    let mut raw = Raw::sample();
    raw.abbrevs = b"LMT\0EST\0EDTX".to_vec();
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("abbreviation not terminated")
    );
    // Control characters, spaces, DEL and non-ASCII bytes.
    for bad in [
        &b"L\x07T\0EST\0EDT\0"[..],
        b"L T\0EST\0EDT\0",
        b"L\x7fT\0EST\0EDT\0",
        b"L\xc3\xa9\0EST\0EDT\0",
        b"\xff\xff\xff\0EST\0EDT\0",
    ] {
        let mut raw = Raw::sample();
        raw.abbrevs = bad.to_vec();
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("abbreviation"),
            "{bad:?}"
        );
    }
    // Longer than 16 bytes.
    let mut raw = Raw::sample();
    raw.abbrevs = b"ABCDEFGHIJKLMNOPQ\0".to_vec();
    raw.types = vec![(0, 0, 0)];
    raw.idx = vec![0, 0, 0];
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("abbreviation")
    );
    // An index into the middle of an abbreviation is how real files share
    // text ("EDT" inside "LMT\0EDT"): accepted.
    let mut raw = Raw::sample();
    raw.types[1].2 = 5;
    assert!(parse(&raw.build()).is_ok());
}

#[test]
fn bad_offsets_and_flags() {
    for utoff in [i32::MIN, i32::MIN + 1, -90_000, 93_600, 360_000, i32::MAX] {
        let mut raw = Raw::sample();
        raw.types[2].0 = utoff;
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("utoff out of range"),
            "utoff {utoff}"
        );
    }
    for utoff in [-89_999, 93_599] {
        let mut raw = Raw::sample();
        raw.types[2].0 = utoff;
        let zone = parse(&raw.build()).unwrap();
        assert_zone_sane(&zone, "edge offset");
    }
    for isdst in [2u8, 3, 128, 255] {
        let mut raw = Raw::sample();
        raw.types[0].1 = isdst;
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("isdst out of range")
        );
    }
    // Indicator bytes other than 0 and 1.
    let mut raw = Raw::sample();
    raw.isstd = vec![0, 1, 2];
    assert!(parse(&raw.build()).is_err());
    let mut raw = Raw::sample();
    raw.isut = vec![0, 255, 0];
    assert!(parse(&raw.build()).is_err());
    // Indicator counts must be zero or the type count.
    let mut raw = Raw::sample();
    raw.isstd = vec![0, 1];
    assert!(parse(&raw.build()).is_err());
}

#[test]
fn leap_second_files_are_refused() {
    for version in [0, b'2'] {
        for leaps in [1, 27, 4096] {
            let mut raw = Raw::sample();
            raw.version = version;
            if version == 0 {
                raw.times = vec![1, 2, 3];
            }
            raw.leaps = leaps;
            assert_eq!(
                tz_error(parse(&raw.build())),
                TzDataError::LeapSecondsUnsupported,
                "version {version}, {leaps} leap records"
            );
        }
    }
}

#[test]
fn bad_footers() {
    // Missing opening or closing newline.
    let mut raw = Raw::sample();
    raw.footer_open = false;
    assert!(parse(&raw.build()).is_err());
    let mut raw = Raw::sample();
    raw.footer_close = false;
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("footer")
    );
    let mut raw = Raw::sample();
    raw.footer_open = false;
    raw.footer_close = false;
    raw.footer.clear();
    assert!(parse(&raw.build()).is_err());
    // Over-long.
    let mut raw = Raw::sample();
    raw.footer = format!("EST5EDT,M3.2.0,M11.1.0{}", " ".repeat(300)).into_bytes();
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("footer")
    );
    let mut raw = Raw::sample();
    raw.footer = vec![b'A'; 1 << 16];
    assert!(parse(&raw.build()).is_err());
    // Non-ASCII and wrong syntax.
    for footer in [
        &b"EST5EDT,M3.2.0,M11.1.0\xff"[..],
        b"\xc3\x89ST5",
        b"EST",
        b"5",
        b"EST5EDT,M3.2.0",
        b"EST5EDT,M13.2.0,M11.1.0",
        b"EST5EDT,M3.2.0,M11.1.0/168",
        b"EST25",
        b"EST5\0",
        b" EST5",
        b"EST5 ",
        b"EST5\r",
        b"<EST5",
        b"E5",
    ] {
        let mut raw = Raw::sample();
        raw.footer = footer.to_vec();
        assert_eq!(
            tz_error(parse(&raw.build())),
            TzDataError::Malformed("footer"),
            "{footer:?}"
        );
    }
    // An empty footer is allowed: the table's last type stays in effect.
    let mut raw = Raw::sample();
    raw.footer.clear();
    let zone = parse(&raw.build()).unwrap();
    assert_eq!(zone.offset_seconds(1_909_000_000_000), -18_000);
    // A footer with a newline inside ends early and leaves trailing bytes.
    let mut raw = Raw::sample();
    raw.footer = b"EST5\nEDT".to_vec();
    assert_eq!(
        tz_error(parse(&raw.build())),
        TzDataError::Malformed("trailing bytes")
    );
}

#[test]
fn trailing_bytes() {
    for extra in [&b"\0"[..], b"\n", b"TZif", b"\n\n"] {
        for version in [0, b'2'] {
            let mut raw = Raw::sample();
            raw.version = version;
            if version == 0 {
                raw.times = vec![1, 2, 3];
            }
            raw.trailing = extra.to_vec();
            assert!(parse(&raw.build()).is_err(), "{extra:?}");
        }
    }
}

#[test]
fn oversized_and_uniform_buffers() {
    const MIB: usize = 1 << 20;
    assert_eq!(tz_error(parse(&vec![0u8; MIB + 1])), TzDataError::TooLarge);
    // A valid file padded past the cap.
    let mut bytes = Raw::sample().build();
    bytes.resize(MIB + 1, b'\n');
    assert_eq!(tz_error(parse(&bytes)), TzDataError::TooLarge);
    // Exactly at the cap the content decides.
    assert!(matches!(
        tz_error(parse(&vec![0u8; MIB])),
        TzDataError::Malformed(_)
    ));
    for len in [0usize, 1, 3, 4, 5, 43, 44, 45, 88, 100, 4096, MIB] {
        for fill in [0u8, 0xFF, b'T', b'\n'] {
            assert!(
                !check_hostile(&vec![fill; len], "uniform"),
                "{len} x {fill:#x}"
            );
        }
        // The magic followed by uniform bytes.
        for fill in [0u8, 0xFF, b'2'] {
            let mut bytes = b"TZif".to_vec();
            bytes.resize(len.max(4), fill);
            assert!(
                !check_hostile(&bytes, "magic + uniform"),
                "{len} x {fill:#x}"
            );
        }
    }
}

#[test]
fn random_mutations_of_real_zones() {
    let zones = real_zones();
    let mut rng = common::Rng::from_env();
    let seed = rng.seed();
    let iterations = 5000.max(common::iters() / 4);
    let mut accepted = 0u32;
    for i in 0..iterations {
        let (name, original) = rng.pick(&zones);
        let mut bytes = original.clone();
        match rng.below(8) {
            // Flip one to four bytes anywhere.
            0..=3 => {
                for _ in 0..=rng.below(4) {
                    let at = rng.below(bytes.len());
                    bytes[at] = rng.next_u64() as u8;
                }
            }
            // Damage a header field.
            4 => {
                let header = if rng.coin() { 0 } else { bytes.len().min(51) };
                let at = (header + rng.below(44)).min(bytes.len() - 1);
                bytes[at] = *rng.pick(&[0u8, 1, 0x7F, 0x80, 0xFF]);
            }
            // Cut the file and maybe damage what is left.
            5 => {
                bytes.truncate(rng.below(bytes.len()));
            }
            // Insert or remove a run of bytes.
            6 => {
                let at = rng.below(bytes.len());
                let run = 1 + rng.below(16);
                if rng.coin() {
                    let fill = rng.next_u64() as u8;
                    bytes.splice(at..at, std::iter::repeat_n(fill, run));
                } else {
                    let end = (at + run).min(bytes.len());
                    bytes.drain(at..end);
                }
            }
            // Bit flips.
            _ => {
                for _ in 0..=rng.below(3) {
                    let at = rng.below(bytes.len());
                    bytes[at] ^= 1 << rng.below(8);
                }
            }
        }
        let context = format!("seed {seed}, iteration {i}, zone {name}");
        if check_hostile(&bytes, &context) {
            accepted += 1;
        }
    }
    // Most damage is caught; some (an offset or a transition time changed
    // to another valid value) legitimately parses.
    println!("{accepted} of {iterations} mutated files still parsed");
}

#[test]
fn hostile_zone_names() {
    let long_300 = "A".repeat(300);
    let long_components = format!("{}/x", "A/".repeat(40));
    let names = [
        "../../etc/passwd",
        "..",
        "../UTC",
        "America/../../../etc/passwd",
        "America/../UTC",
        "./UTC",
        "/etc/passwd",
        "/usr/share/zoneinfo/UTC",
        "//UTC",
        "UTC/",
        "America//New_York",
        "UTC\0",
        "\0",
        "America/New_York\0.tab",
        "America\\New_York",
        "..\\..\\Windows\\win.ini",
        "C:",
        "C:UTC",
        "C:\\UTC",
        "C:/UTC",
        "\\\\server\\share\\UTC",
        "localtime",
        "LOCALTIME",
        "posixrules",
        "posix/UTC",
        "posix/America/New_York",
        "right/UTC",
        "Right/America/New_York",
        "zone.tab",
        "zone1970.tab",
        "iso3166.tab",
        "tzdata.zi",
        "leap-seconds.list",
        "leapseconds",
        "America/New York",
        "America/New_York ",
        " America/New_York",
        "America/New_York\n",
        "America/New_York\r\n",
        "America/New_York;rm -rf",
        "America/New_York|cat",
        "America/New_York?",
        "America/*",
        "~/UTC",
        "$TZDIR/UTC",
        "%2e%2e/%2e%2e/etc/passwd",
        "..%2fUTC",
        "\u{2024}\u{2024}/UTC",
        "Europe/Zürich",
        "Ａmerica/New_York",
        ".UTC",
        "-UTC",
        "America/.New_York",
        "",
        long_300.as_str(),
        long_components.as_str(),
    ];
    let dir = TempDir::new("names");
    dir.write("UTC", &Raw::sample().build());
    for source in [
        TzSource::Auto,
        TzSource::System,
        TzSource::Embedded,
        TzSource::Dir(dir.path().to_path_buf()),
        TzSource::Dir("/".into()),
        TzSource::Dir("/etc".into()),
    ] {
        let _scope = Settings::scoped(SettingsOverride::new().tz_source(source.clone()));
        for name in names {
            let result = IanaZone::create(name);
            let error = common::assert_err_kind(result, ErrorKind::UnsupportedZone);
            assert!(
                matches!(
                    error,
                    Error::UnsupportedZone {
                        detail: Some(TzDataError::InvalidName),
                        ..
                    }
                ),
                "{name:?} in {source:?}: {error:?}"
            );
            assert_eq!(error.reason(), "unsupported zone");
            assert!(!IanaZone::is_valid_zone(name), "{name:?}");
            assert_eq!(IanaZone::normalize_zone(name), None, "{name:?}");
            // The name of user-supplied data goes through the same check.
            assert!(IanaZone::from_tzif_bytes(name, &Raw::sample().build()).is_err());
        }
    }
    // The echoed name is cut to 120 characters and escaped.
    let Err(Error::UnsupportedZone { zone, .. }) = IanaZone::create(&long_300) else {
        panic!("a 300-character name must fail");
    };
    assert_eq!(zone.len(), 120);
    let Err(Error::UnsupportedZone { zone, .. }) = IanaZone::create("a\nb\0c") else {
        panic!("control characters must fail");
    };
    assert_eq!(zone, "a\\nb\\0c");
}

#[test]
fn directory_source_reads_only_regular_files_inside_it() {
    let dir = TempDir::new("dirsource");
    dir.write("Good/Zone", &Raw::sample().build());
    dir.write("Bad", b"TZif\0 but nothing else");
    dir.write("Empty", b"");
    dir.write("Huge", &vec![b'x'; (1 << 20) + 1]);
    dir.write("Dir/inner", &Raw::sample().build());
    let _scope = Settings::scoped(
        SettingsOverride::new().tz_source(TzSource::Dir(dir.path().to_path_buf())),
    );
    let zone = IanaZone::create("good/zone").unwrap();
    assert_eq!(zone.name(), "Good/Zone");
    assert_eq!(zone.source(), TzDataSource::System);
    assert_eq!(zone.offset_seconds(0), -18_000);
    assert!(matches!(
        tz_error(IanaZone::create("Bad")),
        TzDataError::Malformed(_)
    ));
    assert!(matches!(
        tz_error(IanaZone::create("Empty")),
        TzDataError::Malformed(_)
    ));
    assert_eq!(tz_error(IanaZone::create("Huge")), TzDataError::TooLarge);
    assert_eq!(tz_error(IanaZone::create("Dir")), TzDataError::NotFound);
    assert_eq!(tz_error(IanaZone::create("Good")), TzDataError::NotFound);
    assert_eq!(tz_error(IanaZone::create("Missing")), TzDataError::NotFound);
    assert_eq!(
        tz_error(IanaZone::create("Good/Zone/deeper")),
        TzDataError::NotFound
    );
    // A missing directory is "no database", not a crash.
    let _scope =
        Settings::scoped(SettingsOverride::new().tz_source(TzSource::Dir(dir.path().join("nope"))));
    assert_eq!(
        tz_error(IanaZone::create("Good/Zone")),
        TzDataError::NoDatabase
    );
}

#[cfg(unix)]
#[test]
fn symlinks_pointing_outside_the_directory_are_refused() {
    use std::os::unix::fs::symlink;
    let outside = TempDir::new("outside");
    let secret = outside.write("secret-zone", &Raw::sample().build());
    outside.write("sub/Zone", &Raw::sample().build());
    let dir = TempDir::new("inside");
    dir.write("Real/Zone", &Raw::sample().build());
    symlink(&secret, dir.path().join("Escape")).unwrap();
    symlink(outside.path().join("sub"), dir.path().join("EscapeDir")).unwrap();
    symlink("/etc/passwd", dir.path().join("Passwd")).unwrap();
    symlink("/dev/zero", dir.path().join("Zero")).unwrap();
    symlink("/dev/urandom", dir.path().join("Random")).unwrap();
    symlink("Loop", dir.path().join("Loop")).unwrap();
    symlink("Nowhere", dir.path().join("Dangling")).unwrap();
    symlink("Real/Zone", dir.path().join("Alias")).unwrap();
    symlink("..", dir.path().join("Up")).unwrap();

    let _scope = Settings::scoped(
        SettingsOverride::new().tz_source(TzSource::Dir(dir.path().to_path_buf())),
    );
    // A link that stays inside works and keeps its own name.
    let alias = IanaZone::create("alias").unwrap();
    assert_eq!(alias.name(), "Alias");
    assert_eq!(alias.offset_seconds(0), -18_000);
    // The data outside is valid TZif, and still must not be served.
    for name in [
        "Escape",
        "EscapeDir/Zone",
        "Passwd",
        "Zero",
        "Random",
        "Up/outside",
    ] {
        let detail = tz_error(IanaZone::create(name));
        assert_eq!(
            detail,
            TzDataError::Io(std::io::ErrorKind::PermissionDenied),
            "{name}"
        );
        assert!(!IanaZone::is_valid_zone(name));
    }
    for name in ["Loop", "Dangling"] {
        assert!(IanaZone::create(name).is_err(), "{name}");
    }
}
