// OWNER: WP4
//! The 22 format presets, their patterns, `expand_format` and
//! `parse_format_for_opts`.
//!
//! The preset constants are complete (they are plain data, R§1.4); the
//! functions are WP4's.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use super::tokens::FormatToken;
use crate::datetime::DateTime;
use crate::locale::LocaleConfig;
use crate::options::{
    FormatOptions, HourCycle, LocaleOptions, MonthWidth, NumWidth, TextWidth, ZoneNameWidth,
};

const NONE: FormatOptions = FormatOptions {
    weekday: None,
    era: None,
    year: None,
    month: None,
    day: None,
    hour: None,
    minute: None,
    second: None,
    time_zone_name: None,
    hour_cycle: None,
    hour12: None,
};

const N: Option<NumWidth> = Some(NumWidth::Numeric);
const D2: Option<NumWidth> = Some(NumWidth::TwoDigit);
const H23: Option<HourCycle> = Some(HourCycle::H23);

impl FormatOptions {
    /// `10/14/1983`
    pub const DATE_SHORT: Self = FormatOptions {
        year: N,
        month: Some(MonthWidth::Numeric),
        day: N,
        ..NONE
    };
    /// `Oct 14, 1983`
    pub const DATE_MED: Self = FormatOptions {
        year: N,
        month: Some(MonthWidth::Short),
        day: N,
        ..NONE
    };
    /// `Fri, Oct 14, 1983`
    pub const DATE_MED_WITH_WEEKDAY: Self = FormatOptions {
        weekday: Some(TextWidth::Short),
        ..Self::DATE_MED
    };
    /// `October 14, 1983`
    pub const DATE_FULL: Self = FormatOptions {
        year: N,
        month: Some(MonthWidth::Long),
        day: N,
        ..NONE
    };
    /// `Friday, October 14, 1983`
    pub const DATE_HUGE: Self = FormatOptions {
        weekday: Some(TextWidth::Long),
        ..Self::DATE_FULL
    };
    /// `1:30 PM`
    pub const TIME_SIMPLE: Self = FormatOptions {
        hour: N,
        minute: D2,
        ..NONE
    };
    /// `1:30:23 PM`
    pub const TIME_WITH_SECONDS: Self = FormatOptions {
        second: D2,
        ..Self::TIME_SIMPLE
    };
    /// `1:30:23 PM EDT`
    pub const TIME_WITH_SHORT_OFFSET: Self = FormatOptions {
        time_zone_name: Some(ZoneNameWidth::Short),
        ..Self::TIME_WITH_SECONDS
    };
    /// `1:30:23 PM Eastern Daylight Time`
    pub const TIME_WITH_LONG_OFFSET: Self = FormatOptions {
        time_zone_name: Some(ZoneNameWidth::Long),
        ..Self::TIME_WITH_SECONDS
    };
    /// `13:30`
    pub const TIME_24_SIMPLE: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_SIMPLE
    };
    /// `13:30:23`
    pub const TIME_24_WITH_SECONDS: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_WITH_SECONDS
    };
    /// `13:30:23 EDT`
    pub const TIME_24_WITH_SHORT_OFFSET: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_WITH_SHORT_OFFSET
    };
    /// `13:30:23 Eastern Daylight Time`
    pub const TIME_24_WITH_LONG_OFFSET: Self = FormatOptions {
        hour_cycle: H23,
        ..Self::TIME_WITH_LONG_OFFSET
    };
    /// `10/14/1983, 1:30 PM`
    pub const DATETIME_SHORT: Self = FormatOptions {
        hour: N,
        minute: D2,
        ..Self::DATE_SHORT
    };
    /// `10/14/1983, 1:30:23 PM`
    pub const DATETIME_SHORT_WITH_SECONDS: Self = FormatOptions {
        second: D2,
        ..Self::DATETIME_SHORT
    };
    /// `Oct 14, 1983, 1:30 PM`
    pub const DATETIME_MED: Self = FormatOptions {
        hour: N,
        minute: D2,
        ..Self::DATE_MED
    };
    /// `Oct 14, 1983, 1:30:23 PM`
    pub const DATETIME_MED_WITH_SECONDS: Self = FormatOptions {
        second: D2,
        ..Self::DATETIME_MED
    };
    /// `Fri, Oct 14, 1983, 1:30 PM`
    pub const DATETIME_MED_WITH_WEEKDAY: Self = FormatOptions {
        weekday: Some(TextWidth::Short),
        ..Self::DATETIME_MED
    };
    /// `October 14, 1983 at 1:30 PM EDT`
    pub const DATETIME_FULL: Self = FormatOptions {
        hour: N,
        minute: D2,
        time_zone_name: Some(ZoneNameWidth::Short),
        ..Self::DATE_FULL
    };
    /// `October 14, 1983 at 1:30:23 PM EDT`
    pub const DATETIME_FULL_WITH_SECONDS: Self = FormatOptions {
        second: D2,
        ..Self::DATETIME_FULL
    };
    /// `Friday, October 14, 1983 at 1:30 PM Eastern Daylight Time`
    pub const DATETIME_HUGE: Self = FormatOptions {
        hour: N,
        minute: D2,
        time_zone_name: Some(ZoneNameWidth::Long),
        ..Self::DATE_HUGE
    };
    /// `Friday, October 14, 1983 at 1:30:23 PM Eastern Daylight Time`
    pub const DATETIME_HUGE_WITH_SECONDS: Self = FormatOptions {
        second: D2,
        ..Self::DATETIME_HUGE
    };
}

/// The token pattern of a preset (or of any option bag that matches one) in
/// a locale; `None` when the options match no pattern.
pub(crate) fn preset_pattern(fmt: &FormatOptions, loc: &LocaleConfig) -> Option<String> {
    // STUB
    None
}

/// The expansion of a macro token (`D`, `DD`, `t`, `ffff`, …) into plain
/// tokens for `from_format`; `None` when `token` is not a macro token.
pub(crate) fn macro_expansion(token: &str, loc: &LocaleConfig) -> Option<Vec<FormatToken>> {
    // STUB
    None
}

impl DateTime {
    /// Luxon `DateTime.parseFormatForOpts`: the `from_format` token string
    /// that matches what the given options produce in a locale.
    pub fn parse_format_for_opts(fmt: FormatOptions, loc: &LocaleOptions) -> Option<String> {
        // STUB
        None
    }

    /// Luxon `DateTime.expandFormat`: a format string with its macro tokens
    /// replaced by plain tokens for a locale.
    pub fn expand_format(fmt: &str, loc: &LocaleOptions) -> String {
        // STUB
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_match_luxon() {
        let p = FormatOptions::DATETIME_HUGE_WITH_SECONDS;
        assert_eq!(p.weekday, Some(TextWidth::Long));
        assert_eq!(p.year, N);
        assert_eq!(p.month, Some(MonthWidth::Long));
        assert_eq!(p.day, N);
        assert_eq!(p.hour, N);
        assert_eq!(p.minute, D2);
        assert_eq!(p.second, D2);
        assert_eq!(p.time_zone_name, Some(ZoneNameWidth::Long));
        assert_eq!(p.hour_cycle, None);
        assert_eq!(p.era, None);

        let p = FormatOptions::TIME_24_WITH_SHORT_OFFSET;
        assert_eq!(p.hour_cycle, H23);
        assert_eq!((p.hour, p.minute, p.second), (N, D2, D2));
        assert_eq!(p.time_zone_name, Some(ZoneNameWidth::Short));
        assert_eq!(p.year, None);

        assert_eq!(FormatOptions::DATE_SHORT.month, Some(MonthWidth::Numeric));
        assert_eq!(
            FormatOptions::DATE_MED_WITH_WEEKDAY.weekday,
            Some(TextWidth::Short)
        );
        assert_eq!(
            FormatOptions::DATETIME_MED_WITH_WEEKDAY.weekday,
            Some(TextWidth::Short)
        );
        assert_eq!(
            FormatOptions::DATETIME_FULL.time_zone_name,
            Some(ZoneNameWidth::Short)
        );
        assert_eq!(FormatOptions::DATETIME_SHORT.second, None);
        assert_eq!(
            FormatOptions::TIME_SIMPLE,
            FormatOptions {
                hour: N,
                minute: D2,
                ..NONE
            }
        );
    }
}
