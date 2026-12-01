//! A* Integration Tests
//!
//! **Translation Source**: Integration with `org.neo4j.gds.paths.astar.AStar`
//!
//! This module contains integration tests for A* algorithm with the executor runtime.

use super::*;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::{
    AlgorithmSpec, ExecutionContext, ExecutionMode, ProcedureExecutor,
};
use crate::task::progress::{TaskProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use serde_json::json;

fn node(value: u64) -> MappedNodeId {
    MappedNodeId::new(value)
}

#[test]
fn test_astar_algorithm_spec_contract() {
    let spec = ASTARAlgorithmSpec::new("test_graph".to_string());
    assert_eq!(spec.graph_name(), "test_graph");
    assert_eq!(spec.name(), "astar");
}

#[test]
fn test_astar_execution_modes() {
    let spec = ASTARAlgorithmSpec::new("test_graph".to_string());

    // Test that the spec can be created
    assert_eq!(spec.name(), "astar");
    assert_eq!(spec.graph_name(), "test_graph");
}

#[test]
fn test_astar_config_validation() {
    let config_input = r#"{
        "sourceNode": 0,
        "targetNode": 1,
        "relationshipWeightProperty": "weight",
        "latitudeProperty": "latitude",
        "longitudeProperty": "longitude",
        "concurrency": 4
    }"#;

    let config: AStarConfig = serde_json::from_str(config_input).unwrap();
    assert!(config.validate().is_ok());

    // Test invalid config
    let invalid_config_input = r#"{
        "sourceNode": 0,
        "targetNode": 1,
        "relationshipWeightProperty": "",
        "latitudeProperty": "",
        "longitudeProperty": "longitude",
        "concurrency": 0
    }"#;

    let invalid_config: AStarConfig = serde_json::from_str(invalid_config_input).unwrap();
    assert!(invalid_config.validate().is_err());
}

#[test]
fn test_astar_java_config_aliases() {
    let config: AStarConfig = serde_json::from_value(json!({
        "sourceNode": 3,
        "targetNode": 6,
        "relationshipWeightProperty": "distance",
        "latitudeProperty": "lat",
        "longitudeProperty": "lon",
        "relationshipTypes": ["ROAD"],
        "concurrency": 4
    }))
    .unwrap();

    assert_eq!(config.source_node, node(3));
    assert_eq!(config.target_node, node(6));
    assert_eq!(config.weight_property.as_deref(), Some("distance"));
    assert_eq!(config.latitude_property, "lat");
    assert_eq!(config.longitude_property, "lon");
    assert_eq!(config.relationship_types, vec!["ROAD".to_string()]);
    assert!(config.validate().is_ok());
}

#[test]
fn test_astar_algorithm_spec_parses_and_validates_config() {
    let spec = ASTARAlgorithmSpec::new("test_graph".to_string());

    let parsed = spec
        .parse_config(&json!({
            "sourceNode": 3,
            "targetNode": 6,
            "latitudeProperty": "lat",
            "longitudeProperty": "lon",
            "concurrency": 4
        }))
        .unwrap();
    let config: AStarConfig = serde_json::from_value(parsed).unwrap();
    assert_eq!(config.source_node, node(3));
    assert_eq!(config.target_node, node(6));
    assert_eq!(config.weight_property, None);
    assert!(config.relationship_types.is_empty());
    assert_eq!(config.direction, "outgoing");

    let error = spec
        .parse_config(&json!({
            "sourceNode": 3,
            "targetNode": 6,
            "latitudeProperty": "lat",
            "longitudeProperty": "lon",
            "concurrency": 4,
            "direction": "both"
        }))
        .unwrap_err();
    assert!(error.to_string().contains("direction"));
}

#[test]
fn test_astar_blank_weight_property_rejected() {
    let config: AStarConfig = serde_json::from_value(json!({
        "sourceNode": 0,
        "targetNode": 1,
        "relationshipWeightProperty": "   ",
        "latitudeProperty": "latitude",
        "longitudeProperty": "longitude",
        "concurrency": 4
    }))
    .unwrap();

    assert!(config.validate().is_err());
}

#[test]
fn test_astar_focused_macro_integration() {
    let spec = ASTARAlgorithmSpec::new("test_graph".to_string());
    let _config = AStarConfig::default();

    // Test that the macro-generated spec works
    assert_eq!(spec.name(), "astar");
    assert_eq!(spec.graph_name(), "test_graph");

    // Test config validation through spec
    let validation_config = spec.validation_config(&ExecutionContext::new("test"));
    assert!(validation_config.validate_before_load(&json!({})).is_ok());
}

#[test]
fn test_astar_with_executor() {
    let context = ExecutionContext::new("test_user");
    let mut executor = ProcedureExecutor::new(context, ExecutionMode::Stream);

    let mut algorithm = ASTARAlgorithmSpec::new("test_graph".to_string());
    let config = json!({
        "sourceNode": 0,
        "targetNode": 1,
        "latitudeProperty": "latitude",
        "longitudeProperty": "longitude",
        "concurrency": 4
    });

    // Execute the algorithm
    let result = executor.compute(&mut algorithm, &config);

    // Should get GraphNotFound error since we don't have a real graph
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Graph not found"));
}

#[test]
fn test_astar_storage_computation_integration() {
    let mut storage = AStarStorageRuntime::new(
        node(0),
        node(1),
        "latitude".to_string(),
        "longitude".to_string(),
    );

    let mut computation = AStarComputationRuntime::new();
    let mut progress_tracker = TaskProgressTracker::new(Tasks::leaf("astar".to_string()));

    let result = storage
        .compute_astar_path(&mut computation, None, 0, &mut progress_tracker)
        .unwrap();

    assert!(result.has_path());
    assert_eq!(result.path_length(), 2);
    assert!(result.total_cost >= 0.0);
    assert_eq!(result.nodes_explored, 2);
}

#[test]
fn test_astar_haversine_integration() {
    let mut storage =
        AStarStorageRuntime::new(node(0), node(1), "lat".to_string(), "lon".to_string());

    // Test Haversine distance calculation
    let distance = storage
        .compute_haversine_distance(node(0), node(1))
        .unwrap();
    assert!(distance >= 0.0);

    // Test with same node
    let zero_distance = storage
        .compute_haversine_distance(node(0), node(0))
        .unwrap();
    assert_eq!(zero_distance, 0.0);
}

#[test]
fn test_astar_coordinate_caching_integration() {
    let mut storage =
        AStarStorageRuntime::new(node(0), node(1), "lat".to_string(), "lon".to_string());

    // First call should populate cache
    let coords1 = storage.get_coordinates(node(5)).unwrap();

    // Second call should use cache
    let coords2 = storage.get_coordinates(node(5)).unwrap();

    assert_eq!(coords1, coords2);
    assert_eq!(storage.coordinate_cache.len(), 1);

    // Test distance calculation with cached coordinates
    let distance = storage
        .compute_haversine_distance(node(5), node(6))
        .unwrap();
    assert!(distance >= 0.0);
}

#[test]
fn test_astar_result_serialization() {
    let config = AStarConfig {
        source_node: node(0),
        target_node: node(1),
        weight_property: None,
        latitude_property: "lat".to_string(),
        longitude_property: "lon".to_string(),
        concurrency: 4,
        relationship_types: vec![],
        direction: "outgoing".to_string(),
    };

    // Test JSON serialization
    let json = serde_json::to_string(&config).unwrap();
    // Configurations serialize with their canonical camelCase keys.
    assert!(json.contains("sourceNode"));
    assert!(json.contains("targetNode"));
    assert!(json.contains("relationshipWeightProperty"));
    assert!(json.contains("latitudeProperty"));
    assert!(json.contains("longitudeProperty"));
    assert!(json.contains("concurrency"));

    // Test JSON deserialization
    let deserialized: AStarConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.source_node, config.source_node);
    assert_eq!(deserialized.target_node, config.target_node);
    assert_eq!(deserialized.weight_property, config.weight_property);
    assert_eq!(deserialized.latitude_property, config.latitude_property);
    assert_eq!(deserialized.longitude_property, config.longitude_property);
    assert_eq!(deserialized.concurrency, config.concurrency);
}

#[test]
fn test_astar_algorithm_completeness() {
    // Test that all major components work together
    let mut spec = ASTARAlgorithmSpec::new("test_graph".to_string());
    let config = AStarConfig::default();

    // Validate config
    assert!(config.validate().is_ok());
    let validation_config = spec.validation_config(&ExecutionContext::new("test"));
    assert!(validation_config.validate_before_load(&json!({})).is_ok());

    // Test storage runtime
    let mut storage = AStarStorageRuntime::new(
        config.source_node,
        config.target_node,
        config.latitude_property.clone(),
        config.longitude_property.clone(),
    );

    // Test computation runtime
    let mut computation = AStarComputationRuntime::new();

    let mut progress_tracker = TaskProgressTracker::new(Tasks::leaf("astar".to_string()));

    // Test integration
    let result = storage
        .compute_astar_path(&mut computation, None, 0, &mut progress_tracker)
        .unwrap();

    assert!(result.has_path());
    assert_eq!(result.path_length(), 2);
    assert!(result.total_cost >= 0.0);
    assert_eq!(result.nodes_explored, 2);

    // Test executor integration (should fail gracefully)
    let context = ExecutionContext::new("test_user");
    let mut executor = ProcedureExecutor::new(context, ExecutionMode::Stream);
    let exec_result = executor.compute(
        &mut spec,
        &json!({
            "sourceNode": 0,
            "targetNode": 1,
            "latitudeProperty": "latitude",
            "longitudeProperty": "longitude",
            "concurrency": 4
        }),
    );
    assert!(exec_result.is_err()); // Expected due to missing graph
}
