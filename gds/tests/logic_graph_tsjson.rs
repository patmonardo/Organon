use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};

fn collect(op: &str, program: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":op, "program":program,
        "user":{"username":"studio"}, "databaseId":"demo"
    }))
}

#[test]
fn logic_frame_reproduces_the_feature_interpretation_and_changes_with_the_threshold() {
    let mut input = json!({
        "documents":["café","judgment"], "threshold":7,
        "formulas":["all x.Long(x)", "exists x.Long(x)"]
    });
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures.old/collections/dataset/logicframe/dataset_lf_logic_feature_fol.json"
    ))
    .unwrap();
    let result = collect("logicframe.collect", input.clone());
    assert_eq!(result["data"], expected, "{result}");
    input["threshold"] = json!(8);
    let none = collect("logicframe.collect", input.clone());
    assert_eq!(none["data"]["claims"][1]["truth"], false);
    input["formulas"] = json!(["all x.Other(x)"]);
    assert_eq!(
        collect("logicframe.collect", input)["error"]["code"],
        "INVALID_LOGICFRAME"
    );
}

#[test]
fn graph_frame_preserves_parallel_edges_and_original_ids_in_a_typed_stream() {
    let mut input = json!({
        "snapshot":{"nodes":[42,7,11], "relationships":[
            {"source":42,"target":7,"type":"A"},
            {"source":7,"target":42,"type":"B"},
            {"source":42,"target":7,"type":"A"}
        ]},
        "relationshipTypes":["A"]
    });
    let edge = json!({"sourceNodeId":42,"targetNodeId":7,"relationshipType":"A"});
    let result = collect("graphframe.collect", input.clone());
    assert_eq!(
        result["data"],
        json!({"nodeCount":3,"rows":[edge,edge]}),
        "{result}"
    );
    input["relationshipTypes"] = json!(["unknown"]);
    assert_eq!(
        collect("graphframe.collect", input.clone())["data"]["rows"],
        json!([])
    );
    input["relationshipTypes"] = json!([]);
    assert_eq!(
        collect("graphframe.collect", input.clone())["data"]["rows"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    input["snapshot"]["nodes"] = json!([42, 11]);
    assert_eq!(
        collect("graphframe.collect", input)["error"]["code"],
        "INVALID_GRAPHFRAME"
    );
}
