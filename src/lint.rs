//! Lint rules for BNI. Only things that are almost certainly mistakes are
//! reported, and what the game reads otherwise than it looks. Repeated keys
//! are **not**: `TriggerStrings.txt` repeats a key on purpose (name, then
//! format, then hint). Malformed lines are parse errors, in
//! [`Document::errors`].

use std::collections::HashMap;

use crate::ast::*;

pub use parser_rs::{Diagnostic, Level};
use parser_rs::rule;

/// Runs every lint rule over a document and returns the warnings found,
/// sorted by source line. The value rules only find anything in a file read
/// as the game reads ([`crate::Reading::Game`]): ours drop a value's
/// comment and spaces.
pub fn lint(doc: &Document) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for item in &doc.preamble {
        let what = item.key.as_ref().map_or("item".to_string(), |k| format!("key '{}'", k.text));
        out.push(Diagnostic::warning(rule::ITEM_OUTSIDE_SECTION, format!("{what} is outside of any [section]: the game drops it"), item.line));
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    for section in &doc.sections {
        let name = section.name.text.as_str();
        if name.trim().is_empty() {
            out.push(Diagnostic::warning(rule::EMPTY_SECTION_NAME, "empty section name", section.line));
        } else if let Some(first) = seen.get(&name.to_ascii_lowercase()) {
            out.push(Diagnostic::warning(rule::DUPLICATE_SECTION, format!("duplicate section [{name}] (first declared at line {first}; the game merges them, names in any case)"), section.line));
        } else {
            seen.insert(name.to_ascii_lowercase(), section.line);
        }
        if let Some(ignored) = &section.ignored {
            out.push(Diagnostic::warning(rule::IGNORED_AFTER_HEADER, format!("'{}' after the header is ignored by the game", ignored.text), section.line));
        }
    }
    for item in doc.preamble.iter().chain(doc.sections.iter().flat_map(|s| &s.items)) {
        // `Name = x`: the key the game looks up is `Name ` (one of spaces
        // only is UMSWE's custom-script convention).
        if let Some(key) = &item.key
            && !key.text.trim().is_empty()
            && key.text.trim() != key.text
        {
            out.push(Diagnostic::warning(rule::SPACES_IN_KEY, format!("key '{}': the game looks it up with its spaces, so '{}' isn't found", key.text, key.text.trim()), item.line));
        }
        for part in item.fields.iter().flat_map(|f| &f.parts) {
            if part.kind == (ValueKind::Quoted { closed: false }) {
                out.push(Diagnostic::warning(rule::UNTERMINATED_STRING, "unterminated string: missing closing '\"'", item.line));
            }
            // After a number the game's reading stops at the `//` anyway;
            // a link's `//` (`http://`) is meant.
            if part.kind == ValueKind::Text
                && let Some((before, _)) = part.text.split_once("//")
                && before.trim().parse::<f64>().is_err()
                && !parser_rs::markup::slashes_in_links(&part.text)
            {
                out.push(Diagnostic::warning(rule::COMMENT_IN_VALUE, format!("'{}': to the game, '//' after a value is part of it (a comment only starts a line)", part.text), item.line));
            }
        }
    }
    out.sort_by_key(|d| d.line);
    out
}

#[cfg(test)]
#[path = "lint.test.rs"]
mod tests;
