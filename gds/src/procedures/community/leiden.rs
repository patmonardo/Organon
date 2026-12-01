//! Leiden Facade
//!
//! Leiden is a state-of-the-art community detection algorithm that improves
//! upon Louvain by preventing disconnected communities through a refinement phase.
//!
//! Parameters:
//! - `gamma`: Resolution parameter (default: 1.0)
//! - `theta`: Randomness parameter for refinement (default: 0.01)
//! - `tolerance`: Convergence tolerance (default: 0.0001)
//! - `max_iterations`: Maximum iterations (default: 10)
//! - `random_seed`: Random seed for reproducibility (default: 42)

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::leiden::{
    LeidenConfig, LeidenMutateResult, LeidenMutationSummary, LeidenResult, LeidenResultBuilder,
    LeidenStats, LeidenStorageRuntime,
};
use crate::collections::backends::vec::VecLong;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::{ProgressTracker, TaskRegistry};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::{DefaultGraphStore, GraphStore};
use crate::types::properties::node::DefaultLongNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use crate::types::schema::NodeLabel;
use std::collections::HashSet;
use std::sync::Arc;

/// Per-node Leiden assignment row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct LeidenRow<NodeId = u64> {
    pub node_id: NodeId,
    pub community_id: u64,
}

/// Leiden algorithm facade.
#[derive(Clone)]
pub struct LeidenFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: LeidenConfig,
    task_registry: Option<TaskRegistry>,
}

impl<Store: GraphStoreRead + ?Sized> LeidenFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: LeidenConfig::default(),
            task_registry: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: LeidenConfig) -> Result<Self> {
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
        let parsed: LeidenConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: LeidenConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    /// Set the resolution parameter (gamma)
    ///
    /// Higher values lead to more, smaller communities.
    /// Default: 1.0
    pub fn gamma(mut self, gamma: f64) -> Self {
        self.config.gamma = gamma;
        self
    }

    /// Set the randomness parameter (theta)
    ///
    /// Controls randomness in the refinement phase.
    /// Range: [0.0, 1.0] where 0.0 is deterministic.
    /// Default: 0.01
    pub fn theta(mut self, theta: f64) -> Self {
        self.config.theta = theta;
        self
    }

    /// Set the convergence tolerance
    ///
    /// Algorithm stops when modularity improvement < tolerance.
    /// Default: 0.0001
    pub fn tolerance(mut self, tolerance: f64) -> Self {
        self.config.tolerance = tolerance;
        self
    }

    /// Set the maximum number of iterations/levels
    ///
    /// Default: 10
    pub fn max_iterations(mut self, max_iterations: usize) -> Self {
        self.config.max_iterations = max_iterations;
        self
    }

    pub fn include_intermediate_communities(
        mut self,
        include_intermediate_communities: bool,
    ) -> Self {
        self.config.include_intermediate_communities = include_intermediate_communities;
        self
    }

    /// Set random seed for reproducibility
    ///
    /// Default: 42
    pub fn random_seed(mut self, seed: u64) -> Self {
        self.config.random_seed = seed;
        self
    }

    pub fn seed_communities(mut self, seed_communities: Vec<u64>) -> Self {
        self.config.seed_communities = Some(seed_communities);
        self.config.seed_property = None;
        self
    }

    /// Read initial labels from a Node column. Nulls get unique generated labels.
    pub fn seed_property(mut self, property: &str) -> Self {
        self.config.seed_property = Some(property.to_owned());
        self.config.seed_communities = None;
        self
    }

    /// Select Link types for the undirected graph view. An empty list selects all types.
    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    /// Use the selected Link column as weights. Null values carry zero weight.
    pub fn relationship_weight_property(mut self, property: &str) -> Self {
        self.config.relationship_weight_property = Some(property.to_owned());
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    pub fn task_registry(mut self, task_registry: TaskRegistry) -> Self {
        self.task_registry = Some(task_registry);
        self
    }

    fn validate(&self) -> Result<()> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))
    }

    fn compute(&self) -> Result<LeidenResult> {
        let storage = LeidenStorageRuntime::for_config(self.graph_store.as_ref(), &self.config)?;
        let mut progress = super::progress_tracker(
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

    fn compute_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LeidenResult> {
        let storage = LeidenStorageRuntime::for_config(self.graph_store.as_ref(), &self.config)?;
        storage.execute(&self.config, progress_tracker, termination_flag)
    }

    /// Stream mode: yields `(node_id, community_id)` for every node.
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = LeidenRow>>> {
        let result = self.compute()?;
        let iter = result
            .communities
            .into_iter()
            .enumerate()
            .map(|(node_id, community_id)| LeidenRow {
                node_id: node_id as u64,
                community_id,
            });
        Ok(Box::new(iter))
    }

    /// Stream graph-local node IDs alongside their numeric community labels.
    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = LeidenRow<MappedNodeId>>>> {
        Ok(Box::new(self.stream()?.map(|row| LeidenRow {
            node_id: MappedNodeId::new(row.node_id),
            community_id: row.community_id,
        })))
    }

    pub fn stream_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<LeidenRow>> {
        let result = self.compute_with_context(progress_tracker, termination_flag)?;
        Ok(result
            .communities
            .into_iter()
            .enumerate()
            .map(|(node_id, community_id)| LeidenRow {
                node_id: node_id as u64,
                community_id,
            })
            .collect())
    }

    /// Stats mode: returns aggregated statistics.
    pub fn stats(&self) -> Result<LeidenStats> {
        let result = self.compute()?;
        Ok(LeidenResultBuilder::new(result).stats())
    }

    pub fn stats_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LeidenStats> {
        let result = self.compute_with_context(progress_tracker, termination_flag)?;
        Ok(LeidenResultBuilder::new(result).stats())
    }

    pub fn run(&self) -> Result<LeidenResult> {
        self.compute()
    }

    pub fn run_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LeidenResult> {
        self.compute_with_context(progress_tracker, termination_flag)
    }

    /// Estimate memory usage.
    pub fn estimate_memory(&self) -> Result<MemoryRange> {
        // Leiden maintains community assignments and modularity-related working state.
        // Estimate is dominated by per-node arrays; relationship count affects traversal.
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();

        // Per node: community id + per-level bookkeeping (conservative).
        let per_node = if self.config.include_intermediate_communities {
            128usize.saturating_add(self.config.max_iterations.saturating_mul(8))
        } else {
            128usize
        };
        // Per relationship: scan/aggregation.
        let per_relationship = 8usize;

        let base: usize = 128 * 1024;
        let total = base
            .saturating_add(node_count.saturating_mul(per_node))
            .saturating_add(relationship_count.saturating_mul(per_relationship));

        Ok(MemoryRange::of_range(total, total.saturating_mul(3)))
    }
}

impl LeidenFacade<DefaultGraphStore> {
    /// Mutate mode: writes labels back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<LeidenMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;

        let node_count = GraphStoreRead::node_count(self.graph_store.as_ref());
        let nodes_updated = node_count as u64;

        let longs: Vec<i64> = result.communities.into_iter().map(|c| c as i64).collect();
        let backend = VecLong::from(longs);
        let values = DefaultLongNodePropertyValues::from_collection(backend, node_count);
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        let mut new_store = self.graph_store.as_ref().clone();
        let labels_set: HashSet<NodeLabel> = GraphStore::node_labels(&new_store);
        new_store
            .add_node_property(labels_set, property_name.to_string(), values)
            .map_err(|e| {
                AlgorithmError::Execution(format!("Leiden mutate failed to add property: {e}"))
            })?;

        let summary = LeidenMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: result.execution_time.as_millis() as u64,
        };

        Ok(LeidenMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode: writes labels to a new graph.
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

    #[test]
    fn test_leiden_builder() {
        // Test that builder creates correct config (without graph store for now)
        let config = LeidenConfig {
            concurrency: 4,
            gamma: 1.5,
            theta: 0.05,
            tolerance: 0.001,
            max_iterations: 20,
            include_intermediate_communities: false,
            random_seed: 123,
            seed_communities: None,
            ..LeidenConfig::default()
        };

        assert_eq!(config.gamma, 1.5);
        assert_eq!(config.theta, 0.05);
        assert_eq!(config.tolerance, 0.001);
        assert_eq!(config.max_iterations, 20);
        assert_eq!(config.random_seed, 123);
        assert!(config.seed_communities.is_none());
    }
}
