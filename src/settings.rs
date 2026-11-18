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
                depth.set(current + 1);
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
            .map(|ms| -ms)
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
    }
}

static GLOBAL: RwLock<SettingsData> = RwLock::new(SettingsData::BUILTIN);

thread_local! {
    static SCOPES: RefCell<Vec<SettingsOverride>> = const { RefCell::new(Vec::new()) };
}

/// Most nested scopes that take effect on one thread. Deeper scopes are
/// ignored, which bounds memory if guards are leaked in a loop.
const MAX_SCOPE_DEPTH: usize = 1024;

/// The settings in effect for the current thread: global layer plus every
/// active scope. Takes the global read lock only while cloning.
fn effective() -> SettingsData {
    let mut data = read_lock(&GLOBAL).clone();
    // `try_with` fails only during thread teardown; the global layer is
    // used then.
    let _ = SCOPES.try_with(|scopes| {
        if let Ok(scopes) = scopes.try_borrow() {
            for scope in scopes.iter() {
                data.apply(scope);
            }
        }
    });
    data
}

/// One consistent snapshot of the settings, taken once per public call.
#[allow(dead_code)] // SKELETON: remove once every field is read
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
}

impl Ctx {
    /// The current time in epoch milliseconds, clamped to ±`MAX_TS`. Runs
    /// the user's clock function, if any; no lock is held.
    pub(crate) fn now(&self) -> i64 {
        self.clock.now()
    }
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
        write_lock(&GLOBAL).clock = Clock::Custom(Arc::new(clock));
    }

    /// Restores the system clock.
    ///
    /// ```
    /// xtime::Settings::reset_now();
    /// ```
    pub fn reset_now() {
        write_lock(&GLOBAL).clock = Clock::System;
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
    /// restores the built-in default.
    ///
    /// ```no_run
    /// xtime::Settings::set_default_zone("UTC+3").unwrap();
    /// xtime::Settings::set_default_zone("system").unwrap();
    /// ```
    pub fn set_default_zone(zone: impl ToZone) -> Result<()> {
        // Resolved before the lock is taken: resolution reads the settings.
        let zone = zone.to_zone()?;
        let stored = if zone.kind() == ZoneKind::System {
            None
        } else {
            Some(zone)
        };
        write_lock(&GLOBAL).zone = stored;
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
    /// ```no_run
    /// xtime::Settings::set_default_locale(Some("fr"));
    /// xtime::Settings::set_default_locale(None);
    /// ```
    pub fn set_default_locale(tag: Option<&str>) {
        let stored = tag.map(|t| {
            crate::options::LocaleOptions::new()
                .locale(t)
                .locale
                .unwrap_or_default()
        });
        write_lock(&GLOBAL).locale = stored;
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
        write_lock(&GLOBAL).locale = Some(tag.clone());
        Some(tag)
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
        write_lock(&GLOBAL).numbering = ns;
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
        write_lock(&GLOBAL).calendar = cal;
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
        write_lock(&GLOBAL).week = ws;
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
    /// ```no_run
    /// xtime::Settings::set_two_digit_cutoff_year(70);
    /// ```
    pub fn set_two_digit_cutoff_year(year: i32) {
        write_lock(&GLOBAL).cutoff_year = cutoff_from_year(year);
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
    /// (extension).
    ///
    /// ```
    /// use xtime::{Disambiguation, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::new().disambiguation(Disambiguation::Later));
    /// assert_eq!(Settings::default_disambiguation(), Disambiguation::Later);
    /// ```
    pub fn default_disambiguation() -> Disambiguation {
        effective().disambiguation
    }

    /// Sets the process default disambiguation rule (extension).
    ///
    /// ```no_run
    /// xtime::Settings::set_default_disambiguation(xtime::Disambiguation::Reject);
    /// ```
    pub fn set_default_disambiguation(d: Disambiguation) {
        write_lock(&GLOBAL).disambiguation = d;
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
        write_lock(&GLOBAL).tz_source = src;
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
        *write_lock(&GLOBAL) = SettingsData::BUILTIN;
    }

    /// Overrides settings for the current thread until the returned guard
    /// is dropped (extension). Scopes nest; inner ones win.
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
        let depth = SCOPES
            .try_with(|scopes| match scopes.try_borrow_mut() {
                Ok(mut scopes) => {
                    let depth = scopes.len();
                    if depth < MAX_SCOPE_DEPTH {
                        scopes.push(overrides);
                    }
                    depth
                }
                Err(_) => usize::MAX,
            })
            .unwrap_or(usize::MAX);
        SettingsGuard {
            depth,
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
            .finish()
    }
}

impl SettingsOverride {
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
    ///
    /// ```
    /// use xtime::SettingsOverride;
    /// assert!(SettingsOverride::new().zone("UTC-8").is_ok());
    /// assert!(SettingsOverride::new().zone("Not/AZone!").is_err());
    /// ```
    pub fn zone(mut self, zone: impl ToZone) -> Result<Self> {
        let resolved = {
            let _source_scope = self
                .tz_source
                .clone()
                .map(|source| Settings::scoped(SettingsOverride::new().tz_source(source)));
            zone.to_zone()?
        };
        self.zone = Some(if resolved.kind() == ZoneKind::System {
            None
        } else {
            Some(resolved)
        });
        Ok(self)
    }

    /// Overrides the default locale.
    ///
    /// ```
    /// let _ = xtime::SettingsOverride::new().locale("en-GB");
    /// ```
    #[must_use]
    pub fn locale(mut self, tag: &str) -> Self {
        self.locale = Some(crate::options::LocaleOptions::new().locale(tag).locale);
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

    /// Overrides the two-digit cutoff year (stored modulo 100).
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
}

/// Undoes a [`Settings::scoped`] override when dropped. Not `Send`: it
/// belongs to the thread that created it.
///
/// Guards dropped out of order are handled: dropping a guard removes its
/// scope and every scope opened after it.
///
/// ```
/// use xtime::{Settings, SettingsOverride};
/// let guard = Settings::scoped(SettingsOverride::new().now(7));
/// assert_eq!(Settings::now(), 7);
/// drop(guard);
/// assert_ne!(Settings::now(), 7);
/// ```
#[must_use = "the override ends when the guard is dropped"]
pub struct SettingsGuard {
    depth: usize,
    _not_send: PhantomData<*const ()>,
}

impl fmt::Debug for SettingsGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsGuard")
            .field("depth", &self.depth)
            .finish()
    }
}

impl Drop for SettingsGuard {
    fn drop(&mut self) {
        let depth = self.depth;
        let _ = SCOPES.try_with(|scopes| {
            if let Ok(mut scopes) = scopes.try_borrow_mut() {
                scopes.truncate(depth);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Zone;

    // These tests never write the global layer: the test runner is parallel
    // and other tests read it. Global setters are covered by the
    // single-threaded integration test `tests/settings_global.rs` when a
    // later package adds it, and by the doc examples marked `no_run`.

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
        drop(a); // removes a, b and c
        assert_ne!(Settings::now(), 3);
        assert_ne!(Settings::now(), 1);
        drop(c);
        drop(b);
        let d = Settings::scoped(SettingsOverride::new().now(4));
        assert_eq!(Settings::now(), 4);
        drop(d);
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
}
