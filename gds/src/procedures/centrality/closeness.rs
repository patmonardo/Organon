//! Closeness Centrality Facade
//!
//! **What is it?**: Measures how close a node is to all other nodes
//! **Why care?**: Finds nodes at short distances from many others in the selected traversal direction
//! **Complexity**: O(V*(V+E)) in the worst case (all-pairs BFS)
//!
//! This implementation follows the Neo4j GDS behavior:
//! - Uses MSBFS-style aggregation to compute farness and component size
//! - Centrality formula: `componentSize / farness`
//! - Optional Wasserman–Faust normalization

use crate::algo::algorithms::{CentralityScore, Result};
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::closeness::ClosenessCentralityStorageRuntime;
use crate::algo::closeness::{
    closeness_progress_task, parse_closeness_orientation, ClosenessCentralityComputationRuntime,
    ClosenessCentralityConfig, ClosenessCentralityMutateResult, ClosenessCentralityMutationSummary,
    ClosenessCentralityResult, ClosenessCentralityResultBuilder, ClosenessCentralityStats,
};
use crate::collections::backends::vec::VecDouble;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{NodeLabel, RelationshipType};
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::memory::MemoryRange;
use crate::task::progress::ProgressTracker;
use crate::task::progress::{
    EmptyTaskRegistryFactory, JobId, TaskProgressTracker, TaskRegistryFactory,
};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::{DefaultGraphStore, GraphStore};
use crate::types::properties::node::DefaultDoubleNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

/// Closeness centrality facade/builder bound to a live graph store.
#[derive(Clone)]
pub struct ClosenessCentralityFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: ClosenessCentralityConfig,
    task_registry: Arc<dyn TaskRegistryFactory>,
}

impl<Store: GraphStoreRead + ?Sized> ClosenessCentralityFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: ClosenessCentralityConfig::default(),
            task_registry: Arc::new(EmptyTaskRegistryFactory),
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(
        graph_store: Arc<Store>,
        config: ClosenessCentralityConfig,
    ) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            config,
            task_registry: Arc::new(EmptyTaskRegistryFactory),
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: ClosenessCentralityConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: ClosenessCentralityConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    /// Enable/disable Wasserman–Faust normalization.
    pub fn wasserman_faust(mut self, enabled: bool) -> Self {
        self.config.wasserman_faust = enabled;
        self
    }

    /// Direction of traversal: "outgoing", "incoming", or "both".
    ///
    /// Distances contribute to the score of the node reached by each traversal.
    pub fn direction(mut self, direction: &str) -> Self {
        self.config.direction = direction.to_string();
        self
    }

    /// Select relationship types to traverse. An empty list selects all types.
    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    /// Set concurrency level for parallel computation.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// Set the task registry factory for progress tracking and concurrency control.
    pub fn task_registry(mut self, task_registry: Arc<dyn TaskRegistryFactory>) -> Self {
        self.task_registry = task_registry;
        self
    }

    /// Compatibility alias for older builder call sites; prefer `task_registry`.
    pub fn task_registry_factory(mut self, factory: Box<dyn TaskRegistryFactory>) -> Self {
        self.task_registry = factory.into();
        self
    }

    /// Kept for compatibility with older pathfinding-style builders.
    pub fn user_log_registry_factory(self, _factory: Box<dyn TaskRegistryFactory>) -> Self {
        self
    }

    fn orientation(&self) -> Result<crate::projection::Orientation> {
        parse_closeness_orientation(&self.config.direction)
    }

    /// Validate the facade configuration.
    ///
    /// # Returns
    /// Ok(()) if configuration is valid, Err otherwise
    ///
    /// # Errors
    /// Returns an error if concurrency is not positive
    pub fn validate(&self) -> Result<()> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))
    }

    fn compute(&self) -> Result<ClosenessCentralityResult> {
        self.validate()?;

        let start = Instant::now();

        let rel_types = RelationshipType::list_of(&self.config.relationship_types)
            .into_iter()
            .collect();
        let storage = ClosenessCentralityStorageRuntime::with_relationship_types(
            self.graph_store.as_ref(),
            &rel_types,
            self.orientation()?,
        )?;
        let node_count = storage.node_count();
        if node_count == 0 {
            return Ok(ClosenessCentralityResult {
                centralities: Vec::new(),
                node_count,
                execution_time: start.elapsed(),
            });
        }

        let concurrency = Concurrency::of(self.config.concurrency.max(1));
        let computation = ClosenessCentralityComputationRuntime::new();

        let mut progress_tracker = TaskProgressTracker::with_registry(
            closeness_progress_task(node_count),
            concurrency,
            JobId::new(),
            self.task_registry.as_ref(),
        );

        // Start root then the farness leaf.
        progress_tracker.begin_subtask();
        progress_tracker
            .begin_subtask_with_description_and_volume("Farness computation", node_count);

        let termination = TerminationFlag::running_true();

        let farness_progress_handle = progress_tracker.clone();
        let on_sources_done = Arc::new(move |sources_done: usize| {
            let mut tracker = farness_progress_handle.clone();
            tracker.log_progress(sources_done);
        });

        let on_closeness_done = Arc::new(|_nodes_done: usize| {});

        let centralities = storage
            .compute_parallel(
                &computation,
                self.config.wasserman_faust,
                concurrency,
                &termination,
                on_sources_done,
                on_closeness_done,
            )
            .map_err(|e| AlgorithmError::Execution(format!("Closeness terminated: {e}")))?;

        progress_tracker.end_subtask_with_description("Farness computation");

        // The runtime computes scores in parallel already; keep a second task for Java parity.
        progress_tracker
            .begin_subtask_with_description_and_volume("Closeness computation", node_count);
        progress_tracker.log_progress(node_count);
        progress_tracker.end_subtask_with_description("Closeness computation");

        // End root.
        progress_tracker.end_subtask();

        Ok(ClosenessCentralityResult {
            centralities,
            node_count,
            execution_time: start.elapsed(),
        })
    }

    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = CentralityScore>>> {
        Ok(Box::new(self.stream_mapped()?.map(|row| CentralityScore {
            node_id: row.node_id.get(),
            score: row.score,
        })))
    }

    /// Stream scores keyed by graph-local mapped node IDs.
    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = CentralityScore<MappedNodeId>>>> {
        let result = self.compute()?;
        let iter = result
            .centralities
            .into_iter()
            .enumerate()
            .map(|(node_id, score)| CentralityScore {
                node_id: MappedNodeId::try_from(node_id)
                    .expect("graph node count must fit mapped ID space"),
                score,
            });
        Ok(Box::new(iter))
    }

    pub fn stats(&self) -> Result<ClosenessCentralityStats> {
        self.validate()?;
        let result = self.compute()?;
        Ok(ClosenessCentralityResultBuilder::new(result).stats())
    }

    /// Estimate memory requirements for closeness centrality computation.
    ///
    /// # Returns
    /// Memory range estimate (min/max bytes)
    ///
    /// # Example
    /// ```ignore
    /// # let graph = Graph::default();
    /// # use gds::procedures::centrality::ClosenessCentralityFacade;
    /// let facade = ClosenessCentralityFacade::new(graph);
    /// let memory = facade.estimate_memory();
    /// println!("Will use between {} and {} bytes", memory.min(), memory.max());
    /// ```
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();

        let concurrency = self.config.concurrency.max(1);

        // Memory for closeness scores (one f64 per node)
        let scores_memory = node_count * std::mem::size_of::<f64>();

        // Atomic accumulation arrays for farness/component (i64 per node each)
        let farness_memory = node_count * std::mem::size_of::<i64>();
        let component_memory = node_count * std::mem::size_of::<i64>();

        // Per-worker MSBFS bitsets: visit, visit_next, seen (u64 per node each)
        let msbfs_per_worker = 3 * node_count * std::mem::size_of::<u64>();
        let msbfs_memory = msbfs_per_worker * concurrency;

        // Additional overhead for executor + temporary vectors.
        let overhead = 1024 * 1024; // 1MB

        let total = scores_memory + farness_memory + component_memory + msbfs_memory + overhead;
        let total_with_overhead = total + (total / 5);

        MemoryRange::of_range(total, total_with_overhead)
    }
}

impl ClosenessCentralityFacade<DefaultGraphStore> {
    /// Mutate mode: compute scores, write them to a new graph store, and return it.
    pub fn mutate(self, property_name: &str) -> Result<ClosenessCentralityMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;
        let result = self.compute()?;
        let scores = result.centralities.clone();
        let nodes_updated = scores.len() as u64;
        let builder = ClosenessCentralityResultBuilder::new(result);

        let node_count = scores.len();
        let backend = VecDouble::from(scores);
        let values = DefaultDoubleNodePropertyValues::from_collection(backend, node_count);
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        let mut new_store = self.graph_store.as_ref().clone();
        let labels: HashSet<NodeLabel> = GraphStore::node_labels(&new_store);
        new_store
            .add_node_property(labels, property_name.to_string(), values)
            .map_err(|e| {
                AlgorithmError::Execution(format!("Closeness mutate failed to add property: {e}"))
            })?;

        let summary = ClosenessCentralityMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: builder.execution_time_ms(),
        };

        Ok(ClosenessCentralityMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode is not implemented yet for closeness.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;
        let result = self.compute()?;
        let nodes_written = result.centralities.len() as u64;
        let execution_time = result.execution_time;
        Ok(WriteResult::new(
            nodes_written,
            property_name.to_string(),
            execution_time,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn store() -> Arc<DefaultGraphStore> {
        let config = RandomGraphConfig {
            seed: Some(7),
            node_count: 8,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        Arc::new(DefaultGraphStore::random(&config).unwrap())
    }

    #[test]
    fn test_stream_returns_node_count_rows() {
        let facade = ClosenessCentralityFacade::new(store());
        let rows: Vec<_> = facade.stream().unwrap().collect();
        assert_eq!(rows.len(), 8);
    }

    #[test]
    fn test_stats_shape() {
        let facade = ClosenessCentralityFacade::new(store());
        let stats = facade.stats().unwrap();
        assert!(stats.max >= stats.min);
        assert_eq!(stats.node_count, 8);
    }

    #[test]
    fn test_mutate_validates_property_name() {
        let facade = ClosenessCentralityFacade::new(store());
        assert!(facade.clone().mutate("").is_err());
        let result = facade.mutate("closeness");
        assert!(result.is_ok());
        let mutation_result = result.unwrap();
        assert_eq!(mutation_result.summary.property_name, "closeness");
        assert!(GraphStoreRead::has_node_property(
            mutation_result.updated_store.as_ref(),
            "closeness",
        ));
    }

    #[test]
    fn test_invalid_direction_fails_fast() {
        let facade = ClosenessCentralityFacade::new(store()).direction("sideways");
        assert!(facade.stream().is_err());
    }

    #[test]
    fn test_memory_estimate_has_range() {
        let facade = ClosenessCentralityFacade::new(store()).concurrency(2);
        let memory = facade.estimate_memory();
        assert!(memory.max() >= memory.min());
    }
}
