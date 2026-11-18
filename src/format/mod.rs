// OWNER: WP4
//! Formatting of `DateTime` values: token formats, ISO and other technical
//! formats, presets, locale strings and relative time.
//!
//! `tokens.rs` (the tokenizer) belongs to phase 0 and is complete; the
//! other files are WP4's. The crate-internal entry points are:
//!
//! - [`datetime::format_with_tokens`]
//! - [`presets::preset_pattern`], [`presets::macro_expansion`]
//! - [`locale_string::format_parts`]

pub(crate) mod datetime;
pub(crate) mod iso;
pub(crate) mod locale_string;
pub(crate) mod presets;
pub(crate) mod relative;
pub(crate) mod tokens;
