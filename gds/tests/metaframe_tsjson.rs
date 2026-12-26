use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};

fn program() -> Value {
    json!({
        "columns":[{"name":"token","dtype":"str","values":["rūpa","judgment","syllogism",null]}],
        "model":{"id":"terms","pos":"noun"},
        "features":[
            {"name":"size","expr":{"len_chars":"token"}},
            {"name":"long","expr":{"column":"size","ops":[{"op":"gt","value":7}]}},
            {"name":"missing","expr":{"len_chars":"lemma"}},
            {"name":"verbal","expr":{"len_chars":"token"},"pos":"verb"}
        ],
        "plan":{"select_where":"long","project":["token","size"]}
    })
}

fn collect(program: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":"metaframe.collect", "program":program,
        "user":{"username":"studio"}, "databaseId":"demo"
    }))
}

#[test]
fn admission_and_appearance_come_from_the_same_plan() {
    let response = collect(program());
    assert_eq!(response["ok"], true, "{response}");
    let result = &response["data"];
    assert_eq!(result["admitted"], json!(["size", "long"]));
    assert_eq!(result["refused"][0]["reason"], "unrealizable");
    assert_eq!(result["refused"][1]["reason"], "contradicts-essence");
    assert_eq!(
        result["table"]["rows"],
        json!([{"token":"judgment","size":8},{"token":"syllogism","size":9}])
    );
    for plan in ["authored", "optimized"] {
        assert!(result["table"]["plan"][plan]
            .as_str()
            .is_some_and(|s| !s.is_empty()));
    }
}

#[test]
fn changing_only_the_model_changes_admission() {
    let mut p = program();
    p["model"]["pos"] = json!("verb");
    p["plan"] = json!({"project":["verbal"]});
    let response = collect(p);
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(
        response["data"]["table"]["rows"],
        json!([{"verbal":4},{"verbal":8},{"verbal":9},{"verbal":null}])
    );
}

#[test]
fn reject_invalid_or_unavailable_projections_and_overwrites() {
    for (path, value) in [
        ("/features/0/name", json!("token")),
        (
            "/features/0/expr",
            json!({"len_chars":"token","file":"/tmp"}),
        ),
        ("/plan/project", json!(["missing"])),
        ("/plan/select_where", json!("size")),
        ("/features/1/expr/ops/0/op", json!("eval")),
        ("/model/pos", json!("unknown")),
    ] {
        let mut p = program();
        *p.pointer_mut(path).unwrap() = value;
        let response = collect(p);
        assert_eq!(response["ok"], false, "{path}: {response}");
    }
}
