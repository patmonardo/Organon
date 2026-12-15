//! The Application Server owns the session's job table. Each request selects
//! one application and resolves its own caller and catalog.

use super::context::parse_facade_context;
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
        Self { daemon }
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
        match application {
            Application::Algorithms => handle_algorithms(request, ctx.graph_catalog()),
            Application::GraphStore => graph_store_dispatch::handle_graph_store(request, &ctx),
            Application::GraphStoreCatalog => {
                handle_graph_store_catalog(request, &ctx.user, &ctx.db, ctx.graph_catalog())
            }
            Application::Collections => collections_dispatch::dispatch(request, ctx.into()),
            Application::Form => form_dispatch::handle_form_eval(request, &ctx, &self.daemon),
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
