//! Request-scoped identity and database selection shared by all applications.
//! The existing local protocol trusts caller-provided user and role fields.

use crate::applications::response::err;
use once_cell::sync::Lazy;

use crate::applications::graph_store_catalog::loaders::{
    GraphStoreCatalogService, PerUserDbGraphStoreCatalogService,
};
use crate::core::User;
use crate::types::catalog::GraphCatalog;
use crate::types::graph_store::DatabaseId;

use serde_json::Value;
use std::sync::Arc;

pub(super) static GRAPH_CATALOG_SERVICE: Lazy<Arc<PerUserDbGraphStoreCatalogService>> =
    Lazy::new(|| Arc::new(PerUserDbGraphStoreCatalogService::new()));

#[derive(Clone, Debug)]
pub(crate) struct ApplicationUser {
    username: String,
    roles: Vec<String>,
    permissions: Vec<String>,
}

impl ApplicationUser {
    pub(super) fn new(username: String, is_admin: bool) -> Self {
        Self {
            username,
            roles: if is_admin {
                vec!["admin".to_string()]
            } else {
                vec![]
            },
            permissions: vec![],
        }
    }
}

impl User for ApplicationUser {
    fn username(&self) -> &str {
        &self.username
    }
    fn roles(&self) -> &[String] {
        &self.roles
    }
    fn is_authenticated(&self) -> bool {
        true
    }
    fn permissions(&self) -> &[String] {
        &self.permissions
    }
}

pub(super) struct FacadeContext {
    pub(super) op: String,
    pub(super) user: ApplicationUser,
    pub(super) db: DatabaseId,
}

impl FacadeContext {
    /// Collections resolves its own Dataset catalog and never needs a graph catalog.
    pub(super) fn graph_catalog(&self) -> Arc<dyn GraphCatalog> {
        GRAPH_CATALOG_SERVICE
            .clone()
            .graph_catalog(&self.user, &self.db)
    }
}

pub(super) fn parse_facade_context(request: &Value) -> Result<FacadeContext, Value> {
    let op = request
        .get("op")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if op.is_empty() {
        return Err(err("", "INVALID_REQUEST", "Missing required field: op"));
    }

    let user_obj = request
        .get("user")
        .and_then(|v| v.as_object())
        .ok_or_else(|| err(&op, "INVALID_REQUEST", "Missing required field: user"))?;

    let username = user_obj
        .get("username")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| err(&op, "INVALID_REQUEST", "user.username missing or empty"))?
        .to_string();

    let is_admin = user_obj
        .get("isAdmin")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let user = ApplicationUser::new(username, is_admin);

    let database_id = request
        .get("databaseId")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| err(&op, "INVALID_REQUEST", "databaseId missing or empty"))?;

    let db = DatabaseId::new(database_id);

    Ok(FacadeContext { op, user, db })
}
