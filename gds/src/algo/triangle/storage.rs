use super::computation::check_running;
use super::spec::{TriangleConfig, TriangleResult};
use super::TriangleComputationRuntime;
use crate::config::ValidatedConfig;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::time::Instant;

pub struct TriangleStorageRuntime {}

impl TriangleStorageRuntime {
    pub fn new() -> Self {
        Self {}
    }

    pub(crate) fn progress_task(node_count: usize) -> LeafTask {
        Tasks::leaf_with_volume("triangle".to_owned(), node_count)
    }

    pub(crate) fn execute(
        &self,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &TriangleConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<TriangleResult, String> {
        self.compute_triangle(
            &mut TriangleComputationRuntime::new(),
            graph_store,
            config,
            progress,
            termination,
        )
    }

    pub fn compute_triangle(
        &self,
        computation: &mut TriangleComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &TriangleConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<TriangleResult, String> {
        let start = Instant::now();
        config
            .validate()
            .map_err(|error| format!("Invalid config: {error}"))?;
        check_running(termination_flag)?;
        let rel_types = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        let graph = graph_store
            .get_graph_with_types_and_orientation(&rel_types, Orientation::Undirected)
            .map_err(|error| format!("failed to build graph view: {error}"))?;

        let node_count = graph.node_count();
        progress_tracker.begin_subtask_with_volume(node_count);
        let result = (|| {
            let mut adjacency = Vec::with_capacity(node_count);
            for node in 0..node_count {
                check_running(termination_flag)?;
                let node = MappedNodeId::try_from(node)
                    .map_err(|_| format!("node index does not fit mapped ID: {node}"))?;
                let mut neighbors = Vec::with_capacity(graph.degree(node));
                for cursor in graph.stream_relationships(node, 0.0) {
                    check_running(termination_flag)?;
                    let target = cursor.target_id();
                    neighbors.push(target.to_usize().ok_or_else(|| {
                        format!("mapped target {target} exceeds the dense index domain")
                    })?);
                }
                adjacency.push(neighbors);
            }
            computation.compute_adjacency(
                adjacency,
                config.max_degree,
                config.concurrency,
                progress_tracker,
                termination_flag,
            )
        })();
        match result {
            Ok(result) => {
                progress_tracker.end_subtask();
                Ok(TriangleResult {
                    execution_time: start.elapsed(),
                    ..result
                })
            }
            Err(error) => {
                progress_tracker.end_subtask_with_failure();
                Err(error)
            }
        }
    }

    pub fn compute(
        &self,
        computation: &mut TriangleComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &TriangleConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<TriangleResult, String> {
        self.compute_triangle(
            computation,
            graph_store,
            config,
            progress_tracker,
            termination_flag,
        )
    }
}

impl Default for TriangleStorageRuntime {
    fn default() -> Self {
        Self::new()
    }
}
