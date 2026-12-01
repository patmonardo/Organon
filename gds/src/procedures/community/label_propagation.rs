//! Label Propagation Facade
//!
//! Community detection by iterative label voting.
//!
//! Parameters (Java GDS aligned):
//! - `concurrency`: number of parallel asynchronous label-update workers.
//! - `max_iterations`: max number of propagation iterations (must be >= 1).
//! - `node_weight_property`: optional node weight property (defaults to 1.0).
//! - `seed_property`: optional seed labels property.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::label_propagation::computation::LabelPropComputationRuntime;
use crate::algo::label_propagation::spec::{
    LabelPropConfig, LabelPropMutateResult, LabelPropMutationSummary, LabelPropResult,
    LabelPropResultBuilder, LabelPropStats,
};
use crate::algo::label_propagation::storage::LabelPropStorageRuntime;
use crate::collections::backends::vec::VecLong;
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::{ProgressTracker, TaskRegistry, Tasks};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::{DefaultGraphStore, GraphStore};
use crate::types::properties::node::DefaultLongNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use crate::types::schema::NodeLabel;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

/// Per-node label assignment row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct LabelPropagationRow<NodeId = u64> {
    pub node_id: NodeId,
    pub label_id: u64,
}

/// Label Propagation algorithm facade.
#[derive(Clone)]
pub struct LabelPropagationFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: LabelPropConfig,
    task_registry: Option<TaskRegistry>,
}

impl<Store: GraphStoreRead + ?Sized> LabelPropagationFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: LabelPropConfig::default(),
            task_registry: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: LabelPropConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            config,
            task_registry: None,
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: LabelPropConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: LabelPropConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    pub fn max_iterations(mut self, max_iterations: u64) -> Self {
        self.config.max_iterations = max_iterations;
        self
    }

    pub fn node_weight_property(mut self, property: &str) -> Self {
        self.config.node_weight_property = Some(property.to_string());
        self
    }

    pub fn seed_property(mut self, property: &str) -> Self {
        self.config.seed_property = Some(property.to_string());
        self
    }

    /// Select relationship types for voting. An empty list selects all types.
    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    /// Use the selected Link column as vote weights. Null weights cast no vote.
    pub fn relationship_weight_property(mut self, property: &str) -> Self {
        self.config.relationship_weight_property = Some(property.to_owned());
        self
    }

    pub fn task_registry(mut self, task_registry: TaskRegistry) -> Self {
        self.task_registry = Some(task_registry);
        self
    }

    fn validate(&self) -> Result<()> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))
    }

    fn compute(&self) -> Result<LabelPropResult> {
        self.validate()?;

        let storage = LabelPropStorageRuntime::for_config(self.graph_store.as_ref(), &self.config)?;
        let node_count = storage.node_count();

        let base_task = Tasks::leaf_with_volume(
            "label_propagation".to_string(),
            node_count.saturating_add(
                storage
                    .graph()
                    .relationship_count()
                    .saturating_mul(self.config.max_iterations as usize),
            ),
        );
        let mut progress_tracker = super::progress_tracker(
            base_task,
            self.config.concurrency,
            self.task_registry.as_ref(),
        );

        let termination_flag = TerminationFlag::running_true();

        self.compute_with_storage_context(&storage, &mut progress_tracker, &termination_flag)
    }

    fn compute_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LabelPropResult> {
        self.validate()?;
        let storage = LabelPropStorageRuntime::for_config(self.graph_store.as_ref(), &self.config)?;
        self.compute_with_storage_context(&storage, progress_tracker, termination_flag)
    }

    fn compute_with_storage_context(
        &self,
        storage: &LabelPropStorageRuntime,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LabelPropResult> {
        let start = Instant::now();
        let node_count = storage.node_count();
        let runtime = LabelPropComputationRuntime::new(node_count, self.config.max_iterations)
            .concurrency(self.config.concurrency);
        let result = storage.compute_label_propagation(
            runtime,
            &self.config,
            progress_tracker,
            termination_flag,
        )?;

        Ok(LabelPropResult {
            labels: result.labels,
            did_converge: result.did_converge,
            ran_iterations: result.ran_iterations,
            node_count,
            execution_time: start.elapsed(),
        })
    }

    /// Stream node IDs and their label IDs as numbers.
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = LabelPropagationRow>>> {
        Ok(Box::new(self.stream_mapped()?.map(|row| {
            LabelPropagationRow {
                node_id: row.node_id.get(),
                label_id: row.label_id,
            }
        })))
    }

    /// Stream mapped node IDs paired with their numeric labels.
    pub fn stream_mapped(
        &self,
    ) -> Result<Box<dyn Iterator<Item = LabelPropagationRow<MappedNodeId>>>> {
        Ok(Box::new(mapped_rows(self.compute()?)))
    }

    pub fn stream_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<LabelPropagationRow>> {
        let result = self.compute_with_context(progress_tracker, termination_flag)?;
        Ok(mapped_rows(result)
            .map(|row| LabelPropagationRow {
                node_id: row.node_id.get(),
                label_id: row.label_id,
            })
            .collect())
    }

    /// Stats mode: yields convergence info + community count.
    pub fn stats(&self) -> Result<LabelPropStats> {
        let result = self.compute()?;
        Ok(LabelPropResultBuilder::new(result).stats())
    }

    pub fn stats_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LabelPropStats> {
        let result = self.compute_with_context(progress_tracker, termination_flag)?;
        Ok(LabelPropResultBuilder::new(result).stats())
    }

    /// Estimate memory usage.
    pub fn estimate_memory(&self) -> Result<MemoryRange> {
        let node_count = self.graph_store.node_count();
        let concurrency = self.config.concurrency.max(1);

        let labels_bytes = node_count.saturating_mul(8);
        let min_vote_tally = 64usize;
        let max_vote_tally = node_count.saturating_mul(16).max(min_vote_tally);

        let base: usize = 64 * 1024;
        let fixed = base.saturating_add(labels_bytes);

        Ok(MemoryRange::of_range(
            fixed.saturating_add(min_vote_tally.saturating_mul(concurrency)),
            fixed.saturating_add(max_vote_tally.saturating_mul(concurrency)),
        ))
    }

    /// Full result: returns the procedure-level Label Propagation result.
    pub fn run(&self) -> Result<LabelPropResult> {
        self.compute()
    }

    pub fn run_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<LabelPropResult> {
        self.compute_with_context(progress_tracker, termination_flag)
    }
}

fn mapped_rows(result: LabelPropResult) -> impl Iterator<Item = LabelPropagationRow<MappedNodeId>> {
    result
        .labels
        .into_iter()
        .enumerate()
        .map(|(index, label_id)| LabelPropagationRow {
            node_id: MappedNodeId::try_from(index)
                .expect("graph node count must fit mapped ID space"),
            label_id,
        })
}

impl LabelPropagationFacade<DefaultGraphStore> {
    /// Mutate mode: writes labels back to the graph store.
    pub fn mutate(self, property_name: &str) -> Result<LabelPropMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;

        let node_count = GraphStoreRead::node_count(self.graph_store.as_ref());
        let nodes_updated = node_count as u64;

        let longs: Vec<i64> = result.labels.into_iter().map(|l| l as i64).collect();
        let backend = VecLong::from(longs);
        let values = DefaultLongNodePropertyValues::from_collection(backend, node_count);
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        let mut new_store = self.graph_store.as_ref().clone();
        let labels_set: HashSet<NodeLabel> = GraphStore::node_labels(&new_store);
        new_store
            .add_node_property(labels_set, property_name.to_string(), values)
            .map_err(|e| {
                AlgorithmError::Execution(format!(
                    "Label Propagation mutate failed to add property: {e}"
                ))
            })?;

        let summary = LabelPropMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: result.execution_time.as_millis() as u64,
        };

        Ok(LabelPropMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode: writes labels to a new graph.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        let res = self.mutate(property_name)?;
        Ok(WriteResult::new(
            res.summary.nodes_updated,
            property_name.to_string(),
            std::time::Duration::from_millis(res.summary.execution_time_ms),
        ))
    }
}
