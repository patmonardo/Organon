//! Transport entry point for the Collections application.
use super::context::{parse_facade_context, FacadeContext};
use crate::applications::collections::{
    loaders::{PerUserDbDatasetCatalogService, TSJSON_DATASET_CATALOG_SERVICE},
    CollectionsApplication,
};
use crate::applications::server::NATIVE_GRAPHS;
use crate::core::User;
use crate::types::catalog::GraphCatalog;
use serde_json::Value;
use std::sync::Arc;

/// Standalone entry point for existing Collections callers.
pub fn handle_collections(request: &Value) -> Value {
    match parse_facade_context(request) {
        Ok(ctx) => dispatch(request, &ctx, &TSJSON_DATASET_CATALOG_SERVICE, || {
            NATIVE_GRAPHS.select(
                ctx.user.username(),
                &ctx.db,
                ctx.user.roles().iter().any(|r| r == "admin"),
            )
        }),
        Err(error) => error,
    }
}

pub(in crate::applications) fn dispatch(
    request: &Value,
    ctx: &FacadeContext,
    datasets: &PerUserDbDatasetCatalogService,
    graphs: impl FnOnce() -> Arc<dyn GraphCatalog>,
) -> Value {
    CollectionsApplication::new(&ctx.user, &ctx.db, datasets)
        .execute_with_graphs(&ctx.op, request, graphs)
}

#[cfg(test)]
mod tests {
    use super::handle_collections;

    #[test]
    fn unsupported_facade_op_returns_unsupported_op() {
        let request = serde_json::json!({
            "facade": "collections",
            "op": "datasetCompilePipeline",
            "user": { "username": "alice", "isAdmin": false },
            "databaseId": "db1"
        });
        let response = handle_collections(&request);
        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(
            response
                .get("error")
                .and_then(|e| e.get("code"))
                .and_then(|v| v.as_str()),
            Some("UNSUPPORTED_OP")
        );
    }

    #[test]
    fn missing_envelope_fields_yield_invalid_request() {
        let request = serde_json::json!({
            "facade": "collections",
            "op": "datasetListCatalog"
        });
        let response = handle_collections(&request);
        assert_eq!(
            response
                .get("error")
                .and_then(|e| e.get("code"))
                .and_then(|v| v.as_str()),
            Some("INVALID_REQUEST")
        );
    }
}
