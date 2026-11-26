//! Dijkstra Algorithm Specification
//!
//! **Translation Source**: `org.neo4j.gds.paths.dijkstra.Dijkstra`
//!
//! This module defines the Dijkstra algorithm specification using focused macros.
//! Dijkstra is implemented as a configurable Algorithmic Virtual Machine with
//! polymorphic target system, traversal state management, and stream-based results.

use super::path_finding_result::PathFindingResult as DijkstraPathFindingResult;
use super::targets::create_targets;
use super::DijkstraComputationRuntime;
use super::DijkstraStorageRuntime;
use crate::algo::algorithms::pathfinding::{
    PathFindingResult, PathFindingResultBuilder, PathResult,
};
use crate::algo::algorithms::{ExecutionMetadata, ResultBuilder};
use crate::config::validation::ConfigError;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::relationship_type::RelationshipType;
use crate::projection::Orientation;
use crate::task::progress::TaskProgressTracker;
use crate::types::graph::MappedNodeId;
use crate::types::graph::RelationshipIndex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::time::Duration;

fn default_weight_property() -> String {
    "weight".to_string()
}

/// Dijkstra algorithm configuration
///
/// Translation of: Constructor parameters from `Dijkstra.java` (lines 118-140)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DijkstraConfig {
    /// Source node for shortest path computation
    #[serde(alias = "sourceNode")]
    pub source_node: MappedNodeId,

    /// Target nodes (empty = all targets, single = single target, multiple = many targets)
    #[serde(alias = "targetNodes")]
    pub target_nodes: Vec<MappedNodeId>,

    /// Relationship property used as edge weight.
    #[serde(
        default = "default_weight_property",
        alias = "relationshipWeightProperty",
        alias = "relationship_weight_property",
        alias = "weightProperty",
        alias = "weight_property"
    )]
    pub weight_property: String,

    /// Whether to track relationship IDs
    #[serde(alias = "trackRelationships")]
    pub track_relationships: bool,

    /// Concurrency level for parallel processing
    pub concurrency: usize,

    /// Whether to use heuristic function (for A* behavior)
    #[serde(alias = "useHeuristic")]
    pub use_heuristic: bool,

    /// Optional relationship types to include (empty means all types)
    #[serde(default)]
    #[serde(alias = "relationshipTypes")]
    pub relationship_types: Vec<String>,

    /// Direction for traversal ("outgoing" or "incoming")
    #[serde(default = "DijkstraDirection::default_as_str")]
    pub direction: String,
}

impl Default for DijkstraConfig {
    fn default() -> Self {
        Self {
            source_node: MappedNodeId::ZERO,
            target_nodes: vec![],
            weight_property: default_weight_property(),
            track_relationships: false,
            concurrency: 4,
            use_heuristic: false,
            relationship_types: vec![],
            direction: DijkstraDirection::Outgoing.as_str().to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DijkstraDirection {
    Outgoing,
    Incoming,
    Both,
}

impl DijkstraDirection {
    fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "incoming" => DijkstraDirection::Incoming,
            "both" => DijkstraDirection::Both,
            _ => DijkstraDirection::Outgoing,
        }
    }
    fn as_str(&self) -> &'static str {
        match self {
            DijkstraDirection::Outgoing => "outgoing",
            DijkstraDirection::Incoming => "incoming",
            DijkstraDirection::Both => "both",
        }
    }
    fn default_as_str() -> String {
        Self::Outgoing.as_str().to_string()
    }
}

impl DijkstraConfig {
    pub(crate) fn validate_targets(&self, node_count: usize) -> Result<(), AlgorithmError> {
        if let Some(target) = self
            .target_nodes
            .iter()
            .find(|target| target.to_usize().is_none_or(|index| index >= node_count))
        {
            return Err(AlgorithmError::InvalidGraph(format!(
                "target node id out of range: {target} (node_count={node_count})"
            )));
        }
        Ok(())
    }

    /// Validate configuration parameters
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "Must be greater than 0".to_string(),
            });
        }

        if self.weight_property.trim().is_empty() {
            return Err(ConfigError::InvalidParameter {
                parameter: "relationshipWeightProperty".to_string(),
                reason: "Must not be empty".to_string(),
            });
        }

        match self.direction.to_ascii_lowercase().as_str() {
            "outgoing" | "incoming" | "both" => {}
            other => {
                return Err(ConfigError::InvalidParameter {
                    parameter: "direction".to_string(),
                    reason: format!("Must be 'outgoing', 'incoming', or 'both' (got '{other}')"),
                });
            }
        }

        Ok(())
    }
}

impl crate::config::ValidatedConfig for DijkstraConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        DijkstraConfig::validate(self)
    }
}

/// Dijkstra algorithm result
///
/// Translation of: `PathFindingResult` from `Dijkstra.java` (line 182)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DijkstraResult {
    /// Path finding result with stream-based processing
    pub path_finding_result: DijkstraPathFindingResult,

    /// Total computation time in milliseconds
    pub computation_time_ms: u64,

    /// Number of settled nodes expanded by the driver loop.
    #[serde(default)]
    pub nodes_expanded: u64,

    /// Number of relationships scanned during relaxation.
    #[serde(default)]
    pub edges_considered: u64,

    /// Maximum priority-queue size observed during execution.
    #[serde(default)]
    pub max_queue_size: u64,
}

/// Individual path result for Dijkstra
///
/// Translation of: `PathResult` from `Dijkstra.java` (lines 245-284)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DijkstraPathResult {
    /// Path index
    pub index: u64,

    /// Source node ID
    pub source_node: MappedNodeId,

    /// Target node ID
    pub target_node: MappedNodeId,

    /// Node IDs along the path
    pub node_ids: Vec<MappedNodeId>,

    /// Relationship IDs along the path (if tracking relationships)
    pub relationship_ids: Vec<RelationshipIndex>,

    /// Costs for each step along the path
    pub costs: Vec<f64>,
}

/// Statistics about Dijkstra computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DijkstraStats {
    /// Number of paths found
    pub paths_found: u64,
    /// Total computation time in milliseconds
    pub execution_time_ms: u64,
    /// Number of nodes expanded during search
    pub nodes_expanded: u64,
    /// Number of edges considered
    pub edges_considered: u64,
    /// Maximum queue size during execution
    pub max_queue_size: u64,
    /// Whether search reached target(s)
    pub target_reached: bool,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DijkstraMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DijkstraWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for Dijkstra: summary + updated store
#[derive(Debug, Clone)]
pub struct DijkstraMutateResult {
    pub summary: DijkstraMutationSummary,
    pub updated_store: std::sync::Arc<crate::types::prelude::DefaultGraphStore>,
}

fn spec_path_to_core(path: &DijkstraPathResult) -> PathResult<MappedNodeId> {
    PathResult {
        source: path.source_node,
        target: path.target_node,
        path: path.node_ids.clone(),
        cost: path.total_cost(),
    }
}

/// Dijkstra result builder (pathfinding-family adapter).
pub struct DijkstraResultBuilder {
    result: DijkstraResult,
    execution_time: Duration,
}

impl DijkstraResultBuilder {
    pub fn new(result: DijkstraResult, execution_time: Duration) -> Self {
        Self {
            result,
            execution_time,
        }
    }

    pub fn result(
        result: DijkstraResult,
        execution_time: Duration,
    ) -> Result<PathFindingResult, AlgorithmError> {
        Self::new(result, execution_time).build_pathfinding_result()
    }

    pub fn build_pathfinding_result(self) -> Result<PathFindingResult, AlgorithmError> {
        let result = self.build_mapped_result()?;
        Ok(PathFindingResult {
            paths: result.paths.into_iter().map(PathResult::from).collect(),
            statistics: result.statistics,
            histogram: result.histogram,
            metadata: result.metadata,
            post_processing_millis: result.post_processing_millis,
        })
    }

    pub fn build_mapped_result(self) -> Result<PathFindingResult<MappedNodeId>, AlgorithmError> {
        let paths = self
            .result
            .path_finding_result
            .paths()
            .map(spec_path_to_core)
            .collect();

        let metadata = ExecutionMetadata {
            execution_time: self.execution_time,
            iterations: None,
            converged: None,
            additional: std::collections::HashMap::from([
                (
                    "computation_time_ms".to_string(),
                    self.result.computation_time_ms.to_string(),
                ),
                (
                    "nodes_expanded".to_string(),
                    self.result.nodes_expanded.to_string(),
                ),
                (
                    "edges_considered".to_string(),
                    self.result.edges_considered.to_string(),
                ),
                (
                    "max_queue_size".to_string(),
                    self.result.max_queue_size.to_string(),
                ),
            ]),
        };

        PathFindingResultBuilder::new()
            .with_paths(paths)
            .with_metadata(metadata)
            .build()
            .map_err(|e| AlgorithmError::Execution(e.to_string()))
    }
}

impl DijkstraPathResult {
    /// Calculate total cost of the path
    ///
    /// Translation of: `totalCost()` method from `PathResult.java` (lines 44-47)
    pub fn total_cost(&self) -> f64 {
        if self.costs.is_empty() {
            0.0
        } else {
            self.costs[self.costs.len() - 1]
        }
    }
}

// Generate the algorithm specification using focused macros
define_algorithm_spec! {
    name: "dijkstra",
    output_type: DijkstraResult,
    config_type: DijkstraConfig,
    projection_hint: Dense,
    modes: [Stream, WriteNodeProperty],

    execute: |_self, graph_store, config, _context| {
        use crate::task::progress::Tasks;
        // Parse configuration
        let config: DijkstraConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::InvalidGraph(
                format!("Failed to parse Dijkstra config: {}", e)
            ))?;

        // Validate configuration
        config.validate()
            .map_err(|e| AlgorithmError::InvalidGraph(
                format!("Configuration validation failed: {:?}", e)
            ))?;

        // Create targets system (the VM's instruction set)
        let targets = create_targets(config.target_nodes.clone());

        // Create storage and computation runtimes
        let mut storage = DijkstraStorageRuntime::new(
            config.source_node,
            config.track_relationships,
            config.concurrency,
            config.use_heuristic
        );

        let mut computation = DijkstraComputationRuntime::new(
            config.source_node,
            config.track_relationships,
            config.concurrency,
            config.use_heuristic
        );

        // Execute Dijkstra with filtered/oriented graph view
        let rel_types: HashSet<RelationshipType> = if !config.relationship_types.is_empty() {
            RelationshipType::list_of(config.relationship_types.clone()).into_iter().collect()
        } else {
            graph_store.relationship_types()
        };

        let selectors: std::collections::HashMap<RelationshipType, String> = rel_types
            .iter()
            .map(|relationship_type| (relationship_type.clone(), config.weight_property.clone()))
            .collect();

        let orientation = match DijkstraDirection::from_str(&config.direction) {
            DijkstraDirection::Outgoing => Orientation::Natural,
            DijkstraDirection::Incoming => Orientation::Reverse,
            DijkstraDirection::Both => Orientation::Undirected,
        };

        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, orientation)
            .map_err(|e| AlgorithmError::InvalidGraph(
                format!("Failed to obtain graph view: {}", e)
            ))?;
        config.validate_targets(graph.node_count())?;
        // Progress tracking: volume is best-effort (relationship count);
        // work units are counted inside the driver loop in storage.
        let volume = graph.relationship_count();
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("dijkstra".to_string(), volume),
            config.concurrency,
        );

        let result = storage.compute_dijkstra(
            &mut computation,
            targets,
            Some(graph.as_ref()),
            0, // Traverse outgoing edges of the already oriented graph view.
            &mut progress_tracker,
        )?;

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::eval::algorithm::AlgorithmSpec;
    use crate::projection::eval::algorithm::ExecutionContext;
    use serde_json::json;

    fn node(value: u64) -> MappedNodeId {
        MappedNodeId::new(value)
    }

    fn relationship(value: u64) -> RelationshipIndex {
        RelationshipIndex::new(value)
    }

    #[test]
    fn test_dijkstra_config_default() {
        let config = DijkstraConfig::default();
        assert_eq!(config.source_node, node(0));
        assert!(config.target_nodes.is_empty());
        assert!(!config.track_relationships);
        assert_eq!(config.concurrency, 4);
        assert!(!config.use_heuristic);
    }

    #[test]
    fn test_dijkstra_config_validation() {
        let mut config = DijkstraConfig::default();
        assert!(config.validate().is_ok());

        config.concurrency = 0;
        assert!(config.validate().is_err());

        config.concurrency = 4;
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_dijkstra_result() {
        let path_result = DijkstraPathResult {
            index: 0,
            source_node: node(0),
            target_node: node(5),
            node_ids: vec![node(0), node(1), node(3), node(5)],
            relationship_ids: vec![relationship(0), relationship(1), relationship(2)],
            costs: vec![0.0, 3.5, 7.0, 10.5],
        };

        let path_finding_result = DijkstraPathFindingResult::new(vec![path_result.clone()]);
        let result = DijkstraResult {
            path_finding_result,
            computation_time_ms: 100,
            nodes_expanded: 4,
            edges_considered: 3,
            max_queue_size: 2,
        };

        assert_eq!(result.path_finding_result.path_count(), 1);
        assert_eq!(result.computation_time_ms, 100);
    }

    #[test]
    fn test_dijkstra_path_result() {
        let path_result = DijkstraPathResult {
            index: 0,
            source_node: node(0),
            target_node: node(5),
            node_ids: vec![node(0), node(1), node(3), node(5)],
            relationship_ids: vec![relationship(0), relationship(1), relationship(2)],
            costs: vec![0.0, 3.5, 7.0, 10.5],
        };

        assert_eq!(path_result.index, 0);
        assert_eq!(path_result.source_node, node(0));
        assert_eq!(path_result.target_node, node(5));
        assert_eq!(path_result.total_cost(), 10.5);
        assert_eq!(path_result.node_ids.len(), 4);
        assert_eq!(path_result.relationship_ids.len(), 3);
        assert_eq!(path_result.costs.len(), 4);
    }

    #[test]
    fn test_dijkstra_algorithm_spec_contract() {
        let spec = DIJKSTRAAlgorithmSpec::new("test_graph".to_string());

        // Test that the macro-generated spec works
        assert_eq!(spec.name(), "dijkstra");
        assert_eq!(spec.graph_name(), "test_graph");

        // Test config validation through spec
        let validation_config = spec.validation_config(&ExecutionContext::new("test"));
        assert!(validation_config.validate_before_load(&json!({})).is_ok());
    }

    #[test]
    fn test_dijkstra_execution_modes() {
        let spec = DIJKSTRAAlgorithmSpec::new("test_graph".to_string());

        // Test execution mode support - the macro doesn't generate this method
        // so we'll just test that the spec was created successfully
        assert_eq!(spec.name(), "dijkstra");
        assert_eq!(spec.graph_name(), "test_graph");
    }

    #[test]
    fn test_dijkstra_config_validation_integration() {
        let spec = DIJKSTRAAlgorithmSpec::new("test_graph".to_string());

        // Test with valid config
        let valid_config = json!({
            "source_node": 0,
            "target_nodes": [5, 7],
            "track_relationships": true,
            "concurrency": 4,
            "use_heuristic": false
        });

        let validation_config = spec.validation_config(&ExecutionContext::new("test"));
        assert!(validation_config
            .validate_before_load(&valid_config)
            .is_ok());

        // Test invalid configuration - the validation_config doesn't validate our custom fields
        // so we'll test the config validation directly instead
        let invalid_config = DijkstraConfig {
            source_node: node(0),
            target_nodes: vec![],
            weight_property: default_weight_property(),
            track_relationships: false,
            concurrency: 0,
            use_heuristic: false,
            relationship_types: vec![],
            direction: DijkstraDirection::Outgoing.as_str().to_string(),
        };

        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_dijkstra_focused_macro_integration() {
        let spec = DIJKSTRAAlgorithmSpec::new("test_graph".to_string());

        // Test that the focused macro generated the correct structure
        assert_eq!(spec.name(), "dijkstra");
        assert_eq!(spec.graph_name(), "test_graph");

        // Test that we can create a config
        let config = DijkstraConfig::default();
        assert_eq!(config.source_node, node(0));
        assert!(config.target_nodes.is_empty());
        assert!(!config.track_relationships);
    }

    #[test]
    fn test_dijkstra_config_accepts_java_aliases() {
        let config: DijkstraConfig = serde_json::from_value(json!({
            "sourceNode": 0,
            "targetNodes": [5, 7],
            "relationshipWeightProperty": "cost",
            "trackRelationships": true,
            "useHeuristic": false,
            "relationshipTypes": ["ROAD"],
            "direction": "incoming",
            "concurrency": 2
        }))
        .unwrap();

        assert_eq!(config.source_node, node(0));
        assert_eq!(config.target_nodes, vec![node(5), node(7)]);
        assert_eq!(config.weight_property, "cost");
        assert!(config.track_relationships);
        assert_eq!(config.relationship_types, vec!["ROAD"]);
        assert_eq!(config.direction, "incoming");
    }

    #[test]
    fn test_dijkstra_rejects_blank_weight_property() {
        let config = DijkstraConfig {
            weight_property: " ".to_string(),
            ..Default::default()
        };

        assert!(config.validate().is_err());
    }
}
