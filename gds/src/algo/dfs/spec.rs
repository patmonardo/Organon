//! **DFS Algorithm Specification**
//!
//! **Translation Source**: `org.neo4j.gds.traversal.DFS`
//!
//! This module defines the DFS algorithm specification, configuration, and result types.

use super::DfsComputationRuntime;
use super::DfsStorageRuntime;
use crate::algo::algorithms::pathfinding::{
    PathFindingResult, PathFindingResultBuilder, PathResult,
};
use crate::algo::algorithms::{ExecutionMetadata, ResultBuilder};
use crate::config::validation::ConfigError;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::progress::TaskProgressTracker;
use crate::task::progress::Tasks;
use crate::types::graph::MappedNodeId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// DFS algorithm configuration
///
/// Translation of: `DFSConfig.java` (lines 32-75)
/// This defines the parameters for DFS traversal
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DfsConfig {
    /// Source node for DFS traversal
    #[serde(default, alias = "source_node")]
    pub source_node: MappedNodeId,
    /// Target nodes to find (empty means find all reachable)
    #[serde(default, alias = "target_nodes")]
    pub target_nodes: Vec<MappedNodeId>,
    /// Maximum depth to traverse (None means unlimited)
    #[serde(default, alias = "max_depth")]
    pub max_depth: Option<u32>,
    /// Whether to track paths during traversal
    #[serde(default, alias = "track_paths")]
    pub track_paths: bool,
    /// Concurrency level for parallel processing
    #[serde(default = "DfsConfig::default_concurrency")]
    pub concurrency: usize,
}

impl Default for DfsConfig {
    fn default() -> Self {
        Self {
            source_node: MappedNodeId::ZERO,
            target_nodes: Vec::new(),
            max_depth: None,
            track_paths: false,
            concurrency: Self::default_concurrency(),
        }
    }
}

impl DfsConfig {
    fn default_concurrency() -> usize {
        1
    }

    /// Validate configuration parameters
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::FieldValidation {
                field: "concurrency".to_string(),
                message: "must be > 0".to_string(),
            });
        }

        if let Some(depth) = self.max_depth {
            if depth == 0 {
                return Err(ConfigError::FieldValidation {
                    field: "max_depth".to_string(),
                    message: "must be > 0 or None".to_string(),
                });
            }
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for DfsConfig {
    fn validate(&self) -> Result<(), crate::config::validation::ConfigError> {
        self.validate().map_err(
            |e| crate::config::validation::ConfigError::InvalidParameter {
                parameter: "DfsConfig".to_string(),
                reason: e.to_string(),
            },
        )
    }
}

/// DFS algorithm result
///
/// Translation of: `DFSResult.java` (lines 76-120)
/// This contains the results of DFS traversal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DfsResult {
    /// Visited nodes in traversal order
    pub visited_nodes: Vec<MappedNodeId>,
    /// Aggregated traversal depth for each visited node, aligned with visited_nodes.
    #[serde(default)]
    pub visited_depths: Vec<f64>,
    /// Computation time in milliseconds
    pub computation_time_ms: u64,
}

/// Individual path result from DFS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DfsPathResult {
    /// Source node
    pub source_node: MappedNodeId,
    /// Target node
    pub target_node: MappedNodeId,
    /// Path as sequence of node IDs
    pub node_ids: Vec<MappedNodeId>,
    /// Path length (number of edges)
    pub path_length: u32,
}

/// Statistics about DFS computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DfsStats {
    /// Number of nodes visited during traversal
    pub nodes_visited: u64,
    /// Maximum depth reached during traversal
    pub max_depth_reached: u64,
    /// Total computation time in milliseconds
    pub execution_time_ms: u64,
    /// Number of target nodes found (if any specified)
    pub targets_found: u64,
    /// Whether all targets were reached
    pub all_targets_reached: bool,
    /// Number of backtracking operations performed
    pub backtrack_operations: u64,
    /// Average branch depth before backtracking
    pub avg_branch_depth: f64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DfsMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DfsWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for DFS: summary + updated store
#[derive(Debug, Clone)]
pub struct DfsMutateResult {
    pub summary: DfsMutationSummary,
    pub updated_store: std::sync::Arc<crate::types::prelude::DefaultGraphStore>,
}

fn mapped_path(source: MappedNodeId, target: MappedNodeId, depth: f64) -> PathResult<MappedNodeId> {
    PathResult {
        source,
        target,
        path: vec![target],
        cost: depth,
    }
}

/// DFS result builder (pathfinding-family adapter).
pub struct DfsResultBuilder {
    result: DfsResult,
    execution_time: Duration,
    source_node: MappedNodeId,
    target_nodes: Vec<MappedNodeId>,
}

impl DfsResultBuilder {
    pub fn new(
        result: DfsResult,
        execution_time: Duration,
        source_node: MappedNodeId,
        target_nodes: Vec<MappedNodeId>,
    ) -> Self {
        Self {
            result,
            execution_time,
            source_node,
            target_nodes,
        }
    }

    pub fn result(
        result: DfsResult,
        execution_time: Duration,
        source_node: MappedNodeId,
        target_nodes: Vec<MappedNodeId>,
    ) -> Result<PathFindingResult, AlgorithmError> {
        Self::new(result, execution_time, source_node, target_nodes).build_pathfinding_result()
    }

    pub fn build_pathfinding_result(self) -> Result<PathFindingResult, AlgorithmError> {
        self.build_mapped_result().map(PathFindingResult::from)
    }

    pub(crate) fn build_mapped_result(
        self,
    ) -> Result<PathFindingResult<MappedNodeId>, AlgorithmError> {
        let paths = self
            .result
            .visited_nodes
            .iter()
            .copied()
            .enumerate()
            .map(|(index, node_id)| {
                let depth = self
                    .result
                    .visited_depths
                    .get(index)
                    .copied()
                    .unwrap_or(index as f64);
                mapped_path(self.source_node, node_id, depth)
            })
            .collect();

        let mut additional = HashMap::new();
        additional.insert(
            "computation_time_ms".to_string(),
            self.result.computation_time_ms.to_string(),
        );
        additional.insert("targets".to_string(), self.target_nodes.len().to_string());
        let max_depth_reached = self
            .result
            .visited_depths
            .iter()
            .copied()
            .fold(0.0_f64, f64::max)
            .floor() as u64;
        additional.insert(
            "max_depth_reached".to_string(),
            max_depth_reached.to_string(),
        );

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
    name: "dfs",
    output_type: DfsResult,
    config_type: DfsConfig,
    projection_hint: Dense,
    modes: [Stream, WriteNodeProperty],
    execute: |_self, graph_store, config_input, _context| {
        // Parse and validate configuration
        let parsed_config: DfsConfig = serde_json::from_value(config_input.clone())
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Failed to parse config: {}", e)))?;

        parsed_config.validate()
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Config validation failed: {}", e)))?;

        // Create storage and computation runtimes
        let storage = DfsStorageRuntime::new(
            parsed_config.source_node,
            parsed_config.target_nodes.clone(),
            parsed_config.max_depth,
            parsed_config.track_paths,
            parsed_config.concurrency,
        );

        // Execute DFS algorithm with a filtered/oriented view (defaults: all types, NATURAL)
        let rel_types: std::collections::HashSet<RelationshipType> = std::collections::HashSet::new();
        let graph_view = graph_store
            .get_graph_with_types_and_orientation(&rel_types, Orientation::Natural)
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Failed to obtain graph view: {}", e)))?;

        let node_count = usize::try_from(graph_view.node_count()).map_err(|_| {
            AlgorithmError::InvalidGraph(format!(
                "node count exceeds physical index capacity: {}",
                graph_view.node_count()
            ))
        })?;

        let mut computation = DfsComputationRuntime::new(
            parsed_config.source_node,
            parsed_config.track_paths,
            parsed_config.concurrency,
            node_count,
        );

        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf("DFS".to_string()),
            parsed_config.concurrency,
        );

        let result =
            storage.compute_dfs(&mut computation, Some(graph_view.as_ref()), &mut progress_tracker)?;

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::eval::algorithm::{AlgorithmSpec, ExecutionContext};
    use serde_json::json;

    fn mapped(node_id: u64) -> MappedNodeId {
        MappedNodeId::new(node_id)
    }

    #[test]
    fn test_dfs_result() {
        let result = DfsResult {
            visited_nodes: vec![mapped(0), mapped(1), mapped(2)],
            visited_depths: vec![0.0, 1.0, 2.0],
            computation_time_ms: 5,
        };

        assert_eq!(result.visited_nodes.len(), 3);
        assert_eq!(result.computation_time_ms, 5);
    }

    #[test]
    fn test_dfs_path_result() {
        let path = DfsPathResult {
            source_node: mapped(0),
            target_node: mapped(3),
            node_ids: vec![mapped(0), mapped(1), mapped(2), mapped(3)],
            path_length: 3,
        };

        assert_eq!(path.source_node, mapped(0));
        assert_eq!(path.target_node, mapped(3));
        assert_eq!(path.node_ids.len(), 4);
        assert_eq!(path.path_length, 3);
    }

    #[test]
    fn test_dfs_config_default() {
        let config = DfsConfig::default();
        assert_eq!(config.source_node, mapped(0));
        assert!(config.target_nodes.is_empty());
        assert!(config.max_depth.is_none());
        assert!(!config.track_paths);
        assert_eq!(config.concurrency, 1);
    }

    #[test]
    fn test_dfs_config_validation() {
        let mut config = DfsConfig::default();
        assert!(config.validate().is_ok());

        config.concurrency = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_dfs_algorithm_spec_contract() {
        let spec = DFSAlgorithmSpec::new("test_graph".to_string());
        assert_eq!(spec.name(), "dfs");
        assert_eq!(spec.graph_name(), "test_graph");
    }

    #[test]
    fn test_dfs_execution_modes() {
        let spec = DFSAlgorithmSpec::new("test_graph".to_string());
        // Test that the algorithm can be created
        assert_eq!(spec.graph_name(), "test_graph");
    }

    #[test]
    fn test_dfs_config_validation_integration() {
        let spec = DFSAlgorithmSpec::new("test_graph".to_string());
        let valid_config = json!({
            "source_node": 0,
            "target_nodes": [1, 2],
            "max_depth": 5,
            "track_paths": true,
            "concurrency": 4
        });

        let validation_config = spec.validation_config(&ExecutionContext::new("test_user"));
        // Note: graph-aware validation is deferred; config-level validation covers basics.
        assert!(validation_config
            .validate_before_load(&valid_config)
            .is_ok());
    }

    #[test]
    fn test_dfs_focused_macro_integration() {
        let spec = DFSAlgorithmSpec::new("test_graph".to_string());
        assert_eq!(spec.name(), "dfs");
        assert_eq!(spec.graph_name(), "test_graph");

        // Test that the algorithm can be created
        assert_eq!(spec.graph_name(), "test_graph");
    }

    #[test]
    fn test_dfs_config_accepts_java_aliases() {
        let config: DfsConfig = serde_json::from_value(json!({
            "sourceNode": 0,
            "targetNodes": [2, 3],
            "maxDepth": 4,
            "trackPaths": true,
            "concurrency": 2
        }))
        .unwrap();

        assert_eq!(config.source_node, mapped(0));
        assert_eq!(config.target_nodes, vec![mapped(2), mapped(3)]);
        assert_eq!(config.max_depth, Some(4));
        assert!(config.track_paths);
    }

    #[test]
    fn test_dfs_paths_use_depth_as_cost() {
        let result = DfsResult {
            computation_time_ms: 5,
            visited_nodes: vec![mapped(0), mapped(2), mapped(3)],
            visited_depths: vec![0.0, 1.0, 2.0],
        };

        let pathfinding =
            DfsResultBuilder::result(result, Duration::from_millis(5), mapped(0), vec![mapped(3)])
                .unwrap();

        assert_eq!(
            pathfinding
                .paths
                .iter()
                .map(|path| path.source)
                .collect::<Vec<_>>(),
            vec![0, 0, 0]
        );
        assert_eq!(
            pathfinding
                .paths
                .iter()
                .map(|path| path.target)
                .collect::<Vec<_>>(),
            vec![0, 2, 3]
        );
        assert_eq!(
            pathfinding
                .paths
                .iter()
                .map(|path| path.path.clone())
                .collect::<Vec<_>>(),
            vec![vec![0], vec![2], vec![3]]
        );
        assert_eq!(
            pathfinding
                .paths
                .iter()
                .map(|path| path.cost)
                .collect::<Vec<_>>(),
            vec![0.0, 1.0, 2.0]
        );
    }
}
