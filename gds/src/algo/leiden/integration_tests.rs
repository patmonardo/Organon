use super::spec::LeidenConfig;
use super::{AdjacencyGraph, LeidenComputationRuntime};
use crate::algo::leiden::LEIDENAlgorithmSpec;
use crate::projection::eval::algorithm::AlgorithmSpec;
use crate::task::concurrency::TerminationFlag;
use serde_json::json;

#[test]
fn leiden_algorithm_spec_parses_and_validates_config() {
    let spec = LEIDENAlgorithmSpec::new("test_graph".to_string());

    let parsed = spec
        .parse_config(&json!({
            "maxIterations": 20,
            "includeIntermediateCommunities": true,
            "randomSeed": 7,
            "seedCommunities": [10, 10, 20]
        }))
        .unwrap();
    let config: LeidenConfig = serde_json::from_value(parsed).unwrap();
    assert_eq!(config.concurrency, 4);
    assert_eq!(config.max_iterations, 20);
    assert!(config.include_intermediate_communities);
    assert_eq!(config.random_seed, 7);
    assert_eq!(config.seed_communities, Some(vec![10, 10, 20]));

    let error = spec.parse_config(&json!({ "gamma": 101.0 })).unwrap_err();
    assert!(error.to_string().contains("gamma"));
}

fn build_adj(node_count: usize, edges: &[(usize, usize, f64)]) -> AdjacencyGraph {
    let mut adj = vec![Vec::new(); node_count];
    for &(u, v, w) in edges {
        adj[u].push((v, w));
        adj[v].push((u, w));
    }
    AdjacencyGraph::new(node_count, adj)
}

#[test]
fn leiden_empty_graph() {
    let graph = build_adj(0, &[]);
    let config = LeidenConfig::default();
    let mut runtime = LeidenComputationRuntime::new();
    let result = runtime
        .compute(&graph, &config, &TerminationFlag::default())
        .unwrap();
    assert_eq!(result.communities.len(), 0);
    assert_eq!(result.levels, 0);
}

#[test]
fn leiden_isolated_nodes_each_community() {
    let graph = build_adj(5, &[]);
    let config = LeidenConfig::default();
    let mut runtime = LeidenComputationRuntime::new();
    let result = runtime
        .compute(&graph, &config, &TerminationFlag::default())
        .unwrap();

    let mut ids = result.communities.clone();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 5);
}

#[test]
fn leiden_isolated_seeded_nodes_preserve_seed_labels() {
    let graph = build_adj(3, &[]);
    let config = LeidenConfig {
        seed_communities: Some(vec![10, 10, 20]),
        ..LeidenConfig::default()
    };
    let mut runtime = LeidenComputationRuntime::new();
    let result = runtime
        .compute(&graph, &config, &TerminationFlag::default())
        .unwrap();

    assert_eq!(result.communities, vec![10, 10, 20]);
}

#[test]
fn leiden_rejects_mismatched_seed_length() {
    let config = LeidenConfig {
        seed_communities: Some(vec![0, 1]),
        ..LeidenConfig::default()
    };

    assert!(config.validate_for_node_count(3).is_err());
}

#[test]
fn leiden_stats_include_node_count() {
    let stats = super::spec::LeidenResultBuilder::new(super::spec::LeidenResult {
        communities: vec![10, 10, 20],
        community_count: 2,
        modularity: 0.5,
        levels: 1,
        ran_levels: 1,
        converged: true,
        did_converge: true,
        modularities: vec![0.5],
        intermediate_communities: None,
        node_count: 3,
        execution_time: std::time::Duration::default(),
    })
    .stats();

    assert_eq!(stats.node_count, 3);
    assert_eq!(stats.community_count, 2);
    assert!(stats.converged);
}

#[test]
fn leiden_two_components_stay_separate() {
    // Component A: 0-1-2 ; Component B: 3-4
    let graph = build_adj(5, &[(0, 1, 1.0), (1, 2, 1.0), (3, 4, 1.0)]);

    let config = LeidenConfig {
        max_iterations: 10,
        tolerance: 0.0,
        ..LeidenConfig::default()
    };

    let mut runtime = LeidenComputationRuntime::new();
    let result = runtime
        .compute(&graph, &config, &TerminationFlag::default())
        .unwrap();

    let c0 = result.communities[0];
    let c1 = result.communities[1];
    let c2 = result.communities[2];
    let c3 = result.communities[3];
    let c4 = result.communities[4];

    assert_eq!(c0, c1);
    assert_eq!(c1, c2);
    assert_eq!(c3, c4);
    assert_ne!(c0, c3);
}

#[test]
fn leiden_preserves_converged_seed_partition_without_refinement() {
    let graph = build_adj(4, &[(0, 1, 1.0), (2, 3, 1.0)]);

    let config = LeidenConfig {
        seed_communities: Some(vec![0, 0, 0, 0]),
        max_iterations: 1,
        tolerance: 0.0,
        ..LeidenConfig::default()
    };

    let mut runtime = LeidenComputationRuntime::new();
    let result = runtime
        .compute(&graph, &config, &TerminationFlag::default())
        .unwrap();

    assert_eq!(result.communities, vec![0, 0, 0, 0]);
    assert!(result.converged);
}

#[test]
fn leiden_tracks_intermediate_communities_when_enabled() {
    let graph = build_adj(3, &[(0, 1, 1.0)]);
    let config = LeidenConfig {
        include_intermediate_communities: true,
        max_iterations: 2,
        ..LeidenConfig::default()
    };

    let mut runtime = LeidenComputationRuntime::new();
    let result = runtime
        .compute(&graph, &config, &TerminationFlag::default())
        .unwrap();

    let levels = result.intermediate_communities.as_ref().unwrap();
    assert!(!levels.is_empty());
    assert!(levels.iter().all(|level| level.len() == 3));
    assert_eq!(result.intermediate_communities(0).len(), levels.len());
    assert!(!result.modularities.is_empty());
}

#[test]
fn leiden_preserves_seed_ids_when_an_earlier_community_disappears() {
    let graph = build_adj(3, &[(0, 1, 1.0)]);
    let config = LeidenConfig {
        seed_communities: Some(vec![10, 20, 30]),
        include_intermediate_communities: true,
        ..LeidenConfig::default()
    };
    let result = LeidenComputationRuntime::new()
        .compute(&graph, &config, &TerminationFlag::running_true())
        .unwrap();

    assert_eq!(result.communities, [20, 20, 30]);
    assert!(result
        .intermediate_communities
        .unwrap()
        .iter()
        .all(|level| level[2] == 30));
}

#[test]
fn leiden_intermediate_falls_back_to_final_assignment() {
    let graph = build_adj(2, &[(0, 1, 1.0)]);
    let config = LeidenConfig::default();
    let mut runtime = LeidenComputationRuntime::new();
    let result = runtime
        .compute(&graph, &config, &TerminationFlag::default())
        .unwrap();

    assert_eq!(
        result.intermediate_communities(0),
        vec![result.communities[0]]
    );
}
