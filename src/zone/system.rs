// OWNER: WP1
//! The system zone and its detection (`TZ`, `/etc/localtime`,
//! `/etc/timezone`, then UTC).
//!
//! With `TzSource::Embedded` there is no detection at all: the system zone
//! is UTC and neither the environment nor the file system is touched.
//!
//! Everything read here is hostile until proven otherwise: the value of
//! `TZ`, the target of the `/etc/localtime` link and the text of
//! `/etc/timezone` all go through the zone-name check of `zone::db` or the
//! POSIX TZ parser, and every read is bounded.

use super::{
    IanaZone, LocalResolution, OffsetNameFormat, SystemZoneDetection, TimeZone, ToZone, TzSource,
    Zone, ZoneKind, db,
};
use crate::limits::{MAX_ENV_VALUE, MAX_TZIF_FILE};
use crate::locale::Locale;
use crate::util::{env_var, read_lock, write_lock};
use std::fs;
use std::path::Path;
use std::sync::RwLock;

/// Detection results remembered per `(source, TZ value)`.
const MAX_DETECTIONS: usize = 16;
/// Name of a zone that is only known by the bytes of `/etc/localtime`.
const UNKNOWN_ZONE: &str = "Etc/Unknown";
/// The marker before the zone name in the target of `/etc/localtime`.
const ZONEINFO_MARKER: &str = "zoneinfo/";

type Detected = (TzSource, Option<String>, TimeZone, SystemZoneDetection);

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
/// The answer is remembered for each `(source, TZ value)` until
/// `Settings::reset_caches()`.
///
/// `TzSource::Embedded` is hermetic: nothing is detected, no environment
/// variable and no file is read, and the system zone is UTC.
pub(crate) fn detect_system_zone(source: &TzSource) -> (TimeZone, SystemZoneDetection) {
    if *source == TzSource::Embedded {
        return (TimeZone::UTC, SystemZoneDetection::Disabled);
    }
    let tz = env_var("TZ");
    let cached = read_lock(&DETECTED)
        .iter()
        .find(|(s, t, _, _)| s == source && *t == tz)
        .map(|(_, _, zone, how)| (zone.clone(), *how));
    if let Some(hit) = cached {
        return hit;
    }
    // No lock is held while files are read.
    let (zone, how) = detect_with(
        tz.as_deref(),
        source,
        Path::new("/etc/localtime"),
        Path::new("/etc/timezone"),
    );
    let mut cache = write_lock(&DETECTED);
    let old = if cache.len() >= MAX_DETECTIONS {
        std::mem::take(&mut *cache)
    } else {
        Vec::new()
    };
    cache.push((source.clone(), tz, zone.clone(), how));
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

/// The detection itself, with every input explicit. Never called for
/// `TzSource::Embedded` (see [`detect_system_zone`]); if it were, it would
/// still read nothing.
fn detect_with(
    tz_env: Option<&str>,
    source: &TzSource,
    localtime: &Path,
    timezone: &Path,
) -> (TimeZone, SystemZoneDetection) {
    if *source == TzSource::Embedded {
        return (TimeZone::UTC, SystemZoneDetection::Disabled);
    }
    if let Some(zone) = tz_env.and_then(|value| from_tz_env(value, source)) {
        return (zone, SystemZoneDetection::TzEnv);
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

/// `TZ`: `[:]name`, `[:]/absolute/path/inside/the/zoneinfo/root`, or a POSIX
/// TZ string. Anything else is ignored.
fn from_tz_env(value: &str, source: &TzSource) -> Option<TimeZone> {
    let value = value.strip_prefix(':').unwrap_or(value);
    if value.is_empty() || value.len() > MAX_ENV_VALUE {
        return None;
    }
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
fn from_localtime_link(localtime: &Path, source: &TzSource) -> Option<TimeZone> {
    let target = fs::read_link(localtime).ok()?;
    let text = target.to_str()?;
    if text.len() > MAX_ENV_VALUE {
        return None;
    }
    let (_, name) = text.rsplit_once(ZONEINFO_MARKER)?;
    named(name, source)
}

/// `/etc/timezone` (Debian): the first line is the name.
fn from_etc_timezone(timezone: &Path, source: &TzSource) -> Option<TimeZone> {
    let bytes = db::read_bounded(timezone, MAX_ENV_VALUE).ok()?;
    let text = std::str::from_utf8(&bytes).ok()?;
    named(text.lines().next()?.trim(), source)
}

/// `/etc/localtime` as a TZif file whose name is not known.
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
    /// if matches!(how, SystemZoneDetection::FallbackUtc | SystemZoneDetection::Disabled) {
    ///     assert_eq!(SystemZone::instance().name(), "UTC");
    /// }
    /// ```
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
            let (zone, how) = detect_with(
                tz,
                &self.source(),
                &self.etc.path().join("localtime"),
                &self.etc.path().join("timezone"),
            );
            assert_ne!(zone.kind(), ZoneKind::System);
            (zone.name(), zone.offset_seconds(0), how)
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
                ("UTC".to_string(), 0, How::FallbackUtc),
                "{:?}",
                value.chars().take(40).collect::<String>()
            );
        }
    }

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
            How::FallbackUtc
        );
        // Leaving through `..` is seen after canonicalization.
        let sneaky = format!("{}/Asia/../../{}", host.root.path().display(), "etc/passwd");
        assert_eq!(host.detect(Some(&sneaky)).2, How::FallbackUtc);
        // The embedded source accepts no paths at all.
        let (zone, how) = detect_with(
            Some(inside.to_str().unwrap()),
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
        // TZ wins over the link; a bad TZ falls through to it.
        assert_eq!(host.detect(Some("Asia/Tokyo")).2, How::TzEnv);
        assert_eq!(host.detect(Some("../nope")).2, How::LocaltimeLink);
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
        let (zone, how) = detect_with(
            None,
            &TzSource::Embedded,
            &host.etc.path().join("localtime"),
            &host.etc.path().join("timezone"),
        );
        assert_eq!((zone.name().as_str(), how), ("UTC", How::Disabled));
        // C5: no TZ value is honoured either, whatever it holds.
        for tz in [
            "EST5",
            "Europe/Paris",
            "EST5EDT,M3.2.0,M11.1.0",
            "/etc/passwd",
        ] {
            let (zone, how) = detect_with(
                Some(tz),
                &TzSource::Embedded,
                &host.etc.path().join("localtime"),
                &host.etc.path().join("timezone"),
            );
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
                .all(|(source, ..)| *source != TzSource::Embedded)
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
