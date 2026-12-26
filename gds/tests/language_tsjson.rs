use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};

fn language(method: &str, program: Value) -> Value {
    let op = format!("language.{method}");
    let reply = ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":op, "program":program,
        "user":{"username":"studio"}, "databaseId":"demo"
    }));
    assert_eq!(reply["op"], op);
    reply
}

fn parse(grammar: &str, words: &str) -> Value {
    language(
        "parse",
        json!({"grammar":grammar,"tokens":words.split_whitespace().collect::<Vec<_>>()}),
    )
}

#[test]
fn token_spans_address_original_utf8() {
    let answer = language("tokenize", json!({"text":" Ça va?"}));
    assert_eq!(
        answer["data"]["tokens"],
        json!([
            {"text":"Ça","start":1,"end":4},
            {"text":"va","start":5,"end":7},
            {"text":"?","start":7,"end":8},
        ]),
        "{answer}"
    );
}

#[test]
fn readings_require_agreement_and_complete_input() {
    let grammar = "Clause[N=?n] -> Name[N=?n] Verb[N=?n]\nName[N=singular] -> 'it'\nVerb[N=plural] -> 'go'\nVerb[N=singular] -> 'goes'";
    let answer = parse(grammar, "it goes");
    assert_eq!(
        answer["data"]["readings"][0]["features"],
        json!({"N":"singular","TYPE":"Clause"}),
        "{answer}"
    );
    for words in ["it go", "it goes again", "it"] {
        assert_eq!(parse(grammar, words)["data"]["readings"], json!([]));
    }
}

#[test]
fn alternatives_keep_their_own_bindings() {
    let answer = parse(
        "Q[ID=?x] -> N[ID=?x]\nN[ID=1] -> 'one'\nN[ID=2] -> 'one'",
        "one",
    );
    let readings = answer["data"]["readings"].as_array().unwrap();
    assert_eq!(readings.len(), 2);
    assert_eq!(readings[0]["features"]["ID"], 1);
    assert_eq!(readings[1]["features"]["ID"], 2);
}

#[test]
fn invalid_or_unbounded_grammars_return_errors() {
    for grammar in [
        "A -> A",
        "A[X=[Y=1]] -> 'a'",
        "A[TYPE=X] -> 'a'",
        "A[X=1,X=2] -> 'a'",
        "A[X=?x] -> 'a'",
        "",
    ] {
        let answer = parse(grammar, "a");
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(answer["error"]["code"], "INVALID_LANGUAGE", "{answer}");
    }
}
