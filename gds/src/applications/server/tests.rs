use super::*;
use crate::types::graph_store::DatabaseId;
use serde_json::{json, Value};

#[test]
fn graph_commands_share_one_catalog_across_collections_form_and_legacy_clients() {
    let host = ApplicationServer::new();
    let call = |facade: &str, op: &str, mut params: serde_json::Value| {
        params["facade"] = json!(facade);
        params["op"] = json!(op);
        params["databaseId"] = json!("demo");
        params["user"] = json!({"username":"designer"});
        host.dispatch(&params)
    };
    let graph = json!({"graphName":"links"});
    let seed = json!({"graphName":"links","snapshot":{"nodes":[10,20,30],
        "relationships":[{"source":10,"target":20,"type":"LINK"}]}});
    let created = call("collections", "graphPut", seed);
    assert_eq!(created["data"]["nodeCount"], 3, "{created}");
    assert_eq!(
        call("form_eval", "graphExists", graph.clone())["data"]["exists"],
        true
    );
    let rows = call("collections", "streamRelationships", graph.clone());
    assert_eq!(rows["data"]["results"][0]["sourceNodeId"], 10, "{rows}");
    assert_eq!(
        rows,
        call("graph_store_catalog", "streamRelationships", graph.clone())
    );
    let sample = call(
        "collections",
        "sampleGraph",
        json!({"graphName":"links","samplingConfig":{"sampledGraphName":"part","sampleNodeCount":2}}),
    );
    assert_eq!(sample["data"]["sampledNodeCount"], 2, "{sample}");
    let names = call("form_eval", "listGraphs", json!({}));
    assert_eq!(names["data"]["entries"].as_array().unwrap().len(), 2);
    let failed = call(
        "collections",
        "graphPut",
        json!({"graphName":"links","snapshot":{"nodes":[]}}),
    );
    assert_eq!(failed["error"]["code"], "INVALID_REQUEST");
    assert_eq!(
        call("collections", "streamRelationships", graph.clone()),
        rows
    );
    assert_eq!(
        call("form_eval", "dropGraph", graph.clone())["data"]["dropped"][0]["name"],
        "links"
    );
    assert_eq!(
        call("graph_store_catalog", "graphExists", graph)["data"]["exists"],
        false
    );
    for (facade, op) in [
        ("graph_store", "listGraphs"),
        ("graph_store_catalog", "evaluate"),
        ("graph_store_catalog", "dataframe.collect"),
        ("collections", "dropGraph"),
        ("form_eval", "graphPut"),
    ] {
        assert_eq!(
            call(facade, op, json!({}))["error"]["code"],
            "UNSUPPORTED_OP"
        );
    }
    assert!(host.task_daemon().jobs().is_empty());
}

#[test]
fn observations_and_invalid_envelopes_do_not_initialize_agents() {
    let host = ApplicationServer::new();
    for op in ["ping", "version", "task.snapshot"] {
        let response = host.dispatch(&json!({ "op": op }));
        assert_eq!(response["ok"], true, "{response}");
    }
    let unknown = host.dispatch(&json!({
        "facade":"unknown", "op":"ping", "user":{"username":"astra"}, "databaseId":"demo"
    }));
    assert_eq!(unknown["error"]["code"], "UNSUPPORTED_FACADE");
    let missing_db = host.dispatch(&json!({
        "facade":"collections", "op":"dataframe.collect", "user":{"username":"astra"}
    }));
    assert_eq!(missing_db["error"]["code"], "INVALID_REQUEST");
    assert!(host.agents.lock().is_empty());
}

#[test]
fn one_agent_survives_database_and_application_changes_within_a_server() {
    let host = ApplicationServer::new();
    let response = host.dispatch(&json!({
        "facade":"collections", "op":"dataframe.collect",
        "user":{"username":"astra"}, "databaseId":"first",
        "program":{"columns":[{"name":"n","dtype":"i64","values":[42]}],"steps":[]}
    }));
    assert_eq!(response["data"]["rows"], json!([{"n":42}]), "{response}");
    let agent = host.agents.lock()["astra"].clone();
    let response = host.dispatch(&json!({
        "facade":"form_eval", "op":"catalog",
        "user":{"username":"astra"}, "databaseId":"second"
    }));
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(host.agents.lock().len(), 1);
    assert!(Arc::ptr_eq(&agent, &host.agent("astra")));
    assert!(!Arc::ptr_eq(&agent, &host.agent("bea")));
    assert!(!Arc::ptr_eq(
        &agent,
        &ApplicationServer::new().agent("astra")
    ));
    assert!(host.task_daemon().jobs().is_empty());
}

#[test]
fn inspection_tracks_collections_without_creating_files_or_disclosing_paths() {
    let root = std::env::temp_dir().join(format!("form-catalog-{}", uuid::Uuid::new_v4()));
    let mut host = ApplicationServer::new();
    host.datasets = Arc::new(PerUserDbDatasetCatalogService::with_base_root(root.clone()));
    let catalog = host.agent("astra").catalog(&DatabaseId::new("demo"));
    let entries = || {
        let snapshot = json!(catalog.snapshot());
        snapshot["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] == "dataset")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(entries().is_empty());
    assert!(!root.exists());
    let call = |op: &str| {
        host.dispatch(&json!({
            "user":{"username":"astra"}, "databaseId":"demo", "facade":"collections", "op":op,
            "datasetName":"observations", "format":"parquet", "table":[{"id":1},{"id":2}]
        }))
    };
    let ingested = call("datasetIngestTable");
    assert_eq!(ingested["ok"], true, "{ingested}");
    assert_eq!(
        entries(),
        [
            json!({"type":"dataset", "name":"observations", "format":"Parquet", "columnCount":1,"fileStatus":"present"})
        ]
    );
    for (username, db) in [("astra", "other"), ("bea", "demo")] {
        let other = host.agent(username).catalog(&DatabaseId::new(db));
        assert!(!json!(other.snapshot())["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["type"] == "dataset"));
    }
    assert_eq!(call("datasetRemove")["ok"], true);
    assert!(entries().is_empty());
    assert!(host.task_daemon().jobs().is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn fresh_catalog_distinguishes_a_saved_name_from_an_open_table() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("form-reopen-{}", uuid::Uuid::new_v4()));
    let fresh = || {
        let mut host = ApplicationServer::new();
        host.datasets = Arc::new(PerUserDbDatasetCatalogService::with_base_root(root.clone()));
        host
    };
    let call = |host: &ApplicationServer, op: &str| {
        host.dispatch(&json!({
            "user":{"username":"astra"}, "databaseId":"study", "facade":"collections", "op":op,
            "datasetName":"observations", "format":"parquet", "table":[{"id":1},{"id":2}]
        }))
    };
    assert_eq!(call(&fresh(), "datasetIngestTable")["ok"], true);
    let host = fresh();
    let scope = root.join("astra/study");
    let manifest = scope.join("catalog.json");
    let data = scope.join("collections/observations/data.parquet");
    let saved = fs::read(&manifest).unwrap();
    let inspect = |owner: &str, db: &str| {
        host.dispatch(&json!({
            "facade":"form_eval", "op":"catalog", "user":{"username":owner}, "databaseId":db
        }))["data"]
            .clone()
    };
    let status = || {
        let snapshot = inspect("astra", "study");
        snapshot["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["type"] == "dataset")
            .unwrap()["fileStatus"]
            .clone()
    };
    assert_eq!(inspect("astra", "study")["datasetSource"], "saved");
    assert_eq!(status(), "present");
    assert_eq!(inspect("bea", "study")["datasetSource"], "absent");
    assert_eq!(inspect("astra", "other")["datasetSource"], "absent");
    assert!(!root.join("bea").exists());
    assert!(!root.join("astra/other").exists());
    assert_eq!(fs::read(&manifest).unwrap(), saved);

    fs::rename(&data, scope.join("hidden")).unwrap();
    assert_eq!(status(), "missing");
    fs::rename(scope.join("hidden"), &data).unwrap();
    fs::write(&manifest, b"private invalid contents").unwrap();
    let partial = inspect("astra", "study");
    assert_eq!(partial["datasetSource"], "unavailable");
    assert!(!partial.to_string().contains("private invalid contents"));
    assert!(partial["entries"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["name"] == "pagerank"));
    assert_eq!(fs::read(&manifest).unwrap(), b"private invalid contents");
    let mut future: Value = serde_json::from_slice(&saved).unwrap();
    future["version"] = json!(99);
    fs::write(&manifest, future.to_string()).unwrap();
    assert_eq!(inspect("astra", "study")["datasetSource"], "unavailable");
    fs::write(&manifest, saved).unwrap();
    assert_eq!(status(), "present");
    let loaded = call(&host, "datasetLoad");
    assert_eq!(loaded["data"]["rowCount"], 2, "{loaded}");
    assert_eq!(inspect("astra", "study")["datasetSource"], "open");
    assert!(host.task_daemon().jobs().is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn saved_form_catalog_survives_restart_without_publishing_stale_resources() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("form-record-{}", uuid::Uuid::new_v4()));
    let fresh = || {
        let mut host = ApplicationServer::new();
        host.datasets = Arc::new(PerUserDbDatasetCatalogService::with_base_root(root.clone()));
        host
    };
    let host = fresh();
    let request = |host: &ApplicationServer, owner: &str, db: &str, op: &str| {
        host.dispatch(&json!({
            "facade":"form_eval", "op":op, "user":{"username":owner, "isAdmin":op == "saveCatalog"},
            "databaseId":db
        }))
    };
    let call = |host: &ApplicationServer, op: &str| request(host, "astra", "study", op);
    assert_eq!(call(&host, "savedCatalog")["data"], json!({"record":null}));
    assert!(!root.exists());
    for (owner, name) in [("astra", "ours"), ("bea", "theirs")] {
        let put = host.dispatch(&json!({
            "facade":"graph_store", "op":"put", "user":{"username":owner}, "databaseId":"study",
            "graphName":name, "snapshot":{"nodes":[1,2],"relationships":[{"source":1,"target":2,"type":"KNOWS"}]}
        }));
        assert_eq!(put["ok"], true, "{put}");
    }
    let live = call(&host, "catalog");
    let saved = call(&host, "saveCatalog");
    assert_eq!(saved["ok"], true, "{saved}");
    let record = &saved["data"]["record"];
    assert_eq!(record["catalog"], live["data"]);
    assert!(record["catalog"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["name"] == "ours"));
    assert!(!record.to_string().contains("theirs"));
    let scope = root.join("astra/study");
    let file = scope.join("form-catalog.json");
    let contents = fs::read(&file).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&contents).unwrap(), *record);
    assert!(!scope.join("catalog.json").exists());
    let next = fresh();
    assert_eq!(call(&next, "savedCatalog")["data"], saved["data"]);
    assert!(!call(&next, "catalog")["data"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["type"] == "graph"));
    for (owner, db) in [("bea", "study"), ("astra", "other")] {
        assert_eq!(
            request(&next, owner, db, "savedCatalog")["data"],
            json!({"record":null})
        );
    }
    for op in ["saveCatalog", "savedCatalog"] {
        assert_eq!(request(&next, "../astra", "study", op)["ok"], false);
    }
    fs::write(scope.join("catalog.json"), b"broken").unwrap();
    assert_eq!(call(&next, "saveCatalog")["ok"], false);
    assert_eq!(fs::read(&file).unwrap(), contents);
    fs::remove_file(scope.join("catalog.json")).unwrap();
    for bad in [
        json!({"catalog":null}),
        {
            let mut bad = record.clone();
            bad["username"] = json!("bea");
            bad
        },
        {
            let mut bad = record.clone();
            bad["catalog"]["version"] = json!(2);
            bad
        },
    ] {
        fs::write(&file, bad.to_string()).unwrap();
        assert_eq!(
            call(&next, "savedCatalog")["error"]["code"],
            "CATALOG_READ_FAILED"
        );
    }
    let replaced = call(&next, "saveCatalog");
    assert_eq!(replaced["ok"], true);
    assert_eq!(call(&next, "savedCatalog")["data"], replaced["data"]);
    assert_eq!(fs::read_dir(&scope).unwrap().count(), 1);
    assert!(host.task_daemon().jobs().is_empty() && next.task_daemon().jobs().is_empty());
    fs::remove_dir_all(root).unwrap();
}
