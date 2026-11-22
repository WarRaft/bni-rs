//! A parser, linter and semantic highlighter for BNI (Blizzard INI), the
//! data-file format of Warcraft III's `TriggerData.txt`,
//! `TriggerStrings.txt`, `WorldEditStrings.txt` and friends. Structured
//! like the other language crates; everything not BNI-specific comes from
//! `parser-rs` (see its README for the shared design).

pub mod ast;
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
pub use lint::{lint, Diagnostic, Level};
pub use parser::{ParseError, Parser};
pub use patch::patch;
pub use printer::{render_dot, render_tree};
pub use query::{find_node_at, find_node_in, AstRef};
pub use semantic::{encoded_semantic_tokens, semantic_tokens};

/// Parses BNI source. This never fails as a whole: malformed lines are
/// skipped and listed in [`Document::errors`].
pub fn parse(src: &str) -> Document {
    Parser::parse_str(src)
}

/// [`parse`], with the values of the keys `raw` says (given the key,
/// trimmed) read as they are: all the rest of the line, one field of one
/// part, not split at commas, unquoted, no comment. For text forms whose
/// values have a syntax of their own.
pub fn parse_with(src: &str, raw: &dyn Fn(&str) -> bool) -> Document {
    Parser::parse_str_with(src, raw)
}
