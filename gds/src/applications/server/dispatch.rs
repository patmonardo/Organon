//! Route validated requests to one application. Session observations never
//! initialize an Agent or select a database.
use super::ApplicationServer;
use crate::applications::algorithms::service::handle_algorithms;
use crate::applications::response::{err, ok};
use crate::applications::services::{
    applications_dispatch::legacy_graph, collections_dispatch, context::parse_facade_context,
    form_dispatch, task_monitor,
};
use crate::core::User;
use serde_json::Value;

enum Route<'a> {
    Algorithms,
    Collections,
    Form,
    LegacyGraph(&'a str),
}

impl ApplicationServer {
    /// Dispatch a decoded request. A named facade takes precedence over
    /// session operations, including when the facade is unknown.
    pub fn dispatch(&self, request: &Value) -> Value {
        let op = request.get("op").and_then(Value::as_str).unwrap_or("");
        let route = match request.get("facade").and_then(Value::as_str) {
            Some("algorithms") => Route::Algorithms,
            Some("collections") => Route::Collections,
            Some("form_eval") => Route::Form,
            Some(alias @ ("graph_store" | "graph_store_catalog")) => Route::LegacyGraph(alias),
            Some(_) => return err(op, "UNSUPPORTED_FACADE", "Unsupported facade."),
            None => return self.session_operation(op, request),
        };
        let ctx = match parse_facade_context(request) {
            Ok(ctx) => ctx,
            Err(error) => return error,
        };
        let agent = self.agent(ctx.user.username());
        let admin = ctx.user.roles().iter().any(|role| role == "admin");
        let graphs = || agent.graphs(&ctx.db, admin);
        match route {
            Route::Algorithms => handle_algorithms(request, graphs()),
            Route::Collections => {
                collections_dispatch::dispatch(request, &ctx, &agent.datasets, graphs)
            }
            Route::Form => {
                form_dispatch::handle_form_eval(request, &ctx, &agent, agent.select(&ctx.db, admin))
            }
            Route::LegacyGraph(alias) => legacy_graph(alias, &ctx, request, graphs()),
        }
    }

    fn session_operation(&self, op: &str, request: &Value) -> Value {
        match op {
            "task.snapshot" => task_monitor::snapshot(self.task_daemon()),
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
