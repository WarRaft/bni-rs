//! Semantic highlighting for BNI, straight from the scanner's tokens (the
//! same tokens the parser reads), so it works on any file, broken or not:
//!
//! - section names: `namespace` + `declaration`;
//! - keys: `property` + `declaration`; `=`: `operator`;
//! - numbers: `number`; quoted and unquoted text: `string`;
//! - `~Name` parts (parameters in `TriggerStrings.txt`): `parameter`;
//! - `WESTRING_*` / `TRIGSTR_*` parts (string-table references):
//!   `variable` + `readonly`;
//! - in text and quoted values, the game's markup
//!   (`parser_rs::markup`): color codes `|cAARRGGBB`, `|r`, `|n`:
//!   `keyword`; formats `%d`, `%s`: `parameter`;
//! - comments: `comment`.

use crate::lexer::{Reading, tokenize_as};
use crate::token::Tok;
use parser_rs::semantic;
use parser_rs::{Modifiers, SemanticModifier as M, SemanticToken, SemanticType as T};

/// Every semantic token in `src` (read as the game reads), unencoded.
pub fn semantic_tokens(src: &str) -> Vec<SemanticToken> {
    semantic_tokens_as(src, Reading::Game)
}

/// [`semantic_tokens`] of `src` read as `reading` says.
pub fn semantic_tokens_as(src: &str, reading: Reading) -> Vec<SemanticToken> {
    let decl = Modifiers::of(&[M::Declaration]);
    let lines: Vec<&str> = parser_rs::lines::lines(src).collect();
    // A value's text as written (a quoted one's inside its quotes): its
    // markup highlighted.
    let marked = |t: &parser_rs::Token<Tok>, quote: usize| -> Option<Vec<SemanticToken>> {
        let line = lines.get(t.line - 1).filter(|_| t.end_line == t.line)?;
        parser_rs::markup::marked_tokens(line, t.line, t.col, t.end_col, quote, T::String, Modifiers::NONE)
    };
    tokenize_as(src, reading, &|_| false)
        .iter()
        .flat_map(|t| {
            let (ty, mods) = match &t.kind {
                Tok::SectionName(_) => (T::Namespace, decl),
                Tok::Key(_) => (T::Property, decl),
                Tok::Eq => (T::Operator, Modifiers::NONE),
                Tok::Int(..) | Tok::Real(_) => (T::Number, Modifiers::NONE),
                Tok::Quoted { closed, .. } => {
                    if let Some(out) = marked(t, 1).filter(|_| *closed) {
                        return out;
                    }
                    (T::String, Modifiers::NONE)
                }
                Tok::Text(s) => {
                    let (ty, mods) = text_type(s);
                    if ty == T::String
                        && let Some(out) = marked(t, 0)
                    {
                        return out;
                    }
                    (ty, mods)
                }
                Tok::Comment | Tok::Ignored(_) => (T::Comment, Modifiers::NONE),
                _ => return Vec::new(),
            };
            vec![SemanticToken::at(t, ty, mods)]
        })
        .collect()
}

/// [`semantic_tokens`] in the editor's wire format.
pub fn encoded_semantic_tokens(src: &str) -> Vec<u32> {
    encoded_semantic_tokens_as(src, Reading::Game)
}

/// [`encoded_semantic_tokens`] of `src` read as `reading` says.
pub fn encoded_semantic_tokens_as(src: &str, reading: Reading) -> Vec<u32> {
    semantic::encode(semantic_tokens_as(src, reading), src)
}

fn text_type(s: &str) -> (T, Modifiers) {
    let ident = |rest: &str| !rest.is_empty() && rest.chars().all(|c| c.is_alphanumeric() || c == '_');
    if s.strip_prefix('~').is_some_and(|rest| !rest.is_empty()) {
        (T::Parameter, Modifiers::NONE)
    } else if ["WESTRING_", "TRIGSTR_"]
        .iter()
        .any(|p| s.strip_prefix(p).is_some_and(ident))
    {
        (T::Variable, Modifiers::of(&[M::Readonly]))
    } else {
        (T::String, Modifiers::NONE)
    }
}

#[cfg(test)]
#[path = "semantic.test.rs"]
mod tests;
