//! Steiner Tree Facade
//!
//! Computes minimum Steiner trees connecting source nodes to terminal nodes.
//! Uses approximation algorithms with delta-stepping and rerouting optimizations.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::steiner_tree::{
    SteinerTreeComputationRuntime, SteinerTreeConfig, SteinerTreeMutateResult, SteinerTreeResult,
    SteinerTreeResultBuilder, SteinerTreeRow, SteinerTreeStats, SteinerTreeStorageRuntime,
};
use crate::config::ValidatedConfig;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::types::graph::id_map::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

// Import upgraded systems
use crate::algo::algorithms::pathfinding::PathResult;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::progress::ProgressTracker;
use crate::task::progress::TaskProgressTracker;
use crate::task::progress::{TaskRegistryFactory, Tasks};

/// Steiner Tree algorithm builder
pub struct SteinerTreeBuilder<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    source_node: MappedNodeId,
    target_nodes: Vec<MappedNodeId>,
    relationship_types: HashSet<RelationshipType>,
    relationship_weight_property: Option<String>,
    delta: f64,
    apply_rerouting: bool,
    concurrency: usize,
    /// Progress tracking components
    task_registry_factory: Option<Box<dyn TaskRegistryFactory>>,
    user_log_registry_factory: Option<Box<dyn TaskRegistryFactory>>, // Placeholder for now
}

impl<Store: GraphStoreRead + ?Sized> SteinerTreeBuilder<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            source_node: MappedNodeId::ZERO,
            target_nodes: Vec::new(),
            relationship_types: HashSet::new(),
            relationship_weight_property: None,
            delta: 1.0,
            apply_rerouting: true,
            concurrency: 4,
            task_registry_factory: None,
            user_log_registry_factory: None,
        }
    }

    pub fn source_node(self, source: u64) -> Self {
        self.source_mapped_node(MappedNodeId::new(source))
    }

    pub fn source_mapped_node(mut self, source: MappedNodeId) -> Self {
        self.source_node = source;
        self
    }

    pub fn target_nodes(self, targets: Vec<u64>) -> Self {
        self.target_mapped_nodes(targets.into_iter().map(MappedNodeId::new).collect())
    }

    pub fn target_mapped_nodes(mut self, targets: Vec<MappedNodeId>) -> Self {
        self.target_nodes = targets;
        self
    }

    /// Restrict the tree to these relationship types. An empty list selects all types.
    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.relationship_types = RelationshipType::list_of(types).into_iter().collect();
        self
    }

    pub fn relationship_weight_property(mut self, property: &str) -> Self {
        self.relationship_weight_property = Some(property.to_string());
        self
    }

    pub fn delta(mut self, delta: f64) -> Self {
        self.delta = delta;
        self
    }

    pub fn apply_rerouting(mut self, apply: bool) -> Self {
        self.apply_rerouting = apply;
        self
    }

    /// Set concurrency level
    ///
    /// Number of parallel threads to use.
    /// Steiner tree benefits from parallelism in large graphs.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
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

    fn config(&self) -> SteinerTreeConfig {
        SteinerTreeConfig {
            source_node: self.source_node,
            target_nodes: self.target_nodes.clone(),
            relationship_weight_property: self.relationship_weight_property.clone(),
            delta: self.delta,
            apply_rerouting: self.apply_rerouting,
        }
    }

    fn validate(&self, config: &SteinerTreeConfig) -> Result<()> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        if self.concurrency == 0 {
            return Err(AlgorithmError::Execution(
                "concurrency must be > 0".to_string(),
            ));
        }

        Ok(())
    }

    fn compute(self) -> Result<(SteinerTreeResult, std::time::Duration)> {
        let relationship_count = self.graph_store.relationship_count();
        let concurrency = self.concurrency;
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("steiner_tree".to_string(), relationship_count),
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
    ) -> Result<(SteinerTreeResult, std::time::Duration)> {
        let config = self.config();
        self.validate(&config)?;
        if !termination.running() {
            return Err(AlgorithmError::Execution(
                "Steiner tree computation terminated".to_string(),
            ));
        }
        let start = std::time::Instant::now();

        // Steiner tree works on undirected graphs.
        // Use all relationship types by default.
        let rel_types = if self.relationship_types.is_empty() {
            self.graph_store.relationship_types()
        } else {
            self.relationship_types
        };

        let graph_view = if let Some(prop) = self.relationship_weight_property.as_ref() {
            let selectors: HashMap<RelationshipType, String> = rel_types
                .iter()
                .map(|t| (t.clone(), prop.clone()))
                .collect();
            self.graph_store
                .get_graph_with_types_selectors_and_orientation(
                    &rel_types,
                    &selectors,
                    Orientation::Undirected,
                )
                .map_err(|e| AlgorithmError::Graph(e.to_string()))?
        } else {
            self.graph_store
                .get_graph_with_types_and_orientation(&rel_types, Orientation::Undirected)
                .map_err(|e| AlgorithmError::Graph(e.to_string()))?
        };

        let node_count = graph_view.node_count();
        if node_count == 0 {
            return Ok((
                SteinerTreeResult {
                    parent_array: Vec::new(),
                    relationship_to_parent_cost: Vec::new(),
                    total_cost: 0.0,
                    effective_node_count: 0,
                    effective_target_nodes_count: 0,
                },
                start.elapsed(),
            ));
        }

        let storage = SteinerTreeStorageRuntime::new(config, self.concurrency);
        let mut computation = SteinerTreeComputationRuntime::new(self.delta, node_count);
        let result = storage.compute_steiner_tree_with_context(
            &mut computation,
            Some(graph_view.as_ref()),
            progress_tracker,
            termination,
        )?;
        Ok((result, start.elapsed()))
    }

    /// Stream mode: yields tree edges
    pub fn stream(self) -> Result<Box<dyn Iterator<Item = SteinerTreeRow>>> {
        let (result, elapsed) = self.compute()?;
        let rows = SteinerTreeResultBuilder::new(result, elapsed).rows();
        Ok(Box::new(rows.into_iter()))
    }

    /// Stream tree edges using graph-local mapped node IDs.
    pub fn stream_mapped(self) -> Result<Box<dyn Iterator<Item = SteinerTreeRow<MappedNodeId>>>> {
        let (result, elapsed) = self.compute()?;
        let rows = SteinerTreeResultBuilder::new(result, elapsed).mapped_rows();
        Ok(Box::new(rows.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<SteinerTreeRow>> {
        let (result, elapsed) = self.compute_with_context(progress_tracker, termination)?;
        Ok(SteinerTreeResultBuilder::new(result, elapsed).rows())
    }

    pub fn stream_mapped_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<SteinerTreeRow<MappedNodeId>>> {
        let (result, elapsed) = self.compute_with_context(progress_tracker, termination)?;
        Ok(SteinerTreeResultBuilder::new(result, elapsed).mapped_rows())
    }

    /// Stats mode: aggregated tree stats
    pub fn stats(self) -> Result<SteinerTreeStats> {
        let (result, elapsed) = self.compute()?;
        Ok(SteinerTreeResultBuilder::new(result, elapsed).stats())
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<SteinerTreeStats> {
        let (result, elapsed) = self.compute_with_context(progress_tracker, termination)?;
        Ok(SteinerTreeResultBuilder::new(result, elapsed).stats())
    }

    /// Estimate memory usage for the computation
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();
        let per_node = node_count
            * (std::mem::size_of::<f64>() * 3
                + std::mem::size_of::<i64>() * 2
                + std::mem::size_of::<bool>());
        let frontier = node_count * std::mem::size_of::<usize>() * self.concurrency.max(1);
        let graph_overhead = relationship_count * 16;
        let total = per_node + frontier + graph_overhead;
        MemoryRange::of_range(total, total + total / 5)
    }
}

impl SteinerTreeBuilder<DefaultGraphStore> {
    /// Mutate mode: writes results back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<SteinerTreeMutateResult> {
        self.validate(&self.config())?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;
        let graph_store = Arc::clone(&self.graph_store);
        let (result, elapsed) = self.compute()?;
        let builder = SteinerTreeResultBuilder::new(result, elapsed);
        let paths: Vec<PathResult> = builder.paths();

        let updated_store = crate::algo::algorithms::pathfinding::build_path_relationship_store(
            graph_store.as_ref(),
            property_name,
            &paths,
        )?;

        let summary = builder.mutation_summary(property_name, paths.len() as u64);

        Ok(SteinerTreeMutateResult {
            summary,
            updated_store,
        })
    }

    /// Write mode: writes results to external storage.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        self.validate(&self.config())?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;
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
    use crate::procedures::GraphFacade;
    use crate::task::progress::NoopProgressTracker;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn store() -> Arc<DefaultGraphStore> {
        let config = RandomGraphConfig {
            seed: Some(13),
            node_count: 10,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        Arc::new(DefaultGraphStore::random(&config).unwrap())
    }

    #[test]
    fn test_builder_defaults() {
        let builder = SteinerTreeBuilder::new(store());
        assert_eq!(builder.source_node, MappedNodeId::ZERO);
        assert!(builder.target_nodes.is_empty());
        assert!(builder.relationship_weight_property.is_none());
        assert_eq!(builder.delta, 1.0);
        assert!(builder.apply_rerouting);
    }

    #[test]
    fn test_stream_smoke() {
        let store = store();
        let rows: Vec<_> = GraphFacade::new(store)
            .steiner_tree()
            .source_node(0)
            .target_nodes(vec![5, 7])
            .stream()
            .unwrap()
            .collect();

        assert!(!rows.is_empty());
    }

    #[test]
    fn test_stats_smoke() {
        let store = store();
        let stats = GraphFacade::new(store)
            .steiner_tree()
            .source_node(0)
            .target_nodes(vec![5, 7])
            .stats()
            .unwrap();

        assert!(stats.effective_target_nodes_count > 0);
    }

    #[test]
    fn facade_honors_pre_terminated_request() {
        let mut progress_tracker = NoopProgressTracker;
        let termination = TerminationFlag::stop_running();

        let error = SteinerTreeBuilder::new(store())
            .source_node(0)
            .target_nodes(vec![5, 7])
            .stream_with_context(&mut progress_tracker, &termination)
            .unwrap_err();

        assert!(error.to_string().contains("terminated"));
    }

    #[test]
    fn test_estimate_memory_scales_with_graph_size() {
        let store = store();
        let node_count = store.node_count();
        let relationship_count = store.relationship_count();
        let estimate = SteinerTreeBuilder::new(Arc::clone(&store)).estimate_memory();

        let expected_min = node_count
            * (std::mem::size_of::<f64>() * 3
                + std::mem::size_of::<i64>() * 2
                + std::mem::size_of::<bool>())
            + node_count * std::mem::size_of::<usize>() * 4
            + relationship_count * 16;

        assert_eq!(estimate.min(), expected_min);
        assert_eq!(estimate.max(), expected_min + expected_min / 5);
    }
}
