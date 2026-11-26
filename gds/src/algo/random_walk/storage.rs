//! RandomWalk Storage
//!
//! Supplies neighbors from the graph view and reports computation progress.

use super::computation::{RandomWalkComputationRuntime, RandomWalkResult};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::id_map::MappedNodeId;
use crate::types::graph::Graph;

/// Runs a computation against the supplied graph view.
#[derive(Default)]
pub struct RandomWalkStorageRuntime;

impl RandomWalkStorageRuntime {
    pub fn new() -> Self {
        Self
    }

    pub fn compute_random_walk(
        &self,
        computation: &RandomWalkComputationRuntime,
        graph: &dyn Graph,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<RandomWalkResult, AlgorithmError> {
        let node_count = graph.node_count();
        progress_tracker.begin_subtask_with_volume(node_count);

        let result = computation.compute(node_count, |node| neighbors(graph, node));
        if result.is_ok() {
            progress_tracker.log_progress(node_count);
            progress_tracker.end_subtask();
        } else {
            progress_tracker.end_subtask_with_failure();
        }
        result
    }

    pub fn compute_random_walk_with_concurrency(
        &self,
        computation: &RandomWalkComputationRuntime,
        graph: &dyn Graph,
        progress_tracker: &mut dyn ProgressTracker,
        concurrency: usize,
        termination: &TerminationFlag,
    ) -> Result<RandomWalkResult, AlgorithmError> {
        let node_count = graph.node_count();
        progress_tracker.begin_subtask_with_volume(node_count);

        let result = self.compute_random_walk_with_context(
            computation,
            graph,
            progress_tracker,
            concurrency,
            termination,
        );

        match result {
            Ok(result) => {
                progress_tracker.end_subtask();
                Ok(result)
            }
            Err(err) => {
                progress_tracker.end_subtask_with_failure();
                Err(err)
            }
        }
    }

    pub fn compute_random_walk_with_context(
        &self,
        computation: &RandomWalkComputationRuntime,
        graph: &dyn Graph,
        progress_tracker: &mut dyn ProgressTracker,
        concurrency: usize,
        termination: &TerminationFlag,
    ) -> Result<RandomWalkResult, AlgorithmError> {
        let node_count = graph.node_count();
        let result =
            computation.compute_with_concurrency(node_count, concurrency, termination, |node| {
                neighbors(graph, node)
            })?;
        progress_tracker.log_progress(node_count);
        Ok(result)
    }
}

fn neighbors(graph: &dyn Graph, node: MappedNodeId) -> Vec<MappedNodeId> {
    graph
        .stream_relationships(node, graph.default_property_value())
        .map(|cursor| cursor.target_id())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::Orientation;
    use crate::task::progress::NoopProgressTracker;
    use crate::types::graph_store::DefaultGraphStore;
    use crate::types::graph_store::GraphStore;
    use crate::types::random::RandomGraphConfig;
    use crate::types::random::RandomRelationshipConfig;
    use std::collections::HashSet;

    #[test]
    fn context_computation_honors_pre_terminated_request() {
        let config = RandomGraphConfig {
            seed: Some(23),
            node_count: 4,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        let store = DefaultGraphStore::random(&config).unwrap();
        let graph = store
            .get_graph_with_types_and_orientation(&HashSet::new(), Orientation::Natural)
            .unwrap();
        let storage = RandomWalkStorageRuntime::new();
        let computation = RandomWalkComputationRuntime::new(1, 4, 1.0, 1.0, vec![], 7);
        let mut progress_tracker = NoopProgressTracker;
        let termination = TerminationFlag::stop_running();

        let result = storage.compute_random_walk_with_context(
            &computation,
            graph.as_ref(),
            &mut progress_tracker,
            1,
            &termination,
        );

        assert!(result.is_err());
    }
}
