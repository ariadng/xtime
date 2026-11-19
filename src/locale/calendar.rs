// OWNER: WP7
//! Year and era conversions for the output calendars.
//!
//! The Buddhist and Minguo (ROC) calendars share months and days with the
//! Gregorian calendar; only the year number and the era differ.

use super::{Calendar, LocaleData};
use crate::options::TextWidth;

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
/// Saturates instead of overflowing.
pub(crate) fn calendar_year(cal: Calendar, gregorian_year: i32) -> i32 {
    match cal {
        Calendar::Gregory | Calendar::Iso8601 => gregorian_year,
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
/// - `Buddhist`: `BE` in every width.
/// - `Roc`: `Minguo` from 1912 on, `B.R.O.C.` before, in every width.
///
/// The Buddhist and Minguo names are ICU's English names and are used for
/// every locale: `LocaleData` carries Gregorian era names only.
pub(crate) fn calendar_era_name(
    cal: Calendar,
    gregorian_year: i32,
    width: TextWidth,
    data: &LocaleData,
    zero_is_bc: bool,
) -> String {
    match cal {
        Calendar::Gregory | Calendar::Iso8601 => {
            let [short, long, narrow] = &data.eras;
            let [before, after] = match width {
                TextWidth::Short => short,
                TextWidth::Long => long,
                TextWidth::Narrow => narrow,
            };
            let bc = gregorian_year < 0 || (zero_is_bc && gregorian_year == 0);
            if bc { before } else { after }.to_string()
        }
        Calendar::Buddhist => "BE".to_string(),
        Calendar::Roc if gregorian_year >= MINGUO_EPOCH => "Minguo".to_string(),
        Calendar::Roc => "B.R.O.C.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::en::{EN_GB, EN_US};

    const WIDTHS: [TextWidth; 3] = [TextWidth::Short, TextWidth::Long, TextWidth::Narrow];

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
    fn extreme_years_saturate() {
        for cal in [
            Calendar::Gregory,
            Calendar::Iso8601,
            Calendar::Buddhist,
            Calendar::Roc,
        ] {
            for year in [i32::MIN, i32::MIN + 1, -1, 0, 1, i32::MAX - 1, i32::MAX] {
                let _ = calendar_year(cal, year);
                for width in WIDTHS {
                    assert!(!calendar_era_name(cal, year, width, &EN_US, false).is_empty());
                    assert!(!calendar_era_name(cal, year, width, &EN_US, true).is_empty());
                }
            }
        }
        assert_eq!(calendar_year(Calendar::Buddhist, i32::MAX), i32::MAX);
        assert_eq!(calendar_year(Calendar::Roc, i32::MIN), i32::MAX);
        assert_eq!(calendar_year(Calendar::Roc, i32::MAX), i32::MAX - 1911);
    }

    #[test]
    fn era_names() {
        let name = |cal, year, width| calendar_era_name(cal, year, width, &EN_US, false);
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
            calendar_era_name(Calendar::Gregory, 0, TextWidth::Short, &EN_US, true),
            "BC"
        );
        assert_eq!(
            calendar_era_name(Calendar::Gregory, 1, TextWidth::Short, &EN_GB, true),
            "AD"
        );
        assert_eq!(
            calendar_era_name(Calendar::Gregory, -1, TextWidth::Long, &EN_GB, true),
            "Before Christ"
        );
        for width in WIDTHS {
            assert_eq!(name(Calendar::Buddhist, 2000, width), "BE");
            assert_eq!(name(Calendar::Buddhist, -600, width), "BE");
            assert_eq!(name(Calendar::Roc, 2000, width), "Minguo");
            assert_eq!(name(Calendar::Roc, 1912, width), "Minguo");
            assert_eq!(name(Calendar::Roc, 1911, width), "B.R.O.C.");
            assert_eq!(
                calendar_era_name(Calendar::Gregory, 1, width, &EN_GB, false),
                name(Calendar::Gregory, 1, width)
            );
        }
    }

    #[cfg(feature = "locales")]
    #[test]
    fn era_names_follow_the_locale() {
        let fr = crate::locale::Locale::resolve("fr");
        assert_eq!(
            calendar_era_name(Calendar::Gregory, 2017, TextWidth::Long, fr.data(), true),
            "après Jésus-Christ"
        );
        assert_eq!(
            calendar_era_name(Calendar::Gregory, -40, TextWidth::Short, fr.data(), true),
            "av. J.-C."
        );
    }
}
