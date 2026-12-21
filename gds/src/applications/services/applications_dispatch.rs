//! The Application Server owns the session's job table. Each request selects
//! one application and resolves its own caller and catalog.

use super::collections_context::CollectionsContext;
use super::context::parse_facade_context;
use super::daemon::{Agents, AppDaemon};
use super::{collections_dispatch, form_dispatch, graph_store_dispatch, task_monitor};
use crate::applications::algorithms::service;
use crate::applications::response::{err, ok};
use crate::applications::services::graph_store_catalog_dispatch;
use crate::core::User;
use crate::task::TaskDaemon;
use crate::types::catalog::GraphCatalog;
use crate::types::graph_store::DatabaseId;
use serde_json::Value;
use std::sync::Arc;

enum Application {
    Algorithms,
    GraphStore,
    GraphStoreCatalog,
    Collections,
    Form,
}

pub struct ApplicationServer {
    daemon: TaskDaemon,
    agents: Agents,
}

impl Default for ApplicationServer {
    fn default() -> Self {
        Self::new()
    }
}

impl ApplicationServer {
    pub fn new() -> Self {
        Self::with_task_daemon(TaskDaemon::new())
    }

    pub fn with_task_daemon(daemon: TaskDaemon) -> Self {
        Self {
            daemon,
            agents: Agents::default(),
        }
    }

    pub(super) fn native(daemon: TaskDaemon) -> Self {
        Self {
            daemon,
            agents: Agents::native(),
        }
    }

    /// Reuse the Agent across database selections and successive Forms.
    pub fn agent(&self, username: &str) -> Arc<AppDaemon> {
        self.agents.get(username, &self.daemon)
    }

    pub fn task_daemon(&self) -> &TaskDaemon {
        &self.daemon
    }

    /// Dispatch a decoded request. A named facade takes precedence over
    /// session operations, including when the facade is unknown.
    pub fn dispatch(&self, request: &Value) -> Value {
        let op = request.get("op").and_then(Value::as_str).unwrap_or("");
        let application = match request.get("facade").and_then(Value::as_str) {
            Some("algorithms") => Application::Algorithms,
            Some("graph_store") => Application::GraphStore,
            Some("graph_store_catalog") => Application::GraphStoreCatalog,
            Some("collections") => Application::Collections,
            Some("form_eval") => Application::Form,
            Some(_) => return err(op, "UNSUPPORTED_FACADE", "Unsupported facade."),
            None => return self.session_operation(op, request),
        };
        let ctx = match parse_facade_context(request) {
            Ok(ctx) => ctx,
            Err(error) => return error,
        };
        let agent = self.agent(ctx.user.username());
        let catalog = || agent.select(&ctx.db, ctx.user.roles().iter().any(|role| role == "admin"));
        match application {
            Application::Algorithms => handle_algorithms(request, catalog().graphs()),
            Application::GraphStore => {
                graph_store_dispatch::handle_graph_store(request, &ctx, &catalog())
            }
            Application::GraphStoreCatalog => {
                handle_graph_store_catalog(request, &ctx.user, &ctx.db, catalog().graphs())
            }
            Application::Collections => collections_dispatch::dispatch(
                request,
                CollectionsContext::new(ctx, agent.datasets.clone()),
            ),
            Application::Form => form_dispatch::handle_form_eval(request, &ctx, &agent, catalog()),
        }
    }

    fn session_operation(&self, op: &str, request: &Value) -> Value {
        match op {
            "task.snapshot" => task_monitor::snapshot(&self.daemon),
            "ping" => ok("ping", serde_json::json!({ "nonce": request["nonce"] })),
            "version" => ok(
                "version",
                serde_json::json!({
                    "crate": "gds", "version": env!("CARGO_PKG_VERSION")
                }),
            ),
            _ => err(op, "UNSUPPORTED_OP", "Unsupported operation."),
        }
    }
}

/// Dispatches algorithm requests to the catalog-driven algorithms service.
pub fn handle_algorithms(request: &Value, catalog: Arc<dyn GraphCatalog>) -> Value {
    service::handle_algorithms(request, catalog)
}

/// Dispatches graph-store-catalog requests.
pub fn handle_graph_store_catalog(
    request: &Value,
    user: &dyn User,
    db: &DatabaseId,
    catalog: Arc<dyn GraphCatalog>,
) -> Value {
    graph_store_catalog_dispatch::handle_graph_store_catalog(request, user, db, catalog)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::applications::collections::loaders::PerUserDbDatasetCatalogService;
    use serde_json::json;

    #[test]
    fn inspection_tracks_collections_without_creating_files_or_disclosing_paths() {
        let root = std::env::temp_dir().join(format!("form-catalog-{}", uuid::Uuid::new_v4()));
        let mut host = ApplicationServer::new();
        host.agents.datasets =
            Arc::new(PerUserDbDatasetCatalogService::with_base_root(root.clone()));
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
            host.agents.datasets =
                Arc::new(PerUserDbDatasetCatalogService::with_base_root(root.clone()));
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
            host.agents.datasets =
                Arc::new(PerUserDbDatasetCatalogService::with_base_root(root.clone()));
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
}
