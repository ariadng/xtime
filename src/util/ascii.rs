// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! ASCII and character-class helpers.

/// ECMAScript `\s`: the characters JavaScript regular expressions treat as
/// white space.
pub(crate) fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// `true` when `s` is not empty and consists only of JavaScript white space
/// (the regular expression `^\s+$`).
pub(crate) fn is_js_whitespace_only(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_js_whitespace)
}

/// At most `max_chars` characters of `s`, cut on a character boundary.
pub(crate) fn truncate_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => s.get(..idx).unwrap_or(s),
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitespace() {
        assert!(is_js_whitespace_only(" \t\u{00A0}\u{202F}"));
        assert!(!is_js_whitespace_only(""));
        assert!(!is_js_whitespace_only(" a "));
        assert!(!is_js_whitespace('\u{200B}'));
    }

    #[test]
    fn truncation_respects_boundaries() {
        assert_eq!(truncate_chars("héllo", 2), "hé");
        assert_eq!(truncate_chars("héllo", 10), "héllo");
        assert_eq!(truncate_chars("日本語", 1), "日");
        assert_eq!(truncate_chars("", 3), "");
    }
}
