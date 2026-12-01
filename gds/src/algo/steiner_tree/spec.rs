use crate::algo::algorithms::pathfinding::PathResult;
use crate::config::validation::ConfigError;
use crate::types::graph::MappedNodeId;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

/// Configuration for Steiner Tree algorithm
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteinerTreeConfig {
    /// Source node from which to start the tree
    #[serde(alias = "source_node")]
    pub source_node: MappedNodeId,

    /// Terminal nodes that must be included in the tree
    #[serde(alias = "target_nodes")]
    pub target_nodes: Vec<MappedNodeId>,

    /// Optional relationship weight property
    #[serde(
        skip_serializing_if = "Option::is_none",
        alias = "relationship_weight_property"
    )]
    pub relationship_weight_property: Option<String>,

    /// Delta parameter for delta-stepping optimization (default: 1.0)
    /// Width of the distance buckets used during shortest-path search.
    #[serde(default = "default_delta")]
    pub delta: f64,

    /// Whether to apply rerouting optimization (default: true)
    ///
    /// Note: pruning of non-terminal leaves is always applied; this flag only
    /// controls optional rerouting/post-optimizations.
    #[serde(default = "default_apply_rerouting", alias = "apply_rerouting")]
    pub apply_rerouting: bool,
}

fn default_delta() -> f64 {
    1.0
}

fn default_apply_rerouting() -> bool {
    true
}

impl SteinerTreeConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.target_nodes.is_empty() {
            return Err(ConfigError::InvalidParameter {
                parameter: "target_nodes".to_string(),
                reason: "target_nodes must not be empty".to_string(),
            });
        }

        if !(self.delta > 0.0 && self.delta <= 100.0) {
            return Err(ConfigError::InvalidParameter {
                parameter: "delta".to_string(),
                reason: "delta must be in (0.0, 100.0]".to_string(),
            });
        }

        if let Some(prop) = &self.relationship_weight_property {
            if prop.trim().is_empty() {
                return Err(ConfigError::InvalidParameter {
                    parameter: "relationship_weight_property".to_string(),
                    reason: "relationship_weight_property cannot be empty".to_string(),
                });
            }
        }

        Ok(())
    }
}

impl crate::config::ValidatedConfig for SteinerTreeConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        SteinerTreeConfig::validate(self)
    }
}

/// Result of Steiner Tree computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteinerTreeResult {
    /// Explicit tree membership and parent state for each mapped node.
    pub parent_array: Vec<SteinerTreeParent>,

    /// Cost of edge to parent for each node
    pub relationship_to_parent_cost: Vec<f64>,

    /// Total cost of the Steiner tree
    pub total_cost: f64,

    /// Number of nodes included in the tree
    pub effective_node_count: u64,

    /// Number of terminal nodes reached
    pub effective_target_nodes_count: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SteinerTreeParent {
    Pruned,
    Root,
    Parent(MappedNodeId),
}

/// Result row for Steiner tree stream mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteinerTreeRow<NodeId = u64> {
    pub node: NodeId,
    pub parent: Option<NodeId>,
    pub cost_to_parent: f64,
}

/// Statistics for Steiner tree computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteinerTreeStats {
    pub effective_node_count: u64,
    pub effective_target_nodes_count: u64,
    pub total_cost: f64,
    pub computation_time_ms: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteinerTreeMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteinerTreeWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for Steiner tree: summary + updated store
#[derive(Debug, Clone)]
pub struct SteinerTreeMutateResult {
    pub summary: SteinerTreeMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

fn mapped_result_rows(
    result: &SteinerTreeResult,
) -> impl Iterator<Item = SteinerTreeRow<MappedNodeId>> + '_ {
    result
        .parent_array
        .iter()
        .enumerate()
        .filter_map(|(node_index, &parent)| {
            let node = MappedNodeId::try_from(node_index).ok()?;
            match parent {
                SteinerTreeParent::Parent(parent_id) => Some(SteinerTreeRow {
                    node,
                    parent: Some(parent_id),
                    cost_to_parent: result
                        .relationship_to_parent_cost
                        .get(node_index)
                        .copied()
                        .unwrap_or(0.0),
                }),
                SteinerTreeParent::Root => Some(SteinerTreeRow {
                    node,
                    parent: None,
                    cost_to_parent: 0.0,
                }),
                SteinerTreeParent::Pruned => None,
            }
        })
}

fn result_paths(result: &SteinerTreeResult) -> Vec<PathResult> {
    result
        .parent_array
        .iter()
        .enumerate()
        .filter_map(|(node_index, &parent)| {
            if let SteinerTreeParent::Parent(parent_id) = parent {
                let node = u64::try_from(node_index).ok()?;
                Some(PathResult {
                    source: parent_id.get(),
                    target: node,
                    path: vec![parent_id.get(), node],
                    cost: result
                        .relationship_to_parent_cost
                        .get(node_index)
                        .copied()
                        .unwrap_or(0.0),
                })
            } else {
                None
            }
        })
        .collect()
}

/// Steiner tree result builder (facade adapter).
pub struct SteinerTreeResultBuilder {
    result: SteinerTreeResult,
    execution_time: Duration,
}

impl SteinerTreeResultBuilder {
    pub fn new(result: SteinerTreeResult, execution_time: Duration) -> Self {
        Self {
            result,
            execution_time,
        }
    }

    pub fn rows(&self) -> Vec<SteinerTreeRow> {
        mapped_result_rows(&self.result)
            .map(|row| SteinerTreeRow {
                node: row.node.get(),
                parent: row.parent.map(MappedNodeId::get),
                cost_to_parent: row.cost_to_parent,
            })
            .collect()
    }

    pub fn mapped_rows(&self) -> Vec<SteinerTreeRow<MappedNodeId>> {
        mapped_result_rows(&self.result).collect()
    }

    pub fn stats(&self) -> SteinerTreeStats {
        SteinerTreeStats {
            effective_node_count: self.result.effective_node_count,
            effective_target_nodes_count: self.result.effective_target_nodes_count,
            total_cost: self.result.total_cost,
            computation_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn paths(&self) -> Vec<PathResult> {
        result_paths(&self.result)
    }

    pub fn mutation_summary(
        &self,
        property_name: &str,
        nodes_updated: u64,
    ) -> SteinerTreeMutationSummary {
        SteinerTreeMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn write_summary(
        &self,
        property_name: &str,
        nodes_written: u64,
    ) -> SteinerTreeWriteSummary {
        SteinerTreeWriteSummary {
            nodes_written,
            property_name: property_name.to_string(),
            execution_time_ms: self.execution_time.as_millis() as u64,
        }
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.execution_time.as_millis() as u64
    }
}
