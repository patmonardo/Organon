//! Label Propagation storage runtime

use super::computation::{
    check_running, LabelPropComputationRuntime, LabelPropResult as LabelPropComputationResult,
};
use super::spec::LabelPropConfig;
use crate::algo::algorithms::community::seed_labels::initial_seed_labels;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::properties::node::NodePropertyValues;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::types::graph::Graph;

#[derive(Clone)]
pub struct LabelPropStorageRuntime {
    graph: Arc<dyn Graph>,
    has_weight_selector: bool,
    node_properties: HashMap<String, Arc<dyn NodePropertyValues>>,
}

impl LabelPropStorageRuntime {
    pub fn new(graph_store: &(impl GraphStoreRead + ?Sized)) -> Result<Self, AlgorithmError> {
        Self::with_relationship_selection(graph_store, &HashSet::new(), None)
    }

    pub fn for_config(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &LabelPropConfig,
    ) -> Result<Self, AlgorithmError> {
        let rel_types = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        Self::with_relationship_selection(
            graph_store,
            &rel_types,
            config.relationship_weight_property.as_deref(),
        )
    }

    pub fn with_relationship_selection(
        graph_store: &(impl GraphStoreRead + ?Sized),
        rel_types: &HashSet<RelationshipType>,
        weight_property: Option<&str>,
    ) -> Result<Self, AlgorithmError> {
        let mut node_properties = HashMap::new();
        for key in graph_store.node_property_keys() {
            if let Ok(values) = graph_store.node_property_values(&key) {
                node_properties.insert(key, values);
            }
        }

        let all_types;
        let rel_types = if rel_types.is_empty() && weight_property.is_some() {
            all_types = graph_store.relationship_types();
            &all_types
        } else {
            rel_types
        };
        let selectors = weight_property.map_or_else(HashMap::new, |property| {
            rel_types
                .iter()
                .map(|kind| (kind.clone(), property.to_owned()))
                .collect()
        });
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(
                rel_types,
                &selectors,
                Orientation::Undirected,
            )
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;
        Ok(Self {
            graph,
            has_weight_selector: weight_property.is_some(),
            node_properties,
        })
    }

    pub fn graph(&self) -> Arc<dyn Graph> {
        Arc::clone(&self.graph)
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    /// Controller entrypoint: owns graph access, materializes weights/seeds, wires progress,
    /// enforces termination, and delegates to the pure computation runtime.
    pub fn compute_label_propagation(
        &self,
        computation: LabelPropComputationRuntime,
        config: &LabelPropConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LabelPropComputationResult, AlgorithmError> {
        check_running(termination_flag).map_err(AlgorithmError::Execution)?;
        let node_count = self.graph.node_count();
        if node_count == 0 {
            return Ok(LabelPropComputationResult {
                labels: Vec::new(),
                did_converge: true,
                ran_iterations: 0,
            });
        }

        let weights: Vec<f64> = match &config.node_weight_property {
            Some(key) => {
                let property = self.node_properties.get(key).ok_or_else(|| {
                    AlgorithmError::Execution(format!("node weight property '{key}' not found"))
                })?;
                (0..node_count)
                    .map(|node| {
                        check_running(termination_flag).map_err(AlgorithmError::Execution)?;
                        let weight = property.double_value(node as u64).map_err(|error| {
                            AlgorithmError::Execution(format!(
                                "cannot read node weight property '{key}' for node {node}: {error}"
                            ))
                        })?;
                        if !weight.is_finite() || weight < 0.0 {
                            return Err(AlgorithmError::Execution(format!(
                                "node weight property '{key}' must be finite and non-negative for node {node}, got {weight}"
                            )));
                        }
                        Ok(weight)
                    })
                    .collect::<Result<Vec<_>, AlgorithmError>>()?
            }
            None => vec![1.0; node_count],
        };

        let seeds = self.initial_labels(config.seed_property.as_deref(), termination_flag)?;
        let relationship_volume = self
            .graph
            .relationship_count()
            .saturating_mul(config.max_iterations as usize);
        progress_tracker.begin_subtask_with_volume(node_count.saturating_add(relationship_volume));
        progress_tracker.log_progress(node_count);

        let fallback = if self.has_weight_selector { 0.0 } else { 1.0 };
        let graph = Arc::clone(&self.graph);
        let neighbors = move |node_idx: usize| -> Vec<(usize, f64)> {
            let node_id = MappedNodeId::try_from(node_idx)
                .expect("graph node count must fit the mapped ID domain");
            graph
                .stream_relationships_weighted(node_id, fallback)
                .map(|cursor| (cursor.target_id(), cursor.weight()))
                .map(|(target, weight)| {
                    (
                        target
                            .to_usize()
                            .expect("mapped target must fit the dense index domain"),
                        weight,
                    )
                })
                .collect()
        };

        let result = computation
            .with_weights(weights)
            .with_seeds(seeds)
            .compute_with_controls(
                node_count as u64,
                neighbors,
                progress_tracker,
                termination_flag,
            )
            .map_err(AlgorithmError::Execution);
        if result.is_ok() {
            progress_tracker.end_subtask();
        } else {
            progress_tracker.end_subtask_with_failure();
        }
        result
    }

    fn initial_labels(
        &self,
        seed_property: Option<&str>,
        termination: &TerminationFlag,
    ) -> Result<Vec<u64>, AlgorithmError> {
        let seed_values = seed_property
            .map(|key| {
                self.node_properties.get(key).ok_or_else(|| {
                    AlgorithmError::Execution(format!("seed property '{key}' not found"))
                })
            })
            .transpose()?;
        initial_seed_labels(
            self.graph.as_ref(),
            seed_values.map(Arc::as_ref),
            termination,
        )
    }
}
