use super::*;

#[test]
fn parses_sections_and_items() {
    let doc = Parser::parse_str("top=1\n[A]\nx=1,two\n\n// c\n[B]\ny=");
    assert_eq!(doc.preamble.len(), 1);
    let names: Vec<_> = doc.sections.iter().map(|s| s.name.text.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
    let x = &doc.sections[0].items[0];
    assert_eq!(x.key.as_ref().unwrap().text, "x");
    assert_eq!(x.value_text(), "1,two");
    assert_eq!(x.fields[0].parts[0].kind, ValueKind::Int(1));
    assert!(doc.sections[1].items[0].fields.is_empty());
    assert!(doc.errors.is_empty());
}

#[test]
fn fields_as_the_game_splits_them() {
    let fields = |v: &str| -> Vec<String> { Parser::parse_str(&format!("[S]\nk={v}")).sections[0].items[0].fields.iter().map(Field::text).collect() };
    assert_eq!(fields(",a,,b,"), ["", "a", "", "b"]);
    assert_eq!(fields(","), [""]);
    assert_eq!(fields("\"a\",,b"), ["a", "", "b"]);
    assert_eq!(fields("\"e\"f"), ["e", "f"]);
    assert_eq!(fields("a\"b, c\"d"), ["a\"b", " c\"d"]);
    let doc = Parser::parse_str("[S]\nk=,a,,b,");
    let spans: Vec<(usize, usize)> = doc.sections[0].items[0].fields.iter().map(|f| (f.span.start_col, f.span.end_col)).collect();
    assert_eq!(spans, [(3, 3), (4, 5), (6, 6), (7, 8)]);
}

#[test]
fn malformed_lines_are_errors_and_parsing_goes_on() {
    let doc = Parser::parse_str("[S]\nno equals here\n[T] trailing\n[U\nk=v");
    let errors: Vec<_> = doc.errors.iter().map(|e| (e.line, e.col, e.end_col)).collect();
    assert_eq!(errors, [(2, 1, 15), (4, 1, 3)]);
    assert!(doc.errors[0].message.contains("a line without '=', which the game skips"), "{}", doc.errors[0].message);
    assert!(doc.errors[1].message.contains("a section header without ']'"), "{}", doc.errors[1].message);
    // `[U` is no header: `k` is [T]'s, and `trailing` what the game ignores.
    assert_eq!(doc.sections.len(), 2);
    assert_eq!(doc.sections[1].ignored.as_ref().unwrap().text, "trailing");
    assert_eq!(doc.sections[1].items[0].value_text(), "v");
}

#[test]
fn looks_up_sections_and_repeated_keys() {
    let doc = Parser::parse_str("[S]\nk=1\nk=\"two\"");
    let s = doc.section("S").unwrap();
    let values: Vec<String> = s.get("k").map(Item::value_text).collect();
    assert_eq!(values, ["1", "two"]);
    assert!(doc.section("s").is_none());
}

#[test]
fn raw_values_are_the_rest_of_the_line() {
    let src = "[s]\nraw=a, \"b // c\nplain=a, \"b\"\n";
    let doc = crate::parse_with(src, &|k| k == "raw");
    let items = &doc.sections[0].items;
    assert_eq!(items[0].fields.len(), 1);
    assert_eq!(items[0].value_text(), "a, \"b // c");
    assert_eq!(items[1].fields.len(), 2);
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    // Without it, the unclosed quote is text to the end of the line.
    assert_eq!(crate::parse_text(src).sections[0].items[0].fields.len(), 2);
}

#[test]
fn a_lone_carriage_return_ends_a_line() {
    let doc = crate::parse("[A]\ra=1\r[B]\rb=2");
    let lines: Vec<usize> = doc.sections.iter().map(|s| s.line).collect();
    assert_eq!(lines, [1, 3]);
    assert_eq!(doc.sections[1].items.len(), 1);
}
