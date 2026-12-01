use super::FilteredNodeSimilarityStorageRuntime;
use crate::algo::algorithms::pathfinding::PathResult;
use crate::algo::algorithms::similarity::similarity_stats;
use crate::algo::similarity::node_similarity::{
    NodeSimilarityAlgorithmResult, NodeSimilarityConfig, NodeSimilarityResult,
};
use crate::config::{validation::ConfigError, ValidatedConfig};
use crate::define_algorithm_spec;
use crate::projection::{eval::algorithm::AlgorithmError, NodeLabel};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::TaskProgressTracker;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilteredNodeSimilarityConfig {
    #[serde(flatten)]
    pub similarity: NodeSimilarityConfig,

    #[serde(
        default,
        rename = "sourceNodeLabels",
        alias = "source_node_labels",
        alias = "source_labels"
    )]
    pub source_labels: Vec<NodeLabel>,

    #[serde(
        default,
        rename = "targetNodeLabels",
        alias = "target_node_labels",
        alias = "target_labels"
    )]
    pub target_labels: Vec<NodeLabel>,
}

impl ValidatedConfig for FilteredNodeSimilarityConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        self.similarity.validate()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilteredNodeSimilarityStats {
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
pub struct FilteredNodeSimilarityMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilteredNodeSimilarityWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for Filtered Node Similarity: summary + stats + updated store
#[derive(Debug, Clone)]
pub struct FilteredNodeSimilarityMutateResult {
    pub summary: FilteredNodeSimilarityMutationSummary,
    pub stats: FilteredNodeSimilarityStats,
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

/// Filtered node similarity result builder (facade adapter).
pub struct FilteredNodeSimilarityResultBuilder<'a> {
    results: &'a [NodeSimilarityResult],
}

impl<'a> FilteredNodeSimilarityResultBuilder<'a> {
    pub fn new(results: &'a [NodeSimilarityResult]) -> Self {
        Self { results }
    }

    pub fn stats(&self) -> FilteredNodeSimilarityStats {
        let mut sources = HashSet::new();
        for r in self.results {
            sources.insert(r.source);
        }
        self.stats_with_nodes_compared(sources.len() as u64)
    }

    pub fn stats_with_nodes_compared(&self, nodes_compared: u64) -> FilteredNodeSimilarityStats {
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

        FilteredNodeSimilarityStats {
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
    ) -> FilteredNodeSimilarityMutationSummary {
        FilteredNodeSimilarityMutationSummary {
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
    ) -> FilteredNodeSimilarityWriteSummary {
        FilteredNodeSimilarityWriteSummary {
            nodes_written,
            property_name: property_name.to_string(),
            execution_time_ms: execution_time.as_millis() as u64,
        }
    }
}

define_algorithm_spec! {
    name: "filtered_node_similarity",
    output_type: NodeSimilarityAlgorithmResult,
    config_type: FilteredNodeSimilarityConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let parsed: FilteredNodeSimilarityConfig = serde_json::from_value(config.clone())
            .map_err(|error| AlgorithmError::Execution(format!("Config parsing failed: {error}")))?;
        let mut progress = TaskProgressTracker::with_concurrency(
            FilteredNodeSimilarityStorageRuntime::progress_task(graph_store.node_count()),
            parsed.similarity.concurrency,
        );
        let report = FilteredNodeSimilarityStorageRuntime::execute(
            graph_store, &parsed, &mut progress, &TerminationFlag::running_true()
        )?;
        Ok(NodeSimilarityAlgorithmResult::new(report.results))
    }
}

pub type FilteredNodeSimilarityAlgorithmSpec = FILTERED_NODE_SIMILARITYAlgorithmSpec;
