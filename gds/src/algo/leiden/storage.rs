//! Builds the undirected graph input and runs the Leiden kernel.

use super::spec::{LeidenConfig, LeidenResult};
use super::{AdjacencyGraph, LeidenComputationRuntime};
use crate::algo::algorithms::community::seed_labels::initial_seed_labels;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph::{Graph, MappedNodeId};
use crate::types::graph_store::GraphStoreRead;
use crate::types::properties::node::NodePropertyValues;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone)]
pub struct LeidenStorageRuntime {
    graph: Arc<dyn Graph>,
    seed_values: Option<Arc<dyn NodePropertyValues>>,
    has_weight_selector: bool,
}

impl LeidenStorageRuntime {
    pub fn new(graph_store: &(impl GraphStoreRead + ?Sized)) -> Result<Self, AlgorithmError> {
        Self::for_config(graph_store, &LeidenConfig::default())
    }

    pub fn for_config(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &LeidenConfig,
    ) -> Result<Self, AlgorithmError> {
        config
            .validate_for_node_count(graph_store.node_count())
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))?;
        let mut rel_types: HashSet<_> = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        let selectors = if let Some(property) = &config.relationship_weight_property {
            if rel_types.is_empty() {
                rel_types = graph_store.relationship_types();
            }
            rel_types
                .iter()
                .map(|kind| (kind.clone(), property.clone()))
                .collect()
        } else {
            HashMap::new()
        };
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(
                &rel_types,
                &selectors,
                Orientation::Undirected,
            )
            .map_err(|error| AlgorithmError::Graph(error.to_string()))?;
        let seed_values = config
            .seed_property
            .as_deref()
            .map(|property| {
                graph_store.node_property_values(property).map_err(|error| {
                    AlgorithmError::Graph(format!("Leiden seed property '{property}': {error}"))
                })
            })
            .transpose()?;
        Ok(Self {
            graph,
            seed_values,
            has_weight_selector: config.relationship_weight_property.is_some(),
        })
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub(crate) fn progress_task(&self, config: &LeidenConfig) -> LeafTask {
        Tasks::leaf_with_volume(
            "leiden".to_owned(),
            self.node_count().saturating_add(config.max_iterations),
        )
    }

    pub(crate) fn execute(
        &self,
        config: &LeidenConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<LeidenResult, AlgorithmError> {
        self.compute_leiden(
            &mut LeidenComputationRuntime::new(),
            config,
            progress,
            termination,
        )
    }

    pub fn compute_leiden(
        &self,
        computation: &mut LeidenComputationRuntime,
        config: &LeidenConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<LeidenResult, AlgorithmError> {
        let start = Instant::now();
        check_running(termination)?;
        config
            .validate_for_node_count(self.node_count())
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))?;

        let seeded_config;
        let config = if let Some(property) = &config.seed_property {
            let values = self.seed_values.as_deref().ok_or_else(|| {
                AlgorithmError::Execution(format!(
                    "Leiden graph view has no seed property '{property}'"
                ))
            })?;
            seeded_config = LeidenConfig {
                seed_communities: Some(initial_seed_labels(
                    self.graph.as_ref(),
                    Some(values),
                    termination,
                )?),
                seed_property: None,
                ..config.clone()
            };
            &seeded_config
        } else {
            config
        };

        progress.begin_subtask_with_volume(self.node_count().saturating_add(config.max_iterations));
        let result = self
            .weighted_input(progress, termination)
            .and_then(|input| {
                computation
                    .compute(&input, config, termination)
                    .map_err(AlgorithmError::Execution)
            });
        match result {
            Ok(result) => {
                progress.log_progress(result.levels);
                progress.end_subtask();
                Ok(LeidenResult {
                    execution_time: start.elapsed(),
                    ..LeidenComputationRuntime::into_result(result)
                })
            }
            Err(error) => {
                progress.end_subtask_with_failure();
                Err(error)
            }
        }
    }

    fn weighted_input(
        &self,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<AdjacencyGraph, AlgorithmError> {
        let node_count = self.node_count();
        let fallback = if self.has_weight_selector { 0.0 } else { 1.0 };
        let mut adjacency = Vec::with_capacity(node_count);
        let mut total_weight = 0.0;
        for index in 0..node_count {
            check_running(termination)?;
            let source =
                MappedNodeId::try_from(index).expect("graph node count must fit mapped ID space");
            let mut neighbors = Vec::new();
            for cursor in self.graph.stream_relationships_weighted(source, fallback) {
                check_running(termination)?;
                let target = cursor.target_id();
                let weight = cursor.weight();
                if !weight.is_finite() || weight < 0.0 {
                    return Err(AlgorithmError::InvalidGraph(format!(
                        "Leiden requires finite non-negative weights, found {weight} on {source} to {target}"
                    )));
                }
                if weight > 0.0 {
                    let target = target
                        .to_usize()
                        .filter(|&index| index < node_count)
                        .ok_or_else(|| {
                            AlgorithmError::InvalidGraph(format!(
                                "mapped target {target} is outside the graph"
                            ))
                        })?;
                    neighbors.push((target, weight));
                    total_weight += weight;
                }
            }
            adjacency.push(neighbors);
            progress.log_progress(1);
        }
        if !total_weight.is_finite() {
            return Err(AlgorithmError::InvalidGraph(
                "Leiden total relationship weight exceeds the finite range".into(),
            ));
        }
        Ok(AdjacencyGraph::new(node_count, adjacency))
    }
}

fn check_running(termination: &TerminationFlag) -> Result<(), AlgorithmError> {
    if termination.running() {
        Ok(())
    } else {
        Err(AlgorithmError::Execution("Leiden terminated".into()))
    }
}
