//! K-Core Decomposition Facade
//!
//! Finds the k-core values for each node in an undirected graph.
//!
//! Parameters (Java GDS aligned):
//! - `concurrency`: parallel worker count for scan/act phases.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::kcore::{
    KCoreComputationResult, KCoreConfig, KCoreMutateResult, KCoreMutationSummary, KCoreResult,
    KCoreResultBuilder, KCoreStats, KCoreStorageRuntime,
};
use crate::collections::backends::vec::VecLong;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::TaskRegistry;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use crate::types::properties::node::DefaultLongNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use crate::types::schema::NodeLabel;
use std::collections::HashSet;
use std::sync::Arc;

/// Per-node k-core value row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct KCoreRow<NodeId = u64> {
    pub node_id: NodeId,
    pub core_value: i32,
}

/// K-Core Decomposition algorithm facade.
#[derive(Clone)]
pub struct KCoreFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: KCoreConfig,
    task_registry: Option<TaskRegistry>,
}

impl<Store: GraphStoreRead + ?Sized> KCoreFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: KCoreConfig::default(),
            task_registry: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: KCoreConfig) -> Result<Self> {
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
        let parsed: KCoreConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: KCoreConfig) -> Result<Self> {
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

    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    pub fn task_registry(mut self, task_registry: TaskRegistry) -> Self {
        self.task_registry = Some(task_registry);
        self
    }

    fn compute(&self) -> Result<KCoreResult> {
        let storage = KCoreStorageRuntime::for_config(self.graph_store.as_ref(), &self.config)?;
        let mut progress = super::progress_tracker(
            storage.progress_task(),
            self.config.concurrency,
            self.task_registry.as_ref(),
        );
        storage.execute(
            &self.config,
            &mut progress,
            &TerminationFlag::running_true(),
        )
    }

    /// Stream mode: yields `(node_id, core_value)` for every node.
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = KCoreRow>>> {
        let result = self.compute()?;
        let iter = result
            .core_values
            .into_iter()
            .enumerate()
            .map(|(node_id, core_value)| KCoreRow {
                node_id: node_id as u64,
                core_value,
            });
        Ok(Box::new(iter))
    }

    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = KCoreRow<MappedNodeId>>>> {
        Ok(Box::new(self.stream()?.map(|row| KCoreRow {
            node_id: MappedNodeId::new(row.node_id),
            core_value: row.core_value,
        })))
    }

    /// Stats mode: yields degeneracy and execution time.
    pub fn stats(&self) -> Result<KCoreStats> {
        let result = self.compute()?;
        Ok(KCoreResultBuilder::new(result).stats())
    }

    /// Estimate memory usage.
    pub fn estimate_memory(&self) -> Result<MemoryRange> {
        let node_count = self.graph_store.node_count();
        let concurrency = self.config.concurrency.max(1);

        let current_degrees_bytes = node_count.saturating_mul(8);
        let core_bytes = node_count.saturating_mul(8);
        let per_thread_examination_stack = node_count.saturating_mul(8).saturating_mul(concurrency);
        let rebuild_nodes =
            ((node_count as f64 * crate::algo::kcore::REBUILD_CONSTANT).ceil() as usize).max(1);
        let rebuild_array = rebuild_nodes.saturating_mul(8);
        let rebuild_queues = rebuild_nodes.saturating_mul(8).saturating_mul(concurrency);

        let base: usize = 32 * 1024;
        let total = base
            .saturating_add(current_degrees_bytes)
            .saturating_add(core_bytes)
            .saturating_add(per_thread_examination_stack)
            .saturating_add(rebuild_array)
            .saturating_add(rebuild_queues);

        Ok(MemoryRange::of(total))
    }

    /// Full result: returns the procedure-level k-core result.
    pub fn run(&self) -> Result<KCoreComputationResult> {
        let result = self.compute()?;
        Ok(KCoreComputationResult {
            core_values: result.core_values,
            degeneracy: result.degeneracy,
        })
    }
}

impl KCoreFacade<DefaultGraphStore> {
    /// Mutate mode: writes core values back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<KCoreMutateResult> {
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;

        let node_count = self.graph_store.node_count();
        let nodes_updated = node_count as u64;

        let longs: Vec<i64> = result.core_values.into_iter().map(i64::from).collect();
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
            AlgorithmError::Execution(format!("KCore mutate failed to add property: {e}"))
        })?;

        let summary = KCoreMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: result.execution_time.as_millis() as u64,
        };

        Ok(KCoreMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Compatibility alias for older application code.
    pub fn mutate_with_store(self, property_name: &str) -> Result<KCoreMutateResult> {
        self.mutate(property_name)
    }

    /// Write mode: writes core values to a new graph/store surface.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        let res = self.mutate(property_name)?;
        Ok(WriteResult::new(
            res.summary.nodes_updated,
            property_name.to_string(),
            std::time::Duration::from_millis(res.summary.execution_time_ms),
        ))
    }
}
