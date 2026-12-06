use super::*;

fn at(src: &str, line: usize, col: usize) -> Option<(T, Modifiers, usize)> {
    semantic_tokens_as(src, crate::Reading::Text)
        .into_iter()
        .find(|t| t.line == line && t.start_col == col)
        .map(|t| (t.ty, t.mods, t.end_col))
}

#[test]
fn classifies_line_roles() {
    let src = "// c\n[Sec]\nKey=1,0.5,\"q\",text // tail\nF=~Player,WESTRING_X,TRIGSTR_001";
    let decl = Modifiers::of(&[M::Declaration]);
    assert_eq!(at(src, 1, 1), Some((T::Comment, Modifiers::NONE, 5)));
    assert_eq!(at(src, 2, 2), Some((T::Namespace, decl, 5)));
    assert_eq!(at(src, 3, 1), Some((T::Property, decl, 4)));
    assert_eq!(at(src, 3, 4), Some((T::Operator, Modifiers::NONE, 5)));
    assert_eq!(at(src, 3, 5).map(|t| t.0), Some(T::Number));
    assert_eq!(at(src, 3, 7).map(|t| t.0), Some(T::Number));
    assert_eq!(at(src, 3, 11), Some((T::String, Modifiers::NONE, 14)));
    assert_eq!(at(src, 3, 15), Some((T::String, Modifiers::NONE, 19)));
    assert_eq!(at(src, 3, 20).map(|t| t.0), Some(T::Comment));
    assert_eq!(at(src, 4, 3).map(|t| t.0), Some(T::Parameter));
    let readonly = Modifiers::of(&[M::Readonly]);
    assert_eq!(at(src, 4, 11), Some((T::Variable, readonly, 21)));
    assert_eq!(at(src, 4, 22), Some((T::Variable, readonly, 33)));
}

#[test]
fn as_the_game_reads_a_comment_after_a_value_is_text() {
    let src = "[Sec]\nKey=text // tail";
    let last = semantic_tokens(src).into_iter().last().unwrap();
    assert_eq!((last.ty, last.start_col, last.end_col), (T::String, 5, 17));
}

#[test]
fn brackets_commas_and_junk_are_not_tokens() {
    let toks = semantic_tokens("[A]\nk=a,b\njunk");
    assert_eq!(toks.len(), 5); // A, k, =, a, b
}

#[test]
fn encodes_for_the_editor() {
    // `[S]`: one token at char 1, length 1, namespace + declaration.
    let data = encoded_semantic_tokens("[S]");
    assert_eq!(data, [0, 1, 1, T::Namespace.index(), M::Declaration.bit()]);
}

#[test]
fn a_values_markup_is_highlighted() {
    let src = "[Errors]\nGold=|cffffcc00%d|r gold\nQ=\"%s|n\"\n";
    let got: Vec<(usize, usize, usize, T)> = semantic_tokens(src).iter().filter(|t| t.line > 1).map(|t| (t.line, t.start_col, t.end_col, t.ty)).collect();
    assert_eq!(
        got,
        vec![
            (2, 1, 5, T::Property),
            (2, 5, 6, T::Operator),
            (2, 6, 16, T::Keyword),
            (2, 16, 18, T::Parameter),
            (2, 18, 20, T::Keyword),
            (2, 20, 25, T::String),
            (3, 1, 2, T::Property),
            (3, 2, 3, T::Operator),
            (3, 3, 4, T::String),
            (3, 4, 6, T::Parameter),
            (3, 6, 8, T::Keyword),
            (3, 8, 9, T::String),
        ]
    );
}
