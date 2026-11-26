use crate::algo::algorithms::similarity::build_similarity_relationship_store;
use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::similarity::node_similarity::{
    NodeSimilarityConfig, NodeSimilarityMetric, NodeSimilarityMutateResult, NodeSimilarityResult,
    NodeSimilarityResultBuilder, NodeSimilarityStats, NodeSimilarityStorageRuntime,
};
use crate::config::ValidatedConfig;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::{ProgressTracker, TaskProgressTracker};
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::sync::Arc;

pub struct NodeSimilarityFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: NodeSimilarityConfig,
}

impl<Store: GraphStoreRead + ?Sized> NodeSimilarityFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: NodeSimilarityConfig::default(),
        }
    }

    pub fn metric(mut self, metric: NodeSimilarityMetric) -> Self {
        self.config.similarity_metric = metric;
        self
    }

    pub fn similarity_cutoff(mut self, cutoff: f64) -> Self {
        self.config.similarity_cutoff = cutoff;
        self
    }

    pub fn top_k(mut self, k: usize) -> Self {
        self.config.top_k = k;
        self
    }

    pub fn top_n(mut self, n: usize) -> Self {
        self.config.top_n = n;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    pub fn weight_property(mut self, property: String) -> Self {
        self.config.weight_property = Some(property);
        self
    }

    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.relationship_types = types;
        self
    }

    fn validate(&self) -> Result<()> {
        self.config
            .validate()
            .map_err(|error| AlgorithmError::Execution(format!("Invalid config: {error}")))
    }

    fn compute_results(&self) -> Result<(Vec<NodeSimilarityResult>, std::time::Duration)> {
        let node_count = self.graph_store.node_count();
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            NodeSimilarityStorageRuntime::progress_task(node_count),
            self.config.concurrency,
        );
        let termination = TerminationFlag::running_true();

        let (results, elapsed, _) =
            self.compute_results_with_context(&mut progress_tracker, &termination)?;
        Ok((results, elapsed))
    }

    fn compute_results_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<NodeSimilarityResult>, std::time::Duration, u64)> {
        NodeSimilarityStorageRuntime::execute(
            self.graph_store.as_ref(),
            &self.config,
            progress_tracker,
            termination,
        )
    }

    pub fn stream(self) -> Result<Box<dyn Iterator<Item = NodeSimilarityResult>>> {
        let (results, _elapsed) = self.compute_results()?;
        Ok(Box::new(results.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<NodeSimilarityResult>> {
        let (results, _elapsed, _) =
            self.compute_results_with_context(progress_tracker, termination)?;
        Ok(results)
    }

    pub fn stats(self) -> Result<NodeSimilarityStats> {
        let node_count = self.graph_store.node_count();
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            NodeSimilarityStorageRuntime::progress_task(node_count),
            self.config.concurrency,
        );
        let termination = TerminationFlag::running_true();
        self.stats_with_context(&mut progress_tracker, &termination)
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<NodeSimilarityStats> {
        let (results, _elapsed, compared_nodes) =
            self.compute_results_with_context(progress_tracker, termination)?;
        Ok(NodeSimilarityResultBuilder::new(&results).stats_with_nodes_compared(compared_nodes))
    }

    pub fn estimate_memory(&self) -> MemoryRange {
        NodeSimilarityStorageRuntime::estimate_memory(self.graph_store.as_ref(), &self.config)
    }
}

impl NodeSimilarityFacade<DefaultGraphStore> {
    pub fn mutate(self, property: &str) -> Result<NodeSimilarityMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property, "property_name")?;

        let graph_store = Arc::clone(&self.graph_store);
        let start = std::time::Instant::now();
        let (results, _elapsed) = self.compute_results()?;
        let builder = NodeSimilarityResultBuilder::new(&results);
        let stats = builder.stats_with_nodes_compared(self.graph_store.node_count() as u64);

        let pairs: Vec<(u64, u64, f64)> = results
            .iter()
            .map(|r| (u64::from(r.source), u64::from(r.target), r.similarity))
            .collect();

        let updated_store =
            build_similarity_relationship_store(graph_store.as_ref(), property, &pairs)?;

        let relationships_updated = pairs.len() as u64;
        let summary = builder.mutation_summary(property, relationships_updated, start.elapsed());

        Ok(NodeSimilarityMutateResult {
            summary,
            stats,
            updated_store,
        })
    }

    pub fn write(self, property: &str) -> Result<WriteResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property, "property_name")?;

        let res = self.mutate(property)?;
        Ok(WriteResult::new(
            res.summary.nodes_updated,
            res.summary.property_name,
            std::time::Duration::from_millis(res.summary.execution_time_ms),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::random::RandomGraphConfig;
    use std::cmp::Ordering;

    fn sort_results(mut rows: Vec<NodeSimilarityResult>) -> Vec<(u64, u64, f64)> {
        rows.sort_by(|a, b| {
            a.source
                .cmp(&b.source)
                .then_with(|| a.target.cmp(&b.target))
                .then_with(|| {
                    a.similarity
                        .partial_cmp(&b.similarity)
                        .unwrap_or(Ordering::Equal)
                })
        });
        rows.into_iter()
            .map(|r| (r.source.get(), r.target.get(), r.similarity))
            .collect()
    }

    #[test]
    fn mutate_adds_relationship_property() {
        let config = RandomGraphConfig {
            node_count: 12,
            seed: Some(42),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        let result = NodeSimilarityFacade::new(Arc::clone(&store))
            .similarity_cutoff(0.0)
            .top_k(3)
            .concurrency(1)
            .mutate("sim_score")
            .unwrap();

        let rel_type = result
            .updated_store
            .relationship_types()
            .into_iter()
            .next()
            .expect("expected at least one relationship type");
        let _ = result
            .updated_store
            .relationship_property_values(&rel_type, "sim_score")
            .unwrap();
    }

    #[test]
    fn stream_parallel_matches_single_worker() {
        let config = RandomGraphConfig {
            node_count: 20,
            seed: Some(43),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        let single = NodeSimilarityFacade::new(Arc::clone(&store))
            .similarity_cutoff(0.0)
            .top_k(5)
            .concurrency(1)
            .stream()
            .unwrap()
            .collect::<Vec<_>>();

        let parallel = NodeSimilarityFacade::new(store)
            .similarity_cutoff(0.0)
            .top_k(5)
            .concurrency(4)
            .stream()
            .unwrap()
            .collect::<Vec<_>>();

        assert_eq!(sort_results(single), sort_results(parallel));
    }
}
