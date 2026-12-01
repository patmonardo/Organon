use super::computation::check_running;
use super::spec::{ModularityConfig, ModularityResult};
use super::ModularityComputationRuntime;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph::{Graph, MappedNodeId};
use crate::types::graph_store::GraphStoreRead;
use crate::types::ValueType;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone)]
pub struct ModularityStorageRuntime {
    graph: Arc<dyn Graph>,
    has_weight_selector: bool,
}

impl ModularityStorageRuntime {
    pub fn new(graph_store: &(impl GraphStoreRead + ?Sized)) -> Result<Self, AlgorithmError> {
        Self::with_relationship_selection(graph_store, &HashSet::new(), None)
    }

    pub fn for_config(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &ModularityConfig,
    ) -> Result<Self, AlgorithmError> {
        config
            .validate()
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))?;
        let rel_types = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        Self::with_relationship_selection(
            graph_store,
            &rel_types,
            config.relationship_weight_property.as_deref(),
        )
    }

    fn with_relationship_selection(
        graph_store: &(impl GraphStoreRead + ?Sized),
        rel_types: &HashSet<RelationshipType>,
        property: Option<&str>,
    ) -> Result<Self, AlgorithmError> {
        let all_types;
        let rel_types = if rel_types.is_empty() && property.is_some() {
            all_types = graph_store.relationship_types();
            &all_types
        } else {
            rel_types
        };
        let selectors = property.map_or_else(HashMap::new, |name| {
            rel_types
                .iter()
                .map(|kind| (kind.clone(), name.to_owned()))
                .collect()
        });
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(
                rel_types,
                &selectors,
                Orientation::Undirected,
            )
            .map_err(|error| AlgorithmError::Graph(error.to_string()))?;
        Ok(Self {
            graph,
            has_weight_selector: property.is_some(),
        })
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub(crate) fn progress_task(&self) -> LeafTask {
        Tasks::leaf_with_volume("modularity".to_owned(), self.node_count())
    }

    pub(crate) fn execute(
        &self,
        config: &ModularityConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<ModularityResult, AlgorithmError> {
        self.compute_modularity(
            &ModularityComputationRuntime::new(),
            config,
            progress,
            termination,
        )
    }

    pub fn compute_modularity(
        &self,
        computation: &ModularityComputationRuntime,
        config: &ModularityConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<ModularityResult, AlgorithmError> {
        let start = Instant::now();
        check_running(termination_flag)?;
        let node_count = self.node_count();
        if node_count == 0 {
            return Ok(computation.compute(0, |_| None, |_| Vec::new()));
        }

        let community_props = self
            .graph
            .node_properties(&config.community_property)
            .ok_or_else(|| {
                AlgorithmError::Execution(format!(
                    "Community property '{}' not found",
                    config.community_property
                ))
            })?;
        if community_props.value_type() != ValueType::Long {
            return Err(AlgorithmError::Execution(format!(
                "Community property '{}' holds {:?} values; community ids must be integers",
                config.community_property,
                community_props.value_type()
            )));
        }
        let communities: Vec<_> = (0..node_count)
            .map(|index| {
                check_running(termination_flag)?;
                let node = MappedNodeId::try_from(index)
                    .expect("graph node count must fit mapped ID space");
                Ok(community_props
                    .long_value(node.get())
                    .ok()
                    .and_then(|label| u64::try_from(label).ok()))
            })
            .collect::<Result<_, AlgorithmError>>()?;

        let fallback = if self.has_weight_selector { 0.0 } else { 1.0 };
        progress_tracker.begin_subtask_with_volume(node_count);
        let result = computation.compute_with_controls(
            node_count,
            |index| communities[index],
            |index| {
                let node = MappedNodeId::try_from(index)
                    .expect("graph node count must fit mapped ID space");
                self.graph
                    .stream_relationships(node, fallback)
                    .filter_map(|cursor| {
                        cursor
                            .target_id()
                            .to_usize()
                            .map(|target| (target, cursor.property()))
                    })
            },
            termination_flag,
        );
        match result {
            Ok(result) => {
                progress_tracker.log_progress(node_count);
                progress_tracker.end_subtask();
                Ok(ModularityResult {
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
}
