//! Collections adds a Dataset catalog service to the shared request context.

use super::context::{ApplicationUser, FacadeContext};
use std::sync::{Arc, RwLock};

use crate::applications::collections::loaders::{
    CompilationStore, PerUserDbDatasetCatalogService, TSJSON_DATASET_CATALOG_SERVICE,
};
use crate::applications::collections::services::dataset_catalog_service::DatasetCatalogService;
use crate::collections::catalog::CatalogError;
use crate::collections::dataset::core::catalog::DatasetCatalog;
use crate::types::graph_store::DatabaseId;

/// Parsed envelope for a `facade = "collections"` request.
pub(crate) struct CollectionsContext {
    pub(crate) op: String,
    pub(crate) user: ApplicationUser,
    pub(crate) db: DatabaseId,
    pub(crate) catalog_service: Arc<PerUserDbDatasetCatalogService>,
}

impl CollectionsContext {
    pub(super) fn new(
        ctx: FacadeContext,
        catalog_service: Arc<PerUserDbDatasetCatalogService>,
    ) -> Self {
        Self {
            op: ctx.op,
            user: ctx.user,
            db: ctx.db,
            catalog_service,
        }
    }

    /// Resolve (or lazily load) the dataset catalog handle for this request.
    pub(crate) fn dataset_catalog(&self) -> Result<Arc<RwLock<DatasetCatalog>>, CatalogError> {
        self.catalog_service.dataset_catalog(&self.user, &self.db)
    }

    /// Resolve (or lazily create) the compilation workspace for this request.
    pub(crate) fn compilation_store(&self) -> CompilationStore {
        self.catalog_service.compilation_store(&self.user, &self.db)
    }

    /// Test-only constructor using an isolated catalog service.
    #[cfg(test)]
    pub(crate) fn for_test(
        op: impl Into<String>,
        username: &str,
        database_id: &str,
        catalog_service: Arc<PerUserDbDatasetCatalogService>,
    ) -> Self {
        Self {
            op: op.into(),
            user: ApplicationUser::new(username.to_string(), false),
            db: DatabaseId::new(database_id),
            catalog_service,
        }
    }
}

impl From<FacadeContext> for CollectionsContext {
    fn from(ctx: FacadeContext) -> Self {
        Self::new(ctx, TSJSON_DATASET_CATALOG_SERVICE.clone())
    }
}
