// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! The format-string tokenizer shared by `to_format`, `from_format` and
//! `Duration::to_format` (Luxon `Formatter.parseFormat`, R§5.1).

use crate::util::ascii::is_js_whitespace_only;

/// One piece of a format string: a token such as `yyyy`, or literal text.
///
/// ```
/// use xtime::FormatToken;
/// let t = FormatToken { literal: false, val: "yyyy".to_string() };
/// assert!(!t.literal);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatToken {
    /// `true` for quoted text and white space, which are copied verbatim.
    pub literal: bool,
    /// The token characters, or the literal text.
    pub val: String,
}

/// Splits a format string into tokens, exactly as Luxon does:
///
/// - a run of the same character is one token (`yyyy`, `-`, `::`);
/// - text inside single quotes is one literal; an unterminated quote makes
///   the rest literal;
/// - `''` outside quotes is a literal quote; inside a quoted section it just
///   closes and reopens the quote and yields nothing (`'it''s'` is `its`);
/// - a run of white space is a literal.
///
/// Runs in O(len). Callers cap the length of `fmt`.
pub(crate) fn tokenize(fmt: &str) -> Vec<FormatToken> {
    let mut current: Option<char> = None;
    let mut current_full = String::new();
    let mut bracketed = false;
    let mut splits: Vec<FormatToken> = Vec::new();
    for c in fmt.chars() {
        if c == '\'' {
            if !current_full.is_empty() || bracketed {
                let literal = bracketed || is_js_whitespace_only(&current_full);
                let val = if current_full.is_empty() {
                    "'".to_string()
                } else {
                    std::mem::take(&mut current_full)
                };
                splits.push(FormatToken { literal, val });
            }
            current = None;
            current_full.clear();
            bracketed = !bracketed;
        } else if bracketed || Some(c) == current {
            current_full.push(c);
        } else {
            if !current_full.is_empty() {
                let literal = is_js_whitespace_only(&current_full);
                splits.push(FormatToken {
                    literal,
                    val: std::mem::take(&mut current_full),
                });
            }
            current_full.push(c);
            current = Some(c);
        }
    }
    if !current_full.is_empty() {
        let literal = bracketed || is_js_whitespace_only(&current_full);
        splits.push(FormatToken {
            literal,
            val: current_full,
        });
    }
    splits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(fmt: &str) -> Vec<(bool, String)> {
        tokenize(fmt)
            .into_iter()
            .map(|t| (t.literal, t.val))
            .collect()
    }

    fn t(val: &str) -> (bool, String) {
        (false, val.to_string())
    }

    fn lit(val: &str) -> (bool, String) {
        (true, val.to_string())
    }

    #[test]
    fn runs_of_identical_characters() {
        assert_eq!(
            toks("yyyy-MM-dd"),
            vec![t("yyyy"), t("-"), t("MM"), t("-"), t("dd")]
        );
        assert_eq!(toks("HH::mm"), vec![t("HH"), t("::"), t("mm")]);
        assert_eq!(
            toks("yyyy LLL dd"),
            vec![t("yyyy"), lit(" "), t("LLL"), lit(" "), t("dd")]
        );
        assert_eq!(toks(""), vec![]);
        assert_eq!(toks("a"), vec![t("a")]);
        assert_eq!(toks("aab"), vec![t("aa"), t("b")]);
        assert_eq!(toks("aba"), vec![t("a"), t("b"), t("a")]);
    }

    #[test]
    fn whitespace_is_literal() {
        assert_eq!(toks("d  M"), vec![t("d"), lit("  "), t("M")]);
        assert_eq!(toks("d \tM"), vec![t("d"), lit(" "), lit("\t"), t("M")]);
        assert_eq!(toks("  "), vec![lit("  ")]);
        assert_eq!(toks("h\u{202F}a"), vec![t("h"), lit("\u{202F}"), t("a")]);
        assert_eq!(
            toks("h\u{00A0}\u{00A0}a"),
            vec![t("h"), lit("\u{00A0}\u{00A0}"), t("a")]
        );
    }

    #[test]
    fn quotes() {
        // R§5.1
        assert_eq!(
            toks("kkkk-'W'WW-c"),
            vec![t("kkkk"), t("-"), lit("W"), t("WW"), t("-"), t("c")]
        );
        assert_eq!(toks("HH 'hours'"), vec![t("HH"), lit(" "), lit("hours")]);
        // '' outside quotes is a literal quote: "MMM d ''yy" formats as "Aug 6 '14".
        assert_eq!(
            toks("MMM d ''yy"),
            vec![t("MMM"), lit(" "), t("d"), lit(" "), lit("'"), t("yy")]
        );
        // An unterminated quote makes the rest literal: "yyyy 'abc" is "2014 abc".
        assert_eq!(toks("yyyy 'abc"), vec![t("yyyy"), lit(" "), lit("abc")]);
        // '' inside a quoted section yields nothing: "'it''s'" is "its".
        assert_eq!(toks("'it''s'"), vec![lit("it"), lit("s")]);
        assert_eq!(toks("'a b' c"), vec![lit("a b"), lit(" "), t("c")]);
        assert_eq!(toks("'"), vec![]);
        assert_eq!(toks("''"), vec![lit("'")]);
        assert_eq!(toks("'''"), vec![lit("'")]);
        assert_eq!(toks("''''"), vec![lit("'"), lit("'")]);
        assert_eq!(toks("yy'T'"), vec![t("yy"), lit("T")]);
        assert_eq!(toks("d' 'M"), vec![t("d"), lit(" "), t("M")]);
        // A quote directly after a token ends the token.
        assert_eq!(toks("dd'd'dd"), vec![t("dd"), lit("d"), t("dd")]);
    }

    #[test]
    fn duration_and_macro_formats() {
        assert_eq!(
            toks("hh:mm:ss"),
            vec![t("hh"), t(":"), t("mm"), t(":"), t("ss")]
        );
        assert_eq!(toks("s.SSS"), vec![t("s"), t("."), t("SSS")]);
        assert_eq!(
            toks("w d 'days'"),
            vec![t("w"), lit(" "), t("d"), lit(" "), lit("days")]
        );
        assert_eq!(toks("DDDD"), vec![t("DDDD")]);
        assert_eq!(toks("ffff"), vec![t("ffff")]);
    }

    #[test]
    fn non_ascii() {
        assert_eq!(
            toks("yyyy年M月d日"),
            vec![t("yyyy"), t("年"), t("M"), t("月"), t("d"), t("日")]
        );
        assert_eq!(toks("ééa"), vec![t("éé"), t("a")]);
        assert_eq!(toks("'日本' y"), vec![lit("日本"), lit(" "), t("y")]);
        let joined: String = tokenize("😀😀 y'😀'").into_iter().map(|t| t.val).collect();
        assert_eq!(joined, "😀😀 y😀");
    }

    #[test]
    fn output_is_linear_in_the_input() {
        let fmt = "y'a' ".repeat(200);
        let tokens = tokenize(&fmt);
        assert_eq!(tokens.len(), 600);
        let total: usize = tokens.iter().map(|t| t.val.len()).sum();
        assert!(total <= fmt.len());
    }
}
