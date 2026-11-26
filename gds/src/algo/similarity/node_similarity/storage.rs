use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::virtual_threads::{Executor, WorkerContext};
use crate::task::concurrency::{Concurrency, TerminatedException, TerminationFlag};
use crate::task::memory::MemoryRange;
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{
    NodeSimilarityComputationReport, NodeSimilarityComputationResult,
    NodeSimilarityComputationRuntime, NodeSimilarityConfig, NodeSimilarityResult,
};

pub struct NodeSimilarityStorageRuntime {
    concurrency: usize,
}

impl NodeSimilarityStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    pub(crate) fn progress_task(node_count: usize) -> LeafTask {
        Tasks::leaf_with_volume("node_similarity".into(), node_count)
    }

    pub(crate) fn graph_for_config(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &NodeSimilarityConfig,
    ) -> Result<Arc<dyn Graph>, AlgorithmError> {
        config
            .validate()
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))?;
        let mut types: HashSet<_> = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        if types.is_empty() {
            types = graph_store.relationship_types();
        }
        let selectors = config.weight_property.as_ref().map_or_else(
            std::collections::HashMap::new,
            |property| {
                types
                    .iter()
                    .map(|kind| (kind.clone(), property.clone()))
                    .collect()
            },
        );
        graph_store
            .get_graph_with_types_selectors_and_orientation(
                &types,
                &selectors,
                Orientation::Natural,
            )
            .map_err(|error| AlgorithmError::InvalidGraph(error.to_string()))
    }

    pub(crate) fn estimate_memory(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &NodeSimilarityConfig,
    ) -> MemoryRange {
        let node_count = graph_store.node_count();
        let relationship_count = graph_store.relationship_count();
        let pair_count = node_count.saturating_mul(config.top_k);
        let results_memory = pair_count.saturating_mul(32);
        let vector_headers = node_count.saturating_mul(2 * std::mem::size_of::<Vec<usize>>());
        let vector_entries = relationship_count.saturating_mul(2 * std::mem::size_of::<usize>());
        let weight_memory = if config.weight_property.is_some() {
            node_count
                .saturating_mul(std::mem::size_of::<Vec<f64>>())
                .saturating_add(relationship_count.saturating_mul(std::mem::size_of::<f64>()))
        } else {
            0
        };

        let total = results_memory
            .saturating_add(vector_headers)
            .saturating_add(vector_entries)
            .saturating_add(weight_memory);
        MemoryRange::of_range(total, total.saturating_add(total / 5))
    }

    pub(crate) fn execute(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &NodeSimilarityConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<NodeSimilarityResult>, Duration, u64), AlgorithmError> {
        let graph = Self::graph_for_config(graph_store, config)?;
        progress.begin_subtask_with_volume(graph.node_count());
        let start = Instant::now();
        let result = Self::new(config.concurrency).compute_report(
            &NodeSimilarityComputationRuntime::new(),
            graph.as_ref(),
            config,
            termination,
            Arc::new(|_| {}),
        );
        match result {
            Ok(report) => {
                progress.log_progress(report.completed_sources);
                progress.end_subtask();
                Ok((
                    report
                        .results
                        .into_iter()
                        .map(NodeSimilarityResult::from)
                        .collect(),
                    start.elapsed(),
                    report.compared_nodes,
                ))
            }
            Err(error) => {
                progress.end_subtask_with_failure();
                Err(AlgorithmError::Execution(format!(
                    "Node similarity terminated: {error}"
                )))
            }
        }
    }

    pub fn compute(
        &self,
        computation: &NodeSimilarityComputationRuntime,
        graph: &dyn Graph,
        config: &super::spec::NodeSimilarityConfig,
        termination: &TerminationFlag,
        on_sources_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<Vec<NodeSimilarityComputationResult>, TerminatedException> {
        Ok(self
            .compute_report(computation, graph, config, termination, on_sources_done)?
            .results)
    }

    pub fn compute_report(
        &self,
        computation: &NodeSimilarityComputationRuntime,
        graph: &dyn Graph,
        config: &super::spec::NodeSimilarityConfig,
        termination: &TerminationFlag,
        on_sources_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<NodeSimilarityComputationReport, TerminatedException> {
        let node_count = graph.node_count();
        let sources: Vec<MappedNodeId> = (0..node_count)
            .map(|node| {
                MappedNodeId::try_from(node).expect("graph node index must fit MappedNodeId")
            })
            .collect();
        self.compute_with_filters_report(
            computation,
            graph,
            config,
            sources,
            None,
            true,
            termination,
            on_sources_done,
        )
    }

    pub fn compute_with_filters<SourceId>(
        &self,
        computation: &NodeSimilarityComputationRuntime,
        graph: &dyn Graph,
        config: &super::spec::NodeSimilarityConfig,
        sources: Vec<SourceId>,
        target_mask: Option<Vec<bool>>,
        enforce_ordering: bool,
        termination: &TerminationFlag,
        on_sources_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<Vec<NodeSimilarityComputationResult>, TerminatedException>
    where
        SourceId: Into<MappedNodeId>,
    {
        Ok(self
            .compute_with_filters_report(
                computation,
                graph,
                config,
                sources,
                target_mask,
                enforce_ordering,
                termination,
                on_sources_done,
            )?
            .results)
    }

    pub fn compute_with_filters_report<SourceId>(
        &self,
        computation: &NodeSimilarityComputationRuntime,
        graph: &dyn Graph,
        config: &super::spec::NodeSimilarityConfig,
        sources: Vec<SourceId>,
        target_mask: Option<Vec<bool>>,
        enforce_ordering: bool,
        termination: &TerminationFlag,
        on_sources_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<NodeSimilarityComputationReport, TerminatedException>
    where
        SourceId: Into<MappedNodeId>,
    {
        if !termination.running() {
            return Err(TerminatedException);
        }

        let sources: Vec<MappedNodeId> = sources.into_iter().map(Into::into).collect();
        let node_count = graph.node_count();
        let metric = Arc::from(config.similarity_metric.create(config.similarity_cutoff));
        let worker_count = self.concurrency.max(1);
        let executor = Executor::new(Concurrency::of(worker_count));

        let use_weights = config.weight_property.is_some();
        let (vectors, weights) =
            build_vectors(graph, node_count, use_weights, &executor, termination)?;
        // Index exactly the outgoing neighborhood vectors used by the metrics.
        let mut reverse = vec![Vec::new(); node_count];
        for (source, neighbors) in vectors.iter().enumerate() {
            if !termination.running() {
                return Err(TerminatedException);
            }
            let source =
                MappedNodeId::try_from(source).expect("graph node index must fit MappedNodeId");
            for &target in neighbors {
                reverse[target].push(source);
            }
        }
        let weights_ref = weights.as_deref();

        let target_mask_ref = target_mask.as_deref();
        let compared_nodes = sources.len() as u64;
        let source_counter = AtomicUsize::new(0);
        let completed_sources = AtomicUsize::new(0);
        let worker_results = WorkerContext::new(Vec::<NodeSimilarityComputationResult>::new);

        executor.scope(termination, |scope| {
            scope.spawn_many(worker_count, |_| {
                worker_results.with(|local| {
                    if !termination.running() {
                        return;
                    }

                    loop {
                        if !termination.running() {
                            break;
                        }

                        let idx = source_counter.fetch_add(1, Ordering::Relaxed);
                        if idx >= sources.len() {
                            break;
                        }

                        let source = sources[idx];
                        let source_index = source
                            .to_usize()
                            .expect("mapped source ID must fit vector storage");
                        let source_vec = &vectors[source_index];

                        if source_vec.is_empty() {
                            (on_sources_done.as_ref())(1);
                            completed_sources.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }

                        let candidates = enumerate_candidates(
                            &reverse,
                            source,
                            source_vec,
                            target_mask_ref,
                            enforce_ordering,
                        );

                        local.extend(computation.score_source_from_candidates(
                            source,
                            candidates,
                            &vectors,
                            weights_ref,
                            &metric,
                            config.top_k,
                        ));

                        (on_sources_done.as_ref())(1);
                        completed_sources.fetch_add(1, Ordering::Relaxed);
                    }
                });
            });
        })?;

        let mut merged = Vec::new();
        for mut part in worker_results.collect() {
            merged.append(&mut part);
        }

        Ok(NodeSimilarityComputationReport {
            results: computation.select_top_n(merged, config.top_n),
            compared_nodes,
            completed_sources: completed_sources.load(Ordering::Relaxed),
        })
    }
}

fn build_vectors(
    graph: &dyn Graph,
    node_count: usize,
    with_weights: bool,
    executor: &Executor,
    termination: &TerminationFlag,
) -> Result<(Vec<Vec<usize>>, Option<Vec<Vec<f64>>>), TerminatedException> {
    // Preserve unit fallback for Links with a missing weight value.
    let rows = executor.parallel_map(0, node_count, termination, |index| {
        let node = MappedNodeId::try_from(index).expect("graph node index must fit MappedNodeId");
        let links = graph.stream_relationships(node, 1.0);
        let target_index = |target: MappedNodeId| {
            target
                .to_usize()
                .expect("mapped target ID must fit vector storage")
        };

        if !with_weights {
            let mut neighbors: Vec<_> = links.map(|link| target_index(link.target_id())).collect();
            neighbors.sort_unstable();
            neighbors.dedup();
            return (neighbors, Vec::new());
        }

        let mut links: Vec<_> = links
            .map(|link| (target_index(link.target_id()), link.property()))
            .collect();
        // Stable ordering preserves a given projection's summation order for parallel Links.
        links.sort_by_key(|&(target, _)| target);
        let mut neighbors = Vec::with_capacity(links.len());
        let mut weights: Vec<f64> = Vec::with_capacity(links.len());
        for (target, weight) in links {
            if neighbors.last() == Some(&target) {
                *weights.last_mut().expect("each neighbor has a weight") += weight;
            } else {
                neighbors.push(target);
                weights.push(weight);
            }
        }
        (neighbors, weights)
    })?;

    if with_weights {
        let (vectors, weights) = rows.into_iter().unzip();
        Ok((vectors, Some(weights)))
    } else {
        Ok((
            rows.into_iter().map(|(neighbors, _)| neighbors).collect(),
            None,
        ))
    }
}

fn enumerate_candidates(
    reverse: &[Vec<MappedNodeId>],
    source: MappedNodeId,
    source_vector: &[usize],
    target_mask: Option<&[bool]>,
    enforce_ordering: bool,
) -> HashSet<MappedNodeId> {
    let mut candidates = HashSet::new();
    for &neighbor in source_vector {
        for &target in &reverse[neighbor] {
            if target == source || (enforce_ordering && target < source) {
                continue;
            }

            if let Some(mask) = target_mask {
                let index = target
                    .to_usize()
                    .expect("mapped target ID must fit target mask storage");
                if !mask.get(index).copied().unwrap_or(false) {
                    continue;
                }
            }
            candidates.insert(target);
        }
    }
    candidates
}
