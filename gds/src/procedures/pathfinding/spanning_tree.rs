//! Spanning Tree (Prim) Facade
//!
//! Computes a minimum or maximum spanning tree rooted at a start node.

use crate::algo::algorithms::Result;
use crate::algo::spanning_tree::{
    SpanningTreeComputationRuntime, SpanningTreeConfig, SpanningTreeMutateResult,
    SpanningTreeMutationSummary, SpanningTreeResult, SpanningTreeResultBuilder, SpanningTreeRow,
    SpanningTreeStats, SpanningTreeStorageRuntime, SpanningTreeWriteSummary,
};
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

// Import upgraded systems
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::progress::ProgressTracker;
use crate::task::progress::TaskProgressTracker;
use crate::task::progress::TaskRegistryFactory;
use crate::task::progress::Tasks;

/// Spanning tree facade builder.
///
/// Defaults:
/// - start_node: None (must be set)
/// - compute_minimum: true
/// - relationship_types: all
/// - direction: "undirected" (MST semantics)
/// - weight_property: "weight"
/// - concurrency: 4
pub struct SpanningTreeFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: SpanningTreeConfig,
    /// Progress tracking components
    task_registry_factory: Option<Box<dyn TaskRegistryFactory>>,
    user_log_registry_factory: Option<Box<dyn TaskRegistryFactory>>, // Placeholder for now
}

/// Backwards-compatible alias (builder-style naming).
pub type SpanningTreeBuilder<Store = DefaultGraphStore> = SpanningTreeFacade<Store>;

impl<Store: GraphStoreRead + ?Sized> SpanningTreeFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: SpanningTreeConfig::default(),
            task_registry_factory: None,
            user_log_registry_factory: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: SpanningTreeConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            config,
            task_registry_factory: None,
            user_log_registry_factory: None,
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: SpanningTreeConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: SpanningTreeConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    /// Set start node
    ///
    /// The algorithm starts the spanning tree from this node.
    /// Must be a valid node ID in the graph.
    pub fn start_node(self, start_node: u64) -> Self {
        self.start_mapped_node(MappedNodeId::new(start_node))
    }

    pub fn start_node_id(self, start_node: u32) -> Self {
        self.start_node(u64::from(start_node))
    }

    pub fn start_mapped_node(mut self, start_node: MappedNodeId) -> Self {
        self.config.start_node_id = start_node;
        self
    }

    /// Set whether to compute minimum or maximum spanning tree
    ///
    /// If true, computes minimum spanning tree (MST).
    /// If false, computes maximum spanning tree.
    /// Default: true
    pub fn compute_minimum(mut self, compute_minimum: bool) -> Self {
        self.config.compute_minimum = compute_minimum;
        self
    }

    /// Set weight property name
    ///
    /// Property must exist on relationships and contain numeric values.
    /// Default: "weight"
    pub fn weight_property(mut self, property: &str) -> Self {
        self.config.weight_property = property.to_string();
        self
    }

    /// Restrict traversal to the provided relationship types.
    ///
    /// Empty means all relationship types.
    pub fn relationship_types(mut self, relationship_types: Vec<String>) -> Self {
        self.config.relationship_types = relationship_types;
        self
    }

    /// Set traversal direction.
    ///
    /// Accepted values: "outgoing", "incoming", "undirected" (default).
    pub fn direction(mut self, direction: &str) -> Self {
        self.config.direction = direction.to_string();
        self
    }

    /// Set concurrency level
    ///
    /// Number of parallel threads to use.
    /// Spanning tree benefits from parallelism in large graphs.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// Set task registry factory for progress tracking
    pub fn task_registry_factory(mut self, factory: Box<dyn TaskRegistryFactory>) -> Self {
        self.task_registry_factory = Some(factory);
        self
    }

    /// Set user log registry factory for progress tracking
    pub fn user_log_registry_factory(mut self, factory: Box<dyn TaskRegistryFactory>) -> Self {
        self.user_log_registry_factory = Some(factory);
        self
    }

    fn validate(&self) -> Result<()> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))
    }

    fn compute(self) -> Result<SpanningTreeResult> {
        let relationship_count = self.graph_store.relationship_count();
        let concurrency = self.config.concurrency;
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("spanning_tree".to_string(), relationship_count),
            concurrency,
        );
        let termination = TerminationFlag::running_true();

        progress_tracker.begin_subtask_with_volume(relationship_count);
        let result = self.compute_with_context(&mut progress_tracker, &termination);
        match result {
            Ok(value) => {
                progress_tracker.end_subtask();
                Ok(value)
            }
            Err(error) => {
                progress_tracker.end_subtask_with_failure();
                Err(error)
            }
        }
    }

    fn compute_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<SpanningTreeResult> {
        self.validate()?;
        if !termination.running() {
            return Err(AlgorithmError::Execution(
                "Spanning tree computation terminated".to_string(),
            ));
        }

        let start_node_id = self.config.start_node_id;

        let rel_types: HashSet<RelationshipType> = if self.config.relationship_types.is_empty() {
            self.graph_store.relationship_types()
        } else {
            RelationshipType::list_of(self.config.relationship_types.clone())
                .into_iter()
                .collect()
        };

        let orientation = self.config.orientation();

        let selectors: HashMap<RelationshipType, String> = rel_types
            .iter()
            .map(|t| (t.clone(), self.config.weight_property.clone()))
            .collect();

        let graph_view = self
            .graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, orientation)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;

        let storage = SpanningTreeStorageRuntime::new(
            start_node_id,
            self.config.compute_minimum,
            self.config.concurrency,
        );
        let mut computation = SpanningTreeComputationRuntime::new(
            start_node_id,
            self.config.compute_minimum,
            graph_view.node_count(),
            self.config.concurrency,
        );

        let start = Instant::now();
        let tree = storage
            .compute_spanning_tree_with_context(
                &mut computation,
                Some(graph_view.as_ref()),
                0, // The graph view already has the requested orientation.
                progress_tracker,
                termination,
            )
            .map_err(|e| {
                AlgorithmError::Execution(format!("Spanning tree computation failed: {e}"))
            })?;

        let computation_time_ms = start.elapsed().as_millis() as u64;
        Ok(SpanningTreeResult::new(tree, computation_time_ms))
    }

    pub fn stream_mapped(self) -> Result<Box<dyn Iterator<Item = SpanningTreeRow<MappedNodeId>>>> {
        let rows = SpanningTreeResultBuilder::new(self.compute()?).mapped_rows();
        Ok(Box::new(rows.into_iter()))
    }

    /// Stream mode: yield per-node rows.
    pub fn stream(self) -> Result<Box<dyn Iterator<Item = SpanningTreeRow>>> {
        let result = self.compute()?;
        let rows = SpanningTreeResultBuilder::new(result).rows();
        Ok(Box::new(rows.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<SpanningTreeRow>> {
        let result = self.compute_with_context(progress_tracker, termination)?;
        Ok(SpanningTreeResultBuilder::new(result).rows())
    }

    /// Stats mode: aggregated tree stats.
    pub fn stats(self) -> Result<SpanningTreeStats> {
        let result = self.compute()?;
        Ok(SpanningTreeResultBuilder::new(result).stats())
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<SpanningTreeStats> {
        let result = self.compute_with_context(progress_tracker, termination)?;
        Ok(SpanningTreeResultBuilder::new(result).stats())
    }

    /// Estimate memory requirements for spanning tree execution
    ///
    /// Returns a memory range estimate based on:
    /// - Priority queue storage (for Prim's algorithm)
    /// - Tree structure storage (parent and cost arrays)
    /// - Graph structure overhead
    ///
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// let builder = graph.spanning_tree().start_node(0);
    /// let memory = builder.estimate_memory();
    /// println!("Estimated memory: {} bytes", memory.max());
    /// ```
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();

        // Priority queue (open set) - worst case: all nodes in queue
        // Each entry: node_id (8 bytes) + cost (8 bytes) + heap overhead (16 bytes) = 32 bytes
        let priority_queue_memory = node_count * 32;

        let tree_storage_memory =
            node_count * (std::mem::size_of::<Option<MappedNodeId>>() + std::mem::size_of::<f64>());

        // Java memory model includes a visited bitset; round up to whole bytes.
        let visited_memory = node_count.div_ceil(8);

        // Graph adjacency/selector overhead is proportional to actual projected relationships.
        let graph_overhead = relationship_count * 16; // ~16 bytes per relationship

        let total_memory =
            priority_queue_memory + tree_storage_memory + visited_memory + graph_overhead;

        // Add 20% overhead for algorithm-specific structures
        let overhead = total_memory / 5;
        let total_with_overhead = total_memory + overhead;

        MemoryRange::of_range(total_memory, total_with_overhead)
    }
}

impl SpanningTreeFacade<DefaultGraphStore> {
    pub fn mutate(self, property_name: &str) -> Result<SpanningTreeMutateResult> {
        self.validate()?;
        if property_name.is_empty() {
            return Err(AlgorithmError::Execution(
                "property_name cannot be empty".to_string(),
            ));
        }
        let graph_store = Arc::clone(&self.graph_store);
        let result = self.compute()?;
        let execution_time_ms = result.computation_time_ms;
        let paths = SpanningTreeResultBuilder::new(result).mapped_paths();

        let updated_store = crate::algo::algorithms::pathfinding::build_path_relationship_store(
            graph_store.as_ref(),
            property_name,
            &paths,
        )?;

        let summary = SpanningTreeMutationSummary {
            nodes_updated: paths.len() as u64,
            property_name: property_name.to_string(),
            execution_time_ms,
        };
        Ok(SpanningTreeMutateResult {
            summary,
            updated_store,
        })
    }

    pub fn write(self, property_name: &str) -> Result<SpanningTreeWriteSummary> {
        self.validate()?;
        if property_name.is_empty() {
            return Err(AlgorithmError::Execution(
                "property_name cannot be empty".to_string(),
            ));
        }
        let res = self.mutate(property_name)?;
        Ok(SpanningTreeWriteSummary {
            nodes_written: res.summary.nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: res.summary.execution_time_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procedures::GraphFacade;
    use crate::task::progress::NoopProgressTracker;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn store() -> Arc<DefaultGraphStore> {
        let config = RandomGraphConfig {
            seed: Some(11),
            node_count: 12,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        Arc::new(DefaultGraphStore::random(&config).unwrap())
    }

    #[test]
    fn test_builder_defaults() {
        let builder = SpanningTreeBuilder::new(store());
        assert_eq!(builder.config.start_node_id, MappedNodeId::ZERO);
        assert!(builder.config.compute_minimum);
        assert!(builder.config.relationship_types.is_empty());
        assert_eq!(builder.config.direction, "undirected");
        assert_eq!(builder.config.weight_property, "weight");
        assert_eq!(builder.config.concurrency, 1);
    }

    #[test]
    fn test_stream_smoke() {
        let store = store();
        let rows: Vec<_> = GraphFacade::new(store)
            .spanning_tree()
            .start_node(0)
            .compute_minimum(true)
            .stream()
            .unwrap()
            .collect();

        assert!(!rows.is_empty());
    }

    #[test]
    fn test_stats_smoke() {
        let store = store();
        let stats = GraphFacade::new(store)
            .spanning_tree()
            .start_node(0)
            .compute_minimum(true)
            .stats()
            .unwrap();

        assert!(stats.effective_node_count > 0);
    }

    #[test]
    fn wide_start_id_is_validated_by_the_graph() {
        let error = SpanningTreeFacade::new(store())
            .start_node(u64::from(u32::MAX) + 1)
            .stats()
            .unwrap_err();
        assert!(error.to_string().contains("start node id out of range"));
    }

    #[test]
    fn facade_honors_pre_terminated_request() {
        let mut progress_tracker = NoopProgressTracker;
        let termination = TerminationFlag::stop_running();

        let error = SpanningTreeFacade::new(store())
            .start_node(0)
            .stream_with_context(&mut progress_tracker, &termination)
            .unwrap_err();

        assert!(error.to_string().contains("terminated"));
    }

    #[test]
    fn test_from_spec_json_accepts_java_aliases() {
        let store = store();
        let facade = SpanningTreeFacade::from_spec_json(
            store,
            &serde_json::json!({
                "startNodeId": 0,
                "computeMinimum": false,
                "concurrency": 2,
                "relationshipTypes": ["REL"],
                "weightProperty": "weight",
                "direction": "undirected"
            }),
        )
        .unwrap();

        assert_eq!(facade.config.start_node_id, MappedNodeId::ZERO);
        assert!(!facade.config.compute_minimum);
        assert_eq!(facade.config.concurrency, 2);
        assert_eq!(facade.config.relationship_types, vec!["REL"]);
        assert_eq!(facade.config.weight_property, "weight");
    }

    #[test]
    fn test_estimate_memory_uses_actual_relationship_count() {
        let store = store();
        let relationship_count = store.relationship_count();
        let estimate = SpanningTreeFacade::new(store.clone()).estimate_memory();

        let node_count = store.node_count();
        let expected_min = node_count * 32
            + node_count
                * (std::mem::size_of::<Option<MappedNodeId>>() + std::mem::size_of::<f64>())
            + node_count.div_ceil(8)
            + relationship_count * 16;

        assert_eq!(estimate.min(), expected_min);
        assert_eq!(estimate.max(), expected_min + expected_min / 5);
    }
}
