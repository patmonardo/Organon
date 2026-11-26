//! IndirectExposure procedure facade.
//!
//! Validates config, builds the storage/computation runtimes, and returns
//! exposure metrics computed via Pregel (no graph mutation).

use crate::algo::algorithms::Result;
use crate::algo::indirect_exposure::{
    IndirectExposureConfig, IndirectExposureResult, IndirectExposureStorageRuntime,
};
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::sync::Arc;

pub struct IndirectExposureFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: IndirectExposureConfig,
}

impl<Store: GraphStoreRead + ?Sized> IndirectExposureFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: IndirectExposureConfig::default(),
        }
    }

    pub fn sanctioned_property(mut self, property: impl Into<String>) -> Self {
        self.config.sanctioned_property = property.into();
        self
    }

    pub fn relationship_weight_property(mut self, property: Option<impl Into<String>>) -> Self {
        self.config.relationship_weight_property = property.map(|p| p.into());
        self
    }

    pub fn max_iterations(mut self, iterations: usize) -> Self {
        self.config.max_iterations = iterations;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// Execute the indirect exposure computation and return metrics per node.
    pub fn stats(&self) -> Result<IndirectExposureResult> {
        IndirectExposureStorageRuntime::execute(self.graph_store.as_ref(), &self.config)
    }
}
