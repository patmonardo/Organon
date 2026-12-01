use super::similarity_metric::NodeSimilarityMetric;
use super::NodeSimilarityComputationResult;
use super::NodeSimilarityStorageRuntime;
use crate::algo::algorithms::pathfinding::PathResult;
use crate::algo::algorithms::similarity::similarity_stats;
use crate::config::validation::ConfigError;
use crate::config::ValidatedConfig;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::TaskProgressTracker;
use crate::types::graph::MappedNodeId;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeSimilarityConfig {
    #[serde(default = "default_metric", alias = "similarity_metric")]
    pub similarity_metric: NodeSimilarityMetric,
    #[serde(default = "default_cutoff", alias = "similarity_cutoff")]
    pub similarity_cutoff: f64,
    #[serde(default = "default_top_k", alias = "top_k")]
    pub top_k: usize,
    #[serde(default = "default_top_n", alias = "top_n")]
    pub top_n: usize,
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
    #[serde(
        rename = "relationshipWeightProperty",
        default,
        alias = "weight_property",
        alias = "weightProperty"
    )]
    pub weight_property: Option<String>,

    #[serde(default, rename = "relationshipTypes", alias = "relationship_types")]
    pub relationship_types: Vec<String>,
}

fn default_metric() -> NodeSimilarityMetric {
    NodeSimilarityMetric::Jaccard
}
fn default_cutoff() -> f64 {
    0.1
}
fn default_top_k() -> usize {
    10
}
fn default_top_n() -> usize {
    0
}
fn default_concurrency() -> usize {
    4
}

impl Default for NodeSimilarityConfig {
    fn default() -> Self {
        Self {
            similarity_metric: default_metric(),
            similarity_cutoff: default_cutoff(),
            top_k: default_top_k(),
            top_n: default_top_n(),
            concurrency: default_concurrency(),
            weight_property: None,
            relationship_types: Vec::new(),
        }
    }
}

impl ValidatedConfig for NodeSimilarityConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        crate::config::validate_range(self.concurrency as f64, 1.0, 1_000_000.0, "concurrency")?;
        crate::config::validate_range(self.similarity_cutoff, 0.0, 1.0, "similarityCutoff")?;
        crate::config::validate_range(self.top_k as f64, 1.0, 1_000_000.0, "topK")?;
        crate::config::validate_range(self.top_n as f64, 0.0, 1_000_000.0, "topN")?;
        if let Some(prop) = &self.weight_property {
            if prop.trim().is_empty() {
                return Err(ConfigError::InvalidParameter {
                    parameter: "weightProperty".to_string(),
                    reason: "weightProperty cannot be empty".to_string(),
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSimilarityResult {
    pub source: MappedNodeId,
    pub target: MappedNodeId,
    pub similarity: f64,
}

#[derive(Debug, Clone)]
pub struct NodeSimilarityComputationReport {
    pub results: Vec<NodeSimilarityComputationResult>,
    pub compared_nodes: u64,
    pub completed_sources: usize,
}

impl From<NodeSimilarityComputationResult> for NodeSimilarityResult {
    fn from(r: NodeSimilarityComputationResult) -> Self {
        Self {
            source: r.source,
            target: r.target,
            similarity: r.similarity,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSimilarityStats {
    #[serde(rename = "nodesCompared")]
    pub nodes_compared: u64,
    #[serde(rename = "similarityPairs")]
    pub similarity_pairs: u64,
    #[serde(rename = "similarityDistribution")]
    pub similarity_distribution: HashMap<String, f64>,
    #[serde(rename = "computeMillis")]
    pub compute_millis: u64,
    pub success: bool,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSimilarityMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSimilarityWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for Node Similarity: summary + stats + updated store
#[derive(Debug, Clone)]
pub struct NodeSimilarityMutateResult {
    pub summary: NodeSimilarityMutationSummary,
    pub stats: NodeSimilarityStats,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

fn result_paths(results: &[NodeSimilarityResult]) -> Vec<PathResult> {
    results
        .iter()
        .map(|r| PathResult {
            source: r.source.get(),
            target: r.target.get(),
            path: vec![r.source.get(), r.target.get()],
            cost: r.similarity,
        })
        .collect()
}

/// Node similarity result builder (facade adapter).
pub struct NodeSimilarityResultBuilder<'a> {
    results: &'a [NodeSimilarityResult],
}

impl<'a> NodeSimilarityResultBuilder<'a> {
    pub fn new(results: &'a [NodeSimilarityResult]) -> Self {
        Self { results }
    }

    pub fn stats(&self) -> NodeSimilarityStats {
        let mut sources = HashSet::new();
        for r in self.results {
            sources.insert(r.source);
        }
        self.stats_with_nodes_compared(sources.len() as u64)
    }

    pub fn stats_with_nodes_compared(&self, nodes_compared: u64) -> NodeSimilarityStats {
        let mut sources = HashSet::new();
        let tuples: Vec<(u64, u64, f64)> = self
            .results
            .iter()
            .map(|r| {
                sources.insert(r.source);
                (r.source.get(), r.target.get(), r.similarity)
            })
            .collect();

        let stats = similarity_stats(|| tuples.into_iter(), true);

        NodeSimilarityStats {
            nodes_compared,
            similarity_pairs: self.results.len() as u64,
            similarity_distribution: stats.summary(),
            compute_millis: stats.compute_millis,
            success: stats.success,
        }
    }

    pub fn paths(&self) -> Vec<PathResult> {
        result_paths(self.results)
    }

    pub fn mutation_summary(
        &self,
        property_name: &str,
        nodes_updated: u64,
        execution_time: Duration,
    ) -> NodeSimilarityMutationSummary {
        NodeSimilarityMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: execution_time.as_millis() as u64,
        }
    }

    pub fn write_summary(
        &self,
        property_name: &str,
        nodes_written: u64,
        execution_time: Duration,
    ) -> NodeSimilarityWriteSummary {
        NodeSimilarityWriteSummary {
            nodes_written,
            property_name: property_name.to_string(),
            execution_time_ms: execution_time.as_millis() as u64,
        }
    }
}

define_algorithm_spec! {
    name: "node_similarity",
    output_type: NodeSimilarityAlgorithmResult,
    config_type: NodeSimilarityConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],
    execute: |_self, graph_store, config_input, _context| {
        let parsed_config: NodeSimilarityConfig = serde_json::from_value(config_input.clone())
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Failed to parse config: {}", e)))?;

        let mut progress = TaskProgressTracker::with_concurrency(
            NodeSimilarityStorageRuntime::progress_task(graph_store.node_count()), parsed_config.concurrency,
        );
        let (results, _, _) = NodeSimilarityStorageRuntime::execute(
            graph_store, &parsed_config, &mut progress, &TerminationFlag::running_true()
        )?;
        Ok(NodeSimilarityAlgorithmResult::new(results))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSimilarityAlgorithmResult {
    pub similarities: Vec<NodeSimilarityResult>,
}

impl NodeSimilarityAlgorithmResult {
    pub fn new(similarities: Vec<NodeSimilarityResult>) -> Self {
        Self { similarities }
    }
}

// The `define_algorithm_spec!` macro generates `NODE_SIMILARITYAlgorithmSpec`.
// Provide a stable alias that matches the naming used across the codebase.
pub type NodeSimilarityAlgorithmSpec = NODE_SIMILARITYAlgorithmSpec;
