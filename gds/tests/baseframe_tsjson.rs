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
        "facade":"collections", "op":"baseframe.collect", "program":program,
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
fn where_compares_bound_nodes_and_links_without_losing_parallel_paths() {
    let mut p = program();
    p["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"weight","dtype":"f64","values":[3,3,1]}));
    p["path"]["where"] = json!([
        {"left":{"variable":"t","property":"count"},"op":"=","right":{"variable":"r","property":"weight"}},
        {"left":{"variable":"t","property":"count"},"op":">","right":{"variable":"m","property":"count"}},
        {"left":{"variable":"r","property":"kind"},"op":"<>","right":"OTHER"}
    ]);
    let result = collect(p.clone());
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(
        result["data"]["bindings"],
        json!([
            {"t":"t1","r":"a","m":"run"}, {"t":"t1","r":"b","m":"run"}
        ])
    );
    p["path"]["where"][0]["op"] = json!("<>");
    let empty = collect(p);
    assert_eq!(empty["data"]["bindings"], json!([]), "{empty}");
    assert_eq!(empty["data"]["table"]["columns"][0]["name"], "token");
}

#[test]
fn where_checks_null_equality_and_uses_numeric_ordering() {
    let mut p = program();
    p["path"]["links"] = json!([]);
    p["returns"] = json!([{"variable":"t","property":"id","alias":"id"}]);
    for (op, rhs, expected) in [
        ("=", json!(null), json!([{"id":"t2"}])),
        ("<>", json!(null), json!([{"id":"t1"}])),
        (
            "=",
            json!({"variable":"t","property":"count"}),
            json!([{"id":"t1"},{"id":"t2"}]),
        ),
        (">", json!(2.5), json!([{"id":"t1"}])),
        (">=", json!(3), json!([{"id":"t1"}])),
        ("<", json!(3), json!([])),
        ("<=", json!(3), json!([{"id":"t1"}])),
    ] {
        p["path"]["where"] =
            json!([{"left":{"variable":"t","property":"count"},"op":op,"right":rhs}]);
        let result = collect(p.clone());
        assert_eq!(
            result["data"]["table"]["rows"], expected,
            "{op} {rhs} {result}"
        );
    }
}

#[test]
fn where_rejects_invalid_fields_operators_types_and_excess_terms() {
    let mut p = program();
    let valid = json!({"left":{"variable":"t","property":"count"},"op":"=","right":3});
    for (op, right) in [
        ("==", json!(3)),
        (">", json!(null)),
        ("=", json!("3")),
        ("=", json!(true)),
        ("=", json!({"variable":"m","property":"id"})),
        ("=", json!({"variable":"missing","property":"count"})),
        ("=", json!({"variable":"m","property":"missing"})),
        (
            "=",
            json!({"variable":"m","property":"count","alias":"bad"}),
        ),
    ] {
        p["path"]["where"] = json!([{"left":valid["left"],"op":op,"right":right}]);
        let result = collect(p.clone());
        assert_eq!(
            result["error"]["code"], "INVALID_BASEFRAME",
            "{op} {right} {result}"
        );
    }
    p["path"]["where"] = json!(vec![valid; 9]);
    assert_eq!(collect(p)["error"]["code"], "INVALID_BASEFRAME");
}

#[test]
fn distinct_orders_tuples_then_limits_groups_with_all_their_paths() {
    let mut p = program();
    p["returns"].as_array_mut().unwrap().remove(1);
    p["distinct"] = json!(true);
    p["orderBy"] = json!([{"key":"lemma","descending":false},{"key":"token","descending":true}]);
    p["limit"] = json!(1);
    let first = collect(p.clone());
    assert_eq!(first["ok"], true, "{first}");
    assert_eq!(
        first["data"]["table"]["rows"],
        json!([{"token":"runs","lemma":"run"}])
    );
    assert_eq!(
        first["data"]["bindings"],
        json!([[
            {"t":"t1","r":"a","m":"run"},{"t":"t1","r":"b","m":"run"}
        ]])
    );
    p["orderBy"][1] = json!({"key":{"variable":"t","property":"form"},"descending":false});
    let reversed = collect(p.clone());
    assert_eq!(
        reversed["data"]["bindings"],
        json!([[{"t":"t2","r":"c","m":"run"}]]),
        "{reversed}"
    );
    p["limit"] = json!(0);
    let empty = collect(p);
    assert_eq!(empty["data"]["table"]["rows"], json!([]), "{empty}");
    assert_eq!(empty["data"]["bindings"], json!([]));
    assert_eq!(empty["data"]["table"]["columns"][0]["name"], "token");
}

#[test]
fn sorting_by_hidden_fields_keeps_ties_nulls_and_bindings_aligned() {
    let mut p = program();
    p["orderBy"] = json!([{"key":{"variable":"t","property":"count"},"descending":false}]);
    for (descending, expected) in [(false, ["c", "a", "b"]), (true, ["a", "b", "c"])] {
        p["orderBy"][0]["descending"] = json!(descending);
        let reply = collect(p.clone());
        assert_eq!(reply["ok"], true, "{reply}");
        for (i, id) in expected.iter().enumerate() {
            assert_eq!(reply["data"]["bindings"][i]["r"], *id);
            assert_eq!(reply["data"]["table"]["rows"][i]["link"], *id);
        }
    }
    p["limit"] = json!(1);
    assert_eq!(
        collect(p.clone())["data"]["bindings"],
        json!([{"t":"t1","r":"a","m":"run"}])
    );
    p["distinct"] = json!(true);
    assert_eq!(collect(p)["error"]["code"], "INVALID_BASEFRAME");
}

#[test]
fn invalid_modifiers_are_rejected_without_the_agent() {
    for (key, value) in [
        ("limit", json!(-1)),
        ("limit", json!(1.5)),
        ("limit", json!(4294967296_u64)),
        ("distinct", json!("true")),
        ("orderBy", json!([])),
        ("orderBy", json!([{"key":"unknown","descending":true}])),
        (
            "orderBy",
            json!([{"key":{"variable":"bad","property":"id"},"descending":false}]),
        ),
        (
            "orderBy",
            json!(vec![json!({"key":"token","descending":false}); 33]),
        ),
    ] {
        let mut p = program();
        p[key] = value;
        let reply = collect(p);
        assert_eq!(reply["error"]["code"], "INVALID_BASEFRAME", "{reply}");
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

// A chain with a single path from n0. The join bound depends on reachability,
// even when the inline Link table is much larger than the result.
fn chain(size: usize, hops: usize) -> Value {
    let names: Vec<_> = (0..=size).map(|i| format!("n{i}")).collect();
    let links: Vec<_> = (0..hops)
        .map(|i| {
            json!({
                "direction":"outgoing","variable":format!("r{i}"),"kind":"NEXT",
                "target":{"variable":format!("v{}",i+1)}
            })
        })
        .collect();
    json!({
        "nodes":[
            {"name":"id","dtype":"str","values":names},
            {"name":"label","dtype":"str","values":vec!["Entry";size+1]}
        ],
        "links":[
            {"name":"id","dtype":"str","values":(0..size).map(|i|format!("e{i}")).collect::<Vec<_>>()},
            {"name":"source","dtype":"str","values":names[..size]},
            {"name":"target","dtype":"str","values":names[1..]},
            {"name":"kind","dtype":"str","values":vec!["NEXT";size]}
        ],
        "path":{"start":{"variable":"v0","identity":"n0"},"links":links},
        "returns":[{"variable":format!("v{hops}"),"property":"id","alias":"end"}]
    })
}

#[test]
fn sparse_fixed_walks_scale_to_the_inline_table_and_depth_limits() {
    let response = collect(chain(999, 8));
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["data"]["table"]["rows"], json!([{"end":"n8"}]));
    let bindings = &response["data"]["bindings"][0];
    for i in 0..8 {
        assert_eq!(bindings[format!("r{i}")], format!("e{i}"));
        assert_eq!(bindings[format!("v{i}")], format!("n{i}"));
    }
    assert_eq!(bindings["v8"], "n8");
    let denied = collect(chain(10, 9));
    assert_eq!(denied["error"]["code"], "INVALID_BASEFRAME");
    assert!(denied["error"]["message"]
        .as_str()
        .unwrap()
        .contains("8 hops"));
}

#[test]
fn reverse_fanout_is_budgeted_before_reuse_or_later_hops_can_hide_it() {
    let mut p = chain(40, 3);
    p["links"][2]["values"] = json!(vec!["n40"; 40]);
    p["path"]["links"][1]["direction"] = json!("incoming");
    // Unpinned, 40 x 40 pairs meet at n40. A later step cannot rescue the join.
    p["path"]["start"] = json!({"variable":"v0"});
    let denied = collect(p.clone());
    assert_eq!(denied["error"]["code"], "INVALID_BASEFRAME", "{denied}");
    assert!(denied["error"]["message"]
        .as_str()
        .unwrap()
        .contains("hop 2 exceeds"));
    let mut late = p.clone();
    late["limit"] = json!(1);
    late["distinct"] = json!(true);
    late["path"]["where"] =
        json!([{"left":{"variable":"v2","property":"id"},"op":"=","right":"n7"}]);
    assert!(collect(late)["error"]["message"]
        .as_str()
        .unwrap()
        .contains("hop 2 exceeds"));
    // Pinning the start leaves 40 candidates, 39 after Link uniqueness.
    p["path"]["start"]["identity"] = json!("n0");
    p["path"]["links"].as_array_mut().unwrap().pop();
    p["returns"][0]["variable"] = json!("v2");
    let accepted = collect(p);
    let bindings = accepted["data"]["bindings"].as_array().unwrap();
    assert_eq!(bindings.len(), 39);
    for row in bindings {
        assert_eq!(row["r0"], "e0");
        assert_ne!(row["r1"], "e0");
    }
}

#[test]
fn target_constraints_narrow_a_hub_before_expansion_in_either_direction() {
    for reverse in [false, true] {
        let mut p = chain(40, 2);
        p["path"]["start"] = json!({"variable":"v0"});
        p["links"][2]["values"] = json!(vec!["n40"; 40]);
        p["path"]["links"][1]["direction"] = json!("incoming");
        if reverse {
            p["links"].as_array_mut().unwrap().swap(1, 2);
            p["links"][1]["name"] = json!("source");
            p["links"][2]["name"] = json!("target");
            p["path"]["links"][0]["direction"] = json!("incoming");
            p["path"]["links"][1]["direction"] = json!("outgoing");
        }
        let mut flag = vec![false; 41];
        flag[7] = true;
        p["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name":"selected","dtype":"bool","values":flag}));
        p["nodes"][1]["values"][7] = json!("Chosen");
        let target = &mut p["path"]["links"][1]["target"];
        target["properties"] = json!([{"name":"selected","value":true}]);
        let accepted = collect(p.clone());
        assert_eq!(accepted["ok"], true, "{accepted}");
        let rows = accepted["data"]["bindings"].as_array().unwrap();
        assert_eq!(rows.len(), 39);
        for (row, i) in rows.iter().zip((0..40).filter(|i| *i != 7)) {
            assert_eq!(row["v0"], format!("n{i}"));
            assert_eq!(row["v2"], "n7");
            assert_eq!(row["r0"], format!("e{i}"));
            assert_eq!(row["r1"], "e7");
        }
        for filter in [json!({"identity":"n7"}), json!({"label":"Chosen"})] {
            let mut target = filter;
            target["variable"] = json!("v2");
            p["path"]["links"][1]["target"] = target;
            assert_eq!(
                collect(p.clone())["data"]["bindings"],
                accepted["data"]["bindings"]
            );
        }
        p["path"]["links"][1]["target"] = json!({"variable":"v2","label":"Entry"});
        assert_eq!(collect(p)["error"]["code"], "INVALID_BASEFRAME");
    }
}

#[test]
fn node_properties_are_conjunctive_typed_and_null_aware() {
    let mut p = program();
    p["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"score","dtype":"f64","values":[1,2.5,null]}));
    p["path"]["start"]["properties"] =
        json!([{"name":"count","value":null},{"name":"score","value":2.5}]);
    p["path"]["links"][0]["target"]["properties"] = json!([{"name":"form","value":"run"}]);
    assert_eq!(
        collect(p.clone())["data"]["bindings"],
        json!([{"t":"t2","r":"c","m":"run"}])
    );
    p["path"]["start"]["properties"][0]["value"] = json!(3);
    assert_eq!(collect(p.clone())["data"]["bindings"], json!([]));
    p["path"]["start"]["properties"] = json!([{"name":"count","value":3}]);
    assert_eq!(
        collect(p.clone())["data"]["bindings"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    for invalid in [
        json!([{"name":"count","value":"3"}]),
        json!([{"name":"count","value":3.5}]),
        json!([{"name":"count","value":9007199254740992_i64}]),
        json!([{"name":"unknown","value":null}]),
        json!([{"name":"id","value":"t1"}]),
        json!([{"name":"form","value":"run"},{"name":"form","value":"runs"}]),
    ] {
        p["path"]["start"]["properties"] = invalid;
        assert_eq!(collect(p.clone())["error"]["code"], "INVALID_BASEFRAME");
    }
}

#[test]
fn disconnected_hops_keep_the_projected_empty_schema() {
    let mut p = chain(60, 3);
    p["path"]["links"][1]["kind"] = json!("ABSENT");
    let result = collect(p);
    assert_eq!(result["data"]["bindings"], json!([]), "{result}");
    assert_eq!(result["data"]["table"]["rows"], json!([]));
    assert_eq!(result["data"]["table"]["columns"][0]["name"], "end");
}

#[test]
fn later_hops_carry_prefix_multiplicity_up_to_the_exact_budget() {
    // Ten parallel Links in each layer give 10, 100, then 1,000 paths.
    for width in [10, 11] {
        let mut p = chain(20 + width, 3);
        for i in 0..20 + width {
            let layer = (i / 10).min(2);
            p["links"][1]["values"][i] = json!(format!("n{layer}"));
            p["links"][2]["values"][i] = json!(format!("n{}", layer + 1));
        }
        let result = collect(p);
        if width == 10 {
            let rows = result["data"]["bindings"].as_array().unwrap();
            assert_eq!(rows.len(), 1_000);
            let witnesses: std::collections::HashSet<_> = rows
                .iter()
                .map(|row| ["r0", "r1", "r2"].map(|key| row[key].as_str().unwrap()))
                .collect();
            assert_eq!(witnesses.len(), rows.len());
        } else {
            assert_eq!(result["error"]["code"], "INVALID_BASEFRAME");
            assert!(result["error"]["message"]
                .as_str()
                .unwrap()
                .contains("hop 3 exceeds"));
        }
    }
}

#[test]
fn grouped_with_counts_non_null_values_and_keeps_every_input_path() {
    let mut p = program();
    p["returns"] = json!([
        {"variable":"t","property":"form","alias":"token"},
        {"variable":"r","property":"id","aggregate":"count","alias":"links"},
        {"variable":"t","property":"count","aggregate":"count","alias":"known"}
    ]);
    p["orderBy"] = json!([{"key":"links","descending":true}]);
    let result = collect(p.clone());
    assert_eq!(result["ok"], true, "{result}");
    let data = &result["data"];
    assert_eq!(
        data["table"]["rows"],
        json!([
            {"token":"runs","links":2,"known":2},
            {"token":"ran","links":1,"known":0}
        ])
    );
    assert_eq!(data["table"]["columns"][1]["dtype"], "i64");
    assert_eq!(
        data["bindings"],
        json!([
            [{"t":"t1","r":"a","m":"run"},{"t":"t1","r":"b","m":"run"}],
            [{"t":"t2","r":"c","m":"run"}]
        ])
    );
    p["limit"] = json!(1);
    assert_eq!(
        collect(p.clone())["data"]["bindings"],
        json!([data["bindings"][0]])
    );
    p["path"]["start"]["label"] = json!("Absent");
    assert_eq!(collect(p.clone())["data"]["bindings"], json!([]));
    p["orderBy"][0]["key"] = json!({"variable":"t","property":"form"});
    assert_eq!(collect(p.clone())["ok"], false);
    p["orderBy"][0]["key"] = json!("links");
    p["distinct"] = json!(true);
    assert_eq!(collect(p.clone())["ok"], false);
    p["distinct"] = json!(false);
    p["returns"].as_array_mut().unwrap().remove(0);
    assert_eq!(collect(p)["ok"], false);
}
