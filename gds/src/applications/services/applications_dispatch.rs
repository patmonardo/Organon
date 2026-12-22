//! Compatibility adapters for callers of the original dispatch module.
pub use crate::applications::algorithms::service::handle_algorithms;
pub use crate::applications::server::ApplicationServer;

use super::context::FacadeContext;
use crate::applications::{collections::graph, form::graphs, response::err};
use crate::types::catalog::GraphCatalog;
use serde_json::Value;
use std::sync::Arc;

/// Keep old callers on the same scoped providers and operation handlers.
/// Only graph commands are reachable through these two wire aliases.
pub(in crate::applications) fn legacy_graph(
    facade: &str,
    ctx: &FacadeContext,
    request: &Value,
    selected: Arc<dyn GraphCatalog>,
) -> Value {
    let op = ctx.op.as_str();
    match (facade, op) {
        ("graph_store", "put") => graph::put(op, request, &ctx.db, selected.as_ref()),
        (
            "graph_store_catalog",
            "estimateCypherProject"
            | "cypherProject"
            | "exportToCsvEstimate"
            | "exportToCsv"
            | "exportToDatabase",
        ) => err(
            op,
            "UNSUPPORTED_OP",
            "Operation is not implemented in the Rust TSJSON dispatcher yet.",
        ),
        ("graph_store_catalog", op) if op != "graphPut" => {
            graphs::dispatch(op, request, selected.as_ref())
                .or_else(|| graph::dispatch(op, request, &ctx.db, || selected))
                .unwrap_or_else(|| {
                    err(
                        op,
                        "UNSUPPORTED_OP",
                        "Unsupported graph_store_catalog operation.",
                    )
                })
        }
        _ => err(
            op,
            "UNSUPPORTED_OP",
            format!("Unsupported {facade} operation."),
        ),
    }
}
