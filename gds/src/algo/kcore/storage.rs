//! K-Core storage runtime
//!
//! Controller: owns the undirected graph view, drives progress, and delegates
//! stateful work to the computation runtime.

use super::computation::check_running;
use super::spec::{KCoreConfig, KCoreResult};
use super::{KCoreComputationResult, KCoreComputationRuntime};
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use crate::types::graph::Graph;

#[derive(Clone)]
pub struct KCoreStorageRuntime {
    graph: Arc<dyn Graph>,
}

impl KCoreStorageRuntime {
    pub fn new(graph_store: &(impl GraphStoreRead + ?Sized)) -> Result<Self, AlgorithmError> {
        Self::with_types(graph_store, &HashSet::new())
    }

    pub fn for_config(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &KCoreConfig,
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

    pub(crate) fn progress_task(&self) -> LeafTask {
        Tasks::leaf_with_volume("kcore".to_owned(), self.node_count())
    }

    pub(crate) fn execute(
        &self,
        config: &KCoreConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<KCoreResult, AlgorithmError> {
        let start = Instant::now();
        let mut computation = KCoreComputationRuntime::new().concurrency(config.concurrency);
        let result = self.compute_kcore(&mut computation, config, progress, termination)?;
        Ok(KCoreResult {
            core_values: result.core_values,
            degeneracy: result.degeneracy,
            node_count: self.node_count(),
            execution_time: start.elapsed(),
        })
    }

    /// Controller entrypoint: obtains the undirected view, wires progress, and calls computation.
    pub fn compute_kcore(
        &self,
        computation: &mut KCoreComputationRuntime,
        _config: &KCoreConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<KCoreComputationResult, AlgorithmError> {
        check_running(termination_flag).map_err(AlgorithmError::Execution)?;
        let node_count = self.node_count();
        progress_tracker.begin_subtask_with_volume(node_count);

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

        match computation.compute_with_controls(
            node_count,
            neighbors,
            progress_tracker,
            termination_flag,
        ) {
            Ok(result) => {
                progress_tracker.end_subtask();
                Ok(result)
            }
            Err(error) => {
                progress_tracker.end_subtask_with_failure();
                Err(AlgorithmError::Execution(error))
            }
        }
    }
}
