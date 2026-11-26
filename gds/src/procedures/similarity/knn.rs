use crate::algo::algorithms::similarity::build_similarity_relationship_store;
use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::similarity::knn::storage::KnnSamplerType;
use crate::algo::similarity::knn::{
    KnnConfig, KnnMutateResult, KnnNnDescentStats, KnnResultBuilder, KnnResultRow, KnnStats,
    KnnStorageRuntime,
};
use crate::algo::similarity::knn::{KnnNodePropertySpec, SimilarityMetric};
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::{ProgressTracker, TaskProgressTracker};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::sync::Arc;

pub struct KnnFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    node_property: String,
    node_properties: Vec<KnnNodePropertySpec>,
    k: usize,
    metric: SimilarityMetric,
    similarity_cutoff: f64,
    concurrency: usize,
    sampled_k: Option<usize>,
    max_iterations: usize,
    initial_sampler: KnnSamplerType,
    random_seed: Option<u64>,
    perturbation_rate: f64,
    random_joins: usize,
    update_threshold: u64,
}

impl<Store: GraphStoreRead + ?Sized> KnnFacade<Store> {
    pub fn new(graph_store: Arc<Store>, node_property: impl Into<String>) -> Self {
        Self {
            graph_store,
            node_property: node_property.into(),
            node_properties: Vec::new(),
            k: 10,
            metric: SimilarityMetric::Default,
            similarity_cutoff: 0.0,
            concurrency: 4,
            sampled_k: None,
            max_iterations: 10,
            initial_sampler: KnnSamplerType::default(),
            random_seed: None,
            perturbation_rate: 0.0,
            random_joins: 0,
            update_threshold: 0,
        }
    }

    pub fn add_property(
        mut self,
        node_property: impl Into<String>,
        metric: SimilarityMetric,
    ) -> Self {
        self.node_properties
            .push(KnnNodePropertySpec::new(node_property, metric));
        self
    }

    pub fn properties(mut self, node_properties: Vec<KnnNodePropertySpec>) -> Self {
        self.node_properties = node_properties;
        self
    }

    pub fn k(mut self, k: usize) -> Self {
        self.k = k;
        self
    }

    pub fn metric(mut self, metric: SimilarityMetric) -> Self {
        self.metric = metric;
        self
    }

    pub fn similarity_cutoff(mut self, cutoff: f64) -> Self {
        self.similarity_cutoff = cutoff;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    pub fn sampled_k(mut self, sampled_k: usize) -> Self {
        self.sampled_k = Some(sampled_k);
        self
    }

    pub fn max_iterations(mut self, max_iterations: usize) -> Self {
        self.max_iterations = max_iterations;
        self
    }

    pub fn initial_sampler(mut self, sampler: KnnSamplerType) -> Self {
        self.initial_sampler = sampler;
        self
    }

    pub fn random_seed(mut self, seed: Option<u64>) -> Self {
        self.random_seed = seed;
        self
    }

    pub fn perturbation_rate(mut self, rate: f64) -> Self {
        self.perturbation_rate = rate;
        self
    }

    pub fn random_joins(mut self, random_joins: usize) -> Self {
        self.random_joins = random_joins;
        self
    }

    pub fn update_threshold(mut self, update_threshold: u64) -> Self {
        self.update_threshold = update_threshold;
        self
    }

    fn build_config(&self) -> KnnConfig {
        let mut properties = self.node_properties.clone();
        let primary = self.node_property.trim();
        if !properties.is_empty()
            && !primary.is_empty()
            && !properties.iter().any(|p| p.name == primary)
        {
            properties.insert(0, KnnNodePropertySpec::new(primary, self.metric));
        }
        KnnConfig {
            node_property: self.node_property.clone(),
            node_properties: properties,
            k: self.k,
            sampled_k: self.sampled_k,
            max_iterations: self.max_iterations,
            initial_sampler: self.initial_sampler,
            random_seed: self.random_seed,
            perturbation_rate: self.perturbation_rate,
            random_joins: self.random_joins,
            update_threshold: self.update_threshold,
            similarity_metric: self.metric,
            similarity_cutoff: self.similarity_cutoff,
            concurrency: self.concurrency,
        }
    }

    fn compute_rows_and_nn_stats(self) -> Result<(Vec<KnnResultRow>, KnnNnDescentStats)> {
        let config = self.build_config();
        let mut progress = TaskProgressTracker::with_concurrency(
            KnnStorageRuntime::progress_task(&config),
            config.concurrency,
        );
        KnnStorageRuntime::execute(
            self.graph_store.as_ref(),
            &config,
            &mut progress,
            &TerminationFlag::running_true(),
        )
    }

    fn compute_rows_and_nn_stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<KnnResultRow>, KnnNnDescentStats)> {
        KnnStorageRuntime::execute(
            self.graph_store.as_ref(),
            &self.build_config(),
            progress_tracker,
            termination,
        )
    }

    fn compute_rows(self) -> Result<Vec<KnnResultRow>> {
        Ok(self.compute_rows_and_nn_stats()?.0)
    }

    pub fn stream(self) -> Result<Box<dyn Iterator<Item = KnnResultRow>>> {
        let rows = self.compute_rows()?;
        Ok(Box::new(rows.into_iter()))
    }

    pub fn stream_mapped(self) -> Result<Box<dyn Iterator<Item = KnnResultRow<MappedNodeId>>>> {
        Ok(Box::new(self.stream()?.map(|row| KnnResultRow {
            source: MappedNodeId::new(row.source),
            target: MappedNodeId::new(row.target),
            similarity: row.similarity,
        })))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<KnnResultRow>> {
        Ok(self
            .compute_rows_and_nn_stats_with_context(progress_tracker, termination)?
            .0)
    }

    pub fn stats(self) -> Result<KnnStats> {
        let node_count = self.graph_store.node_count() as u64;
        let (rows, nn_stats) = self.compute_rows_and_nn_stats()?;
        Ok(KnnResultBuilder::new(&rows, &nn_stats).stats_with_nodes_compared(node_count))
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<KnnStats> {
        let node_count = self.graph_store.node_count() as u64;
        let (rows, nn_stats) =
            self.compute_rows_and_nn_stats_with_context(progress_tracker, termination)?;
        Ok(KnnResultBuilder::new(&rows, &nn_stats).stats_with_nodes_compared(node_count))
    }

    pub fn estimate_memory(&self) -> MemoryRange {
        let node_count = self.graph_store.node_count();

        let property_count = if self.node_properties.is_empty() {
            1
        } else {
            // multi-property mode includes primary property
            self.node_properties.len() + 1
        };

        let pair_count = node_count.saturating_mul(self.k);

        // Rough accounting:
        // - results: (source, target, similarity) + Vec overhead
        // - per-node scratch (indices, counters)
        // - per-property scratch
        let results_memory = pair_count * 32;
        let per_node_scratch = node_count * 24;
        let per_property_scratch = property_count * node_count * 8;

        let total = results_memory + per_node_scratch + per_property_scratch;
        let overhead = total / 5;
        MemoryRange::of_range(total, total + overhead)
    }
}

impl KnnFacade<DefaultGraphStore> {
    pub fn mutate(self, property_name: &str) -> Result<KnnMutateResult> {
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let graph_store = Arc::clone(&self.graph_store);
        let node_count = self.graph_store.node_count() as u64;
        let start = std::time::Instant::now();
        let (rows, nn_stats) = self.compute_rows_and_nn_stats()?;
        let builder = KnnResultBuilder::new(&rows, &nn_stats);
        let stats = builder.stats_with_nodes_compared(node_count);

        let pairs: Vec<(u64, u64, f64)> = rows
            .iter()
            .map(|r| (r.source, r.target, r.similarity))
            .collect();

        let updated_store =
            build_similarity_relationship_store(graph_store.as_ref(), property_name, &pairs)?;

        let relationships_updated = pairs.len() as u64;
        let summary =
            builder.mutation_summary(property_name, relationships_updated, start.elapsed());

        Ok(KnnMutateResult {
            summary,
            stats,
            updated_store,
        })
    }

    pub fn write(self, property_name: &str) -> Result<WriteResult> {
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let res = self.mutate(property_name)?;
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
    use crate::types::prelude::DefaultGraphStore;
    use crate::types::random::RandomGraphConfig;
    use std::cmp::Ordering;

    fn sort_rows(mut rows: Vec<KnnResultRow>) -> Vec<(u64, u64, f64)> {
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
            .map(|r| (r.source, r.target, r.similarity))
            .collect()
    }

    #[test]
    fn multi_property_mode_includes_primary_property() {
        let config = RandomGraphConfig {
            node_count: 12,
            seed: Some(42),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        // If the primary property were (incorrectly) ignored in multi-property mode,
        // this would succeed because `random_score` exists.
        // We expect it to fail because the primary property is missing.
        let err = KnnFacade::new(Arc::clone(&store), "does_not_exist")
            .add_property("random_score", SimilarityMetric::Default)
            .k(1)
            .stream()
            .err();

        assert!(err.is_some());
    }

    #[test]
    fn stats_exposes_nn_descent_metadata() {
        let config = RandomGraphConfig {
            node_count: 25,
            seed: Some(7),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        let max_iterations = 3;
        let stats = KnnFacade::new(Arc::clone(&store), "random_score")
            .k(5)
            .max_iterations(max_iterations)
            .stats()
            .unwrap();

        assert!(stats.ran_iterations <= max_iterations as u64);
        // Non-negative by construction (u64); ensure it is wired through.
        let _ = stats.node_pairs_considered;
    }

    #[test]
    fn mutate_adds_relationship_property() {
        let config = RandomGraphConfig {
            node_count: 12,
            seed: Some(17),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        let result = KnnFacade::new(Arc::clone(&store), "random_score")
            .k(3)
            .similarity_cutoff(0.0)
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
            node_count: 22,
            seed: Some(77),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        let single = KnnFacade::new(Arc::clone(&store), "random_score")
            .k(5)
            .sampled_k(3)
            .max_iterations(4)
            .similarity_cutoff(0.0)
            .concurrency(1)
            .stream()
            .unwrap()
            .collect::<Vec<_>>();

        let parallel = KnnFacade::new(store, "random_score")
            .k(5)
            .sampled_k(3)
            .max_iterations(4)
            .similarity_cutoff(0.0)
            .concurrency(4)
            .stream()
            .unwrap()
            .collect::<Vec<_>>();

        assert_eq!(sort_rows(single), sort_rows(parallel));
    }
}
