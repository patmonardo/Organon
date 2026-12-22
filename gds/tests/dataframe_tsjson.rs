use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};

fn collect(columns: Value, steps: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":"dataframeCollect",
        "user":{"username":"studio"}, "databaseId":"demo",
        "program":{"columns":columns,"steps":steps}
    }))
}

#[test]
fn filter_then_project_with_plans() {
    let response = collect(
        json!([
            {"name":"id","dtype":"i64","values":[1,2,3,null]},
            {"name":"score","dtype":"f64","values":[10,25,40,null]}
        ]),
        json!([
            {"op":"filter","predicate":{"column":"score","ops":[{"op":"gt","value":20}]}},
            {"op":"select","expressions":[{"column":"id","ops":[]},
                {"column":"score","ops":[{"op":"mul","value":2}],"alias":"double"}]}
        ]),
    );
    assert_eq!(response["ok"], true, "{response}");
    let data = &response["data"];
    assert_eq!(
        data["rows"],
        json!([{"id":2,"double":50.0},{"id":3,"double":80.0}])
    );
    assert_eq!(data["columns"][0]["dtype"], "i64");
    assert_eq!(data["columns"][1]["dtype"], "f64");
    for plan in ["authored", "optimized"] {
        assert!(!data["plan"][plan].as_str().unwrap().is_empty());
    }
}

#[test]
fn nullable_columns_and_empty_result_keep_their_schema() {
    let columns = json!([
        {"name":"label","dtype":"str","values":["a",null,null]},
        {"name":"active","dtype":"bool","values":[true,false,null]}
    ]);
    let data = collect(columns.clone(), json!([]));
    assert_eq!(
        data["data"]["columns"][0],
        json!({"name":"label","dtype":"str","nulls":2,"distinct":2})
    );
    assert_eq!(
        data["data"]["rows"][1],
        json!({"label":null,"active":false})
    );
    let single = collect(
        columns.clone(),
        json!([{"op":"filter","predicate":{"column":"active","ops":[]}}]),
    );
    assert_eq!(
        single["data"]["rows"],
        json!([{"label":"a","active":true}]),
        "{single}"
    );
    let empty = collect(
        columns,
        json!([
            {"op":"filter","predicate":{"column":"active","ops":[]}},
            {"op":"filter","predicate":{"column":"label","ops":[{"op":"eq","value":"b"}]}}
        ]),
    );
    assert_eq!(empty["data"]["rows"], json!([]), "{empty}");
    assert_eq!(empty["data"]["columns"][1]["dtype"], "bool");
}

#[test]
fn rejects_invalid_inputs_at_the_kernel_boundary() {
    let a = json!({"name":"a","dtype":"i64","values":[1,2]});
    for columns in [
        json!([a, a]),
        json!([a,{"name":"b","dtype":"bool","values":[true]}]),
        json!([{"name":"id","dtype":"i64","values":[9007199254740992_i64]}]),
        json!([{"name":"__proto__","dtype":"str","values":["x"]}]),
    ] {
        assert_eq!(
            collect(columns, json!([]))["error"]["code"],
            "INVALID_DATAFRAME"
        );
    }
    for step in [
        json!({"op":"filter","predicate":{"column":"a","ops":[]}}),
        json!({"op":"select","expressions":[{"column":"missing","ops":[]}]}),
        json!({"op":"select","expressions":[{"column":"a","ops":[{"op":"div","value":0}]}]}),
        json!({"op":"select","expressions":[{"column":"a","ops":[]},{"column":"a","ops":[]}]}),
        json!({"op":"write","path":"anything"}),
    ] {
        assert_eq!(
            collect(json!([a]), json!([step]))["error"]["code"],
            "INVALID_DATAFRAME"
        );
    }
}
