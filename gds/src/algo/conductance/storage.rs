use super::spec::{ConductanceConfig, ConductanceResult};
use super::ConductanceComputationRuntime;
use crate::config::ValidatedConfig;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph_store::GraphStoreRead;
use crate::types::properties::node::NodePropertyValues;
use crate::types::ValueType;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

pub struct ConductanceStorageRuntime {}

impl ConductanceStorageRuntime {
    pub fn new() -> Self {
        Self {}
    }

    pub(crate) fn execute(
        &self,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &ConductanceConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<ConductanceResult, String> {
        self.compute_conductance(
            &mut ConductanceComputationRuntime::new(),
            graph_store,
            config,
            progress,
            termination,
        )
    }

    pub fn compute_conductance(
        &self,
        computation: &mut ConductanceComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &ConductanceConfig,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<ConductanceResult, String> {
        let start = Instant::now();
        config
            .validate()
            .map_err(|error| format!("Invalid config: {error}"))?;
        if !termination_flag.running() {
            return Err("conductance terminated".into());
        }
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
            .map_err(|e| format!("failed to build graph view: {e}"))?;

        let node_count = graph.node_count();
        if node_count == 0 {
            return Ok(ConductanceResult {
                community_conductances: std::collections::HashMap::new(),
                global_average_conductance: 0.0,
                community_count: 0,
                node_count: 0,
                execution_time: start.elapsed(),
            });
        }

        let community_props: Arc<dyn NodePropertyValues> = graph
            .node_properties(&config.community_property)
            .ok_or_else(|| {
                format!(
                    "Community property '{}' not found",
                    config.community_property
                )
            })?;
        if community_props.value_type() != ValueType::Long {
            return Err(format!(
                "Community property '{}' holds {:?} values; community ids must be integers",
                config.community_property,
                community_props.value_type()
            ));
        }

        // Root task ("Conductance") and its Java-parity subtasks are driven here.
        progress_tracker.begin_subtask_with_description("Conductance");

        progress_tracker
            .begin_subtask_with_description_and_volume("count relationships", node_count);
        let locals =
            match computation.count_relationships(graph, community_props, config, termination_flag)
            {
                Ok(locals) => locals,
                Err(error) => {
                    progress_tracker
                        .end_subtask_with_failure_and_description("count relationships");
                    return Err(error);
                }
            };
        progress_tracker.log_progress(node_count);
        progress_tracker.end_subtask_with_description("count relationships");

        let partition_count = locals.len();
        progress_tracker
            .begin_subtask_with_description_and_volume("accumulate counts", partition_count);
        let counts = computation.accumulate_counts(locals);
        if let Err(error) = counts.validate_volumes() {
            progress_tracker.end_subtask_with_failure_and_description("accumulate counts");
            return Err(error);
        }
        progress_tracker.log_progress(partition_count);
        progress_tracker.end_subtask_with_description("accumulate counts");

        progress_tracker.begin_subtask_with_description_and_volume(
            "perform conductance computations",
            counts.community_count(),
        );
        let mut result = computation.compute_conductances(counts);
        result.node_count = node_count;
        result.execution_time = start.elapsed();
        progress_tracker.log_progress(result.community_count);
        progress_tracker.end_subtask_with_description("perform conductance computations");

        progress_tracker.end_subtask_with_description("Conductance");
        Ok(result)
    }
}

impl Default for ConductanceStorageRuntime {
    fn default() -> Self {
        Self::new()
    }
}
