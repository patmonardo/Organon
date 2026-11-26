//! DFS Facade
//!
//! **What is it?**: Depth-First Search - deep exploration before breadth expansion
//! **Why care?**: Explores entire branches before backtracking, great for topological analysis
//! **Complexity**: O(V + E) - visits each node and edge once
//! **Best for**: Topological sorting, cycle detection, connected component analysis
//!
//! ## How DFS Works
//!
//! DFS explores a graph by going as deep as possible:
//! 1. Start with source node at depth 0
//! 2. Choose one unvisited neighbor and go deeper (depth + 1)
//! 3. Continue until dead end, then backtrack to previous node
//! 4. Try other unvisited neighbors from each backtracked node
//! 5. Continue until all reachable nodes visited
//!
//! ## Example
//!
//! ```rust,no_run
//! # use gds::Graph;
//! # let graph: Graph = unimplemented!();
//! let traversal = graph
//!     .dfs()
//!     .source(42)
//!     .max_depth(10)
//!     .track_paths(true)
//!     .targets(vec![99, 100])
//!     .stream()?
//!     .collect::<Vec<_>>();
//! ```

use crate::algo::algorithms::pathfinding::PathFindingResult;
use crate::algo::algorithms::pathfinding::PathResult;
use crate::algo::algorithms::Result;
use crate::algo::dfs::{
    DfsComputationRuntime, DfsConfig, DfsMutateResult, DfsMutationSummary, DfsResultBuilder,
    DfsStats, DfsStorageRuntime, DfsWriteSummary,
};
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::{ProgressTracker, Tasks};
use crate::types::graph::id_map::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::collections::HashSet;
use std::sync::Arc;

// Additional imports for error handling and progress tracking
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::progress::TaskProgressTracker;

// ============================================================================
// Facade Type
// ============================================================================

/// DFS algorithm builder - fluent configuration
///
/// Use this to configure and run DFS with custom parameters.
/// Supports multiple execution modes via method chaining.
///
/// ## Default Configuration
/// - source: None (must be set explicitly)
/// - targets: empty (find all reachable nodes)
/// - max_depth: None (unlimited traversal)
/// - track_paths: false (only discovery order, not full paths)
/// - concurrency: 1 (DFS is typically single-threaded)
///
/// ## Example
/// ```rust,no_run
/// # use gds::Graph;
/// # let graph: Graph = unimplemented!();
/// # use gds::procedures::pathfinding::DfsBuilder;
/// let builder = graph.dfs()
///     .source(42)
///     .max_depth(10)
///     .track_paths(true)
///     .targets(vec![99, 100]);
/// ```
pub struct DfsFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: DfsConfig,
}

/// Backwards-compatible alias (builder-style naming).
pub type DfsBuilder<Store = DefaultGraphStore> = DfsFacade<Store>;

impl<Store: GraphStoreRead + ?Sized> DfsFacade<Store> {
    /// Create a new DFS builder bound to a live graph store.
    ///
    /// Defaults:
    /// - source: None (must be set)
    /// - targets: empty (find all reachable nodes)
    /// - max_depth: None (unlimited traversal)
    /// - track_paths: false (only discovery order, not full paths)
    /// - concurrency: 1 (DFS is typically single-threaded)
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: DfsConfig::default(),
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: DfsConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            config,
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: DfsConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: DfsConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    /// Set source node
    ///
    /// The algorithm starts traversal from this node.
    /// Must be a valid node ID in the graph.
    pub fn source(self, source: u64) -> Self {
        self.source_node(MappedNodeId::new(source))
    }

    pub fn source_node(mut self, source: MappedNodeId) -> Self {
        self.config.source_node = source;
        self
    }

    /// Set single target node
    ///
    /// If specified, traversal stops when target is reached.
    /// If not specified, traverses all reachable nodes.
    pub fn target(self, target: u64) -> Self {
        self.target_node(MappedNodeId::new(target))
    }

    pub fn target_node(self, target: MappedNodeId) -> Self {
        self.target_nodes(vec![target])
    }

    /// Set multiple target nodes
    ///
    /// Algorithm computes traversal until all targets are found or max depth reached.
    pub fn targets(self, targets: Vec<u64>) -> Self {
        self.target_nodes(targets.into_iter().map(MappedNodeId::new).collect())
    }

    pub fn target_nodes(mut self, targets: Vec<MappedNodeId>) -> Self {
        self.config.target_nodes = targets;
        self
    }

    /// Set maximum depth to traverse
    ///
    /// Limits how far from source to explore.
    /// Useful for neighborhood analysis or performance control.
    pub fn max_depth(mut self, depth: u32) -> Self {
        self.config.max_depth = Some(depth);
        self
    }

    /// Enable path tracking
    ///
    /// When true, results include full node sequences for each path.
    /// Slightly more memory usage but enables path reconstruction.
    pub fn track_paths(mut self, track: bool) -> Self {
        self.config.track_paths = track;
        self
    }

    /// Set concurrency level
    ///
    /// Number of parallel threads to use.
    /// DFS is typically single-threaded but can benefit from parallelism
    /// for large disconnected components.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    fn compute(self) -> Result<PathFindingResult<MappedNodeId>> {
        let relationship_count = self.graph_store.relationship_count();
        let concurrency = self.config.concurrency;
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("dfs".to_string(), relationship_count),
            concurrency,
        );
        let termination_flag = TerminationFlag::running_true();

        progress_tracker.begin_subtask_with_volume(relationship_count);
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

        if !termination_flag.running() {
            return Err(AlgorithmError::Execution(
                "DFS computation terminated".to_string(),
            ));
        }

        let source_node = self.config.source_node;
        let target_nodes = self.config.target_nodes.clone();

        let storage = DfsStorageRuntime::new(
            source_node,
            target_nodes.clone(),
            self.config.max_depth,
            self.config.track_paths,
            self.config.concurrency,
        );

        let rel_types: HashSet<RelationshipType> = HashSet::new();
        let graph_view = self
            .graph_store
            .get_graph_with_types_and_orientation(&rel_types, Orientation::Natural)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;

        let node_count = graph_view.node_count();

        let mut computation = DfsComputationRuntime::new(
            source_node,
            self.config.track_paths,
            self.config.concurrency,
            node_count,
        );

        let start = std::time::Instant::now();
        let result = storage.compute_dfs_with_context(
            &mut computation,
            Some(graph_view.as_ref()),
            progress_tracker,
            termination_flag,
        )?;
        DfsResultBuilder::new(result, start.elapsed(), source_node, target_nodes)
            .build_mapped_result()
    }

    /// Execute the algorithm and return iterator over traversal results
    ///
    /// Returns nodes in depth-first order with their discovery depths.
    ///
    /// Use this when you want individual traversal results:
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// # use gds::procedures::pathfinding::DfsBuilder;
    /// let builder = graph.dfs().source(0).max_depth(5);
    /// for result in builder.stream()? {
    ///     println!("Node {} at depth {}", result.target, result.cost);
    /// }
    /// ```
    pub fn stream(self) -> Result<Box<dyn Iterator<Item = PathResult>>> {
        Ok(Box::new(self.stream_mapped()?.map(PathResult::from)))
    }

    /// Return rows with IDs in the input store's mapped node domain.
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
    /// Returns traversal statistics without individual nodes.
    ///
    /// Use this when you want performance metrics:
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// # use gds::procedures::pathfinding::DfsBuilder;
    /// let builder = graph.dfs().source(0);
    /// let stats = builder.stats()?;
    /// println!("Visited {} nodes, backtracked {} times", stats.nodes_visited, stats.backtrack_operations);
    /// ```
    pub fn stats(self) -> Result<DfsStats> {
        let target_nodes = self.config.target_nodes.clone();
        let result = self.compute()?;
        Ok(Self::stats_from_result(target_nodes, result))
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<DfsStats> {
        let target_nodes = self.config.target_nodes.clone();
        let result = self.compute_with_context(progress_tracker, termination_flag)?;
        Ok(Self::stats_from_result(target_nodes, result))
    }

    fn stats_from_result(
        target_nodes: Vec<MappedNodeId>,
        result: PathFindingResult<MappedNodeId>,
    ) -> DfsStats {
        let nodes_visited = result.paths.len() as u64;
        let max_depth_reached = result
            .metadata
            .additional
            .get("max_depth_reached")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let targets_found = if target_nodes.is_empty() {
            0
        } else {
            target_nodes
                .iter()
                .copied()
                .filter(|target| result.paths.iter().any(|path| path.target == *target))
                .count() as u64
        };
        let targets = target_nodes.len() as u64;
        let all_targets_reached = targets > 0 && targets_found == targets;

        DfsStats {
            nodes_visited,
            max_depth_reached,
            execution_time_ms: result.metadata.execution_time.as_millis() as u64,
            targets_found,
            all_targets_reached,
            backtrack_operations: 0, // Not available in current implementation
            avg_branch_depth: 0.0,   // Not available in current implementation
        }
    }

    /// Mutate mode: Compute and store as node property
    ///
    /// Stores DFS discovery order or depths as a node property.
    /// Property contains discovery order (1, 2, 3...) or depth from source.
    ///
    /// ```rust,no_run
    /// # use gds::Graph;
    /// # let graph: Graph = unimplemented!();
    /// # use gds::procedures::pathfinding::DfsBuilder;
    /// let builder = graph.dfs().source(0);
    /// let result = builder.mutate("dfs_order")?;
    /// println!("Updated {} nodes", result.nodes_updated);
    /// ```
    /// Estimate memory requirements for DFS execution
    ///
    /// Returns a memory range estimate based on stack storage, visited tracking, and path storage.
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();

        // Stack storage (for DFS recursion/iteration)
        let stack_memory = node_count * 8; // node_id per entry

        // Visited tracking
        let visited_memory = node_count;

        // Path tracking (if enabled)
        let path_memory = if self.config.track_paths {
            node_count * 8
        } else {
            0
        };

        // Graph structure overhead
        let graph_overhead = relationship_count * 16;

        let total_memory = stack_memory + visited_memory + path_memory + graph_overhead;
        let overhead = total_memory / 5;
        MemoryRange::of_range(total_memory, total_memory + overhead)
    }
}

impl DfsFacade<DefaultGraphStore> {
    /// Mutate mode: Compute and store as node property.
    pub fn mutate(self, property_name: &str) -> Result<DfsMutateResult> {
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

        let summary = DfsMutationSummary {
            nodes_updated: paths.len() as u64,
            property_name: property_name.to_string(),
            execution_time_ms: result.metadata.execution_time.as_millis() as u64,
        };

        Ok(DfsMutateResult {
            summary,
            updated_store,
        })
    }

    /// Write mode: Compute and persist to storage.
    pub fn write(self, property_name: &str) -> Result<DfsWriteSummary> {
        if property_name.is_empty() {
            return Err(AlgorithmError::Execution(
                "property_name cannot be empty".to_string(),
            ));
        }
        let res = self.mutate(property_name)?;
        Ok(DfsWriteSummary {
            nodes_written: res.summary.nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: res.summary.execution_time_ms,
        })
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
            seed: Some(2),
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
    fn context_execution_honors_pre_terminated_request() {
        let mut progress_tracker = NoopProgressTracker;
        let termination_flag = TerminationFlag::stop_running();

        let result = DfsBuilder::new(store())
            .source(0)
            .stream_with_context(&mut progress_tracker, &termination_flag);

        assert!(
            matches!(result, Err(AlgorithmError::Execution(message)) if message.contains("terminated"))
        );
    }

    #[test]
    fn test_builder_defaults() {
        let builder = DfsBuilder::new(store());
        assert_eq!(builder.config.source_node, mapped(0));
        assert!(builder.config.target_nodes.is_empty());
        assert!(builder.config.max_depth.is_none());
        assert!(!builder.config.track_paths);
        assert_eq!(builder.config.concurrency, 1);
    }

    #[test]
    fn test_builder_fluent_chain() {
        let builder = DfsBuilder::new(store())
            .source(42)
            .targets(vec![99, 100])
            .max_depth(10)
            .track_paths(true)
            .concurrency(4);

        assert_eq!(builder.config.source_node, mapped(42));
        assert_eq!(builder.config.target_nodes, vec![mapped(99), mapped(100)]);
        assert_eq!(builder.config.max_depth, Some(10));
        assert!(builder.config.track_paths);
        assert_eq!(builder.config.concurrency, 4);
    }

    #[test]
    fn test_validate_invalid_concurrency_on_typed_command() {
        let builder = DfsBuilder::new(store())
            .source_node(mapped(0))
            .concurrency(0);
        assert!(builder.config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_concurrency() {
        let builder = DfsBuilder::new(store()).source(0).concurrency(0);
        assert!(builder.config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_max_depth() {
        let builder = DfsBuilder::new(store()).source(0).max_depth(0);
        assert!(builder.config.validate().is_err());
    }

    #[test]
    fn test_validate_valid_config() {
        let builder = DfsBuilder::new(store())
            .source(0)
            .max_depth(10)
            .track_paths(true);
        assert!(builder.config.validate().is_ok());
    }

    #[test]
    fn test_stream_requires_validation() {
        let builder = DfsBuilder::new(store())
            .source_node(mapped(0))
            .concurrency(0);
        assert!(builder.stream().is_err());
    }

    #[test]
    fn test_stats_requires_validation() {
        let builder = DfsBuilder::new(store()).concurrency(0); // Invalid concurrency
        assert!(builder.stats().is_err());
    }

    #[test]
    fn test_mutate_requires_validation() {
        let builder = DfsBuilder::new(store()).source(0); // Valid config but...
        assert!(builder.mutate("").is_err()); // Empty property name
    }

    #[test]
    fn test_mutate_validates_property_name() {
        let builder = DfsBuilder::new(store()).source(0);
        assert!(builder.mutate("dfs_order").is_ok());
    }

    #[test]
    fn test_write_validates_property_name() {
        let builder = DfsBuilder::new(store()).source(0);
        assert!(builder.write("dfs_results").is_ok());
    }

    #[test]
    fn test_from_spec_json_accepts_aliases_and_defaults() {
        let facade = DfsFacade::from_spec_json(
            store(),
            &serde_json::json!({
                "sourceNode": 0,
                "targetNodes": [3],
                "maxDepth": 4,
                "trackPaths": true
            }),
        )
        .unwrap();

        assert_eq!(facade.config.source_node, mapped(0));
        assert_eq!(facade.config.target_nodes, vec![mapped(3)]);
        assert_eq!(facade.config.max_depth, Some(4));
        assert!(facade.config.track_paths);
        assert_eq!(facade.config.concurrency, DfsConfig::default().concurrency);
    }

    #[test]
    fn test_estimate_memory_uses_actual_relationship_count() {
        let store = store();
        let node_count = store.node_count();
        let relationship_count = store.relationship_count();
        let estimate = DfsFacade::new(Arc::clone(&store))
            .track_paths(true)
            .estimate_memory();

        let expected_min = node_count * 8 + node_count + node_count * 8 + relationship_count * 16;

        assert_eq!(estimate.min(), expected_min);
        assert_eq!(estimate.max(), expected_min + expected_min / 5);
    }

    #[test]
    fn test_stream_returns_paths_to_targets() {
        let builder = DfsBuilder::new(store()).source(0).targets(vec![2, 3]);
        let results: Vec<_> = builder.stream().unwrap().collect();

        assert!(!results.is_empty());
        assert_eq!(results[0].source, 0);
    }

    #[test]
    fn test_stream_returns_all_reachable() {
        let builder = DfsBuilder::new(store()).source(0); // No targets specified
        let results: Vec<_> = builder.stream().unwrap().collect();

        assert!(!results.is_empty());
        assert_eq!(results[0].source, 0);
    }

    #[test]
    fn test_stats_returns_aggregated_info() {
        let builder = DfsBuilder::new(store()).source(0).targets(vec![1, 2, 3]);
        let stats = builder.stats().unwrap();

        assert!(stats.nodes_visited > 0);
    }
}
