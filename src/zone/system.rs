// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP1
//! The system zone and its detection (`TZ`, `/etc/localtime`,
//! `/etc/timezone`, then UTC).
//!
//! The files are read on Unix only. On every other platform the detection
//! is `TZ` (a zone name or a POSIX TZ string, never a path), then UTC, and
//! no file is looked at. On Windows a path such as `/etc/localtime` has a
//! root but no drive, so it would name a file of whatever drive is current,
//! in a directory any user may create.
//!
//! `TZ` decides alone when it is set: a value that names no usable zone
//! gives UTC (`SystemZoneDetection::TzEnvUnusable`), as in the C library,
//! and `/etc/localtime` is not consulted.
//!
//! With `TzSource::Embedded` there is no detection at all: the system zone
//! is UTC and neither the environment nor the file system is touched.
//!
//! Everything read here is hostile until proven otherwise: the value of
//! `TZ`, the target of the `/etc/localtime` link and the text of
//! `/etc/timezone` all go through the zone-name check of `zone::db` or the
//! POSIX TZ parser, and every read is bounded.

#[cfg(unix)]
use super::iana::UNKNOWN_ZONE;
use super::{
    IanaZone, LocalResolution, OffsetNameFormat, SystemZoneDetection, TimeZone, ToZone, TzSource,
    Zone, ZoneKind, db,
};
use crate::limits::MAX_ENV_VALUE;
#[cfg(unix)]
use crate::limits::MAX_TZIF_FILE;
use crate::locale::Locale;
use crate::util::{env_is_set, env_var, read_lock, write_lock};
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::RwLock;

/// Detection results remembered per `(source, TZ, TZDIR)`.
const MAX_DETECTIONS: usize = 16;
/// The marker before the zone name in the target of `/etc/localtime`.
#[cfg(unix)]
const ZONEINFO_MARKER: &str = "zoneinfo/";

/// What `TZ` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
enum TzEnv {
    /// The variable does not exist.
    Unset,
    /// The variable exists but its value cannot be used at all: empty,
    /// longer than `MAX_ENV_VALUE`, not UTF-8 or with a NUL byte.
    Unusable,
    /// The value.
    Value(String),
}

/// What a detection depends on: the source, `TZ`, and `TZDIR` (which moves
/// the zoneinfo directory names are looked up in).
#[derive(Debug, Clone, PartialEq, Eq)]
struct DetectionKey {
    source: TzSource,
    tz: TzEnv,
    tzdir: Option<PathBuf>,
}

type Detected = (DetectionKey, TimeZone, SystemZoneDetection);

static DETECTED: RwLock<Vec<Detected>> = RwLock::new(Vec::new());

/// The zone of the host system. Its name and rules are detected when used.
///
/// ```
/// use xtime::{SystemZone, TimeZone, Zone, ZoneKind};
/// let zone = SystemZone::instance();
/// assert_eq!(zone.kind(), ZoneKind::System);
/// assert!(!zone.is_universal());
/// assert!(zone.equals(&TimeZone::system()));
/// // Some name is always available; UTC when nothing can be detected.
/// assert!(!zone.name().is_empty());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemZone;

/// Finds the system zone: an IANA zone, or UTC when nothing usable is found.
///
/// The answer is remembered for each `(source, TZ value, TZDIR value)`
/// until `Settings::reset_caches()`.
///
/// `TzSource::Embedded` is hermetic: nothing is detected, no environment
/// variable and no file is read, and the system zone is UTC.
pub(crate) fn detect_system_zone(source: &TzSource) -> (TimeZone, SystemZoneDetection) {
    if *source == TzSource::Embedded {
        return (TimeZone::UTC, SystemZoneDetection::Disabled);
    }
    let tz = match env_var("TZ") {
        Some(value) => TzEnv::Value(value),
        None if env_is_set("TZ") => TzEnv::Unusable,
        None => TzEnv::Unset,
    };
    let key = DetectionKey {
        source: source.clone(),
        tz,
        tzdir: db::tzdir_env(),
    };
    let cached = read_lock(&DETECTED)
        .iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, zone, how)| (zone.clone(), *how));
    if let Some(hit) = cached {
        return hit;
    }
    // No lock is held while files are read.
    #[cfg(unix)]
    let (zone, how) = detect_with(
        &key.tz,
        source,
        Path::new("/etc/localtime"),
        Path::new("/etc/timezone"),
    );
    #[cfg(not(unix))]
    let (zone, how) = detect_without_files(&key.tz, source);
    let mut cache = write_lock(&DETECTED);
    let old = if cache.len() >= MAX_DETECTIONS {
        std::mem::take(&mut *cache)
    } else {
        Vec::new()
    };
    cache.push((key, zone.clone(), how));
    drop(cache);
    // Dropped after the lock is released.
    drop(old);
    (zone, how)
}

/// Forgets every detected system zone.
pub(crate) fn reset_detection() {
    let old = std::mem::take(&mut *write_lock(&DETECTED));
    drop(old);
}

/// The part of the detection that every platform has: the tz source and
/// `TZ`. `None` when they decide nothing, which is when the source reads
/// the environment and `TZ` is not set.
///
/// A `TZ` that is set decides alone. When its value is not usable the
/// answer is UTC and nothing else is looked at: that is what the C library
/// does, so a program gets the same zone from xtime as from `localtime()`.
fn detect_from_tz(tz_env: &TzEnv, source: &TzSource) -> Option<(TimeZone, SystemZoneDetection)> {
    if *source == TzSource::Embedded {
        return Some((TimeZone::UTC, SystemZoneDetection::Disabled));
    }
    match tz_env {
        TzEnv::Unset => None,
        TzEnv::Unusable => Some((TimeZone::UTC, SystemZoneDetection::TzEnvUnusable)),
        TzEnv::Value(value) => Some(match from_tz_env(value, source) {
            Some(zone) => (zone, SystemZoneDetection::TzEnv),
            None => (TimeZone::UTC, SystemZoneDetection::TzEnvUnusable),
        }),
    }
}

/// The detection of a platform that is not Unix, with every input
/// explicit: `TZ`, then UTC. No file is read. The paths of the Unix
/// detection mean something else here (on Windows `/etc/localtime` is a
/// file of the current drive, in a directory any user may create), and
/// the zone setting of the platform itself is not read.
#[cfg(not(unix))]
fn detect_without_files(tz_env: &TzEnv, source: &TzSource) -> (TimeZone, SystemZoneDetection) {
    detect_from_tz(tz_env, source).unwrap_or((TimeZone::UTC, SystemZoneDetection::FallbackUtc))
}

/// The detection of Unix, with every input explicit. Never called for
/// `TzSource::Embedded` (see [`detect_system_zone`]); if it were, it would
/// still read nothing.
///
/// `TZ` comes first (see [`detect_from_tz`]); the two files are looked at
/// only when it is not set.
#[cfg(unix)]
fn detect_with(
    tz_env: &TzEnv,
    source: &TzSource,
    localtime: &Path,
    timezone: &Path,
) -> (TimeZone, SystemZoneDetection) {
    if let Some(decided) = detect_from_tz(tz_env, source) {
        return decided;
    }
    if let Some(zone) = from_localtime_link(localtime, source) {
        return (zone, SystemZoneDetection::LocaltimeLink);
    }
    if let Some(zone) = from_etc_timezone(timezone, source) {
        return (zone, SystemZoneDetection::EtcTimezone);
    }
    if let Some(zone) = from_localtime_bytes(localtime) {
        return (zone, SystemZoneDetection::LocaltimeBytes);
    }
    (TimeZone::UTC, SystemZoneDetection::FallbackUtc)
}

fn named(name: &str, source: &TzSource) -> Option<TimeZone> {
    IanaZone::create_in(name, source).ok()?.to_zone().ok()
}

/// `TZ`: `[:]name`, `[:]/absolute/path/inside/the/zoneinfo/root` (on Unix
/// only), or a POSIX TZ string. Anything else is `None` (and then means
/// UTC).
///
/// Outside Unix no value is a path: one that starts with `/` is neither a
/// zone name nor a POSIX TZ string and so is `None` like any other
/// unusable value. (On Windows it would name a file of the current drive.)
fn from_tz_env(value: &str, source: &TzSource) -> Option<TimeZone> {
    let value = value.strip_prefix(':').unwrap_or(value);
    if value.is_empty() || value.len() > MAX_ENV_VALUE {
        return None;
    }
    #[cfg(unix)]
    if value.starts_with('/') {
        return from_absolute_path(Path::new(value), source);
    }
    if let Some(zone) = named(value, source) {
        return Some(zone);
    }
    IanaZone::from_posix_tz(value).ok()?.to_zone().ok()
}

/// An absolute path is accepted only when it resolves to a file inside the
/// zoneinfo root; the zone is then loaded by the name the path spells.
#[cfg(unix)]
fn from_absolute_path(path: &Path, source: &TzSource) -> Option<TimeZone> {
    let root = fs::canonicalize(db::fs_root(source)?).ok()?;
    let real = fs::canonicalize(path).ok()?;
    let relative = real.strip_prefix(&root).ok()?;
    let mut name = String::new();
    for component in relative.components() {
        let std::path::Component::Normal(part) = component else {
            return None;
        };
        if !name.is_empty() {
            name.push('/');
        }
        name.push_str(part.to_str()?);
    }
    named(&name, source)
}

/// `/etc/localtime` as a symbolic link: the name is what follows the last
/// `zoneinfo/` of the target.
///
/// When the target does not spell a name that way (a chain of links, such
/// as `/etc/localtime -> /etc/alternatives/localtime -> …/zoneinfo/X`),
/// the chain is followed to the file it ends at; if that file lies inside
/// the zoneinfo directory of the source, the rest of its path is the name.
#[cfg(unix)]
fn from_localtime_link(localtime: &Path, source: &TzSource) -> Option<TimeZone> {
    let target = fs::read_link(localtime).ok()?;
    let direct = target
        .to_str()
        .filter(|text| text.len() <= MAX_ENV_VALUE)
        .and_then(|text| text.rsplit_once(ZONEINFO_MARKER))
        .and_then(|(_, name)| named(name, source));
    match direct {
        Some(zone) => Some(zone),
        // Canonicalization resolves every link (the system bounds the
        // length of the chain) and the result must lie inside the root.
        None => from_absolute_path(localtime, source),
    }
}

/// `/etc/timezone` (Debian): the first line is the name.
#[cfg(unix)]
fn from_etc_timezone(timezone: &Path, source: &TzSource) -> Option<TimeZone> {
    let bytes = db::read_bounded(timezone, MAX_ENV_VALUE).ok()?;
    let text = std::str::from_utf8(&bytes).ok()?;
    named(text.lines().next()?.trim(), source)
}

/// `/etc/localtime` as a TZif file whose name is not known.
#[cfg(unix)]
fn from_localtime_bytes(localtime: &Path) -> Option<TimeZone> {
    let bytes = db::read_bounded(localtime, MAX_TZIF_FILE).ok()?;
    IanaZone::from_tzif_bytes(UNKNOWN_ZONE, &bytes)
        .ok()?
        .to_zone()
        .ok()
}

fn current() -> TimeZone {
    detect_system_zone(&crate::settings::ctx().tz_source).0
}

impl SystemZone {
    /// Luxon `SystemZone.instance`.
    ///
    /// ```
    /// use xtime::{SystemZone, Zone};
    /// assert!(SystemZone::instance().equals(&SystemZone));
    /// ```
    pub fn instance() -> SystemZone {
        SystemZone
    }

    /// How the system zone was found (extension).
    ///
    /// With `TzSource::Embedded` nothing is looked at (no environment
    /// variable, no file): the answer is
    /// [`SystemZoneDetection::Disabled`] and the system zone is UTC. Set a
    /// default zone to get another one.
    ///
    /// ```
    /// use xtime::{SystemZone, SystemZoneDetection, Zone};
    /// let how = SystemZone::detection();
    /// if matches!(
    ///     how,
    ///     SystemZoneDetection::FallbackUtc
    ///         | SystemZoneDetection::TzEnvUnusable
    ///         | SystemZoneDetection::Disabled
    /// ) {
    ///     assert_eq!(SystemZone::instance().name(), "UTC");
    /// }
    /// ```
    ///
    /// A `TZ` variable that is set decides alone. When its value names no
    /// usable zone the system zone is UTC
    /// ([`SystemZoneDetection::TzEnvUnusable`]), as in the C library;
    /// `/etc/localtime` is not consulted.
    ///
    /// `/etc/localtime` and `/etc/timezone` are read on Unix only, and
    /// only there may `TZ` hold the path of a file inside the zoneinfo
    /// directory. On other platforms the system zone is `TZ` (a zone name
    /// or a POSIX TZ string) or UTC; the zone setting of Windows is not
    /// read.
    pub fn detection() -> SystemZoneDetection {
        detect_system_zone(&crate::settings::ctx().tz_source).1
    }
}

impl Zone for SystemZone {
    fn kind(&self) -> ZoneKind {
        ZoneKind::System
    }

    fn name(&self) -> String {
        current().name()
    }

    /// The name of the detected zone as it prints in an ISO bracket.
    fn iana_name(&self) -> String {
        current().iana_name()
    }

    /// The name of the detected zone as it prints in an ISO bracket at
    /// `ts`: the numeric offset when the system zone is only known by a
    /// POSIX TZ string or by the bytes of `/etc/localtime`.
    fn iana_name_at(&self, ts: i64) -> String {
        current().iana_name_at(ts)
    }

    fn is_universal(&self) -> bool {
        false
    }

    fn offset_seconds(&self, ts: i64) -> i32 {
        current().offset_seconds(ts)
    }

    fn offset_name(&self, ts: i64, format: OffsetNameFormat, locale: &Locale) -> Option<String> {
        current().offset_name(ts, format, locale)
    }

    /// Every system zone equals every other system zone, as in Luxon.
    fn equals(&self, other: &dyn Zone) -> bool {
        other.kind() == ZoneKind::System
    }

    fn resolve_local(&self, local_ms: i64) -> LocalResolution {
        current().resolve_local(local_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::super::db::testdir::TempDir;
    use super::super::tzif::testdata::v1;
    use super::*;
    use SystemZoneDetection as How;

    /// A zoneinfo directory with two zones, and an `etc` directory beside it.
    struct Host {
        root: TempDir,
        etc: TempDir,
    }

    impl Host {
        fn new() -> Host {
            let root = TempDir::new("zoneinfo");
            root.write("Europe/Paris", &v1(&[], &[(3600, 0, "CET")]));
            root.write("Asia/Tokyo", &v1(&[], &[(32_400, 0, "JST")]));
            Host {
                root,
                etc: TempDir::new("etc"),
            }
        }

        fn source(&self) -> TzSource {
            TzSource::Dir(self.root.path().to_path_buf())
        }

        fn detect(&self, tz: Option<&str>) -> (String, i32, How) {
            let tz = match tz {
                Some(value) => TzEnv::Value(value.to_string()),
                None => TzEnv::Unset,
            };
            let (zone, how) = self.detect_env(&tz);
            assert_ne!(zone.kind(), ZoneKind::System);
            (zone.name(), zone.offset_seconds(0), how)
        }

        /// The detection of this platform: on Unix with the two files of
        /// the `etc` directory, elsewhere without any file.
        fn detect_env(&self, tz: &TzEnv) -> (TimeZone, How) {
            self.detect_in(tz, &self.source())
        }

        /// [`Host::detect_env`] with another source than the directory.
        fn detect_in(&self, tz: &TzEnv, source: &TzSource) -> (TimeZone, How) {
            #[cfg(unix)]
            {
                detect_with(
                    tz,
                    source,
                    &self.etc.path().join("localtime"),
                    &self.etc.path().join("timezone"),
                )
            }
            #[cfg(not(unix))]
            {
                detect_without_files(tz, source)
            }
        }
    }

    #[test]
    fn falls_back_to_utc() {
        let host = Host::new();
        assert_eq!(host.detect(None), ("UTC".to_string(), 0, How::FallbackUtc));
    }

    #[test]
    fn tz_names_and_posix_strings() {
        let host = Host::new();
        assert_eq!(
            host.detect(Some("Europe/Paris")),
            ("Europe/Paris".to_string(), 3600, How::TzEnv)
        );
        assert_eq!(
            host.detect(Some(":asia/tokyo")),
            ("Asia/Tokyo".to_string(), 32_400, How::TzEnv)
        );
        assert_eq!(
            host.detect(Some("EST5EDT,M3.2.0,M11.1.0")),
            ("EST5EDT,M3.2.0,M11.1.0".to_string(), -18_000, How::TzEnv)
        );
        assert_eq!(
            host.detect(Some("<+0545>-5:45")),
            ("<+0545>-5:45".to_string(), 20_700, How::TzEnv)
        );
    }

    /// Review finding 8: a `TZ` that is set but unusable means UTC, as in
    /// the C library, and `/etc/localtime` is not consulted.
    #[test]
    fn hostile_tz_values_are_ignored() {
        let host = Host::new();
        let long = "A".repeat(MAX_ENV_VALUE + 1);
        let long_path = format!("/{}", "a/".repeat(2000));
        for value in [
            "",
            ":",
            "::",
            "../../etc/passwd",
            "/etc/passwd",
            "/etc/shadow",
            "/dev/zero",
            "/",
            "/proc/self/environ",
            "Europe/../../../etc/passwd",
            "Europe/Paris/../../../../etc/passwd",
            "C:\\Windows",
            "Nowhere/Land",
            "localtime",
            "posix/Europe/Paris",
            "EST",
            "EST5EDT,garbage",
            "\u{202e}Europe/Paris",
            "Europe/Paris\n",
            "Europe/Paris ",
            "$(reboot)",
            "`id`",
            "%s%s%s%n",
            long.as_str(),
            long_path.as_str(),
        ] {
            assert_eq!(
                host.detect(Some(value)),
                ("UTC".to_string(), 0, How::TzEnvUnusable),
                "{:?}",
                value.chars().take(40).collect::<String>()
            );
        }
        // A value that could not even be read (empty, not UTF-8, too
        // long) is the same case.
        let (zone, how) = host.detect_env(&TzEnv::Unusable);
        assert_eq!((zone.name().as_str(), how), ("UTC", How::TzEnvUnusable));
        // Nothing else is looked at then: a usable /etc/timezone and
        // /etc/localtime do not win over the unusable TZ.
        host.etc.write("timezone", b"Asia/Tokyo\n");
        host.etc.write("localtime", &v1(&[], &[(-3600, 0, "XXX")]));
        #[cfg(unix)]
        assert_eq!(host.detect(None).2, How::EtcTimezone);
        for tz in [TzEnv::Unusable, TzEnv::Value("Nowhere/Land".to_string())] {
            let (zone, how) = host.detect_env(&tz);
            assert_eq!((zone.name().as_str(), how), ("UTC", How::TzEnvUnusable));
        }
    }

    /// Outside Unix the detection is `TZ`, then UTC: files named
    /// `localtime` and `timezone` decide nothing, wherever they are.
    #[cfg(not(unix))]
    #[test]
    fn no_file_names_the_zone_outside_unix() {
        let host = Host::new();
        host.etc.write("timezone", b"Asia/Tokyo\n");
        host.etc.write("localtime", &v1(&[], &[(-3600, 0, "XXX")]));
        assert_eq!(host.detect(None), ("UTC".to_string(), 0, How::FallbackUtc));
        for source in [TzSource::Auto, TzSource::System, host.source()] {
            assert_eq!(
                detect_without_files(&TzEnv::Unset, &source),
                (TimeZone::UTC, How::FallbackUtc),
                "{source:?}"
            );
        }
        // TZ is still read.
        assert_eq!(
            host.detect(Some("Asia/Tokyo")),
            ("Asia/Tokyo".to_string(), 32_400, How::TzEnv)
        );
        assert_eq!(
            detect_without_files(&TzEnv::Unset, &TzSource::Embedded),
            (TimeZone::UTC, How::Disabled)
        );
    }

    /// On Windows a `TZ` value is never a path. Before 2026.11.1 a value
    /// that starts with `/` was resolved against the current drive, so it
    /// could name a file inside the zoneinfo directory; a path with a
    /// drive never was one.
    #[cfg(windows)]
    #[test]
    fn windows_tz_values_are_not_paths() {
        let host = Host::new();
        let inside = host.root.path().join("Asia").join("Tokyo");
        assert!(inside.is_file());
        let with_drive = inside.to_str().unwrap().to_string();
        // `C:\dir\Asia\Tokyo` as `/dir/Asia/Tokyo`: the same file while the
        // current directory is on the drive of the temporary directory.
        let (_, rooted) = with_drive.split_once(':').unwrap();
        let rooted = rooted.replace('\\', "/");
        assert!(rooted.starts_with('/'));
        for value in [
            rooted.clone(),
            format!(":{rooted}"),
            rooted.replace('/', "\\"),
            with_drive.clone(),
            with_drive.replace('\\', "/"),
            format!(":{with_drive}"),
            format!(r"\\?\{with_drive}"),
            "/etc/localtime".to_string(),
            "/usr/share/zoneinfo/Asia/Tokyo".to_string(),
            r"\\server\share\zoneinfo\Asia\Tokyo".to_string(),
        ] {
            assert_eq!(
                host.detect(Some(&value)),
                ("UTC".to_string(), 0, How::TzEnvUnusable),
                "{value:?}"
            );
            assert!(from_tz_env(&value, &TzSource::Auto).is_none(), "{value:?}");
            assert!(
                from_tz_env(&value, &TzSource::System).is_none(),
                "{value:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn absolute_tz_paths_must_stay_in_the_root() {
        let host = Host::new();
        let inside = host.root.path().join("Asia/Tokyo");
        assert_eq!(
            host.detect(Some(inside.to_str().unwrap())),
            ("Asia/Tokyo".to_string(), 32_400, How::TzEnv)
        );
        let with_colon = format!(":{}", inside.display());
        assert_eq!(host.detect(Some(&with_colon)).2, How::TzEnv);
        // A real TZif file outside the root is not accepted.
        let outside = host.etc.write("Stray", &v1(&[], &[(60, 0, "XXX")]));
        assert_eq!(
            host.detect(Some(outside.to_str().unwrap())).2,
            How::TzEnvUnusable
        );
        // Leaving through `..` is seen after canonicalization.
        let sneaky = format!("{}/Asia/../../{}", host.root.path().display(), "etc/passwd");
        assert_eq!(host.detect(Some(&sneaky)).2, How::TzEnvUnusable);
        // The embedded source accepts no paths at all.
        let (zone, how) = detect_with(
            &TzEnv::Value(inside.to_str().unwrap().to_string()),
            &TzSource::Embedded,
            Path::new("/nonexistent/localtime"),
            Path::new("/nonexistent/timezone"),
        );
        assert_eq!((zone.name().as_str(), how), ("UTC", How::Disabled));
    }

    #[cfg(unix)]
    #[test]
    fn localtime_link() {
        use std::os::unix::fs::symlink;
        let host = Host::new();
        let link = host.etc.path().join("localtime");
        // Only the text after "zoneinfo/" matters, as on a real system.
        symlink("/usr/share/zoneinfo/Europe/Paris", &link).unwrap();
        assert_eq!(
            host.detect(None),
            ("Europe/Paris".to_string(), 3600, How::LocaltimeLink)
        );
        // TZ wins over the link, also when it is unusable.
        assert_eq!(host.detect(Some("Asia/Tokyo")).2, How::TzEnv);
        assert_eq!(host.detect(Some("../nope")).2, How::TzEnvUnusable);
        // Hostile targets are ignored.
        for target in [
            "/usr/share/zoneinfo/../../etc/passwd",
            "/usr/share/zoneinfo//etc/passwd",
            "/usr/share/zoneinfo/Nowhere/Land",
            "/usr/share/zoneinfo/",
            "/etc/passwd",
            "zoneinfo/posix/Europe/Paris",
        ] {
            fs::remove_file(&link).unwrap();
            symlink(target, &link).unwrap();
            assert_eq!(host.detect(None).2, How::FallbackUtc, "{target}");
        }
    }

    /// Suspected finding S2: a chain of links that ends inside the
    /// zoneinfo directory names the zone, whatever the links are called.
    #[cfg(unix)]
    #[test]
    fn localtime_link_chain() {
        use std::os::unix::fs::symlink;
        let host = Host::new();
        let link = host.etc.path().join("localtime");
        let hop = host.etc.path().join("alternative");
        symlink(host.root.path().join("Asia/Tokyo"), &hop).unwrap();
        symlink(&hop, &link).unwrap();
        assert_eq!(
            host.detect(None),
            ("Asia/Tokyo".to_string(), 32_400, How::LocaltimeLink)
        );
        // A direct link whose text has no "zoneinfo/" in it.
        fs::remove_file(&link).unwrap();
        symlink(host.root.path().join("Europe/Paris"), &link).unwrap();
        assert_eq!(
            host.detect(None),
            ("Europe/Paris".to_string(), 3600, How::LocaltimeLink)
        );
        // A chain that ends outside the directory names nothing.
        let stray = host.etc.write("Stray", &v1(&[], &[(60, 0, "XXX")]));
        fs::remove_file(&hop).unwrap();
        fs::remove_file(&link).unwrap();
        symlink(&stray, &hop).unwrap();
        symlink(&hop, &link).unwrap();
        // (The bytes are still usable, without a name.)
        assert_eq!(
            host.detect(None),
            (UNKNOWN_ZONE.to_string(), 60, How::LocaltimeBytes)
        );
        // A loop ends nowhere.
        fs::remove_file(&hop).unwrap();
        symlink(&link, &hop).unwrap();
        assert_eq!(host.detect(None).2, How::FallbackUtc);
    }

    #[cfg(unix)]
    #[test]
    fn etc_timezone_file() {
        let host = Host::new();
        host.etc.write("timezone", b"Asia/Tokyo\n# comment\n");
        assert_eq!(
            host.detect(None),
            ("Asia/Tokyo".to_string(), 32_400, How::EtcTimezone)
        );
        for content in [
            &b"../../etc/passwd\n"[..],
            b"\n",
            b"",
            b"\xff\xfe\n",
            b"Nowhere/Land\n",
            b"/etc/passwd",
        ] {
            host.etc.write("timezone", content);
            assert_eq!(host.detect(None).2, How::FallbackUtc);
        }
        host.etc.write("timezone", &vec![b'A'; MAX_ENV_VALUE + 1]);
        assert_eq!(host.detect(None).2, How::FallbackUtc);
    }

    #[cfg(unix)]
    #[test]
    fn localtime_bytes() {
        let host = Host::new();
        host.etc.write("localtime", &v1(&[], &[(-3600, 0, "XXX")]));
        assert_eq!(
            host.detect(None),
            (UNKNOWN_ZONE.to_string(), -3600, How::LocaltimeBytes)
        );
        host.etc.write("localtime", b"garbage");
        assert_eq!(host.detect(None).2, How::FallbackUtc);
        host.etc.write("localtime", &vec![0u8; MAX_TZIF_FILE + 1]);
        assert_eq!(host.detect(None).2, How::FallbackUtc);
    }

    #[test]
    fn embedded_source_reads_no_files() {
        let host = Host::new();
        host.etc.write("timezone", b"Asia/Tokyo\n");
        host.etc.write("localtime", &v1(&[], &[(-3600, 0, "XXX")]));
        let (zone, how) = host.detect_in(&TzEnv::Unset, &TzSource::Embedded);
        assert_eq!((zone.name().as_str(), how), ("UTC", How::Disabled));
        // C5: no TZ value is honoured either, whatever it holds.
        for tz in [
            "EST5",
            "Europe/Paris",
            "EST5EDT,M3.2.0,M11.1.0",
            "/etc/passwd",
        ] {
            let (zone, how) = host.detect_in(&TzEnv::Value(tz.to_string()), &TzSource::Embedded);
            assert_eq!((zone.name().as_str(), how), ("UTC", How::Disabled), "{tz}");
        }
        // The public path returns before the environment is looked at and
        // leaves nothing in the detection cache.
        assert_eq!(
            detect_system_zone(&TzSource::Embedded),
            (TimeZone::UTC, How::Disabled)
        );
        assert!(
            read_lock(&DETECTED)
                .iter()
                .all(|(key, ..)| key.source != TzSource::Embedded)
        );
    }

    #[test]
    fn system_zone_surface() {
        let zone = SystemZone::instance();
        assert_eq!(zone.kind(), ZoneKind::System);
        assert!(zone.equals(&TimeZone::system()));
        assert!(!zone.equals(&TimeZone::UTC));
        let (detected, how) = detect_system_zone(&TzSource::Embedded);
        assert_eq!(detect_system_zone(&TzSource::Embedded).1, how);
        assert_ne!(detected.kind(), ZoneKind::System);
        let offset = zone.offset_seconds(0);
        assert!(offset.abs() < 100 * 3600);
        let _ = zone.resolve_local(0);
        let _ = SystemZone::detection();
        reset_detection();
        assert_eq!(detect_system_zone(&TzSource::Embedded).1, how);
    }
}
