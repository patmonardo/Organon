//! Dijkstra Facade
//!
//! **What is it?**: Shortest path algorithm using priority queue (Dijkstra's algorithm)
//! **Why care?**: Finds optimal paths by weight, guarantees shortest path in non-negative graphs
//! **Complexity**: O((V + E) log V) with binary heap, O(V²) with simple implementation
//! **Best for**: Weighted graphs with non-negative edge weights
//!
//! ## How Dijkstra Works
//!
//! Dijkstra finds shortest paths from a source node by:
//! 1. Starting with source node distance = 0, others = infinity
//! 2. Using priority queue to always expand lowest-distance node
//! 3. Relaxing edges: `distance[v] = min(distance[v], distance[u] + weight(u,v))`
//! 4. Continuing until target reached or all reachable nodes visited
//!
//! ## Example
//!
//! ```rust,no_run
//! # use gds::Graph;
//! # let graph: Graph = unimplemented!();
//! let paths = graph
//!     .dijkstra()
//!     .source(42)
//!     .target(99)
//!     .weight_property("cost")
//!     .stream()?
//!     .collect::<Vec<_>>();
//! ```

use crate::algo::algorithms::Result;
use crate::algo::dijkstra::{
    create_targets, DijkstraComputationRuntime, DijkstraConfig, DijkstraMutateResult,
    DijkstraMutationSummary, DijkstraResult, DijkstraResultBuilder, DijkstraStats,
    DijkstraStorageRuntime, DijkstraWriteSummary,
};
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::memory::MemoryRange;
use crate::types::graph::id_map::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

// Import upgraded systems
use crate::algo::algorithms::pathfinding::{PathFindingResult, PathResult};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::task::progress::TaskProgressTracker;
use crate::task::progress::{TaskRegistryFactory, Tasks};

// ============================================================================
// Facade Type
// ============================================================================

/// Dijkstra algorithm builder - fluent configuration
///
/// Use this to configure and run Dijkstra with custom parameters.
/// Supports multiple execution modes via method chaining.
///
/// ## Default Configuration
/// - source: 0 (must be set explicitly)
/// - targets: empty (compute all reachable paths)
/// - weight_property: "weight"
/// - direction: "outgoing"
/// - track_relationships: false
/// - concurrency: 4
///
/// ## Example
/// ```rust,no_run
/// # use gds::Graph;
/// # let graph: Graph = unimplemented!();
/// # use gds::procedures::pathfinding::DijkstraBuilder;
/// let builder = graph.dijkstra()
///     .source(42)
///     .target(99)
///     .weight_property("cost")
///     .direction("outgoing");
/// ```
pub struct DijkstraFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: DijkstraConfig,
    /// Property name for edge weights
    weight_property: String,
    /// Progress tracking components
    task_registry_factory: Option<Box<dyn TaskRegistryFactory>>,
    user_log_registry_factory: Option<Box<dyn TaskRegistryFactory>>, // Placeholder for now
}

/// Backwards-compatible alias (builder-style naming).
pub type DijkstraBuilder<Store = DefaultGraphStore> = DijkstraFacade<Store>;

impl<Store: GraphStoreRead + ?Sized> DijkstraFacade<Store> {
    /// Create a new Dijkstra builder bound to a live graph store.
    ///
    /// Defaults:
    /// - source: None (must be set)
    /// - targets: empty (compute all reachable paths)
    /// - weight_property: "weight"
    /// - direction: "outgoing"
    /// - track_relationships: false
    /// - concurrency: 4
    /// - progress tracking: None (uses defaults)
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: DijkstraConfig::default(),
            weight_property: "weight".to_string(),
            task_registry_factory: None,
            user_log_registry_factory: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: DijkstraConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            weight_property: config.weight_property.clone(),
            config,
            task_registry_factory: None,
            user_log_registry_factory: None,
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: DijkstraConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: DijkstraConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.weight_property = config.weight_property.clone();
        self.config = config;
        Ok(self)
    }

    /// Set source node (MappedNodeId)
    pub fn source_node(mut self, source: MappedNodeId) -> Self {
        self.config.source_node = source;
        self
    }

    /// Set source node
    ///
    /// The algorithm starts path computation from this node.
    /// Must be a valid node ID in the graph.
    pub fn source(self, source: u64) -> Self {
        self.source_node(MappedNodeId::new(source))
    }

    /// Set single target node
    ///
    /// If specified, algorithm stops when target is reached.
    /// If not specified, computes paths to all reachable nodes.
    pub fn target(self, target: u64) -> Self {
        self.target_node(MappedNodeId::new(target))
    }

    pub fn target_node(self, target: MappedNodeId) -> Self {
        self.target_nodes(vec![target])
    }

    /// Set multiple target nodes
    ///
    /// Algorithm computes shortest paths to all specified targets.
    pub fn targets(self, targets: Vec<u64>) -> Self {
        self.target_nodes(targets.into_iter().map(MappedNodeId::new).collect())
    }

    pub fn target_nodes(mut self, targets: Vec<MappedNodeId>) -> Self {
        self.config.target_nodes = targets;
        self
    }

    /// Set weight property name
    ///
    /// Property must exist on relationships and contain numeric values.
    /// Default: "weight"
    pub fn weight_property(mut self, property: &str) -> Self {
        self.weight_property = property.to_string();
        self.config.weight_property = property.to_string();
        self
    }

    /// Set relationship types filter
    pub fn relationship_types(mut self, relationship_types: Vec<String>) -> Self {
        self.config.relationship_types = relationship_types;
        self
    }

    /// Set traversal direction
    ///
    /// Options: "incoming", "outgoing", "both"
    /// Default: "outgoing"
    pub fn direction(mut self, direction: &str) -> Self {
        self.config.direction = direction.to_string();
        self
    }

    /// Enable relationship tracking in results
    ///
    /// When true, results include relationship IDs along paths.
    /// Slightly more memory usage but enables path reconstruction.
    pub fn track_relationships(mut self, track: bool) -> Self {
        self.config.track_relationships = track;
        self
    }

    /// Enable heuristic function (A* behavior)
    pub fn use_heuristic(mut self, enabled: bool) -> Self {
        self.config.use_heuristic = enabled;
        self
    }

    /// Set concurrency level
    ///
    /// Number of parallel threads to use.
    /// Higher values = faster on large graphs, but more memory.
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

    fn compute(self) -> Result<PathFindingResult<MappedNodeId>> {
        let concurrency = self.config.concurrency;
        let mut progress_tracker =
            TaskProgressTracker::with_concurrency(Tasks::leaf("dijkstra".to_string()), concurrency);
        let termination_flag = TerminationFlag::running_true();

        progress_tracker.begin_subtask_unknown();
        let result = self.compute_with_context(&mut progress_tracker, &termination_flag);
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
        termination_flag: &TerminationFlag,
    ) -> Result<PathFindingResult<MappedNodeId>> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        if self.weight_property.is_empty() {
            return Err(AlgorithmError::Execution(
                "weight_property cannot be empty".to_string(),
            ));
        }

        if !termination_flag.running() {
            return Err(AlgorithmError::Execution(
                "Dijkstra computation terminated".to_string(),
            ));
        }

        let source_node = self.config.source_node;
        let targets = create_targets(self.config.target_nodes.clone());

        let mut storage = DijkstraStorageRuntime::new(
            source_node,
            self.config.track_relationships,
            self.config.concurrency,
            self.config.use_heuristic,
        );

        let mut computation = DijkstraComputationRuntime::new(
            source_node,
            self.config.track_relationships,
            self.config.concurrency,
            self.config.use_heuristic,
        );

        // Use selectors so the algorithm consumes the requested weight property.
        // (If no selector is provided, DefaultGraph may auto-select only when exactly one exists.)
        let rel_types: HashSet<RelationshipType> = if self.config.relationship_types.is_empty() {
            self.graph_store.relationship_types()
        } else {
            RelationshipType::list_of(self.config.relationship_types.clone())
                .into_iter()
                .collect()
        };
        let selectors: HashMap<RelationshipType, String> = rel_types
            .iter()
            .map(|t| (t.clone(), self.weight_property.clone()))
            .collect();
        let orientation = match self.config.direction.as_str() {
            "incoming" => Orientation::Reverse,
            "both" => Orientation::Undirected,
            _ => Orientation::Natural,
        };

        let graph_view = self
            .graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, orientation)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;
        self.config.validate_targets(graph_view.node_count())?;

        let start = std::time::Instant::now();
        let result: DijkstraResult = storage.compute_dijkstra_with_context(
            &mut computation,
            targets,
            Some(graph_view.as_ref()),
            0, // Traverse outgoing edges of the already oriented graph view.
            progress_tracker,
            termination_flag,
        )?;
        DijkstraResultBuilder::new(result, start.elapsed()).build_mapped_result()
    }

    /// Execute the algorithm and return iterator over path results
    ///
    /// Returns paths from source to target(s) in order of discovery.
    ///
    /// Use this when you want individual path results:
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// # use gds::procedures::pathfinding::DijkstraBuilder;
    /// let builder = graph.dijkstra().source(0).target(5);
    /// for path in builder.stream()? {
    ///     println!("Path: {:?}, Cost: {}", path.path, path.cost);
    /// }
    /// ```
    pub fn stream(self) -> Result<Box<dyn Iterator<Item = PathResult>>> {
        Ok(Box::new(self.stream_mapped()?.map(PathResult::from)))
    }

    /// Return paths with IDs in the input store's mapped node domain.
    pub fn stream_mapped(self) -> Result<Box<dyn Iterator<Item = PathResult<MappedNodeId>>>> {
        let result = self.compute()?;
        Ok(Box::new(result.paths.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<PathResult>> {
        Ok(self
            .stream_mapped_with_context(progress_tracker, termination_flag)?
            .into_iter()
            .map(PathResult::from)
            .collect())
    }

    pub fn stream_mapped_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<PathResult<MappedNodeId>>> {
        Ok(self
            .compute_with_context(progress_tracker, termination_flag)?
            .paths)
    }

    /// Stats mode: Get aggregated statistics
    ///
    /// Returns computation statistics without individual paths.
    ///
    /// Use this when you want performance metrics:
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// # use gds::procedures::pathfinding::DijkstraBuilder;
    /// let builder = graph.dijkstra().source(0);
    /// let stats = builder.stats()?;
    /// println!("Found {} paths in {}ms", stats.paths_found, stats.execution_time_ms);
    /// ```
    pub fn stats(self) -> Result<DijkstraStats> {
        let has_targets = !self.config.target_nodes.is_empty();
        let result = self.compute()?;
        Ok(Self::stats_from_result(result, has_targets))
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<DijkstraStats> {
        let has_targets = !self.config.target_nodes.is_empty();
        let result = self.compute_with_context(progress_tracker, termination_flag)?;
        Ok(Self::stats_from_result(result, has_targets))
    }

    fn stats_from_result(
        result: PathFindingResult<MappedNodeId>,
        has_targets: bool,
    ) -> DijkstraStats {
        let nodes_expanded = result
            .metadata
            .additional
            .get("nodes_expanded")
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0);
        let edges_considered = result
            .metadata
            .additional
            .get("edges_considered")
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0);
        let max_queue_size = result
            .metadata
            .additional
            .get("max_queue_size")
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0);
        DijkstraStats {
            paths_found: result.paths.len() as u64,
            execution_time_ms: result.metadata.execution_time.as_millis() as u64,
            nodes_expanded,
            edges_considered,
            max_queue_size,
            target_reached: !result.paths.is_empty() && has_targets,
        }
    }
}

impl DijkstraFacade<DefaultGraphStore> {
    /// Mutate mode: Compute and store as node property
    ///
    /// Stores shortest path distances as a node property.
    /// Property contains distance from source to each reachable node.
    ///
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// # use gds::procedures::pathfinding::DijkstraBuilder;
    /// let builder = graph.dijkstra().source(0);
    /// let result = builder.mutate("distance")?;
    /// println!("Updated {} nodes", result.nodes_updated);
    /// ```
    pub fn mutate(self, property_name: &str) -> Result<DijkstraMutateResult> {
        if property_name.is_empty() {
            return Err(AlgorithmError::Execution(
                "property_name cannot be empty".to_string(),
            ));
        }
        let graph_store = Arc::clone(&self.graph_store);
        let result = self.compute()?;
        let paths = result.paths;

        let updated_store = crate::algo::algorithms::pathfinding::build_path_relationship_store(
            graph_store.as_ref(),
            property_name,
            &paths,
        )?;

        let summary = DijkstraMutationSummary {
            nodes_updated: paths.len() as u64,
            property_name: property_name.to_string(),
            execution_time_ms: result.metadata.execution_time.as_millis() as u64,
        };

        Ok(DijkstraMutateResult {
            summary,
            updated_store,
        })
    }

    /// Write mode: Compute and persist to storage
    ///
    /// Persists shortest paths and distances to storage backend.
    ///
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// # use gds::procedures::pathfinding::DijkstraBuilder;
    /// let builder = graph.dijkstra().source(0);
    /// let result = builder.write("paths")?;
    /// println!("Wrote {} nodes", result.nodes_written);
    /// ```
    pub fn write(self, property_name: &str) -> Result<DijkstraWriteSummary> {
        if property_name.is_empty() {
            return Err(AlgorithmError::Execution(
                "property_name cannot be empty".to_string(),
            ));
        }
        let res = self.mutate(property_name)?;
        Ok(DijkstraWriteSummary {
            nodes_written: res.summary.nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: res.summary.execution_time_ms,
        })
    }
}

impl<Store: GraphStoreRead + ?Sized> DijkstraFacade<Store> {
    /// Estimate memory requirements for Dijkstra execution
    ///
    /// Returns a memory range estimate based on:
    /// - Priority queue storage (heap for open set)
    /// - Distance arrays
    /// - Path tracking (if enabled)
    /// - Graph structure overhead
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();

        // Priority queue (open set) - worst case: all nodes in queue
        let priority_queue_memory = node_count * 32; // node_id + distance + heap overhead

        // Distance array (8 bytes per node)
        let distance_array_memory = node_count * 8;

        // Path tracking: predecessor array (8 bytes per node)
        let path_tracking_memory = if self.config.track_relationships {
            node_count * 8
        } else {
            0
        };

        // Graph structure overhead
        let avg_degree = 10.0;
        let relationship_count = (node_count as f64 * avg_degree) as usize;
        let graph_overhead = relationship_count * 16;

        let total_memory =
            priority_queue_memory + distance_array_memory + path_tracking_memory + graph_overhead;

        let overhead = total_memory / 5; // 20% overhead
        MemoryRange::of_range(total_memory, total_memory + overhead)
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::progress::NoopProgressTracker;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};
    use std::sync::Arc;

    fn store() -> Arc<DefaultGraphStore> {
        let config = RandomGraphConfig {
            seed: Some(3),
            node_count: 8,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        Arc::new(DefaultGraphStore::random(&config).unwrap())
    }

    fn mapped(node_id: u64) -> MappedNodeId {
        MappedNodeId::new(node_id)
    }

    #[test]
    fn test_builder_defaults() {
        let builder = DijkstraBuilder::new(store());
        assert_eq!(builder.config.source_node, mapped(0));
        assert!(builder.config.target_nodes.is_empty());
        assert_eq!(builder.weight_property, "weight");
        assert_eq!(builder.config.direction, "outgoing");
        assert!(!builder.config.track_relationships);
        assert_eq!(builder.config.concurrency, 4);
    }

    #[test]
    fn test_builder_fluent_chain() {
        let builder = DijkstraBuilder::new(store())
            .source(42)
            .target(99)
            .weight_property("cost")
            .direction("incoming")
            .track_relationships(true)
            .concurrency(8);

        assert_eq!(builder.config.source_node, mapped(42));
        assert_eq!(builder.config.target_nodes, vec![mapped(99)]);
        assert_eq!(builder.weight_property, "cost");
        assert_eq!(builder.config.direction, "incoming");
        assert!(builder.config.track_relationships);
        assert_eq!(builder.config.concurrency, 8);
    }

    #[test]
    fn mapped_stream_rejects_targets_outside_the_graph() {
        let result = DijkstraFacade::new(store())
            .source_node(MappedNodeId::ZERO)
            .target_node(MappedNodeId::new(u64::MAX))
            .stream_mapped();
        assert!(matches!(result, Err(AlgorithmError::InvalidGraph(message))
            if message.contains("target node id out of range")));
    }

    #[test]
    fn test_validate_invalid_concurrency_on_typed_command() {
        let builder = DijkstraBuilder::new(store())
            .source_node(mapped(0))
            .concurrency(0);
        assert!(builder.config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_concurrency() {
        let builder = DijkstraBuilder::new(store()).source(0).concurrency(0);
        assert!(builder.config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_direction() {
        let builder = DijkstraBuilder::new(store()).source(0).direction("invalid");
        assert!(builder.config.validate().is_err());
    }

    #[test]
    fn test_validate_empty_weight_property() {
        let builder = DijkstraBuilder::new(store()).source(0).weight_property("");
        assert!(builder.stream().is_err());
    }

    #[test]
    fn test_validate_valid_config() {
        let builder = DijkstraBuilder::new(store())
            .source(0)
            .target(5)
            .weight_property("cost")
            .direction("outgoing");
        assert!(builder.config.validate().is_ok());
    }

    #[test]
    fn test_stream_requires_validation() {
        let builder = DijkstraBuilder::new(store())
            .source_node(mapped(0))
            .concurrency(0);
        assert!(builder.stream().is_err());
    }

    #[test]
    fn context_execution_honors_pre_terminated_request() {
        let mut progress_tracker = NoopProgressTracker;
        let termination_flag = TerminationFlag::stop_running();

        let result = DijkstraBuilder::new(store())
            .source(0)
            .stream_with_context(&mut progress_tracker, &termination_flag);

        assert!(
            matches!(result, Err(AlgorithmError::Execution(message)) if message.contains("terminated"))
        );
    }

    #[test]
    fn test_stats_requires_validation() {
        let builder = DijkstraBuilder::new(store()).direction("invalid");
        assert!(builder.stats().is_err());
    }

    #[test]
    fn test_mutate_requires_validation() {
        let builder = DijkstraBuilder::new(store()).source(0); // Valid config but...
        assert!(builder.mutate("").is_err()); // Empty property name
    }

    #[test]
    fn test_mutate_validates_property_name() {
        let builder = DijkstraBuilder::new(store()).source(0);
        assert!(builder.mutate("distance").is_ok());
    }

    #[test]
    fn test_write_validates_property_name() {
        let builder = DijkstraBuilder::new(store()).source(0);
        assert!(builder.write("paths").is_ok());
    }
}
