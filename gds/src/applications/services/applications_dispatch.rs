//! Routes TS-JSON requests to the application services.

use crate::applications::algorithms::service;
use crate::applications::services::graph_store_catalog_dispatch;
use crate::core::User;
use crate::types::catalog::GraphCatalog;
use crate::types::graph_store::DatabaseId;
use serde_json::Value;
use std::sync::Arc;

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
