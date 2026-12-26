use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};

fn collect(columns: Value, steps: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":"dataframe.collect",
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
fn windows_keep_arrival_order_but_use_the_population_at_projection_time() {
    let columns = json!([
        {"name":"event","dtype":"i64","values":[102,203,101,201,103,202]},
        {"name":"run","dtype":"str","values":["red","blue","red","blue","red","blue"]},
        {"name":"tick","dtype":"i64","values":[2,3,1,1,3,2]},
        {"name":"signal","dtype":"i64","values":[12,4,20,8,4,6]}
    ]);
    let keep =
        json!({"op":"filter","predicate":{"column":"event","ops":[{"op":"ne","value":101}]}});
    let window = json!({"op":"select","expressions":[
        {"column":"event","ops":[]},
        {"input":{"column":"signal","ops":[]},"window":{"op":"mean","by":"run"},"alias":"run_mean"},
        {"input":{"column":"event","ops":[]},"window":{"op":"shift","by":"run","order":"tick","periods":1},"alias":"previous_event"}
    ]});
    let after = collect(columns.clone(), json!([window, keep]));
    let before = collect(columns, json!([keep, window]));
    for result in [&after, &before] {
        assert_eq!(result["ok"], true, "{result}");
        let rows = result["data"]["rows"].as_array().unwrap();
        assert_eq!(
            rows.iter()
                .map(|r| r["event"].as_i64().unwrap())
                .collect::<Vec<_>>(),
            [102, 203, 201, 103, 202]
        );
        assert_eq!(
            rows[1],
            json!({"event":203,"run_mean":6.0,"previous_event":202})
        );
        assert_eq!(rows[2]["previous_event"], Value::Null);
        assert_eq!(result["data"]["columns"][1]["dtype"], "f64");
        assert_eq!(result["data"]["columns"][2]["dtype"], "i64");
    }
    assert_eq!(
        after["data"]["rows"][0],
        json!({"event":102,"run_mean":12.0,"previous_event":101})
    );
    assert_eq!(
        before["data"]["rows"][0],
        json!({"event":102,"run_mean":8.0,"previous_event":null})
    );
}

#[test]
fn window_counts_ignore_nulls_and_empty_groups_have_no_mean() {
    let columns = json!([
        {"name":"key","dtype":"str","values":[null,"b",null]},
        {"name":"x","dtype":"f64","values":[2.0,null,null]}
    ]);
    let window = json!({"op":"select","expressions":[
        {"input":{"column":"x","ops":[]},"window":{"op":"count","by":"key"},"alias":"n"},
        {"input":{"column":"x","ops":[{"op":"mul","value":2}]},"window":{"op":"mean","by":"key"}}
    ]});
    let response = collect(columns.clone(), json!([window]));
    assert_eq!(
        response["data"]["rows"],
        json!([{"n":1,"x":4.0},{"n":0,"x":null},{"n":1,"x":4.0}]),
        "{response}"
    );
    assert_eq!(response["data"]["columns"][0]["dtype"], "i64");
    let empty = collect(
        columns,
        json!([
            {"op":"filter","predicate":{"column":"x","ops":[{"op":"gt","value":10}]}},window
        ]),
    );
    assert_eq!(empty["data"]["rows"], json!([]), "{empty}");
    assert_eq!(empty["data"]["columns"][1]["dtype"], "f64");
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
        json!({"op":"select","expressions":[{"input":{"column":"a","ops":[]},"window":{"op":"mean","by":"missing"}}]}),
        json!({"op":"select","expressions":[{"input":{"column":"a","ops":[{"op":"gt","value":0}]},"window":{"op":"mean","by":"a"}}]}),
        json!({"op":"select","expressions":[{"input":{"column":"a","ops":[]},"window":{"op":"shift","by":"a","order":"a","periods":1001}}]}),
        json!({"op":"select","expressions":[{"input":{"column":"a","ops":[]},"window":{"op":"shift","by":"a","order":"missing","periods":1}}]}),
        json!({"op":"write","path":"anything"}),
    ] {
        assert_eq!(
            collect(json!([a]), json!([step]))["error"]["code"],
            "INVALID_DATAFRAME"
        );
    }
}
