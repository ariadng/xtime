// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Windows: the Unix zone paths are not read.
//!
//! On Windows a path with a root but no drive (`/etc/localtime`,
//! `/usr/share/zoneinfo`) names a file of whatever drive is current, and
//! any user may create `C:\etc` or `C:\usr`. Up to 2026.11.0 those paths
//! were read on every platform, so a planted file there set the system
//! zone, and a planted zoneinfo directory was searched before the embedded
//! database.
//!
//! The test here builds such a tree in a temporary directory, maps a drive
//! letter to it with `subst`, and starts this test binary again with that
//! drive as its current directory. The child checks that nothing of the
//! tree is read. Without a free drive letter, or without `subst`, the test
//! prints `skipped` and passes; the same rules are then still covered by
//! the unit tests of `src/zone/system.rs` and `src/zone/db.rs`.
#![cfg(windows)]

mod zone_support;

use std::path::Path;
use std::process::Command;
use xtime::{
    IanaZone, Info, Settings, SettingsOverride, SystemZone, SystemZoneDetection, TzDataSource,
    TzSource, Zone,
};
use zone_support::{Raw, TempDir};

/// Set, to one of the modes below, in the child process only.
const MODE: &str = "XTIME_WINDOWS_CHILD_MODE";
/// Neither `TZ` nor a usable `TZDIR`: nothing names a zone or a directory.
const NOTHING_USABLE: &str = "nothing-usable";
/// `TZ` holds a Unix path into the planted tree.
const TZ_IS_A_PATH: &str = "tz-is-a-path";
/// `TZDIR` names the planted zoneinfo directory by drive letter.
const TZDIR_ON_THE_DRIVE: &str = "tzdir-on-the-drive";

/// The offset of every planted zone file, in seconds.
const PLANTED_OFFSET: i32 = 7777;

/// A valid TZif file with one fixed offset.
fn fixed_tzif(utoff: i32) -> Vec<u8> {
    let mut raw = Raw::sample();
    raw.times = Vec::new();
    raw.idx = Vec::new();
    raw.types = vec![(utoff, 0, 0)];
    raw.abbrevs = b"XXX\0".to_vec();
    raw.footer = Vec::new();
    raw.build()
}

/// A drive letter that `subst` maps to a directory; unmapped on drop.
struct Drive(String);

impl Drive {
    /// Maps the last free letter to `dir`. `None` when there is no free
    /// letter or `subst` cannot be run.
    fn map(dir: &Path) -> Option<Drive> {
        for letter in ('G'..='Z').rev() {
            let name = format!("{letter}:");
            if Path::new(&format!("{name}\\")).exists() {
                continue;
            }
            let mapped = Command::new("subst")
                .arg(&name)
                .arg(dir)
                .output()
                .is_ok_and(|output| output.status.success());
            if mapped {
                return Some(Drive(name));
            }
        }
        None
    }

    /// `X:` and a path without a drive, as one path.
    fn join(&self, rooted: &str) -> String {
        format!("{}{rooted}", self.0)
    }
}

impl Drop for Drive {
    fn drop(&mut self) {
        let _ = Command::new("subst").arg(&self.0).arg("/D").output();
    }
}

/// The body of the check. It runs in a child process started by
/// `planted_unix_paths_are_not_read`, with a planted tree on the current
/// drive; on its own it does nothing.
#[test]
fn child_on_a_drive_with_planted_unix_paths() {
    let Ok(mode) = std::env::var(MODE) else {
        return;
    };
    // The planted files really are what the Unix paths name here.
    for planted in [
        "/etc/localtime",
        "/etc/timezone",
        "/usr/share/zoneinfo/Planted/Zone",
        "/usr/share/zoneinfo/Europe/Paris",
    ] {
        assert!(Path::new(planted).is_file(), "{planted} is not planted");
    }
    let has_embedded = cfg!(feature = "embedded-tzdb");

    for source in [TzSource::Auto, TzSource::System] {
        let _scope = Settings::scoped(SettingsOverride::builtin().tz_source(source.clone()));
        let context = format!("{mode}, {source:?}");
        IanaZone::reset_cache();

        if mode == TZDIR_ON_THE_DRIVE {
            // The control: named by drive letter, the tree is a zoneinfo
            // directory like any other, so the files above are usable.
            assert!(Info::features().system_tzdb, "{context}");
            let planted = IanaZone::create("Planted/Zone").expect("the planted zone");
            assert_eq!(planted.offset_seconds(0), PLANTED_OFFSET, "{context}");
            assert_eq!(planted.source(), TzDataSource::System, "{context}");
            assert!(IanaZone::create("Europe/Paris").is_err(), "{context}");
            // It still does not name the system zone.
            assert_eq!(
                SystemZone::detection(),
                SystemZoneDetection::FallbackUtc,
                "{context}"
            );
            continue;
        }

        // The system zone: `\etc\localtime` and `\etc\timezone` of the
        // current drive are not read, and `TZ` is not a path.
        let expected = if mode == TZ_IS_A_PATH {
            SystemZoneDetection::TzEnvUnusable
        } else {
            SystemZoneDetection::FallbackUtc
        };
        assert_eq!(SystemZone::detection(), expected, "{context}");
        let system = SystemZone::instance();
        assert_eq!(
            (system.name().as_str(), system.offset_seconds(0)),
            ("UTC", 0),
            "{context}"
        );

        // The zone files: `\usr\share\zoneinfo` of the current drive is
        // not a zoneinfo directory.
        assert!(!Info::features().system_tzdb, "{context}");
        assert!(IanaZone::create("Planted/Zone").is_err(), "{context}");
        assert!(!IanaZone::is_valid_zone("Planted/Zone"), "{context}");
        let zones = Info::available_zones();
        assert!(
            !zones.iter().any(|name| name == "Planted/Zone"),
            "{context}"
        );
        // The planted `Europe/Paris` is not a TZif file. If it were found,
        // `Auto` would report the damage instead of using the embedded
        // zone.
        match IanaZone::create("Europe/Paris") {
            Ok(zone) => {
                assert!(has_embedded && source == TzSource::Auto, "{context}");
                assert_eq!(zone.source(), TzDataSource::Embedded, "{context}");
                assert_eq!(zone.offset_seconds(0), 3600, "{context}");
            }
            Err(_) => assert!(!has_embedded || source == TzSource::System, "{context}"),
        }
        assert_eq!(
            zones.is_empty(),
            !has_embedded || source == TzSource::System,
            "{context}"
        );
    }
}

#[test]
fn planted_unix_paths_are_not_read() {
    let tree = TempDir::new("windows-root");
    tree.write("etc/localtime", &fixed_tzif(PLANTED_OFFSET));
    tree.write("etc/timezone", b"Planted/Zone\n");
    tree.write(
        "usr/share/zoneinfo/Planted/Zone",
        &fixed_tzif(PLANTED_OFFSET),
    );
    tree.write("usr/share/zoneinfo/Europe/Paris", b"TZif but not really");
    let Some(drive) = Drive::map(tree.path()) else {
        println!("skipped: no drive letter could be mapped with subst");
        return;
    };
    let root = drive.join("\\");
    assert!(Path::new(&drive.join("\\etc\\localtime")).is_file());

    let unset: Option<String> = None;
    let cases = [
        (NOTHING_USABLE, None, unset.clone()),
        // `TZDIR` in the forms that are treated as unset: without a drive,
        // without a root, and as a verbatim or device path. Each of them
        // names the planted directory.
        (NOTHING_USABLE, None, Some("\\usr\\share\\zoneinfo".into())),
        (NOTHING_USABLE, None, Some("/usr/share/zoneinfo".into())),
        (
            NOTHING_USABLE,
            None,
            Some(drive.join("usr\\share\\zoneinfo")),
        ),
        (
            NOTHING_USABLE,
            None,
            Some(format!("\\\\?\\{}", drive.join("\\usr\\share\\zoneinfo"))),
        ),
        (
            NOTHING_USABLE,
            None,
            Some(format!("\\\\.\\{}", drive.join("\\usr\\share\\zoneinfo"))),
        ),
        (
            TZ_IS_A_PATH,
            Some("/usr/share/zoneinfo/Planted/Zone"),
            unset.clone(),
        ),
        (TZ_IS_A_PATH, Some(":/etc/localtime"), unset.clone()),
        (
            TZDIR_ON_THE_DRIVE,
            None,
            Some(drive.join("\\usr\\share\\zoneinfo")),
        ),
    ];
    for (mode, tz, tzdir) in cases {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "child_on_a_drive_with_planted_unix_paths",
                "--nocapture",
            ])
            .current_dir(&root)
            .env(MODE, mode)
            .env_remove("TZ")
            .env_remove("TZDIR");
        if let Some(tz) = tz {
            child.env("TZ", tz);
        }
        if let Some(tzdir) = &tzdir {
            child.env("TZDIR", tzdir);
        }
        let output = child
            .output()
            .expect("the test binary can be started again");
        let text = format!(
            "{mode}, TZ={tz:?}, TZDIR={tzdir:?}\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }
}
