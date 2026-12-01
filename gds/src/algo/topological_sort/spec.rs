//! TopologicalSort Specification
//!
//! **Translation Source**: `org.neo4j.gds.dag.topologicalsort.TopologicalSortBaseConfig`

use crate::algo::algorithms::pathfinding::PathResult;
use crate::config::validation::ConfigError;
use crate::config::ValidatedConfig;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::{AlgorithmError, ComputationResult};
use crate::projection::Orientation;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{TaskProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use std::collections::HashSet;

use super::{TopologicalSortComputationRuntime, TopologicalSortStorageRuntime};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TopologicalSortConfig {
    /// Whether to compute maximum distance from source nodes
    #[serde(default = "default_compute_max_distance")]
    pub compute_max_distance_from_source: bool,
    /// Concurrency level
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

fn default_compute_max_distance() -> bool {
    false
}

fn default_concurrency() -> usize {
    4
}

impl Default for TopologicalSortConfig {
    fn default() -> Self {
        Self {
            compute_max_distance_from_source: default_compute_max_distance(),
            concurrency: default_concurrency(),
        }
    }
}

impl TopologicalSortConfig {}

impl ValidatedConfig for TopologicalSortConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::MustBePositive {
                name: "concurrency".to_string(),
                value: self.concurrency as f64,
            });
        }

        Ok(())
    }
}

/// Result of topological sort computation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologicalSortResult {
    /// Sorted nodes in topological order
    pub sorted_nodes: Vec<MappedNodeId>,
    /// Optional maximum distance from source for each node
    pub max_source_distances: Option<Vec<f64>>,
}

/// Result row for topological sort stream mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologicalSortRow {
    pub node_id: MappedNodeId,
    pub max_distance: Option<f64>,
}

/// Statistics for topological sort computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologicalSortStats {
    pub node_count: usize,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologicalSortMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologicalSortWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for topological sort: summary + updated store
#[derive(Debug, Clone)]
pub struct TopologicalSortMutateResult {
    pub summary: TopologicalSortMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

fn checked_u64(value: MappedNodeId) -> u64 {
    value.get()
}

fn result_paths(result: &TopologicalSortResult) -> Vec<PathResult> {
    let mut paths: Vec<PathResult> = Vec::new();
    let mut prev: Option<u64> = None;

    for (idx, node_id) in result.sorted_nodes.iter().enumerate() {
        let node_u64 = checked_u64(*node_id);
        if let Some(prev_id) = prev {
            let cost = result
                .max_source_distances
                .as_ref()
                .and_then(|distances| {
                    node_id
                        .to_usize()
                        .and_then(|node_index| distances.get(node_index))
                        .copied()
                })
                .unwrap_or(idx as f64);
            paths.push(PathResult {
                source: prev_id,
                target: node_u64,
                path: vec![prev_id, node_u64],
                cost,
            });
        }
        prev = Some(node_u64);
    }

    paths
}

/// Topological sort result builder (facade adapter).
pub struct TopologicalSortResultBuilder {
    result: TopologicalSortResult,
    execution_time: Duration,
}

impl TopologicalSortResultBuilder {
    pub fn new(result: TopologicalSortResult, execution_time: Duration) -> Self {
        Self {
            result,
            execution_time,
        }
    }

    pub fn rows(&self) -> Vec<TopologicalSortRow> {
        self.result
            .sorted_nodes
            .iter()
            .copied()
            .map(|node_id| TopologicalSortRow {
                node_id,
                max_distance: self
                    .result
                    .max_source_distances
                    .as_ref()
                    .and_then(|distances| {
                        node_id
                            .to_usize()
                            .and_then(|node_index| distances.get(node_index))
                            .copied()
                    }),
            })
            .collect()
    }

    pub fn stats(&self) -> TopologicalSortStats {
        TopologicalSortStats {
            node_count: self.result.sorted_nodes.len(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn paths(&self) -> Vec<PathResult> {
        result_paths(&self.result)
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.execution_time.as_millis() as u64
    }
}

define_algorithm_spec! {
    name: "topological_sort",
    output_type: TopologicalSortResult,
    config_type: TopologicalSortConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let config: TopologicalSortConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("topological_sort config: {e}")))?;
        // Topological order follows the relationships as stored.
        let graph = graph_store
            .get_graph_with_types_and_orientation(&HashSet::new(), Orientation::Natural)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;
        let node_count = graph.node_count();
        if node_count == 0 {
            return Ok(ComputationResult::new(
                TopologicalSortResult {
                    sorted_nodes: Vec::new(),
                    max_source_distances: None,
                },
                Duration::ZERO,
            ));
        }
        let storage =
            TopologicalSortStorageRuntime::new(node_count, config.compute_max_distance_from_source);
        let mut computation = TopologicalSortComputationRuntime::new(
            node_count,
            config.compute_max_distance_from_source,
        );
        let mut progress = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("topological_sort".to_string(), node_count),
            config.concurrency,
        );
        storage.compute_topological_sort_with_context(
            &mut computation,
            graph.as_ref(),
            &mut progress,
            config.concurrency,
            &TerminationFlag::running_true(),
        )
    }
}
