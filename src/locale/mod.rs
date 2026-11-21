// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Locales: the data model, the built-in and registered locales, tag
//! parsing, and the per-value locale configuration.

pub(crate) mod calendar;
#[cfg(feature = "locales")]
pub(crate) mod data;
pub(crate) mod en;
pub(crate) mod islamic;
pub(crate) mod numbering;
pub(crate) mod plural;
mod umalqura;
mod validate;
pub(crate) mod week;

use crate::error::{Error, Result, echo};
use crate::limits::{MAX_LOCALE_TAG, MAX_LOCALES};
use crate::options::{HourCycle, LocaleOptions};
use crate::settings::Ctx;
use crate::util::{read_lock, write_lock};
pub use numbering::NumberingSystem;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::{Arc, RwLock};

/// String type of locale data: borrowed for built-in tables, owned for
/// registered ones.
pub(crate) type S = Cow<'static, str>;

/// All data xtime needs for one locale.
///
/// Built-in locales are statics; locales passed to [`Locale::register`] own
/// their strings. The struct is `#[non_exhaustive]`: start from an existing
/// locale and change what differs.
///
/// ```
/// use xtime::Locale;
/// let mut data = Locale::resolve("en-US").data().clone();
/// data.tag = "en-XA".into();
/// data.meridiems = ["a.m.".into(), "p.m.".into()];
/// assert_eq!(data.months.format.long[0], "January");
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct LocaleData {
    /// BCP-47 tag, such as `"en-US"`.
    pub tag: S,
    /// Month names, January first.
    pub months: NameForms<12>,
    /// Weekday names, Monday first.
    pub weekdays: NameForms<7>,
    /// AM and PM markers.
    pub meridiems: [S; 2],
    /// Era names: `[short, long, narrow]` × `[BC, AD]`.
    pub eras: [[S; 2]; 3],
    /// Week settings of the locale's main region.
    pub week: WeekSettings,
    /// Default numbering system.
    pub numbering: NumberingSystem,
    /// The hour cycle of the locale's default clock (`H12` or `H23`).
    ///
    /// Informational: nothing in xtime reads it. The clock a format uses
    /// is the one its pattern is written in (`h` and `a`, or `H`), so a
    /// registered locale changes its clock by changing
    /// [`PresetPatterns::time_simple`] and
    /// [`PresetPatterns::time_with_seconds`], not this field. Keep it in
    /// step with those patterns for readers of the data.
    pub hour_cycle: HourCycle,
    /// Decimal separator.
    pub decimal_separator: char,
    /// Grouping separator.
    pub group_separator: S,
    /// Minimum number of digits before grouping applies (1 for English, 2
    /// for Spanish).
    pub min_grouping_digits: u8,
    /// Patterns of the 22 format presets.
    pub patterns: PresetPatterns,
    /// Relative-time patterns.
    pub relative: RelativeData,
    /// Unit patterns (`to_human`).
    pub units: UnitData,
    /// List patterns: long, short, narrow (`Intl.ListFormat` type
    /// `conjunction`: `A, B, and C`).
    pub lists: [ListPattern; 3],
    /// List patterns of the type `disjunction` (`A, B, or C`): long, short,
    /// narrow.
    pub lists_or: [ListPattern; 3],
    /// List patterns of the type `unit` (`A, B, C`): long, short, narrow.
    pub lists_unit: [ListPattern; 3],
    /// Plural rule.
    pub plural: PluralRule,
    /// Patterns for date requests that are not one of the presets:
    /// `(skeleton, pattern)`. The skeleton names the requested fields in
    /// the order era, year, month, day, weekday:
    ///
    /// | Field | Letters |
    /// |---|---|
    /// | era | `G` short, `GGGG` long, `GGGGG` narrow |
    /// | year | `y` numeric, `yy` two digits |
    /// | month | `M` numeric, `MM` two digits, `MMM` short, `MMMM` long, `MMMMM` narrow |
    /// | day | `d` numeric, `dd` two digits |
    /// | weekday | `E` short, `EEEE` long, `EEEEE` narrow |
    ///
    /// So `{year: numeric, month: short}` is `yMMM`. A request is looked
    /// up as it is and then with every number at its numeric width and the
    /// era at its short width (`GGGGyyMMdd` → `GyMd`); in the second case
    /// the tokens of the pattern are widened to what was asked for.
    /// A skeleton that is listed wins over [`LocaleData::patterns`]; one
    /// that is not listed is fitted to the closest preset pattern. May be
    /// empty.
    pub date_skeletons: Cow<'static, [(S, S)]>,
    /// Patterns for time requests, like
    /// [`LocaleData::date_skeletons`]. The skeleton letters, in order:
    ///
    /// | Field | Letters |
    /// |---|---|
    /// | hour | `j` / `jj` in the locale's clock, `h` / `hh` 12-hour clock forced, `H` / `HH` 24-hour clock forced (one letter numeric, two letters two digits) |
    /// | minute | `m`, `mm` |
    /// | second | `s`, `ss` |
    /// | zone name | `z` short, `zzzz` long |
    pub time_skeletons: Cow<'static, [(S, S)]>,
    /// Patterns of formatted ranges ([`crate::Interval::to_locale_string`]):
    /// `(key, [before, end, after])`. The key is the date skeleton, the
    /// time skeleton, `/`, and the greatest field in which the two ends
    /// differ (`y`, `M`, `d`, `a` for AM/PM, `h`, `m`, `s`), such as
    /// `yMMMd/d` or `jm/h`. `before` and `after` are formatted with the
    /// start of the range and `end` with its end: `["MMM d' – '", "d",
    /// "', 'y"]` prints `Nov 7 – 9, 2022`. A range without a pattern
    /// prints both ends in full. May be empty.
    pub range_patterns: Cow<'static, [(S, [S; 3])]>,
    /// Words for "two days ago" and "in two days" (`vorgestern`,
    /// `übermorgen`): `[long, short, narrow]` × `[-2, +2]`.
    /// [`RelativeData::auto`] holds −1, 0 and +1.
    pub two_day_words: [[Option<S>; 2]; 3],
    /// The minus and plus signs written before a number in the `arab`
    /// numbering system (ICU wraps them in a direction mark that depends
    /// on the locale). An empty string means the default,
    /// `"\u{61c}-"` and `"\u{61c}+"`.
    pub arab_signs: [S; 2],
    /// Names and patterns for the output calendars other than the
    /// Gregorian one. A calendar without an entry is formatted with the
    /// English names of its months and eras and this locale's Gregorian
    /// patterns, with the era added after the year.
    pub calendars: CalendarTables,
}

/// What a locale writes differently in another calendar: the month and
/// era names and every pattern, in the layout of the fields of the same
/// name in [`LocaleData`].
///
/// ```
/// let data = xtime::Locale::resolve("en").data().clone();
/// let islamic: &xtime::CalendarData = data.calendars.islamic.as_deref().unwrap();
/// assert_eq!(islamic.months.format.long[8], "Ramadan");
/// assert_eq!(islamic.eras[0][1], "AH");
/// assert_eq!(islamic.patterns.date_med, "MMM d, y G");
/// ```
#[derive(Debug, Clone)]
pub struct CalendarData {
    /// Month names, first month first (Muharram for the Islamic
    /// calendars; the Gregorian names for the Buddhist and Minguo ones).
    pub months: NameForms<12>,
    /// Weekday names, Monday first. Mostly those of [`LocaleData`]; a few
    /// locales name a day differently next to another calendar
    /// (Indonesian `Ahad` for `Minggu` with the Islamic calendars).
    pub weekdays: NameForms<7>,
    /// Era names: `[short, long, narrow]` × `[before the epoch, current]`.
    /// A calendar with one era (Islamic, Buddhist) has it in both places.
    pub eras: [[S; 2]; 3],
    /// Patterns of the 22 format presets, with the era token where the
    /// locale writes the era.
    pub patterns: PresetPatterns,
    /// The entries of a table like [`LocaleData::date_skeletons`], packed
    /// into one string: one entry per line (each line ends with `\n`),
    /// the skeleton, a tab, the pattern. A skeleton without era letters
    /// maps to a pattern that has the era wherever the locale writes it.
    /// (Packed, because a locale has a table for each calendar: the text
    /// is all a packed entry costs.)
    ///
    /// ```
    /// let mut data = xtime::Locale::resolve("en").data().clone();
    /// let mut buddhist = data.calendars.buddhist.clone().unwrap().into_owned();
    /// buddhist.date_skeletons = "yMd\td.M.y G\nyM\tM.y G\n".into();
    /// data.calendars.buddhist = Some(std::borrow::Cow::Owned(buddhist));
    /// ```
    pub date_skeletons: Cow<'static, str>,
    /// Like [`LocaleData::time_skeletons`], packed like
    /// [`CalendarData::date_skeletons`].
    pub time_skeletons: Cow<'static, str>,
    /// Like [`LocaleData::range_patterns`], packed: one entry per line,
    /// the key, a tab, and the three pieces `before`, `end` and `after`
    /// separated by tabs (`yMMMd/d\tMMM d' – '\td\t', 'y G\n`). The greatest
    /// differing field of a key is taken from the dates of this calendar.
    pub range_patterns: Cow<'static, str>,
}

/// A skeleton table of a locale: the pairs of the Gregorian tables, or the
/// packed text of a calendar's.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SkeletonTable<'a> {
    /// `(skeleton, pattern)` pairs.
    Pairs(&'a [(S, S)]),
    /// Lines of `skeleton`, tab, `pattern`.
    Packed(&'a str),
}

impl<'a> SkeletonTable<'a> {
    /// `true` when the table has no entry.
    pub(crate) fn is_empty(self) -> bool {
        match self {
            SkeletonTable::Pairs(pairs) => pairs.is_empty(),
            SkeletonTable::Packed(text) => text.is_empty(),
        }
    }

    /// The pattern stored under a skeleton.
    pub(crate) fn find(self, key: &str) -> Option<&'a str> {
        match self {
            SkeletonTable::Pairs(pairs) => pairs
                .iter()
                .find(|(skeleton, _)| skeleton == key)
                .map(|(_, pattern)| pattern.as_ref()),
            // Bounded by the length of the table.
            SkeletonTable::Packed(text) => text.lines().find_map(|line| {
                let (skeleton, pattern) = line.split_once('\t')?;
                (skeleton == key).then_some(pattern)
            }),
        }
    }
}

/// A range pattern table of a locale: the entries of the Gregorian table,
/// or the packed text of a calendar's.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RangeTable<'a> {
    /// `(key, [before, end, after])` entries.
    Entries(&'a [(S, [S; 3])]),
    /// Lines of `key`, `before`, `end`, `after`, separated by tabs.
    Packed(&'a str),
}

impl<'a> RangeTable<'a> {
    /// `true` when the table has no entry.
    pub(crate) fn is_empty(self) -> bool {
        match self {
            RangeTable::Entries(entries) => entries.is_empty(),
            RangeTable::Packed(text) => text.is_empty(),
        }
    }

    /// The three pieces stored under a key.
    pub(crate) fn find(self, key: &str) -> Option<[&'a str; 3]> {
        match self {
            RangeTable::Entries(entries) => entries
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, [before, end, after])| [&**before, &**end, &**after]),
            // Bounded by the length of the table.
            RangeTable::Packed(text) => text.lines().find_map(|line| {
                let mut cells = line.split('\t');
                if cells.next()? != key {
                    return None;
                }
                Some([cells.next()?, cells.next()?, cells.next()?])
            }),
        }
    }
}

/// The calendar-specific tables of a locale, one optional entry per
/// calendar family.
///
/// ```
/// let mut data = xtime::Locale::resolve("en").data().clone();
/// assert!(data.calendars.buddhist.is_some());
/// data.calendars.roc = None; // Minguo dates then use the fallback
/// ```
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct CalendarTables {
    /// The five Islamic calendars (ICU has one set of names and patterns
    /// for all of them).
    pub islamic: Option<Cow<'static, CalendarData>>,
    /// The Thai Buddhist calendar.
    pub buddhist: Option<Cow<'static, CalendarData>>,
    /// The Minguo (Republic of China) calendar.
    pub roc: Option<Cow<'static, CalendarData>>,
}

/// Names in their two grammatical forms.
///
/// ```
/// let data = xtime::Locale::resolve("en").data().clone();
/// assert_eq!(data.weekdays.standalone.short[0], "Mon");
/// ```
#[derive(Debug, Clone)]
pub struct NameForms<const N: usize> {
    /// Form used inside a date (Russian `августа`).
    pub format: Widths<N>,
    /// Form used on its own (Russian `август`).
    pub standalone: Widths<N>,
}

/// Names in three widths.
///
/// ```
/// let data = xtime::Locale::resolve("en").data().clone();
/// assert_eq!(data.months.format.narrow[0], "J");
/// ```
#[derive(Debug, Clone)]
pub struct Widths<const N: usize> {
    /// Full names.
    pub long: [S; N],
    /// Abbreviated names.
    pub short: [S; N],
    /// One-letter names.
    pub narrow: [S; N],
}

/// Patterns of the format presets, in xtime token syntax (the `to_format`
/// tokens, quotes for literals, no macro tokens).
///
/// ```
/// let data = xtime::Locale::resolve("en").data().clone();
/// let _patterns: xtime::PresetPatterns = data.patterns;
/// ```
#[derive(Debug, Clone)]
pub struct PresetPatterns {
    /// `DATE_SHORT`
    pub date_short: S,
    /// `DATE_MED`
    pub date_med: S,
    /// `DATE_MED_WITH_WEEKDAY`
    pub date_med_with_weekday: S,
    /// `DATE_FULL`
    pub date_full: S,
    /// `DATE_HUGE`
    pub date_huge: S,
    /// `TIME_SIMPLE` in the locale's default hour cycle.
    pub time_simple: S,
    /// `TIME_WITH_SECONDS` in the locale's default hour cycle.
    pub time_with_seconds: S,
    /// `TIME_24_SIMPLE`
    pub time_24_simple: S,
    /// `TIME_24_WITH_SECONDS`
    pub time_24_with_seconds: S,
    /// 12-hour time, used when `hour12` is forced.
    pub time_12_simple: S,
    /// 12-hour time with seconds, used when `hour12` is forced.
    pub time_12_with_seconds: S,
    /// `TIME_WITH_SECONDS` as written next to a zone name. ICU drops the
    /// leading zero of the hour there in many locales (`en-GB`:
    /// `3:04:05 GMT-5`, but `03:04:05` on its own).
    pub time_with_seconds_zoned: S,
    /// `TIME_24_WITH_SECONDS` as written next to a zone name.
    pub time_24_with_seconds_zoned: S,
    /// Joins a time and a zone name: `"{0} {1}"`.
    pub zone_join: S,
    /// Joins date `{1}` and time `{0}` for the short presets: `"{1}, {0}"`.
    pub datetime_join_short: S,
    /// Joins date and time for the medium presets.
    pub datetime_join_med: S,
    /// Joins date and time for the full presets: `"{1} 'at' {0}"`.
    pub datetime_join_full: S,
    /// Joins date and time for the huge presets.
    pub datetime_join_huge: S,
    /// Date part of `DATETIME_MED_WITH_WEEKDAY`.
    pub datetime_med_with_weekday: S,
    /// Separator of a formatted range: `" – "`.
    pub range_separator: S,
}

/// A CLDR plural category.
///
/// ```
/// assert_ne!(xtime::PluralCategory::One, xtime::PluralCategory::Other);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluralCategory {
    /// `zero`
    Zero,
    /// `one`
    One,
    /// `two`
    Two,
    /// `few`
    Few,
    /// `many`
    Many,
    /// `other`
    Other,
}

/// How a locale picks a plural category.
///
/// ```
/// let data = xtime::Locale::resolve("en").data().clone();
/// assert!(matches!(data.plural, xtime::PluralRule::OneOther));
/// ```
#[derive(Debug, Clone, Copy)]
pub enum PluralRule {
    /// `one` for exactly 1, else `other` (English, German, …). A 1 that
    /// is written with fraction digits is `other`: `1.0 hours`.
    OneOther,
    /// `one` for the value 1 however it is written, else `other`:
    /// `1,0 hora` (Spanish).
    OneIsOne,
    /// `one` for 0 and 1 (French, Brazilian Portuguese).
    ZeroOneIsOne,
    /// `one`, `few`, `many`, `other` (Russian).
    Slavic,
    /// Always `other` (Japanese).
    NoPlural,
    /// A caller-supplied rule.
    Custom(fn(f64) -> PluralCategory),
}

/// One string per plural category; a missing category falls back to `other`.
///
/// ```
/// let forms = xtime::PluralForms {
///     zero: None, one: Some("{0} day".into()), two: None, few: None, many: None,
///     other: "{0} days".into(),
/// };
/// assert_eq!(forms.other, "{0} days");
/// ```
#[derive(Debug, Clone)]
pub struct PluralForms {
    /// Form for `zero`.
    pub zero: Option<S>,
    /// Form for `one`.
    pub one: Option<S>,
    /// Form for `two`.
    pub two: Option<S>,
    /// Form for `few`.
    pub few: Option<S>,
    /// Form for `many`.
    pub many: Option<S>,
    /// Form for `other` and for every missing category.
    pub other: S,
}

/// Relative-time patterns of a locale.
///
/// ```
/// let data = xtime::Locale::resolve("en").data().clone();
/// let _relative: xtime::RelativeData = data.relative;
/// ```
#[derive(Debug, Clone)]
pub struct RelativeData {
    /// Future patterns: `[years, quarters, months, weeks, days, hours,
    /// minutes, seconds]` × `[long, short, narrow]`; `{0}` is the number.
    pub future: [[PluralForms; 3]; 8],
    /// Past patterns, same layout.
    pub past: [[PluralForms; 3]; 8],
    /// Words for −1, 0 and +1 (`yesterday`, `today`, `tomorrow`):
    /// `[years, quarters, months, weeks, days]` × `[long, short, narrow]` ×
    /// `[-1, 0, +1]`.
    pub auto: [[[Option<S>; 3]; 3]; 5],
}

/// Unit patterns of a locale.
///
/// ```
/// let data = xtime::Locale::resolve("en").data().clone();
/// let _units: xtime::UnitData = data.units;
/// ```
#[derive(Debug, Clone)]
pub struct UnitData {
    /// Nine units in `Unit` order (quarters unused) × `[long, short,
    /// narrow]`; `{0}` is the number.
    pub units: [[PluralForms; 3]; 9],
}

/// A list pattern (`Intl.ListFormat`): `{0}` and `{1}` are the items.
///
/// ```
/// let p = xtime::ListPattern {
///     pair: "{0} and {1}".into(), start: "{0}, {1}".into(),
///     middle: "{0}, {1}".into(), end: "{0}, and {1}".into(),
/// };
/// assert_eq!(p.pair, "{0} and {1}");
/// ```
#[derive(Debug, Clone)]
pub struct ListPattern {
    /// Exactly two items.
    pub pair: S,
    /// First two of three or more.
    pub start: S,
    /// Middle items.
    pub middle: S,
    /// Last two of three or more.
    pub end: S,
}

/// A calendar for locale-aware output.
///
/// The names are the BCP-47 calendar identifiers (`-u-ca-` values), which
/// [`std::str::FromStr`] reads and [`std::fmt::Display`] writes.
///
/// The Islamic calendars are the five ICU has, each computed as ICU 78
/// computes it (it is `Intl` that Luxon prints):
///
/// | Identifier | Rule |
/// |---|---|
/// | `islamic-civil` (alias `islamicc`) | tabular, 30-year cycle, epoch Friday 16 July 622 (Julian) |
/// | `islamic-tbla` | the same table, epoch Thursday 15 July 622 (Julian) |
/// | `islamic-umalqura` | the Umm al-Qura table of Saudi Arabia for 1300 to 1600 AH, `islamic-civil` outside it |
/// | `islamic`, `islamic-rgsa` | ICU's astronomical calendar (a simulated moon; ICU 78 uses the same rule for both) |
///
/// ```
/// use xtime::Calendar;
/// assert_eq!("gregory".parse::<Calendar>().unwrap(), Calendar::Gregory);
/// assert_eq!("islamic-umalqura".parse::<Calendar>().unwrap(), Calendar::IslamicUmalqura);
/// assert_eq!(Calendar::IslamicCivil.to_string(), "islamic-civil");
/// assert!("hebrew".parse::<Calendar>().is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Calendar {
    /// Gregorian calendar.
    Gregory,
    /// ISO 8601 calendar (Gregorian with ISO conventions).
    Iso8601,
    /// Thai Buddhist calendar (Gregorian year + 543).
    Buddhist,
    /// Republic of China (Minguo) calendar (Gregorian year − 1911).
    Roc,
    /// `islamic`: ICU's astronomical Islamic calendar.
    Islamic,
    /// `islamic-civil`: the tabular Islamic calendar with the Friday
    /// epoch (16 July 622 Julian).
    IslamicCivil,
    /// `islamic-tbla`: the tabular Islamic calendar with the Thursday
    /// epoch (15 July 622 Julian).
    IslamicTbla,
    /// `islamic-umalqura`: the Umm al-Qura calendar of Saudi Arabia
    /// (table-driven for 1300 to 1600 AH, `islamic-civil` outside).
    IslamicUmalqura,
    /// `islamic-rgsa`: in ICU 78 the same astronomical calendar as
    /// `islamic`.
    IslamicRgsa,
}

impl Calendar {
    /// The CLDR identifier.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Calendar::Gregory => "gregory",
            Calendar::Iso8601 => "iso8601",
            Calendar::Buddhist => "buddhist",
            Calendar::Roc => "roc",
            Calendar::Islamic => "islamic",
            Calendar::IslamicCivil => "islamic-civil",
            Calendar::IslamicTbla => "islamic-tbla",
            Calendar::IslamicUmalqura => "islamic-umalqura",
            Calendar::IslamicRgsa => "islamic-rgsa",
        }
    }
}

impl std::fmt::Display for Calendar {
    /// Writes the BCP-47 identifier, such as `islamic-civil`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Calendar {
    type Err = Error;

    /// Parses a CLDR calendar identifier, ignoring ASCII case. Calendars
    /// that are not built in give [`Error::UnsupportedCalendar`].
    fn from_str(s: &str) -> Result<Calendar> {
        const NAMES: [(&str, Calendar); 11] = [
            ("gregory", Calendar::Gregory),
            ("gregorian", Calendar::Gregory),
            ("iso8601", Calendar::Iso8601),
            ("buddhist", Calendar::Buddhist),
            ("roc", Calendar::Roc),
            ("islamic", Calendar::Islamic),
            ("islamic-civil", Calendar::IslamicCivil),
            // The old identifier, which `Intl` still reads.
            ("islamicc", Calendar::IslamicCivil),
            ("islamic-tbla", Calendar::IslamicTbla),
            ("islamic-umalqura", Calendar::IslamicUmalqura),
            ("islamic-rgsa", Calendar::IslamicRgsa),
        ];
        NAMES
            .into_iter()
            .find(|(name, _)| s.eq_ignore_ascii_case(name))
            .map(|(_, cal)| cal)
            .ok_or_else(|| Error::UnsupportedCalendar(echo(s)))
    }
}

/// Week rules: first day of the week, minimal days in the first week, and
/// the weekend days. Weekdays are ISO numbers, 1 = Monday … 7 = Sunday.
///
/// ```
/// use xtime::WeekSettings;
/// let us = WeekSettings::new(7, 1, &[6, 7]).unwrap();
/// assert_eq!((us.first_day(), us.minimal_days(), us.weekend()), (7, 1, vec![6, 7]));
/// assert!(WeekSettings::new(0, 1, &[6, 7]).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WeekSettings {
    first_day: u8,
    minimal_days: u8,
    /// Bit `n - 1` is set when ISO weekday `n` is a weekend day.
    weekend: u8,
}

impl WeekSettings {
    /// ISO 8601 weeks: Monday first, four minimal days, Saturday and Sunday
    /// weekend.
    pub const ISO: WeekSettings = WeekSettings {
        first_day: 1,
        minimal_days: 4,
        weekend: 0b110_0000,
    };

    /// United States weeks: Sunday first, one minimal day.
    #[cfg_attr(not(test), allow(dead_code))] // exercised by the unit tests only
    pub(crate) const US: WeekSettings = WeekSettings {
        first_day: 7,
        minimal_days: 1,
        weekend: 0b110_0000,
    };

    /// Validated constructor (Luxon `validateWeekSettings`): `first_day` and
    /// `minimal_days` in 1..=7, every weekend day in 1..=7. Anything else is
    /// `InvalidArgument("Invalid week settings")`.
    ///
    /// ```
    /// assert!(xtime::WeekSettings::new(1, 4, &[6, 7]).is_ok());
    /// assert!(xtime::WeekSettings::new(1, 8, &[6, 7]).is_err());
    /// ```
    pub fn new(first_day: u8, minimal_days: u8, weekend: &[u8]) -> Result<WeekSettings> {
        let invalid = || Error::InvalidArgument("Invalid week settings".to_string());
        if !(1..=7).contains(&first_day) || !(1..=7).contains(&minimal_days) {
            return Err(invalid());
        }
        let mut mask = 0u8;
        for day in weekend {
            if !(1..=7).contains(day) {
                return Err(invalid());
            }
            // day - 1 is in 0..=6.
            mask |= 1u8
                .checked_shl(u32::from(day.saturating_sub(1)))
                .unwrap_or(0);
        }
        Ok(WeekSettings {
            first_day,
            minimal_days,
            weekend: mask,
        })
    }

    /// Unvalidated constructor for built-in tables. Values must satisfy the
    /// rules of [`WeekSettings::new`]; `weekend_mask` has bit `n - 1` set for
    /// ISO weekday `n`.
    pub(crate) const fn from_parts(
        first_day: u8,
        minimal_days: u8,
        weekend_mask: u8,
    ) -> WeekSettings {
        WeekSettings {
            first_day,
            minimal_days,
            weekend: weekend_mask & 0b111_1111,
        }
    }

    /// First day of the week, 1 = Monday … 7 = Sunday.
    ///
    /// ```
    /// assert_eq!(xtime::WeekSettings::ISO.first_day(), 1);
    /// ```
    pub fn first_day(self) -> u8 {
        self.first_day
    }

    /// Minimal number of days of a year's first week that lie in that year.
    ///
    /// ```
    /// assert_eq!(xtime::WeekSettings::ISO.minimal_days(), 4);
    /// ```
    pub fn minimal_days(self) -> u8 {
        self.minimal_days
    }

    /// The weekend days in ascending order.
    ///
    /// ```
    /// assert_eq!(xtime::WeekSettings::ISO.weekend(), vec![6, 7]);
    /// ```
    pub fn weekend(self) -> Vec<u8> {
        (1u8..=7).filter(|day| self.is_weekend(*day)).collect()
    }

    /// `true` when ISO weekday `iso_weekday` is a weekend day.
    pub(crate) fn is_weekend(self, iso_weekday: u8) -> bool {
        // The weekday is in 1..=7, so the shift is by 0..=6.
        let bit = 1u8
            .checked_shl(u32::from(iso_weekday.saturating_sub(1)))
            .unwrap_or(0);
        (1..=7).contains(&iso_weekday) && self.weekend & bit != 0
    }
}

/// Region subtag of a locale, stored inline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Region {
    bytes: [u8; 3],
    len: u8,
}

impl Region {
    const NONE: Region = Region {
        bytes: [0; 3],
        len: 0,
    };

    fn new(region: Option<&str>) -> Region {
        let Some(region) = region else {
            return Region::NONE;
        };
        let mut bytes = [0u8; 3];
        let mut len = 0u8;
        for (slot, b) in bytes.iter_mut().zip(region.bytes()) {
            *slot = b.to_ascii_uppercase();
            len = len.saturating_add(1);
        }
        Region { bytes, len }
    }

    fn as_str(&self) -> Option<&str> {
        if self.len == 0 {
            return None;
        }
        std::str::from_utf8(self.bytes.get(..usize::from(self.len))?).ok()
    }
}

#[derive(Debug, Clone)]
enum DataRef {
    Static(&'static LocaleData),
    Shared(Arc<LocaleData>),
}

/// A resolved locale: the tag that was asked for plus the data that serves
/// it.
///
/// ```
/// use xtime::Locale;
/// let loc = Locale::resolve("en-AU");
/// assert_eq!(loc.tag(), "en-AU");            // what was asked for
/// assert_eq!(loc.data().tag, "en-US");       // what serves it
/// assert!(Locale::is_available("en-GB"));
/// ```
#[derive(Debug, Clone)]
pub struct Locale {
    tag: Arc<str>,
    data: DataRef,
    region: Region,
}

static REGISTRY: RwLock<BTreeMap<String, Arc<LocaleData>>> = RwLock::new(BTreeMap::new());

/// Built-in data for an exact lower-case tag.
fn builtin(key: &str) -> Option<&'static LocaleData> {
    match key {
        "en" | "en-us" => Some(&en::EN_US),
        "en-gb" => Some(&en::EN_GB),
        _ => {
            #[cfg(feature = "locales")]
            {
                data::builtin(key)
            }
            #[cfg(not(feature = "locales"))]
            {
                None
            }
        }
    }
}

/// Registered or built-in data for a lower-case tag, dropping subtags from
/// the right until something matches (`en-au` → `en`). A tag is never both
/// registered and built in (`Locale::register` refuses built-in tags).
fn lookup(key_lowercase: &str) -> Option<DataRef> {
    let mut key = key_lowercase;
    // Bounded by the number of subtags (at most MAX_LOCALE_TAG / 2).
    loop {
        if key.is_empty() {
            return None;
        }
        let registered = read_lock(&REGISTRY).get(key).cloned();
        if let Some(data) = registered {
            return Some(DataRef::Shared(data));
        }
        if let Some(data) = builtin(key) {
            return Some(DataRef::Static(data));
        }
        let idx = key.rfind('-')?;
        key = key.get(..idx).unwrap_or("");
    }
}

impl Locale {
    /// The `en-US` locale.
    pub(crate) fn en_us() -> Locale {
        Locale {
            tag: Arc::from("en-US"),
            data: DataRef::Static(&en::EN_US),
            region: Region::new(Some("US")),
        }
    }

    fn from_parsed(parsed: &ParsedTag) -> Locale {
        let data = lookup(&parsed.base.to_ascii_lowercase()).unwrap_or(DataRef::Static(&en::EN_US));
        Locale {
            tag: Arc::from(parsed.tag.as_str()),
            data,
            region: Region::new(parsed.region.as_deref()),
        }
    }

    /// Resolves a BCP-47 tag. Never fails: the lookup ignores case, strips a
    /// `-x-` suffix, drops subtags from the right (`en-AU` → `en`) and
    /// finally falls back to `en-US`. [`Locale::tag`] still reports the tag
    /// that was asked for; a malformed tag is reported as `en-US`.
    ///
    /// ```
    /// use xtime::Locale;
    /// assert_eq!(Locale::resolve("EN-gb").data().tag, "en-GB");
    /// assert_eq!(Locale::resolve("tlh").data().tag, "en-US");
    /// assert_eq!(Locale::resolve("not a tag!").tag(), "en-US");
    /// ```
    pub fn resolve(tag: &str) -> Locale {
        match parse_locale_tag(tag) {
            Ok(parsed) => Locale::from_parsed(&parsed),
            Err(_) => Locale::en_us(),
        }
    }

    /// Adds a locale under its own tag, or replaces the one registered
    /// under that tag before.
    ///
    /// Fails with `InvalidArgument` when
    ///
    /// - the tag is malformed;
    /// - the tag is one of the built-in locales (`en`, `en-US`, `en-GB`
    ///   and the shipped locale files): what a built-in tag means cannot
    ///   be changed for the rest of the process, so register your data
    ///   under a tag of your own, such as `en-AU` or `tlh`;
    /// - a string is longer than 256 bytes, all strings together are
    ///   longer than 65 536 bytes (counted once for the Gregorian tables
    ///   and once for each entry of [`LocaleData::calendars`]), or a
    ///   string contains a control character;
    /// - the tag carries an extension (`tlh-u-nu-arab`, `en-t-ja`): a
    ///   locale is registered under its language, script, region and
    ///   variants only, and a numbering system belongs in
    ///   [`LocaleData::numbering`];
    /// - a list pattern does not hold `{0}` and `{1}` exactly once each, a
    ///   unit or relative-time pattern holds `{0}` more than once or any
    ///   other brace (no `{0}` at all is allowed: the number is then not
    ///   printed), or a date-time join pattern repeats a placeholder;
    /// - a skeleton or range table holds more than 4 096 entries;
    /// - the registry already holds 1 024 locales.
    ///
    /// A preset pattern that is left empty is not an error: that slot
    /// then uses the `en-US` pattern (an empty `date_med` prints
    /// `MMM d, y` with the locale's own month names). Empty relative-time,
    /// unit and list patterns fall back to English text in the same way.
    ///
    /// The data is otherwise trusted: its text is written to output as it
    /// is. Register locales from your own code, not from user input.
    ///
    /// ```
    /// use xtime::Locale;
    /// let mut data = Locale::resolve("en-US").data().clone();
    /// data.tag = "tlh".into();
    /// assert!(Locale::register(data.clone()).is_ok());
    /// assert!(Locale::is_available("tlh"));
    /// data.tag = "not a tag".into();
    /// assert!(Locale::register(data.clone()).is_err());
    /// data.tag = "en-US".into(); // built in
    /// assert!(Locale::register(data.clone()).is_err());
    /// data.tag = "tlh".into();
    /// data.lists[0].middle = "{0}, {1}{1}".into(); // repeats a placeholder
    /// assert!(Locale::register(data).is_err());
    /// ```
    pub fn register(data: LocaleData) -> Result<()> {
        let parsed = parse_locale_tag(&data.tag)?;
        if parsed.tag != parsed.base {
            return Err(Error::InvalidArgument(format!(
                "the locale tag {} carries an extension; register the data under {}",
                echo(&data.tag),
                echo(&parsed.base)
            )));
        }
        let key = parsed.base.to_ascii_lowercase();
        if builtin(&key).is_some() {
            return Err(Error::InvalidArgument(format!(
                "the locale {} is built in and cannot be replaced; register the data under another tag",
                echo(&parsed.base)
            )));
        }
        validate::validate(&data)?;
        let new = Arc::new(data);
        let mut registry = write_lock(&REGISTRY);
        if !registry.contains_key(&key) && registry.len() >= MAX_LOCALES {
            return Err(Error::InvalidArgument(
                "the locale registry is full".to_string(),
            ));
        }
        let replaced = registry.insert(key, new);
        drop(registry);
        // The replaced data is dropped after the lock is released.
        drop(replaced);
        Ok(())
    }

    /// `true` when the tag resolves to registered or built-in data without
    /// the final `en-US` fallback.
    ///
    /// ```
    /// use xtime::Locale;
    /// assert!(Locale::is_available("en"));
    /// assert!(Locale::is_available("en-AU"));
    /// assert!(!Locale::is_available("tlh"));
    /// ```
    pub fn is_available(tag: &str) -> bool {
        match parse_locale_tag(tag) {
            Ok(parsed) => lookup(&parsed.base.to_ascii_lowercase()).is_some(),
            Err(_) => false,
        }
    }

    /// The tag that was asked for (without any `-x-` suffix).
    ///
    /// ```
    /// assert_eq!(xtime::Locale::resolve("en-GB-x-private").tag(), "en-GB");
    /// ```
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The data that serves this locale.
    ///
    /// ```
    /// assert_eq!(xtime::Locale::resolve("en").data().meridiems[0], "AM");
    /// ```
    pub fn data(&self) -> &LocaleData {
        match &self.data {
            DataRef::Static(data) => data,
            DataRef::Shared(data) => data,
        }
    }

    /// The region subtag in upper case, when the tag has one.
    pub(crate) fn region(&self) -> Option<&str> {
        self.region.as_str()
    }
}

/// Tags of every available locale: built-in ones in canonical case, then
/// registered ones.
pub(crate) fn available_tags() -> Vec<String> {
    let mut out: Vec<String> = vec!["en-US".to_string(), "en-GB".to_string()];
    #[cfg(feature = "locales")]
    out.extend(data::TAGS.iter().map(|t| (*t).to_string()));
    let registry = read_lock(&REGISTRY);
    for data in registry.values() {
        let tag = data.tag.to_string();
        if !out.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
            out.push(tag);
        }
    }
    out
}

/// A parsed BCP-47 tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedTag {
    /// The tag as given, without any `-x-` suffix.
    pub tag: String,
    /// Language, script, region and variants, as given (no extensions).
    pub base: String,
    /// Language subtag in lower case.
    pub language: String,
    /// Script subtag as given.
    pub script: Option<String>,
    /// Region subtag in upper case.
    pub region: Option<String>,
    /// `-u-nu-` value when it names a known numbering system.
    pub numbering: Option<NumberingSystem>,
    /// `-u-ca-` value in lower case, with all its subtags
    /// (`islamic-umalqura`).
    pub calendar: Option<String>,
    /// `-u-fw-` value in lower case (`mon` … `sun`).
    pub first_day: Option<String>,
}

fn is_alpha(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic())
}

fn is_digit(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Strict BCP-47 tag grammar: language, up to three extended-language
/// subtags (`zh-yue`, `zh-cmn-Hans`), optional script, optional region,
/// variants, extensions. A `-x-` private-use suffix is stripped; `-u-nu-`
/// and `-u-ca-` keywords are extracted.
///
/// Errors are `InvalidArgument("Invalid locale tag …")`.
pub(crate) fn parse_locale_tag(tag: &str) -> Result<ParsedTag> {
    let bad = || Error::InvalidArgument(format!("Invalid locale tag {}", echo(tag)));
    if tag.is_empty() || tag.len() > MAX_LOCALE_TAG || !tag.is_ascii() {
        return Err(bad());
    }
    // At most MAX_LOCALE_TAG / 2 + 1 subtags.
    let mut subtags = tag.split('-').peekable();
    for subtag in tag.split('-') {
        if subtag.is_empty()
            || subtag.len() > 8
            || !subtag.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(bad());
        }
    }
    let language = subtags.next().ok_or_else(bad)?;
    if !is_alpha(language) || language.len() < 2 || language.len() == 4 {
        return Err(bad());
    }
    let mut base = language.to_string();
    let mut script = None;
    let mut region = None;
    // RFC 5646: a two- or three-letter language may be followed by up to
    // three extended-language subtags of exactly three letters. A region
    // is two letters or three digits, so the two cannot be confused.
    if language.len() <= 3 {
        for _ in 0..3 {
            let Some(extlang) = subtags.next_if(|s| s.len() == 3 && is_alpha(s)) else {
                break;
            };
            base.push('-');
            base.push_str(extlang);
        }
    }
    if let Some(next) = subtags.next_if(|s| s.len() == 4 && is_alpha(s)) {
        base.push('-');
        base.push_str(next);
        script = Some(next.to_string());
    }
    if let Some(next) =
        subtags.next_if(|s| (s.len() == 2 && is_alpha(s)) || (s.len() == 3 && is_digit(s)))
    {
        base.push('-');
        base.push_str(next);
        region = Some(next.to_ascii_uppercase());
    }
    while let Some(next) = subtags.next_if(|s| {
        s.len() >= 5 || (s.len() == 4 && s.bytes().next().is_some_and(|b| b.is_ascii_digit()))
    }) {
        base.push('-');
        base.push_str(next);
    }
    let mut kept = base.clone();
    let mut numbering = None;
    let mut calendar: Option<String> = None;
    let mut first_day: Option<String> = None;
    while let Some(singleton) = subtags.next() {
        if singleton.len() != 1 {
            return Err(bad());
        }
        if singleton.eq_ignore_ascii_case("x") {
            // Private use: the rest is dropped (it must not be empty).
            if subtags.peek().is_none() {
                return Err(bad());
            }
            break;
        }
        kept.push('-');
        kept.push_str(singleton);
        let is_unicode_ext = singleton.eq_ignore_ascii_case("u");
        let mut count = 0usize;
        let mut key: Option<String> = None;
        // The value subtags of the current keyword, joined with `-`.
        let mut value = String::new();
        let mut finish = |key: &Option<String>, value: &str| {
            if value.is_empty() {
                return;
            }
            match key.as_deref() {
                // Only the first value subtag names the numbering system.
                Some("nu") => numbering = value.split('-').next().and_then(|v| v.parse().ok()),
                Some("ca") => calendar = Some(value.to_string()),
                Some("fw") => first_day = Some(value.to_string()),
                _ => {}
            }
        };
        while let Some(part) = subtags.next_if(|s| s.len() >= 2) {
            kept.push('-');
            kept.push_str(part);
            count = count.saturating_add(1);
            if !is_unicode_ext {
                continue;
            }
            if part.len() == 2 {
                finish(&key, &value);
                key = Some(part.to_ascii_lowercase());
                value.clear();
            } else if key.is_some() {
                if !value.is_empty() {
                    value.push('-');
                }
                value.push_str(&part.to_ascii_lowercase());
            }
        }
        finish(&key, &value);
        if count == 0 {
            return Err(bad());
        }
    }
    Ok(ParsedTag {
        tag: kept,
        base,
        language: language.to_ascii_lowercase(),
        script,
        region,
        numbering,
        calendar,
        first_day,
    })
}

/// The tag without the `ca` keyword of its `-u-` extension when that
/// keyword names a calendar xtime does not have (`ja-u-ca-japanese` → `ja`).
/// Every other tag, also a malformed one, comes back unchanged.
pub(crate) fn without_unsupported_calendar(tag: &str) -> String {
    let unsupported = parse_locale_tag(tag)
        .ok()
        .and_then(|parsed| parsed.calendar)
        .is_some_and(|name| name.parse::<Calendar>().is_err());
    if !unsupported {
        return tag.to_string();
    }
    // The tag is well formed and at most MAX_LOCALE_TAG bytes long.
    let mut kept: Vec<&str> = Vec::new();
    let mut in_unicode_ext = false;
    let mut in_calendar = false;
    for subtag in tag.split('-') {
        if subtag.eq_ignore_ascii_case("x") && !kept.is_empty() {
            // Private use: the rest is not part of the tag.
            break;
        }
        if subtag.len() == 1 && !kept.is_empty() {
            // A `-u` left without keywords is removed again.
            if in_unicode_ext && kept.last().is_some_and(|s| s.eq_ignore_ascii_case("u")) {
                kept.pop();
            }
            in_unicode_ext = subtag.eq_ignore_ascii_case("u");
            in_calendar = false;
        } else if in_unicode_ext && subtag.len() == 2 {
            in_calendar = subtag.eq_ignore_ascii_case("ca");
        }
        if !(in_unicode_ext && in_calendar) {
            kept.push(subtag);
        }
    }
    if in_unicode_ext && kept.last().is_some_and(|s| s.eq_ignore_ascii_case("u")) {
        kept.pop();
    }
    kept.join("-")
}

/// The language subtag `Intl` uses for one of the three withdrawn ISO 639
/// codes it still reads (`in` is Indonesian, `id`); any other subtag
/// comes back unchanged.
pub(crate) fn canonical_language(language: &str) -> &str {
    match language {
        "in" => "id",
        "iw" => "he",
        "ji" => "yi",
        other => other,
    }
}

/// The ISO weekday (1 = Monday … 7 = Sunday) a `-u-fw-` value names.
fn first_day_of_keyword(value: &str) -> Option<u8> {
    const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let at = DAYS.iter().position(|day| *day == value)?;
    u8::try_from(at).ok()?.checked_add(1)
}

/// Per-value locale configuration carried by `DateTime` and `Duration`
/// (Luxon's internal `Locale` object).
#[derive(Debug, Clone)]
pub(crate) struct LocaleConfig {
    /// Resolved handle.
    pub locale: Locale,
    /// Luxon `specifiedLocale != null`: the locale was given explicitly (in
    /// options or through the default-locale setting).
    pub specified: bool,
    /// Explicit numbering system.
    pub numbering: Option<NumberingSystem>,
    /// Explicit output calendar.
    pub calendar: Option<Calendar>,
    /// Explicit week settings.
    pub week: Option<WeekSettings>,
}

impl LocaleConfig {
    /// `en-US` with nothing specified.
    pub(crate) fn en_us() -> LocaleConfig {
        LocaleConfig {
            locale: Locale::en_us(),
            specified: false,
            numbering: None,
            calendar: None,
            week: None,
        }
    }

    fn build(o: &LocaleOptions, ctx: &Ctx) -> (LocaleConfig, Option<String>) {
        // R§2.5 steps 1-4. xtime's "system locale" is always en-US.
        let (locale, specified, parsed) = match &o.locale {
            Some(tag) => match parse_locale_tag(tag) {
                Ok(parsed) => (Locale::from_parsed(&parsed), true, Some(parsed)),
                Err(_) => (Locale::en_us(), true, None),
            },
            None => match &ctx.default_locale {
                Some(locale) => (locale.clone(), true, parse_locale_tag(locale.tag()).ok()),
                None => (Locale::en_us(), false, None),
            },
        };
        let tag_numbering = parsed.as_ref().and_then(|p| p.numbering);
        let tag_calendar = parsed.and_then(|p| p.calendar);
        let numbering = o
            .numbering_system
            .or(ctx.default_numbering)
            .or(tag_numbering);
        let explicit_calendar = o.output_calendar.or(ctx.default_calendar);
        let mut unsupported = None;
        let calendar = match (explicit_calendar, tag_calendar) {
            (Some(cal), _) => Some(cal),
            (None, Some(name)) => match name.parse::<Calendar>() {
                Ok(cal) => Some(cal),
                Err(_) => {
                    unsupported = Some(name);
                    None
                }
            },
            (None, None) => None,
        };
        let week = o.week_settings.or(ctx.default_week);
        (
            LocaleConfig {
                locale,
                specified,
                numbering,
                calendar,
                week,
            },
            unsupported,
        )
    }

    /// Luxon `Locale.fromOpts` / `Locale.create` (R§2.5): explicit options,
    /// then the settings defaults, then `-u-` keywords of the tag.
    ///
    /// Fails with `UnsupportedCalendar` when the tag asks (through `-u-ca-`)
    /// for a calendar that is not built in and nothing overrides it.
    pub(crate) fn from_options(o: &LocaleOptions, ctx: &Ctx) -> Result<LocaleConfig> {
        match LocaleConfig::build(o, ctx) {
            (config, None) => Ok(config),
            (_, Some(name)) => Err(Error::UnsupportedCalendar(echo(&name))),
        }
    }

    /// The configuration of the context's defaults. Infallible: a default
    /// locale that asks for an unsupported calendar gets the Gregorian one.
    pub(crate) fn from_ctx(ctx: &Ctx) -> LocaleConfig {
        LocaleConfig::build(&LocaleOptions::default(), ctx).0
    }

    /// Luxon `Locale#clone(alts)`: empty options return a copy; otherwise
    /// each missing option falls back to this configuration's value.
    pub(crate) fn merged(&self, o: &LocaleOptions, ctx: &Ctx) -> Result<LocaleConfig> {
        if o.is_empty() {
            return Ok(self.clone());
        }
        let combined = LocaleOptions {
            // The stored tag was accepted when the value was made (a
            // calendar keyword xtime does not have was ignored then), so
            // it is not validated again: only a tag given in `o` can fail.
            locale: o.locale.clone().or_else(|| {
                if self.specified {
                    Some(without_unsupported_calendar(self.locale.tag()))
                } else {
                    None
                }
            }),
            numbering_system: o.numbering_system.or(self.numbering),
            output_calendar: o.output_calendar.or(self.calendar),
            week_settings: o.week_settings.or(self.week),
        };
        LocaleConfig::from_options(&combined, ctx)
    }

    /// Luxon `Locale#equals`: tag, numbering system and output calendar.
    /// Week settings are not compared (quirk 22).
    pub(crate) fn equals(&self, other: &LocaleConfig) -> bool {
        self.locale.tag() == other.locale.tag()
            && self.numbering == other.numbering
            && self.calendar == other.calendar
    }

    /// The numbering system in effect: the explicit one, else the locale's.
    pub(crate) fn numbering_system(&self) -> NumberingSystem {
        self.numbering.unwrap_or(self.data().numbering)
    }

    /// The digits of the numbering system in effect.
    pub(crate) fn digits(&self) -> [char; 10] {
        self.numbering_system().digits()
    }

    /// The week settings in effect: the explicit ones; else those of a
    /// registered locale whose tag is exactly the one asked for (its
    /// `week` is the author's statement about that very tag); else those
    /// of the tag's region; else those of the data found for its language;
    /// else those of the language's likely region. A `-u-fw-` keyword in
    /// the tag (`en-US-u-fw-mon`) then sets the first day of the week, as
    /// `Intl.Locale#getWeekInfo` does; explicit settings are not changed
    /// by it.
    pub(crate) fn week_settings(&self) -> WeekSettings {
        if let Some(week) = self.week {
            return week;
        }
        let parsed = parse_locale_tag(self.locale.tag()).ok();
        let base = self.week_settings_of_tag(parsed.as_ref());
        let first_day = parsed
            .and_then(|p| p.first_day)
            .and_then(|name| first_day_of_keyword(&name));
        match first_day {
            Some(first_day) => WeekSettings { first_day, ..base },
            None => base,
        }
    }

    /// The week settings of the tag without its `fw` keyword.
    fn week_settings_of_tag(&self, parsed: Option<&ParsedTag>) -> WeekSettings {
        if let DataRef::Shared(data) = &self.locale.data {
            let asked = parsed
                .map(|parsed| parsed.base.as_str())
                .unwrap_or_default();
            if data.tag.eq_ignore_ascii_case(asked) {
                return data.week;
            }
        }
        if let Some(region) = self.locale.region() {
            return week::week_settings_for_region(Some(region));
        }
        // No region: the data found for this language knows its week; a
        // language served by fallback data uses its likely region instead.
        let language = |tag: &str| {
            let subtag = tag.split('-').next().unwrap_or("").to_ascii_lowercase();
            canonical_language(&subtag).to_string()
        };
        let asked = language(self.locale.tag());
        if asked == language(&self.data().tag) {
            self.data().week
        } else {
            week::week_settings_for_language(&asked)
        }
    }

    /// The locale data.
    pub(crate) fn data(&self) -> &LocaleData {
        self.locale.data()
    }

    /// The output calendar when it is not the Gregorian one.
    pub(crate) fn other_calendar(&self) -> Option<Calendar> {
        match self.calendar {
            None | Some(Calendar::Gregory | Calendar::Iso8601) => None,
            Some(cal) => Some(cal),
        }
    }

    /// The tables of `data` for the output calendar.
    fn calendar_tables_of(cal: Calendar, data: &LocaleData) -> Option<&CalendarData> {
        let tables = &data.calendars;
        match cal {
            Calendar::Gregory | Calendar::Iso8601 => None,
            Calendar::Buddhist => tables.buddhist.as_deref(),
            Calendar::Roc => tables.roc.as_deref(),
            Calendar::Islamic
            | Calendar::IslamicCivil
            | Calendar::IslamicTbla
            | Calendar::IslamicUmalqura
            | Calendar::IslamicRgsa => tables.islamic.as_deref(),
        }
    }

    /// The locale's own tables for the output calendar, when the calendar
    /// is not Gregorian and the locale has them.
    pub(crate) fn calendar_data(&self) -> Option<&CalendarData> {
        LocaleConfig::calendar_tables_of(self.other_calendar()?, self.data())
    }

    /// The tables the names of the output calendar are read from: the
    /// locale's own, else the English ones. `None` for the Gregorian
    /// calendar.
    pub(crate) fn calendar_names(&self) -> Option<&CalendarData> {
        let cal = self.other_calendar()?;
        LocaleConfig::calendar_tables_of(cal, self.data())
            .or_else(|| LocaleConfig::calendar_tables_of(cal, &en::EN_US))
    }

    /// The preset patterns in effect: those of the output calendar when
    /// the locale has them, else the Gregorian ones.
    pub(crate) fn patterns(&self) -> &PresetPatterns {
        self.calendar_data()
            .map_or(&self.data().patterns, |c| &c.patterns)
    }

    /// The date skeleton table in effect.
    pub(crate) fn date_skeletons(&self) -> SkeletonTable<'_> {
        match self.calendar_data() {
            Some(calendar) => SkeletonTable::Packed(&calendar.date_skeletons),
            None => SkeletonTable::Pairs(&self.data().date_skeletons),
        }
    }

    /// The time skeleton table in effect.
    pub(crate) fn time_skeletons(&self) -> SkeletonTable<'_> {
        match self.calendar_data() {
            Some(calendar) => SkeletonTable::Packed(&calendar.time_skeletons),
            None => SkeletonTable::Pairs(&self.data().time_skeletons),
        }
    }

    /// The range pattern table in effect.
    pub(crate) fn range_patterns(&self) -> RangeTable<'_> {
        match self.calendar_data() {
            Some(calendar) => RangeTable::Packed(&calendar.range_patterns),
            None => RangeTable::Entries(&self.data().range_patterns),
        }
    }

    /// The weekday names in effect: those the locale uses with the output
    /// calendar, else its usual ones.
    pub(crate) fn weekdays(&self) -> &NameForms<7> {
        self.calendar_data()
            .map_or(&self.data().weekdays, |c| &c.weekdays)
    }

    /// The month names in effect: those of the output calendar (the
    /// English ones when the locale has none), else the Gregorian ones.
    pub(crate) fn months(&self) -> &NameForms<12> {
        self.calendar_names()
            .map_or(&self.data().months, |c| &c.months)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ctx;

    #[test]
    fn tag_parsing() {
        let p = parse_locale_tag("en-US").unwrap();
        assert_eq!(
            (p.tag.as_str(), p.base.as_str(), p.language.as_str()),
            ("en-US", "en-US", "en")
        );
        assert_eq!(p.region.as_deref(), Some("US"));
        let p = parse_locale_tag("zh-Hant-tw").unwrap();
        assert_eq!(p.script.as_deref(), Some("Hant"));
        assert_eq!(p.region.as_deref(), Some("TW"));
        let p = parse_locale_tag("es-419").unwrap();
        assert_eq!(p.region.as_deref(), Some("419"));
        let p = parse_locale_tag("en-US-u-nu-arab-ca-islamic").unwrap();
        assert_eq!(p.tag, "en-US-u-nu-arab-ca-islamic");
        assert_eq!(p.base, "en-US");
        assert_eq!(p.numbering, Some(NumberingSystem::Arab));
        assert_eq!(p.calendar.as_deref(), Some("islamic"));
        let p = parse_locale_tag("de-DE-x-private-stuff").unwrap();
        assert_eq!(p.tag, "de-DE");
        let p = parse_locale_tag("en-u-ca-buddhist-x-foo").unwrap();
        assert_eq!(p.tag, "en-u-ca-buddhist");
        assert_eq!(p.calendar.as_deref(), Some("buddhist"));
        let p = parse_locale_tag("ca-valencia").unwrap();
        assert_eq!(p.base, "ca-valencia");
        let p = parse_locale_tag("de-1996").unwrap();
        assert_eq!((p.base.as_str(), p.region), ("de-1996", None));
        let p = parse_locale_tag("en-t-ja-u-nu-thai").unwrap();
        assert_eq!(p.numbering, Some(NumberingSystem::Thai));
        let p = parse_locale_tag("en-u-nu-bogus").unwrap();
        assert_eq!(p.numbering, None);
    }

    #[test]
    fn bad_tags() {
        let long = format!("en-{}", "abcdefgh-".repeat(10));
        for bad in [
            "",
            "e",
            "en_US",
            "en-",
            "-en",
            "en--US",
            "en-US-",
            "123",
            "en-toolongsubtag",
            "en us",
            "en-u",
            "en-x",
            "en-US-a",
            "é",
            "en-\u{0}",
            "abcd",
            long.as_str(),
            "en-u-",
            "c",
        ] {
            let e = parse_locale_tag(bad).unwrap_err();
            assert!(e.reason().starts_with("Invalid locale tag"), "{bad}");
        }
    }

    #[test]
    fn resolution() {
        assert_eq!(Locale::resolve("en").data().tag, "en-US");
        assert_eq!(Locale::resolve("en-us").tag(), "en-us");
        assert_eq!(Locale::resolve("EN-GB").data().tag, "en-GB");
        assert_eq!(Locale::resolve("en-AU").data().tag, "en-US");
        assert_eq!(Locale::resolve("en-AU").region(), Some("AU"));
        assert_eq!(Locale::resolve("en").region(), None);
        assert_eq!(Locale::resolve("xx-YY").data().tag, "en-US");
        assert_eq!(Locale::resolve("xx-YY").tag(), "xx-YY");
        assert_eq!(Locale::resolve("").tag(), "en-US");
        assert_eq!(Locale::resolve(&"x".repeat(5000)).tag(), "en-US");
        assert!(Locale::is_available("en-GB-oxendict"));
        assert!(!Locale::is_available("xx"));
        assert!(!Locale::is_available("%%"));
    }

    #[test]
    fn registry() {
        let mut data = en::EN_US.clone();
        data.tag = "tlh-QO".into();
        data.meridiems = ["bef".into(), "aft".into()];
        assert!(!Locale::is_available("tlh-QO"));
        Locale::register(data.clone()).unwrap();
        assert!(Locale::is_available("TLH-qo"));
        assert!(!Locale::is_available("tlh"));
        let loc = Locale::resolve("tlh-qo-u-nu-latn");
        assert_eq!(loc.data().meridiems[0], "bef");
        assert_eq!(loc.tag(), "tlh-qo-u-nu-latn");
        // Replacing keeps one entry.
        data.meridiems = ["x".into(), "y".into()];
        Locale::register(data.clone()).unwrap();
        assert_eq!(Locale::resolve("tlh-QO").data().meridiems[0], "x");
        assert!(available_tags().iter().any(|t| t == "tlh-QO"));
        assert!(available_tags().iter().any(|t| t == "en-US"));
        data.tag = "bad tag".into();
        assert!(Locale::register(data).is_err());
    }

    #[test]
    fn calendars_and_week_settings() {
        assert_eq!("GREGORY".parse::<Calendar>().unwrap(), Calendar::Gregory);
        assert_eq!("gregorian".parse::<Calendar>().unwrap(), Calendar::Gregory);
        assert_eq!("iso8601".parse::<Calendar>().unwrap(), Calendar::Iso8601);
        assert_eq!("buddhist".parse::<Calendar>().unwrap(), Calendar::Buddhist);
        assert_eq!("roc".parse::<Calendar>().unwrap(), Calendar::Roc);
        let e = "hebrew".parse::<Calendar>().unwrap_err();
        assert_eq!(e, Error::UnsupportedCalendar("hebrew".to_string()));
        assert_eq!(Calendar::Roc.name(), "roc");
        for cal in [
            Calendar::Gregory,
            Calendar::Iso8601,
            Calendar::Buddhist,
            Calendar::Roc,
            Calendar::Islamic,
            Calendar::IslamicCivil,
            Calendar::IslamicTbla,
            Calendar::IslamicUmalqura,
            Calendar::IslamicRgsa,
        ] {
            assert_eq!(cal.to_string().parse::<Calendar>().unwrap(), cal);
            assert_eq!(
                cal.to_string()
                    .to_ascii_uppercase()
                    .parse::<Calendar>()
                    .unwrap(),
                cal
            );
        }
        assert_eq!(
            "islamicc".parse::<Calendar>().unwrap(),
            Calendar::IslamicCivil
        );
        assert!("islamic-".parse::<Calendar>().is_err());
        assert!("islamic-civil-x".parse::<Calendar>().is_err());

        assert_eq!(WeekSettings::new(1, 4, &[6, 7]).unwrap(), WeekSettings::ISO);
        assert_eq!(
            WeekSettings::new(7, 1, &[7, 6, 6]).unwrap(),
            WeekSettings::US
        );
        assert_eq!(WeekSettings::from_parts(7, 1, 0b110_0000), WeekSettings::US);
        assert_eq!(
            WeekSettings::new(6, 1, &[5, 6]).unwrap().weekend(),
            vec![5, 6]
        );
        assert_eq!(
            WeekSettings::new(1, 1, &[]).unwrap().weekend(),
            Vec::<u8>::new()
        );
        for (f, m, w) in [
            (0u8, 1u8, &[6u8][..]),
            (8, 1, &[6]),
            (1, 0, &[6]),
            (1, 8, &[6]),
            (1, 1, &[0]),
            (1, 1, &[8]),
        ] {
            let e = WeekSettings::new(f, m, w).unwrap_err();
            assert_eq!(e.reason(), "Invalid week settings");
        }
        assert!(WeekSettings::ISO.is_weekend(6) && WeekSettings::ISO.is_weekend(7));
        assert!(!WeekSettings::ISO.is_weekend(5) && !WeekSettings::ISO.is_weekend(0));
        assert!(!WeekSettings::ISO.is_weekend(200));
    }

    #[test]
    fn locale_config() {
        let ctx = ctx();
        let c = LocaleConfig::from_ctx(&ctx);
        assert_eq!(c.locale.tag(), "en-US");
        assert!(!c.specified);
        assert_eq!(c.digits(), NumberingSystem::Latn.digits());
        assert_eq!(c.week_settings(), WeekSettings::US);
        assert!(c.equals(&LocaleConfig::en_us()));

        let o = LocaleOptions::new().locale("en-GB");
        let gb = LocaleConfig::from_options(&o, &ctx).unwrap();
        assert!(gb.specified);
        assert_eq!(gb.data().tag, "en-GB");
        assert_eq!(gb.week_settings(), WeekSettings::ISO);
        assert!(!gb.equals(&c));

        // -u- keywords are used unless an explicit option overrides them.
        let o = LocaleOptions::new().locale("en-u-nu-arab-ca-buddhist");
        let u = LocaleConfig::from_options(&o, &ctx).unwrap();
        assert_eq!(u.numbering, Some(NumberingSystem::Arab));
        assert_eq!(u.calendar, Some(Calendar::Buddhist));
        assert_eq!(u.digits()[1], '١');
        let o = o
            .numbering_system(NumberingSystem::Thai)
            .output_calendar(Calendar::Roc);
        let u = LocaleConfig::from_options(&o, &ctx).unwrap();
        assert_eq!(u.numbering, Some(NumberingSystem::Thai));
        assert_eq!(u.calendar, Some(Calendar::Roc));

        let o = LocaleOptions::new().locale("en-u-ca-islamic");
        assert_eq!(
            LocaleConfig::from_options(&o, &ctx).unwrap().calendar,
            Some(Calendar::Islamic)
        );
        let o = LocaleOptions::new().locale("en-u-ca-islamic-umalqura-nu-arab");
        let u = LocaleConfig::from_options(&o, &ctx).unwrap();
        assert_eq!(u.calendar, Some(Calendar::IslamicUmalqura));
        assert_eq!(u.numbering, Some(NumberingSystem::Arab));
        let o = LocaleOptions::new().locale("en-u-ca-hebrew");
        assert_eq!(
            LocaleConfig::from_options(&o, &ctx).unwrap_err(),
            Error::UnsupportedCalendar("hebrew".to_string())
        );
        let o = o.output_calendar(Calendar::Gregory);
        assert!(LocaleConfig::from_options(&o, &ctx).is_ok());

        // A malformed tag falls back to en-US.
        let o = LocaleOptions::new().locale("???");
        assert_eq!(
            LocaleConfig::from_options(&o, &ctx).unwrap().locale.tag(),
            "en-US"
        );
    }

    #[test]
    fn merging() {
        let ctx = ctx();
        let base = LocaleConfig::from_options(
            &LocaleOptions::new()
                .locale("en-GB")
                .numbering_system(NumberingSystem::Beng),
            &ctx,
        )
        .unwrap();
        let same = base.merged(&LocaleOptions::new(), &ctx).unwrap();
        assert!(same.equals(&base));
        let m = base
            .merged(
                &LocaleOptions::new().output_calendar(Calendar::Buddhist),
                &ctx,
            )
            .unwrap();
        assert_eq!(m.locale.tag(), "en-GB");
        assert_eq!(m.numbering, Some(NumberingSystem::Beng));
        assert_eq!(m.calendar, Some(Calendar::Buddhist));
        let m = base
            .merged(&LocaleOptions::new().locale("en-US"), &ctx)
            .unwrap();
        assert_eq!(m.locale.tag(), "en-US");
        assert_eq!(m.numbering, Some(NumberingSystem::Beng));
        // Week settings are carried but not compared.
        let w = base
            .merged(&LocaleOptions::new().week_settings(WeekSettings::US), &ctx)
            .unwrap();
        assert_eq!(w.week_settings(), WeekSettings::US);
        assert!(w.equals(&base));
        // An unspecified locale stays unspecified.
        let plain = LocaleConfig::en_us();
        let m = plain
            .merged(
                &LocaleOptions::new().numbering_system(NumberingSystem::Arab),
                &ctx,
            )
            .unwrap();
        assert!(!m.specified);
    }
}
