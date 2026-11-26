//! WCC Storage Runtime

use super::{WccComputationResult, WccComputationRuntime};
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph_store::GraphStoreRead;
use std::collections::{HashMap, HashSet};

pub struct WccStorageRuntime {
    #[allow(dead_code)]
    concurrency: usize,
}

impl WccStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    /// Compute WCC given a graph store. Uses a directed (natural) view; WCC unions
    /// endpoints so results correspond to weak connectivity.
    pub fn compute_wcc(
        &self,
        computation: &mut WccComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<WccComputationResult, String> {
        self.compute_wcc_with_selection(
            computation,
            graph_store,
            &HashSet::new(),
            None,
            progress_tracker,
            termination_flag,
        )
    }

    pub fn compute_wcc_with_selection(
        &self,
        computation: &mut WccComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        rel_types: &HashSet<RelationshipType>,
        weight_property: Option<&str>,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<WccComputationResult, String> {
        let all_types;
        let rel_types = if rel_types.is_empty() && weight_property.is_some() {
            all_types = graph_store.relationship_types();
            &all_types
        } else {
            rel_types
        };
        let selectors: HashMap<_, _> = match weight_property {
            Some(property) => rel_types
                .iter()
                .map(|kind| (kind.clone(), property.to_owned()))
                .collect(),
            None => HashMap::new(),
        };
        let graph_view = graph_store
            .get_graph_with_types_selectors_and_orientation(
                rel_types,
                &selectors,
                Orientation::Natural,
            )
            .map_err(|e| format!("Failed to obtain graph view: {e}"))?;

        progress_tracker.begin_subtask_with_volume(graph_view.relationship_count());
        let result = computation.compute(graph_view.as_ref(), progress_tracker, termination_flag);
        if result.is_ok() {
            progress_tracker.end_subtask();
        } else {
            progress_tracker.end_subtask_with_failure();
        }
        result.map_err(|e| format!("WCC computation failed: {e}"))
    }
}
