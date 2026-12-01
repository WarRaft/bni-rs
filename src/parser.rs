//! Groups the scanner's tokens into a [`Document`]. Every line is parsed
//! on its own, so a malformed line costs only itself: it's recorded as an
//! error and the parser moves to the next line.

use crate::ast::*;
use crate::lexer::{Reading, tokenize_as};
use crate::token::{Tok, Token};
use parser_rs::TokenStream;

pub use parser_rs::ParseError;

pub struct Parser {
    tokens: TokenStream<Tok>,
    doc: Document,
    reading: Reading,
}

impl Parser {
    /// `src` as the game reads it ([`Reading::Game`]).
    pub fn parse_str(src: &str) -> Document {
        Parser::parse_as(src, Reading::Game, &|_| false)
    }

    /// `src` as `reading` says, the values of the keys `raw` says read as
    /// they are ([`crate::lexer::tokenize_with`]; ours only).
    pub fn parse_as(src: &str, reading: Reading, raw: &dyn Fn(&str) -> bool) -> Document {
        let mut p = Parser { tokens: TokenStream::new(tokenize_as(src, reading, raw)), doc: Document::default(), reading };
        while !p.tokens.at_eof() {
            p.line();
        }
        p.doc
    }

    /// One line, including its line break.
    fn line(&mut self) {
        match self.tokens.peek_kind() {
            Tok::LBracket => self.section(),
            Tok::Key(_) | Tok::Eq => {
                let item = self.item();
                match self.doc.sections.last_mut() {
                    Some(section) => section.items.push(item),
                    None => self.doc.preamble.push(item),
                }
            }
            Tok::Junk(text) => {
                let why = if text.starts_with('[') {
                    "a section header without ']', which the game skips (the section before goes on)"
                } else {
                    "a line without '=', which the game skips: a line is a [section], a key=value item or a // comment"
                };
                let junk = self.tokens.advance();
                self.doc.errors.push(ParseError::at_token(format!("{} is {why}", junk.kind), &junk));
            }
            _ => {}
        }
        self.end_line();
    }

    /// Skips to just past the line break (or to EOF): a trailing comment,
    /// what the game ignores after a section header (the lint says so).
    fn end_line(&mut self) {
        while !matches!(self.tokens.advance().kind, Tok::Newline | Tok::Eof) {}
    }

    fn section(&mut self) {
        let open = self.tokens.advance();
        let name = match self.tokens.peek_kind().clone() {
            Tok::SectionName(text) => {
                let t = self.tokens.advance();
                Name { text, span: t.span() }
            }
            _ => Name {
                text: String::new(),
                span: open.span(),
            },
        };
        self.tokens.eat(&Tok::RBracket);
        let ignored = match self.tokens.peek_kind().clone() {
            Tok::Ignored(text) => Some(Name { text, span: self.tokens.advance().span() }),
            _ => None,
        };
        self.doc.sections.push(Section { name, line: open.line, ignored, items: Vec::new() });
    }

    fn item(&mut self) -> Item {
        let key = match self.tokens.peek_kind().clone() {
            Tok::Key(text) => Some(Name {
                text,
                span: self.tokens.advance().span(),
            }),
            _ => None,
        };
        // The scanner emits `=` on every item line.
        let eq = self.tokens.advance();
        let fields = match self.reading {
            Reading::Game => self.game_fields(),
            Reading::Text => self.text_fields(),
        };
        Item {
            key,
            line: eq.line,
            eq: eq.span(),
            fields,
        }
    }
}

impl Parser {
    /// The value part of a token, if it's one.
    fn part(&self, t: &Token<Tok>) -> Option<Value> {
        let kind = match &t.kind {
            Tok::Int(n, _) => ValueKind::Int(*n),
            Tok::Real(r) => ValueKind::Real(r.parse().unwrap_or(0.0)),
            Tok::Text(_) => ValueKind::Text,
            Tok::Quoted { closed, .. } => ValueKind::Quoted { closed: *closed },
            _ => return None,
        };
        Some(Value { kind, text: part_text(&t.kind), span: t.span() })
    }

    /// The game's fields: a value token one; a comma right after the `=` or
    /// another comma makes an empty one; one at the end, none.
    fn game_fields(&mut self) -> Vec<Field> {
        let mut fields = Vec::new();
        let mut separated = true;
        loop {
            let t = self.tokens.peek().clone();
            if t.kind == Tok::Comma {
                if separated {
                    fields.push(empty_field(&t));
                }
                separated = true;
            } else if let Some(value) = self.part(&t) {
                fields.push(Field { span: value.span, parts: vec![value] });
                separated = false;
            } else {
                return fields;
            }
            self.tokens.advance();
        }
    }

    /// Ours: parts side by side one field, every comma a boundary (empty
    /// fields before, between and after included).
    fn text_fields(&mut self) -> Vec<Field> {
        let mut fields = Vec::new();
        let mut current: Option<Field> = None;
        loop {
            let t = self.tokens.peek().clone();
            if t.kind == Tok::Comma {
                fields.push(current.take().unwrap_or_else(|| empty_field(&t)));
                self.tokens.advance();
                if self.part(self.tokens.peek()).is_none() && *self.tokens.peek_kind() != Tok::Comma {
                    let after = self.tokens.prev().clone();
                    fields.push(Field { parts: Vec::new(), span: parser_rs::Span::new(after.line, after.end_col, after.line, after.end_col) });
                }
                continue;
            }
            let Some(value) = self.part(&t) else { break };
            self.tokens.advance();
            match &mut current {
                Some(field) => {
                    field.span = field.span.join(value.span);
                    field.parts.push(value);
                }
                None => current = Some(Field { span: value.span, parts: vec![value] }),
            }
        }
        fields.extend(current);
        fields
    }
}

fn part_text(kind: &Tok) -> String {
    match kind {
        Tok::Int(_, s) | Tok::Real(s) | Tok::Text(s) | Tok::Quoted { value: s, .. } => s.clone(),
        _ => String::new(),
    }
}

/// An empty field just before the comma `t`.
fn empty_field(t: &Token<Tok>) -> Field {
    Field {
        parts: Vec::new(),
        span: parser_rs::Span::new(t.line, t.col, t.line, t.col),
    }
}

#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
