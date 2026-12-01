//! DAG Longest Path Facade
//!
//! Finds longest paths in a directed acyclic graph using topological ordering
//! and dynamic programming.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::dag_longest_path::{
    DagLongestPathComputationRuntime, DagLongestPathConfig, DagLongestPathMutateResult,
    DagLongestPathResult, DagLongestPathResultBuilder, DagLongestPathRow, DagLongestPathStats,
    DagLongestPathStorageRuntime,
};
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::memory::MemoryRange;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use crate::types::ValueType;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

// Import upgraded systems
use crate::algo::algorithms::pathfinding::PathResult;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{ProgressTracker, TaskProgressTracker, TaskRegistryFactory, Tasks};

/// DAG Longest Path algorithm builder
pub struct DagLongestPathBuilder<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    concurrency: usize,
    relationship_types: HashSet<RelationshipType>,
    weight_property: Option<String>,
    /// Progress tracking components
    task_registry_factory: Option<Box<dyn TaskRegistryFactory>>,
    user_log_registry_factory: Option<Box<dyn TaskRegistryFactory>>, // Placeholder for now
}

impl<Store: GraphStoreRead + ?Sized> DagLongestPathBuilder<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            concurrency: 4,
            relationship_types: HashSet::new(),
            weight_property: None,
            task_registry_factory: None,
            user_log_registry_factory: None,
        }
    }

    /// Set concurrency level
    ///
    /// Number of parallel threads to use.
    /// DAG longest path benefits from parallelism in large graphs.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    /// Restrict traversal to these relationship types. An empty list selects all types.
    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.relationship_types = RelationshipType::list_of(types).into_iter().collect();
        self
    }

    /// Use the named numeric property as the cost on every selected relationship type.
    pub fn weight_property(mut self, property: &str) -> Self {
        self.weight_property = Some(property.to_owned());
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
        DagLongestPathConfig::default()
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        if self.concurrency == 0 {
            return Err(AlgorithmError::Execution(
                "concurrency must be > 0".to_string(),
            ));
        }

        if let Some(property) = &self.weight_property {
            ConfigValidator::non_empty_string(property, "weight_property")?;
        }

        Ok(())
    }

    fn compute(self) -> Result<(DagLongestPathResult, std::time::Duration)> {
        let node_count = self.graph_store.node_count();
        let concurrency = self.concurrency;
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("dag_longest_path".to_string(), node_count),
            concurrency,
        );
        let termination = TerminationFlag::running_true();

        progress_tracker.begin_subtask_with_volume(node_count);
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
    ) -> Result<(DagLongestPathResult, std::time::Duration)> {
        self.validate()?;
        if !termination.running() {
            return Err(AlgorithmError::Execution(
                "DAG longest path computation terminated".to_string(),
            ));
        }

        let start = Instant::now();

        // Longest path works on directed graphs (Natural orientation)
        let mut rel_types = self.relationship_types;
        let mut selectors = HashMap::new();
        if let Some(property) = self.weight_property {
            if rel_types.is_empty() {
                rel_types = self.graph_store.relationship_types();
            }
            for kind in &rel_types {
                let value_type = self
                    .graph_store
                    .relationship_property_type(kind, &property)
                    .map_err(|err| {
                        AlgorithmError::Graph(format!(
                            "cannot select weight property '{property}' for '{kind}': {err}"
                        ))
                    })?;
                if !matches!(
                    value_type,
                    ValueType::Byte
                        | ValueType::Short
                        | ValueType::Int
                        | ValueType::Long
                        | ValueType::Float
                        | ValueType::Double
                        | ValueType::BigInt
                        | ValueType::Decimal
                ) {
                    return Err(AlgorithmError::InvalidGraph(format!(
                        "weight property '{property}' on '{kind}' must be numeric, found {}",
                        value_type.name()
                    )));
                }
                selectors.insert(kind.clone(), property.clone());
            }
        }
        let graph_view = self
            .graph_store
            .get_graph_with_types_selectors_and_orientation(
                &rel_types,
                &selectors,
                Orientation::Natural,
            )
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;

        let node_count = graph_view.node_count();
        if node_count == 0 {
            return Ok((DagLongestPathResult { paths: Vec::new() }, start.elapsed()));
        }

        let storage = DagLongestPathStorageRuntime::new(node_count);
        let mut runtime = DagLongestPathComputationRuntime::new(node_count);
        let result = storage.compute_dag_longest_path_with_context(
            &mut runtime,
            graph_view.as_ref(),
            progress_tracker,
            self.concurrency,
            termination,
        )?;

        Ok((result, start.elapsed()))
    }

    /// Stream mode: yields path rows with source, target, costs, and node sequences
    pub fn stream(self) -> Result<Box<dyn Iterator<Item = DagLongestPathRow>>> {
        let (result, _) = self.compute()?;
        Ok(Box::new(result.paths.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<DagLongestPathRow>> {
        let (result, _) = self.compute_with_context(progress_tracker, termination)?;
        Ok(result.paths)
    }

    /// Stats mode: returns aggregated statistics
    pub fn stats(self) -> Result<DagLongestPathStats> {
        let (result, elapsed) = self.compute()?;
        Ok(DagLongestPathResultBuilder::new(result, elapsed).stats())
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<DagLongestPathStats> {
        let (result, elapsed) = self.compute_with_context(progress_tracker, termination)?;
        Ok(DagLongestPathResultBuilder::new(result, elapsed).stats())
    }

    /// Estimate memory usage for the computation
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();
        let per_node = node_count * (std::mem::size_of::<f64>() + std::mem::size_of::<i64>() * 2);
        let graph_overhead = relationship_count * 16;
        let worker_state = node_count * std::mem::size_of::<usize>() * self.concurrency.max(1);
        let total = per_node + graph_overhead + worker_state;
        MemoryRange::of_range(total, total + total / 5)
    }
}

impl DagLongestPathBuilder<DefaultGraphStore> {
    /// Mutate mode: writes results back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<DagLongestPathMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;
        let graph_store = Arc::clone(&self.graph_store);
        let (result, elapsed) = self.compute()?;
        let builder = DagLongestPathResultBuilder::new(result, elapsed);
        let paths: Vec<PathResult> = builder.paths();

        let updated_store = crate::algo::algorithms::pathfinding::build_path_relationship_store(
            graph_store.as_ref(),
            property_name,
            &paths,
        )?;

        let summary = builder.mutation_summary(property_name, paths.len() as u64);

        Ok(DagLongestPathMutateResult {
            summary,
            updated_store,
        })
    }

    /// Write mode: writes results to external storage.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        self.validate()?;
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
    use crate::config::GraphStoreConfig;
    use crate::task::progress::NoopProgressTracker;

    use crate::projection::RelationshipType;
    use crate::types::graph::MappedNodeId;
    use crate::types::graph::OriginalNodeId;
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore, GraphName,
    };
    use crate::types::schema::{Direction, MutableGraphSchema};
    use crate::RelationshipTopology;
    use crate::SimpleIdMap;
    use std::collections::HashMap;
    use std::sync::Arc;

    fn store_from_directed_edges(node_count: usize, edges: &[(usize, usize)]) -> DefaultGraphStore {
        let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];
        let mut incoming: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];

        for &(a, b) in edges {
            outgoing[a].push(MappedNodeId::try_from(b).expect("fixture node ID must fit"));
            incoming[b].push(MappedNodeId::try_from(a).expect("fixture node ID must fit"));
        }

        let rel_type = RelationshipType::of("REL");

        let mut schema_builder = MutableGraphSchema::empty();
        schema_builder
            .relationship_schema_mut()
            .add_relationship_type(rel_type.clone(), Direction::Directed);
        let schema = schema_builder.build();

        let mut relationship_topologies = HashMap::new();
        relationship_topologies.insert(
            rel_type,
            RelationshipTopology::new(outgoing, Some(incoming)),
        );

        let original_ids: Vec<OriginalNodeId> = (0..node_count)
            .map(|node_id| {
                OriginalNodeId::new(i64::try_from(node_id).expect("fixture original ID must fit"))
            })
            .collect();
        let id_map = SimpleIdMap::from_original_ids(original_ids);

        DefaultGraphStore::new(
            GraphStoreConfig::default(),
            GraphName::new("g"),
            DatabaseInfo::new(
                DatabaseId::new("db"),
                DatabaseLocation::remote("localhost", 7687, None, None),
            ),
            schema,
            Capabilities::default(),
            id_map,
            relationship_topologies,
        )
    }

    #[test]
    fn context_execution_honors_pre_terminated_request() {
        let store = Arc::new(store_from_directed_edges(3, &[(0, 1), (1, 2)]));
        let mut progress_tracker = NoopProgressTracker;
        let termination = TerminationFlag::stop_running();

        let result = DagLongestPathBuilder::new(store)
            .stream_with_context(&mut progress_tracker, &termination);

        assert!(
            matches!(result, Err(AlgorithmError::Execution(message)) if message.contains("terminated"))
        );
    }

    #[test]
    fn facade_computes_longest_paths() {
        // Simple DAG: 0 -> 1 -> 2
        let store = Arc::new(store_from_directed_edges(3, &[(0, 1), (1, 2)]));
        let builder = DagLongestPathBuilder::new(Arc::clone(&store));
        let rows: Vec<DagLongestPathRow> = builder.stream().unwrap().collect();

        assert!(!rows.is_empty());

        // Find path to node 2
        let path_to_2 = rows
            .iter()
            .find(|r| r.target_node == MappedNodeId::new(2))
            .unwrap();
        assert_eq!(path_to_2.source_node, MappedNodeId::new(0));
        assert_eq!(
            path_to_2.node_ids,
            vec![
                MappedNodeId::new(0),
                MappedNodeId::new(1),
                MappedNodeId::new(2)
            ]
        );
    }

    #[test]
    fn facade_computes_stats() {
        let store = Arc::new(store_from_directed_edges(3, &[(0, 1), (1, 2)]));
        let stats = DagLongestPathBuilder::new(Arc::clone(&store))
            .stats()
            .unwrap();

        assert!(stats.path_count > 0);
        assert!(stats.execution_time_ms < 1000);
    }

    #[test]
    fn facade_finds_longest_path_in_diamond() {
        // Diamond: 0 -> 1 -> 3
        //           \-> 2 ->/
        let store = Arc::new(store_from_directed_edges(
            4,
            &[(0, 1), (0, 2), (1, 3), (2, 3)],
        ));
        let builder = DagLongestPathBuilder::new(Arc::clone(&store));
        let rows: Vec<DagLongestPathRow> = builder.stream().unwrap().collect();

        // Find path to node 3
        let path_to_3 = rows
            .iter()
            .find(|r| r.target_node == MappedNodeId::new(3))
            .unwrap();

        // Should have a path through 2 hops
        assert_eq!(path_to_3.node_ids.len(), 3);
        assert_eq!(path_to_3.node_ids[0], MappedNodeId::new(0));
        assert_eq!(path_to_3.node_ids[2], MappedNodeId::new(3));
    }

    #[test]
    fn estimate_memory_uses_actual_relationship_count() {
        let store = Arc::new(store_from_directed_edges(4, &[(0, 1), (1, 2), (2, 3)]));
        let relationship_count = store.relationship_count();
        let estimate = DagLongestPathBuilder::new(Arc::clone(&store)).estimate_memory();

        let node_count = store.node_count();
        let expected_min = node_count
            * (std::mem::size_of::<f64>() + std::mem::size_of::<i64>() * 2)
            + relationship_count * 16
            + node_count * std::mem::size_of::<usize>() * 4;

        assert_eq!(estimate.min(), expected_min);
        assert_eq!(estimate.max(), expected_min + expected_min / 5);
    }
}
