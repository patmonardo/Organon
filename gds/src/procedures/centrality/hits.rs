//! HITS Facade - Bidirectional Pregel implementation

use crate::algo::algorithms::{CentralityScore, Result};
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::hits::{
    computation::HitsComputationRuntime, hits_progress_task, HitsCentralityMutateResult,
    HitsCentralityMutationSummary, HitsCentralityStats, HitsConfig, HitsResult, HitsResultBuilder,
    HitsStorageRuntime,
};
use crate::collections::backends::vec::VecDouble;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::RelationshipType;
use crate::task::concurrency::Concurrency;
use crate::task::memory::MemoryRange;
use crate::task::progress::{
    EmptyTaskRegistryFactory, JobId, ProgressTracker, TaskProgressTracker, TaskRegistryFactory,
};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::{DefaultGraphStore, GraphStore, GraphStoreRead};
use crate::types::properties::node::DefaultDoubleNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use crate::types::schema::NodeLabel;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

/// HITS centrality facade/builder bound to a live graph store.
#[derive(Clone)]
pub struct HitsCentralityFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: HitsConfig,
    task_registry: Arc<dyn TaskRegistryFactory>,
}

/// Hub and authority scores for a node in the projected graph.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct HitsCentralityRow {
    pub node_id: MappedNodeId,
    pub hub_score: f64,
    pub authority_score: f64,
}

impl<Store: GraphStoreRead + ?Sized> HitsCentralityFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: HitsConfig::default(),
            task_registry: Arc::new(EmptyTaskRegistryFactory),
        }
    }

    /// Create a facade using the spec.rs config model.
    pub fn from_spec_config(graph_store: Arc<Store>, config: HitsConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;

        Ok(Self {
            graph_store,
            config,
            task_registry: Arc::new(EmptyTaskRegistryFactory),
        })
    }

    /// Parse JSON into spec.rs config and return a configured facade.
    pub fn from_spec_json(graph_store: Arc<Store>, raw_config: &serde_json::Value) -> Result<Self> {
        let parsed: HitsConfig = serde_json::from_value(raw_config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        Self::from_spec_config(graph_store, parsed)
    }

    /// Apply a spec.rs config onto an existing facade.
    pub fn with_spec_config(mut self, config: HitsConfig) -> Result<Self> {
        config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))?;
        self.config = config;
        Ok(self)
    }

    /// Set maximum number of iterations
    pub fn max_iterations(mut self, max_iterations: usize) -> Self {
        self.config.max_iterations = max_iterations;
        self
    }

    /// Set convergence tolerance
    pub fn tolerance(mut self, tolerance: f64) -> Self {
        self.config.tolerance = tolerance;
        self
    }

    /// Select the relationship types to traverse. An empty list selects all types.
    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    /// Set concurrency level for parallel computation.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    /// Set the public Pregel hub score property name.
    pub fn hub_property(mut self, property_name: impl Into<String>) -> Self {
        self.config.hub_property = property_name.into();
        self
    }

    /// Set the public Pregel authority score property name.
    pub fn auth_property(mut self, property_name: impl Into<String>) -> Self {
        self.config.auth_property = property_name.into();
        self
    }

    /// Set the task registry factory for progress tracking and concurrency control.
    pub fn task_registry(mut self, task_registry: Arc<dyn TaskRegistryFactory>) -> Self {
        self.task_registry = task_registry;
        self
    }

    /// Compatibility alias for older builder call sites; prefer `task_registry`.
    pub fn task_registry_factory(mut self, factory: Box<dyn TaskRegistryFactory>) -> Self {
        self.task_registry = factory.into();
        self
    }

    /// Kept for compatibility with older pathfinding-style builders.
    pub fn user_log_registry_factory(self, _factory: Box<dyn TaskRegistryFactory>) -> Self {
        self
    }

    /// Validate the facade configuration.
    ///
    /// # Returns
    /// Ok(()) if configuration is valid, Err otherwise
    ///
    /// # Errors
    /// Returns an error if concurrency is not positive
    pub fn validate(&self) -> Result<()> {
        self.config
            .validate()
            .map_err(|e| AlgorithmError::Execution(format!("Invalid config: {e}")))
    }

    fn compute(&self) -> Result<HitsResult> {
        self.validate()?;
        let start = Instant::now();

        let rel_types = RelationshipType::list_of(&self.config.relationship_types)
            .into_iter()
            .collect();
        let storage =
            HitsStorageRuntime::with_relationship_types(self.graph_store.as_ref(), &rel_types)?;
        let node_count = storage.graph().node_count();
        let computation = HitsComputationRuntime::with_properties(
            self.config.tolerance,
            self.config.hub_property.clone(),
            self.config.auth_property.clone(),
        );
        let concurrency = Concurrency::of(self.config.concurrency.max(1));

        let mut progress_tracker = TaskProgressTracker::with_registry(
            hits_progress_task(node_count, self.config.max_iterations)
                .base()
                .clone(),
            concurrency,
            JobId::new(),
            self.task_registry.as_ref(),
        );
        progress_tracker.begin_subtask_with_volume(self.config.max_iterations);

        let result = storage.run(
            &computation,
            self.config.max_iterations,
            concurrency,
            &mut progress_tracker,
        );
        progress_tracker.end_subtask();

        Ok(HitsResult {
            hub_scores: result.hub_scores,
            authority_scores: result.authority_scores,
            hub_property: self.config.hub_property.clone(),
            auth_property: self.config.auth_property.clone(),
            node_count,
            iterations: result.iterations_ran,
            converged: result.did_converge,
            execution_time: start.elapsed(),
        })
    }

    /// Stream mode: Get HITS scores for each node
    ///
    /// Returns an iterator over (node_id, score) tuples.
    /// Note: HITS produces two scores per node (hub and authority).
    /// This returns hub scores. Use `stream_mapped()` for both scores keyed by node ID.
    ///
    /// ## Example
    /// ```rust,no_run
    /// # use std::sync::Arc;
    /// # use gds::types::graph_store::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::HitsCentralityFacade;
    /// let results = HitsCentralityFacade::new(graph).stream()?.collect::<Vec<_>>();
    /// ```
    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = CentralityScore>>> {
        let result = self.compute()?;
        let iter = result
            .hub_scores
            .into_iter()
            .enumerate()
            .map(|(node_id, score)| CentralityScore {
                node_id: node_id as u64,
                score,
            });
        Ok(Box::new(iter))
    }

    /// Stream both scores with graph-local mapped node IDs.
    pub fn stream_mapped(&self) -> Result<Box<dyn Iterator<Item = HitsCentralityRow>>> {
        let result = self.compute()?;
        let rows = result
            .hub_scores
            .into_iter()
            .zip(result.authority_scores)
            .enumerate()
            .map(|(index, (hub_score, authority_score))| HitsCentralityRow {
                node_id: MappedNodeId::try_from(index)
                    .expect("graph node count must fit mapped ID space"),
                hub_score,
                authority_score,
            });
        Ok(Box::new(rows))
    }

    /// Stats mode: Get aggregated statistics
    ///
    /// Returns iteration count, convergence status, and execution time.
    ///
    /// ## Example
    /// ```rust,no_run
    /// # use std::sync::Arc;
    /// # use gds::types::graph_store::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::HitsCentralityFacade;
    /// let stats = HitsCentralityFacade::new(graph).stats()?;
    /// println!("Converged in {} iterations", stats.iterations);
    /// ```
    pub fn stats(&self) -> Result<HitsCentralityStats> {
        let result = self.compute()?;
        Ok(HitsResultBuilder::new(result).stats())
    }

    /// Run the algorithm and return hub and authority scores
    pub fn run(&self) -> Result<(Vec<f64>, Vec<f64>)> {
        let result = self.compute()?;
        Ok((result.hub_scores, result.authority_scores))
    }

    /// Estimate memory requirements for HITS computation.
    ///
    /// # Returns
    /// Memory range estimate (min/max bytes)
    ///
    /// # Example
    /// ```ignore
    /// # use std::sync::Arc;
    /// # use gds::types::graph_store::DefaultGraphStore;
    /// # let graph = Arc::new(DefaultGraphStore::empty());
    /// # use gds::procedures::centrality::HitsCentralityFacade;
    /// let facade = HitsCentralityFacade::new(graph);
    /// let memory = facade.estimate_memory();
    /// println!("Will use between {} and {} bytes", memory.min(), memory.max());
    /// ```
    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();
        let concurrency = self.config.concurrency.max(1);

        let public_scores_memory = node_count
            .saturating_mul(std::mem::size_of::<f64>())
            .saturating_mul(2);
        let rust_pregel_state_memory = node_count
            .saturating_mul(std::mem::size_of::<f64>())
            .saturating_mul(7);
        let vote_bits_memory = node_count.saturating_add(7) / 8;
        let sync_queue_memory = node_count
            .saturating_mul(std::mem::size_of::<f64>())
            .saturating_mul(concurrency);
        let executor_overhead = concurrency.saturating_mul(64 * 1024);

        let total_memory = public_scores_memory
            .saturating_add(public_scores_memory) // Previous scores used to check convergence.
            .saturating_add(rust_pregel_state_memory)
            .saturating_add(vote_bits_memory)
            .saturating_add(sync_queue_memory)
            .saturating_add(executor_overhead);
        let total_with_overhead = total_memory.saturating_add(total_memory / 5);

        MemoryRange::of_range(total_memory, total_with_overhead)
    }
}

impl HitsCentralityFacade<DefaultGraphStore> {
    /// Mutate mode: Compute and store as node property.
    pub fn mutate(self, property_name: &str) -> Result<HitsCentralityMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let result = self.compute()?;
        let hub_scores = result.hub_scores.clone();
        let nodes_updated = hub_scores.len() as u64;
        let node_count = hub_scores.len();
        let backend = VecDouble::from(hub_scores);
        let values = DefaultDoubleNodePropertyValues::from_collection(backend, node_count);
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        let mut new_store = self.graph_store.as_ref().clone();
        let labels: HashSet<NodeLabel> = GraphStore::node_labels(&new_store);
        new_store
            .add_node_property(labels, property_name.to_string(), values)
            .map_err(|e| {
                AlgorithmError::Execution(format!("HITS mutate failed to add property: {e}"))
            })?;

        let summary = HitsCentralityMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: result.execution_time.as_millis() as u64,
        };

        Ok(HitsCentralityMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    /// Write mode: Compute scores and return write summary.
    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;
        let result = self.compute()?;
        let nodes_written = result.hub_scores.len() as u64;

        Ok(WriteResult::new(
            nodes_written,
            property_name.to_string(),
            result.execution_time,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::properties::PropertyValues;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn store() -> Arc<DefaultGraphStore> {
        let config = RandomGraphConfig {
            seed: Some(11),
            node_count: 6,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        Arc::new(DefaultGraphStore::random(&config).unwrap())
    }

    #[test]
    fn mutate_adds_hub_property() {
        let facade = HitsCentralityFacade::new(store());
        let result = facade.mutate("hits_hub").unwrap();

        let values =
            GraphStoreRead::node_property_values(result.updated_store.as_ref(), "hits_hub")
                .unwrap();

        assert_eq!(values.element_count(), 6);
    }

    #[test]
    fn stream_returns_node_count_rows() {
        let facade = HitsCentralityFacade::new(store());
        let rows: Vec<_> = facade.stream().unwrap().collect();
        assert_eq!(rows.len(), 6);
    }

    #[test]
    fn mutate_validates_property_name() {
        let facade = HitsCentralityFacade::new(store());
        assert!(facade.mutate("").is_err());
    }

    #[test]
    fn invalid_config_fails_fast() {
        let facade = HitsCentralityFacade::new(store()).max_iterations(0);
        assert!(facade.stream().is_err());

        let facade = HitsCentralityFacade::new(store()).tolerance(0.0);
        assert!(facade.stream().is_err());

        let facade = HitsCentralityFacade::new(store()).hub_property("");
        assert!(facade.stream().is_err());

        let facade = HitsCentralityFacade::new(store())
            .hub_property("score")
            .auth_property("score");
        assert!(facade.stream().is_err());
    }

    #[test]
    fn custom_hub_and_auth_properties_are_reported() {
        let stats = HitsCentralityFacade::new(store())
            .hub_property("custom_hub")
            .auth_property("custom_auth")
            .stats()
            .unwrap();

        assert_eq!(stats.node_count, 6);
        assert_eq!(stats.hub_property, "custom_hub");
        assert_eq!(stats.auth_property, "custom_auth");
    }

    #[test]
    fn memory_estimate_has_range() {
        let facade = HitsCentralityFacade::new(store()).concurrency(2);
        let memory = facade.estimate_memory();
        assert!(memory.max() >= memory.min());
    }
}
