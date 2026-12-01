//! DagLongestPath Specification
//!
//! **Translation Source**: `org.neo4j.gds.dag.longestPath.DagLongestPathBaseConfig`

use crate::algo::algorithms::pathfinding::PathResult;
use crate::config::validation::ConfigError;
use crate::config::ValidatedConfig;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::{AlgorithmError, ComputationResult};
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{TaskProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use std::collections::{HashMap, HashSet};

use super::computation::DagLongestPathComputationRuntime;
use super::storage::DagLongestPathStorageRuntime;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DagLongestPathConfig {
    /// Relationship types to use; empty means all.
    #[serde(default)]
    pub relationship_types: Vec<String>,

    /// Relationship property used as path length; absent means each
    /// relationship has length 1.0.
    #[serde(default)]
    pub relationship_weight_property: Option<String>,

    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

fn default_concurrency() -> usize {
    4
}

impl Default for DagLongestPathConfig {
    fn default() -> Self {
        Self {
            relationship_types: Vec::new(),
            relationship_weight_property: None,
            concurrency: default_concurrency(),
        }
    }
}

impl ValidatedConfig for DagLongestPathConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::MustBePositive {
                name: "concurrency".to_string(),
                value: 0.0,
            });
        }
        Ok(())
    }
}

/// Result row for longest path streaming
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathRow {
    /// Index of this path
    pub index: u64,
    /// Source node of the path
    pub source_node: MappedNodeId,
    /// Target node of the path
    pub target_node: MappedNodeId,
    /// Total cost of the path
    pub total_cost: f64,
    /// Sequence of node IDs in the path
    pub node_ids: Vec<MappedNodeId>,
    /// Costs at each step in the path
    pub costs: Vec<f64>,
}

/// Result row for longest path streaming (alias for public facade usage)
pub type DagLongestPathRow = PathRow;

/// Result of dag longest path computation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DagLongestPathResult {
    /// Collection of paths
    pub paths: Vec<PathRow>,
}

/// Statistics for dag longest path computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DagLongestPathStats {
    pub path_count: usize,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DagLongestPathMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DagLongestPathWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for dag longest path: summary + updated store
#[derive(Debug, Clone)]
pub struct DagLongestPathMutateResult {
    pub summary: DagLongestPathMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

fn checked_u64(value: MappedNodeId) -> u64 {
    value.get()
}

fn result_paths(result: &DagLongestPathResult) -> Vec<PathResult> {
    result
        .paths
        .iter()
        .map(|row| PathResult {
            source: checked_u64(row.source_node),
            target: checked_u64(row.target_node),
            path: row.node_ids.iter().copied().map(checked_u64).collect(),
            cost: row.total_cost,
        })
        .collect()
}

/// Dag longest path result builder (facade adapter).
pub struct DagLongestPathResultBuilder {
    result: DagLongestPathResult,
    execution_time: Duration,
}

impl DagLongestPathResultBuilder {
    pub fn new(result: DagLongestPathResult, execution_time: Duration) -> Self {
        Self {
            result,
            execution_time,
        }
    }

    pub fn rows(&self) -> Vec<DagLongestPathRow> {
        self.result.paths.clone()
    }

    pub fn stats(&self) -> DagLongestPathStats {
        DagLongestPathStats {
            path_count: self.result.paths.len(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn paths(&self) -> Vec<PathResult> {
        result_paths(&self.result)
    }

    pub fn mutation_summary(
        &self,
        property_name: &str,
        nodes_updated: u64,
    ) -> DagLongestPathMutationSummary {
        DagLongestPathMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn write_summary(
        &self,
        property_name: &str,
        nodes_written: u64,
    ) -> DagLongestPathWriteSummary {
        DagLongestPathWriteSummary {
            nodes_written,
            property_name: property_name.to_string(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.execution_time.as_millis() as u64
    }
}

define_algorithm_spec! {
    name: "dag_longest_path",
    output_type: DagLongestPathResult,
    config_type: DagLongestPathConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let config: DagLongestPathConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("dag_longest_path config: {e}")))?;
        let rel_types: HashSet<RelationshipType> = if config.relationship_types.is_empty() {
            graph_store.relationship_types()
        } else {
            RelationshipType::list_of(config.relationship_types.clone()).into_iter().collect()
        };
        let selectors: HashMap<RelationshipType, String> = rel_types
            .iter()
            .filter_map(|t| config.relationship_weight_property.clone().map(|name| (t.clone(), name)))
            .collect();
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, Orientation::Natural)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;
        let node_count = graph.node_count();
        if node_count == 0 {
            return Ok(ComputationResult::new(DagLongestPathResult { paths: Vec::new() }, Duration::ZERO));
        }
        let storage = DagLongestPathStorageRuntime::new(node_count);
        let mut computation = DagLongestPathComputationRuntime::new(node_count);
        let mut progress = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("dag_longest_path".to_string(), node_count),
            config.concurrency,
        );
        storage.compute_dag_longest_path_with_context(
            &mut computation,
            graph.as_ref(),
            &mut progress,
            config.concurrency,
            &TerminationFlag::running_true(),
        )
    }
}
