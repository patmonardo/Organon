//! RandomWalk Specification
//!
//! **Translation Source**: `org.neo4j.gds.traversal.RandomWalkBaseConfig`

use crate::algo::algorithms::pathfinding::PathResult;
use crate::config::validation::ConfigError;
use crate::config::ValidatedConfig;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{TaskProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use std::collections::HashSet;

use super::computation::RandomWalkComputationRuntime;
use super::storage::RandomWalkStorageRuntime;

pub use super::computation::RandomWalkResult;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RandomWalkConfig {
    /// Number of walks to perform per node
    #[serde(default = "RandomWalkConfig::default_walks_per_node")]
    pub walks_per_node: usize,
    /// Length of each walk (number of steps)
    #[serde(default = "RandomWalkConfig::default_walk_length")]
    pub walk_length: usize,
    /// Return factor for node2vec (probability to return to previous node)
    #[serde(default = "RandomWalkConfig::default_return_factor")]
    pub return_factor: f64,
    /// In-out factor for node2vec (probability to explore vs exploit)
    #[serde(default = "RandomWalkConfig::default_in_out_factor")]
    pub in_out_factor: f64,
    /// Optional list of source nodes (if empty, walks from all nodes)
    #[serde(default)]
    pub source_nodes: Vec<MappedNodeId>,
    /// Random seed for reproducibility
    #[serde(default)]
    pub random_seed: Option<u64>,
    /// Concurrency level
    #[serde(default = "RandomWalkConfig::default_concurrency")]
    pub concurrency: usize,
}

impl Default for RandomWalkConfig {
    fn default() -> Self {
        Self {
            walks_per_node: Self::default_walks_per_node(),
            walk_length: Self::default_walk_length(),
            return_factor: Self::default_return_factor(),
            in_out_factor: Self::default_in_out_factor(),
            source_nodes: Vec::new(),
            random_seed: None,
            concurrency: Self::default_concurrency(),
        }
    }
}

impl RandomWalkConfig {
    fn default_walks_per_node() -> usize {
        10
    }

    fn default_walk_length() -> usize {
        80
    }

    fn default_return_factor() -> f64 {
        1.0
    }

    fn default_in_out_factor() -> f64 {
        1.0
    }

    fn default_concurrency() -> usize {
        4
    }
}

impl crate::config::ValidatedConfig for RandomWalkConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::MustBePositive {
                name: "concurrency".to_string(),
                value: self.concurrency as f64,
            });
        }

        if self.walks_per_node == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "walksPerNode".to_string(),
                reason: "walksPerNode must be > 0".to_string(),
            });
        }

        if self.walk_length == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "walkLength".to_string(),
                reason: "walkLength must be > 0".to_string(),
            });
        }

        if !(0.0..=100.0).contains(&self.return_factor) {
            return Err(ConfigError::InvalidParameter {
                parameter: "returnFactor".to_string(),
                reason: "returnFactor must be in [0, 100]".to_string(),
            });
        }

        if !(0.0..=100.0).contains(&self.in_out_factor) {
            return Err(ConfigError::InvalidParameter {
                parameter: "inOutFactor".to_string(),
                reason: "inOutFactor must be in [0, 100]".to_string(),
            });
        }

        Ok(())
    }
}

/// Result row for random walk stream mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RandomWalkRow<NodeId = u64> {
    /// The walk as a sequence of node IDs
    pub path: Vec<NodeId>,
}

impl From<RandomWalkRow<MappedNodeId>> for RandomWalkRow {
    fn from(row: RandomWalkRow<MappedNodeId>) -> Self {
        Self {
            path: row.path.into_iter().map(MappedNodeId::get).collect(),
        }
    }
}

/// Statistics for random walk computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RandomWalkStats {
    pub walk_count: usize,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RandomWalkMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RandomWalkWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for random walk: summary + updated store
#[derive(Debug, Clone)]
pub struct RandomWalkMutateResult {
    pub summary: RandomWalkMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

fn walks_to_paths(walks: &[Vec<MappedNodeId>]) -> Vec<PathResult<MappedNodeId>> {
    let mut paths = Vec::new();
    for walk in walks {
        if walk.len() < 2 {
            continue;
        }
        let source = walk[0];
        let target = *walk.last().unwrap_or(&source);
        let cost = (walk.len().saturating_sub(1)) as f64;
        paths.push(PathResult {
            source,
            target,
            path: walk.clone(),
            cost,
        });
    }
    paths
}

/// Random walk result builder (facade adapter).
pub struct RandomWalkResultBuilder {
    result: RandomWalkResult,
    execution_time: Duration,
}

impl RandomWalkResultBuilder {
    pub fn new(result: RandomWalkResult, execution_time: Duration) -> Self {
        Self {
            result,
            execution_time,
        }
    }

    pub fn rows(&self) -> Vec<RandomWalkRow> {
        self.mapped_rows()
            .into_iter()
            .map(RandomWalkRow::from)
            .collect()
    }

    pub(crate) fn mapped_rows(&self) -> Vec<RandomWalkRow<MappedNodeId>> {
        self.result
            .walks
            .iter()
            .cloned()
            .map(|path| RandomWalkRow { path })
            .collect()
    }

    pub fn stats(&self) -> RandomWalkStats {
        RandomWalkStats {
            walk_count: self.result.walks.len(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn paths(&self) -> Vec<PathResult> {
        self.mapped_paths()
            .into_iter()
            .map(PathResult::from)
            .collect()
    }

    pub(crate) fn mapped_paths(&self) -> Vec<PathResult<MappedNodeId>> {
        walks_to_paths(&self.result.walks)
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.execution_time.as_millis() as u64
    }
}

define_algorithm_spec! {
    name: "random_walk",
    output_type: RandomWalkResult,
    config_type: RandomWalkConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let config: RandomWalkConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("random_walk config: {e}")))?;
        let graph = graph_store
            .get_graph_with_types_and_orientation(&HashSet::new(), Orientation::Natural)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;
        // Without a randomSeed each run draws its own walks.
        let seed = config.random_seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_secs())
                .unwrap_or_default()
        });
        let computation = RandomWalkComputationRuntime::new(
            config.walks_per_node,
            config.walk_length,
            config.return_factor,
            config.in_out_factor,
            config.source_nodes.clone(),
            seed,
        );
        let mut progress = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("random_walk".to_string(), graph.node_count()),
            config.concurrency,
        );
        RandomWalkStorageRuntime::new().compute_random_walk_with_context(
            &computation,
            graph.as_ref(),
            &mut progress,
            config.concurrency,
            &TerminationFlag::running_true(),
        )
    }
}
