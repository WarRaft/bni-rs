use super::*;
use crate::parse;

#[test]
fn renders_sections_items_and_fields() {
    let tree = render_tree(&crate::parse_text("top=x\n[S]\nk=1,,a\"b\"\nx=\"open\n[T]"));
    let expected = "\
Document
├─ Preamble
│  └─ Item top
│     └─ Text x
├─ Section [S]
│  ├─ Item k
│  │  ├─ Int 1
│  │  ├─ Empty
│  │  └─ Field
│  │     ├─ Text a
│  │     └─ Quoted \"b\"
│  └─ Item x
│     └─ Quoted \"open (unterminated)
└─ Section [T]
";
    assert_eq!(tree, expected);
}

#[test]
fn renders_dot() {
    assert!(render_dot(&parse("[S]\nk=1")).starts_with("digraph"));
}
