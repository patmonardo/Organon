use gds::applications::services::ApplicationServer;
use serde_json::{json, Value};

fn program() -> Value {
    json!({
        "nodes":[
            {"name":"id","dtype":"str","values":["t1","t2","run"]},
            {"name":"label","dtype":"str","values":["Token","Token","Lemma"]},
            {"name":"form","dtype":"str","values":["runs","ran","run"]},
            {"name":"count","dtype":"i64","values":[3,null,1]}
        ],
        "links":[
            {"name":"id","dtype":"str","values":["a","b","c"]},
            {"name":"source","dtype":"str","values":["t1","t1","t2"]},
            {"name":"target","dtype":"str","values":["run","run","run"]},
            {"name":"kind","dtype":"str","values":["HAS_LEMMA","HAS_LEMMA","HAS_LEMMA"]}
        ],
        "path":{"start":{"variable":"t","label":"Token"},"links":[
            {"direction":"outgoing","variable":"r","kind":"HAS_LEMMA","target":{"variable":"m","label":"Lemma"}}
        ]},
        "returns":[
            {"variable":"t","property":"form","alias":"token"},
            {"variable":"r","property":"id","alias":"link"},
            {"variable":"m","property":"form","alias":"lemma"}
        ]
    })
}

fn collect(program: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":"baseframeCollect", "program":program,
        "user":{"username":"studio"}, "databaseId":"demo"
    }))
}

#[test]
fn parallel_links_keep_distinct_identities_and_plans() {
    let response = collect(program());
    assert_eq!(response["ok"], true, "{response}");
    let output = &response["data"];
    let table = &output["table"];
    let rows = table["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (i, row) in rows.iter().enumerate() {
        let ids = &output["bindings"][i];
        assert_eq!(row["link"], ids["r"]);
        assert_eq!(row["lemma"], "run");
        assert_eq!(row["token"], if ids["t"] == "t1" { "runs" } else { "ran" });
    }
    for key in ["authored", "optimized"] {
        assert!(!table["plan"][key].as_str().unwrap().is_empty());
    }
}

#[test]
fn traversal_can_revisit_a_node_but_cannot_reuse_a_link() {
    let mut p = program();
    p["path"]["start"]["identity"] = json!("t1");
    p["path"]["links"].as_array_mut().unwrap().push(json!({
        "direction":"incoming","variable":"s","kind":"HAS_LEMMA","target":{"variable":"t"}
    }));
    let response = collect(p);
    let bindings = response["data"]["bindings"].as_array().unwrap();
    assert_eq!(bindings.len(), 2);
    for row in bindings {
        assert_eq!(row["t"], "t1");
        assert_ne!(row["r"], row["s"]);
    }
}

#[test]
fn node_match_preserves_nullable_properties_and_empty_schema() {
    let mut p = program();
    p["links"] = json!([]);
    p["path"]["links"] = json!([]);
    p["returns"] = json!([{"variable":"t","property":"count","alias":"n"}]);
    let result = collect(p.clone());
    assert_eq!(
        result["data"]["table"]["columns"][0]["nulls"], 1,
        "{result}"
    );
    p["path"]["start"]["label"] = json!("Missing");
    let empty = collect(p);
    assert_eq!(empty["data"]["table"]["rows"], json!([]));
    assert_eq!(empty["data"]["table"]["columns"][0]["dtype"], "i64");
    assert_eq!(empty["data"]["bindings"], json!([]));
}

#[test]
fn rejects_invalid_graphs_and_patterns_without_agent_validation() {
    for (pointer, value) in [
        ("/links/2/values/0", json!("absent")),
        ("/nodes/0/values/0", json!("t2")),
        ("/returns/0/property", json!("unknown")),
        ("/returns/0/alias", json!("lemma")),
        ("/path/links/0/target/variable", json!("r")),
        ("/path/links/0/direction", json!("write")),
    ] {
        let mut p = program();
        *p.pointer_mut(pointer).unwrap() = value;
        let reply = collect(p);
        assert_eq!(
            reply["error"]["code"], "INVALID_BASEFRAME",
            "{pointer} {reply}"
        );
    }
}
