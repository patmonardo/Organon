use crate::algo::algorithms::community::seed_labels::initial_seed_labels;
use crate::algo::modularity_optimization::ModularityOptimizationInput;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::properties::node::NodePropertyValues;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

use super::spec::{LouvainConfig, LouvainResult};
use super::LouvainComputationRuntime;

#[derive(Clone)]
pub struct LouvainStorageRuntime {
    graph: Arc<dyn Graph>,
    has_weight_selector: bool,
    node_properties: HashMap<String, Arc<dyn NodePropertyValues>>,
    #[allow(dead_code)]
    concurrency: usize,
}

impl LouvainStorageRuntime {
    pub fn new(
        graph_store: &(impl GraphStoreRead + ?Sized),
        concurrency: usize,
    ) -> Result<Self, AlgorithmError> {
        Self::with_relationship_selection(graph_store, &HashSet::new(), None, concurrency)
    }

    pub fn for_config(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &LouvainConfig,
    ) -> Result<Self, AlgorithmError> {
        let rel_types = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        Self::with_relationship_selection(
            graph_store,
            &rel_types,
            config.relationship_weight_property.as_deref(),
            config.concurrency,
        )
    }

    fn with_relationship_selection(
        graph_store: &(impl GraphStoreRead + ?Sized),
        rel_types: &HashSet<RelationshipType>,
        weight_property: Option<&str>,
        concurrency: usize,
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
            concurrency,
        })
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn compute_louvain(
        &self,
        computation: &mut LouvainComputationRuntime,
        config: &LouvainConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LouvainResult, AlgorithmError> {
        if !termination_flag.running() {
            return Err(AlgorithmError::Execution("Louvain terminated".into()));
        }
        let node_count = self.graph.node_count();
        if node_count == 0 {
            return Ok(LouvainResult {
                data: Vec::new(),
                ran_levels: 0,
                modularities: Vec::new(),
                modularity: 0.0,
                intermediate_communities: config.include_intermediate_communities.then(Vec::new),
                node_count: 0,
                execution_time: std::time::Duration::default(),
            });
        }

        let seed_mapping = self.seed_mapping(config, termination_flag)?;

        progress_tracker.begin_subtask_with_volume(node_count.saturating_add(config.max_levels));
        let result = (|| {
            let input = self.weighted_input(progress_tracker, termination_flag)?;
            *computation = std::mem::take(computation).with_config(config);
            computation
                .compute_with_controls(
                    &input,
                    config,
                    seed_mapping
                        .as_ref()
                        .map(|mapping| mapping.assignments.as_slice()),
                    seed_mapping
                        .as_ref()
                        .map(|mapping| mapping.external_ids.as_slice()),
                    termination_flag,
                    || progress_tracker.log_progress(1),
                )
                .map_err(AlgorithmError::Execution)
        })();
        if result.is_ok() {
            progress_tracker.end_subtask();
        } else {
            progress_tracker.end_subtask_with_failure();
        }
        result
    }

    fn weighted_input(
        &self,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<ModularityOptimizationInput, AlgorithmError> {
        let node_count = self.node_count();
        let fallback = if self.has_weight_selector { 0.0 } else { 1.0 };
        let mut adjacency = Vec::with_capacity(node_count);
        let mut total_weight = 0.0_f64;
        for index in 0..node_count {
            if !termination.running() {
                return Err(AlgorithmError::Execution("Louvain terminated".into()));
            }
            let source =
                MappedNodeId::try_from(index).expect("graph node count must fit mapped ID space");
            let mut neighbors = Vec::new();
            for cursor in self.graph.stream_relationships_weighted(source, fallback) {
                if !termination.running() {
                    return Err(AlgorithmError::Execution("Louvain terminated".into()));
                }
                let target = cursor.target_id();
                let weight = cursor.weight();
                if !weight.is_finite() || weight < 0.0 {
                    return Err(AlgorithmError::InvalidGraph(format!(
                        "Louvain requires finite non-negative weights, found {weight} on {source} to {target}"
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
                    total_weight += weight;
                    neighbors.push((target, weight));
                }
            }
            progress.log_progress(1);
            adjacency.push(neighbors);
        }
        if !total_weight.is_finite() {
            return Err(AlgorithmError::InvalidGraph(
                "Louvain total relationship weight exceeds the finite range".into(),
            ));
        }
        Ok(ModularityOptimizationInput::new(node_count, adjacency))
    }

    fn seed_mapping(
        &self,
        config: &LouvainConfig,
        termination_flag: &TerminationFlag,
    ) -> Result<Option<SeedMapping>, AlgorithmError> {
        let Some(property_name) = &config.seed_property else {
            return Ok(None);
        };
        let values = self.node_properties.get(property_name).ok_or_else(|| {
            AlgorithmError::Execution(format!("Seed property `{property_name}` does not exist"))
        })?;

        let seeds =
            initial_seed_labels(self.graph.as_ref(), Some(values.as_ref()), termination_flag)?;
        let mut internal_by_external = HashMap::new();
        let mut external_ids = Vec::new();
        let mut assignments = Vec::with_capacity(seeds.len());
        for external in seeds {
            let next_id = internal_by_external.len() as u64;
            let internal = *internal_by_external.entry(external).or_insert_with(|| {
                external_ids.push(external);
                next_id
            });
            assignments.push(internal);
        }

        Ok(Some(SeedMapping {
            assignments,
            external_ids,
        }))
    }
}

struct SeedMapping {
    assignments: Vec<u64>,
    external_ids: Vec<u64>,
}
