// OWNER: WP5
//! The `from_format` engine (R§5.3): `TokenParser`, `Explain`, digit
//! parsing in every numbering system.
#![allow(dead_code, unused_variables)] // SKELETON: remove once implemented

use crate::error::{Error, Result};
use crate::format::tokens::FormatToken;
use crate::options::LocaleOptions;
use crate::unit::DateObject;
use crate::zone::TimeZone;

/// A compiled parse format that can be reused for many inputs (Luxon
/// `DateTime.buildFormatParser`).
#[derive(Debug, Clone)]
pub struct TokenParser {
    format: String,
    locale: String,
    tokens: Vec<FormatToken>,
}

impl TokenParser {
    /// Compiles a format string for a locale. Fails when the format is
    /// longer than the cap or has too many tokens.
    pub fn new(fmt: &str, loc: &LocaleOptions) -> Result<TokenParser> {
        crate::util::stub()
    }

    /// The format string.
    pub fn format(&self) -> &str {
        &self.format
    }

    /// The locale tag the parser was built for.
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// The tokens after macro expansion.
    pub fn tokens(&self) -> &[FormatToken] {
        &self.tokens
    }

    /// A human-readable description of what the parser accepts (the
    /// equivalent of Luxon's regular expression).
    pub fn pattern(&self) -> String {
        // STUB
        String::new()
    }
}

/// A value one token matched (see [`Explain::matches`]).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum MatchValue {
    /// A number: a field value, or an index into a name list.
    Number(i64),
    /// Text, such as a zone name.
    Text(String),
    /// A UTC offset in minutes.
    Offset(i32),
}

/// Everything `from_format` worked out, for debugging a format (Luxon
/// `DateTime.fromFormatExplain`).
#[derive(Debug, Clone)]
pub struct Explain {
    /// The input text.
    pub input: String,
    /// The tokens after macro expansion.
    pub tokens: Vec<FormatToken>,
    /// A human-readable description of what the format accepts.
    pub pattern: String,
    /// The text each token matched; `None` when the input did not match.
    pub raw_matches: Option<Vec<String>>,
    /// The value per token letter (the last token of a letter wins).
    pub matches: Vec<(char, MatchValue)>,
    /// The fields the matches produce.
    pub result: DateObject,
    /// A zone found in the text.
    pub zone: Option<TimeZone>,
    /// The offset found in the text, in minutes.
    pub specific_offset: Option<i32>,
    /// Why parsing failed, when it did.
    pub error: Option<Error>,
}
