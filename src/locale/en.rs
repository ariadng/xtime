// OWNER: WP7
//! Built-in `en-US` and `en-GB` tables.
//!
//! Phase 0 ships the names (months, weekdays, meridiems, eras; R§5.13), the
//! week settings, the numbering system and the separators. The preset
//! patterns, relative-time, unit and list data are empty placeholders that
//! WP7 fills in.

use super::{
    ListPattern, LocaleData, NameForms, PluralRule, PresetPatterns, RelativeData, S, UnitData,
    WeekSettings, Widths,
};
use crate::locale::numbering::NumberingSystem;
use crate::options::HourCycle;
use std::borrow::Cow;

const fn s(text: &'static str) -> S {
    Cow::Borrowed(text)
}

const MONTHS: Widths<12> = Widths {
    long: [
        s("January"),
        s("February"),
        s("March"),
        s("April"),
        s("May"),
        s("June"),
        s("July"),
        s("August"),
        s("September"),
        s("October"),
        s("November"),
        s("December"),
    ],
    short: [
        s("Jan"),
        s("Feb"),
        s("Mar"),
        s("Apr"),
        s("May"),
        s("Jun"),
        s("Jul"),
        s("Aug"),
        s("Sep"),
        s("Oct"),
        s("Nov"),
        s("Dec"),
    ],
    narrow: [
        s("J"),
        s("F"),
        s("M"),
        s("A"),
        s("M"),
        s("J"),
        s("J"),
        s("A"),
        s("S"),
        s("O"),
        s("N"),
        s("D"),
    ],
};

const WEEKDAYS: Widths<7> = Widths {
    long: [
        s("Monday"),
        s("Tuesday"),
        s("Wednesday"),
        s("Thursday"),
        s("Friday"),
        s("Saturday"),
        s("Sunday"),
    ],
    short: [
        s("Mon"),
        s("Tue"),
        s("Wed"),
        s("Thu"),
        s("Fri"),
        s("Sat"),
        s("Sun"),
    ],
    narrow: [s("M"), s("T"), s("W"), s("T"), s("F"), s("S"), s("S")],
};

const ERAS: [[S; 2]; 3] = [
    [s("BC"), s("AD")],
    [s("Before Christ"), s("Anno Domini")],
    [s("B"), s("A")],
];

/// American English.
pub(crate) static EN_US: LocaleData = LocaleData {
    tag: s("en-US"),
    months: NameForms {
        format: MONTHS,
        standalone: MONTHS,
    },
    weekdays: NameForms {
        format: WEEKDAYS,
        standalone: WEEKDAYS,
    },
    meridiems: [s("AM"), s("PM")],
    eras: ERAS,
    week: WeekSettings::US,
    numbering: NumberingSystem::Latn,
    hour_cycle: HourCycle::H12,
    decimal_separator: '.',
    group_separator: s(","),
    min_grouping_digits: 1,
    // STUB: patterns, relative, units and lists are placeholders (WP7).
    patterns: PresetPatterns::EMPTY,
    relative: RelativeData::EMPTY,
    units: UnitData::EMPTY,
    lists: [ListPattern::EMPTY; 3],
    plural: PluralRule::OneOther,
};

/// British English.
pub(crate) static EN_GB: LocaleData = LocaleData {
    tag: s("en-GB"),
    months: NameForms {
        format: MONTHS,
        standalone: MONTHS,
    },
    weekdays: NameForms {
        format: WEEKDAYS,
        standalone: WEEKDAYS,
    },
    meridiems: [s("am"), s("pm")],
    eras: ERAS,
    week: WeekSettings::ISO,
    numbering: NumberingSystem::Latn,
    hour_cycle: HourCycle::H23,
    decimal_separator: '.',
    group_separator: s(","),
    min_grouping_digits: 1,
    // STUB: patterns, relative, units and lists are placeholders (WP7).
    patterns: PresetPatterns::EMPTY,
    relative: RelativeData::EMPTY,
    units: UnitData::EMPTY,
    lists: [ListPattern::EMPTY; 3],
    plural: PluralRule::OneOther,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_names() {
        // R§5.13
        assert_eq!(EN_US.months.format.long[0], "January");
        assert_eq!(EN_US.months.standalone.long[11], "December");
        assert_eq!(EN_US.months.format.short[7], "Aug");
        let narrow: String = EN_US
            .months
            .format
            .narrow
            .iter()
            .map(|m| m.as_ref())
            .collect();
        assert_eq!(narrow, "JFMAMJJASOND");
        assert_eq!(EN_US.weekdays.format.long[0], "Monday");
        assert_eq!(EN_US.weekdays.format.long[6], "Sunday");
        assert_eq!(EN_US.weekdays.format.short[2], "Wed");
        let narrow: String = EN_US
            .weekdays
            .format
            .narrow
            .iter()
            .map(|m| m.as_ref())
            .collect();
        assert_eq!(narrow, "MTWTFSS");
        assert_eq!(EN_US.meridiems, [s("AM"), s("PM")]);
        assert_eq!(EN_US.eras[0], [s("BC"), s("AD")]);
        assert_eq!(EN_US.eras[1], [s("Before Christ"), s("Anno Domini")]);
        assert_eq!(EN_US.eras[2], [s("B"), s("A")]);
    }

    #[test]
    fn week_settings() {
        // R§2.5: en-US firstDay 7, minimalDays 1, weekend [6, 7].
        assert_eq!(EN_US.week.first_day(), 7);
        assert_eq!(EN_US.week.minimal_days(), 1);
        assert_eq!(EN_US.week.weekend(), vec![6, 7]);
        assert_eq!(EN_GB.week, WeekSettings::ISO);
    }
}
