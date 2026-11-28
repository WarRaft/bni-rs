use super::patch;

#[test]
fn a_key_is_replaced_where_it_was() {
    let base = "[A]\na=1\nb=2\nc=3\n";
    assert_eq!(patch(base, "[A]\nb=20\n"), "[A]\na=1\nb=20\nc=3\n");
}

#[test]
fn a_new_key_goes_to_the_end_of_its_section() {
    let base = "[A]\na=1\n\n// next\n[B]\nb=2\n";
    assert_eq!(patch(base, "[A]\nz=9\n"), "[A]\na=1\nz=9\n\n// next\n[B]\nb=2\n");
}

#[test]
fn a_new_section_goes_to_the_end() {
    assert_eq!(patch("[A]\na=1", "// mine\n[C]\nc=3\n"), "[A]\na=1\n[C]\nc=3\n");
}

#[test]
fn every_line_of_a_repeated_key_is_replaced() {
    // TriggerStrings.txt: a name, then a format, then a hint.
    let base = "[TriggerActionStrings]\nX=Old\nX=Old ~a\nXHint=old\nY=Y\nY=Y\n";
    let out = patch(base, "[TriggerActionStrings]\nX=New\nX=New ~a,~b\n");
    assert_eq!(out, "[TriggerActionStrings]\nX=New\nX=New ~a,~b\nXHint=old\nY=Y\nY=Y\n");
}

#[test]
fn a_repeated_section_is_one() {
    let base = "[A]\na=1\n[B]\n[A]\nb=2\na=3\n";
    let out = patch(base, "[A]\na=10\nn=1\n[A]\nm=2\n");
    // `a`'s first line takes the patch's, its second goes; new keys after
    // the last `[A]`'s items.
    assert_eq!(out, "[A]\na=10\n[B]\n[A]\nb=2\nn=1\nm=2\n");
}

#[test]
fn keys_compare_as_written() {
    // UMSWE has keys of spaces only: `  ` isn't ` `.
    let base = "[A]\n =one\n  =two\n";
    assert_eq!(patch(base, "[A]\n  =TWO\n"), "[A]\n =one\n  =TWO\n");
}

#[test]
fn items_before_the_first_header() {
    assert_eq!(patch("a=1\n[A]\n", "a=2\nb=3\n"), "a=2\nb=3\n[A]\n");
    assert_eq!(patch("[A]\n", "b=3\n"), "b=3\n[A]\n");
}

#[test]
fn the_base_keeps_its_line_breaks() {
    let base = "[A]\r\na=1\r\n";
    assert_eq!(patch(base, "\u{feff}[A]\na=2\nb=3\n[B]\nc=4"), "[A]\r\na=2\r\nb=3\r\n[B]\r\nc=4\r\n");
}

#[test]
fn an_empty_section_gets_its_new_keys_after_the_header() {
    assert_eq!(patch("[A]\n[B]\nb=1\n", "[A]\na=1\n"), "[A]\na=1\n[B]\nb=1\n");
}

#[test]
fn nothing_to_patch() {
    let base = "[A]\na=1\n";
    assert_eq!(patch(base, ""), base);
    assert_eq!(patch(base, "// only a comment\n\n"), base);
    assert_eq!(patch("", "[A]\na=1\n"), "[A]\na=1\n");
}

#[test]
fn a_lone_carriage_return_ends_a_line() {
    // As every line break (`parser_rs::lines`): the base's own kept.
    assert_eq!(patch("[A]\ra=1\rb=2\r", "[A]\nb=20\n"), "[A]\ra=1\rb=20\n");
}
