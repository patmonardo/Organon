//! K1-Coloring storage runtime
//!
//! The algorithm operates over an undirected graph view; storage is a thin adapter
//! that provides neighbor iteration helpers.

use super::spec::{k1coloring_progress_task, K1ColoringConfig, K1ColoringResult};
use super::K1ColoringComputationRuntime;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{ProgressTracker, Task};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use crate::types::graph::Graph;

#[derive(Clone)]
pub struct K1ColoringStorageRuntime {
    graph: Arc<dyn Graph>,
}

impl K1ColoringStorageRuntime {
    pub fn new(graph_store: &(impl GraphStoreRead + ?Sized)) -> Result<Self, AlgorithmError> {
        Self::with_types(graph_store, &HashSet::new())
    }

    pub fn for_config(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &K1ColoringConfig,
    ) -> Result<Self, AlgorithmError> {
        config
            .validate()
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))?;
        let rel_types = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        Self::with_types(graph_store, &rel_types)
    }

    fn with_types(
        graph_store: &(impl GraphStoreRead + ?Sized),
        rel_types: &HashSet<RelationshipType>,
    ) -> Result<Self, AlgorithmError> {
        let graph = graph_store
            .get_graph_with_types_and_orientation(rel_types, Orientation::Undirected)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;
        Ok(Self { graph })
    }

    pub fn graph(&self) -> Arc<dyn Graph> {
        Arc::clone(&self.graph)
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub(crate) fn progress_task(&self, config: &K1ColoringConfig) -> Task {
        k1coloring_progress_task(self.node_count(), config.max_iterations)
    }

    pub(crate) fn execute(
        &self,
        config: &K1ColoringConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<K1ColoringResult, AlgorithmError> {
        let mut computation =
            K1ColoringComputationRuntime::new(self.node_count(), config.max_iterations)
                .concurrency(config.concurrency);
        self.compute_k1coloring(&mut computation, config, progress, termination)
    }

    /// Controller entrypoint: owns graph access, progress/termination, and delegates state to computation.
    pub fn compute_k1coloring(
        &self,
        computation: &mut K1ColoringComputationRuntime,
        _config: &K1ColoringConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<K1ColoringResult, AlgorithmError> {
        let start = Instant::now();
        if !termination_flag.running() {
            return Err(AlgorithmError::Execution("k1coloring terminated".into()));
        }
        let node_count = self.node_count();
        progress_tracker.begin_subtask();

        let neighbors = |node_idx: usize| -> Vec<usize> {
            let node_id = MappedNodeId::try_from(node_idx)
                .expect("graph node count must fit the mapped ID domain");
            self.graph
                .stream_relationships(node_id, 0.0)
                .map(|cursor| cursor.target_id())
                .map(|target| {
                    target
                        .to_usize()
                        .expect("mapped target must fit the dense index domain")
                })
                .collect()
        };

        let run = computation.compute(node_count, neighbors, termination_flag, |step| {
            progress_tracker.log_progress(step.colored.saturating_add(step.validated));
        });

        if !termination_flag.running() {
            progress_tracker.end_subtask_with_failure();
            return Err(AlgorithmError::Execution("k1coloring terminated".into()));
        }

        progress_tracker.end_subtask();

        Ok(K1ColoringResult {
            colors: run.colors,
            ran_iterations: run.ran_iterations,
            did_converge: run.did_converge,
            node_count,
            execution_time: start.elapsed(),
        })
    }
}
