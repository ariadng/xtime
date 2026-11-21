// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Settings: process-wide defaults, thread-scoped overrides, and the
//! per-call snapshot [`Ctx`].
//!
//! Three layers, later ones win:
//!
//! 1. built-in defaults (system clock, system zone, `en-US`, cutoff year 60,
//!    earlier-instant disambiguation, automatic tz source);
//! 2. the process-global layer behind an `RwLock`, written by
//!    `Settings::set_*`;
//! 3. the thread-scoped layer pushed by [`Settings::scoped`] and popped when
//!    the guard drops.
//!
//! Every public entry point of the crate calls [`ctx`] once and passes the
//! snapshot down, so one call sees one consistent configuration and no lock
//! is held while user code (a custom clock or zone) runs.

use crate::error::Result;
use crate::limits::MAX_TS;
use crate::locale::numbering::NumberingSystem;
use crate::locale::{Calendar, Locale, WeekSettings, parse_locale_tag};
use crate::options::Disambiguation;
use crate::util::{env_var, read_lock, write_lock};
use crate::zone::Zone as _;
use crate::zone::{TimeZone, ToZone, TzSource, ZoneKind};
use std::cell::{Cell, RefCell};
use std::fmt;
use std::marker::PhantomData;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Source of the current time.
#[derive(Clone)]
pub(crate) enum Clock {
    /// The system clock.
    System,
    /// A constant instant in epoch milliseconds.
    Fixed(i64),
    /// A user function returning epoch milliseconds.
    Custom(Arc<dyn Fn() -> i64 + Send + Sync>),
}

impl fmt::Debug for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Clock::System => f.write_str("System"),
            Clock::Fixed(ms) => write!(f, "Fixed({ms})"),
            Clock::Custom(_) => f.write_str("Custom(..)"),
        }
    }
}

/// How deeply a custom clock may call back into itself (through
/// `Settings::now`, `DateTime::now`, a parser, …) on one thread before the
/// system clock answers instead.
const MAX_CLOCK_DEPTH: u32 = 8;

thread_local! {
    static CLOCK_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Marks one running custom clock on this thread; the count goes down again
/// when it drops, also when the clock panics.
struct ClockCall;

impl ClockCall {
    /// `None` when the custom clocks on this thread are nested too deeply.
    fn enter() -> Option<ClockCall> {
        CLOCK_DEPTH
            .try_with(|depth| {
                let current = depth.get();
                if current >= MAX_CLOCK_DEPTH {
                    return None;
                }
                // current < MAX_CLOCK_DEPTH, so the sum cannot overflow.
                depth.set(current.saturating_add(1));
                Some(ClockCall)
            })
            .ok()
            .flatten()
    }
}

impl Drop for ClockCall {
    fn drop(&mut self) {
        let _ = CLOCK_DEPTH.try_with(|depth| depth.set(depth.get().saturating_sub(1)));
    }
}

fn system_now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_millis()).unwrap_or(i64::MAX),
        Err(e) => i64::try_from(e.duration().as_millis())
            .map(i64::saturating_neg)
            .unwrap_or(i64::MIN),
    }
}

impl Clock {
    /// The current time in epoch milliseconds, clamped to ±`MAX_TS`.
    fn now(&self) -> i64 {
        let raw = match self {
            Clock::System => system_now(),
            Clock::Fixed(ms) => *ms,
            // A clock that asks xtime for the time (directly, or by parsing
            // or building a value) would call itself without end and
            // exhaust the stack. Past a small depth the system clock
            // answers, so the recursion always ends.
            Clock::Custom(f) => match ClockCall::enter() {
                Some(_call) => f(),
                None => system_now(),
            },
        };
        raw.clamp(-MAX_TS, MAX_TS)
    }
}

/// Which Luxon build xtime reproduces where two builds differ (extension).
///
/// xtime follows the upstream source of Luxon (moment/luxon `master` at
/// commit `f427515`), which is later than the published 3.7.2 release
/// (tag commit `4262a38`, what `npm i luxon@3.7.2` installs). The two
/// builds differ in nineteen behaviours (D1 to D19 of
/// `docs/research/luxon-research-audit.md`). This setting chooses the
/// answer xtime gives where both builds have a valid one.
///
/// Set it for the process with [`Settings::set_luxon_reference`] or for
/// the current thread with [`SettingsOverride::luxon_reference`]. It is
/// read when a function is called: a value created under one reference
/// keeps its content when the reference changes later.
///
/// What [`LuxonReference::Release372`] changes:
///
/// | Area | `Master` (default) | `Release372` |
/// |---|---|---|
/// | `Duration::shift_to` | four-pass algorithm with snapping of near-integers | the older "boil down, then normalize" algorithm: `{days: 396}` to years, months, hours has 144 hours, not 24 |
/// | `Duration::shift_to` with an empty set | the duration's own units | the duration unchanged |
/// | `Duration::normalize` | `shift_to` with the own units | sign-factor roll-up with floor, then fractions pushed down: `{minutes: 1, seconds: -0.5}` is `{minutes: 0, seconds: 59.5}` |
/// | `Duration::rescale` | `shift_to_all`, zeros removed | `normalize`, `shift_to_all`, zeros removed |
/// | `Duration::as_unit` | near-integers are snapped | not snapped: one longterm year is 31556951999.999996 ms |
/// | `Duration::to_format`, `DateTime::diff`, `Interval::to_duration`, `Interval::count`, relative formatting, fractional `plus`/`minus` | built on the above | built on the above, so float digits follow the release |
/// | `SignMode::NegativeLargestOnly` with a zero largest unit | `-0:30` | `0:30` |
/// | `Interval::has_same` on an empty interval | compares the two ends | always `true` |
/// | `IsoFormat::Basic` offsets | `-0400` | `-04:00` |
/// | `Interval::from_iso` | the end is read relative to the start (abbreviated ends, inherited offset) | both halves are read on their own: missing parts of the end come from now, `2007-12-14T13:30/15:30` ends today, abbreviated date forms are `Unparsable` |
/// | `DateTime::reconfigure` with week settings | applied | ignored |
/// | `from_format` with `h` and `a` | an hour outside 1 to 12 is an error | accepted: `13:07 PM` is 13:07, `00 AM` is 00:00 |
/// | White space inside a localized name in `from_format` | any white space matches | only a space and U+00A0 are interchangeable |
/// | RFC 2822 zone `UT` | UTC | an error, as every unknown zone name |
/// | IANA zone names | stored in the canonical spelling | stored as typed, and two spellings of one zone are not equal |
///
/// What it does **not** change, because the release throws, returns an
/// invalid object or prints text it cannot read back, or because xtime
/// is stricter on purpose:
///
/// - `DateTime::was_hole` and `IanaZone::normalize_zone` stay available
///   (the release has neither);
/// - `Duration::to_human` with quarters prints months (the release
///   throws);
/// - `Duration::to_iso` never prints exponent notation (the release
///   prints `P1e-7Y`, which no parser reads);
/// - the explanation of a failed `from_http` names the input (the
///   release prints `[object Object]`);
/// - fixed offsets are whole minutes by type;
/// - the security defaults of `docs/plan/deviations.md` (S-1 to S-6):
///   a second `/` in interval text, offset minutes above 59, weekday 0,
///   week 0 and an offset that contradicts a `[Zone]` are errors under
///   both references.
///
/// ```
/// use xtime::{Duration, DurationObject, LuxonReference, Settings, SettingsOverride, Unit};
/// let d = Duration::from_object(DurationObject::new().weeks(5)).unwrap();
/// let units = Unit::Month | Unit::Day;
/// assert_eq!(d.shift_to(units).days(), 7.0);
/// let _guard = Settings::scoped(
///     SettingsOverride::new().luxon_reference(LuxonReference::Release372),
/// );
/// assert_eq!(d.shift_to(units).days(), 5.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum LuxonReference {
    /// moment/luxon `master` at commit `f427515` (the default).
    #[default]
    Master,
    /// The published release 3.7.2 (tag commit `4262a38`).
    Release372,
}

impl LuxonReference {
    /// `true` for [`LuxonReference::Release372`].
    pub(crate) fn is_release(self) -> bool {
        self == LuxonReference::Release372
    }
}

#[derive(Clone)]
struct SettingsData {
    clock: Clock,
    /// `None` means the system zone.
    zone: Option<TimeZone>,
    locale: Option<String>,
    numbering: Option<NumberingSystem>,
    calendar: Option<Calendar>,
    week: Option<WeekSettings>,
    cutoff_year: u8,
    disambiguation: Disambiguation,
    tz_source: TzSource,
    reference: LuxonReference,
}

impl SettingsData {
    const BUILTIN: SettingsData = SettingsData {
        clock: Clock::System,
        zone: None,
        locale: None,
        numbering: None,
        calendar: None,
        week: None,
        cutoff_year: 60,
        disambiguation: Disambiguation::Earlier,
        tz_source: TzSource::Auto,
        reference: LuxonReference::Master,
    };

    fn apply(&mut self, o: &SettingsOverride) {
        if let Some(clock) = &o.clock {
            self.clock = clock.clone();
        }
        if let Some(zone) = &o.zone {
            self.zone = zone.clone();
        }
        if let Some(locale) = &o.locale {
            self.locale = locale.clone();
        }
        if let Some(numbering) = o.numbering {
            self.numbering = numbering;
        }
        if let Some(calendar) = o.calendar {
            self.calendar = calendar;
        }
        if let Some(week) = o.week {
            self.week = week;
        }
        if let Some(cutoff) = o.cutoff_year {
            self.cutoff_year = cutoff;
        }
        if let Some(d) = o.disambiguation {
            self.disambiguation = d;
        }
        if let Some(source) = &o.tz_source {
            self.tz_source = source.clone();
        }
        if let Some(reference) = o.reference {
            self.reference = reference;
        }
    }
}

static GLOBAL: RwLock<SettingsData> = RwLock::new(SettingsData::BUILTIN);

thread_local! {
    /// The active scopes of this thread, oldest first, each with the id of
    /// its guard.
    static SCOPES: RefCell<Vec<(u64, SettingsOverride)>> = const { RefCell::new(Vec::new()) };
    /// The id the next scope of this thread gets. Ids are never reused.
    static NEXT_SCOPE_ID: Cell<u64> = const { Cell::new(1) };
}

/// Most nested scopes that take effect on one thread. A deeper scope is not
/// installed and its guard reports `is_active() == false`, which bounds
/// memory if guards are leaked in a loop.
const MAX_SCOPE_DEPTH: usize = 1024;

/// Runs `change` on the process settings under the write lock and returns
/// what it returns, after the lock is released.
///
/// Every setter hands the value it displaces back through this function,
/// so a user-owned value (a clock closure, a custom zone) is dropped only
/// when no lock is held. Its `Drop` may then use xtime freely.
fn swap_global<T>(change: impl FnOnce(&mut SettingsData) -> T) -> T {
    let mut guard = write_lock(&GLOBAL);
    let displaced = change(&mut guard);
    drop(guard);
    displaced
}

/// The settings in effect for the current thread: global layer plus every
/// active scope. Takes the global read lock only while cloning, and drops
/// nothing while the lock or the scope list is borrowed.
fn effective() -> SettingsData {
    let mut data = read_lock(&GLOBAL).clone();
    // The newest scope that sets a value wins, so one merged override is
    // collected under the borrow (clones only) and applied after it.
    let mut merged = SettingsOverride::default();
    // `try_with` fails only during thread teardown; the global layer is
    // used then.
    let _ = SCOPES.try_with(|scopes| {
        if let Ok(scopes) = scopes.try_borrow() {
            for (_, scope) in scopes.iter().rev() {
                merged.fill_missing_from(scope);
            }
        }
    });
    data.apply(&merged);
    data
}

/// One consistent snapshot of the settings, taken once per public call.
#[derive(Clone, Debug)]
pub(crate) struct Ctx {
    /// Source of "now".
    pub clock: Clock,
    /// The default zone (Luxon `Settings.defaultZone`).
    pub default_zone: TimeZone,
    /// The default locale, when one is set.
    pub default_locale: Option<Locale>,
    /// The default numbering system.
    pub default_numbering: Option<NumberingSystem>,
    /// The default output calendar.
    pub default_calendar: Option<Calendar>,
    /// The default week settings.
    pub default_week: Option<WeekSettings>,
    /// Two-digit years above this are in the 1900s (0..=99).
    pub cutoff_year: u8,
    /// How ambiguous and nonexistent local times are resolved.
    pub disambiguation: Disambiguation,
    /// Where IANA zone data is looked up.
    pub tz_source: TzSource,
    /// Which Luxon build is reproduced where two builds differ.
    pub reference: LuxonReference,
}

impl Ctx {
    /// The current time in epoch milliseconds, clamped to ±`MAX_TS`. Runs
    /// the user's clock function, if any; no lock is held.
    pub(crate) fn now(&self) -> i64 {
        self.clock.now()
    }
}

/// The disambiguation rule in effect for the current thread: the newest
/// scope that sets one, else the process setting. Reads one `Copy` value;
/// nothing is cloned, so `set`, `plus` and `start_of` can ask on every
/// call.
pub(crate) fn disambiguation() -> Disambiguation {
    let scoped = SCOPES
        .try_with(|scopes| {
            let scopes = scopes.try_borrow().ok()?;
            scopes
                .iter()
                .rev()
                .find_map(|(_, scope)| scope.disambiguation)
        })
        .ok()
        .flatten();
    match scoped {
        Some(policy) => policy,
        None => read_lock(&GLOBAL).disambiguation,
    }
}

/// The Luxon reference in effect for the current thread: the newest scope
/// that sets one, else the process setting. Reads one `Copy` value, so
/// the pure `Duration` functions can ask on every call.
pub(crate) fn luxon_reference() -> LuxonReference {
    let scoped = SCOPES
        .try_with(|scopes| {
            let scopes = scopes.try_borrow().ok()?;
            scopes.iter().rev().find_map(|(_, scope)| scope.reference)
        })
        .ok()
        .flatten();
    match scoped {
        Some(reference) => reference,
        None => read_lock(&GLOBAL).reference,
    }
}

/// `true` when the published 3.7.2 release is the reference.
pub(crate) fn release372() -> bool {
    luxon_reference().is_release()
}

/// The settings snapshot for the current call: thread scope, then global,
/// then built-in defaults.
pub(crate) fn ctx() -> Ctx {
    let data = effective();
    Ctx {
        clock: data.clock,
        default_zone: data.zone.unwrap_or_else(TimeZone::system),
        default_locale: data.locale.as_deref().map(Locale::resolve),
        default_numbering: data.numbering,
        default_calendar: data.calendar,
        default_week: data.week,
        cutoff_year: data.cutoff_year,
        disambiguation: data.disambiguation,
        tz_source: data.tz_source,
        reference: data.reference,
    }
}

/// Luxon's `Settings`: process-wide defaults. A namespace; it cannot be
/// constructed.
///
/// Prefer [`Settings::scoped`] in tests and libraries: it affects only the
/// current thread and undoes itself.
///
/// ```
/// use xtime::{Settings, SettingsOverride};
/// let _guard = Settings::scoped(SettingsOverride::new().now(1_594_816_496_789));
/// assert_eq!(Settings::now(), 1_594_816_496_789);
/// ```
pub struct Settings {
    _not_constructible: (),
}

fn cutoff_from_year(year: i32) -> u8 {
    u8::try_from(year.rem_euclid(100)).unwrap_or(0)
}

/// `"en_US.UTF-8"` → `"en-US"`. `None` for `C`, `POSIX` and anything that is
/// not a well-formed tag.
fn locale_from_env_value(value: &str) -> Option<String> {
    let base = value.split(['.', '@']).next().unwrap_or("");
    if base.is_empty() || base.eq_ignore_ascii_case("C") || base.eq_ignore_ascii_case("POSIX") {
        return None;
    }
    let tag = base.replace('_', "-");
    parse_locale_tag(&tag).ok().map(|parsed| parsed.tag)
}

/// The tag stored as a default locale: capped like every locale option,
/// and without a `-u-ca-` calendar xtime does not have. Such a calendar
/// would otherwise make every later parser and constructor fail.
fn default_locale_tag(tag: &str) -> String {
    let capped = crate::options::LocaleOptions::new()
        .locale(tag)
        .locale
        .unwrap_or_default();
    crate::locale::without_unsupported_calendar(&capped)
}

impl Settings {
    /// The current time in epoch milliseconds, from the configured clock,
    /// clamped to the valid range.
    ///
    /// ```
    /// assert!(xtime::Settings::now() > 1_600_000_000_000);
    /// ```
    pub fn now() -> i64 {
        ctx().now()
    }

    /// Replaces the process clock (Luxon `Settings.now = fn`).
    ///
    /// ```no_run
    /// xtime::Settings::set_now(|| 0);
    /// assert_eq!(xtime::Settings::now(), 0);
    /// xtime::Settings::reset_now();
    /// ```
    pub fn set_now(clock: impl Fn() -> i64 + Send + Sync + 'static) {
        let new = Clock::Custom(Arc::new(clock));
        let old = swap_global(|global| std::mem::replace(&mut global.clock, new));
        // No lock is held any more: the old clock's `Drop` may call xtime.
        drop(old);
    }

    /// Restores the system clock.
    ///
    /// ```
    /// xtime::Settings::reset_now();
    /// ```
    pub fn reset_now() {
        let old = swap_global(|global| std::mem::replace(&mut global.clock, Clock::System));
        drop(old);
    }

    /// The default zone (the system zone unless changed).
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride, TimeZone};
    /// let _guard = Settings::scoped(SettingsOverride::new().zone("utc").unwrap());
    /// assert_eq!(Settings::default_zone(), TimeZone::UTC);
    /// ```
    pub fn default_zone() -> TimeZone {
        ctx().default_zone
    }

    /// Sets the process default zone. `"system"` (or any system zone)
    /// restores the built-in default. `"default"` names the default zone
    /// itself and changes nothing, as in Luxon.
    ///
    /// ```no_run
    /// xtime::Settings::set_default_zone("UTC+3").unwrap();
    /// xtime::Settings::set_default_zone("system").unwrap();
    /// ```
    pub fn set_default_zone(zone: impl ToZone) -> Result<()> {
        if zone.__is_default_spec() {
            return Ok(());
        }
        // Resolved before the lock is taken: resolution reads the settings.
        let zone = zone.to_zone()?;
        let stored = if zone.kind() == ZoneKind::System {
            None
        } else {
            Some(zone)
        };
        let old = swap_global(|global| std::mem::replace(&mut global.zone, stored));
        // A custom zone is dropped here, with no lock held.
        drop(old);
        Ok(())
    }

    /// The default locale tag, when one is set. `None` means `en-US`.
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().locale("en-GB"));
    /// assert_eq!(Settings::default_locale().as_deref(), Some("en-GB"));
    /// ```
    pub fn default_locale() -> Option<String> {
        effective().locale
    }

    /// Sets or clears the process default locale.
    ///
    /// A `-u-ca-` calendar that xtime does not have (for example
    /// `ja-u-ca-japanese`) is removed from the tag before it is stored, so
    /// a default locale can never make later calls fail with
    /// `UnsupportedCalendar`. Pass such a tag per call to get the error.
    ///
    /// ```no_run
    /// xtime::Settings::set_default_locale(Some("fr"));
    /// xtime::Settings::set_default_locale(None);
    /// ```
    pub fn set_default_locale(tag: Option<&str>) {
        let stored = tag.map(default_locale_tag);
        let old = swap_global(|global| std::mem::replace(&mut global.locale, stored));
        drop(old);
    }

    /// Sets the process default locale from the environment (`LC_ALL`, then
    /// `LC_TIME`, then `LANG`) and returns the tag that was set (extension).
    /// Nothing changes and `None` is returned when no variable holds a
    /// well-formed locale. xtime never reads the environment for the locale
    /// unless this is called.
    ///
    /// ```no_run
    /// let _ = xtime::Settings::set_default_locale_from_env();
    /// ```
    pub fn set_default_locale_from_env() -> Option<String> {
        let tag = ["LC_ALL", "LC_TIME", "LANG"]
            .into_iter()
            .filter_map(env_var)
            .find_map(|value| locale_from_env_value(&value))?;
        let stored = Some(default_locale_tag(&tag));
        let old = swap_global(|global| std::mem::replace(&mut global.locale, stored.clone()));
        drop(old);
        stored
    }

    /// The default numbering system, when one is set.
    ///
    /// ```
    /// use xtime::{NumberingSystem, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().numbering_system(NumberingSystem::Arab));
    /// assert_eq!(Settings::default_numbering_system(), Some(NumberingSystem::Arab));
    /// ```
    pub fn default_numbering_system() -> Option<NumberingSystem> {
        effective().numbering
    }

    /// Sets or clears the process default numbering system.
    ///
    /// ```no_run
    /// xtime::Settings::set_default_numbering_system(Some(xtime::NumberingSystem::Beng));
    /// ```
    pub fn set_default_numbering_system(ns: Option<NumberingSystem>) {
        swap_global(|global| global.numbering = ns);
    }

    /// The default output calendar, when one is set.
    ///
    /// ```
    /// use xtime::{Calendar, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().output_calendar(Calendar::Buddhist));
    /// assert_eq!(Settings::default_output_calendar(), Some(Calendar::Buddhist));
    /// ```
    pub fn default_output_calendar() -> Option<Calendar> {
        effective().calendar
    }

    /// Sets or clears the process default output calendar.
    ///
    /// ```no_run
    /// xtime::Settings::set_default_output_calendar(Some(xtime::Calendar::Roc));
    /// ```
    pub fn set_default_output_calendar(cal: Option<Calendar>) {
        swap_global(|global| global.calendar = cal);
    }

    /// The default week settings, when set.
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride, WeekSettings};
    /// let _guard = Settings::scoped(SettingsOverride::new().week_settings(WeekSettings::ISO));
    /// assert_eq!(Settings::default_week_settings(), Some(WeekSettings::ISO));
    /// ```
    pub fn default_week_settings() -> Option<WeekSettings> {
        effective().week
    }

    /// Sets or clears the process default week settings.
    ///
    /// ```no_run
    /// xtime::Settings::set_default_week_settings(Some(xtime::WeekSettings::ISO));
    /// ```
    pub fn set_default_week_settings(ws: Option<WeekSettings>) {
        swap_global(|global| global.week = ws);
    }

    /// The cutoff for two-digit years: values above it are read as 19xx,
    /// others as 20xx. Default 60.
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().two_digit_cutoff_year(2050));
    /// assert_eq!(Settings::two_digit_cutoff_year(), 50);
    /// ```
    pub fn two_digit_cutoff_year() -> u8 {
        effective().cutoff_year
    }

    /// Sets the process cutoff year; stored modulo 100, as in Luxon
    /// (`2050` → 50).
    ///
    /// A negative year is stored as its non-negative remainder (`-1` → 99,
    /// so every two-digit year is read as 20xx). Luxon keeps the sign of
    /// JavaScript's `%` there (`-1` stays −1, and every two-digit year is
    /// read as 19xx); a negative cutoff has no sensible meaning in either.
    ///
    /// ```no_run
    /// xtime::Settings::set_two_digit_cutoff_year(70);
    /// ```
    pub fn set_two_digit_cutoff_year(year: i32) {
        let cutoff = cutoff_from_year(year);
        swap_global(|global| global.cutoff_year = cutoff);
    }

    /// Always `true`: xtime reports every failure as an `Err` and has no
    /// "invalid" values, so there is nothing to switch.
    ///
    /// ```
    /// assert!(xtime::Settings::throw_on_invalid());
    /// ```
    pub fn throw_on_invalid() -> bool {
        true
    }

    /// The default rule for ambiguous and nonexistent local times
    /// (extension). See [`Disambiguation`] for where it applies: creation
    /// and parsing use it when the call has no rule of its own; `set`,
    /// `plus`, `minus` and `set_zone_keep_local`, which take no options,
    /// always use it.
    ///
    /// ```
    /// use xtime::{Disambiguation, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().disambiguation(Disambiguation::Later));
    /// assert_eq!(Settings::default_disambiguation(), Disambiguation::Later);
    /// ```
    pub fn default_disambiguation() -> Disambiguation {
        effective().disambiguation
    }

    /// Sets the process default disambiguation rule (extension). With
    /// [`Disambiguation::Reject`], `set`, `plus`, `minus` and
    /// `set_zone_keep_local` return `NonexistentTime` or `AmbiguousTime`
    /// where they would otherwise choose an instant (see
    /// [`Disambiguation`]).
    ///
    /// ```no_run
    /// xtime::Settings::set_default_disambiguation(xtime::Disambiguation::Reject);
    /// ```
    pub fn set_default_disambiguation(d: Disambiguation) {
        swap_global(|global| global.disambiguation = d);
    }

    /// Where IANA zone data is looked up (extension).
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride, TzSource};
    /// let _guard = Settings::scoped(SettingsOverride::new().tz_source(TzSource::Embedded));
    /// assert_eq!(Settings::tz_source(), TzSource::Embedded);
    /// ```
    pub fn tz_source() -> TzSource {
        effective().tz_source
    }

    /// Sets the process tz source (extension).
    ///
    /// ```no_run
    /// xtime::Settings::set_tz_source(xtime::TzSource::Embedded);
    /// ```
    pub fn set_tz_source(src: TzSource) {
        let old = swap_global(|global| std::mem::replace(&mut global.tz_source, src));
        drop(old);
    }

    /// Which Luxon build xtime reproduces where the upstream source and
    /// the published release differ (extension). The default is
    /// [`LuxonReference::Master`].
    ///
    /// ```
    /// use xtime::{LuxonReference, Settings, SettingsOverride};
    /// assert_eq!(LuxonReference::default(), LuxonReference::Master);
    /// let _guard = Settings::scoped(
    ///     SettingsOverride::new().luxon_reference(LuxonReference::Release372),
    /// );
    /// assert_eq!(Settings::luxon_reference(), LuxonReference::Release372);
    /// ```
    pub fn luxon_reference() -> LuxonReference {
        luxon_reference()
    }

    /// Sets the Luxon reference of the process (extension). See
    /// [`LuxonReference`] for what changes.
    ///
    /// ```no_run
    /// xtime::Settings::set_luxon_reference(xtime::LuxonReference::Release372);
    /// ```
    pub fn set_luxon_reference(reference: LuxonReference) {
        swap_global(|global| global.reference = reference);
    }

    /// Luxon `Settings.resetCaches`: empties the zone cache.
    ///
    /// ```
    /// xtime::Settings::reset_caches();
    /// ```
    pub fn reset_caches() {
        crate::zone::IanaZone::reset_cache();
    }

    /// Restores every process setting to its built-in default (extension).
    /// Thread scopes are not touched.
    ///
    /// ```no_run
    /// xtime::Settings::reset();
    /// ```
    pub fn reset() {
        let old = swap_global(|global| std::mem::replace(global, SettingsData::BUILTIN));
        // The old clock and zone are dropped here, with no lock held.
        drop(old);
    }

    /// Overrides settings for the current thread until the returned guard
    /// is dropped (extension). Scopes nest; newer ones win. Each guard
    /// removes only its own scope, in whatever order guards are dropped.
    ///
    /// At most 1 024 scopes can be active on one thread. Past that the
    /// override is not installed and the returned guard reports
    /// [`SettingsGuard::is_active`]` == false`. See [`SettingsGuard`] for
    /// what a leaked guard and a guard held across an `.await` do.
    ///
    /// This is what makes tests deterministic under the parallel test
    /// runner, and what lets a library pin behaviour without touching the
    /// process.
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride};
    /// {
    ///     let _outer = Settings::scoped(SettingsOverride::new().now(1000).locale("en-GB"));
    ///     {
    ///         let _inner = Settings::scoped(SettingsOverride::new().now(2000));
    ///         assert_eq!(Settings::now(), 2000);
    ///         assert_eq!(Settings::default_locale().as_deref(), Some("en-GB"));
    ///     }
    ///     assert_eq!(Settings::now(), 1000);
    /// }
    /// assert_ne!(Settings::now(), 1000);
    /// ```
    pub fn scoped(overrides: SettingsOverride) -> SettingsGuard {
        let mut rejected = Some(overrides);
        let id = SCOPES
            .try_with(|scopes| {
                let mut scopes = scopes.try_borrow_mut().ok()?;
                if scopes.len() >= MAX_SCOPE_DEPTH {
                    return None;
                }
                let id = NEXT_SCOPE_ID
                    .try_with(|next| {
                        let id = next.get();
                        // 2^64 scopes cannot be opened in the life of a thread.
                        next.set(id.saturating_add(1));
                        id
                    })
                    .ok()?;
                scopes.push((id, rejected.take()?));
                Some(id)
            })
            .ok()
            .flatten();
        // An override that was not installed is dropped here, outside the
        // borrow of the scope list.
        drop(rejected);
        SettingsGuard {
            id,
            _not_send: PhantomData,
        }
    }
}

/// A set of setting overrides for [`Settings::scoped`]. Only the settings
/// that were given are overridden.
///
/// ```
/// use xtime::{Settings, SettingsOverride, TzSource};
/// let overrides = SettingsOverride::new()
///     .now(1_594_816_496_789)
///     .tz_source(TzSource::Embedded)
///     .zone("UTC+2")
///     .unwrap()
///     .locale("en-US");
/// let _guard = Settings::scoped(overrides);
/// assert_eq!(Settings::default_zone().to_string(), "UTC+2");
/// ```
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct SettingsOverride {
    clock: Option<Clock>,
    zone: Option<Option<TimeZone>>,
    locale: Option<Option<String>>,
    numbering: Option<Option<NumberingSystem>>,
    calendar: Option<Option<Calendar>>,
    week: Option<Option<WeekSettings>>,
    cutoff_year: Option<u8>,
    disambiguation: Option<Disambiguation>,
    tz_source: Option<TzSource>,
    reference: Option<LuxonReference>,
}

impl fmt::Debug for SettingsOverride {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsOverride")
            .field("clock", &self.clock)
            .field("zone", &self.zone)
            .field("locale", &self.locale)
            .field("numbering", &self.numbering)
            .field("calendar", &self.calendar)
            .field("week", &self.week)
            .field("cutoff_year", &self.cutoff_year)
            .field("disambiguation", &self.disambiguation)
            .field("tz_source", &self.tz_source)
            .field("reference", &self.reference)
            .finish()
    }
}

impl SettingsOverride {
    /// Copies from `older` every value this override does not set. Clones
    /// only; nothing is dropped.
    fn fill_missing_from(&mut self, older: &SettingsOverride) {
        if self.clock.is_none() {
            self.clock.clone_from(&older.clock);
        }
        if self.zone.is_none() {
            self.zone.clone_from(&older.zone);
        }
        if self.locale.is_none() {
            self.locale.clone_from(&older.locale);
        }
        self.numbering = self.numbering.or(older.numbering);
        self.calendar = self.calendar.or(older.calendar);
        self.week = self.week.or(older.week);
        self.cutoff_year = self.cutoff_year.or(older.cutoff_year);
        self.disambiguation = self.disambiguation.or(older.disambiguation);
        if self.tz_source.is_none() {
            self.tz_source.clone_from(&older.tz_source);
        }
        self.reference = self.reference.or(older.reference);
    }

    /// No overrides.
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Every setting pinned to its built-in default (system clock, system
    /// zone, no default locale, cutoff year 60, …), whatever the process
    /// settings are (extension). Further builder calls replace individual
    /// values. Useful as the base of a fully deterministic test scope.
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride};
    /// let _outer = Settings::scoped(SettingsOverride::new().locale("en-GB").two_digit_cutoff_year(10));
    /// let _inner = Settings::scoped(SettingsOverride::builtin().now(0));
    /// assert_eq!(Settings::default_locale(), None);
    /// assert_eq!(Settings::two_digit_cutoff_year(), 60);
    /// assert_eq!(Settings::now(), 0);
    /// ```
    pub fn builtin() -> Self {
        let d = SettingsData::BUILTIN;
        SettingsOverride {
            clock: Some(d.clock),
            zone: Some(d.zone),
            locale: Some(d.locale),
            numbering: Some(d.numbering),
            calendar: Some(d.calendar),
            week: Some(d.week),
            cutoff_year: Some(d.cutoff_year),
            disambiguation: Some(d.disambiguation),
            tz_source: Some(d.tz_source),
            reference: Some(d.reference),
        }
    }

    /// Pins the clock to a constant instant (epoch milliseconds).
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().now(42));
    /// assert_eq!(Settings::now(), 42);
    /// ```
    #[must_use]
    pub fn now(mut self, epoch_millis: i64) -> Self {
        self.clock = Some(Clock::Fixed(epoch_millis));
        self
    }

    /// Replaces the clock with a function returning epoch milliseconds. Its
    /// result is clamped to the valid range.
    ///
    /// The clock may use xtime itself. If it asks for the current time
    /// again (directly, or through a parser or constructor that fills
    /// missing fields from "now"), the nested calls are answered by the
    /// system clock after eight levels, so the recursion ends.
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().clock(|| i64::MAX));
    /// assert_eq!(Settings::now(), 8_640_000_000_000_000);
    /// ```
    #[must_use]
    pub fn clock(mut self, clock: impl Fn() -> i64 + Send + Sync + 'static) -> Self {
        self.clock = Some(Clock::Custom(Arc::new(clock)));
        self
    }

    /// Overrides the default zone. The zone is resolved here, with the tz
    /// source already set on this override (if any), so call
    /// [`SettingsOverride::tz_source`] first. A zone that cannot be
    /// resolved is an `Err`. `"system"` selects the system zone.
    /// `"default"` names the default zone itself: the override is left as
    /// it is (the system zone after [`SettingsOverride::builtin`], no
    /// override of the zone after [`SettingsOverride::new`]).
    ///
    /// ```
    /// use xtime::SettingsOverride;
    /// assert!(SettingsOverride::new().zone("UTC-8").is_ok());
    /// assert!(SettingsOverride::new().zone("Not/AZone!").is_err());
    /// ```
    pub fn zone(mut self, zone: impl ToZone) -> Result<Self> {
        if zone.__is_default_spec() {
            return Ok(self);
        }
        let resolved = {
            let source_scope = self
                .tz_source
                .clone()
                .map(|source| Settings::scoped(SettingsOverride::new().tz_source(source)));
            // Past the scope depth cap the tz source would not be in
            // effect, and the zone would be looked up somewhere else.
            if source_scope
                .as_ref()
                .is_some_and(|scope| !scope.is_active())
            {
                return Err(crate::error::Error::InvalidArgument(
                    "too many nested settings scopes on this thread".to_string(),
                ));
            }
            zone.to_zone()?
        };
        self.zone = Some(if resolved.kind() == ZoneKind::System {
            None
        } else {
            Some(resolved)
        });
        Ok(self)
    }

    /// Overrides the default locale. A `-u-ca-` calendar xtime does not
    /// have is removed from the tag, as in
    /// [`Settings::set_default_locale`].
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().locale("en-GB");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.locale = Some(Some(default_locale_tag(tag)));
        self
    }

    /// Overrides the default numbering system.
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().numbering_system(xtime::NumberingSystem::Latn);
    /// ```
    #[must_use]
    pub fn numbering_system(mut self, ns: NumberingSystem) -> Self {
        self.numbering = Some(Some(ns));
        self
    }

    /// Overrides the default output calendar.
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().output_calendar(xtime::Calendar::Gregory);
    /// ```
    #[must_use]
    pub fn output_calendar(mut self, cal: Calendar) -> Self {
        self.calendar = Some(Some(cal));
        self
    }

    /// Overrides the default week settings.
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().week_settings(xtime::WeekSettings::ISO);
    /// ```
    #[must_use]
    pub fn week_settings(mut self, ws: WeekSettings) -> Self {
        self.week = Some(Some(ws));
        self
    }

    /// Overrides the two-digit cutoff year (stored modulo 100; a negative
    /// year as its non-negative remainder, see
    /// [`Settings::set_two_digit_cutoff_year`]).
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().two_digit_cutoff_year(70);
    /// ```
    #[must_use]
    pub fn two_digit_cutoff_year(mut self, year: i32) -> Self {
        self.cutoff_year = Some(cutoff_from_year(year));
        self
    }

    /// Overrides the default disambiguation rule.
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().disambiguation(xtime::Disambiguation::Later);
    /// ```
    #[must_use]
    pub fn disambiguation(mut self, d: Disambiguation) -> Self {
        self.disambiguation = Some(d);
        self
    }

    /// Overrides where IANA zone data is looked up.
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().tz_source(xtime::TzSource::Embedded);
    /// ```
    #[must_use]
    pub fn tz_source(mut self, src: TzSource) -> Self {
        self.tz_source = Some(src);
        self
    }

    /// Overrides which Luxon build is reproduced where the upstream
    /// source and the published release differ. See [`LuxonReference`].
    ///
    /// ```
    /// use xtime::{LuxonReference, SettingsOverride};
    /// let _ = SettingsOverride::new().luxon_reference(LuxonReference::Release372);
    /// ```
    #[must_use]
    pub fn luxon_reference(mut self, reference: LuxonReference) -> Self {
        self.reference = Some(reference);
        self
    }
}

/// Undoes a [`Settings::scoped`] override when dropped. Not `Send`: it
/// belongs to the thread that created it.
///
/// Each guard removes exactly its own scope, whatever the order in which
/// guards are dropped; the scopes of other live guards stay in effect.
///
/// Three things to know:
///
/// - **Depth cap.** At most 1 024 scopes are active on one thread. A scope
///   past the cap is not installed; its guard is inert and
///   [`SettingsGuard::is_active`] returns `false`.
/// - **Leaked guards.** `std::mem::forget(guard)` leaves the override in
///   effect on that thread for as long as the thread lives. On a thread
///   pool this reaches whatever runs on the thread next.
/// - **Async code.** The override belongs to the thread, not to a task. A
///   guard held across an `.await` on a single-threaded executor is seen by
///   every other task that runs on that thread in the meantime. Do not
///   hold a guard across an `.await`; pass options per call instead.
///
/// ```
/// use xtime::{Settings, SettingsOverride};
/// let guard = Settings::scoped(SettingsOverride::new().now(7));
/// assert!(guard.is_active());
/// assert_eq!(Settings::now(), 7);
/// drop(guard);
/// assert_ne!(Settings::now(), 7);
/// ```
#[must_use = "the override ends when the guard is dropped"]
pub struct SettingsGuard {
    /// The id of the scope this guard owns; `None` for an inert guard.
    id: Option<u64>,
    _not_send: PhantomData<*const ()>,
}

impl SettingsGuard {
    /// `true` when the override of this guard was installed. `false` only
    /// when [`Settings::scoped`] was called with 1 024 scopes already
    /// active on the thread (or while the thread was shutting down): the
    /// override is then not in effect and dropping the guard does nothing.
    ///
    /// ```
    /// use xtime::{Settings, SettingsOverride};
    /// let guard = Settings::scoped(SettingsOverride::new().now(1));
    /// assert!(guard.is_active());
    /// ```
    pub fn is_active(&self) -> bool {
        self.id.is_some()
    }
}

impl fmt::Debug for SettingsGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsGuard")
            .field("active", &self.id.is_some())
            .finish()
    }
}

impl Drop for SettingsGuard {
    fn drop(&mut self) {
        let Some(id) = self.id else {
            return;
        };
        // The scope is taken out under the borrow and dropped after it, so
        // a clock or zone whose `Drop` uses xtime sees a consistent list.
        let removed = SCOPES
            .try_with(|scopes| {
                let mut scopes = scopes.try_borrow_mut().ok()?;
                let at = scopes.iter().rposition(|(scope_id, _)| *scope_id == id)?;
                Some(scopes.remove(at))
            })
            .ok()
            .flatten();
        drop(removed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::LocaleConfig;
    use crate::zone::Zone;

    // These tests never write the global layer: the test runner is parallel
    // and other tests read it. Global setters are covered by the
    // single-threaded integration test `tests/security_global.rs` and by
    // the doc examples marked `no_run`.

    #[test]
    fn builtin_defaults() {
        // R§2.4
        let c = ctx();
        assert_eq!(c.cutoff_year, 60);
        assert_eq!(c.disambiguation, Disambiguation::Earlier);
        assert_eq!(c.tz_source, TzSource::Auto);
        assert!(c.default_locale.is_none());
        assert!(
            c.default_numbering.is_none()
                && c.default_calendar.is_none()
                && c.default_week.is_none()
        );
        assert_eq!(c.default_zone.kind(), ZoneKind::System);
        assert!(Settings::throw_on_invalid());
        let now = c.now();
        assert!(now > 1_600_000_000_000 && now <= MAX_TS);
    }

    #[test]
    fn scoped_overrides_nest_and_restore() {
        assert_eq!(Settings::two_digit_cutoff_year(), 60);
        {
            let _a = Settings::scoped(
                SettingsOverride::new()
                    .now(1_594_816_496_789)
                    .two_digit_cutoff_year(2050)
                    .locale("en-GB"),
            );
            assert_eq!(Settings::now(), 1_594_816_496_789);
            assert_eq!(Settings::two_digit_cutoff_year(), 50);
            assert_eq!(ctx().default_locale.unwrap().data().tag, "en-GB");
            {
                let _b = Settings::scoped(SettingsOverride::new().now(5).zone(120).unwrap());
                assert_eq!(Settings::now(), 5);
                assert_eq!(Settings::two_digit_cutoff_year(), 50);
                assert_eq!(Settings::default_zone().name(), "UTC+2");
                assert_eq!(TimeZone::parse("default").unwrap().name(), "UTC+2");
            }
            assert_eq!(Settings::now(), 1_594_816_496_789);
            assert_eq!(Settings::default_zone().kind(), ZoneKind::System);
        }
        assert_eq!(Settings::two_digit_cutoff_year(), 60);
        assert_eq!(Settings::default_locale(), None);
    }

    #[test]
    fn out_of_order_drop() {
        let a = Settings::scoped(SettingsOverride::new().now(1));
        let b = Settings::scoped(SettingsOverride::new().now(2));
        let c = Settings::scoped(SettingsOverride::new().now(3));
        assert_eq!(Settings::now(), 3);
        drop(a); // removes only a: b and c are still alive
        assert_eq!(Settings::now(), 3);
        let d = Settings::scoped(SettingsOverride::new().now(4));
        drop(b); // a stale guard does not remove the newer scopes
        assert_eq!(Settings::now(), 4);
        drop(d);
        assert_eq!(Settings::now(), 3);
        drop(c);
        assert_ne!(Settings::now(), 3);
        assert_eq!(SCOPES.with(|s| s.borrow().len()), 0);
    }

    #[test]
    fn scope_past_the_depth_cap_is_inert_and_says_so() {
        let handle = std::thread::spawn(|| {
            let guards: Vec<SettingsGuard> = (0..MAX_SCOPE_DEPTH)
                .map(|i| Settings::scoped(SettingsOverride::new().now(i as i64)))
                .collect();
            assert!(guards.iter().all(SettingsGuard::is_active));
            let extra = Settings::scoped(SettingsOverride::new().now(-5));
            assert!(!extra.is_active());
            assert_eq!(Settings::now(), MAX_SCOPE_DEPTH as i64 - 1);
            drop(extra); // removes nothing
            assert_eq!(SCOPES.with(|s| s.borrow().len()), MAX_SCOPE_DEPTH);
            drop(guards);
            SCOPES.with(|s| s.borrow().len())
        });
        assert_eq!(handle.join().unwrap(), 0);
    }

    #[test]
    fn dropping_a_scope_runs_user_drop_outside_the_borrow() {
        struct UsesXtimeOnDrop(std::sync::mpsc::Sender<(i64, bool)>);
        impl Drop for UsesXtimeOnDrop {
            fn drop(&mut self) {
                // Both need the scope list: a read and a write.
                let inner = Settings::scoped(SettingsOverride::new().now(99));
                let _ = self.0.send((Settings::now(), inner.is_active()));
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let payload = UsesXtimeOnDrop(tx);
        let guard = Settings::scoped(SettingsOverride::new().clock(move || {
            let _keep = &payload;
            7
        }));
        assert_eq!(Settings::now(), 7);
        drop(guard);
        assert_eq!(rx.try_recv().unwrap(), (99, true));
        assert_eq!(SCOPES.with(|s| s.borrow().len()), 0);
    }

    #[test]
    fn default_locale_drops_an_unsupported_calendar() {
        // G7: such a tag used to make every parser fail.
        let _g = Settings::scoped(SettingsOverride::new().locale("ja-u-ca-japanese-nu-latn"));
        assert_eq!(Settings::default_locale().as_deref(), Some("ja-u-nu-latn"));
        assert!(LocaleConfig::from_options(&Default::default(), &ctx()).is_ok());
        let _g = Settings::scoped(SettingsOverride::new().locale("th-u-ca-buddhist"));
        assert_eq!(
            Settings::default_locale().as_deref(),
            Some("th-u-ca-buddhist")
        );
        assert_eq!(default_locale_tag("ja-u-ca-japanese"), "ja");
    }

    #[test]
    fn scopes_are_per_thread() {
        let _g = Settings::scoped(SettingsOverride::new().now(77).two_digit_cutoff_year(10));
        let other = std::thread::spawn(|| (Settings::now(), Settings::two_digit_cutoff_year()))
            .join()
            .unwrap();
        assert_ne!(other.0, 77);
        assert_eq!(other.1, 60);
        assert_eq!(Settings::now(), 77);
    }

    #[test]
    fn clock_is_clamped() {
        for (raw, expected) in [
            (i64::MAX, MAX_TS),
            (i64::MIN, -MAX_TS),
            (MAX_TS + 1, MAX_TS),
            (-5, -5),
        ] {
            let _g = Settings::scoped(SettingsOverride::new().now(raw));
            assert_eq!(Settings::now(), expected);
        }
        let _g = Settings::scoped(SettingsOverride::new().clock(|| i64::MIN));
        assert_eq!(ctx().now(), -MAX_TS);
    }

    #[test]
    fn clock_may_reenter_settings() {
        // No lock is held while the user's clock runs.
        let _g = Settings::scoped(SettingsOverride::new().clock(|| {
            let _ = Settings::two_digit_cutoff_year();
            i64::from(Settings::default_zone().offset_seconds(0)) + 9
        }));
        assert_eq!(Settings::now(), 9);
    }

    #[test]
    fn clock_that_asks_for_the_time_does_not_recurse_forever() {
        // Without the depth limit this exhausts the stack.
        use std::sync::atomic::{AtomicU32, Ordering};
        static CALLS: AtomicU32 = AtomicU32::new(0);
        let _g = Settings::scoped(SettingsOverride::new().clock(|| {
            CALLS.fetch_add(1, Ordering::Relaxed);
            Settings::now() + 1
        }));
        let now = Settings::now();
        assert_eq!(CALLS.load(Ordering::Relaxed), MAX_CLOCK_DEPTH);
        // The innermost call was answered by the system clock.
        assert!(now > 1_600_000_000_000);
        // The depth is released again, also after a panic in the clock.
        CALLS.store(0, Ordering::Relaxed);
        let _ = Settings::now();
        assert_eq!(CALLS.load(Ordering::Relaxed), MAX_CLOCK_DEPTH);
        let _p = Settings::scoped(SettingsOverride::new().clock(|| panic!("clock")));
        assert!(std::panic::catch_unwind(Settings::now).is_err());
        drop(_p);
        CALLS.store(0, Ordering::Relaxed);
        let _ = Settings::now();
        assert_eq!(CALLS.load(Ordering::Relaxed), MAX_CLOCK_DEPTH);
    }

    #[test]
    fn other_overrides() {
        let o = SettingsOverride::new()
            .numbering_system(NumberingSystem::Thai)
            .output_calendar(Calendar::Roc)
            .week_settings(WeekSettings::ISO)
            .disambiguation(Disambiguation::Reject)
            .tz_source(TzSource::Embedded);
        let _g = Settings::scoped(o.clone());
        assert_eq!(
            Settings::default_numbering_system(),
            Some(NumberingSystem::Thai)
        );
        assert_eq!(Settings::default_output_calendar(), Some(Calendar::Roc));
        assert_eq!(Settings::default_week_settings(), Some(WeekSettings::ISO));
        assert_eq!(Settings::default_disambiguation(), Disambiguation::Reject);
        assert_eq!(Settings::tz_source(), TzSource::Embedded);
        assert!(format!("{o:?}").contains("Embedded"));
        // "system" as an override selects the system zone again.
        let _z = Settings::scoped(SettingsOverride::new().zone("UTC+1").unwrap());
        assert_eq!(Settings::default_zone().name(), "UTC+1");
        let _s = Settings::scoped(SettingsOverride::new().zone("system").unwrap());
        assert_eq!(Settings::default_zone().kind(), ZoneKind::System);
    }

    #[test]
    fn cutoff_is_stored_modulo_100() {
        // R§2.4, R§7.5 row 23.
        assert_eq!(cutoff_from_year(2050), 50);
        assert_eq!(cutoff_from_year(60), 60);
        assert_eq!(cutoff_from_year(100), 0);
        assert_eq!(cutoff_from_year(-1), 99);
        assert_eq!(cutoff_from_year(i32::MIN), 52);
        assert_eq!(cutoff_from_year(i32::MAX), 47);
    }

    #[test]
    fn many_leaked_scopes_are_bounded() {
        let handle = std::thread::spawn(|| {
            for i in 0..(MAX_SCOPE_DEPTH + 50) {
                std::mem::forget(Settings::scoped(SettingsOverride::new().now(i as i64)));
            }
            SCOPES.with(|s| s.borrow().len())
        });
        assert_eq!(handle.join().unwrap(), MAX_SCOPE_DEPTH);
    }

    #[test]
    fn env_locale_values() {
        assert_eq!(
            locale_from_env_value("en_US.UTF-8").as_deref(),
            Some("en-US")
        );
        assert_eq!(
            locale_from_env_value("de_DE@euro").as_deref(),
            Some("de-DE")
        );
        assert_eq!(locale_from_env_value("fr").as_deref(), Some("fr"));
        assert_eq!(locale_from_env_value("C"), None);
        assert_eq!(locale_from_env_value("POSIX"), None);
        assert_eq!(locale_from_env_value("C.UTF-8"), None);
        assert_eq!(locale_from_env_value(""), None);
        assert_eq!(locale_from_env_value("../../etc/passwd"), None);
        assert_eq!(locale_from_env_value("en_US\n"), None);
        assert_eq!(locale_from_env_value(&"a".repeat(5000)), None);
    }

    #[test]
    fn luxon_reference_is_scoped_and_per_thread() {
        let _base = Settings::scoped(SettingsOverride::builtin());
        assert_eq!(luxon_reference(), LuxonReference::Master);
        assert_eq!(ctx().reference, LuxonReference::Master);
        assert!(!release372());
        {
            let _scope = Settings::scoped(
                SettingsOverride::new().luxon_reference(LuxonReference::Release372),
            );
            assert_eq!(Settings::luxon_reference(), LuxonReference::Release372);
            assert_eq!(ctx().reference, LuxonReference::Release372);
            assert!(release372());
            // An inner scope that sets something else keeps it.
            let _inner = Settings::scoped(SettingsOverride::new().now(1));
            assert!(release372());
            // Another thread does not see the scope.
            let other = std::thread::spawn(|| {
                let _base = Settings::scoped(SettingsOverride::builtin());
                release372()
            });
            assert!(!other.join().unwrap());
        }
        assert!(!release372());
        assert!(LuxonReference::Release372.is_release());
        assert!(!LuxonReference::default().is_release());
        let text = format!(
            "{:?}",
            SettingsOverride::new().luxon_reference(LuxonReference::Release372)
        );
        assert!(text.contains("Release372"), "{text}");
    }
}
