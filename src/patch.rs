//! A file changed by another: the base file with a patch's items put in
//! by meaning, not glued on. A patch is a BNI file of its own, written
//! like the base; for each section and key it has:
//!
//! - a key the base's section has: the patch's lines of that key take
//!   the place of the base's (all of them: a key may have several, as in
//!   `TriggerStrings.txt`, where they are a name, a format and a hint),
//!   where the first of them was;
//! - a key the base's section doesn't have: its lines go to the end of
//!   the section (of its last header, when the base repeats one);
//! - a section the base doesn't have: it goes to the end of the file.
//!
//! Items before the patch's first header change the base's own items
//! before its first header the same way. Keys and section names compare
//! exactly as written, the way the parser keeps them. The patch's
//! comments and blank lines stay out; everything else of the base, its
//! comments and the order of its lines, stays as it is.
//!
//! The result is the base's text with lines replaced and added, so
//! whatever reads the base reads the patched file the same way, with
//! every rule of its own (a repeated key's first one wins, ...)
//! unchanged.

use std::collections::HashMap;

use crate::ast::Item;

/// A patch's section (`None`: before its first header), the line of its
/// header, and its keys, each with its lines.
type Group<'a> = (Option<&'a str>, usize, Vec<(Option<&'a str>, Vec<usize>)>);

/// `base` changed by `patch`: see the module docs.
pub fn patch(base: &str, patch: &str) -> String {
    let patch = patch.strip_prefix('\u{feff}').unwrap_or(patch);
    let base_doc = crate::parse(base);
    let patch_doc = crate::parse(patch);
    let eol = if base.contains("\r\n") { "\r\n" } else { "\n" };
    // Line `n` (1-based) of the patch, without its line break.
    let patch_lines: Vec<&str> = parser_rs::lines::lines(patch).collect();
    let patch_line = |n: usize| format!("{}{eol}", patch_lines.get(n - 1).copied().unwrap_or(""));

    // The base's lines, and what becomes of each: `edits[n]` replaces
    // line `n` (an empty list drops it), `after[n]` goes after it
    // (`after[0]`: before the first line).
    let base_lines: Vec<&str> = parser_rs::lines::split_inclusive(base).collect();
    let mut edits: HashMap<usize, Vec<String>> = HashMap::new();
    let mut after: HashMap<usize, Vec<String>> = HashMap::new();
    let mut tail: Vec<String> = Vec::new();

    // The base's sections by name (`None`: the items before the first
    // header), each with the line its items go after.
    let mut base_sections: Vec<(Option<&str>, usize, &[Item])> = vec![(None, 0, &base_doc.preamble)];
    for s in &base_doc.sections {
        base_sections.push((Some(s.name.text.as_str()), s.line, &s.items));
    }

    // The patch's sections, a repeated one as one, its keys in the order
    // they first come, each with its lines.
    let mut groups: Vec<Group> = Vec::new();
    let preamble = (!patch_doc.preamble.is_empty()).then_some((None, 0, patch_doc.preamble.as_slice()));
    let sections = patch_doc.sections.iter().map(|s| (Some(s.name.text.as_str()), s.line, s.items.as_slice()));
    for (name, header, items) in preamble.into_iter().chain(sections) {
        let at = match groups.iter().position(|g| g.0 == name) {
            Some(i) => i,
            None => {
                groups.push((name, header, Vec::new()));
                groups.len() - 1
            }
        };
        for item in items {
            let key = item.key.as_ref().map(|k| k.text.as_str());
            let keys = &mut groups[at].2;
            match keys.iter_mut().find(|k| k.0 == key) {
                Some(k) => k.1.push(item.line),
                None => keys.push((key, vec![item.line])),
            }
        }
    }

    for (name, header, keys) in groups {
        let sections: Vec<&(Option<&str>, usize, &[Item])> = base_sections.iter().filter(|s| s.0 == name).collect();
        let Some(last) = sections.last() else {
            tail.push(patch_line(header));
            for (_, lines) in &keys {
                tail.extend(lines.iter().map(|&n| patch_line(n)));
            }
            continue;
        };
        let end = last.2.last().map_or(last.1, |i| i.line);
        for (key, lines) in keys {
            let text: Vec<String> = lines.iter().map(|&n| patch_line(n)).collect();
            let mut found = sections
                .iter()
                .flat_map(|s| s.2.iter())
                .filter(|i| i.key.as_ref().map(|k| k.text.as_str()) == key)
                .map(|i| i.line);
            match found.next() {
                Some(first) => {
                    edits.insert(first, text);
                    for other in found {
                        edits.insert(other, Vec::new());
                    }
                }
                None => after.entry(end).or_default().extend(text),
            }
        }
    }

    let mut out = String::with_capacity(base.len() + patch.len());
    let put = |out: &mut String, lines: &[String]| {
        for l in lines {
            out.push_str(l);
        }
    };
    put(&mut out, after.get(&0).map(Vec::as_slice).unwrap_or_default());
    for (i, line) in base_lines.iter().enumerate() {
        let n = i + 1;
        match edits.get(&n) {
            Some(lines) => put(&mut out, lines),
            None => out.push_str(line),
        }
        if let Some(lines) = after.get(&n) {
            if !out.is_empty() && !out.ends_with(parser_rs::lines::is_break) {
                out.push_str(eol);
            }
            put(&mut out, lines);
        }
    }
    if !tail.is_empty() && !out.is_empty() && !out.ends_with(parser_rs::lines::is_break) {
        out.push_str(eol);
    }
    put(&mut out, &tail);
    out
}

#[cfg(test)]
#[path = "patch.test.rs"]
mod tests;
