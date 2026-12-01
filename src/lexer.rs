//! The BNI line scanner: the **only** reading of BNI. The parser, the
//! semantic highlighter, the HTML viewer and [`crate::game`] (a table as
//! the game has it) all read its tokens.
//!
//! It reads as Warcraft III reads a `.txt` table (Game.dll 1.26a's parser,
//! +0x4d23e0, and its splitter of values, +0x4d2360; checked against them:
//! `test/game`), [`Reading::Game`]. Our own text forms (`wc3.bni`, the
//! object data's and the map files' text) read lines, sections and keys
//! the same, [`Reading::Text`], with their own values: `//` after a value
//! is a comment, spaces around a part aren't part of it, parts side by side
//! make one field (`"a"\n"b"`, [`crate::string`]), and a section header or
//! a comment may be indented.
//!
//! The game's reading:
//!
//! - **Lines** end at `\r\n`, `\n` or a lone `\r`; the text at its first NUL.
//!   A byte-order mark at the start is skipped.
//! - **A line's first character** decides: `//` a comment, `[` a section
//!   header, anything else a key (indentation included: `  [x]` is a key).
//!   A line of spaces is nothing.
//! - **A section header** is `[name]`, the name as written; the rest of the
//!   line after `]` is ignored ([`Tok::Ignored`]). Without `]` the line is
//!   no header ([`Tok::Junk`]): the section before goes on.
//! - **A key** runs from the line's start to the first `=` after its first
//!   character (`==x` is the key `=`, the value `x`); a line without one
//!   is [`Tok::Junk`], which the game skips.
//! - **The value** is the rest of the line, split into fields: one starting
//!   with `"` runs to the next `"` (no escapes; a `,` right after the
//!   closing quote is skipped, anything else starts the next field), any
//!   other to the next `,`. Nothing is trimmed and `//` is text. A comma at
//!   the end makes no field; two in a row an empty one between.
//!
//! The scanner never fails: a line that fits no form becomes [`Tok::Junk`],
//! which the parser reports.

use crate::token::{Tok, Token};

/// How a file is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Reading {
    /// As the game reads its `.txt` tables: its own files, a map's
    /// `war3mapMisc.txt`, `war3mapSkin.txt`, the editor's `TriggerData.txt`.
    #[default]
    Game,
    /// Our text forms: the game's lines, sections and keys; values of
    /// parts, trimmed, side by side one field, `//` after them a comment;
    /// headers and comments indentable.
    Text,
}

/// Scans `src` as the game reads it ([`Reading::Game`]): each line's
/// tokens, then [`Tok::Newline`] (none after the last line), then
/// [`Tok::Eof`].
pub fn tokenize(src: &str) -> Vec<Token<Tok>> {
    tokenize_as(src, Reading::Game, &|_| false)
}

/// [`tokenize`] as our text forms read ([`Reading::Text`]), with the values
/// of the keys `raw` says (given the key, trimmed) as they are: one
/// [`Tok::Text`] from after the `=` (and the spaces after it) to the end of
/// the line, its own spaces at the end dropped. Nothing in it is split,
/// quoted or a comment: for values with a syntax of their own.
pub fn tokenize_with(src: &str, raw: &dyn Fn(&str) -> bool) -> Vec<Token<Tok>> {
    tokenize_as(src, Reading::Text, raw)
}

/// `src` scanned as `reading` says, `raw` values as [`tokenize_with`]'s.
pub fn tokenize_as(src: &str, reading: Reading, raw: &dyn Fn(&str) -> bool) -> Vec<Token<Tok>> {
    let src = src.strip_prefix('\u{FEFF}').unwrap_or(src);
    let src = &src[..src.find('\0').unwrap_or(src.len())];
    let mut out = Vec::new();
    let (mut line, mut end) = (1, 1);
    // Every line, `\r\n`, `\n` or a lone `\r` ending it (`parser_rs::lines`).
    for (i, source) in parser_rs::lines::split(src).enumerate() {
        if i > 0 {
            // The line break sits just past the previous line's last char.
            out.push(Token::new(Tok::Newline, line, end, end + 1));
            line += 1;
        }
        let chars: Vec<char> = source.chars().collect();
        scan_line(&chars, line, reading, raw, &mut out);
        end = chars.len() + 1;
    }
    out.push(Token::new(Tok::Eof, line, end, end));
    out
}

fn is_space(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// Columns are 1-based: char index `i` is column `i + 1`.
fn tok(kind: Tok, line: usize, start: usize, end: usize) -> Token<Tok> {
    Token::new(kind, line, start + 1, end + 1)
}

fn text(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

fn starts_comment(chars: &[char], i: usize) -> bool {
    chars.get(i) == Some(&'/') && chars.get(i + 1) == Some(&'/')
}

/// `[start, end)` with surrounding spaces and tabs removed.
fn trim(chars: &[char], mut start: usize, mut end: usize) -> (usize, usize) {
    while start < end && is_space(chars[start]) {
        start += 1;
    }
    while end > start && is_space(chars[end - 1]) {
        end -= 1;
    }
    (start, end)
}

fn scan_line(chars: &[char], line: usize, reading: Reading, raw: &dyn Fn(&str) -> bool, out: &mut Vec<Token<Tok>>) {
    let len = chars.len();
    let (first, last) = trim(chars, 0, len);
    if first == last {
        return;
    }
    // The line's first character decides; ours may be indented.
    let at = if reading == Reading::Text { first } else { 0 };
    if starts_comment(chars, at) {
        out.push(tok(Tok::Comment, line, at, last));
    } else if chars[at] == '[' {
        scan_section(chars, at, line, reading, out);
    } else if let Some(eq) = chars.iter().skip(1).position(|&c| c == '=').map(|p| p + 1) {
        // The key is taken exactly as written, spaces included: UMSWE
        // names custom-script entries with keys made of spaces only.
        out.push(tok(Tok::Key(text(chars, 0, eq)), line, 0, eq));
        out.push(tok(Tok::Eq, line, eq, eq + 1));
        if reading == Reading::Text && raw(text(chars, 0, eq).trim()) {
            let (start, end) = trim(chars, eq + 1, len);
            if start < end {
                out.push(tok(Tok::Text(text(chars, start, end)), line, start, end));
            }
        } else {
            scan_values(chars, eq + 1, line, reading, out);
        }
    } else {
        out.push(tok(Tok::Junk(text(chars, first, last)), line, first, last));
    }
}

/// `[name]`, then what the game ignores; without `]`, no header at all.
fn scan_section(chars: &[char], open: usize, line: usize, reading: Reading, out: &mut Vec<Token<Tok>>) {
    let Some(close) = chars[open + 1..].iter().position(|&c| c == ']').map(|p| open + 1 + p) else {
        let (_, last) = trim(chars, open, chars.len());
        out.push(tok(Tok::Junk(text(chars, open, last)), line, open, last));
        return;
    };
    out.push(tok(Tok::LBracket, line, open, open + 1));
    if close > open + 1 {
        out.push(tok(Tok::SectionName(text(chars, open + 1, close)), line, open + 1, close));
    }
    out.push(tok(Tok::RBracket, line, close, close + 1));
    let (rest, last) = trim(chars, close + 1, chars.len());
    if rest < last {
        let kind = if reading == Reading::Text && starts_comment(chars, rest) { Tok::Comment } else { Tok::Ignored(text(chars, rest, last)) };
        out.push(tok(kind, line, rest, last));
    }
}

/// The value after `=`: as the game splits it into fields, or ours.
fn scan_values(chars: &[char], i: usize, line: usize, reading: Reading, out: &mut Vec<Token<Tok>>) {
    match reading {
        Reading::Game => game_fields(chars, i, line, out),
        Reading::Text => text_parts(chars, i, line, out),
    }
}

/// The game's fields: one starting with `"` to the next `"` (a `,` right
/// after it skipped), any other to the next `,`; nothing trimmed.
fn game_fields(chars: &[char], mut i: usize, line: usize, out: &mut Vec<Token<Tok>>) {
    let len = chars.len();
    while i < len {
        if chars[i] == '"' {
            match chars[i + 1..].iter().position(|&c| c == '"') {
                Some(p) => {
                    let close = i + 1 + p;
                    out.push(tok(Tok::Quoted { value: text(chars, i + 1, close), closed: true }, line, i, close + 1));
                    i = close + 1;
                    if i < len && chars[i] == ',' {
                        out.push(tok(Tok::Comma, line, i, i + 1));
                        i += 1;
                    }
                }
                None => {
                    // Unclosed: the rest of the line.
                    out.push(tok(Tok::Quoted { value: text(chars, i + 1, len), closed: false }, line, i, len));
                    return;
                }
            }
        } else {
            let end = chars[i..].iter().position(|&c| c == ',').map_or(len, |p| i + p);
            if i < end {
                out.push(tok(classify(&text(chars, i, end)), line, i, end));
            }
            if end < len {
                out.push(tok(Tok::Comma, line, end, end + 1));
            }
            i = end + 1;
        }
    }
}

/// Our value: parts (quoted strings, unquoted text trimmed) separated by
/// commas, up to a comment; parts side by side make one field
/// (`"a"\n"b"`: [`crate::string`]).
fn text_parts(chars: &[char], mut i: usize, line: usize, out: &mut Vec<Token<Tok>>) {
    let len = chars.len();
    while i < len {
        let c = chars[i];
        if is_space(c) {
            i += 1;
        } else if c == ',' {
            out.push(tok(Tok::Comma, line, i, i + 1));
            i += 1;
        } else if starts_comment(chars, i) {
            let (_, last) = trim(chars, i, len);
            out.push(tok(Tok::Comment, line, i, last));
            return;
        } else if c == '"' {
            match chars[i + 1..].iter().position(|&c| c == '"') {
                Some(p) => {
                    let close = i + 1 + p;
                    out.push(tok(Tok::Quoted { value: text(chars, i + 1, close), closed: true }, line, i, close + 1));
                    i = close + 1;
                }
                None => {
                    let (_, last) = trim(chars, i, len);
                    out.push(tok(Tok::Quoted { value: text(chars, i + 1, last), closed: false }, line, i, last));
                    return;
                }
            }
        } else {
            let mut end = i;
            while end < len && chars[end] != ',' && chars[end] != '"' && !starts_comment(chars, end) {
                end += 1;
            }
            let (s, e) = trim(chars, i, end);
            out.push(tok(classify(&text(chars, s, e)), line, s, e));
            i = end;
        }
    }
}

/// An unquoted field is a number only if the whole field is one:
/// `-?digits` (an integer that fits `i64`) or `-?digits.digits` with
/// digits on at least one side of the point.
fn classify(part: &str) -> Tok {
    let digits = part.strip_prefix('-').unwrap_or(part);
    let all_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    match digits.split_once('.') {
        None if !digits.is_empty() && all_digits(digits) => match part.parse() {
            Ok(n) => Tok::Int(n, part.to_string()),
            Err(_) => Tok::Text(part.to_string()),
        },
        Some((int, frac)) if !(int.is_empty() && frac.is_empty()) && all_digits(int) && all_digits(frac) => Tok::Real(part.to_string()),
        _ => Tok::Text(part.to_string()),
    }
}

#[cfg(test)]
#[path = "lexer.test.rs"]
mod tests;
