//! K-Spanning Tree Facade
//!
//! Computes a Prim tree and grows a connected subtree of up to k nodes.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::kspanningtree::computation::KSpanningTreeComputationRuntime;
use crate::algo::kspanningtree::storage::KSpanningTreeStorageRuntime;
use crate::algo::kspanningtree::{
    KSpanningTreeConfig, KSpanningTreeMappedRow, KSpanningTreeMutateResult, KSpanningTreeResult,
    KSpanningTreeResultBuilder, KSpanningTreeRow, KSpanningTreeStats,
};
use crate::config::ValidatedConfig;
use crate::projection::Orientation;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::EmptyTaskRegistryFactory;
use crate::task::progress::ProgressTracker;
use crate::task::progress::TaskRegistryFactory;
use crate::task::progress::Tasks;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::progress::TaskProgressTracker;

/// K-Spanning Tree algorithm builder
pub struct KSpanningTreeBuilder<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: KSpanningTreeConfig,
    task_registry_factory: Option<Box<dyn TaskRegistryFactory>>,
    user_log_registry_factory: Option<Box<dyn TaskRegistryFactory>>, // Placeholder for now
}

impl<Store: GraphStoreRead + ?Sized> KSpanningTreeBuilder<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: KSpanningTreeConfig::default(),
            task_registry_factory: None,
            user_log_registry_factory: None,
        }
    }

    /// Create a builder using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: KSpanningTreeConfig) -> Result<Self> {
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

    /// Parse JSON into spec.rs config and return a configured builder.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: KSpanningTreeConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing builder.
    pub fn with_spec_config(mut self, config: KSpanningTreeConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    pub fn source_node(self, source: u64) -> Self {
        self.source_mapped_node(MappedNodeId::new(source))
    }

    pub fn source_mapped_node(mut self, source: MappedNodeId) -> Self {
        self.config.source_node = source;
        self
    }

    pub fn k(mut self, k: u64) -> Self {
        self.config.k = k;
        self
    }

    pub fn objective(mut self, obj: &str) -> Self {
        self.config.objective = obj.to_string();
        self
    }

    /// The relationship property to weight by; none means unweighted.
    pub fn weight_property<'a>(mut self, property: impl Into<Option<&'a str>>) -> Self {
        let property = property.into().map(str::to_owned);
        self.config.weight_property = property.clone();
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

    #[allow(clippy::type_complexity)]
    fn compute(&self) -> Result<(KSpanningTreeResult, std::time::Duration)> {
        // Touch optional factories to keep facade ergonomics aligned with peers.
        let _task_registry_factory = self
            .task_registry_factory
            .as_deref()
            .unwrap_or(&EmptyTaskRegistryFactory);
        let _user_log_registry_factory = self
            .user_log_registry_factory
            .as_deref()
            .unwrap_or(&EmptyTaskRegistryFactory);

        let relationship_count = self.graph_store.relationship_count();
        let mut progress_tracker = TaskProgressTracker::new(Tasks::leaf_with_volume(
            "kspanningtree".to_string(),
            relationship_count,
        ));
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

    #[allow(clippy::type_complexity)]
    fn compute_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(KSpanningTreeResult, std::time::Duration)> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        if !termination.running() {
            return Err(AlgorithmError::Execution(
                "K-spanning tree computation terminated".to_string(),
            ));
        }

        let start = Instant::now();
        let source = self.config.source_node;

        // K-spanning tree typically works on undirected graphs (like MST)
        let rel_types = self.graph_store.relationship_types();
        let selectors = self
            .config
            .weight_property
            .as_ref()
            .map(|key| {
                rel_types
                    .iter()
                    .map(|kind| (kind.clone(), key.clone()))
                    .collect::<HashMap<_, _>>()
            })
            .unwrap_or_default();
        let graph_view = self
            .graph_store
            .get_graph_with_types_selectors_and_orientation(
                &rel_types,
                &selectors,
                Orientation::Undirected,
            )
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;

        let node_count = graph_view.node_count();
        if node_count == 0 {
            return Ok((
                KSpanningTreeResult {
                    parent: Vec::new(),
                    cost_to_parent: Vec::new(),
                    total_cost: 0.0,
                    root: source,
                    node_count,
                },
                start.elapsed(),
            ));
        }

        // Check source node exists
        let source_index = source.to_usize().ok_or_else(|| {
            AlgorithmError::Execution(format!(
                "source_node {source} exceeds the platform index domain"
            ))
        })?;
        if source_index >= node_count {
            return Err(AlgorithmError::Execution(format!(
                "source_node {} out of range [0, {})",
                source, node_count
            )));
        }

        // Create storage runtime (Gross pole - controller)
        let storage =
            KSpanningTreeStorageRuntime::new(source, self.config.k, self.config.objective.clone());

        // Create computation runtime (Subtle pole - state management)
        let mut computation = KSpanningTreeComputationRuntime::new(node_count);

        // Call storage.compute_kspanningtree() - Applications never call ::algo:: directly
        let result = storage.compute_kspanningtree_with_context(
            &mut computation,
            Some(graph_view.as_ref()),
            progress_tracker,
            termination,
        )?;

        Ok((result, start.elapsed()))
    }

    /// Stream mode: yields (node_id, parent_id, cost) for each node in the tree
    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = KSpanningTreeMappedRow>>> {
        let (result, elapsed) = self.compute()?;
        Ok(Box::new(
            KSpanningTreeResultBuilder::new(result, elapsed)
                .mapped_rows()
                .into_iter(),
        ))
    }

    pub fn stream(self) -> Result<Box<dyn Iterator<Item = KSpanningTreeRow>>> {
        let (result, elapsed) = self.compute()?;
        let rows = KSpanningTreeResultBuilder::new(result, elapsed).rows();
        Ok(Box::new(rows.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<KSpanningTreeRow>> {
        let (result, elapsed) = self.compute_with_context(progress_tracker, termination)?;
        Ok(KSpanningTreeResultBuilder::new(result, elapsed).rows())
    }

    /// Stats mode: returns aggregated statistics
    pub fn stats(self) -> Result<KSpanningTreeStats> {
        let (result, elapsed) = self.compute()?;
        Ok(KSpanningTreeResultBuilder::new(result, elapsed).stats())
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<KSpanningTreeStats> {
        let (result, elapsed) = self.compute_with_context(progress_tracker, termination)?;
        Ok(KSpanningTreeResultBuilder::new(result, elapsed).stats())
    }

    /// Estimate memory requirements for k-spanning tree execution.
    ///
    /// Conservative estimate based on:
    /// - parent + cost arrays (per node)
    /// - a small amount of queue/working storage
    /// - graph structure overhead
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();

        // Parent and cost arrays
        let arrays =
            node_count * (std::mem::size_of::<Option<MappedNodeId>>() + std::mem::size_of::<f64>());

        // Working storage: small multiple of node_count.
        let working = node_count * 32;

        // Graph structure overhead (adjacency lists, etc.)
        let graph_overhead = relationship_count * 16;

        let total = arrays + working + graph_overhead;
        let overhead = total / 5; // +20%
        MemoryRange::of_range(total, total + overhead)
    }
}

impl KSpanningTreeBuilder<DefaultGraphStore> {
    /// Mutate mode: writes results back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<KSpanningTreeMutateResult> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;
        let graph_store = Arc::clone(&self.graph_store);
        let (result, elapsed) = self.compute()?;
        let builder = KSpanningTreeResultBuilder::new(result, elapsed);
        let paths = builder.mapped_paths();

        let updated_store = crate::algo::algorithms::pathfinding::build_path_relationship_store(
            graph_store.as_ref(),
            property_name,
            &paths,
        )?;

        let summary = builder.mutation_summary(property_name, paths.len() as u64);

        Ok(KSpanningTreeMutateResult {
            summary,
            updated_store,
        })
    }

    /// Write mode: writes results to external storage.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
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
    use crate::procedures::GraphFacade;
    use crate::task::progress::NoopProgressTracker;

    use crate::projection::RelationshipType;
    use crate::types::graph::OriginalNodeId;
    use crate::types::graph::{RelationshipTopology, SimpleIdMap};
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore, GraphName,
    };
    use crate::types::schema::{Direction, MutableGraphSchema};
    use std::collections::HashMap;

    fn store_from_undirected_edges(
        node_count: usize,
        edges: &[(usize, usize)],
    ) -> DefaultGraphStore {
        let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];
        let mut incoming: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];

        for &(a, b) in edges {
            let mapped_a = MappedNodeId::try_from(a).expect("fixture node ID must fit");
            let mapped_b = MappedNodeId::try_from(b).expect("fixture node ID must fit");
            outgoing[a].push(mapped_b);
            outgoing[b].push(mapped_a);
            incoming[a].push(mapped_b);
            incoming[b].push(mapped_a);
        }

        let rel_type = RelationshipType::of("REL");

        let mut schema_builder = MutableGraphSchema::empty();
        schema_builder
            .relationship_schema_mut()
            .add_relationship_type(rel_type.clone(), Direction::Undirected);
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
    fn facade_computes_spanning_tree() {
        // Simple path: 0-1-2-3
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3)]);
        let graph = GraphFacade::new(Arc::new(store));

        let stats = graph.kspanning_tree().source_node(0).k(4).stats().unwrap();

        // K=4 should include all nodes in a 4-node path
        // If k >= node_count, the algorithm returns the full MST
        assert_eq!(stats.node_count, 4);
    }

    #[test]
    fn facade_limits_to_k_nodes() {
        // 5-node path: 0-1-2-3-4, limit to k=3
        use crate::collections::backends::vec::VecDouble;
        use crate::types::graph_store::GraphStore;
        use crate::types::properties::relationship::DefaultDoubleRelationshipPropertyValues;

        let mut store = store_from_undirected_edges(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
        for (key, cost) in [("weight", 0.5), ("time", 2.0)] {
            let values = DefaultDoubleRelationshipPropertyValues::from_collection(
                VecDouble::from(vec![cost; 8]),
                8,
            );
            store
                .add_relationship_property(RelationshipType::of("REL"), key, Arc::new(values))
                .unwrap();
        }
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph
            .kspanning_tree()
            .source_mapped_node(MappedNodeId::new(4))
            .k(3)
            .weight_property("time")
            .stream_mapped()
            .unwrap()
            .collect();

        let parents: Vec<_> = rows
            .iter()
            .map(|row| (row.node_id.get(), row.parent_id.map(MappedNodeId::get)))
            .collect();
        assert_eq!(parents, [(2, Some(3)), (3, Some(4)), (4, None)]);
        assert_eq!(rows.iter().map(|row| row.cost).sum::<f64>(), 4.0);
    }

    #[test]
    fn facade_honors_pre_terminated_request() {
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3)]);
        let mut progress_tracker = NoopProgressTracker;
        let termination = TerminationFlag::stop_running();

        let error = KSpanningTreeBuilder::new(Arc::new(store))
            .source_node(0)
            .k(3)
            .stream_with_context(&mut progress_tracker, &termination)
            .unwrap_err();

        assert!(error.to_string().contains("terminated"));
    }

    #[test]
    fn facade_from_spec_json_accepts_java_aliases() {
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3)]);
        let builder = KSpanningTreeBuilder::from_spec_json(
            Arc::new(store),
            &serde_json::json!({
                "sourceNode": 1,
                "k": 3,
                "objective": "max",
                "relationshipWeightProperty": "weight"
            }),
        )
        .unwrap();

        assert_eq!(builder.config.source_node, MappedNodeId::new(1));
        assert_eq!(builder.config.k, 3);
        assert_eq!(builder.config.objective, "max");
        assert_eq!(builder.config.weight_property, Some("weight".to_string()));
    }

    #[test]
    fn estimate_memory_uses_actual_relationship_count() {
        let store = Arc::new(store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3)]));
        let relationship_count = store.relationship_count();
        let estimate = KSpanningTreeBuilder::new(Arc::clone(&store)).estimate_memory();

        let node_count = store.node_count();
        let expected_min = node_count
            * (std::mem::size_of::<Option<MappedNodeId>>() + std::mem::size_of::<f64>())
            + node_count * 32
            + relationship_count * 16;

        assert_eq!(estimate.min(), expected_min);
        assert_eq!(estimate.max(), expected_min + expected_min / 5);
    }
}
