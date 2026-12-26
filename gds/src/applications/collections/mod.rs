//! One Collections application for the scope selected by the host.
//! Only named Dataset operations can open catalogs or compilation workspaces.
//! DirectCollect receives the inline program alone.
use self::loaders::{CompilationStore, PerUserDbDatasetCatalogService};
use self::services::DatasetCatalogService;
use crate::collections::catalog::CatalogError;
use crate::collections::dataset::core::catalog::DatasetCatalog;
use crate::core::User;
use crate::types::graph_store::DatabaseId;
use serde_json::Value;
use std::sync::{Arc, RwLock};

pub mod configs;
pub mod dataset;
mod direct;
pub mod graph;
pub mod loaders;
pub mod results;
pub mod services;

// Keep the original Rust paths for callers of the Dataset modules.
pub use dataset as applications;
pub use dataset::*;

pub struct CollectionsApplication<'a> {
    user: &'a dyn User,
    db: &'a DatabaseId,
    datasets: &'a PerUserDbDatasetCatalogService,
}

impl<'a> CollectionsApplication<'a> {
    pub fn new(
        user: &'a dyn User,
        db: &'a DatabaseId,
        datasets: &'a PerUserDbDatasetCatalogService,
    ) -> Self {
        Self { user, db, datasets }
    }

    /// The caller has already selected the identity, database and operation.
    pub fn execute(&self, op: &str, request: &Value) -> Value {
        direct::dispatch(op, &request["program"])
            .unwrap_or_else(|| dataset::dispatch(self, op, request))
    }

    /// Select a graph view only for named graph operations. Inline Frame programs
    /// never open a graph catalog or a Dataset workspace.
    pub fn execute_with_graphs(
        &self,
        op: &str,
        request: &Value,
        graphs: impl FnOnce() -> Arc<dyn crate::types::catalog::GraphCatalog>,
    ) -> Value {
        graph::dispatch(op, request, self.db, graphs).unwrap_or_else(|| self.execute(op, request))
    }

    fn dataset_catalog(&self) -> Result<Arc<RwLock<DatasetCatalog>>, CatalogError> {
        self.datasets.dataset_catalog(self.user, self.db)
    }

    fn compilation_store(&self) -> CompilationStore {
        self.datasets.compilation_store(self.user, self.db)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BasicUser;
    use serde_json::json;

    #[test]
    fn direct_collect_is_independent_of_the_dataset_catalog() {
        let root = std::env::temp_dir().join(format!("direct-{}", uuid::Uuid::new_v4()));
        let service = PerUserDbDatasetCatalogService::with_base_root(root.clone());
        let user = BasicUser::new("designer");
        let db = DatabaseId::new("studio");
        let app = CollectionsApplication::new(&user, &db, &service);
        let response = app.execute(
            "dataframe.collect",
            &json!({"program":{
                "columns":[{"name":"n","dtype":"i64","values":[42]}],"steps":[]
            }}),
        );
        assert_eq!(response["data"]["rows"], json!([{"n":42}]), "{response}");
        for (op, code) in [
            ("dataframe.collect", "INVALID_DATAFRAME"),
            ("baseframe.collect", "INVALID_BASEFRAME"),
            ("metaframe.collect", "INVALID_METAFRAME"),
            ("unknownCollect", "UNSUPPORTED_OP"),
        ] {
            let response = app.execute(op, &json!({}));
            assert_eq!(response["op"], op);
            assert_eq!(response["error"]["code"], code, "{response}");
        }
        assert!(!root.exists());
    }
}
