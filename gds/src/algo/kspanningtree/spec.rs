//! KSpanningTree Specification
//!
//! **Translation Source**: `org.neo4j.gds.kspanningtree.KSpanningTreeBaseConfig`

use crate::algo::algorithms::pathfinding::PathResult;
use crate::config::validation::ConfigError;
use crate::config::ValidatedConfig;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::{AlgorithmError, ComputationResult};
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{TaskProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use std::collections::HashMap;

use super::computation::KSpanningTreeComputationRuntime;
use super::storage::KSpanningTreeStorageRuntime;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KSpanningTreeConfig {
    /// Source node to start spanning tree from
    pub source_node: MappedNodeId,
    /// Number of spanning trees to create (k)
    pub k: u64,
    /// Objective: "min" for minimum spanning tree, "max" for maximum
    #[serde(default = "default_objective")]
    pub objective: String,
    /// Optional relationship weight property
    #[serde(
        rename = "relationshipWeightProperty",
        default = "default_weight_property"
    )]
    pub weight_property: Option<String>,
}

fn default_weight_property() -> Option<String> {
    None
}

fn default_objective() -> String {
    "min".to_string()
}

impl Default for KSpanningTreeConfig {
    fn default() -> Self {
        Self {
            source_node: MappedNodeId::ZERO,
            k: 1,
            objective: default_objective(),
            weight_property: None,
        }
    }
}

impl KSpanningTreeConfig {}

impl ValidatedConfig for KSpanningTreeConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.k == 0 {
            return Err(ConfigError::MustBePositive {
                name: "k".to_string(),
                value: self.k as f64,
            });
        }

        if self.objective != "min" && self.objective != "max" {
            return Err(ConfigError::InvalidParameter {
                parameter: "objective".to_string(),
                reason: format!(
                    "objective must be 'min' or 'max' (got '{}')",
                    self.objective
                ),
            });
        }

        if let Some(weight_property) = &self.weight_property {
            if weight_property.trim().is_empty() {
                return Err(ConfigError::InvalidParameter {
                    parameter: "relationshipWeightProperty".to_string(),
                    reason: "relationshipWeightProperty must be non-empty".to_string(),
                });
            }
        }

        Ok(())
    }
}

/// Result of k-spanning tree computation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KSpanningTreeResult {
    /// Parent node for each node, absent for the root and nodes outside the tree
    pub parent: Vec<Option<MappedNodeId>>,
    /// Cost to reach parent (-1.0 if not in tree)
    pub cost_to_parent: Vec<f64>,
    /// Total weight of the spanning tree
    pub total_cost: f64,
    /// Root node of the tree
    pub root: MappedNodeId,
    /// Effective node count (how many nodes are in the tree)
    pub node_count: usize,
}

/// Result row for k-spanning tree stream mode
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KSpanningTreeRow {
    pub node_id: u64,
    pub parent_id: i64,
    pub cost: f64,
}

/// Statistics for k-spanning tree computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KSpanningTreeStats {
    pub node_count: usize,
    pub total_cost: f64,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KSpanningTreeMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KSpanningTreeWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for k-spanning tree: summary + updated store
#[derive(Debug, Clone)]
pub struct KSpanningTreeMutateResult {
    pub summary: KSpanningTreeMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

/// Stream row with identities in the input graph's mapped domain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KSpanningTreeMappedRow {
    pub node_id: MappedNodeId,
    pub parent_id: Option<MappedNodeId>,
    pub cost: f64,
}

fn mapped_rows(result: &KSpanningTreeResult) -> impl Iterator<Item = KSpanningTreeMappedRow> + '_ {
    result
        .parent
        .iter()
        .enumerate()
        .filter_map(|(index, &parent_id)| {
            let node_id = MappedNodeId::try_from(index).expect("validated node domain");
            (parent_id.is_some() || node_id == result.root).then(|| KSpanningTreeMappedRow {
                node_id,
                parent_id,
                cost: result.cost_to_parent[index],
            })
        })
}

/// K-spanning tree result builder (facade adapter).
pub struct KSpanningTreeResultBuilder {
    result: KSpanningTreeResult,
    execution_time: Duration,
}

impl KSpanningTreeResultBuilder {
    pub fn new(result: KSpanningTreeResult, execution_time: Duration) -> Self {
        Self {
            result,
            execution_time,
        }
    }

    pub fn rows(&self) -> Vec<KSpanningTreeRow> {
        mapped_rows(&self.result)
            .map(|row| KSpanningTreeRow {
                node_id: row.node_id.get(),
                // A mapped ID in a physically allocated graph fits the legacy signed row.
                parent_id: row.parent_id.map_or(-1, |parent| {
                    i64::try_from(parent.get()).expect("validated node domain")
                }),
                cost: row.cost,
            })
            .collect()
    }

    pub fn mapped_rows(&self) -> Vec<KSpanningTreeMappedRow> {
        mapped_rows(&self.result).collect()
    }

    pub fn paths(&self) -> Vec<PathResult> {
        self.mapped_paths()
            .into_iter()
            .map(PathResult::from)
            .collect()
    }

    pub(crate) fn mapped_paths(&self) -> Vec<PathResult<MappedNodeId>> {
        mapped_rows(&self.result)
            .filter_map(|row| {
                let source = row.parent_id?;
                let target = row.node_id;
                Some(PathResult {
                    source,
                    target,
                    path: vec![source, target],
                    cost: row.cost,
                })
            })
            .collect()
    }

    pub fn stats(&self) -> KSpanningTreeStats {
        KSpanningTreeStats {
            node_count: self.result.node_count,
            total_cost: self.result.total_cost,
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn mutation_summary(
        &self,
        property_name: &str,
        nodes_updated: u64,
    ) -> KSpanningTreeMutationSummary {
        KSpanningTreeMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn write_summary(
        &self,
        property_name: &str,
        nodes_written: u64,
    ) -> KSpanningTreeWriteSummary {
        KSpanningTreeWriteSummary {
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
    name: "kspanningtree",
    output_type: KSpanningTreeResult,
    config_type: KSpanningTreeConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let config: KSpanningTreeConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("kspanningtree config: {e}")))?;
        let rel_types = graph_store.relationship_types();
        let selectors: HashMap<RelationshipType, String> = rel_types
            .iter()
            .filter_map(|t| config.weight_property.clone().map(|name| (t.clone(), name)))
            .collect();
        // A spanning tree treats every relationship as undirected.
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, Orientation::Undirected)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;
        let node_count = graph.node_count();
        if node_count == 0 {
            return Ok(ComputationResult::new(
                KSpanningTreeResult {
                    parent: Vec::new(),
                    cost_to_parent: Vec::new(),
                    total_cost: 0.0,
                    root: config.source_node,
                    node_count,
                },
                Duration::ZERO,
            ));
        }
        if config.source_node.to_usize().is_none_or(|index| index >= node_count) {
            return Err(AlgorithmError::Execution(format!(
                "sourceNode {} out of range [0, {node_count})",
                config.source_node
            )));
        }
        let storage = KSpanningTreeStorageRuntime::new(config.source_node, config.k, config.objective.clone());
        let mut computation = KSpanningTreeComputationRuntime::new(node_count);
        let mut progress = TaskProgressTracker::new(Tasks::leaf_with_volume(
            "kspanningtree".to_string(),
            graph.relationship_count(),
        ));
        storage.compute_kspanningtree_with_context(
            &mut computation,
            Some(graph.as_ref()),
            &mut progress,
            &TerminationFlag::running_true(),
        )
    }
}
