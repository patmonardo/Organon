//! Application lifetime for a local Agent. The trusted local protocol uses
//! username as its Agent key. Database and administrative access are selected
//! for every request and never cached as properties of the Agent.
use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;

use super::context::ApplicationUser;
use crate::applications::collections::loaders::{
    PerUserDbDatasetCatalogService, TSJSON_DATASET_CATALOG_SERVICE,
};
use crate::applications::graph_store_catalog::loaders::{
    GraphStoreCatalogService, PerUserDbGraphStoreCatalogService,
};
use crate::form::catalog::record::CatalogFile;
use crate::form::{FormCatalog, FormServer};
use crate::procedures::pipelines::catalog::GmlCatalog;
use crate::task::TaskDaemon;
use crate::types::catalog::GraphCatalog;
use crate::types::graph_store::DatabaseId;

/// GraphStore provider for one Agent. The underlying registry is shared
/// within the server to support the existing administrative database view.
pub struct GraphDaemon {
    owner: String,
    service: Arc<PerUserDbGraphStoreCatalogService>,
}

impl GraphDaemon {
    fn select(&self, db: &DatabaseId, admin: bool) -> Arc<dyn GraphCatalog> {
        let user = ApplicationUser::new(self.owner.clone(), admin);
        self.service.graph_catalog(&user, db)
    }
}

pub struct AppDaemon {
    graphs: GraphDaemon,
    gml: GmlCatalog,
    pub(super) datasets: Arc<PerUserDbDatasetCatalogService>,
    tasks: TaskDaemon,
}

impl AppDaemon {
    /// Public Rust callers get the ordinary owner view.
    pub fn catalog(&self, db: &DatabaseId) -> FormCatalog {
        self.select(db, false)
    }

    pub(super) fn catalog_file<'a>(&'a self, db: &'a DatabaseId) -> CatalogFile<'a> {
        CatalogFile::new(
            self.datasets.resolve_base_root(),
            &self.graphs.owner,
            db.database_name(),
        )
    }

    pub(super) fn select(&self, db: &DatabaseId, admin: bool) -> FormCatalog {
        FormCatalog::new(
            &self.graphs.owner,
            self.graphs.select(db, admin),
            self.gml.clone(),
            self.datasets.slot(&self.graphs.owner, db),
        )
    }

    /// Each invocation keeps its own Form registry. The session monitor
    /// continues to observe all submissions on the host's TaskDaemon.
    pub fn form_server(&self) -> FormServer {
        FormServer::new().with_task_daemon(self.tasks.clone())
    }
}

pub(super) struct Agents {
    graphs: Arc<PerUserDbGraphStoreCatalogService>,
    native_gml: Option<GmlCatalog>,
    pub(super) datasets: Arc<PerUserDbDatasetCatalogService>,
    agents: Mutex<HashMap<String, Arc<AppDaemon>>>,
}

impl Default for Agents {
    fn default() -> Self {
        Self {
            graphs: Arc::new(PerUserDbGraphStoreCatalogService::new()),
            native_gml: None,
            // The same process must share open handles to the same disk manifest.
            datasets: TSJSON_DATASET_CATALOG_SERVICE.clone(),
            agents: Mutex::default(),
        }
    }
}

impl Agents {
    /// One-shot TSJSON calls historically share native procedure stores
    /// even though they create a fresh ApplicationServer for each call.
    pub fn native() -> Self {
        Self {
            graphs: super::context::GRAPH_CATALOG_SERVICE.clone(),
            native_gml: Some(GmlCatalog::shared()),
            ..Self::default()
        }
    }

    pub fn get(&self, username: &str, tasks: &TaskDaemon) -> Arc<AppDaemon> {
        let mut agents = self.agents.lock();
        agents
            .entry(username.to_owned())
            .or_insert_with(|| {
                Arc::new(AppDaemon {
                    graphs: GraphDaemon {
                        owner: username.to_owned(),
                        service: self.graphs.clone(),
                    },
                    gml: self.native_gml.clone().unwrap_or_default(),
                    datasets: self.datasets.clone(),
                    tasks: tasks.clone(),
                })
            })
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::super::ApplicationServer;
    use serde_json::json;

    #[test]
    fn graph_operations_use_the_selected_server_and_never_cache_admin_access() {
        let host = ApplicationServer::new();
        let other = ApplicationServer::new();
        let request = |server: &ApplicationServer, user: &str, admin: bool, op: &str| {
            server.dispatch(&json!({
                "facade": if op == "put" { "graph_store" } else if op == "catalog" { "form_eval" } else { "graph_store_catalog" },
                "op":op, "graphName":"sample", "databaseId":"main",
                "user":{"username":user, "isAdmin":admin},
                "snapshot":{"nodes":[0,1], "relationships":[{"source":0,"target":1,"type":"KNOWS"}]}
            }))
        };
        assert_eq!(request(&host, "astra", false, "put")["ok"], true);
        let list = |server: &ApplicationServer, user: &str, admin: bool| {
            request(server, user, admin, "listGraphs")["data"]["entries"]
                .as_array()
                .unwrap()
                .len()
        };
        assert_eq!(list(&host, "astra", false), 1);
        assert_eq!(list(&other, "astra", false), 0);
        assert_eq!(list(&host, "bea", true), 1);
        assert_eq!(list(&host, "bea", false), 0);
        let visible = || {
            request(&host, "astra", false, "catalog")["data"]["entries"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["type"] == "graph" && e["name"] == "sample")
        };
        let refused = host.dispatch(&json!({
            "facade":"form_eval","op":"evaluate","user":{"username":"astra"},
            "databaseId":"main","graphName":"sample",
            "program":{"morph":{"patterns":["algo.wcc","shell.node_classification.trian"]}}
        }));
        assert_eq!(refused["ok"], false);
        assert!(refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("shell.node_classification.trian"));
        assert!(visible());
        assert_eq!(request(&other, "astra", false, "dropGraph")["ok"], true);
        assert!(visible());
        assert_eq!(request(&host, "astra", false, "dropGraph")["ok"], true);
        assert!(!visible());
        assert!(host.task_daemon().jobs().is_empty());
    }
}
