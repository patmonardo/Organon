use super::computation::{
    compute_filtered_node_similarity, FilteredNodeSimilarityComputationReport,
};
use super::spec::FilteredNodeSimilarityConfig;
use crate::algo::similarity::node_similarity::{
    NodeSimilarityComputationRuntime, NodeSimilarityConfig, NodeSimilarityResult,
    NodeSimilarityStorageRuntime,
};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::NodeLabel;
use crate::task::concurrency::{TerminatedException, TerminationFlag};
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::Arc;

pub struct FilteredNodeSimilarityStorageRuntime {
    inner: NodeSimilarityStorageRuntime,
}

impl FilteredNodeSimilarityStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self {
            inner: NodeSimilarityStorageRuntime::new(concurrency),
        }
    }

    pub(crate) fn progress_task(node_count: usize) -> LeafTask {
        Tasks::leaf_with_volume("filtered_node_similarity".into(), node_count)
    }

    pub(crate) fn execute(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &FilteredNodeSimilarityConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<FilteredNodeSimilarityComputationReport, AlgorithmError> {
        let graph =
            NodeSimilarityStorageRuntime::graph_for_config(graph_store, &config.similarity)?;
        let source_nodes = select_nodes(graph_store, &config.source_labels, "sourceLabels")?;
        let target_nodes = select_nodes(graph_store, &config.target_labels, "targetLabels")?;
        // A filter that is not given selects every node.
        let sources = source_nodes.as_ref();
        let targets = target_nodes.as_ref();

        progress.begin_subtask_with_volume(sources.map_or(graph.node_count(), HashSet::len));
        let result = compute_filtered_node_similarity(
            graph.as_ref(),
            &config.similarity,
            sources,
            targets,
            termination,
            Arc::new(|_| {}),
        );
        match result {
            Ok(report) => {
                progress.log_progress(report.completed_sources);
                progress.end_subtask();
                Ok(report)
            }
            Err(error) => {
                progress.end_subtask_with_failure();
                Err(AlgorithmError::Execution(format!(
                    "Filtered node similarity terminated: {error}"
                )))
            }
        }
    }

    pub fn compute_with_filters_report(
        &self,
        graph: &dyn Graph,
        config: &NodeSimilarityConfig,
        sources: Option<&HashSet<MappedNodeId>>,
        targets: Option<&HashSet<MappedNodeId>>,
        termination: &TerminationFlag,
        on_sources_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<FilteredNodeSimilarityComputationReport, TerminatedException> {
        let node_count = graph.node_count();
        let computation = NodeSimilarityComputationRuntime::new();

        let sources_vec: Vec<MappedNodeId> = if let Some(source_nodes) = sources {
            let mut sources: Vec<MappedNodeId> = source_nodes
                .iter()
                .copied()
                .filter(|id| id.to_usize().is_some_and(|index| index < node_count))
                .collect();
            // A set has no order; scoring sources in id order keeps runs alike.
            sources.sort_unstable();
            sources
        } else {
            (0..node_count)
                .map(|id| {
                    MappedNodeId::try_from(id).expect("graph node count must fit mapped node IDs")
                })
                .collect()
        };

        let target_mask = targets.map(|target_nodes| {
            let mut mask = vec![false; node_count];
            for id in target_nodes {
                if let Some(idx) = id.to_usize().filter(|&idx| idx < node_count) {
                    mask[idx] = true;
                }
            }
            mask
        });

        let report = self.inner.compute_with_filters_report(
            &computation,
            graph,
            config,
            sources_vec,
            target_mask,
            termination,
            on_sources_done,
        )?;

        Ok(FilteredNodeSimilarityComputationReport {
            results: report
                .results
                .into_iter()
                .map(NodeSimilarityResult::from)
                .collect(),
            compared_nodes: report.compared_nodes,
            completed_sources: report.completed_sources,
        })
    }
}

fn select_nodes(
    store: &(impl GraphStoreRead + ?Sized),
    labels: &[NodeLabel],
    parameter: &str,
) -> Result<Option<HashSet<MappedNodeId>>, AlgorithmError> {
    if labels.is_empty() {
        return Ok(None);
    }
    for label in labels {
        if !store.has_node_label(label) {
            return Err(AlgorithmError::Execution(format!(
                "Unknown {parameter} entry '{}'",
                label.name()
            )));
        }
    }
    let labels = labels.iter().cloned().collect();
    let nodes: HashSet<_> = store.nodes().iter_with_labels(&labels).collect();
    if nodes.is_empty() {
        return Err(AlgorithmError::Execution(format!(
            "{parameter} selection is empty"
        )));
    }
    Ok(Some(nodes))
}
