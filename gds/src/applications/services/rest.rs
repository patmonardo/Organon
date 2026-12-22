//! HTTP transport for the Application Server. One local bearer grants the
//! same access as the trusted TSJSON client, including its choice of user.

use crate::applications::response::err;
use crate::applications::server::ApplicationServer;
use axum::{
    extract::{rejection::JsonRejection, DefaultBodyLimit, Path, Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
struct Session {
    server: Arc<ApplicationServer>,
    // Keep catalog read/compute/replace operations in order, as in the CLI.
    // Session observations can still run while a Form is computing.
    operations: Arc<Mutex<()>>,
}

/// Serve the existing application's facades under /v0.3. The token identifies
/// a trusted client of the whole session. It does not authenticate individual users.
pub fn router(server: Arc<ApplicationServer>, token: &str) -> Result<Router, &'static str> {
    if token.is_empty() || token.chars().any(char::is_whitespace) {
        return Err("expected a nonempty bearer token without whitespace");
    }
    let mut bearer =
        HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| "invalid bearer token")?;
    bearer.set_sensitive(true);
    Ok(Router::new()
        .route("/v0.3/{service}/{op}", post(invoke))
        .route("/v0.3/{op}", get(observe))
        .layer(DefaultBodyLimit::max(8 * 1024 * 1024))
        .layer(middleware::from_fn_with_state(bearer, authorize))
        .with_state(Session {
            server,
            operations: Arc::new(Mutex::new(())),
        }))
}

async fn authorize(State(bearer): State<HeaderValue>, request: Request, next: Next) -> Response {
    if request.headers().get(header::AUTHORIZATION) != Some(&bearer) {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            Json(err("", "UNAUTHORIZED", "Application token required.")),
        )
            .into_response();
    }
    next.run(request).await
}

type Reply = (StatusCode, Json<Value>);

async fn observe(State(session): State<Session>, Path(op): Path<String>) -> Reply {
    reply(session.server.dispatch(&json!({"op": op})))
}

async fn invoke(
    State(session): State<Session>,
    Path((service, op)): Path<(String, String)>,
    body: Result<Json<Value>, JsonRejection>,
) -> Reply {
    let mut params = match body {
        Ok(Json(Value::Object(params))) => params,
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(err(&op, "INVALID_REQUEST", "Expected a JSON object.")),
            )
        }
        Err(error) => {
            return (
                error.status(),
                Json(err(&op, "INVALID_JSON", error.body_text())),
            )
        }
    };
    if params.contains_key("facade") || params.contains_key("op") {
        return (
            StatusCode::BAD_REQUEST,
            Json(err(
                &op,
                "INVALID_REQUEST",
                "Supply facade and op only in the URL.",
            )),
        );
    }
    params.insert("facade".into(), Value::String(service));
    params.insert("op".into(), Value::String(op.clone()));

    // Kernel operations can call blocking procedures. Keep that work off
    // the HTTP runtime and hold the guard until the actual operation ends.
    let guard = session.operations.lock_owned().await;
    match tokio::task::spawn_blocking(move || {
        let _guard = guard;
        session.server.dispatch(&Value::Object(params))
    })
    .await
    {
        Ok(result) => reply(result),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(err(&op, "INTERNAL_ERROR", "Application worker failed.")),
        ),
    }
}

fn reply(result: Value) -> Reply {
    let status = match result["error"]["code"].as_str() {
        None if result["ok"] == true => StatusCode::OK,
        Some("UNSUPPORTED_FACADE" | "UNSUPPORTED_OP" | "GRAPH_NOT_FOUND") => StatusCode::NOT_FOUND,
        Some("INVALID_REQUEST" | "INVALID_JSON") => StatusCode::BAD_REQUEST,
        Some("EXECUTION_FAILED" | "INTERNAL_ERROR") | None => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    };
    (status, Json(result))
}

#[cfg(test)]
mod tests;
