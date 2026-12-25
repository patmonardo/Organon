use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};

fn index(documents: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":"logicframeCorpusWordIndex", "program":{"documents":documents},
        "user":{"username":"studio"}, "databaseId":"demo"
    }))
}

#[test]
fn preserves_repeated_words_documents_empty_rows_and_unicode_spans() {
    let answer = index(json!(["Ça, ça!", "", "Ça, ça!", "Bach"]));
    assert_eq!(
        answer["data"],
        json!({
            "terms":["ça","bach"],
            "positions":[[0,0,3,0,5,8],[],[0,0,3,0,5,8],[1,0,4]]
        }),
        "{answer}"
    );
}

#[test]
fn refuses_empty_and_oversized_inputs() {
    for documents in [json!([]), json!(["x".repeat(4097)])] {
        assert_eq!(index(documents)["error"]["code"], "INVALID_CORPUS");
    }
}
