// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Small shared helpers: number formatting, the byte cursor, ASCII helpers,
//! poison-tolerant locking and the environment reader.

pub(crate) mod ascii;
pub(crate) mod cursor;
pub(crate) mod num;

use crate::limits::MAX_ENV_VALUE;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Read lock that recovers from poisoning.
pub(crate) fn read_lock<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

/// Write lock that recovers from poisoning.
pub(crate) fn write_lock<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(PoisonError::into_inner)
}

/// The longest prefix of `text` that is at most `max` bytes long and ends
/// on a character boundary.
pub(crate) fn prefix_within(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let end = text
        .char_indices()
        .map(|(i, c)| i.saturating_add(c.len_utf8()))
        .take_while(|end| *end <= max)
        .last()
        .unwrap_or(0);
    text.get(..end).unwrap_or("")
}

/// Fills `{0}` and `{1}` of a locale pattern in one pass.
///
/// Each placeholder is filled at most once: a second `{0}` or `{1}` is
/// dropped, so the result is never longer than the pattern plus both
/// arguments. Inserted text is not scanned again.
pub(crate) fn fill_pattern(pattern: &str, first: &str, second: &str) -> String {
    let mut first = Some(first);
    let mut second = Some(second);
    let mut out = String::with_capacity(
        pattern
            .len()
            .saturating_add(first.map_or(0, str::len))
            .saturating_add(second.map_or(0, str::len)),
    );
    let mut rest = pattern;
    // Every round consumes at least one byte of the pattern.
    while let Some(at) = rest.find('{') {
        let (before, tail) = rest.split_at_checked(at).unwrap_or((rest, ""));
        out.push_str(before);
        if let Some(after) = tail.strip_prefix("{0}") {
            out.push_str(first.take().unwrap_or(""));
            rest = after;
        } else if let Some(after) = tail.strip_prefix("{1}") {
            out.push_str(second.take().unwrap_or(""));
            rest = after;
        } else {
            out.push('{');
            rest = tail.strip_prefix('{').unwrap_or("");
        }
    }
    out.push_str(rest);
    out
}

/// `true` when the variable exists in the environment, whatever it holds
/// (also empty, over-long or not UTF-8, which [`env_var`] reports as
/// `None`). The value itself is not looked at.
pub(crate) fn env_is_set(name: &str) -> bool {
    std::env::var_os(name).is_some()
}

/// The only way the crate reads the value of an environment variable.
///
/// Returns `None` when the variable is unset, empty, not UTF-8, longer than
/// [`MAX_ENV_VALUE`] bytes or contains a NUL byte.
pub(crate) fn env_var(name: &str) -> Option<String> {
    let value = std::env::var(name).ok()?;
    if value.is_empty() || value.len() > MAX_ENV_VALUE || value.contains('\0') {
        return None;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_recover_from_poison() {
        let lock = std::sync::Arc::new(RwLock::new(5));
        let l2 = lock.clone();
        let _ = std::thread::spawn(move || {
            let _g = l2.write().unwrap();
            panic!("poison");
        })
        .join();
        assert_eq!(*read_lock(&lock), 5);
        *write_lock(&lock) = 6;
        assert_eq!(*read_lock(&lock), 6);
    }

    #[test]
    fn fill_pattern_uses_each_placeholder_once() {
        assert_eq!(fill_pattern("{0} and {1}", "a", "b"), "a and b");
        assert_eq!(fill_pattern("{1}, {0}", "a", "b"), "b, a");
        // Inserted text is not scanned again; repeats are dropped.
        assert_eq!(fill_pattern("{0}{0}", "{1}", "x"), "{1}");
        assert_eq!(fill_pattern("{0} {1}{1}{1}", "a", "b"), "a b");
        assert_eq!(fill_pattern("{2} { {0", "a", "b"), "{2} { {0");
        assert_eq!(fill_pattern("", "a", "b"), "");
        let big = "{0}{1}".repeat(1000);
        assert_eq!(fill_pattern(&big, "ab", "cd"), "abcd");
    }

    #[test]
    fn prefix_within_cuts_on_a_boundary() {
        assert_eq!(prefix_within("abc", 3), "abc");
        assert_eq!(prefix_within("abcd", 3), "abc");
        assert_eq!(prefix_within("aé", 2), "a");
        assert_eq!(prefix_within("é", 1), "");
        assert_eq!(prefix_within("", 0), "");
    }

    #[test]
    fn env_var_missing() {
        assert_eq!(env_var("XTIME_SURELY_NOT_SET_12345"), None);
    }
}
