// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Bounds-checked byte cursor. The only way parsers read input.

/// A forward-only reader over the bytes of a string.
///
/// Every read is bounds-checked; nothing here can panic.
#[derive(Debug, Clone)]
pub(crate) struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    /// Starts at the first byte of `s`.
    pub(crate) fn new(s: &'a str) -> Self {
        Cursor {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    /// Starts at the first byte of `bytes`.
    pub(crate) fn from_bytes(bytes: &'a [u8]) -> Self {
        Cursor { bytes, pos: 0 }
    }

    /// The next byte, without consuming it.
    pub(crate) fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    /// The byte `n` positions ahead, without consuming anything.
    pub(crate) fn peek_at(&self, n: usize) -> Option<u8> {
        self.bytes.get(self.pos.checked_add(n)?).copied()
    }

    /// Consumes and returns the next byte.
    pub(crate) fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        // In range: pos < bytes.len() <= isize::MAX.
        self.pos = self.pos.saturating_add(1);
        Some(b)
    }

    /// Consumes the next byte when it equals `b`.
    pub(crate) fn eat(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.pos = self.pos.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// Consumes the next byte when it is one of `set`, and returns it.
    pub(crate) fn eat_any(&mut self, set: &[u8]) -> Option<u8> {
        let b = self.peek()?;
        if set.contains(&b) {
            self.pos = self.pos.saturating_add(1);
            Some(b)
        } else {
            None
        }
    }

    /// Consumes `lit` when the input continues with it, ignoring ASCII case.
    pub(crate) fn eat_ignore_case(&mut self, lit: &[u8]) -> bool {
        let Some(end) = self.pos.checked_add(lit.len()) else {
            return false;
        };
        match self.bytes.get(self.pos..end) {
            Some(part) if part.eq_ignore_ascii_case(lit) => {
                self.pos = end;
                true
            }
            _ => false,
        }
    }

    /// Consumes exactly `n` ASCII digits (`n <= 18`) and returns their value.
    /// Consumes nothing on failure.
    pub(crate) fn digits_exact(&mut self, n: usize) -> Option<i64> {
        if n == 0 || n > 18 {
            return None;
        }
        let end = self.pos.checked_add(n)?;
        let part = self.bytes.get(self.pos..end)?;
        let mut value: i64 = 0;
        for b in part {
            if !b.is_ascii_digit() {
                return None;
            }
            // At most 18 digits: the value stays below 10^18 < i64::MAX.
            value = value
                .checked_mul(10)?
                .checked_add(i64::from(b.wrapping_sub(b'0')))?;
        }
        self.pos = end;
        Some(value)
    }

    /// Consumes between `min` and `max` ASCII digits (greedy, `max <= 18`).
    /// Returns the value and the number of digits. Consumes nothing on failure.
    pub(crate) fn digits_range(&mut self, min: usize, max: usize) -> Option<(i64, usize)> {
        if max == 0 || max > 18 || min > max {
            return None;
        }
        let mut value: i64 = 0;
        let mut count = 0usize;
        while count < max {
            match self.peek_at(count) {
                Some(b) if b.is_ascii_digit() => {
                    value = value
                        .checked_mul(10)?
                        .checked_add(i64::from(b.wrapping_sub(b'0')))?;
                    count = count.saturating_add(1);
                }
                _ => break,
            }
        }
        if count < min || count == 0 {
            return None;
        }
        self.pos = self.pos.saturating_add(count);
        Some((value, count))
    }

    /// Consumes at most `max` bytes while `pred` holds and returns them.
    pub(crate) fn take_while(&mut self, max: usize, pred: impl Fn(u8) -> bool) -> &'a [u8] {
        let start = self.pos;
        let mut taken = 0usize;
        while taken < max {
            match self.peek() {
                Some(b) if pred(b) => {
                    self.pos = self.pos.saturating_add(1);
                    taken = taken.saturating_add(1);
                }
                _ => break,
            }
        }
        self.bytes.get(start..self.pos).unwrap_or(&[])
    }

    /// `true` at the end of the input.
    pub(crate) fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    /// Current position, usable with [`Cursor::reset`].
    pub(crate) fn pos(&self) -> usize {
        self.pos
    }

    /// Moves back (or forward) to a position returned by [`Cursor::pos`].
    /// A position past the end is clamped to the end.
    pub(crate) fn reset(&mut self, pos: usize) {
        self.pos = pos.min(self.bytes.len());
    }

    /// The unread bytes.
    pub(crate) fn rest(&self) -> &'a [u8] {
        self.bytes.get(self.pos..).unwrap_or(&[])
    }

    /// Number of unread bytes.
    #[cfg_attr(not(test), allow(dead_code))] // exercised by the unit tests only
    pub(crate) fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peek_bump_eat() {
        let mut c = Cursor::new("ab1");
        assert_eq!(c.peek(), Some(b'a'));
        assert_eq!(c.peek_at(2), Some(b'1'));
        assert_eq!(c.peek_at(3), None);
        assert_eq!(c.peek_at(usize::MAX), None);
        assert_eq!(c.bump(), Some(b'a'));
        assert!(!c.eat(b'x'));
        assert!(c.eat(b'b'));
        assert_eq!(c.eat_any(b"01"), Some(b'1'));
        assert!(c.is_eof());
        assert_eq!(c.bump(), None);
        assert_eq!(c.peek(), None);
        assert_eq!(c.eat_any(b"01"), None);
        assert_eq!(c.rest(), b"");
    }

    #[test]
    fn digits() {
        let mut c = Cursor::new("2017-05");
        assert_eq!(c.digits_exact(4), Some(2017));
        assert_eq!(c.digits_exact(2), None);
        assert_eq!(c.pos(), 4);
        assert!(c.eat(b'-'));
        assert_eq!(c.digits_exact(3), None);
        assert_eq!(c.digits_range(1, 2), Some((5, 2)));
        assert!(c.is_eof());

        let mut c = Cursor::new("123456789012345678901234");
        assert_eq!(c.digits_exact(19), None);
        assert_eq!(c.digits_exact(0), None);
        assert_eq!(c.digits_exact(18), Some(123_456_789_012_345_678));
        assert_eq!(c.digits_range(1, 18), Some((901_234, 6)));

        let mut c = Cursor::new("12x");
        assert_eq!(c.digits_range(3, 4), None);
        assert_eq!(c.pos(), 0);
        assert_eq!(c.digits_range(1, 1), Some((1, 1)));
        assert_eq!(c.digits_range(0, 0), None);
        assert_eq!(c.digits_range(2, 1), None);
    }

    #[test]
    fn take_while_and_reset() {
        let mut c = Cursor::new("abcDEF");
        let lower = c.take_while(10, |b| b.is_ascii_lowercase());
        assert_eq!(lower, b"abc");
        let p = c.pos();
        assert_eq!(c.take_while(2, |b| b.is_ascii_uppercase()), b"DE");
        assert_eq!(c.remaining(), 1);
        c.reset(p);
        assert_eq!(c.rest(), b"DEF");
        c.reset(1000);
        assert!(c.is_eof());
        assert_eq!(c.take_while(5, |_| true), b"");
    }

    #[test]
    fn eat_ignore_case() {
        let mut c = Cursor::new("UtC+1");
        assert!(!c.eat_ignore_case(b"gmt"));
        assert!(c.eat_ignore_case(b"utc"));
        assert_eq!(c.rest(), b"+1");
        assert!(!c.eat_ignore_case(b"+1x"));
    }

    #[test]
    fn multibyte_input_is_safe() {
        let mut c = Cursor::new("é1");
        assert_eq!(c.digits_range(1, 2), None);
        assert_eq!(c.bump(), Some(0xC3));
        assert_eq!(c.bump(), Some(0xA9));
        assert_eq!(c.digits_exact(1), Some(1));
    }
}
