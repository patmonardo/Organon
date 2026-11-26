//! Bridges Facade
//!
//! Live wiring for bridge edge detection in undirected graphs.

use crate::algo::algorithms::{AlgorithmRunner, Result};
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::bridges::storage::BridgesStorageRuntime;
use crate::algo::bridges::{
    bridges_progress_task, Bridge, BridgesComputationRuntime, BridgesConfig, BridgesMutateResult,
    BridgesMutationSummary, BridgesResult, BridgesResultBuilder, BridgesRow, BridgesStats,
    STACK_EVENT_SIZE_BYTES,
};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::RelationshipType;
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::memory::MemoryRange;
use crate::task::progress::ProgressTracker;
use crate::task::progress::{
    EmptyTaskRegistryFactory, JobId, TaskProgressTracker, TaskRegistryFactory,
};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::{DefaultGraphStore, GraphStore};
use crate::types::properties::relationship::DefaultRelationshipPropertyValues;
use crate::types::properties::relationship::RelationshipPropertyValues;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

/// Bridges facade bound to a live graph store
#[derive(Clone)]
pub struct BridgesFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: BridgesConfig,
    task_registry: Arc<dyn TaskRegistryFactory>,
}

impl<Store: GraphStoreRead + ?Sized> BridgesFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: BridgesConfig::default(),
            task_registry: Arc::new(EmptyTaskRegistryFactory),
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: BridgesConfig) -> Result<Self> {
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
        let parsed: BridgesConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: BridgesConfig) -> Result<Self> {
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

    /// Run the algorithm and return the bridges
    pub fn run(&self) -> Result<Vec<Bridge>> {
        self.validate()?;
        let (bridges, _) = self.compute_bridges()?;
        Ok(bridges)
    }

    /// Stream mode: Get bridges for each edge
    ///
    /// Returns an iterator over bridge edge rows.
    ///
    /// ## Example
    /// ```rust,no_run
    /// # use std::sync::Arc;
    /// # use gds::types::prelude::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::BridgesFacade;
    /// let results = BridgesFacade::new(graph).stream()?.collect::<Vec<_>>();
    /// ```
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = BridgesRow>>> {
        self.validate()?;
        let result = self.compute()?;
        let rows = BridgesResultBuilder::new(result).rows();
        Ok(Box::new(rows.into_iter()))
    }

    /// Stream results keyed by graph-local mapped node IDs.
    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = BridgesRow<MappedNodeId>>>> {
        let (bridges, _) = self.compute_bridges()?;
        Ok(Box::new(bridges.into_iter().map(|bridge| BridgesRow {
            from: MappedNodeId::new(bridge.from),
            to: MappedNodeId::new(bridge.to),
        })))
    }

    /// Stats mode: Get aggregated statistics
    ///
    /// Returns bridge count and execution time.
    ///
    /// ## Example
    /// ```rust,no_run
    /// # use std::sync::Arc;
    /// # use gds::types::prelude::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::BridgesFacade;
    /// let stats = BridgesFacade::new(graph).stats()?;
    /// println!("Found {} bridges", stats.bridge_count);
    /// ```
    pub fn stats(&self) -> Result<BridgesStats> {
        self.validate()?;
        let result = self.compute()?;
        Ok(BridgesResultBuilder::new(result).stats())
    }

    /// Estimate memory requirements for bridges computation.
    ///
    /// # Returns
    /// Memory range estimate (min/max bytes)
    ///
    /// # Example
    /// ```ignore
    /// # use std::sync::Arc;
    /// # use gds::types::prelude::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::BridgesFacade;
    /// let facade = BridgesFacade::new(graph);
    /// let memory = facade.estimate_memory();
    /// println!("Will use between {} and {} bytes", memory.min(), memory.max());
    /// ```
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let relationship_count = self.graph_store.relationship_count();

        let bitset_bytes = (node_count + 7) / 8;
        let tin_bytes = node_count.saturating_mul(8);
        let low_bytes = node_count.saturating_mul(8);
        let visited_bytes = bitset_bytes;
        let bridge_bytes = node_count.saturating_mul(std::mem::size_of::<Bridge>());
        let stack_bytes = relationship_count.saturating_mul(STACK_EVENT_SIZE_BYTES);

        let total_memory = tin_bytes
            .saturating_add(low_bytes)
            .saturating_add(visited_bytes)
            .saturating_add(bridge_bytes)
            .saturating_add(stack_bytes);

        let total_with_overhead = total_memory.saturating_add(total_memory / 5);

        MemoryRange::of_range(total_memory, total_with_overhead)
    }

    fn compute_bridges(&self) -> Result<(Vec<Bridge>, std::time::Duration)> {
        self.validate()?;

        let start = Instant::now();

        // Create both runtimes (factory pattern)
        let rel_types = RelationshipType::list_of(&self.config.relationship_types)
            .into_iter()
            .collect();
        let storage =
            BridgesStorageRuntime::with_relationship_types(self.graph_store.as_ref(), &rel_types)?;
        let mut computation = BridgesComputationRuntime::new_with_stack_capacity(
            storage.node_count(),
            storage.relationship_count(),
        );

        let node_count = storage.node_count();
        if node_count == 0 {
            return Ok((Vec::new(), start.elapsed()));
        }

        let concurrency = Concurrency::of(self.config.concurrency.max(1));

        let mut progress_tracker = TaskProgressTracker::with_registry(
            bridges_progress_task(node_count).base().clone(),
            concurrency,
            JobId::new(),
            self.task_registry.as_ref(),
        );
        progress_tracker.begin_subtask_with_volume(node_count);

        let termination = TerminationFlag::running_true();
        let progress_handle = progress_tracker.clone();
        let on_progress = Arc::new(move || {
            let mut tracker = progress_handle.clone();
            tracker.log_progress(1);
        });

        // Call storage.compute_bridges() - Applications talk only to procedures
        let result = storage
            .compute_bridges(&mut computation, &termination, on_progress)
            .map_err(|e| AlgorithmError::Execution(format!("Bridges terminated: {e}")))?;

        progress_tracker.end_subtask();

        Ok((result.bridges, start.elapsed()))
    }

    fn compute(&self) -> Result<BridgesResult> {
        let (bridges, elapsed) = self.compute_bridges()?;
        Ok(BridgesResult {
            bridges,
            node_count: self.graph_store.node_count(),
            execution_time: elapsed,
        })
    }
}

impl BridgesFacade<DefaultGraphStore> {
    /// Mutate mode: Compute and store as node property.
    pub fn mutate(self, property_name: &str) -> Result<BridgesMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;
        let bridges = result.bridges.clone();
        let builder = BridgesResultBuilder::new(result);
        let bridge_set: HashSet<(u64, u64)> = bridges
            .into_iter()
            .map(|bridge| (bridge.from, bridge.to))
            .collect();

        let mut new_store = (*self.graph_store).clone();
        let mut edges_updated = 0u64;

        let selected = if self.config.relationship_types.is_empty() {
            GraphStoreRead::relationship_types(self.graph_store.as_ref())
        } else {
            RelationshipType::list_of(&self.config.relationship_types)
                .into_iter()
                .collect()
        };
        for rel_type in selected {
            let mut rel_types = HashSet::new();
            rel_types.insert(rel_type.clone());

            let graph = GraphStoreRead::get_graph_with_types(self.graph_store.as_ref(), &rel_types)
                .map_err(|e| {
                    AlgorithmError::Execution(format!(
                        "Bridges mutate failed to read relationships: {e}"
                    ))
                })?;

            let fallback = graph.default_property_value();
            let mut values: Vec<f64> = Vec::with_capacity(graph.relationship_count());

            for node_index in 0..graph.node_count() {
                let source = MappedNodeId::try_from(node_index).map_err(|_| {
                    AlgorithmError::Execution(
                        "Bridges mutate graph exceeds the mapped node ID domain".to_string(),
                    )
                })?;
                for cursor in graph.stream_relationships(source, fallback) {
                    let target = cursor.target_id();
                    let (a, b) = if source <= target {
                        (u64::from(source), u64::from(target))
                    } else {
                        (u64::from(target), u64::from(source))
                    };
                    let is_bridge = bridge_set.contains(&(a, b));
                    values.push(if is_bridge { 1.0 } else { 0.0 });
                }
            }

            edges_updated += values.len() as u64;
            if values.is_empty() {
                continue;
            }

            let element_count = values.len();
            let pv: Arc<dyn RelationshipPropertyValues> = Arc::new(
                DefaultRelationshipPropertyValues::with_values(values, 0.0, element_count),
            );

            new_store
                .add_relationship_property(rel_type, property_name, pv)
                .map_err(|e| {
                    AlgorithmError::Execution(format!("Bridges mutate failed to add property: {e}"))
                })?;
        }

        let summary = BridgesMutationSummary {
            edges_updated,
            property_name: property_name.to_string(),
            execution_time_ms: builder.execution_time_ms(),
        };

        Ok(BridgesMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode is not implemented yet for Bridges.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;
        let edges_written = result.bridges.len() as u64;
        let execution_time = result.execution_time;

        Ok(WriteResult::new(
            edges_written,
            property_name.to_string(),
            execution_time,
        ))
    }
}

impl<Store: GraphStoreRead + ?Sized> AlgorithmRunner for BridgesFacade<Store> {
    fn algorithm_name(&self) -> &'static str {
        "bridges"
    }

    fn description(&self) -> &'static str {
        "Find bridge edges (cut edges) in an undirected graph"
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
    use crate::types::graph::RelationshipIndex;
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
    fn facade_finds_bridge_on_path() {
        // 0-1-2-3 => all edges are bridges
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3)]);
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.bridges().stream().unwrap().collect();

        assert_eq!(rows.len(), 3);
        // All edges should be bridges
        assert!(rows
            .iter()
            .any(|r| (r.from == 0 && r.to == 1) || (r.from == 1 && r.to == 0)));
        assert!(rows
            .iter()
            .any(|r| (r.from == 1 && r.to == 2) || (r.from == 2 && r.to == 1)));
        assert!(rows
            .iter()
            .any(|r| (r.from == 2 && r.to == 3) || (r.from == 3 && r.to == 2)));
    }

    #[test]
    fn facade_cycle_has_no_bridges() {
        // 0-1-2-3-0 => no bridges (all edges in cycle)
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]);
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.bridges().stream().unwrap().collect();
        assert!(rows.is_empty());
    }

    #[test]
    fn facade_parallel_edges_are_not_bridges() {
        let store = store_from_undirected_edges(2, &[(0, 1), (0, 1)]);
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.bridges().stream().unwrap().collect();

        assert!(rows.is_empty());
    }

    #[test]
    fn facade_treats_directed_projection_as_undirected_connectivity() {
        let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); 4];
        let mut incoming: Vec<Vec<MappedNodeId>> = vec![Vec::new(); 4];
        for (source, target) in [(0usize, 1usize), (1, 2), (2, 3)] {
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
            SimpleIdMap::from_original_ids((0..4).map(OriginalNodeId::new)),
            relationship_topologies,
        );
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.bridges().stream().unwrap().collect();

        assert_eq!(rows.len(), 3);
        assert!(rows.iter().any(|r| r.from == 0 && r.to == 1));
        assert!(rows.iter().any(|r| r.from == 1 && r.to == 2));
        assert!(rows.iter().any(|r| r.from == 2 && r.to == 3));
    }

    #[test]
    fn facade_bridge_connects_cycles() {
        // Two cycles connected by a bridge: 0-1-2-0 and 3-4-5-3, connected by 2-3
        let store = store_from_undirected_edges(
            6,
            &[(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 5), (5, 3)],
        );
        let graph = GraphFacade::new(Arc::new(store));

        let rows: Vec<_> = graph.bridges().stream().unwrap().collect();

        assert_eq!(rows.len(), 1);
        let bridge = &rows[0];
        assert!((bridge.from == 2 && bridge.to == 3) || (bridge.from == 3 && bridge.to == 2));
    }

    #[test]
    fn mutate_adds_bridge_property() {
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3)]);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.bridges().mutate("is_bridge").unwrap();
        let rel_type = RelationshipType::of("REL");
        let values = GraphStoreRead::relationship_property_values(
            result.updated_store.as_ref(),
            &rel_type,
            "is_bridge",
        )
        .unwrap();

        assert_eq!(values.element_count(), 6);
        for idx in 0..values.element_count() {
            let relationship_index = RelationshipIndex::try_from(idx).unwrap();
            assert_eq!(values.double_value(relationship_index).unwrap(), 1.0);
        }
    }

    #[test]
    fn stats_include_node_count() {
        let store = store_from_undirected_edges(4, &[(0, 1), (1, 2), (2, 3)]);
        let graph = GraphFacade::new(Arc::new(store));

        let stats = graph.bridges().stats().unwrap();

        assert_eq!(stats.node_count, 4);
        assert_eq!(stats.bridge_count, 3);
    }
}
