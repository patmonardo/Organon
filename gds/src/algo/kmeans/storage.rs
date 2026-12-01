//! Reads dense Node feature vectors and delegates clustering to the computation runtime.

use super::computation::check_running;
use super::spec::{KMeansConfig, KMeansResult};
use super::KMeansComputationRuntime;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::properties::node::NodePropertyValues;
use crate::types::ValueType;
use std::time::Instant;

#[derive(Debug, Default, Clone)]
pub struct KMeansStorageRuntime;

impl KMeansStorageRuntime {
    pub fn new() -> Self {
        Self
    }

    pub(crate) fn execute(
        &self,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &KMeansConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<KMeansResult, AlgorithmError> {
        self.compute_kmeans(
            &mut KMeansComputationRuntime::new(),
            graph_store,
            config,
            progress,
            termination,
        )
    }

    pub fn compute_kmeans(
        &self,
        computation: &mut KMeansComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &KMeansConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<KMeansResult, AlgorithmError> {
        let start = Instant::now();
        config
            .validate()
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))?;
        check_running(termination).map_err(AlgorithmError::Execution)?;
        let node_count = graph_store.node_count();
        if node_count == 0 {
            let result = computation
                .compute_with_controls(&[], config, termination)
                .map_err(AlgorithmError::Execution)?;
            return Ok(KMeansResult {
                execution_time: start.elapsed(),
                ..result
            });
        }

        if config.k > node_count {
            progress
                .log_warning("Number of requested clusters is larger than the number of nodes.");
        }
        let values = graph_store
            .node_property_values(&config.node_property)
            .map_err(|error| {
                AlgorithmError::Execution(format!(
                    "failed to load node_property '{}': {error}",
                    config.node_property
                ))
            })?;

        progress.begin_subtask_with_description("KMeans");
        progress.begin_subtask_with_description_and_volume("read feature properties", node_count);
        let points = match read_features(values.as_ref(), node_count, config, progress, termination)
        {
            Ok(points) => {
                progress.end_subtask_with_description("read feature properties");
                points
            }
            Err(error) => {
                progress.end_subtask_with_failure_and_description("read feature properties");
                return Err(AlgorithmError::Execution(error));
            }
        };

        progress.begin_subtask_with_description("KMeans iteration");
        let result = match computation.compute_with_controls(&points, config, termination) {
            Ok(result) => result,
            Err(error) => {
                progress.end_subtask_with_failure_and_description("KMeans iteration");
                return Err(AlgorithmError::Execution(error));
            }
        };
        progress.log_progress(node_count.saturating_mul(result.restarts as usize));
        progress.end_subtask_with_description("KMeans iteration");

        if config.compute_silhouette {
            progress.begin_subtask_with_description_and_volume("Silhouette", node_count);
            progress.log_progress(node_count);
            progress.end_subtask_with_description("Silhouette");
        }
        progress.end_subtask_with_description("KMeans");

        Ok(KMeansResult {
            execution_time: start.elapsed(),
            ..result
        })
    }
}

fn read_features(
    values: &dyn NodePropertyValues,
    node_count: usize,
    config: &KMeansConfig,
    progress: &mut dyn ProgressTracker,
    termination: &TerminationFlag,
) -> Result<Vec<Vec<f64>>, String> {
    let property = &config.node_property;
    let value_type = values.value_type();
    if !matches!(value_type, ValueType::DoubleArray | ValueType::FloatArray) {
        return Err(format!(
            "node_property '{property}' must be FLOAT_ARRAY or DOUBLE_ARRAY, got {value_type}"
        ));
    }

    let mut points: Vec<Vec<f64>> = Vec::with_capacity(node_count);
    for index in 0..node_count {
        check_running(termination)?;
        let node = MappedNodeId::try_from(index)
            .map_err(|_| format!("node index {index} exceeds the mapped ID domain"))?;
        let point = if value_type == ValueType::DoubleArray {
            values.double_array_value(node.get())
        } else {
            values
                .float_array_value(node.get())
                .map(|array| array.into_iter().map(f64::from).collect())
        }
        .map_err(|error| {
            format!("failed to read node_property '{property}' for node {node}: {error}")
        })?;

        if point.is_empty() || point.iter().any(|value| !value.is_finite()) {
            return Err(format!(
                "node_property '{property}' for node {node} must be a non-empty, finite vector"
            ));
        }
        let dimensions = points.first().map_or(point.len(), Vec::len);
        if point.len() != dimensions {
            return Err(format!(
                "node_property '{property}' dimension mismatch at node {node}: expected {dimensions}, got {}",
                point.len()
            ));
        }
        points.push(point);
        progress.log_progress(1);
    }

    if !config.seed_centroids.is_empty() {
        if config.seed_centroids.len() != config.k {
            return Err(format!(
                "seed_centroids must contain exactly k={} centroids, got {}",
                config.k,
                config.seed_centroids.len()
            ));
        }
        let dimensions = points[0].len();
        for (index, center) in config.seed_centroids.iter().enumerate() {
            if center.len() != dimensions {
                return Err(format!(
                    "seed_centroids[{index}] dimension mismatch: expected {dimensions}, got {}",
                    center.len()
                ));
            }
            if center.iter().any(|value| !value.is_finite()) {
                return Err(format!(
                    "seed_centroids[{index}] must contain finite values"
                ));
            }
        }
    }
    Ok(points)
}
