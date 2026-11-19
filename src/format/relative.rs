// OWNER: WP4
//! `to_relative` and `to_relative_calendar` (R§3.11).

use crate::datetime::DateTime;
use crate::error::{Error, Result};
use crate::locale::en::EN_US;
use crate::locale::numbering::NumberingSystem;
use crate::locale::plural::plural_category;
use crate::locale::{LocaleConfig, PluralCategory, PluralForms, RelativeData};
use crate::options::{RelativeOptions, RelativeStyle, Rounding};
use crate::settings::{Ctx, ctx};
use crate::unit::Unit;
use crate::util::num::{SignDisplay, digit_char, format_decimal, js_number_to_string, round_to};

/// The units `to_relative` picks from, largest first.
const RELATIVE_UNITS: [Unit; 6] = [
    Unit::Year,
    Unit::Month,
    Unit::Day,
    Unit::Hour,
    Unit::Minute,
    Unit::Second,
];

/// The units `to_relative_calendar` picks from.
const CALENDAR_UNITS: [Unit; 3] = [Unit::Year, Unit::Month, Unit::Day];

const ASCII_DIGITS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

/// The pattern of a plural category; a missing category uses `other`.
fn plural_form(forms: &PluralForms, category: PluralCategory) -> &str {
    let specific = match category {
        PluralCategory::Zero => forms.zero.as_deref(),
        PluralCategory::One => forms.one.as_deref(),
        PluralCategory::Two => forms.two.as_deref(),
        PluralCategory::Few => forms.few.as_deref(),
        PluralCategory::Many => forms.many.as_deref(),
        PluralCategory::Other => None,
    };
    specific.unwrap_or(&forms.other)
}

/// The words of the built-in locales for "in two days" and "two days ago"
/// (the same in every style). `RelativeData::auto` holds −1, 0 and +1 only.
const TWO_DAYS: [(&str, &str, &str); 8] = [
    ("de", "vorgestern", "übermorgen"),
    ("es", "anteayer", "pasado mañana"),
    ("fr", "avant-hier", "après-demain"),
    ("it", "l’altro ieri", "dopodomani"),
    ("ja", "一昨日", "明後日"),
    ("nl", "eergisteren", "overmorgen"),
    ("pt", "anteontem", "depois de amanhã"),
    ("ru", "позавчера", "послезавтра"),
];

/// The word for a difference of −2 or +2 days in the language of `tag`.
fn two_days_word(tag: &str, count: f64) -> Option<&'static str> {
    let language = tag.split('-').next().unwrap_or(tag);
    let (_, before, after) = TWO_DAYS
        .iter()
        .find(|(lang, _, _)| language.eq_ignore_ascii_case(lang))?;
    if count == -2.0 {
        Some(before)
    } else if count == 2.0 {
        Some(after)
    } else {
        None
    }
}

/// A non-negative number as `Intl.RelativeTimeFormat` prints it: at most
/// three fraction digits, grouped, in the digits and separators of the
/// locale configuration.
fn intl_number(magnitude: f64, loc: &LocaleConfig) -> String {
    let data = loc.data();
    let mut plain = String::new();
    format_decimal(
        &mut plain,
        magnitude,
        1,
        3,
        SignDisplay::Never,
        &ASCII_DIGITS,
        '.',
    );
    let (int_part, frac_part) = plain.split_once('.').unwrap_or((&plain, ""));
    let digits = loc.digits();
    let (decimal, group): (char, &str) = match loc.numbering_system() {
        NumberingSystem::Arab | NumberingSystem::Arabext => ('\u{66b}', "\u{66c}"),
        _ => (data.decimal_separator, &data.group_separator),
    };
    let len = int_part.len();
    // CLDR: group when the leading group would have at least
    // `min_grouping_digits` digits.
    let grouped = len >= usize::from(data.min_grouping_digits).saturating_add(3);
    let mut out = String::with_capacity(plain.len().saturating_add(8));
    for (i, b) in int_part.bytes().enumerate() {
        // `i < len`, so the subtraction cannot wrap.
        if grouped && i > 0 && len.saturating_sub(i) % 3 == 0 {
            out.push_str(group);
        }
        out.push(digit_char(&digits, b.wrapping_sub(b'0')));
    }
    if !frac_part.is_empty() {
        out.push(decimal);
        for b in frac_part.bytes() {
            out.push(digit_char(&digits, b.wrapping_sub(b'0')));
        }
    }
    out
}

/// Luxon's relative formatter: its own English text for `en-US`,
/// `Intl.RelativeTimeFormat` for every other locale. `auto` is
/// `numeric: "auto"` (`tomorrow`, `last month`). A negative zero is in the
/// past.
fn format_relative(
    count: f64,
    unit: Unit,
    style: RelativeStyle,
    auto: bool,
    loc: &LocaleConfig,
) -> Result<String> {
    let u = unit.index();
    if unit == Unit::Millisecond {
        // Neither Luxon's English table nor `Intl` has this unit.
        return Err(Error::invalid_unit(unit.plural()));
    }
    let s = match style {
        RelativeStyle::Long => 0,
        RelativeStyle::Short => 1,
        RelativeStyle::Narrow => 2,
    };
    let data = loc.data();
    let english = data.tag.eq_ignore_ascii_case("en-US");
    let has_patterns = |rel: &RelativeData| {
        rel.future
            .first()
            .and_then(|widths| widths.first())
            .is_some_and(|forms| !forms.other.is_empty())
    };
    // A registered locale without relative patterns speaks English.
    let rel = if has_patterns(&data.relative) {
        &data.relative
    } else {
        &EN_US.relative
    };
    if auto {
        let which = if count == 0.0 {
            Some(1)
        } else if count == -1.0 {
            Some(0)
        } else if count == 1.0 {
            Some(2)
        } else {
            None
        };
        let word = which.and_then(|w| rel.auto.get(u)?.get(s)?.get(w)?.as_deref());
        if let Some(word) = word {
            return Ok(word.to_string());
        }
        if unit == Unit::Day && has_patterns(&data.relative) {
            if let Some(word) = two_days_word(&data.tag, count) {
                return Ok(word.to_string());
            }
        }
    }
    let table = if count.is_sign_negative() {
        &rel.past
    } else {
        &rel.future
    };
    let magnitude = count.abs();
    let number = if english {
        js_number_to_string(magnitude)
    } else {
        intl_number(magnitude, loc)
    };
    let pattern = table
        .get(u)
        .and_then(|widths| widths.get(s))
        .map_or("{0}", |forms| {
            plural_form(forms, plural_category(data.plural, magnitude))
        });
    Ok(pattern.replacen("{0}", &number, 1))
}

/// What differs between the two public methods.
struct Plan<'a> {
    /// `to_relative_calendar`: compare calendar units, `numeric: "auto"`.
    calendary: bool,
    /// The units to pick from.
    units: &'a [Unit],
    /// The one unit to use, when given.
    unit: Option<Unit>,
}

/// Luxon `diffRelative(start, end, opts)`.
fn diff_relative(
    start: &DateTime,
    end: &DateTime,
    o: &RelativeOptions,
    plan: &Plan<'_>,
    ctx: &Ctx,
) -> Result<String> {
    let loc = end.loc().merged(&o.loc, ctx)?;
    let format = |count: f64, unit: Unit| -> Result<String> {
        let digits = if o.round || plan.calendary { 0 } else { 2 };
        let mode = if plan.calendary {
            Rounding::Round
        } else {
            o.rounding
        };
        format_relative(
            round_to(count, digits, mode),
            unit,
            o.style,
            plan.calendary,
            &loc,
        )
    };
    let differ = |unit: Unit| -> Result<f64> {
        if plan.calendary {
            if end.has_same(start, unit) {
                return Ok(0.0);
            }
            let from = start.start_of(unit)?;
            return Ok(end.start_of(unit)?.diff(&from, unit)?.get(unit));
        }
        Ok(end.diff(start, unit)?.get(unit))
    };
    if let Some(unit) = plan.unit {
        return format(differ(unit)?, unit);
    }
    for unit in plan.units {
        let count = differ(*unit)?;
        if count.abs() >= 1.0 {
            return format(count, *unit);
        }
    }
    let smallest = plan.units.last().copied().unwrap_or(Unit::Second);
    format(if start > end { -0.0 } else { 0.0 }, smallest)
}

/// The base of a comparison: the given one, else "now" in the zone of
/// `dt`.
fn base_of(dt: &DateTime, o: &RelativeOptions, ctx: &Ctx) -> Result<DateTime> {
    match &o.base {
        Some(base) => Ok(base.clone()),
        None => DateTime::from_ts(ctx.now(), dt.zone().clone(), dt.loc().clone()),
    }
}

impl DateTime {
    /// Luxon `toRelative()`: `in 2 days`, `3 hours ago`. Fails only within
    /// one unit of the range limits.
    ///
    /// Compares with the current time. See
    /// [`DateTime::to_relative_with`] for the rules and for a fixed base.
    ///
    /// ```
    /// use xtime::{DateTime, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().now(1_594_816_496_789));
    /// let now = DateTime::utc_now();
    /// assert_eq!(now.plus(xtime::Duration::from_days(2)).unwrap().to_relative().unwrap(), "in 2 days");
    /// assert_eq!(now.minus(xtime::Duration::from_hours(3)).unwrap().to_relative().unwrap(), "3 hours ago");
    /// assert_eq!(now.to_relative().unwrap(), "in 0 seconds");
    /// ```
    pub fn to_relative(&self) -> Result<String> {
        self.to_relative_with(&RelativeOptions::default())
    }

    /// [`DateTime::to_relative`] with options.
    ///
    /// - The unit is the first of years, months, days, hours, minutes and
    ///   seconds whose difference is at least one; `units` replaces that
    ///   list and `unit` names the one unit to use (weeks and quarters
    ///   included). Milliseconds cannot be used.
    /// - The number is truncated toward zero unless `rounding` says
    ///   otherwise; `round(false)` keeps two decimals.
    /// - `padding` (milliseconds) moves the value away from the base
    ///   before the unit is chosen.
    /// - `style`, `locale` and `numbering_system` choose the wording.
    ///   `en-US` uses Luxon's own English text (`in 2 hr.`).
    ///
    /// Fails when a difference cannot be computed near the range limits,
    /// for the millisecond unit, and when the locale tag asks for a
    /// calendar that is not built in.
    ///
    /// ```
    /// use xtime::{DateTime, Duration, RelativeOptions, RelativeStyle, Rounding, Unit};
    /// let base = DateTime::utc(2020, 6, 15, 12, 0, 0, 0).unwrap();
    /// let o = RelativeOptions::new().base(&base);
    /// let later = base.plus(Duration::from_hours(36)).unwrap();
    /// assert_eq!(later.to_relative_with(&o).unwrap(), "in 1 day");
    /// assert_eq!(later.to_relative_with(&o.clone().round(false)).unwrap(), "in 1.5 days");
    /// assert_eq!(later.to_relative_with(&o.clone().rounding(Rounding::Round)).unwrap(), "in 2 days");
    /// assert_eq!(later.to_relative_with(&o.clone().unit(Unit::Hour)).unwrap(), "in 36 hours");
    /// let short = o.clone().unit(Unit::Hour).style(RelativeStyle::Short);
    /// assert_eq!(later.to_relative_with(&short).unwrap(), "in 36 hr.");
    /// let earlier = base.minus(Duration::from_millis(1)).unwrap();
    /// assert_eq!(earlier.to_relative_with(&o).unwrap(), "0 seconds ago");
    /// ```
    pub fn to_relative_with(&self, o: &RelativeOptions) -> Result<String> {
        let ctx = ctx();
        let base = base_of(self, o, &ctx)?;
        let padding = if *self < base {
            o.padding.checked_neg().unwrap_or(i64::MAX)
        } else {
            o.padding
        };
        let end = if padding == 0 {
            self.clone()
        } else {
            self.plus(padding)?
        };
        let custom: Vec<Unit> = match o.units {
            Some(set) if o.unit.is_none() => set.iter().collect(),
            _ => Vec::new(),
        };
        let plan = Plan {
            calendary: false,
            units: if custom.is_empty() {
                &RELATIVE_UNITS
            } else {
                &custom
            },
            unit: o.unit,
        };
        diff_relative(&base, &end, o, &plan, &ctx)
    }

    /// Luxon `toRelativeCalendar()`: `tomorrow`, `last month`.
    ///
    /// Compares calendar units with the current time. See
    /// [`DateTime::to_relative_calendar_with`].
    ///
    /// ```
    /// use xtime::{DateTime, Duration, Settings, SettingsOverride};
    /// let _guard = Settings::scoped(SettingsOverride::builtin().now(1_594_816_496_789));
    /// let now = DateTime::utc_now();
    /// assert_eq!(now.to_relative_calendar().unwrap(), "today");
    /// assert_eq!(now.plus(Duration::from_days(1)).unwrap().to_relative_calendar().unwrap(), "tomorrow");
    /// assert_eq!(now.minus(Duration::from_days(2)).unwrap().to_relative_calendar().unwrap(), "2 days ago");
    /// ```
    pub fn to_relative_calendar(&self) -> Result<String> {
        self.to_relative_calendar_with(&RelativeOptions::default())
    }

    /// [`DateTime::to_relative_calendar`] with options.
    ///
    /// The unit is the first of years, months and days in which the two
    /// values differ, counted in whole calendar units (11 pm to 1 am is
    /// "tomorrow"); `unit` names the one unit to use instead. A difference
    /// of −1, 0 or +1 is a word when the locale has one. `round`,
    /// `rounding`, `padding` and `units` are not used, as in Luxon.
    ///
    /// ```
    /// use xtime::{DateTime, RelativeOptions, Unit};
    /// let base = DateTime::utc(2020, 6, 15, 12, 0, 0, 0).unwrap();
    /// let o = RelativeOptions::new().base(&base);
    /// let rel = |y, m, d| DateTime::utc_ymd(y, m, d).unwrap().to_relative_calendar_with(&o).unwrap();
    /// assert_eq!(rel(2020, 6, 16), "tomorrow");
    /// assert_eq!(rel(2020, 6, 14), "yesterday");
    /// assert_eq!(rel(2020, 7, 5), "next month");
    /// assert_eq!(rel(2017, 6, 15), "3 years ago");
    /// let weeks = o.clone().unit(Unit::Week);
    /// let next = DateTime::utc_ymd(2020, 6, 22).unwrap();
    /// assert_eq!(next.to_relative_calendar_with(&weeks).unwrap(), "next week");
    /// ```
    pub fn to_relative_calendar_with(&self, o: &RelativeOptions) -> Result<String> {
        let ctx = ctx();
        let base = base_of(self, o, &ctx)?;
        let plan = Plan {
            calendary: true,
            units: &CALENDAR_UNITS,
            unit: o.unit,
        };
        diff_relative(&base, self, o, &plan, &ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::Locale;

    fn config(tag: &str) -> LocaleConfig {
        LocaleConfig {
            locale: Locale::resolve(tag),
            specified: true,
            numbering: None,
            calendar: None,
            week: None,
        }
    }

    fn rel(count: f64, unit: Unit, style: RelativeStyle, auto: bool) -> String {
        format_relative(count, unit, style, auto, &LocaleConfig::en_us()).unwrap()
    }

    #[test]
    fn english_text_is_luxons_own() {
        use RelativeStyle::{Long, Narrow, Short};
        assert_eq!(rel(1.0, Unit::Day, Long, false), "in 1 day");
        assert_eq!(rel(-2.0, Unit::Day, Long, false), "2 days ago");
        assert_eq!(rel(1.5, Unit::Day, Long, false), "in 1.5 days");
        assert_eq!(rel(0.0, Unit::Second, Long, false), "in 0 seconds");
        assert_eq!(rel(-0.0, Unit::Second, Long, false), "0 seconds ago");
        assert_eq!(rel(2.0, Unit::Hour, Short, false), "in 2 hr.");
        assert_eq!(rel(2.0, Unit::Day, Narrow, false), "in 2 days");
        assert_eq!(rel(1.0, Unit::Quarter, Long, false), "in 1 quarter");
        assert_eq!(rel(-3.0, Unit::Week, Short, false), "3 wk. ago");
        // No grouping in Luxon's English text.
        assert_eq!(rel(-1500.0, Unit::Day, Long, false), "1500 days ago");
        assert_eq!(rel(1.0, Unit::Day, Long, true), "tomorrow");
        assert_eq!(rel(-1.0, Unit::Day, Long, true), "yesterday");
        assert_eq!(rel(0.0, Unit::Day, Long, true), "today");
        assert_eq!(rel(-0.0, Unit::Day, Long, true), "today");
        assert_eq!(rel(1.0, Unit::Year, Long, true), "next year");
        assert_eq!(rel(-1.0, Unit::Month, Long, true), "last month");
        assert_eq!(rel(0.0, Unit::Week, Long, true), "this week");
        assert_eq!(rel(2.0, Unit::Day, Long, true), "in 2 days");
        assert_eq!(rel(1.0, Unit::Hour, Long, true), "in 1 hour");
        assert!(
            format_relative(1.0, Unit::Millisecond, Long, false, &LocaleConfig::en_us()).is_err()
        );
    }

    #[test]
    fn numbers_of_other_locales_are_grouped() {
        let gb = config("en-GB");
        assert_eq!(intl_number(1500.0, &gb), "1,500");
        assert_eq!(intl_number(999.0, &gb), "999");
        assert_eq!(intl_number(1234567.0, &gb), "1,234,567");
        assert_eq!(intl_number(1.5, &gb), "1.5");
        assert_eq!(intl_number(0.0, &gb), "0");
        assert_eq!(
            format_relative(-1500.0, Unit::Day, RelativeStyle::Long, false, &gb).unwrap(),
            "1,500 days ago"
        );
        let mut deva = gb.clone();
        deva.numbering = Some(NumberingSystem::Deva);
        assert_eq!(intl_number(12.5, &deva), "१२.५");
    }
}
