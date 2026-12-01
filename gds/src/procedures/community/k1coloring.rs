//! K1-Coloring Facade
//!
//! Greedy iterative graph coloring.
//!
//! Parameters (Java GDS aligned):
//! - `concurrency`: controls the Rayon worker pool used by coloring/validation.
//! - `max_iterations`: maximum number of coloring/validation iterations (must be >= 1).
//! - `batch_size`: accepted for parity; degree-aware partitioning is deferred.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::k1coloring::{
    K1ColoringConfig, K1ColoringMutateResult, K1ColoringMutationSummary, K1ColoringResult,
    K1ColoringResultBuilder, K1ColoringStats, K1ColoringStorageRuntime, INITIAL_FORBIDDEN_COLORS,
};
use crate::collections::backends::vec::VecLong;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::{Estimate, MemoryRange};
use crate::task::progress::TaskRegistry;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use crate::types::properties::node::DefaultLongNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use crate::types::schema::NodeLabel;
use std::collections::HashSet;
use std::sync::Arc;

/// Per-node color assignment row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct K1ColoringRow<NodeId = u64> {
    pub node_id: NodeId,
    pub color_id: u64,
}

/// K1-Coloring algorithm facade.
#[derive(Clone)]
pub struct K1ColoringFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: K1ColoringConfig,
    task_registry: Option<TaskRegistry>,
}

impl<Store: GraphStoreRead + ?Sized> K1ColoringFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: K1ColoringConfig::default(),
            task_registry: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: K1ColoringConfig) -> Result<Self> {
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
        let parsed: K1ColoringConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: K1ColoringConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    pub fn max_iterations(mut self, max_iterations: u64) -> Self {
        self.config.max_iterations = max_iterations;
        self
    }

    pub fn batch_size(mut self, batch_size: usize) -> Self {
        self.config.min_batch_size = batch_size;
        self
    }

    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    pub fn task_registry(mut self, task_registry: TaskRegistry) -> Self {
        self.task_registry = Some(task_registry);
        self
    }

    /// Full result: returns the procedure-level K1Coloring result.
    pub fn run(&self) -> Result<K1ColoringResult> {
        let storage =
            K1ColoringStorageRuntime::for_config(self.graph_store.as_ref(), &self.config)?;
        let mut progress = super::progress_tracker_for_task(
            storage.progress_task(&self.config),
            self.config.concurrency,
            self.task_registry.as_ref(),
        );
        storage.execute(
            &self.config,
            &mut progress,
            &TerminationFlag::running_true(),
        )
    }

    /// Stream mode: yields `(node_id, color_id)` for every node.
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = K1ColoringRow>>> {
        let result = self.run()?;
        let iter = result
            .colors
            .into_iter()
            .enumerate()
            .map(|(node_id, color_id)| K1ColoringRow {
                node_id: node_id as u64,
                color_id,
            });
        Ok(Box::new(iter))
    }

    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = K1ColoringRow<MappedNodeId>>>> {
        Ok(Box::new(self.stream()?.map(|row| K1ColoringRow {
            node_id: MappedNodeId::new(row.node_id),
            color_id: row.color_id,
        })))
    }

    /// Stats mode: yields convergence info + number of distinct colors used.
    pub fn stats(&self) -> Result<K1ColoringStats> {
        let result = self.run()?;
        Ok(K1ColoringResultBuilder::new(result).stats())
    }

    /// Estimate memory usage.
    pub fn estimate_memory(&self) -> Result<MemoryRange> {
        let node_count = self.graph_store.node_count();
        let concurrency = self.config.concurrency.max(1);

        let colors = Estimate::size_of_long_array(node_count);
        let nodes_to_color = Estimate::size_of_bitset(node_count).saturating_mul(2);
        let forbidden_colors =
            Estimate::size_of_bitset(INITIAL_FORBIDDEN_COLORS).saturating_mul(concurrency);

        let total = Estimate::BYTES_OBJECT_HEADER
            .saturating_add(colors)
            .saturating_add(nodes_to_color)
            .saturating_add(forbidden_colors);

        Ok(MemoryRange::of(total))
    }
}

impl K1ColoringFacade<DefaultGraphStore> {
    /// Mutate mode: writes color assignments back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<K1ColoringMutateResult> {
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.run()?;

        let node_count = self.graph_store.node_count();
        let nodes_updated = node_count as u64;

        let longs: Vec<i64> = result.colors.into_iter().map(|c| c as i64).collect();
        let backend = VecLong::from(longs);
        let values = DefaultLongNodePropertyValues::from_collection(backend, node_count);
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
            AlgorithmError::Execution(format!("K1Coloring mutate failed to add property: {e}"))
        })?;

        let summary = K1ColoringMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: result.execution_time.as_millis() as u64,
        };

        Ok(K1ColoringMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode: writes color assignments to a new graph.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        let res = self.mutate(property_name)?;
        Ok(WriteResult::new(
            res.summary.nodes_updated,
            property_name.to_string(),
            std::time::Duration::from_millis(res.summary.execution_time_ms),
        ))
    }
}
