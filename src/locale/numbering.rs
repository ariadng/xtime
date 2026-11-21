// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Numbering systems: the 21 decimal digit sets Luxon knows (R§5.3, L384).

use crate::error::{Error, Result};
use std::str::FromStr;

/// A decimal numbering system, named by its CLDR/BCP-47 identifier.
///
/// ```
/// use xtime::NumberingSystem;
/// assert_eq!(NumberingSystem::Arab.digits()[1], '١');
/// assert_eq!(NumberingSystem::Latn.name(), "latn");
/// assert_eq!("thai".parse::<NumberingSystem>().unwrap(), NumberingSystem::Thai);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumberingSystem {
    /// Western digits `0123456789`.
    Latn,
    /// Arabic-Indic digits.
    Arab,
    /// Extended Arabic-Indic digits (Persian, Urdu).
    Arabext,
    /// Balinese digits.
    Bali,
    /// Bengali digits.
    Beng,
    /// Devanagari digits.
    Deva,
    /// Full-width digits.
    Fullwide,
    /// Gujarati digits.
    Gujr,
    /// Han decimal digits `〇一二三四五六七八九`.
    Hanidec,
    /// Khmer digits.
    Khmr,
    /// Kannada digits.
    Knda,
    /// Lao digits.
    Laoo,
    /// Limbu digits.
    Limb,
    /// Malayalam digits.
    Mlym,
    /// Mongolian digits.
    Mong,
    /// Myanmar digits.
    Mymr,
    /// Odia digits.
    Orya,
    /// Tamil decimal digits.
    Tamldec,
    /// Telugu digits.
    Telu,
    /// Thai digits.
    Thai,
    /// Tibetan digits.
    Tibt,
}

const HANIDEC: [char; 10] = ['〇', '一', '二', '三', '四', '五', '六', '七', '八', '九'];

impl NumberingSystem {
    /// Every numbering system.
    pub(crate) const ALL: [NumberingSystem; 21] = [
        NumberingSystem::Latn,
        NumberingSystem::Arab,
        NumberingSystem::Arabext,
        NumberingSystem::Bali,
        NumberingSystem::Beng,
        NumberingSystem::Deva,
        NumberingSystem::Fullwide,
        NumberingSystem::Gujr,
        NumberingSystem::Hanidec,
        NumberingSystem::Khmr,
        NumberingSystem::Knda,
        NumberingSystem::Laoo,
        NumberingSystem::Limb,
        NumberingSystem::Mlym,
        NumberingSystem::Mong,
        NumberingSystem::Mymr,
        NumberingSystem::Orya,
        NumberingSystem::Tamldec,
        NumberingSystem::Telu,
        NumberingSystem::Thai,
        NumberingSystem::Tibt,
    ];

    /// Code point of the digit zero for the systems whose digits are
    /// contiguous (all but `hanidec`).
    const fn zero(self) -> u32 {
        match self {
            NumberingSystem::Latn => 0x0030,
            NumberingSystem::Arab => 0x0660,
            NumberingSystem::Arabext => 0x06F0,
            NumberingSystem::Bali => 0x1B50,
            NumberingSystem::Beng => 0x09E6,
            NumberingSystem::Deva => 0x0966,
            NumberingSystem::Fullwide => 0xFF10,
            NumberingSystem::Gujr => 0x0AE6,
            NumberingSystem::Hanidec => 0x3007,
            NumberingSystem::Khmr => 0x17E0,
            NumberingSystem::Knda => 0x0CE6,
            NumberingSystem::Laoo => 0x0ED0,
            NumberingSystem::Limb => 0x1946,
            NumberingSystem::Mlym => 0x0D66,
            NumberingSystem::Mong => 0x1810,
            NumberingSystem::Mymr => 0x1040,
            NumberingSystem::Orya => 0x0B66,
            NumberingSystem::Tamldec => 0x0BE6,
            NumberingSystem::Telu => 0x0C66,
            NumberingSystem::Thai => 0x0E50,
            NumberingSystem::Tibt => 0x0F20,
        }
    }

    /// The ten digits, zero first.
    ///
    /// ```
    /// use xtime::NumberingSystem;
    /// assert_eq!(NumberingSystem::Latn.digits(), ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9']);
    /// assert_eq!(NumberingSystem::Hanidec.digits()[0], '〇');
    /// ```
    pub fn digits(self) -> [char; 10] {
        if self == NumberingSystem::Hanidec {
            return HANIDEC;
        }
        let zero = self.zero();
        let mut out = ['0'; 10];
        let mut cp = zero;
        for slot in &mut out {
            *slot = char::from_u32(cp).unwrap_or('0');
            // zero <= 0xFF10, at most ten increments.
            cp = cp.saturating_add(1);
        }
        out
    }

    /// The CLDR identifier, such as `"latn"` or `"arabext"`.
    ///
    /// ```
    /// assert_eq!(xtime::NumberingSystem::Tamldec.name(), "tamldec");
    /// ```
    pub fn name(self) -> &'static str {
        match self {
            NumberingSystem::Latn => "latn",
            NumberingSystem::Arab => "arab",
            NumberingSystem::Arabext => "arabext",
            NumberingSystem::Bali => "bali",
            NumberingSystem::Beng => "beng",
            NumberingSystem::Deva => "deva",
            NumberingSystem::Fullwide => "fullwide",
            NumberingSystem::Gujr => "gujr",
            NumberingSystem::Hanidec => "hanidec",
            NumberingSystem::Khmr => "khmr",
            NumberingSystem::Knda => "knda",
            NumberingSystem::Laoo => "laoo",
            NumberingSystem::Limb => "limb",
            NumberingSystem::Mlym => "mlym",
            NumberingSystem::Mong => "mong",
            NumberingSystem::Mymr => "mymr",
            NumberingSystem::Orya => "orya",
            NumberingSystem::Tamldec => "tamldec",
            NumberingSystem::Telu => "telu",
            NumberingSystem::Thai => "thai",
            NumberingSystem::Tibt => "tibt",
        }
    }

    /// The value 0..=9 of `c` when it is a digit of this system.
    pub(crate) fn digit_value(self, c: char) -> Option<u8> {
        if self == NumberingSystem::Hanidec {
            let idx = HANIDEC.iter().position(|d| *d == c)?;
            return u8::try_from(idx).ok();
        }
        let diff = u32::from(c).checked_sub(self.zero())?;
        if diff < 10 {
            u8::try_from(diff).ok()
        } else {
            None
        }
    }
}

impl FromStr for NumberingSystem {
    type Err = Error;

    /// Parses a CLDR identifier, ignoring ASCII case. Unknown names give
    /// [`Error::InvalidArgument`].
    fn from_str(s: &str) -> Result<NumberingSystem> {
        NumberingSystem::ALL
            .into_iter()
            .find(|ns| s.eq_ignore_ascii_case(ns.name()))
            .ok_or_else(|| {
                Error::InvalidArgument(format!(
                    "Invalid numbering system {}",
                    crate::error::echo(s)
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_tables() {
        assert_eq!(
            NumberingSystem::Arab.digits().iter().collect::<String>(),
            "٠١٢٣٤٥٦٧٨٩"
        );
        assert_eq!(
            NumberingSystem::Arabext.digits().iter().collect::<String>(),
            "۰۱۲۳۴۵۶۷۸۹"
        );
        assert_eq!(
            NumberingSystem::Beng.digits().iter().collect::<String>(),
            "০১২৩৪৫৬৭৮৯"
        );
        assert_eq!(
            NumberingSystem::Deva.digits().iter().collect::<String>(),
            "०१२३४५६७८९"
        );
        assert_eq!(
            NumberingSystem::Fullwide
                .digits()
                .iter()
                .collect::<String>(),
            "０１２３４５６７８９"
        );
        assert_eq!(
            NumberingSystem::Thai.digits().iter().collect::<String>(),
            "๐๑๒๓๔๕๖๗๘๙"
        );
        assert_eq!(
            NumberingSystem::Tibt.digits().iter().collect::<String>(),
            "༠༡༢༣༤༥༦༧༨༩"
        );
        assert_eq!(
            NumberingSystem::Hanidec.digits().iter().collect::<String>(),
            "〇一二三四五六七八九"
        );
        assert_eq!(NumberingSystem::Khmr.digits()[9], '\u{17E9}');
        assert_eq!(NumberingSystem::Limb.digits()[0], '\u{1946}');
        assert_eq!(NumberingSystem::Mong.digits()[5], '\u{1815}');
    }

    #[test]
    fn every_system_round_trips() {
        assert_eq!(NumberingSystem::ALL.len(), 21);
        for ns in NumberingSystem::ALL {
            let digits = ns.digits();
            for (i, d) in digits.iter().enumerate() {
                assert_eq!(ns.digit_value(*d), Some(i as u8), "{ns:?} {d}");
                // Luxon's digit classes are decimal digits, except hanidec.
                if ns != NumberingSystem::Hanidec {
                    assert!(d.is_numeric(), "{ns:?} {d}");
                }
            }
            assert_eq!(ns.name().parse::<NumberingSystem>().unwrap(), ns);
            assert_eq!(
                ns.name().to_uppercase().parse::<NumberingSystem>().unwrap(),
                ns
            );
            assert_eq!(ns.digit_value('x'), None);
        }
        assert_eq!(NumberingSystem::Latn.digit_value('٣'), None);
        assert_eq!(NumberingSystem::Arab.digit_value('3'), None);
        assert_eq!(NumberingSystem::Arab.digit_value('٣'), Some(3));
        assert_eq!(NumberingSystem::Latn.digit_value('/'), None);
        assert_eq!(NumberingSystem::Latn.digit_value(':'), None);
        assert!("roman".parse::<NumberingSystem>().is_err());
        assert!("".parse::<NumberingSystem>().is_err());
    }
}
