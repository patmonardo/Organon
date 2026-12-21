//! The two live GML providers. A recipe and a trained model may have the same name.
use std::sync::Arc;

use super::{
    shared_in_memory_pipeline_catalog, shared_pipeline_model_store, LocalPipelinesProcedureFacade,
    PipelineModelStore, RequestScopedDependencies,
};
use crate::projection::eval::pipeline::PipelineCatalog;
use crate::types::catalog::GraphCatalog;
use crate::types::user::User;

#[derive(Clone, Default)]
pub(crate) struct GmlCatalog {
    pub recipes: Arc<PipelineCatalog>,
    pub models: Arc<PipelineModelStore>,
}

impl GmlCatalog {
    /// Native procedure clients still publish to the original process stores.
    pub fn shared() -> Self {
        Self {
            recipes: shared_in_memory_pipeline_catalog(),
            models: shared_pipeline_model_store(),
        }
    }

    pub fn procedures(
        &self,
        owner: &str,
        graphs: Arc<dyn GraphCatalog>,
    ) -> LocalPipelinesProcedureFacade {
        LocalPipelinesProcedureFacade::new(
            RequestScopedDependencies::with_runtime_dependencies(
                User::from(owner),
                graphs,
                self.models.clone(),
            ),
            self.recipes.clone(),
        )
    }
}
