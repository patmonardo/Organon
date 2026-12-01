//! Delta Stepping Facade
//!
//! Single-source shortest paths using the Delta Stepping binning strategy.
//!
//! This facade runs the translated Delta Stepping runtime against a live
//! `DefaultGraphStore`.

use crate::algo::algorithms::pathfinding::PathResult;
use crate::algo::algorithms::Result;
use crate::algo::delta_stepping::{
    DeltaSteppingComputationRuntime, DeltaSteppingConfig, DeltaSteppingMutateResult,
    DeltaSteppingMutationSummary, DeltaSteppingResultBuilder, DeltaSteppingStats,
    DeltaSteppingStorageRuntime, DeltaSteppingWriteSummary,
};
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::task::memory::MemoryRange;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

// Import upgraded systems
use crate::algo::algorithms::pathfinding::PathFindingResult;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{ProgressTracker, TaskProgressTracker, TaskRegistryFactory, Tasks};

/// Delta Stepping algorithm builder - fluent configuration
pub struct DeltaSteppingFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: DeltaSteppingConfig,
    weight_property: Option<String>,
    /// Progress tracking components
    task_registry_factory: Option<Box<dyn TaskRegistryFactory>>,
    user_log_registry_factory: Option<Box<dyn TaskRegistryFactory>>, // Placeholder for now
}

/// Backwards-compatible alias (builder-style naming).
pub type DeltaSteppingBuilder<Store = DefaultGraphStore> = DeltaSteppingFacade<Store>;

impl<Store: GraphStoreRead + ?Sized> DeltaSteppingFacade<Store> {
    /// Create a new Delta Stepping builder bound to a live graph store.
    ///
    /// Defaults:
    /// - source: None (must be set)
    /// - delta: 1.0
    /// - weight_property: none (unweighted: every relationship costs 1.0)
    /// - relationship_types: all types
    /// - direction: "outgoing"
    /// - store_predecessors: true
    /// - concurrency: 4
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: DeltaSteppingConfig::default(),
            weight_property: None,
            task_registry_factory: None,
            user_log_registry_factory: None,
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: DeltaSteppingConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            weight_property: config.weight_property.clone(),
            config,
            task_registry_factory: None,
            user_log_registry_factory: None,
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: DeltaSteppingConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: DeltaSteppingConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.weight_property = config.weight_property.clone();
        self.config = config;
        Ok(self)
    }

    pub fn source(self, source: u64) -> Self {
        self.source_node(MappedNodeId::new(source))
    }

    pub fn source_node(mut self, source: MappedNodeId) -> Self {
        self.config.source_node = source;
        self
    }

    pub fn delta(mut self, delta: f64) -> Self {
        self.config.delta = delta;
        self
    }

    pub fn weight_property(mut self, property: &str) -> Self {
        self.weight_property = Some(property.to_string());
        self.config.weight_property = Some(property.to_string());
        self
    }

    pub fn relationship_types(mut self, relationship_types: Vec<String>) -> Self {
        self.config.relationship_types = relationship_types;
        self
    }

    pub fn direction(mut self, direction: &str) -> Self {
        self.config.direction = direction.to_string();
        self
    }

    pub fn store_predecessors(mut self, enabled: bool) -> Self {
        self.config.store_predecessors = enabled;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// Set task registry factory for progress tracking
    pub fn task_registry_factory(mut self, factory: Box<dyn TaskRegistryFactory>) -> Self {
        self.task_registry_factory = Some(factory);
        self
    }

    /// Set user log registry factory for progress tracking
    pub fn user_log_registry_factory(mut self, factory: Box<dyn TaskRegistryFactory>) -> Self {
        self.user_log_registry_factory = Some(factory);
        self
    }

    fn validate(&self) -> Result<()> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        if self
            .weight_property
            .as_deref()
            .is_some_and(|name| name.trim().is_empty())
        {
            return Err(AlgorithmError::Execution(
                "weight_property cannot be empty".to_string(),
            ));
        }

        Ok(())
    }

    fn compute(self) -> Result<PathFindingResult<MappedNodeId>> {
        let relationship_count = self.graph_store.relationship_count();
        let concurrency = self.config.concurrency;
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("delta_stepping".to_string(), relationship_count),
            concurrency,
        );
        let termination_flag = TerminationFlag::running_true();

        progress_tracker.begin_subtask_with_volume(relationship_count);
        let result = self.compute_with_context(&mut progress_tracker, &termination_flag);
        match result {
            Ok(value) => {
                progress_tracker.end_subtask();
                Ok(value)
            }
            Err(error) => {
                progress_tracker.end_subtask_with_failure();
                Err(error)
            }
        }
    }

    fn compute_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<PathFindingResult<MappedNodeId>> {
        self.validate()?;

        if !termination_flag.running() {
            return Err(AlgorithmError::Execution(
                "Delta-Stepping computation terminated".to_string(),
            ));
        }

        let source_node = self.config.source_node;

        let rel_types: HashSet<RelationshipType> = if self.config.relationship_types.is_empty() {
            self.graph_store.relationship_types()
        } else {
            RelationshipType::list_of(self.config.relationship_types.clone())
                .into_iter()
                .collect()
        };

        let orientation = match self.config.direction.to_ascii_lowercase().as_str() {
            "incoming" => Orientation::Reverse,
            _ => Orientation::Natural,
        };

        let selectors: HashMap<RelationshipType, String> = rel_types
            .iter()
            .filter_map(|t| self.weight_property.clone().map(|name| (t.clone(), name)))
            .collect();

        let graph_view = self
            .graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, orientation)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;

        let mut storage = DeltaSteppingStorageRuntime::new(
            source_node,
            self.config.delta,
            self.config.concurrency,
            self.config.store_predecessors,
        )
        .with_weighted(self.weight_property.is_some());

        let mut computation = DeltaSteppingComputationRuntime::new(
            source_node,
            self.config.delta,
            self.config.concurrency,
            self.config.store_predecessors,
        );

        let start = std::time::Instant::now();
        let result = storage.compute_delta_stepping_with_context(
            &mut computation,
            Some(graph_view.as_ref()),
            0, // The graph view already has the requested orientation.
            progress_tracker,
            termination_flag,
        )?;
        let execution_time = start.elapsed();
        DeltaSteppingResultBuilder::new(result, execution_time).build_mapped_result()
    }

    pub fn stream(self) -> Result<Box<dyn Iterator<Item = PathResult>>> {
        Ok(Box::new(self.stream_mapped()?.map(PathResult::from)))
    }

    /// Return rows with IDs in the input store's mapped node domain.
    pub fn stream_mapped(self) -> Result<Box<dyn Iterator<Item = PathResult<MappedNodeId>>>> {
        let result = self.compute()?;
        Ok(Box::new(result.paths.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<PathResult>> {
        Ok(self
            .stream_mapped_with_context(progress_tracker, termination_flag)?
            .into_iter()
            .map(PathResult::from)
            .collect())
    }

    pub fn stream_mapped_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<PathResult<MappedNodeId>>> {
        Ok(self
            .compute_with_context(progress_tracker, termination_flag)?
            .paths)
    }

    pub fn stats(self) -> Result<DeltaSteppingStats> {
        let result = self.compute()?;
        Ok(Self::stats_from_result(result))
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<DeltaSteppingStats> {
        let result = self.compute_with_context(progress_tracker, termination_flag)?;
        Ok(Self::stats_from_result(result))
    }

    fn stats_from_result(result: PathFindingResult<MappedNodeId>) -> DeltaSteppingStats {
        let computation_time_ms = result
            .metadata
            .additional
            .get("computation_time_ms")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        DeltaSteppingStats {
            paths_found: result.paths.len() as u64,
            computation_time_ms,
            execution_time_ms: result.metadata.execution_time.as_millis() as u64,
        }
    }

    /// Estimate memory requirements for Delta Stepping execution
    ///
    /// Returns a memory range estimate based on bucket storage, distance arrays, and graph overhead.
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();

        // Bucket storage (delta stepping uses bins/buckets)
        let bucket_memory = node_count * 16; // bucket index + node_id

        // Distance array
        let distance_memory = node_count * 8;

        // Predecessor tracking (if enabled)
        let predecessor_memory = if self.config.store_predecessors {
            node_count * 8
        } else {
            0
        };

        // Graph structure overhead
        let avg_degree = 10.0;
        let relationship_count = (node_count as f64 * avg_degree) as usize;
        let graph_overhead = relationship_count * 16;

        let total_memory = bucket_memory + distance_memory + predecessor_memory + graph_overhead;
        let overhead = total_memory / 5;
        MemoryRange::of_range(total_memory, total_memory + overhead)
    }
}

impl DeltaSteppingFacade<DefaultGraphStore> {
    pub fn mutate(self, property_name: &str) -> Result<DeltaSteppingMutateResult> {
        self.validate()?;
        if property_name.is_empty() {
            return Err(AlgorithmError::Execution(
                "property_name cannot be empty".to_string(),
            ));
        }
        let graph_store = Arc::clone(&self.graph_store);
        let result = self.compute()?;
        let paths = result.paths;

        let updated_store = crate::algo::algorithms::pathfinding::build_path_relationship_store(
            graph_store.as_ref(),
            property_name,
            &paths,
        )?;

        let summary = DeltaSteppingMutationSummary {
            nodes_updated: paths.len() as u64,
            property_name: property_name.to_string(),
            execution_time_ms: result.metadata.execution_time.as_millis() as u64,
        };

        Ok(DeltaSteppingMutateResult {
            summary,
            updated_store,
        })
    }

    pub fn write(self, property_name: &str) -> Result<DeltaSteppingWriteSummary> {
        self.validate()?;
        if property_name.is_empty() {
            return Err(AlgorithmError::Execution(
                "property_name cannot be empty".to_string(),
            ));
        }
        let res = self.mutate(property_name)?;
        Ok(DeltaSteppingWriteSummary {
            nodes_written: res.summary.nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: res.summary.execution_time_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::progress::NoopProgressTracker;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn store() -> Arc<DefaultGraphStore> {
        let config = RandomGraphConfig {
            seed: Some(17),
            node_count: 8,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };

        Arc::new(DefaultGraphStore::random(&config).unwrap())
    }

    #[test]
    fn context_execution_honors_pre_terminated_request() {
        let mut progress_tracker = NoopProgressTracker;
        let termination_flag = TerminationFlag::stop_running();

        let result = DeltaSteppingBuilder::new(store())
            .source(0)
            .stream_with_context(&mut progress_tracker, &termination_flag);

        assert!(
            matches!(result, Err(AlgorithmError::Execution(message)) if message.contains("terminated"))
        );
    }

    #[test]
    fn builder_weight_property_syncs_config() {
        let builder = DeltaSteppingBuilder::new(store()).weight_property("cost");

        assert_eq!(builder.weight_property.as_deref(), Some("cost"));
        assert_eq!(builder.config.weight_property.as_deref(), Some("cost"));
    }

    #[test]
    fn spec_config_syncs_weight_property() {
        let raw_config = serde_json::json!({
            "sourceNode": 0,
            "relationshipWeightProperty": "distance",
            "delta": 1.0,
            "concurrency": 4,
            "storePredecessors": true
        });

        let builder = DeltaSteppingBuilder::from_spec_json(store(), &raw_config).unwrap();

        assert_eq!(builder.weight_property.as_deref(), Some("distance"));
        assert_eq!(builder.config.weight_property.as_deref(), Some("distance"));

        let updated = DeltaSteppingConfig {
            weight_property: Some("duration".to_string()),
            ..builder.config.clone()
        };
        let builder = builder.with_spec_config(updated).unwrap();

        assert_eq!(builder.weight_property.as_deref(), Some("duration"));
        assert_eq!(builder.config.weight_property.as_deref(), Some("duration"));
    }

    #[test]
    fn validate_rejects_blank_weight_property() {
        let builder = DeltaSteppingBuilder::new(store()).weight_property("   ");

        assert!(builder.validate().is_err());
    }
}
