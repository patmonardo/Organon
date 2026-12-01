//! K-Means config + result types.

use super::KMeansStorageRuntime;
use crate::config::validation::ConfigError;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::progress::{EmptyTaskRegistryFactory, JobId, Task, TaskProgressTracker, Tasks};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum KMeansSamplerType {
    #[serde(rename = "UNIFORM")]
    Uniform,

    #[serde(rename = "KMEANSPP")]
    KmeansPlusPlus,
}

impl Default for KMeansSamplerType {
    fn default() -> Self {
        Self::KmeansPlusPlus
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KMeansConfig {
    pub k: usize,

    #[serde(rename = "maxIterations", alias = "max_iterations")]
    pub max_iterations: u32,

    /// Java parity: `deltaSwaps` in [0,1].
    ///
    /// Stop when `iteration > 1 && swaps <= nodeCount * delta_threshold`.
    #[serde(rename = "deltaThreshold", alias = "delta_threshold")]
    pub delta_threshold: f64,

    #[serde(rename = "numberOfRestarts", alias = "number_of_restarts")]
    pub number_of_restarts: u32,

    #[serde(rename = "computeSilhouette", alias = "compute_silhouette")]
    pub compute_silhouette: bool,

    pub concurrency: usize,

    #[serde(rename = "nodeProperty", alias = "node_property")]
    pub node_property: String,

    #[serde(rename = "samplerType", alias = "sampler_type")]
    pub sampler_type: KMeansSamplerType,

    #[serde(rename = "seedCentroids", alias = "seed_centroids")]
    pub seed_centroids: Vec<Vec<f64>>,

    #[serde(rename = "randomSeed", alias = "random_seed")]
    pub random_seed: Option<u64>,
}

impl Default for KMeansConfig {
    fn default() -> Self {
        Self {
            k: 2,
            max_iterations: 10,
            delta_threshold: 0.0,
            number_of_restarts: 1,
            compute_silhouette: false,
            concurrency: 1,
            node_property: String::new(),
            sampler_type: KMeansSamplerType::default(),
            seed_centroids: Vec::new(),
            random_seed: None,
        }
    }
}

impl KMeansConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.k == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "k".to_string(),
                reason: "k must be > 0".to_string(),
            });
        }
        if self.max_iterations == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "maxIterations".to_string(),
                reason: "maxIterations must be > 0".to_string(),
            });
        }
        if !(0.0..=1.0).contains(&self.delta_threshold) {
            return Err(ConfigError::InvalidParameter {
                parameter: "deltaThreshold".to_string(),
                reason: "deltaThreshold must be in [0.0, 1.0]".to_string(),
            });
        }
        if self.number_of_restarts == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "numberOfRestarts".to_string(),
                reason: "numberOfRestarts must be > 0".to_string(),
            });
        }
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "concurrency must be > 0".to_string(),
            });
        }
        if self.node_property.trim().is_empty() {
            return Err(ConfigError::InvalidParameter {
                parameter: "nodeProperty".to_string(),
                reason: "nodeProperty cannot be empty".to_string(),
            });
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for KMeansConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        KMeansConfig::validate(self)
    }
}

pub fn kmeans_progress_task(
    node_count: usize,
    number_of_restarts: u32,
    compute_silhouette: bool,
) -> Task {
    let mut children = vec![
        Arc::new(
            Tasks::leaf_with_volume("read feature properties".to_string(), node_count)
                .base()
                .clone(),
        ),
        Arc::new(
            Tasks::leaf_with_volume(
                "KMeans iteration".to_string(),
                node_count.saturating_mul(number_of_restarts.max(1) as usize),
            )
            .base()
            .clone(),
        ),
    ];

    if compute_silhouette {
        children.push(Arc::new(
            Tasks::leaf_with_volume("Silhouette".to_string(), node_count)
                .base()
                .clone(),
        ));
    }

    Tasks::task("KMeans".to_string(), children)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KMeansResult {
    pub communities: Vec<u64>,
    pub distance_from_center: Vec<f64>,
    pub centers: Vec<Vec<f64>>,

    pub average_distance_to_centroid: f64,

    /// When enabled, per-node silhouette score.
    pub silhouette: Option<Vec<f64>>,
    pub average_silhouette: f64,

    pub ran_iterations: u32,
    pub restarts: u32,
    pub node_count: usize,
    pub execution_time: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KMeansStats {
    pub k: usize,
    pub community_count: usize,
    pub average_distance_to_centroid: f64,
    pub average_silhouette: f64,
    pub ran_iterations: u32,
    pub restarts: u32,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KMeansMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KMeansWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for KMeans: summary + updated store.
#[derive(Debug, Clone)]
pub struct KMeansMutateResult {
    pub summary: KMeansMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

/// KMeans result builder (facade adapter).
pub struct KMeansResultBuilder {
    result: KMeansResult,
}

impl KMeansResultBuilder {
    pub fn new(result: KMeansResult) -> Self {
        Self { result }
    }

    pub fn stats(&self) -> KMeansStats {
        let community_count = self
            .result
            .communities
            .iter()
            .copied()
            .collect::<std::collections::HashSet<u64>>()
            .len();

        KMeansStats {
            k: self.result.centers.len(),
            community_count,
            average_distance_to_centroid: self.result.average_distance_to_centroid,
            average_silhouette: self.result.average_silhouette,
            ran_iterations: self.result.ran_iterations,
            restarts: self.result.restarts,
            execution_time_ms: self.result.execution_time.as_millis() as u64,
        }
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.result.execution_time.as_millis() as u64
    }
}

define_algorithm_spec! {
    name: "kmeans",
    output_type: KMeansResult,
    config_type: KMeansConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let parsed: KMeansConfig = serde_json::from_value(config.clone())
            .map_err(|error| AlgorithmError::Execution(format!("Config parsing failed: {error}")))?;
        let task = kmeans_progress_task(
            graph_store.node_count(),
            parsed.number_of_restarts,
            parsed.compute_silhouette,
        );
        let mut progress = TaskProgressTracker::with_registry(
            task,
            Concurrency::of(parsed.concurrency.max(1)),
            JobId::new(),
            &EmptyTaskRegistryFactory,
        );
        KMeansStorageRuntime::new()
            .execute(graph_store, &parsed, &mut progress, &TerminationFlag::running_true())
    }
}
