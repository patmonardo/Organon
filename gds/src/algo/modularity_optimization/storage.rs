use super::spec::{ModularityOptimizationConfig, ModularityOptimizationResult};
use super::{
    modularity_optimization_progress_task, ModularityOptimizationComputationRuntime,
    ModularityOptimizationInput,
};
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{ProgressTracker, Task};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone)]
pub struct ModularityOptimizationStorageRuntime {
    graph: Arc<dyn Graph>,
    use_weights: bool,
}

impl ModularityOptimizationStorageRuntime {
    pub fn new(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &ModularityOptimizationConfig,
    ) -> Result<Self, AlgorithmError> {
        config
            .validate()
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))?;
        let mut rel_types: HashSet<_> = RelationshipType::list_of(&config.relationship_types)
            .into_iter()
            .collect();
        if rel_types.is_empty() && config.relationship_weight_property.is_some() {
            rel_types = graph_store.relationship_types();
        }
        let selectors =
            config
                .relationship_weight_property
                .as_ref()
                .map_or_else(HashMap::new, |name| {
                    rel_types
                        .iter()
                        .map(|kind| (kind.clone(), name.clone()))
                        .collect()
                });
        let graph = graph_store
            .get_graph_with_types_selectors_and_orientation(
                &rel_types,
                &selectors,
                Orientation::Undirected,
            )
            .map_err(|error| AlgorithmError::Graph(error.to_string()))?;

        Ok(Self {
            graph,
            use_weights: config.relationship_weight_property.is_some(),
        })
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn relationship_count(&self) -> usize {
        self.graph.relationship_count()
    }

    pub(crate) fn progress_task(&self, config: &ModularityOptimizationConfig) -> Task {
        modularity_optimization_progress_task(
            self.node_count(),
            self.relationship_count(),
            config.max_iterations,
        )
    }

    pub(crate) fn execute(
        &self,
        config: &ModularityOptimizationConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<ModularityOptimizationResult, AlgorithmError> {
        self.compute_modularity_optimization(
            &mut ModularityOptimizationComputationRuntime::new(),
            config,
            progress,
            termination,
        )
    }

    fn read_input(
        &self,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<ModularityOptimizationInput, AlgorithmError> {
        let node_count = self.node_count();
        let mut adj = vec![Vec::new(); node_count];
        for (index, neighbors) in adj.iter_mut().enumerate() {
            if !termination.running() {
                return Err(AlgorithmError::Execution(
                    "modularity optimization terminated".into(),
                ));
            }
            let node_id = MappedNodeId::try_from(index).map_err(|_| {
                AlgorithmError::Execution(format!(
                    "node index {index} exceeds the mapped ID domain"
                ))
            })?;
            for cursor in self.graph.stream_relationships(node_id, 0.0) {
                let weight = if self.use_weights {
                    cursor.property()
                } else {
                    1.0
                };
                if !weight.is_finite() || weight < 0.0 {
                    return Err(AlgorithmError::Execution(format!(
                        "relationship {node_id}->{} weight must be finite and non-negative, found {weight}",
                        cursor.target_id()
                    )));
                }
                if weight == 0.0 {
                    continue;
                }
                let target = cursor
                    .target_id()
                    .to_usize()
                    .filter(|&target| target < node_count)
                    .ok_or_else(|| {
                        AlgorithmError::Execution(format!(
                            "mapped target {} is outside node count {node_count}",
                            cursor.target_id()
                        ))
                    })?;
                neighbors.push((target, weight));
            }
            progress.log_progress(1);
        }
        Ok(ModularityOptimizationInput::new(node_count, adj))
    }

    pub fn compute_modularity_optimization(
        &self,
        computation: &mut ModularityOptimizationComputationRuntime,
        config: &ModularityOptimizationConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<ModularityOptimizationResult, AlgorithmError> {
        let start = Instant::now();
        progress_tracker.begin_subtask_with_description("ModularityOptimization");
        progress_tracker
            .begin_subtask_with_description_and_volume("initialization", self.node_count());
        let input = match self.read_input(progress_tracker, termination_flag) {
            Ok(input) => {
                progress_tracker.end_subtask_with_description("initialization");
                input
            }
            Err(error) => {
                progress_tracker.end_subtask_with_failure_and_description("initialization");
                return Err(error);
            }
        };

        progress_tracker.begin_subtask_with_description("compute modularity");
        let result = computation
            .compute_with_controls(&input, config, None, termination_flag, |completed| {
                progress_tracker.log_progress(completed);
            })
            .map_err(AlgorithmError::Execution);
        match result {
            Ok(result) => {
                progress_tracker.end_subtask_with_description("compute modularity");
                progress_tracker.end_subtask_with_description("ModularityOptimization");
                Ok(ModularityOptimizationResult {
                    execution_time: start.elapsed(),
                    ..result
                })
            }
            Err(error) => {
                progress_tracker.end_subtask_with_failure_and_description("compute modularity");
                Err(error)
            }
        }
    }
}
