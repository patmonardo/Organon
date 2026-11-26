use super::spec::conductance_progress_task;
use super::spec::ConductanceConfig;
use super::ConductanceComputationRuntime;
use super::ConductanceStorageRuntime;
// progress_task helper removed; construct a local base task when needed
// use crate::algo::conductance::progress_task;
use crate::config::GraphStoreConfig;
use crate::projection::RelationshipType;
use crate::task::concurrency::Concurrency;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::EmptyTaskRegistryFactory;
use crate::task::progress::JobId;
use crate::task::progress::TaskProgressTracker;
use crate::types::graph::MappedNodeId;
use crate::types::graph::RelationshipTopology;
use crate::types::graph::SimpleIdMap;
use crate::types::graph_store::Capabilities;
use crate::types::graph_store::{DatabaseId, DatabaseInfo, DatabaseLocation, GraphName};
use crate::types::prelude::{DefaultGraphStore, GraphStore};
use crate::types::schema::GraphSchema;
use std::collections::HashMap;

fn node(value: u64) -> MappedNodeId {
    MappedNodeId::new(value)
}

fn make_store(outgoing: Vec<Vec<MappedNodeId>>) -> DefaultGraphStore {
    let node_count = outgoing.len();

    let graph_name = GraphName::new("g");
    let database_info = DatabaseInfo::new(
        DatabaseId::new("db"),
        DatabaseLocation::remote("localhost", 7687, None, None),
    );

    // Minimal schema/capabilities.
    let schema = GraphSchema::empty();
    let capabilities = Capabilities::default();

    // Simple id_map with nodes 0..node_count.
    let id_map = SimpleIdMap::from_original_ids(
        (0..node_count)
            .map(|node| i64::try_from(node).expect("fixture node must fit original ID space")),
    );

    let topology = RelationshipTopology::new(outgoing, None);

    let mut relationship_topologies = HashMap::new();
    relationship_topologies.insert(RelationshipType::of("R"), topology);

    DefaultGraphStore::new(
        GraphStoreConfig::default(),
        graph_name,
        database_info,
        schema,
        capabilities,
        id_map,
        relationship_topologies,
    )
}

#[test]
fn conductance_matches_expected_small_graph() {
    // Directed graph with 3 nodes:
    // 0 -> 1 (internal for community 0)
    // 1 -> 2 (external for community 0)
    // 2 -> 0 (external for community 1)
    let mut store = make_store(vec![vec![node(1)], vec![node(2)], vec![node(0)]]);

    // Community IDs can be sparse and need not fit the mapped Node ID domain.
    store
        .add_node_property_i64("community".to_string(), vec![0, 0, i64::MAX])
        .expect("add community property");

    let config = ConductanceConfig {
        concurrency: 2,
        min_batch_size: 1,
        community_property: "community".to_string(),
        ..ConductanceConfig::default()
    };

    let storage = ConductanceStorageRuntime::new();
    let mut runtime = ConductanceComputationRuntime::new();

    let base_task = conductance_progress_task(store.node_count());
    let registry_factory = EmptyTaskRegistryFactory;
    let mut progress = TaskProgressTracker::with_registry(
        base_task,
        Concurrency::of(config.concurrency.max(1)),
        JobId::new(),
        &registry_factory,
    );
    let result = storage
        .compute_conductance(
            &mut runtime,
            &store,
            &config,
            &mut progress,
            &TerminationFlag::default(),
        )
        .expect("compute conductance");

    // Community 0: internal=1, external=1 => 0.5
    assert!((result.community_conductances.get(&0).unwrap() - 0.5).abs() < 1e-12);
    // Largest community ID: internal=0, external=1 => 1.0
    assert!(
        (result
            .community_conductances
            .get(&(i64::MAX as u64))
            .unwrap()
            - 1.0)
            .abs()
            < 1e-12
    );
    // Global avg: (0.5 + 1.0) / 2 = 0.75
    assert!((result.global_average_conductance - 0.75).abs() < 1e-12);
}

#[test]
fn negative_target_community_counts_as_external() {
    let mut store = make_store(vec![vec![node(1)], vec![]]);

    store
        .add_node_property_i64("community".to_string(), vec![0, -1])
        .expect("add community property");

    let config = ConductanceConfig {
        concurrency: 2,
        min_batch_size: 1,
        community_property: "community".to_string(),
        ..ConductanceConfig::default()
    };

    let storage = ConductanceStorageRuntime::new();
    let mut runtime = ConductanceComputationRuntime::new();

    let base_task = conductance_progress_task(store.node_count());
    let registry_factory = EmptyTaskRegistryFactory;
    let mut progress = TaskProgressTracker::with_registry(
        base_task,
        Concurrency::of(config.concurrency.max(1)),
        JobId::new(),
        &registry_factory,
    );
    let result = storage
        .compute_conductance(
            &mut runtime,
            &store,
            &config,
            &mut progress,
            &TerminationFlag::default(),
        )
        .expect("compute conductance");

    assert_eq!(result.community_count, 1);
    assert_eq!(result.community_conductances.get(&0).copied(), Some(1.0));
    assert_eq!(result.global_average_conductance, 1.0);
}
