//! SCC Storage Runtime

use super::{SccComputationResult, SccComputationRuntime};
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::time::Instant;

pub struct SccStorageRuntime {
    #[allow(dead_code)]
    concurrency: usize,
}

impl SccStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    /// Compute SCCs for the given graph store using a directed (natural) graph view.
    ///
    /// Returns the per-node component assignment and component count.
    pub fn compute_scc(
        &self,
        computation: &mut SccComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<SccComputationResult, String> {
        self.compute_scc_with_relationship_types(
            computation,
            graph_store,
            &HashSet::new(),
            progress_tracker,
            termination_flag,
        )
    }

    pub fn compute_scc_with_relationship_types(
        &self,
        computation: &mut SccComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        rel_types: &HashSet<RelationshipType>,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<SccComputationResult, String> {
        let start = Instant::now();
        let graph_view = graph_store
            .get_graph_with_types_and_orientation(rel_types, Orientation::Natural)
            .map_err(|e| format!("Failed to obtain graph view: {e}"))?;

        let node_count = graph_view.node_count();
        progress_tracker.begin_subtask_with_volume(node_count);

        let (components, component_count) =
            match computation.compute(graph_view.as_ref(), progress_tracker, termination_flag) {
                Ok(result) => {
                    progress_tracker.end_subtask();
                    result
                }
                Err(error) => {
                    progress_tracker.end_subtask_with_failure();
                    return Err(format!("SCC computation failed: {error}"));
                }
            };

        Ok(SccComputationResult {
            components,
            component_count,
            computation_time_ms: start.elapsed().as_millis() as u64,
        })
    }
}
