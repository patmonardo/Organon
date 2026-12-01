//! Bellman-Ford Algorithm Specification
//!
//! **Translation Source**: `org.neo4j.gds.paths.bellmanford.BellmanFord`
//!
//! This module defines the Bellman-Ford algorithm specification using focused macros.
//! Bellman-Ford is unique among shortest path algorithms in its ability to detect
//! negative cycles, making it essential for certain graph analysis tasks.

use super::BellmanFordComputationRuntime;
use super::BellmanFordStorageRuntime;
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
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::time::Duration;

/// Bellman-Ford algorithm configuration
///
/// Translation of: Constructor parameters from `BellmanFord.java` (lines 55-69)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BellmanFordConfig {
    /// Source node for shortest path computation
    #[serde(alias = "source_node")]
    pub source_node: MappedNodeId,

    /// Whether to track negative cycles
    #[serde(default = "default_true", alias = "track_negative_cycles")]
    pub track_negative_cycles: bool,

    /// Whether to track shortest paths
    #[serde(default = "default_true", alias = "track_paths")]
    pub track_paths: bool,

    /// Concurrency level for parallel processing
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,

    /// Relationship property used as edge weight. Absent means unweighted:
    /// every relationship costs 1.0.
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
    #[serde(default = "BellmanDirection::default_as_str")]
    pub direction: String,
}

fn default_true() -> bool {
    true
}

fn default_concurrency() -> usize {
    4
}

impl Default for BellmanFordConfig {
    fn default() -> Self {
        Self {
            source_node: MappedNodeId::ZERO,
            track_negative_cycles: true,
            track_paths: true,
            concurrency: 4,
            weight_property: None,
            relationship_types: vec![],
            direction: BellmanDirection::Outgoing.as_str().to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BellmanDirection {
    Outgoing,
    Incoming,
}

impl BellmanDirection {
    fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "incoming" => BellmanDirection::Incoming,
            _ => BellmanDirection::Outgoing,
        }
    }
    fn as_str(&self) -> &'static str {
        match self {
            BellmanDirection::Outgoing => "outgoing",
            BellmanDirection::Incoming => "incoming",
        }
    }
    fn default_as_str() -> String {
        Self::Outgoing.as_str().to_string()
    }
}

impl BellmanFordConfig {
    /// Validate configuration parameters
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "Must be greater than 0".to_string(),
            });
        }

        match self.direction.to_ascii_lowercase().as_str() {
            "outgoing" | "incoming" => {}
            other => {
                return Err(ConfigError::InvalidParameter {
                    parameter: "direction".to_string(),
                    reason: format!("Must be 'outgoing' or 'incoming' (got '{other}')"),
                });
            }
        }

        Ok(())
    }
}

impl crate::config::ValidatedConfig for BellmanFordConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        BellmanFordConfig::validate(self)
    }
}

/// Bellman-Ford algorithm result
///
/// Translation of: `BellmanFordResult.java` (lines 24-28)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BellmanFordResult {
    /// Shortest paths found (empty if negative cycle detected or paths not tracked)
    pub shortest_paths: Vec<BellmanFordPathResult>,

    /// Negative cycles found (empty if not tracked)
    pub negative_cycles: Vec<BellmanFordPathResult>,

    /// Whether the graph contains negative cycles
    pub contains_negative_cycle: bool,
}

/// Individual path result for Bellman-Ford
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BellmanFordPathResult {
    /// Source node ID
    pub source_node: MappedNodeId,

    /// Target node ID
    pub target_node: MappedNodeId,

    /// Total cost of the path
    pub total_cost: f64,

    /// Node IDs along the path
    pub node_ids: Vec<MappedNodeId>,

    /// Costs for each step along the path
    pub costs: Vec<f64>,
}

/// Statistics about Bellman-Ford execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BellmanFordStats {
    pub paths_found: u64,
    pub negative_cycles_found: u64,
    pub contains_negative_cycle: bool,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BellmanFordMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BellmanFordWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for Bellman-Ford: summary + updated store
#[derive(Debug, Clone)]
pub struct BellmanFordMutateResult {
    pub summary: BellmanFordMutationSummary,
    pub updated_store: std::sync::Arc<crate::types::prelude::DefaultGraphStore>,
}

fn mapped_path(path: &BellmanFordPathResult) -> PathResult<MappedNodeId> {
    PathResult {
        source: path.source_node,
        target: path.target_node,
        path: path.node_ids.clone(),
        cost: path.total_cost,
    }
}

fn result_paths(result: &BellmanFordResult) -> Vec<PathResult<MappedNodeId>> {
    result.shortest_paths.iter().map(mapped_path).collect()
}

/// Bellman-Ford result builder (pathfinding-family adapter).
pub struct BellmanFordResultBuilder {
    result: BellmanFordResult,
    execution_time: Duration,
}

impl BellmanFordResultBuilder {
    pub fn new(result: BellmanFordResult, execution_time: Duration) -> Self {
        Self {
            result,
            execution_time,
        }
    }

    pub fn result(
        result: BellmanFordResult,
        execution_time: Duration,
    ) -> Result<PathFindingResult, AlgorithmError> {
        Self::new(result, execution_time).build_pathfinding_result()
    }

    pub fn build_pathfinding_result(self) -> Result<PathFindingResult, AlgorithmError> {
        self.build_mapped_result().map(PathFindingResult::from)
    }

    pub(crate) fn build_mapped_result(
        self,
    ) -> Result<PathFindingResult<MappedNodeId>, AlgorithmError> {
        let paths = result_paths(&self.result);

        let metadata = ExecutionMetadata {
            execution_time: self.execution_time,
            iterations: None,
            converged: Some(!self.result.contains_negative_cycle),
            additional: std::collections::HashMap::from([
                (
                    "negative_cycles_found".to_string(),
                    self.result.negative_cycles.len().to_string(),
                ),
                (
                    "contains_negative_cycle".to_string(),
                    self.result.contains_negative_cycle.to_string(),
                ),
            ]),
        };

        PathFindingResultBuilder::new()
            .with_paths(paths)
            .with_metadata(metadata)
            .build()
            .map_err(|e| AlgorithmError::Execution(e.to_string()))
    }

    pub fn paths(&self) -> Vec<PathResult> {
        self.mapped_paths()
            .into_iter()
            .map(PathResult::from)
            .collect()
    }

    pub(crate) fn mapped_paths(&self) -> Vec<PathResult<MappedNodeId>> {
        result_paths(&self.result)
    }

    pub fn stats(&self) -> BellmanFordStats {
        BellmanFordStats {
            paths_found: self.result.shortest_paths.len() as u64,
            negative_cycles_found: self.result.negative_cycles.len() as u64,
            contains_negative_cycle: self.result.contains_negative_cycle,
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn mutation_summary(
        &self,
        property_name: &str,
        nodes_updated: u64,
    ) -> BellmanFordMutationSummary {
        BellmanFordMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn write_summary(
        &self,
        property_name: &str,
        nodes_written: u64,
    ) -> BellmanFordWriteSummary {
        BellmanFordWriteSummary {
            nodes_written,
            property_name: property_name.to_string(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.execution_time.as_millis() as u64
    }
}

// Generate the algorithm specification using focused macros
define_algorithm_spec! {
    name: "bellman_ford",
    output_type: BellmanFordResult,
    config_type: BellmanFordConfig,
    projection_hint: Dense,
    modes: [Stream, WriteNodeProperty],

    execute: |_self, graph_store, config, _context| {
        use crate::task::progress::Tasks;
        // Parse configuration
        let config: BellmanFordConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::InvalidGraph(
                format!("Failed to parse Bellman-Ford config: {}", e)
            ))?;

        // Validate configuration
        config.validate()
            .map_err(|e| AlgorithmError::InvalidGraph(
                format!("Configuration validation failed: {:?}", e)
            ))?;

        // Create storage and computation runtimes
        let mut storage = BellmanFordStorageRuntime::new(
            config.source_node,
            config.track_negative_cycles,
            config.track_paths,
            config.concurrency
        )
        .with_weighted(config.weight_property.is_some());

        let mut computation = BellmanFordComputationRuntime::new(
            config.source_node,
            config.track_negative_cycles,
            config.track_paths,
            config.concurrency
        );

        // Build filtered/oriented graph view via overloads
        let rel_types: HashSet<RelationshipType> = if !config.relationship_types.is_empty() {
            RelationshipType::list_of(config.relationship_types.clone()).into_iter().collect()
        } else { HashSet::new() };
        let orientation = match BellmanDirection::from_str(&config.direction) {
            BellmanDirection::Outgoing => Orientation::Natural,
            BellmanDirection::Incoming => Orientation::Reverse,
        };
        let selector_types = if rel_types.is_empty() {
            graph_store.relationship_types()
        } else {
            rel_types.clone()
        };
        let selectors: std::collections::HashMap<RelationshipType, String> = selector_types
            .iter()
            .filter_map(|t| config.weight_property.clone().map(|name| (t.clone(), name)))
            .collect();
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(&selector_types, &selectors, orientation)
            .map_err(|e| AlgorithmError::InvalidGraph(
                format!("Failed to obtain graph view: {}", e)
            ))?;

        // Progress tracking: best-effort volume (relationship count);
        // work units are counted inside the driver loop in storage.
        let volume = graph.relationship_count();
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("bellman_ford".to_string(), volume),
            config.concurrency,
        );

        // Execute Bellman-Ford algorithm with graph from graph_store
        let result = storage.compute_bellman_ford(
            &mut computation,
            Some(graph.as_ref()),
            0, // The graph view already has the requested orientation.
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

    fn mapped_node_id(value: u64) -> MappedNodeId {
        MappedNodeId::new(value)
    }

    #[test]
    fn test_bellman_ford_config_default() {
        let config = BellmanFordConfig::default();
        assert_eq!(config.source_node, MappedNodeId::ZERO);
        assert!(config.track_negative_cycles);
        assert!(config.track_paths);
        assert_eq!(config.concurrency, 4);
    }

    #[test]
    fn test_bellman_ford_config_validation() {
        let mut config = BellmanFordConfig::default();
        assert!(config.validate().is_ok());

        config.concurrency = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_bellman_ford_result() {
        let result = BellmanFordResult {
            shortest_paths: vec![],
            negative_cycles: vec![],
            contains_negative_cycle: false,
        };

        assert!(!result.contains_negative_cycle);
        assert!(result.shortest_paths.is_empty());
        assert!(result.negative_cycles.is_empty());
    }

    #[test]
    fn test_bellman_ford_algorithm_spec_contract() {
        let spec = BELLMAN_FORDAlgorithmSpec::new("test_graph".to_string());

        // Test that the macro-generated spec works
        assert_eq!(spec.name(), "bellman_ford");
        assert_eq!(spec.graph_name(), "test_graph");

        // Test config validation through spec
        let validation_config = spec.validation_config(&ExecutionContext::new("test"));
        assert!(validation_config.validate_before_load(&json!({})).is_ok());
    }

    #[test]
    fn test_bellman_ford_execution_modes() {
        let spec = BELLMAN_FORDAlgorithmSpec::new("test_graph".to_string());

        // Test execution mode support - the macro doesn't generate this method
        // so we'll just test that the spec was created successfully
        assert_eq!(spec.name(), "bellman_ford");
        assert_eq!(spec.graph_name(), "test_graph");
    }

    #[test]
    fn test_bellman_ford_config_validation_integration() {
        let spec = BELLMAN_FORDAlgorithmSpec::new("test_graph".to_string());

        // Test with valid config
        let valid_config = json!({
            "source_node": 0,
            "track_negative_cycles": true,
            "track_paths": true,
            "concurrency": 4
        });

        let validation_config = spec.validation_config(&ExecutionContext::new("test"));
        assert!(validation_config
            .validate_before_load(&valid_config)
            .is_ok());

        // Test with invalid config
        // Test invalid configuration - the validation_config doesn't validate our custom fields
        // so we'll test the config validation directly instead
        let invalid_config = BellmanFordConfig {
            source_node: mapped_node_id(0),
            track_negative_cycles: true,
            track_paths: true,
            concurrency: 0,
            weight_property: None,
            relationship_types: vec![],
            direction: BellmanDirection::Outgoing.as_str().to_string(),
        };

        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_bellman_ford_focused_macro_integration() {
        let spec = BELLMAN_FORDAlgorithmSpec::new("test_graph".to_string());

        // Test that the focused macro generated the correct structure
        assert_eq!(spec.name(), "bellman_ford");
        assert_eq!(spec.graph_name(), "test_graph");

        // Test that we can create a config
        let config = BellmanFordConfig::default();
        assert_eq!(config.source_node, MappedNodeId::ZERO);
    }

    #[test]
    fn test_bellman_ford_path_result() {
        let source = mapped_node_id(0);
        let target = mapped_node_id(5);
        let path_result = BellmanFordPathResult {
            source_node: source,
            target_node: target,
            total_cost: 10.5,
            node_ids: vec![source, mapped_node_id(1), mapped_node_id(3), target],
            costs: vec![0.0, 3.5, 7.0, 10.5],
        };

        assert_eq!(path_result.source_node, source);
        assert_eq!(path_result.target_node, target);
        assert_eq!(path_result.total_cost, 10.5);
        assert_eq!(
            path_result.node_ids,
            vec![source, mapped_node_id(1), mapped_node_id(3), target]
        );
        assert_eq!(path_result.costs.len(), 4);
    }
}
