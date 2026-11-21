// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: WP7
//! Week data (first day, minimal days, weekend) per region.
//!
//! The three tables are CLDR's week data as ICU reports it. A region that is
//! in none of them has the world default: weeks start on Monday, the first
//! week needs one day, and the weekend is Saturday and Sunday.

use super::WeekSettings;

// BEGIN GENERATED (tools/localegen/gen.mjs)
// Week data of ICU 78.3, CLDR 48.0, as `Intl.Locale#getWeekInfo` reports it for
// every region. Each table is sorted by region and lists only the regions
// that differ from the world default (Monday, 1 day, Saturday and Sunday).

/// First day of the week (ISO weekday) where it is not Monday.
static FIRST_DAY: [(&str, u8); 80] = [
    ("AF", 6),
    ("AG", 7),
    ("AS", 7),
    ("BD", 7),
    ("BH", 6),
    ("BR", 7),
    ("BS", 7),
    ("BT", 7),
    ("BU", 7),
    ("BW", 7),
    ("BZ", 7),
    ("CA", 7),
    ("CO", 7),
    ("DJ", 6),
    ("DM", 7),
    ("DO", 7),
    ("DZ", 6),
    ("EG", 6),
    ("ET", 7),
    ("GT", 7),
    ("GU", 7),
    ("HK", 7),
    ("HN", 7),
    ("ID", 7),
    ("IL", 7),
    ("IN", 7),
    ("IQ", 6),
    ("IR", 6),
    ("IS", 7),
    ("JM", 7),
    ("JO", 6),
    ("JP", 7),
    ("JT", 7),
    ("KE", 7),
    ("KH", 7),
    ("KR", 7),
    ("KW", 6),
    ("LA", 7),
    ("LY", 6),
    ("MH", 7),
    ("MI", 7),
    ("MM", 7),
    ("MO", 7),
    ("MT", 7),
    ("MV", 5),
    ("MX", 7),
    ("MZ", 7),
    ("NI", 7),
    ("NP", 7),
    ("NT", 7),
    ("OM", 6),
    ("PA", 7),
    ("PE", 7),
    ("PH", 7),
    ("PK", 7),
    ("PR", 7),
    ("PT", 7),
    ("PU", 7),
    ("PY", 7),
    ("PZ", 7),
    ("QA", 6),
    ("RH", 7),
    ("SA", 7),
    ("SD", 6),
    ("SG", 7),
    ("SV", 7),
    ("SY", 6),
    ("TH", 7),
    ("TT", 7),
    ("TW", 7),
    ("UM", 7),
    ("US", 7),
    ("VE", 7),
    ("VI", 7),
    ("WK", 7),
    ("WS", 7),
    ("YD", 7),
    ("YE", 7),
    ("ZA", 7),
    ("ZW", 7),
];

/// Minimal days in the first week where it is not 1.
static MINIMAL_DAYS: [(&str, u8); 47] = [
    ("AD", 4),
    ("AT", 4),
    ("AX", 4),
    ("BE", 4),
    ("BG", 4),
    ("CH", 4),
    ("CZ", 4),
    ("DD", 4),
    ("DE", 4),
    ("DK", 4),
    ("EE", 4),
    ("ES", 4),
    ("FI", 4),
    ("FJ", 4),
    ("FO", 4),
    ("FR", 4),
    ("FX", 4),
    ("GB", 4),
    ("GF", 4),
    ("GG", 4),
    ("GI", 4),
    ("GP", 4),
    ("GR", 4),
    ("HU", 4),
    ("IE", 4),
    ("IM", 4),
    ("IS", 4),
    ("IT", 4),
    ("JE", 4),
    ("LI", 4),
    ("LT", 4),
    ("LU", 4),
    ("MC", 4),
    ("MQ", 4),
    ("NL", 4),
    ("NO", 4),
    ("PL", 4),
    ("PT", 4),
    ("RE", 4),
    ("RU", 4),
    ("SE", 4),
    ("SJ", 4),
    ("SK", 4),
    ("SM", 4),
    ("SU", 4),
    ("UK", 4),
    ("VA", 4),
];

/// Weekend days (bit `n - 1` for ISO weekday `n`) where they are not
/// Saturday and Sunday.
static WEEKEND: [(&str, u8); 20] = [
    ("AF", 0b0011000),
    ("BH", 0b0110000),
    ("DZ", 0b0110000),
    ("EG", 0b0110000),
    ("IL", 0b0110000),
    ("IN", 0b1000000),
    ("IQ", 0b0110000),
    ("IR", 0b0010000),
    ("JO", 0b0110000),
    ("KW", 0b0110000),
    ("LY", 0b0110000),
    ("NT", 0b0110000),
    ("OM", 0b0110000),
    ("QA", 0b0110000),
    ("SA", 0b0110000),
    ("SD", 0b0110000),
    ("SY", 0b0110000),
    ("UG", 0b1000000),
    ("YD", 0b0110000),
    ("YE", 0b0110000),
];

/// The likely region of each language ICU 78.3, CLDR 48.0 has locale data for
/// (`new Intl.Locale(language).maximize().region`), sorted by language. A
/// tag without a region, such as `he` or `sv`, takes its week data from
/// this region, as `Intl.Locale#getWeekInfo` does.
static LIKELY_REGION: [(&str, &str); 246] = [
    ("af", "ZA"),
    ("agq", "CM"),
    ("ak", "GH"),
    ("am", "ET"),
    ("ar", "EG"),
    ("ars", "SA"),
    ("as", "IN"),
    ("asa", "TZ"),
    ("ast", "ES"),
    ("az", "AZ"),
    ("ba", "RU"),
    ("bas", "CM"),
    ("be", "BY"),
    ("bem", "ZM"),
    ("bez", "TZ"),
    ("bg", "BG"),
    ("bgc", "IN"),
    ("bho", "IN"),
    ("blo", "BJ"),
    ("bm", "ML"),
    ("bn", "BD"),
    ("bo", "CN"),
    ("br", "FR"),
    ("brx", "IN"),
    ("bs", "BA"),
    ("bua", "RU"),
    ("ca", "ES"),
    ("ccp", "BD"),
    ("ce", "RU"),
    ("ceb", "PH"),
    ("cgg", "UG"),
    ("chr", "US"),
    ("ckb", "IQ"),
    ("cs", "CZ"),
    ("csw", "CA"),
    ("cv", "RU"),
    ("cy", "GB"),
    ("da", "DK"),
    ("dav", "KE"),
    ("de", "DE"),
    ("dje", "NE"),
    ("doi", "IN"),
    ("dsb", "DE"),
    ("dua", "CM"),
    ("dyo", "SN"),
    ("dz", "BT"),
    ("ebu", "KE"),
    ("ee", "GH"),
    ("el", "GR"),
    ("en", "US"),
    ("eo", "001"),
    ("es", "ES"),
    ("et", "EE"),
    ("eu", "ES"),
    ("ewo", "CM"),
    ("fa", "IR"),
    ("ff", "SN"),
    ("fi", "FI"),
    ("fil", "PH"),
    ("fo", "FO"),
    ("fr", "FR"),
    ("fur", "IT"),
    ("fy", "NL"),
    ("ga", "IE"),
    ("gaa", "GH"),
    ("gd", "GB"),
    ("gl", "ES"),
    ("gsw", "CH"),
    ("gu", "IN"),
    ("guz", "KE"),
    ("gv", "IM"),
    ("ha", "NG"),
    ("haw", "US"),
    ("he", "IL"),
    ("hi", "IN"),
    ("hr", "HR"),
    ("hsb", "DE"),
    ("hu", "HU"),
    ("hy", "AM"),
    ("ia", "001"),
    ("id", "ID"),
    ("ie", "EE"),
    ("ig", "NG"),
    ("ii", "CN"),
    ("is", "IS"),
    ("it", "IT"),
    ("ja", "JP"),
    ("jgo", "CM"),
    ("jmc", "TZ"),
    ("jv", "ID"),
    ("ka", "GE"),
    ("kab", "DZ"),
    ("kam", "KE"),
    ("kde", "TZ"),
    ("kea", "CV"),
    ("kgp", "BR"),
    ("khq", "ML"),
    ("ki", "KE"),
    ("kk", "KZ"),
    ("kkj", "CM"),
    ("kl", "GL"),
    ("kln", "KE"),
    ("km", "KH"),
    ("kn", "IN"),
    ("ko", "KR"),
    ("kok", "IN"),
    ("ks", "IN"),
    ("ksb", "TZ"),
    ("ksf", "CM"),
    ("ksh", "DE"),
    ("ku", "TR"),
    ("kw", "GB"),
    ("kxv", "IN"),
    ("ky", "KG"),
    ("lag", "TZ"),
    ("lb", "LU"),
    ("lg", "UG"),
    ("lij", "IT"),
    ("lkt", "US"),
    ("lmo", "IT"),
    ("ln", "CD"),
    ("lo", "LA"),
    ("lrc", "IR"),
    ("lt", "LT"),
    ("lu", "CD"),
    ("luo", "KE"),
    ("luy", "KE"),
    ("lv", "LV"),
    ("mai", "IN"),
    ("mas", "KE"),
    ("mer", "KE"),
    ("mfe", "MU"),
    ("mg", "MG"),
    ("mgh", "MZ"),
    ("mgo", "CM"),
    ("mi", "NZ"),
    ("mk", "MK"),
    ("ml", "IN"),
    ("mn", "MN"),
    ("mni", "IN"),
    ("mr", "IN"),
    ("ms", "MY"),
    ("mt", "MT"),
    ("mua", "CM"),
    ("my", "MM"),
    ("mzn", "IR"),
    ("naq", "NA"),
    ("nb", "NO"),
    ("nd", "ZW"),
    ("nds", "DE"),
    ("ne", "NP"),
    ("nl", "NL"),
    ("nmg", "CM"),
    ("nn", "NO"),
    ("nnh", "CM"),
    ("no", "NO"),
    ("nqo", "GN"),
    ("nso", "ZA"),
    ("nus", "SS"),
    ("nyn", "UG"),
    ("oc", "FR"),
    ("om", "ET"),
    ("or", "IN"),
    ("os", "GE"),
    ("pa", "IN"),
    ("pcm", "NG"),
    ("pl", "PL"),
    ("pms", "IT"),
    ("prg", "PL"),
    ("ps", "AF"),
    ("pt", "BR"),
    ("qu", "PE"),
    ("raj", "IN"),
    ("rm", "CH"),
    ("rn", "BI"),
    ("ro", "RO"),
    ("rof", "TZ"),
    ("ru", "RU"),
    ("rw", "RW"),
    ("rwk", "TZ"),
    ("sa", "IN"),
    ("sah", "RU"),
    ("saq", "KE"),
    ("sat", "IN"),
    ("sbp", "TZ"),
    ("sc", "IT"),
    ("scn", "IT"),
    ("sd", "PK"),
    ("se", "NO"),
    ("seh", "MZ"),
    ("ses", "ML"),
    ("sg", "CF"),
    ("shi", "MA"),
    ("shn", "MM"),
    ("si", "LK"),
    ("sk", "SK"),
    ("sl", "SI"),
    ("smn", "FI"),
    ("sn", "ZW"),
    ("so", "SO"),
    ("sq", "AL"),
    ("sr", "RS"),
    ("st", "ZA"),
    ("su", "ID"),
    ("sv", "SE"),
    ("sw", "TZ"),
    ("syr", "IQ"),
    ("szl", "PL"),
    ("ta", "IN"),
    ("te", "IN"),
    ("teo", "UG"),
    ("tg", "TJ"),
    ("th", "TH"),
    ("ti", "ET"),
    ("tk", "TM"),
    ("tn", "ZA"),
    ("to", "TO"),
    ("tok", "001"),
    ("tr", "TR"),
    ("tt", "RU"),
    ("twq", "NE"),
    ("tyv", "RU"),
    ("tzm", "MA"),
    ("ug", "CN"),
    ("uk", "UA"),
    ("ur", "PK"),
    ("uz", "UZ"),
    ("vai", "LR"),
    ("vec", "IT"),
    ("vi", "VN"),
    ("vmw", "MZ"),
    ("vun", "TZ"),
    ("wae", "CH"),
    ("wo", "SN"),
    ("xh", "ZA"),
    ("xnr", "IN"),
    ("xog", "UG"),
    ("yav", "CM"),
    ("yi", "UA"),
    ("yo", "NG"),
    ("yrl", "BR"),
    ("yue", "HK"),
    ("za", "CN"),
    ("zgh", "MA"),
    ("zh", "CN"),
    ("zu", "ZA"),
];
// END GENERATED

/// Weekend mask of Saturday and Sunday.
const SATURDAY_SUNDAY: u8 = 0b110_0000;

/// The value of `region` (upper-case bytes) in a table sorted by region.
fn find(table: &[(&str, u8)], region: &[u8]) -> Option<u8> {
    let at = table
        .binary_search_by(|(name, _)| name.as_bytes().cmp(region))
        .ok()?;
    table.get(at).map(|(_, value)| *value)
}

/// Week settings of a region (an ISO 3166 alpha-2 code or UN M.49 number, in
/// any case).
///
/// `None` gives the ISO settings. A region that CLDR has no week data for
/// (and any text that is not a region code) gives the world default, as
/// `Intl.Locale#getWeekInfo` does: Monday first, one minimal day, Saturday
/// and Sunday weekend.
pub(crate) fn week_settings_for_region(region: Option<&str>) -> WeekSettings {
    let Some(region) = region else {
        return WeekSettings::ISO;
    };
    let mut upper = [0u8; 3];
    for (slot, b) in upper.iter_mut().zip(region.bytes()) {
        *slot = b.to_ascii_uppercase();
    }
    // Longer text is no region code: the empty key is in no table.
    let key = upper.get(..region.len()).unwrap_or(&[]);
    WeekSettings::from_parts(
        find(&FIRST_DAY, key).unwrap_or(1),
        find(&MINIMAL_DAYS, key).unwrap_or(1),
        find(&WEEKEND, key).unwrap_or(SATURDAY_SUNDAY),
    )
}

/// Week settings of a tag that has a language and no region: those of the
/// language's likely region, or the world default for a language that has
/// none.
pub(crate) fn week_settings_for_language(language: &str) -> WeekSettings {
    let found = LIKELY_REGION
        .binary_search_by(|(name, _)| {
            name.bytes()
                .cmp(language.bytes().map(|b| b.to_ascii_lowercase()))
        })
        .ok()
        .and_then(|at| LIKELY_REGION.get(at));
    match found {
        Some((_, region)) => week_settings_for_region(Some(region)),
        None => week_settings_for_region(Some("001")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn week(region: &str) -> (u8, u8, Vec<u8>) {
        let w = week_settings_for_region(Some(region));
        (w.first_day(), w.minimal_days(), w.weekend())
    }

    #[test]
    fn known_regions() {
        // R§2.5 and Intl.Locale#getWeekInfo of ICU 78.
        assert_eq!(week("US"), (7, 1, vec![6, 7]));
        assert_eq!(week("GB"), (1, 4, vec![6, 7]));
        assert_eq!(week("DE"), (1, 4, vec![6, 7]));
        assert_eq!(week("FR"), (1, 4, vec![6, 7]));
        assert_eq!(week("BR"), (7, 1, vec![6, 7]));
        assert_eq!(week("JP"), (7, 1, vec![6, 7]));
        assert_eq!(week("CA"), (7, 1, vec![6, 7]));
        assert_eq!(week("AU"), (1, 1, vec![6, 7]));
        assert_eq!(week("CN"), (1, 1, vec![6, 7]));
        assert_eq!(week("RU"), (1, 4, vec![6, 7]));
        assert_eq!(week("EG"), (6, 1, vec![5, 6]));
        assert_eq!(week("SA"), (7, 1, vec![5, 6]));
        assert_eq!(week("IL"), (7, 1, vec![5, 6]));
        assert_eq!(week("IN"), (7, 1, vec![7]));
        assert_eq!(week("AF"), (6, 1, vec![4, 5]));
        assert_eq!(week("IR"), (6, 1, vec![5]));
        assert_eq!(week("MV"), (5, 1, vec![6, 7]));
        assert_eq!(
            week_settings_for_region(Some("US")),
            WeekSettings::US,
            "the constant and the table agree"
        );
        assert_eq!(week_settings_for_region(Some("GB")), WeekSettings::ISO);
    }

    #[test]
    fn case_and_unknown_regions() {
        assert_eq!(week("us"), week("US"));
        assert_eq!(week("eG"), week("EG"));
        assert_eq!(week_settings_for_region(None), WeekSettings::ISO);
        // The world default, as Intl reports it for a region without data.
        for region in [
            "XX", "001", "419", "150", "", "U", "USA", "U\u{0}", "ÜS", "9",
        ] {
            assert_eq!(week(region), (1, 1, vec![6, 7]), "{region:?}");
        }
        assert_eq!(week(&"US".repeat(4000)), (1, 1, vec![6, 7]));
    }

    #[test]
    fn languages_use_their_likely_region() {
        let week = |language: &str| {
            let w = week_settings_for_language(language);
            (w.first_day(), w.minimal_days(), w.weekend())
        };
        // `new Intl.Locale(tag).getWeekInfo()` of ICU 78.3.
        assert_eq!(week("he"), (7, 1, vec![5, 6]));
        assert_eq!(week("ar"), (6, 1, vec![5, 6]));
        assert_eq!(week("sv"), (1, 4, vec![6, 7]));
        assert_eq!(week("hi"), (7, 1, vec![7]));
        assert_eq!(week("fa"), (6, 1, vec![5]));
        assert_eq!(week("zh"), (1, 1, vec![6, 7]));
        assert_eq!(week("SV"), (1, 4, vec![6, 7]));
        // No likely region: the world default.
        assert_eq!(week("tlh"), (1, 1, vec![6, 7]));
        assert_eq!(week(""), (1, 1, vec![6, 7]));
        assert!(LIKELY_REGION.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }

    #[test]
    fn tables_are_sorted_and_valid() {
        for table in [&FIRST_DAY[..], &MINIMAL_DAYS[..], &WEEKEND[..]] {
            assert!(!table.is_empty());
            assert!(table.windows(2).all(|w| w[0].0 < w[1].0));
            for (region, _) in table {
                assert!(matches!(region.len(), 2 | 3), "{region}");
                assert!(
                    region
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                );
            }
        }
        assert!(FIRST_DAY.iter().all(|(_, d)| (2..=7).contains(d)));
        assert!(MINIMAL_DAYS.iter().all(|(_, d)| (2..=7).contains(d)));
        assert!(
            WEEKEND
                .iter()
                .all(|(_, m)| *m != 0 && *m < 0x80 && *m != SATURDAY_SUNDAY)
        );
    }
}
