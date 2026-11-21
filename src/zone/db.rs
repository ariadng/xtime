// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP1
//! Zone database access: sources, the zone-name check, path safety and the
//! zone cache.
//!
//! Rules this file keeps:
//!
//! - A name reaches the file system or the embedded index only after
//!   [`validate_zone_name`] accepted it.
//! - A file is read only when its canonical path lies under the canonical
//!   root, it is a regular file, and it is no larger than `MAX_TZIF_FILE`.
//!   These checks are made on the name before the file is opened and again
//!   on the open handle (`verify_opened`); the bytes are read through that
//!   handle only.
//! - `TzSource::Embedded` reads no file and no environment variable.
//! - The cache lock is never held while a file is read or data is parsed,
//!   and nothing is dropped while it is held.
//! - Only successful loads are cached, under the canonical name that was
//!   resolved, and the cache stops growing at `MAX_ZONE_CACHE` entries.
//! - A request in another spelling than the canonical one is remembered in
//!   a second, equally bounded map from the exact spelling asked for to the
//!   canonical name it resolved to. Entries are per source and per exact
//!   spelling, so a file whose name differs from another only in case is
//!   never served under the other's name.

use super::iana::TzInfo;
use super::{TzDataSource, TzSource, embedded, tzif};
use crate::error::TzDataError;
use crate::limits::{MAX_TZIF_FILE, MAX_ZONE_CACHE, MAX_ZONE_COMPONENTS, MAX_ZONE_NAME};
use crate::util::{env_var, read_lock, write_lock};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, RwLock};

/// Bytes in one `/`-separated component of a zone name.
const MAX_COMPONENT: usize = 64;
/// Directory entries examined in one directory.
const MAX_DIR_ENTRIES: usize = 4096;
/// Directory entries examined in one listing of a whole tree.
const MAX_LIST_ENTRIES: usize = 16_384;

/// Where the system keeps compiled zone files, in order of preference.
#[cfg(unix)]
const SYSTEM_ROOTS: &[&str] = &[
    "/usr/share/zoneinfo",
    "/usr/lib/zoneinfo",
    "/usr/share/lib/zoneinfo",
    "/etc/zoneinfo",
];
/// Only Unix keeps compiled zone files in known places. Elsewhere there is
/// no such place, and the Unix paths must not be tried: on Windows a path
/// with a root but no drive (`/usr/share/zoneinfo`) names a directory of
/// the current drive, which any user may create.
#[cfg(not(unix))]
const SYSTEM_ROOTS: &[&str] = &[];

/// What a successful load yields: canonical name, data, origin.
type Loaded = (Arc<str>, Arc<TzInfo>, TzDataSource);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum SourceKind {
    Auto,
    System,
    Embedded,
    Dir,
}

/// Cache key: the source (with the directory it reads), then the canonical
/// name of the zone exactly as the source spells it. A request in another
/// case is first resolved to that spelling (see [`load_zone`]), so two
/// files whose names differ only in case never share an entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    kind: SourceKind,
    /// The directory of `TzSource::Dir`, or the value of `TZDIR` for the
    /// sources that honour it.
    dir: Option<PathBuf>,
    name: String,
}

static CACHE: LazyLock<RwLock<HashMap<CacheKey, Loaded>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Spellings that are not canonical: the key holds the source and the exact
/// text that was asked for, the value the canonical name it resolved to
/// (which is then looked up in [`CACHE`]). At most `MAX_ZONE_CACHE` entries;
/// emptied by [`reset_cache`]. An entry is only ever written after the
/// source itself resolved that exact spelling, and it is used only while
/// the zone it names is still cached, so it answers exactly what a fresh
/// resolution answered when the zone was loaded.
static ALIASES: LazyLock<RwLock<HashMap<CacheKey, String>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// The single choke point for zone names: strict character set, no `..`, no
/// absolute paths, no NUL, length and component caps, reserved names
/// refused. Must pass before any file or index access.
pub(crate) fn validate_zone_name(name: &str) -> Result<(), TzDataError> {
    if name.is_empty() || name.len() > MAX_ZONE_NAME {
        return Err(TzDataError::InvalidName);
    }
    let mut components = 0usize;
    for component in name.split('/') {
        components = components.saturating_add(1);
        if components > MAX_ZONE_COMPONENTS
            || component.is_empty()
            || component.len() > MAX_COMPONENT
            || component.starts_with(['.', '-'])
            || !component
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
            || is_device_name(component)
        {
            return Err(TzDataError::InvalidName);
        }
    }
    // Files of a zoneinfo directory that are not zones, and the trees that
    // repeat every zone (`posix/`) or count leap seconds (`right/`).
    // `Factory` is the placeholder zone of the database ("-00", no zone
    // chosen); ICU and Luxon refuse it too.
    let lower = name.to_ascii_lowercase();
    let reserved = matches!(
        lower.as_str(),
        "localtime" | "posixrules" | "leapseconds" | "posix" | "right" | "factory"
    ) || lower.starts_with("posix/")
        || lower.starts_with("right/")
        || lower.ends_with(".tab")
        || lower.ends_with(".zi")
        || lower.ends_with(".list");
    if reserved {
        return Err(TzDataError::InvalidName);
    }
    Ok(())
}

/// `true` for the names Windows reserves for devices in every directory:
/// `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, in any case,
/// with or without an extension (`nul.txt` is the device too). No zone has
/// such a name; they are refused on every platform so that a name means
/// the same everywhere.
fn is_device_name(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or(component);
    if stem.eq_ignore_ascii_case("con")
        || stem.eq_ignore_ascii_case("prn")
        || stem.eq_ignore_ascii_case("aux")
        || stem.eq_ignore_ascii_case("nul")
    {
        return true;
    }
    let mut bytes = stem.bytes();
    let prefix =
        [bytes.next(), bytes.next(), bytes.next()].map(|b| b.map(|b| b.to_ascii_lowercase()));
    let numbered = matches!(
        prefix,
        [Some(b'c'), Some(b'o'), Some(b'm')] | [Some(b'l'), Some(b'p'), Some(b't')]
    );
    numbered && matches!(bytes.next(), Some(b'1'..=b'9')) && bytes.next().is_none()
}

/// `TZDIR` when it is an absolute path (on Windows: an absolute path on a
/// drive, see [`tzdir_from`]). The value is hostile until proven otherwise:
/// it is only ever used as a directory to look zone names up in.
pub(crate) fn tzdir_env() -> Option<PathBuf> {
    tzdir_from(env_var("TZDIR"))
}

/// The directory a value of `TZDIR` names, or `None` when the value is to
/// be treated as if the variable were not set. Nothing is read here: the
/// text of the path decides.
///
/// A relative path is refused on every platform. On Windows the path must
/// also start with a drive letter and a root (`C:\zoneinfo`,
/// `C:/zoneinfo`). Everything else is refused there:
///
/// - `\\server\share\…` and `\\?\UNC\…`, which would make the program open
///   a connection to that server;
/// - the device and verbatim forms (`\\.\…`, `\\?\…`);
/// - `\zoneinfo` and `/zoneinfo`, which name a directory of whatever drive
///   is current, and `C:zoneinfo`, which names one under the current
///   directory of drive `C:`.
fn tzdir_from(value: Option<String>) -> Option<PathBuf> {
    let path = PathBuf::from(value?);
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let mut components = path.components();
        let on_a_drive = matches!(
            components.next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))
        );
        if !on_a_drive || components.next() != Some(Component::RootDir) {
            return None;
        }
    }
    path.is_absolute().then_some(path)
}

/// The system zoneinfo directory: `TZDIR` when it is an existing directory,
/// else the first standard location that exists (there are standard
/// locations on Unix only).
fn system_root(tzdir: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = tzdir.filter(|p| p.is_dir()) {
        return Some(dir.to_path_buf());
    }
    SYSTEM_ROOTS
        .iter()
        .map(Path::new)
        .find(|p| p.is_dir())
        .map(Path::to_path_buf)
}

/// The directory a source reads zone files from, if it reads any.
pub(crate) fn fs_root(source: &TzSource) -> Option<PathBuf> {
    match source {
        TzSource::Auto | TzSource::System => system_root(tzdir_env().as_deref()),
        TzSource::Dir(dir) => Some(dir.clone()),
        TzSource::Embedded => None,
    }
}

fn io_error(e: &io::Error) -> TzDataError {
    match e.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => TzDataError::NotFound,
        kind => TzDataError::Io(kind),
    }
}

/// Opens a file for reading. Where the flag is known for the target, the
/// file is opened with `O_NONBLOCK`, so that opening a FIFO that was put in
/// place of a zone file returns at once (and is then refused as "not a
/// regular file") instead of waiting for a writer. The flag changes nothing
/// for a regular file.
fn open_for_reading(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    // 0o4000 is O_NONBLOCK in the Linux `asm-generic/fcntl.h`, which these
    // architectures use unchanged (checked against the kernel headers).
    // Other Linux architectures (mips, sparc, alpha, parisc) and other
    // systems have other values and get no flag.
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "x86_64",
            target_arch = "x86",
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "riscv64"
        )
    ))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(0o4000);
    }
    options.open(path)
}

/// Opens a regular file of at most `max` bytes and returns the handle with
/// its metadata. Anything else (directory, FIFO, device, larger file) is
/// refused: by name before opening, so that a special file is not opened
/// at all in the ordinary case, and again on the open handle, which is
/// what counts.
fn open_regular(path: &Path, max: usize) -> Result<(fs::File, fs::Metadata), TzDataError> {
    let limit = u64::try_from(max).unwrap_or(u64::MAX);
    let check = |meta: &fs::Metadata| {
        if !meta.is_file() {
            Err(TzDataError::NotFound)
        } else if meta.len() > limit {
            Err(TzDataError::TooLarge)
        } else {
            Ok(())
        }
    };
    check(&fs::metadata(path).map_err(|e| io_error(&e))?)?;
    let file = open_for_reading(path).map_err(|e| io_error(&e))?;
    let meta = file.metadata().map_err(|e| io_error(&e))?;
    check(&meta)?;
    Ok((file, meta))
}

/// Reads at most `max` bytes from an open file; a longer file is refused.
fn read_handle(file: fs::File, max: usize) -> Result<Vec<u8>, TzDataError> {
    let limit = u64::try_from(max).unwrap_or(u64::MAX);
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| io_error(&e))?;
    if bytes.len() > max {
        return Err(TzDataError::TooLarge);
    }
    Ok(bytes)
}

/// Reads a regular file of at most `max` bytes. Anything else (directory,
/// FIFO, device, larger file) is refused before or while reading.
///
/// Only the system-zone detection of Unix reads files outside a zoneinfo
/// directory, so there is no such read on other platforms.
#[cfg(unix)]
pub(crate) fn read_bounded(path: &Path, max: usize) -> Result<Vec<u8>, TzDataError> {
    let (file, _) = open_regular(path, max)?;
    read_handle(file, max)
}

/// Checks that the handle that was opened under the name `real` is a file
/// inside `root`. `root` and `real` are canonical paths.
///
/// The name was checked before the file was opened, but the directory may
/// have changed in between (a link swapped in). So the handle is compared
/// with the name once more:
///
/// - the name must still be canonical, lie under the root, and be a regular
///   file itself, not a link;
/// - on Unix, the device and inode of the handle must be those of the name;
/// - on Linux, the path the kernel records for the handle must lie under
///   the root.
fn verify_opened(
    root: &Path,
    real: &Path,
    file: &fs::File,
    opened: &fs::Metadata,
) -> Result<(), TzDataError> {
    let denied = || TzDataError::Io(io::ErrorKind::PermissionDenied);
    let again = fs::canonicalize(real).map_err(|e| io_error(&e))?;
    if again != real || !again.starts_with(root) {
        return Err(denied());
    }
    let named = fs::symlink_metadata(real).map_err(|e| io_error(&e))?;
    if !named.file_type().is_file() {
        return Err(denied());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if named.dev() != opened.dev() || named.ino() != opened.ino() {
            return Err(denied());
        }
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        // Without /proc this check is skipped; the inode check stands.
        let link = format!("/proc/self/fd/{}", file.as_raw_fd());
        if let Ok(actual) = fs::read_link(link) {
            if !actual.starts_with(root) {
                return Err(denied());
            }
        }
    }
    let _ = (file, opened);
    Ok(())
}

/// Opens the regular file `real` (a canonical path) of at most `max` bytes
/// and verifies that what was opened lies inside the canonical `root`.
fn open_inside(root: &Path, real: &Path, max: usize) -> Result<fs::File, TzDataError> {
    let (file, meta) = open_regular(real, max)?;
    verify_opened(root, real, &file, &meta)?;
    Ok(file)
}

/// Finds the entry of `dir` whose name equals `wanted` ignoring ASCII case.
/// An exact match wins; among several inexact ones the smallest name wins,
/// so the answer does not depend on the order of the directory.
fn find_entry(dir: &Path, wanted: &str) -> Result<String, TzDataError> {
    let entries = fs::read_dir(dir).map_err(|e| io_error(&e))?;
    let mut best: Option<String> = None;
    for entry in entries.take(MAX_DIR_ENTRIES) {
        let Ok(entry) = entry else {
            continue;
        };
        let file_name = entry.file_name();
        let Some(found) = file_name.to_str() else {
            continue;
        };
        if found == wanted {
            return Ok(found.to_string());
        }
        if found.eq_ignore_ascii_case(wanted) && best.as_deref().is_none_or(|b| found < b) {
            best = Some(found.to_string());
        }
    }
    best.ok_or(TzDataError::NotFound)
}

/// A zone that was located in a source but not read yet.
enum Found {
    /// A file: canonical root, canonical path, canonical zone name.
    File {
        root: PathBuf,
        real: PathBuf,
        canonical: String,
    },
    /// An entry of the embedded database.
    Embedded {
        canonical: &'static str,
        bytes: &'static [u8],
    },
}

impl Found {
    /// The name of the zone as the source spells it.
    fn canonical(&self) -> &str {
        match self {
            Found::File { canonical, .. } => canonical,
            Found::Embedded { canonical, .. } => canonical,
        }
    }

    /// Reads and parses the zone.
    fn load(self) -> Result<Loaded, TzDataError> {
        match self {
            Found::File {
                root,
                real,
                canonical,
            } => {
                let file = open_inside(&root, &real, MAX_TZIF_FILE)?;
                let bytes = read_handle(file, MAX_TZIF_FILE)?;
                let info = tzif::parse_tzif(&bytes)?;
                Ok((canonical.into(), Arc::new(info), TzDataSource::System))
            }
            Found::Embedded { canonical, bytes } => {
                let info = tzif::parse_tzif(bytes)?;
                Ok((canonical.into(), Arc::new(info), TzDataSource::Embedded))
            }
        }
    }
}

/// Locates a zone in a directory. `name` has passed `validate_zone_name`.
fn find_in_dir(root: &Path, name: &str) -> Result<Found, TzDataError> {
    let root = match fs::canonicalize(root) {
        Ok(path) if path.is_dir() => path,
        _ => return Err(TzDataError::NoDatabase),
    };
    // Canonical casing: follow the components as the directory spells them
    // (at most MAX_ZONE_COMPONENTS directory reads).
    let mut path = root.clone();
    let mut canonical = String::with_capacity(name.len());
    for component in name.split('/').take(MAX_ZONE_COMPONENTS) {
        // A linked directory must not lead out of the root either.
        let here = fs::canonicalize(&path).map_err(|e| io_error(&e))?;
        if !here.starts_with(&root) {
            return Err(TzDataError::Io(io::ErrorKind::PermissionDenied));
        }
        let found = find_entry(&here, component)?;
        if !canonical.is_empty() {
            canonical.push('/');
        }
        canonical.push_str(&found);
        path.push(found);
    }
    // The directory may spell a component in a way the grammar refuses.
    validate_zone_name(&canonical)?;
    // Symbolic links may lead anywhere: the real path must stay inside.
    // The open handle is checked again in `Found::load`.
    let real = fs::canonicalize(&path).map_err(|e| io_error(&e))?;
    if !real.starts_with(&root) {
        return Err(TzDataError::Io(io::ErrorKind::PermissionDenied));
    }
    Ok(Found::File {
        root,
        real,
        canonical,
    })
}

/// Locates a zone in the embedded database.
fn find_embedded(name: &str) -> Result<Found, TzDataError> {
    if !embedded::is_available() {
        return Err(TzDataError::NoDatabase);
    }
    let (canonical, bytes) = embedded::find(name).ok_or(TzDataError::NotFound)?;
    Ok(Found::Embedded { canonical, bytes })
}

/// Loads (or fetches from the cache) a zone by name from a source. Returns
/// the canonical name, the data and where it came from.
///
/// The cache is keyed by the canonical name. A request that is spelled
/// exactly like a cached canonical name is answered from the cache at
/// once. Any other spelling is first located in the source (directory
/// listings or the embedded index, no file read), which yields the
/// canonical name; the cache is then asked for that name before the file
/// is read. So what a name resolves to never depends on what was loaded
/// before, also in a directory whose entries differ only in case.
///
/// The canonical name a spelling resolved to is remembered per exact
/// spelling (see [`ALIASES`]), so that `america/new_york` lists the
/// directories once and not on every call.
///
/// `TzSource::Auto` asks the system directory first and falls back to the
/// embedded database only when the system has no such zone
/// (`NotFound`) or no database at all (`NoDatabase`). Any other failure of
/// the system file (malformed, too large, unreadable, outside the root) is
/// returned as it is: a damaged installation is reported, not papered over.
pub(crate) fn load_zone(
    name: &str,
    source: &TzSource,
) -> Result<(Arc<str>, Arc<TzInfo>, TzDataSource), TzDataError> {
    validate_zone_name(name)?;
    // The embedded source reads no environment variable.
    let (kind, dir) = match source {
        TzSource::Auto => (SourceKind::Auto, tzdir_env()),
        TzSource::System => (SourceKind::System, tzdir_env()),
        TzSource::Embedded => (SourceKind::Embedded, None),
        TzSource::Dir(dir) => (SourceKind::Dir, Some(dir.clone())),
    };
    let root = match source {
        TzSource::Auto | TzSource::System => system_root(dir.as_deref()),
        TzSource::Dir(root) => Some(root.clone()),
        TzSource::Embedded => None,
    };
    load_zone_from(name, &kind, dir.as_deref(), root.as_deref())
}

/// [`load_zone`] with the source taken apart: its kind, the directory part
/// of the cache key, and the directory to read (if the kind reads one).
/// `name` has passed `validate_zone_name`.
fn load_zone_from(
    name: &str,
    kind: &SourceKind,
    dir: Option<&Path>,
    root: Option<&Path>,
) -> Result<Loaded, TzDataError> {
    let key_for = |name: &str| CacheKey {
        kind: kind.clone(),
        dir: dir.map(Path::to_path_buf),
        name: name.to_string(),
    };
    let requested = key_for(name);
    let cached = read_lock(&CACHE).get(&requested).cloned();
    if let Some(hit) = cached {
        return Ok(hit);
    }
    // A spelling that was resolved before: straight to its canonical name.
    let alias = read_lock(&ALIASES).get(&requested).cloned();
    if let Some(canonical) = alias {
        let cached = read_lock(&CACHE).get(&key_for(&canonical)).cloned();
        if let Some(hit) = cached {
            return Ok(hit);
        }
    }

    // No lock is held while a source is searched, read or parsed.
    let load = |found: Found| -> Result<Loaded, TzDataError> {
        let key = key_for(found.canonical());
        let other_spelling = found.canonical() != name;
        let cached = if other_spelling {
            read_lock(&CACHE).get(&key).cloned()
        } else {
            None
        };
        let loaded = match cached {
            Some(hit) => hit,
            None => {
                let loaded = found.load()?;
                let displaced =
                    insert_capped(&mut write_lock(&CACHE), key, &loaded, MAX_ZONE_CACHE);
                // Dropped after the lock is released.
                drop(displaced);
                loaded
            }
        };
        if other_spelling {
            remember_alias(
                &mut write_lock(&ALIASES),
                requested.clone(),
                &loaded.0,
                MAX_ZONE_CACHE,
            );
        }
        Ok(loaded)
    };
    let in_root = || -> Result<Loaded, TzDataError> {
        let root = root.ok_or(TzDataError::NoDatabase)?;
        load(find_in_dir(root, name)?)
    };
    match kind {
        SourceKind::Embedded => load(find_embedded(name)?),
        SourceKind::Dir | SourceKind::System => in_root(),
        SourceKind::Auto => match in_root() {
            Ok(loaded) => Ok(loaded),
            Err(TzDataError::NotFound | TzDataError::NoDatabase) if embedded::is_available() => {
                load(find_embedded(name)?)
            }
            Err(system_error) => Err(system_error),
        },
    }
}

/// Remembers which canonical name a spelling resolved to, unless the map
/// is full; a full map simply stops growing.
fn remember_alias(
    aliases: &mut HashMap<CacheKey, String>,
    requested: CacheKey,
    canonical: &str,
    cap: usize,
) {
    if aliases.len() < cap || aliases.contains_key(&requested) {
        aliases.insert(requested, canonical.to_string());
    }
}

/// Stores a loaded zone unless the cache is full; a full cache simply
/// stops growing. Returns the entry that was replaced, for the caller to
/// drop once the lock is released.
fn insert_capped(
    cache: &mut HashMap<CacheKey, Loaded>,
    key: CacheKey,
    value: &Loaded,
    cap: usize,
) -> Option<Loaded> {
    if cache.len() < cap || cache.contains_key(&key) {
        cache.insert(key, value.clone())
    } else {
        None
    }
}

/// `true` when the file (a canonical path inside the canonical `root`)
/// starts with the TZif magic.
fn has_tzif_magic(root: &Path, path: &Path) -> bool {
    let Ok(file) = open_inside(root, path, MAX_TZIF_FILE) else {
        return false;
    };
    let mut magic = Vec::with_capacity(4);
    file.take(4).read_to_end(&mut magic).is_ok() && magic == b"TZif"
}

/// Collects the zone names under a directory: an iterative walk, at most
/// `MAX_ZONE_COMPONENTS` levels deep and `MAX_LIST_ENTRIES` entries in all.
fn list_dir(root: &Path, out: &mut BTreeSet<String>) {
    let Ok(root) = fs::canonicalize(root) else {
        return;
    };
    let mut pending: Vec<(PathBuf, String, usize)> = vec![(root.clone(), String::new(), 1)];
    let mut budget = MAX_LIST_ENTRIES;
    while let Some((dir, prefix, depth)) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.take(MAX_DIR_ENTRIES) {
            if budget == 0 {
                return;
            }
            budget = budget.saturating_sub(1);
            let Ok(entry) = entry else {
                continue;
            };
            let file_name = entry.file_name();
            let Some(part) = file_name.to_str() else {
                continue;
            };
            let name = if prefix.is_empty() {
                part.to_string()
            } else {
                format!("{prefix}/{part}")
            };
            if validate_zone_name(&name).is_err() {
                continue;
            }
            let path = entry.path();
            // Links are followed, but never out of the root.
            let Ok(real) = fs::canonicalize(&path) else {
                continue;
            };
            if !real.starts_with(&root) {
                continue;
            }
            if real.is_dir() {
                if depth < MAX_ZONE_COMPONENTS && entry.file_type().is_ok_and(|t| t.is_dir()) {
                    pending.push((path, name, depth.saturating_add(1)));
                }
            } else if has_tzif_magic(&root, &real) {
                out.insert(name);
            }
        }
    }
}

/// Names of the zones a source offers: the first `max` in byte order.
///
/// Every name the source has (at most `MAX_LIST_ENTRIES` directory entries
/// and the whole embedded index) is collected before the list is cut, so
/// which names a short list holds does not depend on the order in which
/// the file system returns directory entries.
pub(crate) fn list_zones(source: &TzSource, max: usize) -> Vec<String> {
    let mut found = BTreeSet::new();
    if let Some(root) = fs_root(source) {
        list_dir(&root, &mut found);
    }
    if matches!(source, TzSource::Auto | TzSource::Embedded) {
        found.extend(embedded::names(usize::MAX).into_iter().map(str::to_string));
    }
    found.into_iter().take(max).collect()
}

/// Empties the zone cache and forgets the detected system zone.
pub(crate) fn reset_cache() {
    let old = std::mem::take(&mut *write_lock(&CACHE));
    // Dropped after the lock is released.
    drop(old);
    let old_aliases = std::mem::take(&mut *write_lock(&ALIASES));
    drop(old_aliases);
    super::system::reset_detection();
}

#[cfg(test)]
pub(crate) mod testdir {
    //! Temporary zoneinfo directories for the unit tests.

    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT: AtomicU32 = AtomicU32::new(0);

    /// A directory under the system temp directory, removed on drop.
    pub(crate) struct TempDir(pub PathBuf);

    impl TempDir {
        pub(crate) fn new(tag: &str) -> TempDir {
            let path = std::env::temp_dir().join(format!(
                "xtime-unit-{tag}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }

        pub(crate) fn path(&self) -> &Path {
            &self.0
        }

        /// Writes a file, creating its parent directories.
        pub(crate) fn write(&self, rel: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, bytes).unwrap();
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tzif::testdata::v1;
    use super::testdir::TempDir;
    use super::*;

    #[test]
    fn accepts_real_names() {
        for name in [
            "UTC",
            "America/New_York",
            "America/Argentina/Buenos_Aires",
            "America/Port-au-Prince",
            "Etc/GMT+12",
            "Etc/GMT-14",
            "EST5EDT",
            "GB-Eire",
            "a/b/c/d",
            "W-SU",
        ] {
            assert_eq!(validate_zone_name(name), Ok(()), "{name}");
        }
    }

    #[test]
    fn rejects_hostile_names() {
        let long = "a".repeat(256);
        let long_component = format!("A/{}", "b".repeat(65));
        for name in [
            "",
            "/",
            "/etc/passwd",
            "../../etc/passwd",
            "..",
            ".",
            "America/../../etc/passwd",
            "America/./New_York",
            "America//New_York",
            "America/New_York/",
            "/America/New_York",
            "America\\New_York",
            "C:\\Windows\\System32",
            "C:/Windows",
            "America/New York",
            "America/New_York\0",
            "America\0/New_York",
            "America/New_York\n",
            " UTC",
            "UTC ",
            "a/b/c/d/e",
            ".hidden",
            "America/.hidden",
            "-rf",
            "Etc/-1",
            "~root",
            "$HOME",
            "a*",
            "a?b",
            "Zürich",
            "Europe/Zu\u{308}rich",
            "localtime",
            "LocalTime",
            "posixrules",
            "leapseconds",
            "posix",
            "right",
            "posix/America/New_York",
            "POSIX/UTC",
            "right/UTC",
            "zone.tab",
            "zone1970.tab",
            "tzdata.zi",
            "leap-seconds.list",
            "Europe/x.TAB",
            "Factory",
            "factory",
            long.as_str(),
            long_component.as_str(),
        ] {
            assert_eq!(
                validate_zone_name(name),
                Err(TzDataError::InvalidName),
                "{name:?}"
            );
        }
        assert_eq!(validate_zone_name(&"a".repeat(64)), Ok(()));
    }

    #[test]
    fn hostile_names_never_reach_a_source() {
        for source in [
            TzSource::Auto,
            TzSource::System,
            TzSource::Embedded,
            TzSource::Dir("/".into()),
        ] {
            for name in [
                "../../etc/passwd",
                "/etc/passwd",
                "etc/../passwd",
                "localtime",
            ] {
                assert_eq!(
                    load_zone(name, &source).map(|_| ()),
                    Err(TzDataError::InvalidName),
                    "{name} in {source:?}"
                );
            }
        }
    }

    fn sample() -> Vec<u8> {
        v1(&[], &[(3600, 0, "CET")])
    }

    #[test]
    fn loads_from_a_directory_with_canonical_case() {
        let dir = TempDir::new("case");
        dir.write("Europe/Paris", &sample());
        dir.write("UTC", &v1(&[], &[(0, 0, "UTC")]));
        let source = TzSource::Dir(dir.path().to_path_buf());
        let (name, info, origin) = load_zone("europe/PARIS", &source).unwrap();
        assert_eq!(&*name, "Europe/Paris");
        assert_eq!(info.offset_at(0).utoff, 3600);
        assert_eq!(origin, TzDataSource::System);
        // The second load is served from the cache: same allocation.
        let (_, again, _) = load_zone("Europe/Paris", &source).unwrap();
        assert!(Arc::ptr_eq(&info, &again));
        assert_eq!(
            load_zone("Europe/Berlin", &source).map(|_| ()),
            Err(TzDataError::NotFound)
        );
        // A directory is not a zone; a file is not a directory.
        assert_eq!(
            load_zone("Europe", &source).map(|_| ()),
            Err(TzDataError::NotFound)
        );
        assert_eq!(
            load_zone("UTC/x", &source).map(|_| ()),
            Err(TzDataError::NotFound)
        );
        assert_eq!(
            list_zones(&source, 10),
            vec!["Europe/Paris".to_string(), "UTC".to_string()]
        );
        assert_eq!(list_zones(&source, 1).len(), 1);
    }

    #[test]
    fn failures_are_not_cached() {
        let dir = TempDir::new("retry");
        let source = TzSource::Dir(dir.path().to_path_buf());
        assert!(load_zone("Late/Zone", &source).is_err());
        dir.write("Late/Zone", &sample());
        assert!(load_zone("Late/Zone", &source).is_ok());
        // A malformed file is an error, and stays one only while it is bad.
        dir.write("Bad", b"TZif but not really");
        assert!(matches!(
            load_zone("Bad", &source),
            Err(TzDataError::Malformed(_))
        ));
        dir.write("Bad", &sample());
        assert!(load_zone("Bad", &source).is_ok());
    }

    #[test]
    fn oversized_and_missing_directories() {
        let dir = TempDir::new("big");
        dir.write("Big", &vec![0u8; MAX_TZIF_FILE + 1]);
        let source = TzSource::Dir(dir.path().to_path_buf());
        assert_eq!(
            load_zone("Big", &source).map(|_| ()),
            Err(TzDataError::TooLarge)
        );
        let nowhere = TzSource::Dir(dir.path().join("does-not-exist"));
        assert_eq!(
            load_zone("UTC", &nowhere).map(|_| ()),
            Err(TzDataError::NoDatabase)
        );
        assert!(list_zones(&nowhere, 10).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_may_not_leave_the_root() {
        use std::os::unix::fs::symlink;
        let outside = TempDir::new("outside");
        let secret = outside.write("secret", &sample());
        outside.write("dir/Zone", &sample());
        let dir = TempDir::new("root");
        dir.write("Real", &sample());
        symlink(&secret, dir.path().join("Escape")).unwrap();
        symlink(outside.path().join("dir"), dir.path().join("EscapeDir")).unwrap();
        symlink(dir.path().join("Real"), dir.path().join("Alias")).unwrap();
        symlink("/dev/zero", dir.path().join("Zero")).unwrap();
        symlink(dir.path().join("Loop"), dir.path().join("Loop")).unwrap();
        let source = TzSource::Dir(dir.path().to_path_buf());
        // A link that stays inside is fine and keeps its own name.
        assert_eq!(&*load_zone("alias", &source).unwrap().0, "Alias");
        for name in ["Escape", "EscapeDir/Zone", "Zero", "Loop"] {
            assert!(load_zone(name, &source).is_err(), "{name}");
        }
        assert_eq!(
            load_zone("Escape", &source).map(|_| ()),
            Err(TzDataError::Io(io::ErrorKind::PermissionDenied))
        );
        assert_eq!(
            list_zones(&source, 10),
            vec!["Alias".to_string(), "Real".to_string()]
        );
    }

    #[cfg(unix)]
    #[test]
    fn special_files_are_refused() {
        assert_eq!(
            read_bounded(Path::new("/dev/zero"), 16),
            Err(TzDataError::NotFound)
        );
        assert_eq!(read_bounded(Path::new("/"), 16), Err(TzDataError::NotFound));
    }

    #[test]
    fn embedded_source() {
        let result = load_zone("europe/paris", &TzSource::Embedded);
        if embedded::is_available() {
            let (name, _, origin) = result.unwrap();
            assert_eq!(&*name, "Europe/Paris");
            assert_eq!(origin, TzDataSource::Embedded);
            assert_eq!(
                load_zone("Fantasia/Castle", &TzSource::Embedded).map(|_| ()),
                Err(TzDataError::NotFound)
            );
            assert!(list_zones(&TzSource::Embedded, 5000).len() > 400);
        } else {
            assert_eq!(result.map(|_| ()), Err(TzDataError::NoDatabase));
            assert!(list_zones(&TzSource::Embedded, 10).is_empty());
        }
    }

    /// Review finding 5: `Auto` must not hide a damaged system file behind
    /// the embedded data.
    #[test]
    fn auto_reports_a_damaged_system_file() {
        let dir = TempDir::new("auto");
        dir.write("Europe/Paris", b"TZif but not really");
        dir.write("Asia/Tokyo", &sample());
        let auto = |name: &str| {
            load_zone_from(name, &SourceKind::Auto, Some(dir.path()), Some(dir.path()))
        };
        // The file is there and broken: that is the answer, with or
        // without an embedded database.
        assert!(matches!(
            auto("Europe/Paris"),
            Err(TzDataError::Malformed(_))
        ));
        dir.write("Big", &vec![0u8; MAX_TZIF_FILE + 1]);
        assert_eq!(auto("Big").map(|_| ()), Err(TzDataError::TooLarge));
        // A good system file wins.
        assert_eq!(auto("Asia/Tokyo").unwrap().2, TzDataSource::System);
        // Only "not there" falls back to the embedded database.
        let missing = auto("Europe/London");
        let nowhere = dir.path().join("does-not-exist");
        let no_database = load_zone_from(
            "Europe/London",
            &SourceKind::Auto,
            Some(&nowhere),
            Some(&nowhere),
        );
        if embedded::is_available() {
            assert_eq!(missing.unwrap().2, TzDataSource::Embedded);
            assert_eq!(no_database.unwrap().2, TzDataSource::Embedded);
        } else {
            assert_eq!(missing.map(|_| ()), Err(TzDataError::NotFound));
            assert_eq!(no_database.map(|_| ()), Err(TzDataError::NoDatabase));
        }
    }

    /// Review finding 6: another spelling is resolved through the
    /// directory once, then answered from the alias map.
    #[test]
    fn other_spellings_are_remembered() {
        let dir = TempDir::new("alias");
        dir.write("Europe/Paris", &sample());
        let source = TzSource::Dir(dir.path().to_path_buf());
        let key = |name: &str| CacheKey {
            kind: SourceKind::Dir,
            dir: Some(dir.path().to_path_buf()),
            name: name.to_string(),
        };
        assert!(!read_lock(&ALIASES).contains_key(&key("europe/PARIS")));
        let (name, first, _) = load_zone("europe/PARIS", &source).unwrap();
        assert_eq!(&*name, "Europe/Paris");
        assert_eq!(
            read_lock(&ALIASES)
                .get(&key("europe/PARIS"))
                .map(String::as_str),
            Some("Europe/Paris")
        );
        // The canonical spelling needs no alias.
        assert!(!read_lock(&ALIASES).contains_key(&key("Europe/Paris")));
        // The remembered spelling is answered without the directory: the
        // file is gone, the answer is the cached zone.
        std::fs::remove_file(dir.path().join("Europe/Paris")).unwrap();
        let (name, again, _) = load_zone("europe/PARIS", &source).unwrap();
        assert_eq!(&*name, "Europe/Paris");
        assert!(Arc::ptr_eq(&first, &again));
        // A spelling that was never resolved still goes to the directory.
        assert_eq!(
            load_zone("EUROPE/paris", &source).map(|_| ()),
            Err(TzDataError::NotFound)
        );
    }

    #[test]
    fn alias_map_is_capped() {
        let key = |i: usize| CacheKey {
            kind: SourceKind::Dir,
            dir: None,
            name: format!("zone{i}"),
        };
        let mut aliases = HashMap::new();
        for i in 0..10 {
            remember_alias(&mut aliases, key(i), "Zone", 4);
        }
        assert_eq!(aliases.len(), 4);
        remember_alias(&mut aliases, key(0), "Other", 4);
        assert_eq!(aliases.get(&key(0)).map(String::as_str), Some("Other"));
    }

    /// Suspected finding S4: a short list holds the first names in order,
    /// whatever order the directory is read in.
    #[test]
    fn short_lists_are_the_first_names_in_order() {
        let dir = TempDir::new("order");
        for name in ["Zulu", "Mike", "Alpha", "Echo/One", "Bravo"] {
            dir.write(name, &sample());
        }
        let source = TzSource::Dir(dir.path().to_path_buf());
        assert_eq!(list_zones(&source, 2), vec!["Alpha", "Bravo"]);
        assert_eq!(list_zones(&source, 3), vec!["Alpha", "Bravo", "Echo/One"]);
    }

    #[test]
    fn cache_is_capped() {
        let dir = TempDir::new("cap");
        dir.write("Zone", &sample());
        let loaded = load_zone("Zone", &TzSource::Dir(dir.path().to_path_buf())).unwrap();
        let key = |i: usize| CacheKey {
            kind: SourceKind::Dir,
            dir: None,
            name: format!("zone{i}"),
        };
        let mut cache = HashMap::new();
        for i in 0..10 {
            insert_capped(&mut cache, key(i), &loaded, 4);
        }
        assert_eq!(cache.len(), 4);
        assert!(cache.contains_key(&key(3)));
        assert!(!cache.contains_key(&key(4)));
    }

    #[test]
    fn relative_tzdir_is_unset() {
        for value in [
            "",
            ".",
            "zoneinfo",
            "./zoneinfo",
            "../zoneinfo",
            "usr/share/zoneinfo",
        ] {
            assert_eq!(tzdir_from(Some(value.to_string())), None, "{value:?}");
        }
        assert_eq!(tzdir_from(None), None);
        let dir = TempDir::new("tzdir");
        let value = dir.path().to_str().unwrap().to_string();
        assert_eq!(tzdir_from(Some(value)).as_deref(), Some(dir.path()));
    }

    #[cfg(unix)]
    #[test]
    fn unix_tzdir_is_any_absolute_path() {
        for value in ["/usr/share/zoneinfo", "/", "//server/share/zoneinfo"] {
            assert_eq!(
                tzdir_from(Some(value.to_string())),
                Some(PathBuf::from(value)),
                "{value:?}"
            );
        }
    }

    /// On Windows `TZDIR` is a directory on a drive or nothing: a network
    /// path would make the program connect to a server, and a path without
    /// a drive names a directory of whatever drive is current.
    #[cfg(windows)]
    #[test]
    fn windows_tzdir_must_be_on_a_drive() {
        for value in [
            // UNC, in both spellings of the separator.
            r"\\server\share\zoneinfo",
            r"\\server\share",
            "//server/share/zoneinfo",
            r"\\127.0.0.1\c$\zoneinfo",
            r"\\?\UNC\server\share\zoneinfo",
            r"\\.\UNC\server\share\zoneinfo",
            // Verbatim and device paths.
            r"\\?\C:\zoneinfo",
            r"\\.\C:\zoneinfo",
            r"\\.\pipe\zoneinfo",
            r"\\?\Volume{4c1b02c1-d990-11dc-99ae-806e6f6e6963}\zoneinfo",
            r"\\?\GLOBALROOT\Device\HarddiskVolume1\zoneinfo",
            // A root without a drive: the current drive decides.
            r"\zoneinfo",
            r"\usr\share\zoneinfo",
            "/usr/share/zoneinfo",
            "/",
            r"\",
            // A drive without a root: its current directory decides.
            "C:zoneinfo",
            r"C:usr\share\zoneinfo",
            "C:",
            r"C:..\zoneinfo",
        ] {
            assert_eq!(tzdir_from(Some(value.to_string())), None, "{value:?}");
        }
        for value in [
            r"C:\zoneinfo",
            "c:/zoneinfo",
            r"D:\",
            r"Z:\usr\share\zoneinfo",
        ] {
            assert_eq!(
                tzdir_from(Some(value.to_string())),
                Some(PathBuf::from(value)),
                "{value:?}"
            );
        }
    }

    /// Outside Unix there is no standard zoneinfo directory: without a
    /// usable `TZDIR` the system sources have no directory at all, whatever
    /// lies under `\usr\share\zoneinfo` of the current drive.
    #[cfg(not(unix))]
    #[test]
    fn no_standard_roots_outside_unix() {
        assert!(SYSTEM_ROOTS.is_empty());
        assert_eq!(system_root(None), None);
        let dir = TempDir::new("noroot");
        assert_eq!(system_root(Some(&dir.path().join("missing"))), None);
        assert_eq!(system_root(Some(dir.path())).as_deref(), Some(dir.path()));
        // A system source without a directory finds no file: `System` has
        // no database, `Auto` has the embedded one or none.
        let system = load_zone_from("Europe/Paris", &SourceKind::System, None, None);
        assert_eq!(system.map(|_| ()), Err(TzDataError::NoDatabase));
        match load_zone_from("Europe/Paris", &SourceKind::Auto, None, None) {
            Ok(loaded) => assert_eq!(loaded.2, TzDataSource::Embedded),
            Err(error) => {
                assert!(!embedded::is_available());
                assert_eq!(error, TzDataError::NoDatabase);
            }
        }
    }
}
