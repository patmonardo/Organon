//! Projects the selected Links and runs the search over their stored directions.

use super::computation::check_running;
use super::spec::{ApproxMaxKCutConfig, ApproxMaxKCutResult};
use super::ApproxMaxKCutComputationRuntime;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::{Graph, MappedNodeId};
use crate::types::graph_store::GraphStoreRead;
use crate::types::ValueType;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

#[derive(Debug, Default, Clone)]
pub struct ApproxMaxKCutStorageRuntime;

impl ApproxMaxKCutStorageRuntime {
    pub fn new() -> Self {
        Self
    }

    pub(crate) fn execute(
        &self,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &ApproxMaxKCutConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<ApproxMaxKCutResult, String> {
        self.compute_approx_max_kcut(
            &mut ApproxMaxKCutComputationRuntime::new(config.clone()),
            graph_store,
            config,
            progress,
            termination,
        )
    }

    pub fn compute_approx_max_kcut(
        &self,
        computation: &mut ApproxMaxKCutComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &ApproxMaxKCutConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<ApproxMaxKCutResult, String> {
        let start = Instant::now();
        config
            .validate_for_node_count(graph_store.node_count())
            .map_err(|error| format!("Invalid config: {error}"))?;
        check_running(termination)?;

        let mut rel_types: HashSet<_> = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        let mut selectors = HashMap::new();
        if let Some(property) = &config.relationship_weight_property {
            if rel_types.is_empty() {
                rel_types = graph_store.relationship_types();
            }
            for kind in &rel_types {
                let value_type = graph_store
                    .relationship_property_type(kind, property)
                    .map_err(|error| {
                        format!("failed to load Link weight '{property}' for {kind}: {error}")
                    })?;
                if !matches!(
                    value_type,
                    ValueType::Byte
                        | ValueType::Short
                        | ValueType::Int
                        | ValueType::Long
                        | ValueType::BigInt
                        | ValueType::Float
                        | ValueType::Double
                        | ValueType::Null
                ) {
                    return Err(format!(
                        "Link weight '{property}' for {kind} must be numeric, found {value_type}"
                    ));
                }
                selectors.insert(kind.clone(), property.clone());
            }
        }
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(
                &rel_types,
                &selectors,
                Orientation::Natural,
            )
            .map_err(|error| format!("failed to build graph view: {error}"))?;

        progress.begin_subtask_with_description("ApproxMaxKCut");
        progress.begin_subtask_with_description_and_volume("read adjacency", graph.node_count());
        let adjacency = match read_adjacency(graph.as_ref(), config, progress, termination) {
            Ok(adjacency) => {
                progress.end_subtask_with_description("read adjacency");
                adjacency
            }
            Err(error) => {
                progress.end_subtask_with_failure_and_description("read adjacency");
                return Err(error);
            }
        };

        progress.begin_subtask();
        let result =
            computation.compute_adjacency(adjacency, termination, || progress.log_progress(1));
        match result {
            Ok(result) => {
                progress.end_subtask();
                progress.end_subtask_with_description("ApproxMaxKCut");
                Ok(ApproxMaxKCutResult {
                    execution_time: start.elapsed(),
                    ..result
                })
            }
            Err(error) => {
                progress.end_subtask_with_failure();
                Err(error)
            }
        }
    }
}

fn read_adjacency(
    graph: &dyn Graph,
    config: &ApproxMaxKCutConfig,
    progress: &mut dyn ProgressTracker,
    termination: &TerminationFlag,
) -> Result<Vec<Vec<(usize, f64)>>, String> {
    let has_selector = config.relationship_weight_property.is_some();
    let use_weights = has_selector || config.has_relationship_weight_property;
    let fallback = if config.has_relationship_weight_property && !has_selector {
        graph.default_property_value()
    } else {
        0.0
    };
    let node_count = graph.node_count();
    let mut adjacency = Vec::with_capacity(node_count);
    for index in 0..node_count {
        check_running(termination)?;
        let node = MappedNodeId::try_from(index)
            .map_err(|_| format!("node index {index} exceeds the mapped ID domain"))?;
        let mut neighbors = Vec::with_capacity(graph.degree(node));
        for cursor in graph.stream_relationships(node, fallback) {
            check_running(termination)?;
            let target = cursor.target_id();
            let target = target
                .to_usize()
                .ok_or_else(|| format!("mapped target {target} exceeds the dense index domain"))?;
            let weight = if use_weights { cursor.property() } else { 1.0 };
            neighbors.push((target, weight));
        }
        adjacency.push(neighbors);
        progress.log_progress(1);
    }
    Ok(adjacency)
}
