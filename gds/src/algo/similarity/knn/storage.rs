use super::metrics::{KnnNodePropertySpec, SimilarityComputer, SimilarityMetric};
use super::spec::{KnnConfig, KnnResultRow};
use super::{KnnComputationResult, KnnComputationRuntime, KnnNnDescentConfig, KnnNnDescentStats};
use crate::ml::core::samplers::RandomWalkSampler;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::virtual_threads::Executor;
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::properties::node::NodePropertyValues;
use rand::{seq::index::sample, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, Default)]
pub enum KnnSamplerType {
    #[serde(rename = "UNIFORM")]
    #[default]
    Uniform,
    #[serde(rename = "RANDOMWALK")]
    RandomWalk,
}

pub struct KnnStorageRuntime {
    concurrency: usize,
}

impl KnnStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    pub(crate) fn progress_task(config: &KnnConfig) -> LeafTask {
        Tasks::leaf_with_volume("knn".to_owned(), config.max_iterations.max(1))
    }

    pub(crate) fn execute(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &KnnConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<KnnResultRow>, KnnNnDescentStats), AlgorithmError> {
        config.validate()?;
        let storage = Self::new(config.concurrency);
        let computation = KnnComputationRuntime::new();
        let sampled_k = config
            .sampled_k
            .unwrap_or_else(|| config.k.div_ceil(2))
            .min(config.k);
        let (results, stats) = if config.node_properties.is_empty() {
            storage.compute_single_with_stats(
                &computation,
                graph_store,
                &config.node_property,
                config.k,
                sampled_k,
                config.max_iterations,
                config.similarity_cutoff,
                config.similarity_metric,
                config.perturbation_rate,
                config.random_joins,
                config.update_threshold,
                config.random_seed,
                config.initial_sampler,
                progress,
                termination,
            )?
        } else {
            storage.compute_multi_with_stats(
                &computation,
                graph_store,
                &config.node_properties,
                config.k,
                sampled_k,
                config.max_iterations,
                config.similarity_cutoff,
                config.perturbation_rate,
                config.random_joins,
                config.update_threshold,
                config.random_seed,
                config.initial_sampler,
                progress,
                termination,
            )?
        };
        Ok((results.into_iter().map(KnnResultRow::from).collect(), stats))
    }

    pub fn compute_single(
        &self,
        computation: &KnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_property: &str,
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        metric: SimilarityMetric,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<KnnComputationResult>, AlgorithmError> {
        Ok(self
            .compute_single_with_stats(
                computation,
                graph_store,
                node_property,
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                metric,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed,
                initial_sampler,
                progress_tracker,
                termination,
            )?
            .0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_single_with_stats(
        &self,
        computation: &KnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_property: &str,
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        metric: SimilarityMetric,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<KnnComputationResult>, KnnNnDescentStats), AlgorithmError> {
        let node_count = graph_store.node_count();
        progress_tracker.begin_subtask_with_volume(max_iterations.max(1));

        let result = (|| {
            let values = graph_store
                .node_property_values(node_property)
                .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;

            let similarity =
                <dyn SimilarityComputer>::of_property_values(node_property, values, metric)
                    .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;

            let initial_neighbors = Self::build_initial_neighbors(
                graph_store,
                node_count,
                k,
                initial_sampler,
                random_seed.unwrap_or(0),
                None,
                None,
            );

            let cfg = KnnNnDescentConfig {
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed: random_seed.unwrap_or(0),
            };

            let executor = Executor::new(Concurrency::of(self.concurrency.max(1)));
            computation
                .compute_nn_descent(
                    node_count,
                    initial_neighbors,
                    cfg,
                    similarity,
                    None,
                    None,
                    &executor,
                    termination,
                )
                .map_err(|e| AlgorithmError::Execution(format!("KNN terminated: {e}")))
        })();

        match result {
            Ok(value) => {
                progress_tracker.log_progress(value.1.ran_iterations.max(1));
                progress_tracker.end_subtask();
                Ok(value)
            }
            Err(e) => {
                progress_tracker.end_subtask_with_failure();
                Err(e)
            }
        }
    }

    pub fn compute_multi(
        &self,
        computation: &KnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_properties: &[KnnNodePropertySpec],
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<KnnComputationResult>, AlgorithmError> {
        Ok(self
            .compute_multi_with_stats(
                computation,
                graph_store,
                node_properties,
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed,
                initial_sampler,
                progress_tracker,
                termination,
            )?
            .0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_multi_with_stats(
        &self,
        computation: &KnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_properties: &[KnnNodePropertySpec],
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<KnnComputationResult>, KnnNnDescentStats), AlgorithmError> {
        let node_count = graph_store.node_count();
        progress_tracker.begin_subtask_with_volume(max_iterations.max(1));

        let result = (|| {
            if node_properties.is_empty() {
                return Err(AlgorithmError::InvalidGraph(
                    "Missing `node_properties`".to_string(),
                ));
            }

            let mut props: Vec<(String, Arc<dyn NodePropertyValues>, SimilarityMetric)> =
                Vec::with_capacity(node_properties.len());

            for spec in node_properties {
                let name = spec.name.trim();
                if name.is_empty() {
                    return Err(AlgorithmError::InvalidGraph(
                        "`node_properties` contains an empty property name".to_string(),
                    ));
                }
                let values = graph_store
                    .node_property_values(name)
                    .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;
                props.push((name.to_string(), values, spec.metric));
            }

            let similarity = <dyn SimilarityComputer>::of_properties(props)
                .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;

            let initial_neighbors = Self::build_initial_neighbors(
                graph_store,
                node_count,
                k,
                initial_sampler,
                random_seed.unwrap_or(0),
                None,
                None,
            );

            let cfg = KnnNnDescentConfig {
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed: random_seed.unwrap_or(0),
            };

            let executor = Executor::new(Concurrency::of(self.concurrency.max(1)));
            computation
                .compute_nn_descent(
                    node_count,
                    initial_neighbors,
                    cfg,
                    similarity,
                    None,
                    None,
                    &executor,
                    termination,
                )
                .map_err(|e| AlgorithmError::Execution(format!("KNN terminated: {e}")))
        })();

        match result {
            Ok(value) => {
                progress_tracker.log_progress(value.1.ran_iterations.max(1));
                progress_tracker.end_subtask();
                Ok(value)
            }
            Err(e) => {
                progress_tracker.end_subtask_with_failure();
                Err(e)
            }
        }
    }

    pub(crate) fn build_initial_neighbors(
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_count: usize,
        k: usize,
        sampler: KnnSamplerType,
        random_seed: u64,
        source_allowed: Option<Arc<Vec<bool>>>,
        target_allowed: Option<Arc<Vec<bool>>>,
    ) -> Vec<Vec<u64>> {
        let target_indices = target_allowed.as_deref().map(|mask| {
            mask.iter()
                .take(node_count)
                .enumerate()
                .filter_map(|(index, &allowed)| allowed.then_some(index))
                .collect::<Vec<_>>()
        });
        let bounded_k = k
            .min(node_count.saturating_sub(1))
            .min(target_indices.as_ref().map_or(node_count, Vec::len));
        if bounded_k == 0 {
            return vec![Vec::new(); node_count];
        }

        let sample_targets = |source, desired, seed| {
            if let Some(indices) = &target_indices {
                sample_candidate_indices(
                    indices.len(),
                    indices.binary_search(&source).ok(),
                    desired,
                    seed,
                    source as u64,
                )
                .map(|offset| indices[offset] as u64)
                .collect()
            } else {
                sample_uniform_neighbors(node_count, source as u64, desired, seed)
            }
        };

        match sampler {
            KnnSamplerType::Uniform => (0..node_count)
                .map(|source| {
                    if let Some(allowed) = source_allowed.as_ref() {
                        if !allowed[source] {
                            return Vec::new();
                        }
                    }
                    sample_targets(source, bounded_k, random_seed)
                })
                .collect(),
            KnnSamplerType::RandomWalk => {
                let graph = graph_store.get_graph();
                let mut walker = RandomWalkSampler::create(
                    Arc::clone(&graph),
                    |node| graph.degree(MappedNodeId::new(node)) as f64,
                    // Java uses 3*k walk length multiplier.
                    bounded_k.saturating_mul(3),
                    // Heuristic defaults inspired by the Java implementation.
                    0.4,
                    0.6,
                    random_seed,
                );

                (0..node_count)
                    .map(|source| {
                        if let Some(allowed) = source_allowed.as_ref() {
                            if !allowed[source] {
                                return Vec::new();
                            }
                        }

                        walker.prepare_for_new_node(source as u64);
                        let walk = walker.walk(source as u64);

                        let mut out: Vec<u64> = Vec::with_capacity(bounded_k);
                        let mut seen = std::collections::HashSet::new();
                        for v in walk {
                            if v == source as u64 {
                                continue;
                            }
                            if let Some(allowed) = target_allowed.as_ref() {
                                if !allowed.get(v as usize).copied().unwrap_or(false) {
                                    continue;
                                }
                            }
                            if seen.insert(v) {
                                out.push(v);
                                if out.len() == bounded_k {
                                    break;
                                }
                            }
                        }

                        if out.len() < bounded_k {
                            // Fill from uniform samples if the walk was too short / had duplicates.
                            // At most `out.len()` uniformly sampled candidates can already be in the walk.
                            for target in sample_targets(
                                source,
                                bounded_k,
                                random_seed.wrapping_add(source as u64),
                            ) {
                                if seen.insert(target) {
                                    out.push(target);
                                    if out.len() == bounded_k {
                                        break;
                                    }
                                }
                            }
                        }

                        out
                    })
                    .collect()
            }
        }
    }
}

pub(crate) fn sample_uniform_neighbors(
    node_count: usize,
    source: u64,
    desired: usize,
    seed: u64,
) -> Vec<u64> {
    if node_count <= 1 || desired == 0 {
        return Vec::new();
    }

    let source_index =
        usize::try_from(source).expect("sample source must fit the dense index domain");
    sample_candidate_indices(node_count, Some(source_index), desired, seed, source)
        .map(|index| index as u64)
        .collect()
}

fn sample_candidate_indices(
    pool_len: usize,
    excluded: Option<usize>,
    desired: usize,
    seed: u64,
    source: u64,
) -> impl Iterator<Item = usize> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ source.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let candidate_count = pool_len - usize::from(excluded.is_some());
    sample(&mut rng, candidate_count, desired.min(candidate_count))
        .into_iter()
        .map(move |index| index + usize::from(excluded.is_some_and(|excluded| index >= excluded)))
}

#[cfg(test)]
mod tests {
    use super::sample_uniform_neighbors;

    #[test]
    fn uniform_sampler_can_return_every_other_node() {
        let mut sampled = sample_uniform_neighbors(4, 1, 8, 7);
        sampled.sort_unstable();
        assert_eq!(sampled, [0, 2, 3]);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn uniform_sampler_reaches_indices_above_u32() {
        let sampled = sample_uniform_neighbors(1usize << 36, 0, 4, 7);
        assert!(sampled.iter().any(|&node| node > u64::from(u32::MAX)));
    }
}
