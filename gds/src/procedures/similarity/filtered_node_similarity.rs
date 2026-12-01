use crate::algo::algorithms::similarity::build_similarity_relationship_store;
use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::similarity::filtered_node_similarity::{
    FilteredNodeSimilarityConfig, FilteredNodeSimilarityMutateResult,
    FilteredNodeSimilarityResultBuilder, FilteredNodeSimilarityStats,
    FilteredNodeSimilarityStorageRuntime,
};
use crate::algo::similarity::node_similarity::{
    NodeSimilarityMetric, NodeSimilarityResult, NodeSimilarityStorageRuntime,
};
use crate::projection::NodeLabel;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::{ProgressTracker, TaskProgressTracker};
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use std::sync::Arc;

pub struct FilteredNodeSimilarityFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    config: FilteredNodeSimilarityConfig,
}

impl<Store: GraphStoreRead + ?Sized> FilteredNodeSimilarityFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            config: FilteredNodeSimilarityConfig::default(),
        }
    }

    pub fn metric(mut self, metric: NodeSimilarityMetric) -> Self {
        self.config.similarity.similarity_metric = metric;
        self
    }

    pub fn similarity_cutoff(mut self, cutoff: f64) -> Self {
        self.config.similarity.similarity_cutoff = cutoff;
        self
    }

    pub fn top_k(mut self, k: usize) -> Self {
        self.config.similarity.top_k = k;
        self
    }

    pub fn top_n(mut self, n: usize) -> Self {
        self.config.similarity.top_n = n;
        self
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.similarity.concurrency = concurrency;
        self
    }

    pub fn weight_property(mut self, property: String) -> Self {
        self.config.similarity.weight_property = Some(property);
        self
    }

    pub fn source_labels(mut self, labels: Vec<NodeLabel>) -> Self {
        self.config.source_labels = labels;
        self
    }

    pub fn target_labels(mut self, labels: Vec<NodeLabel>) -> Self {
        self.config.target_labels = labels;
        self
    }

    pub fn relationship_types(mut self, types: Vec<String>) -> Self {
        self.config.similarity.relationship_types = types;
        self
    }

    fn compute_results(&self) -> Result<Vec<NodeSimilarityResult>> {
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            FilteredNodeSimilarityStorageRuntime::progress_task(self.graph_store.node_count()),
            self.config.similarity.concurrency,
        );
        let termination = TerminationFlag::running_true();
        Ok(self
            .compute_results_with_context(&mut progress_tracker, &termination)?
            .0)
    }

    fn compute_results_with_context(
        &self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<NodeSimilarityResult>, u64)> {
        let report = FilteredNodeSimilarityStorageRuntime::execute(
            self.graph_store.as_ref(),
            &self.config,
            progress_tracker,
            termination,
        )?;
        Ok((report.results, report.compared_nodes))
    }

    pub fn stream(self) -> Result<Box<dyn Iterator<Item = NodeSimilarityResult>>> {
        let results = self.compute_results()?;
        Ok(Box::new(results.into_iter()))
    }

    pub fn stream_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<NodeSimilarityResult>> {
        Ok(self
            .compute_results_with_context(progress_tracker, termination)?
            .0)
    }

    pub fn stats(self) -> Result<FilteredNodeSimilarityStats> {
        let (results, compared_nodes) = self.compute_results_with_internal_context()?;
        Ok(FilteredNodeSimilarityResultBuilder::new(&results)
            .stats_with_nodes_compared(compared_nodes))
    }

    fn compute_results_with_internal_context(&self) -> Result<(Vec<NodeSimilarityResult>, u64)> {
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            FilteredNodeSimilarityStorageRuntime::progress_task(self.graph_store.node_count()),
            self.config.similarity.concurrency,
        );
        let termination = TerminationFlag::running_true();
        self.compute_results_with_context(&mut progress_tracker, &termination)
    }

    pub fn stats_with_context(
        self,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<FilteredNodeSimilarityStats> {
        let (results, compared_nodes) =
            self.compute_results_with_context(progress_tracker, termination)?;
        Ok(FilteredNodeSimilarityResultBuilder::new(&results)
            .stats_with_nodes_compared(compared_nodes))
    }

    pub fn estimate_memory(&self) -> MemoryRange {
        let metrics = NodeSimilarityStorageRuntime::estimate_memory(
            self.graph_store.as_ref(),
            &self.config.similarity,
        );
        let filter_memory = self.graph_store.node_count().saturating_mul(8);
        metrics.add(&MemoryRange::of(filter_memory))
    }
}

impl FilteredNodeSimilarityFacade<DefaultGraphStore> {
    pub fn mutate(self, property: &str) -> Result<FilteredNodeSimilarityMutateResult> {
        ConfigValidator::non_empty_string(property, "property_name")?;

        let graph_store = Arc::clone(&self.graph_store);
        let start = std::time::Instant::now();
        let (results, compared_nodes) = self.compute_results_with_internal_context()?;
        let builder = FilteredNodeSimilarityResultBuilder::new(&results);
        let stats = builder.stats_with_nodes_compared(compared_nodes);

        let pairs: Vec<(u64, u64, f64)> = results
            .iter()
            .map(|r| (u64::from(r.source), u64::from(r.target), r.similarity))
            .collect();

        let updated_store =
            build_similarity_relationship_store(graph_store.as_ref(), property, &pairs)?;

        let relationships_updated = pairs.len() as u64;
        let summary = builder.mutation_summary(property, relationships_updated, start.elapsed());

        Ok(FilteredNodeSimilarityMutateResult {
            summary,
            stats,
            updated_store,
        })
    }

    pub fn write(self, property: &str) -> Result<WriteResult> {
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

    use crate::algo::similarity::node_similarity::NodeSimilarityResult;
    use crate::config::GraphStoreConfig;
    use crate::projection::RelationshipType;
    use crate::types::graph::id_map::IdMap;
    use crate::types::graph::id_map::SimpleIdMap;
    use crate::types::graph::RelationshipTopology;
    use crate::types::graph::{MappedNodeId, OriginalNodeId};
    use crate::types::graph_store::GraphName;
    use crate::types::graph_store::{Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation};
    use crate::types::random::RandomGraphConfig;
    use crate::types::schema::{Direction, GraphSchema, MutableGraphSchema};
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
    fn filtered_node_similarity_filters_to_label_pair_space() {
        let cfg = GraphStoreConfig::default();
        let graph_name = GraphName::new("g");
        let db_info = DatabaseInfo::new(
            DatabaseId::new("test-db"),
            DatabaseLocation::remote("localhost", 7687, None, None),
        );
        let capabilities = Capabilities::default();

        let label_a = NodeLabel::of("A");
        let label_b = NodeLabel::of("B");
        let source_label = NodeLabel::of("Source");
        let target_label = NodeLabel::of("Target");
        let rel_type = RelationshipType::of("R");

        let mut schema = MutableGraphSchema::empty();
        schema.node_schema_mut().add_label(label_a.clone());
        schema.node_schema_mut().add_label(label_b.clone());
        schema.node_schema_mut().add_label(source_label.clone());
        schema.node_schema_mut().add_label(target_label.clone());
        schema
            .relationship_schema_mut()
            .add_relationship_type(rel_type.clone(), Direction::Directed);
        let schema: GraphSchema = schema.build();

        let mut id_map = SimpleIdMap::from_original_ids([
            OriginalNodeId::new(0),
            OriginalNodeId::new(1),
            OriginalNodeId::new(2),
            OriginalNodeId::new(3),
        ]);
        id_map.add_node_label(label_a.clone());
        id_map.add_node_label(label_b.clone());
        id_map.add_node_id_to_label(MappedNodeId::new(0), label_a.clone());
        id_map.add_node_id_to_label(MappedNodeId::new(1), label_a.clone());
        id_map.add_node_id_to_label(MappedNodeId::new(2), label_b.clone());
        id_map.add_node_id_to_label(MappedNodeId::new(3), label_b.clone());

        id_map.add_node_label(source_label.clone());
        id_map.add_node_label(target_label.clone());
        id_map.add_node_id_to_label(MappedNodeId::new(1), source_label.clone());
        id_map.add_node_id_to_label(MappedNodeId::new(0), target_label.clone());

        // Bipartite-ish: 0->2 and 1->2 gives 0 and 1 identical neighborhoods.
        let outgoing = vec![
            vec![MappedNodeId::new(2)],
            vec![MappedNodeId::new(2)],
            vec![],
            vec![],
        ];
        let incoming = vec![
            vec![],
            vec![],
            vec![MappedNodeId::new(0), MappedNodeId::new(1)],
            vec![],
        ];
        let topo = RelationshipTopology::new(outgoing, Some(incoming));
        let mut topologies = std::collections::HashMap::new();
        topologies.insert(rel_type, topo);

        let store = Arc::new(DefaultGraphStore::new(
            cfg,
            graph_name,
            db_info,
            schema,
            capabilities,
            id_map,
            topologies,
        ));

        let results: Vec<_> = FilteredNodeSimilarityFacade::new(Arc::clone(&store))
            .source_labels(vec![label_a.clone()])
            .target_labels(vec![label_a])
            .similarity_cutoff(0.0)
            .top_k(10)
            .concurrency(1)
            .stream()
            .unwrap()
            .collect();

        assert_eq!(results.len(), 1);
        assert!(results
            .iter()
            .all(|r| { r.source < MappedNodeId::new(2) && r.target < MappedNodeId::new(2) }));
        assert!(results.iter().any(|r| {
            (r.source, r.target) == (MappedNodeId::new(0), MappedNodeId::new(1))
                || (r.source, r.target) == (MappedNodeId::new(1), MappedNodeId::new(0))
        }));

        use crate::algo::similarity::filtered_node_similarity::FilteredNodeSimilarityAlgorithmSpec;
        use crate::projection::eval::algorithm::{AlgorithmSpec, ExecutionContext};
        use crate::projection::eval::algorithm::ExecutionMode;
        use crate::shell::{ShellEvaluator, ShellPlan};

        let read_store: Arc<dyn GraphStoreRead> = store.clone();
        let direct: Vec<_> = crate::procedures::GraphFacade::new(read_store)
            .filtered_node_similarity()
            .source_labels(vec![source_label])
            .target_labels(vec![target_label])
            .stream()
            .unwrap()
            .collect();
        let expected = vec![(1, 0, 1.0)];
        assert_eq!(sort_results(direct), expected);

        let spec = FilteredNodeSimilarityAlgorithmSpec::new("g".into());
        let parsed = spec
            .parse_config(&serde_json::json!({
                "sourceNodeLabels": ["Source"],
                "targetNodeLabels": ["Target"],
            }))
            .unwrap();
        let evaluated = spec
            .execute(store.as_ref(), &parsed, &ExecutionContext::new("test"))
            .unwrap();
        assert_eq!(sort_results(evaluated.into_result().similarities), expected);

        // The Shell runs the same spec with the same configuration.
        let plan = ShellPlan::new()
            .call("filtered_node_similarity", ExecutionMode::Stream)
            .unwrap()
            .with("sourceNodeLabels", serde_json::json!(["Source"]))
            .with("targetNodeLabels", serde_json::json!(["Target"]))
            .finish();
        let run = ShellEvaluator::new("test").run(&plan, store).unwrap();
        let shell: crate::algo::similarity::node_similarity::NodeSimilarityAlgorithmResult =
            run.calls[0].decode().unwrap();
        assert_eq!(sort_results(shell.similarities), expected);
    }

    #[test]
    fn mutate_adds_relationship_property() {
        let config = RandomGraphConfig {
            node_count: 10,
            seed: Some(9),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        let result = FilteredNodeSimilarityFacade::new(Arc::clone(&store))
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
    fn filtered_stream_parallel_matches_single_worker() {
        let config = RandomGraphConfig {
            node_count: 14,
            seed: Some(19),
            ..RandomGraphConfig::default()
        };
        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());

        let single = FilteredNodeSimilarityFacade::new(Arc::clone(&store))
            .similarity_cutoff(0.0)
            .top_k(4)
            .concurrency(1)
            .stream()
            .unwrap()
            .collect::<Vec<_>>();

        let parallel = FilteredNodeSimilarityFacade::new(store)
            .similarity_cutoff(0.0)
            .top_k(4)
            .concurrency(4)
            .stream()
            .unwrap()
            .collect::<Vec<_>>();

        assert_eq!(sort_results(single), sort_results(parallel));
    }
}
