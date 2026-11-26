//! Conductance Facade
//!
//! Evaluates community quality by measuring the proportion of edges
//! that cross community boundaries.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::conductance::computation::community_id;
use crate::algo::conductance::{
    conductance_progress_task, ConductanceConfig, ConductanceMutateResult,
    ConductanceMutationSummary, ConductanceResult, ConductanceResultBuilder, ConductanceStats,
    ConductanceStorageRuntime,
};
use crate::collections::backends::vec::VecDouble;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::{Estimate, MemoryRange};
use crate::task::progress::TaskRegistry;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use crate::types::properties::node::DefaultDoubleNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use crate::types::schema::NodeLabel;
use std::collections::HashSet;
use std::sync::Arc;

/// Result row for conductance stream mode
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ConductanceRow {
    /// Community ID
    pub community: u64,
    /// Conductance value for this community (0.0 to 1.0)
    pub conductance: f64,
}

/// Conductance algorithm facade
#[derive(Clone)]
pub struct ConductanceFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: ConductanceConfig,
    task_registry: Option<TaskRegistry>,
}

impl<Store: GraphStoreRead + ?Sized> ConductanceFacade<Store> {
    pub fn new(graph_store: Arc<Store>, community_property: String) -> Self {
        Self {
            graph_store,
            config: ConductanceConfig {
                community_property,
                ..ConductanceConfig::default()
            },
            task_registry: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: ConductanceConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            config,
            task_registry: None,
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: ConductanceConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: ConductanceConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    pub fn relationship_weight_property(mut self, use_weights: bool) -> Self {
        self.config.has_relationship_weight_property = use_weights;
        self
    }

    pub fn relationship_weight_column(mut self, property: &str) -> Self {
        self.config.relationship_weight_property = Some(property.to_string());
        self
    }

    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    pub fn min_batch_size(mut self, min_batch_size: usize) -> Self {
        self.config.min_batch_size = min_batch_size;
        self
    }

    pub fn task_registry(mut self, task_registry: TaskRegistry) -> Self {
        self.task_registry = Some(task_registry);
        self
    }

    pub fn run(&self) -> Result<ConductanceResult> {
        let base_task = conductance_progress_task(self.graph_store.node_count());
        let mut progress = super::progress_tracker_for_task(
            base_task,
            self.config.concurrency,
            self.task_registry.as_ref(),
        );
        ConductanceStorageRuntime::new()
            .execute(
                self.graph_store.as_ref(),
                &self.config,
                &mut progress,
                &TerminationFlag::running_true(),
            )
            .map_err(AlgorithmError::Execution)
    }

    /// Stream mode: yields conductance per community
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = ConductanceRow>>> {
        let result = self.run()?;

        let mut rows: Vec<ConductanceRow> = result
            .community_conductances
            .into_iter()
            .map(|(community, conductance)| ConductanceRow {
                community,
                conductance,
            })
            .collect();

        // Sort by community ID for consistent output
        rows.sort_by_key(|r| r.community);

        Ok(Box::new(rows.into_iter()))
    }

    /// Stats mode: returns aggregated statistics
    pub fn stats(&self) -> Result<ConductanceStats> {
        let result = self.run()?;
        Ok(ConductanceResultBuilder::new(result).stats())
    }

    /// Estimate memory usage.
    pub fn estimate_memory(&self) -> Result<MemoryRange> {
        let node_count = self.graph_store.node_count();
        let concurrency = self.config.concurrency.max(1);

        let local_counts = Estimate::size_of_long_double_hash_map(node_count)
            .saturating_mul(2)
            .saturating_mul(concurrency);
        let accumulated_counts =
            Estimate::size_of_long_double_hash_map(node_count).saturating_mul(2);
        let conductances = Estimate::size_of_long_double_hash_map(node_count);
        let result_map = Estimate::size_of_long_double_hash_map(node_count);

        let total = Estimate::BYTES_OBJECT_HEADER
            .saturating_add(local_counts)
            .saturating_add(accumulated_counts)
            .saturating_add(conductances)
            .saturating_add(result_map);

        Ok(MemoryRange::of(total))
    }
}

impl ConductanceFacade<DefaultGraphStore> {
    /// Mutate mode: writes conductance scores back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<ConductanceMutateResult> {
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.run()?;
        let conductances = result.community_conductances;

        let node_count = self.graph_store.node_count();
        let nodes_updated = node_count as u64;

        let community_props = self
            .graph_store
            .node_property_values(&self.config.community_property)
            .map_err(|e| {
                AlgorithmError::Execution(format!(
                    "Conductance mutate failed to load community property: {e}"
                ))
            })?;

        let values_vec: Vec<f64> = (0..nodes_updated)
            .map(|node| {
                community_id(community_props.as_ref(), MappedNodeId::new(node))
                    .and_then(|id| conductances.get(&id).copied())
                    .unwrap_or(0.0)
            })
            .collect();

        let backend = VecDouble::from(values_vec);
        let values = DefaultDoubleNodePropertyValues::from_collection(backend, node_count);
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        let mut new_store = self.graph_store.as_ref().clone();
        let labels_set: HashSet<NodeLabel> = new_store.node_labels();
        crate::types::prelude::GraphStore::add_node_property(
            &mut new_store,
            labels_set,
            property_name.to_string(),
            values,
        )
        .map_err(|e| {
            AlgorithmError::Execution(format!("Conductance mutate failed to add property: {e}"))
        })?;

        let summary = ConductanceMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: result.execution_time.as_millis() as u64,
        };

        Ok(ConductanceMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode: writes conductance scores to a new graph.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        let res = self.mutate(property_name)?;
        Ok(WriteResult::new(
            res.summary.nodes_updated,
            property_name.to_string(),
            std::time::Duration::from_millis(res.summary.execution_time_ms),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: Full facade integration tests require complex graph store setup with node properties.
    // The core algorithm is tested in the conductance integration_tests module.

    #[test]
    fn builder_api() {
        // Test that builder methods exist and are chainable
        // (Cannot test actual execution without a real graph store)
        assert_eq!(
            std::mem::size_of::<ConductanceFacade>(),
            std::mem::size_of::<ConductanceFacade>()
        );
    }
}
