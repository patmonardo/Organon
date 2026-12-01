//! KSpanningTree Specification
//!
//! **Translation Source**: `org.neo4j.gds.kspanningtree.KSpanningTreeBaseConfig`

use crate::algo::algorithms::pathfinding::PathResult;
use crate::config::validation::ConfigError;
use crate::types::graph::MappedNodeId;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KSpanningTreeConfig {
    /// Source node to start spanning tree from
    #[serde(
        alias = "sourceNodeId",
        alias = "source_node_id",
        alias = "source_node"
    )]
    pub source_node: MappedNodeId,
    /// Number of spanning trees to create (k)
    pub k: u64,
    /// Objective: "min" for minimum spanning tree, "max" for maximum
    pub objective: String,
    /// Optional relationship weight property
    #[serde(
        rename = "relationshipWeightProperty",
        default = "default_weight_property",
        alias = "relationship_weight_property",
        alias = "weight_property",
        alias = "weightProperty"
    )]
    pub weight_property: Option<String>,
}

fn default_weight_property() -> Option<String> {
    None
}

impl Default for KSpanningTreeConfig {
    fn default() -> Self {
        Self {
            source_node: MappedNodeId::ZERO,
            k: 1,
            objective: "min".to_string(),
            weight_property: None,
        }
    }
}

impl KSpanningTreeConfig {
    /// Validate configuration parameters
    pub fn validate(&self) -> Result<(), ConfigError> {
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
                    parameter: "weight_property".to_string(),
                    reason: "weight_property must be non-empty".to_string(),
                });
            }
        }

        Ok(())
    }
}

impl crate::config::ValidatedConfig for KSpanningTreeConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        KSpanningTreeConfig::validate(self)
    }
}

/// Result of k-spanning tree computation
#[derive(Debug, Clone, Serialize, Deserialize)]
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

pub struct KSpanningTreeAlgorithmSpec {
    graph_name: String,
}

impl KSpanningTreeAlgorithmSpec {
    pub fn new(graph_name: String) -> Self {
        Self { graph_name }
    }

    pub fn graph_name(&self) -> &str {
        &self.graph_name
    }
}
