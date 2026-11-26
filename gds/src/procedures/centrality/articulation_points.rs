//! Articulation Points Facade
//!
//! Articulation points (cut vertices) are nodes whose removal increases the
//! number of connected components in an undirected graph.
//!
//! This facade is the "live wiring" layer: it binds the algorithm runtime to a
//! `DefaultGraphStore` graph view.

use crate::algo::algorithms::{AlgorithmRunner, Result};
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::articulation_points::storage::ArticulationPointsStorageRuntime;
use crate::algo::articulation_points::{
    articulation_points_progress_task, ArticulationPointRow, ArticulationPointsComputationRuntime,
    ArticulationPointsConfig, ArticulationPointsMutateResult, ArticulationPointsMutationSummary,
    ArticulationPointsResult, ArticulationPointsResultBuilder, ArticulationPointsStats,
    STACK_EVENT_SIZE_BYTES,
};
use crate::collections::backends::vec::VecDouble;
use crate::collections::BitSet;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::RelationshipType;
use crate::task::concurrency::Concurrency;
use crate::task::memory::MemoryRange;
use crate::task::progress::{
    EmptyTaskRegistryFactory, JobId, ProgressTracker, TaskProgressTracker, TaskRegistryFactory,
};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::{DefaultGraphStore, GraphStore};
use crate::types::properties::node::DefaultDoubleNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use crate::types::schema::NodeLabel;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

/// Articulation points facade bound to a live graph store.
#[derive(Clone)]
pub struct ArticulationPointsFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: ArticulationPointsConfig,
    task_registry: Arc<dyn TaskRegistryFactory>,
}

impl<Store: GraphStoreRead + ?Sized> ArticulationPointsFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: ArticulationPointsConfig::default(),
            task_registry: Arc::new(EmptyTaskRegistryFactory),
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(
        graph_store: Arc<Store>,
        config: ArticulationPointsConfig,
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
        let parsed: ArticulationPointsConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: ArticulationPointsConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    /// Set concurrency level for parallel computation.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// Select relationship types for the undirected view. An empty list selects all types.
    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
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

    /// Run the algorithm and return the articulation points as a bitset
    pub fn run(&self) -> Result<BitSet> {
        self.validate()?;
        let (bitset, _) = self.compute_bitset()?;
        Ok(bitset)
    }

    /// Estimate memory requirements for articulation points computation.
    ///
    /// # Returns
    /// Memory range estimate (min/max bytes)
    ///
    /// # Example
    /// ```ignore
    /// # use std::sync::Arc;
    /// # use gds::types::prelude::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::ArticulationPointsFacade;
    /// let facade = ArticulationPointsFacade::new(graph);
    /// let memory = facade.estimate_memory();
    /// println!("Will use between {} and {} bytes", memory.min(), memory.max());
    /// ```
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();

        let bitset_bytes = (node_count + 7) / 8;
        let visited_bytes = bitset_bytes;
        let articulation_bytes = bitset_bytes;

        // tin/low/children: i64 per node (HugeLongArray is long-backed).
        let per_node_arrays_bytes = node_count.saturating_mul(3).saturating_mul(8);

        // Java parity: DFS event stack sized by relationship count.
        let stack_bytes = relationship_count.saturating_mul(STACK_EVENT_SIZE_BYTES);

        let total_memory = visited_bytes
            .saturating_add(articulation_bytes)
            .saturating_add(per_node_arrays_bytes)
            .saturating_add(stack_bytes);

        // Conservative overhead for Vec/BitSet headers + allocator slack.
        let total_with_overhead = total_memory.saturating_add(total_memory / 5);

        MemoryRange::of_range(total_memory, total_with_overhead)
    }

    fn compute_bitset(&self) -> Result<(BitSet, std::time::Duration)> {
        self.validate()?;

        let start = Instant::now();

        let rel_types = RelationshipType::list_of(&self.config.relationship_types)
            .into_iter()
            .collect();
        let storage = ArticulationPointsStorageRuntime::with_relationship_types(
            self.graph_store.as_ref(),
            &rel_types,
        )?;
        let node_count = storage.node_count();
        if node_count == 0 {
            return Ok((BitSet::new(0), start.elapsed()));
        }

        let concurrency = Concurrency::of(self.config.concurrency.max(1));

        let mut progress_tracker = TaskProgressTracker::with_registry(
            articulation_points_progress_task(node_count).base().clone(),
            concurrency,
            JobId::new(),
            self.task_registry.as_ref(),
        );
        progress_tracker.begin_subtask_with_volume(node_count);

        let mut computation = ArticulationPointsComputationRuntime::new(node_count);
        let result =
            storage.compute_articulation_points(&mut computation, &mut progress_tracker)?;

        progress_tracker.end_subtask();

        Ok((result.articulation_points, start.elapsed()))
    }

    fn compute(&self) -> Result<ArticulationPointsResult> {
        let (bitset, elapsed) = self.compute_bitset()?;
        let mut points: Vec<u64> = Vec::with_capacity(bitset.cardinality());
        let mut idx = bitset.next_set_bit(0);
        while let Some(i) = idx {
            points.push(i as u64);
            idx = bitset.next_set_bit(i + 1);
        }

        Ok(ArticulationPointsResult {
            articulation_points: points,
            node_count: self.graph_store.node_count(),
            execution_time: elapsed,
        })
    }

    /// Stream mode: Get articulation points for each node
    ///
    /// Returns an iterator over articulation point rows.
    ///
    /// ## Example
    /// ```rust,no_run
    /// # use std::sync::Arc;
    /// # use gds::types::prelude::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::ArticulationPointsFacade;
    /// let results = ArticulationPointsFacade::new(graph).stream()?.collect::<Vec<_>>();
    /// ```
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = ArticulationPointRow>>> {
        self.validate()?;
        let result = self.compute()?;
        let rows = ArticulationPointsResultBuilder::new(result).rows();
        Ok(Box::new(rows.into_iter()))
    }

    /// Stream results keyed by graph-local mapped node IDs.
    pub fn stream_mapped(
        &self,
    ) -> Result<Box<dyn Iterator<Item = ArticulationPointRow<MappedNodeId>>>> {
        let result = self.compute()?;
        Ok(Box::new(result.articulation_points.into_iter().map(
            |node_id| ArticulationPointRow {
                node_id: MappedNodeId::new(node_id),
            },
        )))
    }

    /// Stats mode: Get aggregated statistics
    ///
    /// Returns articulation point count and execution time.
    ///
    /// ## Example
    /// ```rust,no_run
    /// # use std::sync::Arc;
    /// # use gds::types::prelude::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::ArticulationPointsFacade;
    /// let stats = ArticulationPointsFacade::new(graph).stats()?;
    /// println!("Found {} articulation points", stats.articulation_point_count);
    /// ```
    pub fn stats(&self) -> Result<ArticulationPointsStats> {
        self.validate()?;
        let result = self.compute()?;
        Ok(ArticulationPointsResultBuilder::new(result).stats())
    }
}

impl ArticulationPointsFacade<DefaultGraphStore> {
    /// Mutate mode: Compute and store as node property.
    pub fn mutate(self, property_name: &str) -> Result<ArticulationPointsMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;
        let articulation_points = result.articulation_points.clone();
        let builder = ArticulationPointsResultBuilder::new(result);

        let node_count = GraphStoreRead::node_count(self.graph_store.as_ref());
        let mut scores = vec![0.0; node_count];
        for node_id in articulation_points {
            let idx = node_id as usize;
            if idx < node_count {
                scores[idx] = 1.0;
            }
        }

        let nodes_updated = node_count as u64;
        let backend = VecDouble::from(scores);
        let values = DefaultDoubleNodePropertyValues::from_collection(backend, node_count);
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        let mut new_store = self.graph_store.as_ref().clone();
        let labels: HashSet<NodeLabel> = GraphStore::node_labels(&new_store);
        new_store
            .add_node_property(labels, property_name.to_string(), values)
            .map_err(|e| {
                AlgorithmError::Execution(format!(
                    "ArticulationPoints mutate failed to add property: {e}"
                ))
            })?;

        let summary = ArticulationPointsMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: builder.execution_time_ms(),
        };

        Ok(ArticulationPointsMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode is not implemented yet for Articulation Points.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;
        let nodes_written = result.articulation_points.len() as u64;
        let execution_time = result.execution_time;

        Ok(WriteResult::new(
            nodes_written,
            property_name.to_string(),
            execution_time,
        ))
    }
}
impl<Store: GraphStoreRead + ?Sized> AlgorithmRunner for ArticulationPointsFacade<Store> {
    fn algorithm_name(&self) -> &'static str {
        "articulationPoints"
    }

    fn description(&self) -> &'static str {
        "Find cut vertices (articulation points) in an undirected graph"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::GraphStoreConfig;
    use crate::procedures::GraphFacade;

    use crate::projection::RelationshipType;
    use crate::types::graph::MappedNodeId;
    use crate::types::graph::OriginalNodeId;
    use crate::types::graph::{RelationshipTopology, SimpleIdMap};
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore, GraphName,
    };
    use crate::types::properties::PropertyValues;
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
    fn facade_finds_articulation_points_on_path() {
        // 0-1-2-3-4 => 1,2,3
        let store = store_from_undirected_edges(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.articulation_points().stream().unwrap().collect();
        let ids: Vec<u64> = rows.into_iter().map(|r| r.node_id).collect();

        assert!(ids.contains(&1));
        assert!(ids.contains(&2));
        assert!(ids.contains(&3));
        assert!(!ids.contains(&0));
        assert!(!ids.contains(&4));
    }

    #[test]
    fn facade_cycle_has_no_articulation_points() {
        // 0-1-2-3-0
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]);
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.articulation_points().stream().unwrap().collect();
        assert!(rows.is_empty());
    }

    #[test]
    fn facade_treats_directed_projection_as_undirected_connectivity() {
        let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); 5];
        let mut incoming: Vec<Vec<MappedNodeId>> = vec![Vec::new(); 5];
        for (source, target) in [(0usize, 1usize), (1, 2), (2, 3), (3, 4)] {
            outgoing[source]
                .push(MappedNodeId::try_from(target).expect("fixture node ID must fit"));
            incoming[target]
                .push(MappedNodeId::try_from(source).expect("fixture node ID must fit"));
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

        let store = DefaultGraphStore::new(
            GraphStoreConfig::default(),
            GraphName::new("g"),
            DatabaseInfo::new(
                DatabaseId::new("db"),
                DatabaseLocation::remote("localhost", 7687, None, None),
            ),
            schema,
            Capabilities::default(),
            SimpleIdMap::from_original_ids((0..5).map(OriginalNodeId::new)),
            relationship_topologies,
        );
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.articulation_points().stream().unwrap().collect();
        let ids: Vec<u64> = rows.into_iter().map(|r| r.node_id).collect();

        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn mutate_adds_articulation_point_property() {
        let store = store_from_undirected_edges(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph
            .articulation_points()
            .mutate("is_articulation_point")
            .unwrap();

        let values = GraphStoreRead::node_property_values(
            result.updated_store.as_ref(),
            "is_articulation_point",
        )
        .unwrap();

        assert_eq!(values.element_count(), 5);
        assert_eq!(values.double_value(0).unwrap(), 0.0);
        assert_eq!(values.double_value(1).unwrap(), 1.0);
        assert_eq!(values.double_value(2).unwrap(), 1.0);
        assert_eq!(values.double_value(3).unwrap(), 1.0);
        assert_eq!(values.double_value(4).unwrap(), 0.0);
    }

    #[test]
    fn stats_include_node_count() {
        let store = store_from_undirected_edges(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
        let graph = GraphFacade::new(Arc::new(store));

        let stats = graph.articulation_points().stats().unwrap();

        assert_eq!(stats.node_count, 5);
        assert_eq!(stats.articulation_point_count, 3);
    }
}
