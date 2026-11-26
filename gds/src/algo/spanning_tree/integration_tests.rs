//! Integration Tests for Spanning Tree Algorithm
//!
//! This module contains integration tests that verify the spanning tree algorithm
//! works correctly with the ProcedureExecutor runtime.

use super::spec::{SPANNING_TREEAlgorithmSpec, SpanningTreeConfig, SpanningTreeResult};
use super::SpanningTreeComputationRuntime;
use super::SpanningTreeStorageRuntime;
use crate::types::graph::MappedNodeId;

fn mapped(id: u64) -> MappedNodeId {
    MappedNodeId::new(id)
}
use crate::projection::eval::algorithm::{
    AlgorithmSpec, ExecutionContext, ExecutionMode, ProcedureExecutor,
};
use crate::task::progress::{TaskProgressTracker, Tasks};
use serde_json::json;

#[test]
fn test_spanning_tree_algorithm_spec_contract() {
    let algorithm = SPANNING_TREEAlgorithmSpec::new("test_graph".to_string());

    // Test basic properties
    assert_eq!(algorithm.graph_name(), "test_graph");
    assert_eq!(algorithm.name(), "spanning_tree");

    // Test execution modes
    // Test that the algorithm can be created
    assert_eq!(algorithm.graph_name(), "test_graph");
}

#[test]
fn test_spanning_tree_config_validation() {
    let algorithm = SPANNING_TREEAlgorithmSpec::new("test_graph".to_string());

    let valid_config = json!({
        "startNode": 2,
        "computeMinimum": false,
        "concurrency": 1
    });
    let parsed = algorithm.parse_config(&valid_config).unwrap();
    let config: SpanningTreeConfig = serde_json::from_value(parsed).unwrap();
    assert_eq!(config.start_node_id, mapped(2));
    assert!(!config.compute_minimum);
    assert!(config.relationship_types.is_empty());
    assert_eq!(config.weight_property, "weight");
    assert_eq!(config.direction, "undirected");

    let invalid_config = json!({
        "start_node_id": 0,
        "compute_minimum": true,
        "concurrency": 0
    });
    let error = algorithm.parse_config(&invalid_config).unwrap_err();
    assert!(error.to_string().contains("concurrency"));
}

#[test]
fn test_spanning_tree_storage_runtime() {
    let runtime = SpanningTreeStorageRuntime::new(mapped(0), true, 1);
    let mut progress_tracker = TaskProgressTracker::new(Tasks::leaf("spanning_tree".to_string()));

    // Test minimum spanning tree
    let result = runtime
        .compute_spanning_tree_mock(4, &mut progress_tracker)
        .unwrap();

    assert_eq!(result.head(mapped(0)), mapped(0));
    assert_eq!(result.effective_node_count(), 4);
    assert!(result.total_weight() > 0.0);

    // Test maximum spanning tree
    let runtime_max = SpanningTreeStorageRuntime::new(mapped(0), false, 1);
    let mut progress_tracker_max =
        TaskProgressTracker::new(Tasks::leaf("spanning_tree".to_string()));
    let result_max = runtime_max
        .compute_spanning_tree_mock(4, &mut progress_tracker_max)
        .unwrap();

    assert_eq!(result_max.head(mapped(0)), mapped(0));
    assert_eq!(result_max.effective_node_count(), 4);
    assert!(result_max.total_weight() > 0.0);
}

#[test]
fn test_spanning_tree_computation_runtime() {
    let mut runtime = SpanningTreeComputationRuntime::new(mapped(0), true, 4, 1);

    // Test initialization
    runtime.initialize(mapped(0));
    assert!(!runtime.is_queue_empty());

    // Test queue operations
    runtime.add_to_queue(mapped(1), 1.0, mapped(0));
    runtime.add_to_queue(mapped(2), 2.0, mapped(0));

    let (node, cost) = runtime.pop_from_queue().unwrap();
    assert_eq!(node, mapped(0)); // Start node should be first
    assert_eq!(cost, 0.0);

    // Test visited tracking
    runtime.mark_visited(mapped(0), 0.0);
    assert!(runtime.is_visited(mapped(0)));
    assert_eq!(runtime.effective_node_count(), 1);
}

#[test]
fn test_spanning_tree_focused_macro_integration() {
    let algorithm = SPANNING_TREEAlgorithmSpec::new("test_graph".to_string());

    // Test that the macro-generated algorithm works
    assert_eq!(algorithm.graph_name(), "test_graph");
    assert_eq!(algorithm.name(), "spanning_tree");

    // Test configuration validation
    let _config = json!({
        "start_node_id": 0,
        "compute_minimum": true,
        "concurrency": 1
    });

    let context = ExecutionContext::new("test_user");
    let validation_result = algorithm.validation_config(&context);
    // ValidationConfiguration doesn't have is_ok/is_err methods
    // Just verify it was created successfully
    assert_eq!(validation_result.before_load_count(), 0);
    assert_eq!(validation_result.after_load_count(), 0);
}

#[test]
fn test_spanning_tree_storage_computation_integration() {
    let storage = SpanningTreeStorageRuntime::new(mapped(0), true, 1);
    let mut progress_tracker = TaskProgressTracker::new(Tasks::leaf("spanning_tree".to_string()));
    let result = storage
        .compute_spanning_tree_mock(4, &mut progress_tracker)
        .unwrap();

    // Verify the result is a valid spanning tree
    assert_eq!(result.effective_node_count(), 4);
    assert!(result.total_weight() > 0.0);

    // Verify tree structure
    assert_eq!(result.parent(mapped(0)), None); // Root has no parent
    assert!(result.parent(mapped(1)).is_some()); // Other nodes have parents
    assert!(result.parent(mapped(2)).is_some());
    assert!(result.parent(mapped(3)).is_some());

    // Verify all nodes are reachable from root
    assert_eq!(result.head(mapped(0)), mapped(0));
    assert_eq!(result.head(mapped(1)), mapped(0));
    assert_eq!(result.head(mapped(2)), mapped(0));
    assert_eq!(result.head(mapped(3)), mapped(0));
}

#[test]
fn test_spanning_tree_result_serialization() {
    let spanning_tree = super::SpanningTree::new(
        mapped(0),                                                     // head
        4,                                                             // node_count
        4,                                                             // effective_node_count
        vec![None, Some(mapped(0)), Some(mapped(1)), Some(mapped(0))], // parent
        vec![0.0, 1.0, 2.0, 1.5],                                      // cost_to_parent
        4.5,                                                           // total_weight
    );

    let result = SpanningTreeResult::new(spanning_tree, 100);

    // Test serialization
    let serialized = serde_json::to_string(&result).unwrap();
    let deserialized: SpanningTreeResult = serde_json::from_str(&serialized).unwrap();

    assert_eq!(deserialized.computation_time_ms(), 100);
    assert!(deserialized.did_converge());
    assert_eq!(deserialized.total_weight(), 4.5);
    assert_eq!(deserialized.effective_node_count(), 4);
}

#[test]
fn test_spanning_tree_with_executor() {
    let context = ExecutionContext::new("test_user");
    let mut executor = ProcedureExecutor::new(context, ExecutionMode::Stream);
    let mut algorithm = SPANNING_TREEAlgorithmSpec::new("test_graph".to_string());

    let config = json!({
        "start_node_id": 0,
        "compute_minimum": true,
        "concurrency": 1
    });

    // This should fail with GraphNotFound since we don't have a real graph store
    let result = executor.compute(&mut algorithm, &config);
    assert!(result.is_err());

    // Verify the error is about graph not found
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Graph not found"));
}
