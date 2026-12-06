use super::*;
use crate::parse;

fn messages(src: &str) -> Vec<(usize, String)> {
    lint(&parse(src)).into_iter().map(|d| (d.line, d.message)).collect()
}

#[test]
fn reports_section_problems() {
    let m = messages("[A]\n[]\n[a] x\n");
    assert_eq!(
        m,
        [
            (2, "empty section name".to_string()),
            (3, "duplicate section [a] (first declared at line 1; the game merges them, names in any case)".to_string()),
            (3, "'x' after the header is ignored by the game".to_string()),
        ]
    );
}

#[test]
fn reports_what_the_game_reads_otherwise() {
    let m = messages("k=1\n[S]\nx=\"open\ny=a // c\nn=3000 // ms\nName = 3\n");
    assert_eq!(
        m,
        [
            (1, "key 'k' is outside of any [section]: the game drops it".to_string()),
            (3, "unterminated string: missing closing '\"'".to_string()),
            (4, "'a // c': to the game, '//' after a value is part of it (a comment only starts a line)".to_string()),
            (6, "key 'Name ': the game looks it up with its spaces, so 'Name' isn't found".to_string()),
        ]
    );
    // Our text forms drop the comment.
    assert!(lint(&crate::parse_text("[S]\ny=a // c\n")).is_empty());
    // A link's `//` is meant; one after it isn't.
    assert!(messages("[S]\nUPKEEP=Полная информация: |cffffcc00http://xgm.ru/forum|r\n").is_empty());
    assert_eq!(messages("[S]\nu=http://a.b // c\n").len(), 1);
}

#[test]
fn repeated_keys_and_keys_of_spaces_are_fine() {
    assert!(messages("[S]\nk=1\nk=2\n  =3").is_empty());
}
