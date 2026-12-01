//! Closeness Centrality Algorithm Specification
//!
//! Java parity reference:
//! - `org.neo4j.gds.closeness.ClosenessCentrality`
//! - `org.neo4j.gds.closeness.ClosenessCentralityAlgorithmFactory` (progress task layout)

use crate::config::validation::ConfigError;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::progress::{
    EmptyTaskRegistryFactory, JobId, ProgressTracker, Task, TaskProgressTracker, Tasks,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::ClosenessCentralityComputationRuntime;
use super::ClosenessCentralityStorageRuntime;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClosenessCentralityConfig {
    #[serde(
        default,
        alias = "useWassermanFaust",
        alias = "useWasserman",
        alias = "wasserman_faust"
    )]
    pub wasserman_faust: bool,

    #[serde(default = "default_direction")]
    pub direction: String,

    #[serde(default = "default_concurrency")]
    pub concurrency: usize,

    #[serde(default, alias = "relationship_types")]
    pub relationship_types: Vec<String>,
}

fn default_direction() -> String {
    "both".to_string()
}

fn default_concurrency() -> usize {
    4
}

impl Default for ClosenessCentralityConfig {
    fn default() -> Self {
        Self {
            wasserman_faust: false,
            direction: default_direction(),
            relationship_types: Vec::new(),
            concurrency: default_concurrency(),
        }
    }
}

impl ClosenessCentralityConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "concurrency must be positive".to_string(),
            });
        }
        if parse_closeness_orientation(&self.direction).is_err() {
            return Err(ConfigError::InvalidParameter {
                parameter: "direction".to_string(),
                reason: "direction must be one of outgoing, incoming, or both".to_string(),
            });
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for ClosenessCentralityConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        ClosenessCentralityConfig::validate(self)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClosenessCentralityResult {
    pub centralities: Vec<f64>,
    pub node_count: usize,
    pub execution_time: Duration,
}

/// Statistics about closeness centrality.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClosenessCentralityStats {
    pub node_count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub stddev: f64,
    pub p50: f64,
    pub p90: f64,
    pub p99: f64,
    pub isolated_nodes: u64,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClosenessCentralityMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClosenessCentralityWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for closeness centrality: summary + updated store
#[derive(Debug, Clone)]
pub struct ClosenessCentralityMutateResult {
    pub summary: ClosenessCentralityMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

/// Closeness result builder (facade adapter).
pub struct ClosenessCentralityResultBuilder {
    result: ClosenessCentralityResult,
}

impl ClosenessCentralityResultBuilder {
    pub fn new(result: ClosenessCentralityResult) -> Self {
        Self { result }
    }

    pub fn stats(&self) -> ClosenessCentralityStats {
        let scores = &self.result.centralities;
        if scores.is_empty() {
            return ClosenessCentralityStats {
                node_count: self.result.node_count,
                min: 0.0,
                max: 0.0,
                mean: 0.0,
                stddev: 0.0,
                p50: 0.0,
                p90: 0.0,
                p99: 0.0,
                isolated_nodes: 0,
                execution_time_ms: self.result.execution_time.as_millis() as u64,
            };
        }

        let isolated_nodes = scores.iter().filter(|v| **v == 0.0).count() as u64;
        let mut sorted = scores.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let min = *sorted.first().unwrap_or(&0.0);
        let max = *sorted.last().unwrap_or(&0.0);
        let mean = scores.iter().sum::<f64>() / scores.len() as f64;
        let var = scores
            .iter()
            .map(|x| {
                let d = x - mean;
                d * d
            })
            .sum::<f64>()
            / scores.len() as f64;
        let stddev = var.sqrt();

        let percentile = |p: f64| -> f64 {
            let idx =
                ((p.clamp(0.0, 100.0) / 100.0) * (sorted.len() as f64 - 1.0)).round() as usize;
            sorted[idx]
        };

        ClosenessCentralityStats {
            node_count: self.result.node_count,
            min,
            max,
            mean,
            stddev,
            p50: percentile(50.0),
            p90: percentile(90.0),
            p99: percentile(99.0),
            isolated_nodes,
            execution_time_ms: self.result.execution_time.as_millis() as u64,
        }
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.result.execution_time.as_millis() as u64
    }
}

pub fn parse_closeness_orientation(direction: &str) -> Result<Orientation, AlgorithmError> {
    match direction.trim().to_lowercase().as_str() {
        "outgoing" | "natural" => Ok(Orientation::Natural),
        "incoming" | "reverse" => Ok(Orientation::Reverse),
        "both" | "undirected" => Ok(Orientation::Undirected),
        other => Err(AlgorithmError::Execution(format!(
            "Invalid Closeness direction '{other}'. Use 'outgoing', 'incoming', or 'both'"
        ))),
    }
}

pub fn closeness_progress_task(node_count: usize) -> Task {
    Tasks::task(
        "ClosenessCentrality".to_string(),
        vec![
            Arc::new(Task::leaf("Farness computation".to_string(), node_count)),
            Arc::new(Task::leaf("Closeness computation".to_string(), node_count)),
        ],
    )
}

define_algorithm_spec! {
    name: "closeness",
    output_type: ClosenessCentralityResult,
    config_type: ClosenessCentralityConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let parsed: ClosenessCentralityConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {}", e)))?;
        parsed
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {}", e)))?;

        let start = Instant::now();

        let rel_types = RelationshipType::list_of(&parsed.relationship_types)
            .into_iter()
            .collect();
        let storage = ClosenessCentralityStorageRuntime::with_relationship_types(
            graph_store,
            &rel_types,
            parse_closeness_orientation(&parsed.direction)?,
        )?;
        let node_count = storage.node_count();
        let computation = ClosenessCentralityComputationRuntime::new();
        let concurrency = Concurrency::of(parsed.concurrency.max(1));

        let registry_factory = EmptyTaskRegistryFactory;
        let mut tracker = TaskProgressTracker::with_registry(
            closeness_progress_task(node_count),
            concurrency,
            JobId::new(),
            &registry_factory,
        );
        tracker.begin_subtask();
        tracker.begin_subtask_with_description_and_volume(
            "Farness computation",
            node_count,
        );

        let on_farness = {
            let tracker = tracker.clone();
            Arc::new(move |sources_done: usize| {
                let mut progress = tracker.clone();
                progress.log_progress(sources_done);
            })
        };

        let on_closeness = Arc::new(|_nodes_done: usize| {});

        let termination = TerminationFlag::running_true();
        let centralities = storage
            .compute_parallel(
                &computation,
                parsed.wasserman_faust,
                concurrency,
                &termination,
                on_farness,
                on_closeness,
            )
            .map_err(|e| AlgorithmError::Execution(format!("Closeness terminated: {e}")))?;

        tracker.end_subtask_with_description("Farness computation");
        tracker.begin_subtask_with_description_and_volume("Closeness computation", node_count);
        tracker.log_progress(node_count);
        tracker.end_subtask_with_description("Closeness computation");
        tracker.end_subtask();

        Ok(ClosenessCentralityResult {
            centralities,
            node_count,
            execution_time: start.elapsed(),
        })
    }
}
