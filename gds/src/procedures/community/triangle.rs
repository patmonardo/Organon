//! Triangle Facade
//!
//! Counts triangles in an undirected graph and returns per-node and global counts.
//!
//! Parameters (Java GDS aligned):
//! - `concurrency`: number of workers used for triangle counting
//! - `max_degree`: filter to exclude high-degree nodes, reported as -1

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::triangle::{
    TriangleConfig, TriangleMutateResult, TriangleMutationSummary, TriangleResult,
    TriangleResultBuilder, TriangleStats, TriangleStorageRuntime,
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

/// Per-node triangle count row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct TriangleRow<NodeId = u64> {
    pub node_id: NodeId,
    pub triangles: i64,
}

/// Triangle algorithm facade.
#[derive(Clone)]
pub struct TriangleFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: TriangleConfig,
    task_registry: Option<TaskRegistry>,
}

impl<Store: GraphStoreRead + ?Sized> TriangleFacade<Store> {
    /// Create a new facade bound to a live graph store.
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: TriangleConfig::default(),
            task_registry: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: TriangleConfig) -> Result<Self> {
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
        let parsed: TriangleConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: TriangleConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    /// Concurrency hint accepted for Java GDS API alignment.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// Skip nodes with degree > max_degree.
    pub fn max_degree(mut self, max_degree: u64) -> Self {
        self.config.max_degree = max_degree;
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

    /// Full result: returns both local and global counts.
    pub fn run(&self) -> Result<TriangleResult> {
        let mut progress = super::progress_tracker(
            TriangleStorageRuntime::progress_task(self.graph_store.node_count()),
            self.config.concurrency,
            self.task_registry.as_ref(),
        );
        TriangleStorageRuntime::new()
            .execute(
                self.graph_store.as_ref(),
                &self.config,
                &mut progress,
                &TerminationFlag::running_true(),
            )
            .map_err(AlgorithmError::Execution)
    }

    /// Stream mode: yields `(node_id, triangles)` for every node.
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = TriangleRow>>> {
        let result = self.run()?;
        let iter = result
            .local_triangles
            .into_iter()
            .enumerate()
            .map(|(node_id, triangles)| TriangleRow {
                node_id: node_id as u64,
                triangles,
            });
        Ok(Box::new(iter))
    }

    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = TriangleRow<MappedNodeId>>>> {
        Ok(Box::new(self.stream()?.map(|row| TriangleRow {
            node_id: MappedNodeId::new(row.node_id),
            triangles: row.triangles,
        })))
    }

    /// Stats mode: yields global triangle count.
    pub fn stats(&self) -> Result<TriangleStats> {
        let result = self.run()?;
        Ok(TriangleResultBuilder::new(result).stats())
    }

    /// Estimate memory usage.
    pub fn estimate_memory(&self) -> Result<MemoryRange> {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();

        let local_counts = node_count.saturating_mul(std::mem::size_of::<i64>());
        let adjacency_vec_headers = node_count.saturating_mul(std::mem::size_of::<Vec<usize>>());
        let adjacency_entries = relationship_count.saturating_mul(std::mem::size_of::<usize>());

        let base: usize = 64 * 1024;
        let total = base
            .saturating_add(local_counts)
            .saturating_add(adjacency_vec_headers)
            .saturating_add(adjacency_entries);

        Ok(MemoryRange::of_range(total, total.saturating_mul(2)))
    }
}

impl TriangleFacade<DefaultGraphStore> {
    /// Mutate mode: writes triangle counts back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<TriangleMutateResult> {
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.run()?;
        let local = result.local_triangles;

        let node_count = self.graph_store.node_count();
        let nodes_updated = node_count as u64;

        let backend = VecLong::from(local);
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
            AlgorithmError::Execution(format!("Triangle mutate failed to add property: {e}"))
        })?;

        let summary = TriangleMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: result.execution_time.as_millis() as u64,
        };

        Ok(TriangleMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode: writes triangle counts to a new graph.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        let res = self.mutate(property_name)?;
        Ok(WriteResult::new(
            res.summary.nodes_updated,
            property_name.to_string(),
            std::time::Duration::from_millis(res.summary.execution_time_ms),
        ))
    }
}
