// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP7
//! Date and era conversions for the output calendars.
//!
//! The Buddhist and Minguo (ROC) calendars share months and days with the
//! Gregorian calendar; only the year number and the era differ. The
//! Islamic calendars have their own years, months and days (`islamic.rs`).

use super::islamic::{hijri_from_day_number, is_islamic};
use super::{Calendar, CalendarData, LocaleData};
use crate::math::{days_from_civil, floor_div};
use crate::options::TextWidth;

/// A date as an output calendar counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CalendarDate {
    /// The year as it is printed next to the era.
    pub year: i64,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month.
    pub day: i64,
}

/// The date of a Gregorian date in `cal`. `utc_ms` is the instant that is
/// being formatted (the astronomical Islamic calendars look at it, as ICU
/// does).
pub(crate) fn calendar_date(
    cal: Calendar,
    gregorian_year: i32,
    month: u8,
    day: u8,
    utc_ms: i64,
) -> CalendarDate {
    if is_islamic(cal) {
        let day_number = days_from_civil(i64::from(gregorian_year), month, day);
        let date = hijri_from_day_number(cal, day_number, utc_ms);
        return CalendarDate {
            year: date.year,
            month: date.month,
            day: date.day,
        };
    }
    if matches!(cal, Calendar::Buddhist | Calendar::Roc) {
        // ICU counts these two calendars on top of its Gregorian calendar
        // with the historical change of 1582: earlier days are days of the
        // Julian calendar. (`Intl` formats the Gregorian calendar itself
        // without that change, so plain dates are not affected.)
        let day_number = days_from_civil(i64::from(gregorian_year), month, day);
        if day_number < GREGORIAN_CUTOVER_DAY {
            let (year, month, day) = julian_from_days(day_number);
            let year = i32::try_from(year).unwrap_or(gregorian_year);
            return CalendarDate {
                year: i64::from(calendar_year(cal, year)),
                month,
                day: i64::from(day),
            };
        }
    }
    CalendarDate {
        year: i64::from(calendar_year(cal, gregorian_year)),
        month,
        day: i64::from(day),
    }
}

/// Day number (from 1970-01-01) of 15 October 1582, the first day of the
/// Gregorian calendar in ICU's `GregorianCalendar`.
const GREGORIAN_CUTOVER_DAY: i64 = -141_427;

/// The date of a day number in the Julian calendar, with astronomical
/// year numbering (year 0 is 1 BC).
///
/// Saturating arithmetic on values far inside `i64`: day numbers of dates
/// are at most about 1.0e8 in magnitude.
fn julian_from_days(day_number: i64) -> (i64, u8, u8) {
    // Julian day number, shifted to a March-based year 4800 years back.
    let c = day_number.saturating_add(2_440_588 + 32_082);
    let d = floor_div(c.saturating_mul(4).saturating_add(3), 1461);
    let e = c.saturating_sub(floor_div(d.saturating_mul(1461), 4));
    let m = floor_div(e.saturating_mul(5).saturating_add(2), 153);
    let day = e
        .saturating_sub(floor_div(m.saturating_mul(153).saturating_add(2), 5))
        .saturating_add(1);
    let carry = floor_div(m, 10);
    let month = m.saturating_add(3).saturating_sub(carry.saturating_mul(12));
    let year = d.saturating_sub(4800).saturating_add(carry);
    (
        year,
        u8::try_from(month.clamp(1, 12)).unwrap_or(1),
        u8::try_from(day.clamp(1, 31)).unwrap_or(1),
    )
}

/// First Gregorian year of the Minguo era (Minguo 1).
const MINGUO_EPOCH: i32 = 1912;

/// Buddhist era year of Gregorian year 0.
const BUDDHIST_OFFSET: i32 = 543;

/// The year number of a Gregorian year in `cal`, as it is printed next to
/// the era of [`calendar_era_name`].
///
/// | Calendar | Year |
/// |---|---|
/// | `Gregory`, `Iso8601` | the Gregorian year, unchanged |
/// | `Buddhist` | Gregorian + 543 (2000 → 2543; one era, so years before −543 are negative) |
/// | `Roc` | Gregorian − 1911 from 1912 on (2000 → 89); before that, the count of years before the republic, 1912 − Gregorian (1911 → 1, 1900 → 12) |
///
/// The Islamic calendars have no year that follows from the Gregorian
/// year alone (see [`calendar_date`]); for them the Gregorian year comes
/// back unchanged. Saturates instead of overflowing.
pub(crate) fn calendar_year(cal: Calendar, gregorian_year: i32) -> i32 {
    match cal {
        Calendar::Gregory
        | Calendar::Iso8601
        | Calendar::Islamic
        | Calendar::IslamicCivil
        | Calendar::IslamicTbla
        | Calendar::IslamicUmalqura
        | Calendar::IslamicRgsa => gregorian_year,
        Calendar::Buddhist => gregorian_year.saturating_add(BUDDHIST_OFFSET),
        Calendar::Roc => {
            if gregorian_year >= MINGUO_EPOCH {
                // At least 1912, so the difference is in 1..=i32::MAX - 1911.
                gregorian_year.saturating_sub(MINGUO_EPOCH - 1)
            } else {
                MINGUO_EPOCH.saturating_sub(gregorian_year)
            }
        }
    }
}

/// The era name of a Gregorian year in `cal`.
///
/// - `Gregory`, `Iso8601`: the locale's era names (`data.eras`) in the
///   requested width. Years below 0 are the first era. Year 0 (1 BC) is
///   the first era too when `zero_is_bc` is set, which is what `Intl`
///   prints; without it year 0 is the second era, which is what Luxon's
///   own English tables give (`year < 0 ? BC : AD`, R§5.2 token `G`).
/// - Every other calendar: the era names of `names` (the calendar's
///   tables of the locale, or the English ones). The Buddhist and Islamic
///   calendars have one era, also for years before their epoch; the Minguo
///   calendar has a second one for the years before 1912. Without tables
///   the names are ICU's English ones (`BE`, `Minguo`, `B.R.O.C.`, `AH`).
pub(crate) fn calendar_era_name(
    cal: Calendar,
    gregorian_year: i32,
    width: TextWidth,
    data: &LocaleData,
    names: Option<&CalendarData>,
    zero_is_bc: bool,
) -> String {
    let pick = |eras: &[[super::S; 2]; 3], first: bool| {
        let [short, long, narrow] = eras;
        let [before, after] = match width {
            TextWidth::Short => short,
            TextWidth::Long => long,
            TextWidth::Narrow => narrow,
        };
        if first { before } else { after }.to_string()
    };
    match cal {
        Calendar::Gregory | Calendar::Iso8601 => {
            let bc = gregorian_year < 0 || (zero_is_bc && gregorian_year == 0);
            pick(&data.eras, bc)
        }
        _ => {
            let before = cal == Calendar::Roc && gregorian_year < MINGUO_EPOCH;
            match names {
                Some(names) => pick(&names.eras, before),
                None => match cal {
                    Calendar::Buddhist => "BE",
                    Calendar::Roc if before => "B.R.O.C.",
                    Calendar::Roc => "Minguo",
                    _ => "AH",
                }
                .to_string(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::en::{EN_GB, EN_US};

    const WIDTHS: [TextWidth; 3] = [TextWidth::Short, TextWidth::Long, TextWidth::Narrow];

    const ALL: [Calendar; 9] = [
        Calendar::Gregory,
        Calendar::Iso8601,
        Calendar::Buddhist,
        Calendar::Roc,
        Calendar::Islamic,
        Calendar::IslamicCivil,
        Calendar::IslamicTbla,
        Calendar::IslamicUmalqura,
        Calendar::IslamicRgsa,
    ];

    fn tables(cal: Calendar) -> Option<&'static CalendarData> {
        match cal {
            Calendar::Gregory | Calendar::Iso8601 => None,
            Calendar::Buddhist => EN_US.calendars.buddhist.as_deref(),
            Calendar::Roc => EN_US.calendars.roc.as_deref(),
            _ => EN_US.calendars.islamic.as_deref(),
        }
    }

    #[test]
    fn years() {
        // Intl.DateTimeFormat("en-US-u-ca-…", {era, year}) of ICU 78.
        assert_eq!(calendar_year(Calendar::Gregory, 2014), 2014);
        assert_eq!(calendar_year(Calendar::Iso8601, -44), -44);
        assert_eq!(calendar_year(Calendar::Buddhist, 2000), 2543);
        assert_eq!(calendar_year(Calendar::Buddhist, 1900), 2443);
        assert_eq!(calendar_year(Calendar::Buddhist, -600), -57);
        assert_eq!(calendar_year(Calendar::Buddhist, -543), 0);
        assert_eq!(calendar_year(Calendar::Roc, 2000), 89);
        assert_eq!(calendar_year(Calendar::Roc, 1912), 1);
        assert_eq!(calendar_year(Calendar::Roc, 1911), 1);
        assert_eq!(calendar_year(Calendar::Roc, 1900), 12);
        assert_eq!(calendar_year(Calendar::Roc, 0), 1912);
    }

    #[test]
    fn dates() {
        let date = |cal| {
            let d = calendar_date(cal, 2014, 8, 6, 1_407_330_424_000);
            (d.year, d.month, d.day)
        };
        assert_eq!(date(Calendar::Gregory), (2014, 8, 6));
        assert_eq!(date(Calendar::Buddhist), (2557, 8, 6));
        assert_eq!(date(Calendar::Roc), (103, 8, 6));
        assert_eq!(date(Calendar::IslamicCivil), (1435, 10, 9));
        assert_eq!(date(Calendar::IslamicTbla), (1435, 10, 10));
        assert_eq!(date(Calendar::IslamicUmalqura), (1435, 10, 10));
        assert_eq!(date(Calendar::Islamic), (1435, 10, 11));
        assert_eq!(date(Calendar::IslamicRgsa), (1435, 10, 11));
    }

    #[test]
    fn buddhist_and_minguo_dates_before_1582_are_julian() {
        // Intl.DateTimeFormat("en-US-u-ca-buddhist") of ICU 78.3.
        let date = |cal, y, m, d| {
            let d = calendar_date(cal, y, m, d, 0);
            (d.year, d.month, d.day)
        };
        assert_eq!(date(Calendar::Buddhist, 1582, 10, 15), (2125, 10, 15));
        assert_eq!(date(Calendar::Buddhist, 1582, 10, 14), (2125, 10, 4));
        assert_eq!(date(Calendar::Roc, 1582, 10, 14), (330, 10, 4));
        assert_eq!(date(Calendar::Buddhist, 300, 3, 9), (843, 3, 8));
        assert_eq!(date(Calendar::Buddhist, 700, 6, 1), (1243, 5, 28));
        assert_eq!(date(Calendar::Roc, 700, 6, 1), (1212, 5, 28));
        // The Gregorian calendar itself is proleptic.
        assert_eq!(date(Calendar::Gregory, 700, 6, 1), (700, 6, 1));
        assert_eq!(julian_from_days(GREGORIAN_CUTOVER_DAY - 1), (1582, 10, 4));
        assert_eq!(julian_from_days(-719_164), (1, 1, 1));
        assert_eq!(julian_from_days(-719_165), (0, 12, 31));
        for day in [i64::MIN, -100_000_000, 0, 100_000_000, i64::MAX] {
            let (_, month, dom) = julian_from_days(day);
            assert!((1..=12).contains(&month) && (1..=31).contains(&dom));
        }
    }

    #[test]
    fn extreme_years_saturate() {
        for cal in ALL {
            for year in [i32::MIN, i32::MIN + 1, -1, 0, 1, i32::MAX - 1, i32::MAX] {
                let _ = calendar_year(cal, year);
                let _ = calendar_date(cal, year, 1, 1, i64::MIN);
                let _ = calendar_date(cal, year, 12, 31, i64::MAX);
                for width in WIDTHS {
                    for names in [tables(cal), None] {
                        assert!(
                            !calendar_era_name(cal, year, width, &EN_US, names, false).is_empty()
                        );
                        assert!(
                            !calendar_era_name(cal, year, width, &EN_US, names, true).is_empty()
                        );
                    }
                }
            }
        }
        assert_eq!(calendar_year(Calendar::Buddhist, i32::MAX), i32::MAX);
        assert_eq!(calendar_year(Calendar::Roc, i32::MIN), i32::MAX);
        assert_eq!(calendar_year(Calendar::Roc, i32::MAX), i32::MAX - 1911);
    }

    #[test]
    fn era_names() {
        let name =
            |cal, year, width| calendar_era_name(cal, year, width, &EN_US, tables(cal), false);
        assert_eq!(name(Calendar::Gregory, 2014, TextWidth::Short), "AD");
        assert_eq!(
            name(Calendar::Gregory, 2014, TextWidth::Long),
            "Anno Domini"
        );
        assert_eq!(name(Calendar::Gregory, 2014, TextWidth::Narrow), "A");
        assert_eq!(name(Calendar::Gregory, -44, TextWidth::Short), "BC");
        assert_eq!(
            name(Calendar::Iso8601, -44, TextWidth::Long),
            "Before Christ"
        );
        assert_eq!(name(Calendar::Gregory, -1, TextWidth::Narrow), "B");
        // Luxon's English tables: year 0 is AD. Intl: year 0 is 1 BC.
        assert_eq!(name(Calendar::Gregory, 0, TextWidth::Short), "AD");
        assert_eq!(
            calendar_era_name(Calendar::Gregory, 0, TextWidth::Short, &EN_US, None, true),
            "BC"
        );
        assert_eq!(
            calendar_era_name(Calendar::Gregory, 1, TextWidth::Short, &EN_GB, None, true),
            "AD"
        );
        assert_eq!(
            calendar_era_name(Calendar::Gregory, -1, TextWidth::Long, &EN_GB, None, true),
            "Before Christ"
        );
        for width in WIDTHS {
            assert_eq!(name(Calendar::Buddhist, 2000, width), "BE");
            assert_eq!(name(Calendar::Buddhist, -600, width), "BE");
            assert_eq!(name(Calendar::Roc, 2000, width), "Minguo");
            assert_eq!(name(Calendar::Roc, 1912, width), "Minguo");
            assert_eq!(name(Calendar::Roc, 1911, width), "B.R.O.C.");
            assert_eq!(
                calendar_era_name(Calendar::Gregory, 1, width, &EN_GB, None, false),
                name(Calendar::Gregory, 1, width)
            );
            // Without tables: ICU's English names.
            let bare = |cal, year| calendar_era_name(cal, year, width, &EN_US, None, true);
            assert_eq!(bare(Calendar::Buddhist, 2000), "BE");
            assert_eq!(bare(Calendar::Roc, 2000), "Minguo");
            assert_eq!(bare(Calendar::Roc, 1900), "B.R.O.C.");
            assert_eq!(bare(Calendar::IslamicTbla, 2000), "AH");
        }
        assert_eq!(name(Calendar::IslamicCivil, 2014, TextWidth::Short), "AH");
        assert_eq!(
            name(Calendar::Islamic, 2014, TextWidth::Long),
            "Anno Hegirae"
        );
        assert_eq!(
            name(Calendar::IslamicUmalqura, 300, TextWidth::Narrow),
            "AH"
        );
    }

    #[cfg(feature = "locales")]
    #[test]
    fn era_names_follow_the_locale() {
        let fr = crate::locale::Locale::resolve("fr");
        assert_eq!(
            calendar_era_name(
                Calendar::Gregory,
                2017,
                TextWidth::Long,
                fr.data(),
                None,
                true
            ),
            "après Jésus-Christ"
        );
        assert_eq!(
            calendar_era_name(
                Calendar::Gregory,
                -40,
                TextWidth::Short,
                fr.data(),
                None,
                true
            ),
            "av. J.-C."
        );
        let islamic = fr.data().calendars.islamic.as_deref();
        assert_eq!(
            calendar_era_name(
                Calendar::IslamicCivil,
                2017,
                TextWidth::Long,
                fr.data(),
                islamic,
                true
            ),
            "ère de l’Hégire"
        );
        let roc = fr.data().calendars.roc.as_deref();
        assert_eq!(
            calendar_era_name(Calendar::Roc, 1900, TextWidth::Long, fr.data(), roc, true),
            "avant RdC"
        );
    }
}
