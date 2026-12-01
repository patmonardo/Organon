//! **Yen's Algorithm Specification**
//!
//! **Translation Source**: `org.neo4j.gds.paths.yens.Yens`
//!
//! This module defines the Yen's algorithm specification, configuration, and result types.

use super::YensComputationRuntime;
use super::YensStorageRuntime;
use crate::algo::algorithms::pathfinding::{
    PathFindingResult, PathFindingResultBuilder, PathResult,
};
use crate::algo::algorithms::{ExecutionMetadata, ResultBuilder};
use crate::config::validation::ConfigError;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::relationship_type::RelationshipType;
use crate::projection::Orientation;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::TaskProgressTracker;
use crate::task::progress::Tasks;
use crate::types::graph::MappedNodeId;
use crate::types::graph::RelationshipIndex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// Yen's algorithm configuration
///
/// Translation of: `ShortestPathYensBaseConfig.java`
/// This defines the parameters for Yen's K-shortest paths algorithm
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YensConfig {
    /// Source node for path finding
    #[serde(alias = "source_node")]
    pub source_node: MappedNodeId,
    /// Target node for path finding
    #[serde(alias = "target_node")]
    pub target_node: MappedNodeId,
    /// Number of shortest paths to find (K)
    #[serde(default = "default_k")]
    pub k: usize,
    /// Property name for relationship weights
    #[serde(
        rename = "relationshipWeightProperty",
        default,
        alias = "relationship_weight_property",
        alias = "weight_property",
        alias = "weightProperty"
    )]
    pub weight_property: Option<String>,
    /// Optional relationship types to include (empty means all types)
    #[serde(default, alias = "relationship_types")]
    pub relationship_types: Vec<String>,
    /// Direction for traversal ("outgoing" or "incoming")
    #[serde(default = "YensConfig::default_direction")]
    pub direction: String,
    /// Whether to track relationships
    #[serde(default = "default_false", alias = "track_relationships")]
    pub track_relationships: bool,
    /// Concurrency level for parallel processing
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

fn default_k() -> usize {
    1
}

fn default_false() -> bool {
    false
}

fn default_concurrency() -> usize {
    4
}

impl Default for YensConfig {
    fn default() -> Self {
        Self {
            source_node: MappedNodeId::ZERO,
            target_node: MappedNodeId::new(1),
            k: default_k(),
            weight_property: None,
            relationship_types: vec![],
            direction: Self::default_direction(),
            track_relationships: false,
            concurrency: default_concurrency(),
        }
    }
}

impl YensConfig {
    fn default_direction() -> String {
        "outgoing".to_string()
    }

    /// Validate configuration parameters
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "must be > 0".to_string(),
            });
        }
        if self.k == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "k".to_string(),
                reason: "must be > 0".to_string(),
            });
        }
        if self.source_node == self.target_node {
            return Err(ConfigError::InvalidParameter {
                parameter: "sourceNode".to_string(),
                reason: "source and target nodes must be different".to_string(),
            });
        }

        match self.direction.to_ascii_lowercase().as_str() {
            "outgoing" | "incoming" => {}
            other => {
                return Err(ConfigError::InvalidParameter {
                    parameter: "direction".to_string(),
                    reason: format!("must be 'outgoing' or 'incoming' (got '{other}')"),
                });
            }
        }

        if self
            .weight_property
            .as_deref()
            .is_some_and(|name| name.trim().is_empty())
        {
            return Err(ConfigError::InvalidParameter {
                parameter: "weightProperty".to_string(),
                reason: "must be non-empty".to_string(),
            });
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for YensConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        YensConfig::validate(self)
    }
}

/// Yen's algorithm result
///
/// Translation of: `PathFindingResult.java`
/// This contains the K shortest paths found by Yen's algorithm
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YensResult {
    /// List of K shortest paths
    pub paths: Vec<YensPathResult>,
    /// Number of paths found
    pub path_count: usize,
    /// Computation time in milliseconds
    pub computation_time_ms: u64,
    /// Number of spur-node shortest path searches attempted
    #[serde(default)]
    pub spur_searches: u64,
    /// Number of candidate paths generated
    #[serde(default)]
    pub candidates_generated: u64,
}

/// Individual path result from Yen's algorithm
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YensPathResult {
    /// Index of this path (1st, 2nd, 3rd shortest, etc.)
    pub index: u32,
    /// Source node
    pub source_node: MappedNodeId,
    /// Target node
    pub target_node: MappedNodeId,
    /// Path as sequence of node IDs
    pub node_ids: Vec<MappedNodeId>,
    /// Path as sequence of relationship IDs
    pub relationship_ids: Vec<RelationshipIndex>,
    /// Costs accumulated along the path
    pub costs: Vec<f64>,
    /// Total cost of the path
    pub total_cost: f64,
}

/// Statistics about Yen's execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YensStats {
    pub paths_found: u64,
    pub computation_time_ms: u64,
    pub execution_time_ms: u64,
    pub spur_searches: u64,
    pub candidates_generated: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YensMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YensWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for Yen's K-shortest paths: summary + updated store
#[derive(Debug, Clone)]
pub struct YensMutateResult {
    pub summary: YensMutationSummary,
    pub updated_store: std::sync::Arc<crate::types::prelude::DefaultGraphStore>,
}

fn mapped_path(path: &YensPathResult) -> PathResult<MappedNodeId> {
    PathResult {
        source: path.source_node,
        target: path.target_node,
        path: path.node_ids.clone(),
        cost: path.total_cost,
    }
}

/// Yen's result builder (pathfinding-family adapter).
pub struct YensResultBuilder {
    result: YensResult,
    execution_time: Duration,
    k: usize,
    track_relationships: bool,
}

impl YensResultBuilder {
    pub fn new(
        result: YensResult,
        execution_time: Duration,
        k: usize,
        track_relationships: bool,
    ) -> Self {
        Self {
            result,
            execution_time,
            k,
            track_relationships,
        }
    }

    pub fn result(
        result: YensResult,
        execution_time: Duration,
        k: usize,
        track_relationships: bool,
    ) -> Result<PathFindingResult, AlgorithmError> {
        Self::new(result, execution_time, k, track_relationships).build_pathfinding_result()
    }

    pub fn build_pathfinding_result(self) -> Result<PathFindingResult, AlgorithmError> {
        self.build_mapped_result().map(PathFindingResult::from)
    }

    pub(crate) fn build_mapped_result(
        self,
    ) -> Result<PathFindingResult<MappedNodeId>, AlgorithmError> {
        let paths = self.result.paths.iter().map(mapped_path).collect();

        let additional = HashMap::from([
            (
                "computation_time_ms".to_string(),
                self.result.computation_time_ms.to_string(),
            ),
            ("k".to_string(), self.k.to_string()),
            (
                "track_relationships".to_string(),
                self.track_relationships.to_string(),
            ),
            (
                "spur_searches".to_string(),
                self.result.spur_searches.to_string(),
            ),
            (
                "candidates_generated".to_string(),
                self.result.candidates_generated.to_string(),
            ),
        ]);

        let metadata = ExecutionMetadata {
            execution_time: self.execution_time,
            iterations: None,
            converged: None,
            additional,
        };

        PathFindingResultBuilder::new()
            .with_paths(paths)
            .with_metadata(metadata)
            .build()
            .map_err(|e| AlgorithmError::Execution(e.to_string()))
    }
}

// Generate the algorithm specification using focused macros
define_algorithm_spec! {
    name: "yens",
    output_type: YensResult,
    config_type: YensConfig,
    projection_hint: Dense,
    modes: [Stream, WriteNodeProperty],
    execute: |_self, graph_store, config_input, _context| {
        // Parse and validate configuration
        let parsed_config: YensConfig = serde_json::from_value(config_input.clone())
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Failed to parse config: {}", e)))?;

        parsed_config.validate()
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Config validation failed: {}", e)))?;

        // Create storage and computation runtimes
        let storage = YensStorageRuntime::new(
            parsed_config.source_node,
            parsed_config.target_node,
            parsed_config.k,
            parsed_config.track_relationships,
            parsed_config.concurrency,
        )
        .with_weighted(parsed_config.weight_property.is_some());

        let mut computation = YensComputationRuntime::new(
            parsed_config.source_node,
            parsed_config.target_node,
            parsed_config.k,
            parsed_config.track_relationships,
            parsed_config.concurrency,
        );

        let rel_types: HashSet<RelationshipType> = if parsed_config.relationship_types.is_empty() {
            graph_store.relationship_types()
        } else {
            RelationshipType::list_of(parsed_config.relationship_types.clone())
                .into_iter()
                .collect()
        };

        let orientation = match parsed_config.direction.to_ascii_lowercase().as_str() { "incoming" => Orientation::Reverse, _ => Orientation::Natural };

        let selectors: HashMap<RelationshipType, String> = rel_types
            .iter()
            .filter_map(|t| parsed_config.weight_property.clone().map(|name| (t.clone(), name)))
            .collect();

        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, orientation)
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Failed to obtain graph view: {}", e)))?;

        // Execute Yen's algorithm
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("yens".to_string(), parsed_config.k),
            parsed_config.concurrency,
        );
        let termination_flag = TerminationFlag::running_true();

        let result = storage.compute_yens(
            &mut computation,
            Some(graph.as_ref()),
            0, // The graph view already has the requested orientation.
            &mut progress_tracker,
            &termination_flag,
        )?;

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::eval::algorithm::{AlgorithmSpec, ExecutionContext};
    use serde_json::json;

    fn node(value: u64) -> MappedNodeId {
        MappedNodeId::new(value)
    }

    fn relationship(value: u64) -> RelationshipIndex {
        RelationshipIndex::new(value)
    }

    #[test]
    fn test_yens_result() {
        let result = YensResult {
            paths: vec![YensPathResult {
                index: 0,
                source_node: node(0),
                target_node: node(3),
                node_ids: vec![node(0), node(1), node(3)],
                relationship_ids: vec![relationship(10), relationship(13)],
                costs: vec![0.0, 1.0, 2.0],
                total_cost: 2.0,
            }],
            path_count: 1,
            computation_time_ms: 5,
            spur_searches: 2,
            candidates_generated: 1,
        };

        assert_eq!(result.paths.len(), 1);
        assert_eq!(result.path_count, 1);
        assert_eq!(result.computation_time_ms, 5);
        assert_eq!(result.spur_searches, 2);
        assert_eq!(result.candidates_generated, 1);
    }

    #[test]
    fn test_yens_path_result() {
        let path = YensPathResult {
            index: 0,
            source_node: node(0),
            target_node: node(3),
            node_ids: vec![node(0), node(1), node(2), node(3)],
            relationship_ids: vec![relationship(10), relationship(11), relationship(12)],
            costs: vec![0.0, 1.0, 2.0, 3.0],
            total_cost: 3.0,
        };

        assert_eq!(path.index, 0);
        assert_eq!(path.source_node, node(0));
        assert_eq!(path.target_node, node(3));
        assert_eq!(path.node_ids.len(), 4);
        assert_eq!(path.total_cost, 3.0);
    }

    #[test]
    fn test_yens_config_default() {
        let config = YensConfig::default();
        assert_eq!(config.source_node, node(0));
        assert_eq!(config.target_node, node(1));
        assert_eq!(config.k, 1);
        assert_eq!(config.weight_property, None);
        assert!(config.relationship_types.is_empty());
        assert_eq!(config.direction, "outgoing");
        assert!(!config.track_relationships);
        assert_eq!(config.concurrency, 4);
    }

    #[test]
    fn test_yens_config_validation() {
        let mut config = YensConfig::default();
        assert!(config.validate().is_ok());

        config.concurrency = 0;
        assert!(config.validate().is_err());

        config.concurrency = 1;
        config.k = 0;
        assert!(config.validate().is_err());

        config.k = 3;
        config.target_node = config.source_node;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_yens_config_accepts_java_aliases() {
        let config: YensConfig = serde_json::from_value(json!({
            "sourceNode": 2,
            "targetNode": 7,
            "k": 4,
            "relationshipWeightProperty": "travelTime",
            "relationshipTypes": ["ROAD", "RAIL"],
            "direction": "incoming",
            "trackRelationships": true,
            "concurrency": 3
        }))
        .unwrap();

        assert_eq!(config.source_node, node(2));
        assert_eq!(config.target_node, node(7));
        assert_eq!(config.k, 4);
        assert_eq!(config.weight_property.as_deref(), Some("travelTime"));
        assert_eq!(config.relationship_types, vec!["ROAD", "RAIL"]);
        assert_eq!(config.direction, "incoming");
        assert!(config.track_relationships);
        assert_eq!(config.concurrency, 3);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_yens_result_builder_metadata() {
        let result = YensResult {
            paths: vec![YensPathResult {
                index: 0,
                source_node: node(0),
                target_node: node(3),
                node_ids: vec![node(0), node(1), node(3)],
                relationship_ids: vec![relationship(10), relationship(13)],
                costs: vec![0.0, 1.0, 2.0],
                total_cost: 2.0,
            }],
            path_count: 1,
            computation_time_ms: 12,
            spur_searches: 3,
            candidates_generated: 2,
        };

        let pathfinding_result =
            YensResultBuilder::result(result, Duration::from_millis(5), 4, true).unwrap();

        assert_eq!(pathfinding_result.paths.len(), 1);
        assert_eq!(
            pathfinding_result
                .metadata
                .additional
                .get("computation_time_ms"),
            Some(&"12".to_string())
        );
        assert_eq!(
            pathfinding_result.metadata.additional.get("k"),
            Some(&"4".to_string())
        );
        assert_eq!(
            pathfinding_result
                .metadata
                .additional
                .get("track_relationships"),
            Some(&"true".to_string())
        );
        assert_eq!(
            pathfinding_result.metadata.additional.get("spur_searches"),
            Some(&"3".to_string())
        );
        assert_eq!(
            pathfinding_result
                .metadata
                .additional
                .get("candidates_generated"),
            Some(&"2".to_string())
        );
    }

    #[test]
    fn test_yens_algorithm_spec_contract() {
        let spec = YENSAlgorithmSpec::new("test_graph".to_string());
        assert_eq!(spec.name(), "yens");
        assert_eq!(spec.graph_name(), "test_graph");
    }

    #[test]
    fn test_yens_execution_modes() {
        let spec = YENSAlgorithmSpec::new("test_graph".to_string());
        // Test that the algorithm can be created
        assert_eq!(spec.graph_name(), "test_graph");
    }

    #[test]
    fn test_yens_config_validation_integration() {
        let spec = YENSAlgorithmSpec::new("test_graph".to_string());
        let valid_config = json!({
            "source_node": 0,
            "target_node": 3,
            "k": 5,
            "track_relationships": true,
            "concurrency": 4
        });

        let validation_config = spec.validation_config(&ExecutionContext::new("test_user"));
        // Note: graph-aware validation is deferred; config-level validation covers basics.
        assert!(validation_config
            .validate_before_load(&valid_config)
            .is_ok());
    }

    #[test]
    fn test_yens_focused_macro_integration() {
        let spec = YENSAlgorithmSpec::new("test_graph".to_string());
        assert_eq!(spec.name(), "yens");
        assert_eq!(spec.graph_name(), "test_graph");

        // Test that the algorithm can be created
        assert_eq!(spec.graph_name(), "test_graph");
    }
}
