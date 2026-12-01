//! A parser, linter and semantic highlighter for BNI (Blizzard INI), the
//! data-file format of Warcraft III's `TriggerData.txt`,
//! `TriggerStrings.txt`, `WorldEditStrings.txt` and friends. Structured
//! like the other language crates; everything not BNI-specific comes from
//! `parser-rs` (see its README for the shared design).

pub mod ast;
pub mod game;
pub mod html;
pub mod lexer;
pub mod lint;
pub mod parser;
pub mod patch;
pub mod printer;
pub mod query;
pub mod semantic;
pub mod string;
pub mod token;

pub use ast::{ColumnEncoding, Document, Span};
pub use html::render_html;
pub use lexer::Reading;
pub use lint::{lint, Diagnostic, Level};
pub use parser::{ParseError, Parser};
pub use patch::patch;
pub use printer::{render_dot, render_tree};
pub use query::{find_node_at, find_node_in, AstRef};
pub use semantic::{encoded_semantic_tokens, encoded_semantic_tokens_as, semantic_tokens, semantic_tokens_as};

/// Parses BNI source as the game reads it ([`Reading::Game`]). This never
/// fails as a whole: malformed lines are skipped and listed in
/// [`Document::errors`].
pub fn parse(src: &str) -> Document {
    Parser::parse_str(src)
}

/// Parses one of our text forms ([`Reading::Text`]: the game's reading,
/// with `//` after a value a comment, fields trimmed, headers and comments
/// indentable).
pub fn parse_text(src: &str) -> Document {
    Parser::parse_as(src, Reading::Text, &|_| false)
}

/// [`parse_text`], with the values of the keys `raw` says (given the key,
/// trimmed) read as they are: all the rest of the line, one field of one
/// part, not split at commas, unquoted, no comment. For text forms whose
/// values have a syntax of their own.
pub fn parse_with(src: &str, raw: &dyn Fn(&str) -> bool) -> Document {
    Parser::parse_as(src, Reading::Text, raw)
}
