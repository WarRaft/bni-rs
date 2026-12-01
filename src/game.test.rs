use super::*;

/// Each file of `test/game` read as Game.dll 1.26a read it
/// (`expected.json`: `wc3-run ini`'s answers, every section and key the
/// text could name, in three cases; `cases.py`, `run.py` make them).
#[test]
fn every_case_as_the_game_read_it() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test/game");
    let expected: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("expected.json")).unwrap()).unwrap();
    let mut wrong = Vec::new();
    for (case, queries) in expected.as_object().unwrap() {
        let table = read(&std::fs::read(dir.join(format!("{case}.txt"))).unwrap());
        for (q, want) in queries.as_object().unwrap() {
            let (s, k) = q.split_once(':').unwrap();
            let want: Option<Vec<String>> = want.as_array().map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect());
            let got = table.values(s, k).map(|v| v.to_vec());
            if got != want {
                wrong.push(format!("{case} {q:?}: the game {want:?}, ours {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
