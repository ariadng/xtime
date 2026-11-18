// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! ASCII and character-class helpers.

/// ASCII case-insensitive equality of two strings.
pub(crate) fn eq_ignore_case(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// `true` when `s` starts with `prefix`, ignoring ASCII case.
pub(crate) fn starts_with_ignore_case(s: &str, prefix: &str) -> bool {
    let mut it = s.bytes();
    for p in prefix.bytes() {
        match it.next() {
            Some(b) if b.eq_ignore_ascii_case(&p) => {}
            _ => return false,
        }
    }
    true
}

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
    fn case_helpers() {
        assert!(eq_ignore_case("UTC", "utc"));
        assert!(!eq_ignore_case("UTC", "utc0"));
        assert!(starts_with_ignore_case("Utc+5", "UTC"));
        assert!(!starts_with_ignore_case("Ut", "UTC"));
        assert!(starts_with_ignore_case("x", ""));
    }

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
