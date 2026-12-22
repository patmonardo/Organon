//! Resolve the open Dataset catalog for a given user and database.

use crate::collections::catalog::CatalogError;
use crate::collections::dataset::core::catalog::DatasetCatalog;
use crate::core::User;
use crate::types::graph_store::DatabaseId;
use std::sync::{Arc, RwLock};

/// Service trait for resolving a per-(user, database) `DatasetCatalog` handle.
pub trait DatasetCatalogService: Send + Sync {
    /// Resolve (or lazily load) the `DatasetCatalog` for this user / database.
    fn dataset_catalog(
        &self,
        user: &dyn User,
        database_id: &DatabaseId,
    ) -> Result<Arc<RwLock<DatasetCatalog>>, CatalogError>;
}
