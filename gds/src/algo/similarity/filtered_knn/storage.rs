use super::{
    FilteredKnnComputationResult, FilteredKnnComputationRuntime, FilteredKnnConfig,
    FilteredKnnResultRow,
};
use crate::algo::similarity::knn::metrics::{
    KnnNodePropertySpec, SimilarityComputer, SimilarityMetric,
};
use crate::algo::similarity::knn::KnnNnDescentConfig;
use crate::algo::similarity::knn::KnnNnDescentStats;
use crate::algo::similarity::knn::{KnnSamplerType, KnnStorageRuntime};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::NodeLabel;
use crate::task::concurrency::virtual_threads::Executor;
use crate::task::concurrency::Concurrency;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{LeafTask, ProgressTracker, Tasks};
use crate::types::graph_store::GraphStoreRead;
use crate::types::properties::node::NodePropertyValues;
use std::collections::HashSet;
use std::sync::Arc;

pub struct FilteredKnnStorageRuntime {
    concurrency: usize,
}

impl FilteredKnnStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn progress_task(config: &FilteredKnnConfig) -> LeafTask {
        Tasks::leaf_with_volume("filteredknn".to_owned(), config.max_iterations.max(1))
    }

    pub(crate) fn execute(
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &FilteredKnnConfig,
        progress: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<FilteredKnnResultRow>, KnnNnDescentStats), AlgorithmError> {
        config.validate()?;
        let storage = Self::new(config.concurrency);
        let computation = FilteredKnnComputationRuntime::new();
        let sampled_k = config
            .sampled_k
            .unwrap_or_else(|| config.k.div_ceil(2))
            .min(config.k);
        let (results, stats) = if config.node_properties.is_empty() {
            storage.compute_single_with_stats(
                &computation,
                graph_store,
                &config.node_property,
                config.k,
                sampled_k,
                config.max_iterations,
                config.similarity_cutoff,
                config.similarity_metric,
                config.perturbation_rate,
                config.random_joins,
                config.update_threshold,
                config.random_seed,
                config.initial_sampler,
                &config.source_node_labels,
                &config.target_node_labels,
                progress,
                termination,
            )?
        } else {
            storage.compute_multi_with_stats(
                &computation,
                graph_store,
                &config.node_properties,
                config.k,
                sampled_k,
                config.max_iterations,
                config.similarity_cutoff,
                config.perturbation_rate,
                config.random_joins,
                config.update_threshold,
                config.random_seed,
                config.initial_sampler,
                &config.source_node_labels,
                &config.target_node_labels,
                progress,
                termination,
            )?
        };
        Ok((
            results
                .into_iter()
                .map(FilteredKnnResultRow::from)
                .collect(),
            stats,
        ))
    }

    pub fn compute_single(
        &self,
        computation: &FilteredKnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_property: &str,
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        metric: SimilarityMetric,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        source_node_labels: &[NodeLabel],
        target_node_labels: &[NodeLabel],
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<FilteredKnnComputationResult>, AlgorithmError> {
        Ok(self
            .compute_single_with_stats(
                computation,
                graph_store,
                node_property,
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                metric,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed,
                initial_sampler,
                source_node_labels,
                target_node_labels,
                progress_tracker,
                termination,
            )?
            .0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_single_with_stats(
        &self,
        computation: &FilteredKnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_property: &str,
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        metric: SimilarityMetric,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        source_node_labels: &[NodeLabel],
        target_node_labels: &[NodeLabel],
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<FilteredKnnComputationResult>, KnnNnDescentStats), AlgorithmError> {
        let node_count = graph_store.node_count();
        progress_tracker.begin_subtask_with_volume(max_iterations.max(1));

        let result = (|| {
            let values = graph_store
                .node_property_values(node_property)
                .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;

            let similarity =
                <dyn SimilarityComputer>::of_property_values(node_property, values, metric)
                    .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;

            let (source_allowed, target_allowed) =
                Self::build_filters(graph_store, source_node_labels, target_node_labels)?;

            let source_allowed = source_allowed.map(Arc::new);
            let target_allowed = target_allowed.map(Arc::new);

            let initial_neighbors = KnnStorageRuntime::build_initial_neighbors(
                graph_store,
                node_count,
                k,
                initial_sampler,
                random_seed.unwrap_or(0),
                source_allowed.clone(),
                target_allowed.clone(),
            );

            let cfg = KnnNnDescentConfig {
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed: random_seed.unwrap_or(0),
            };
            let executor = Executor::new(Concurrency::of(self.concurrency.max(1)));

            computation
                .compute_nn_descent_with_stats(
                    node_count,
                    initial_neighbors,
                    cfg,
                    similarity,
                    source_allowed,
                    target_allowed,
                    &executor,
                    termination,
                )
                .map_err(|e| AlgorithmError::Execution(format!("Filtered KNN terminated: {e}")))
        })();

        match result {
            Ok(value) => {
                progress_tracker.log_progress(value.1.ran_iterations.max(1));
                progress_tracker.end_subtask();
                Ok(value)
            }
            Err(e) => {
                progress_tracker.end_subtask_with_failure();
                Err(e)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_multi(
        &self,
        computation: &FilteredKnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_properties: &[KnnNodePropertySpec],
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        source_node_labels: &[NodeLabel],
        target_node_labels: &[NodeLabel],
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<Vec<FilteredKnnComputationResult>, AlgorithmError> {
        Ok(self
            .compute_multi_with_stats(
                computation,
                graph_store,
                node_properties,
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed,
                initial_sampler,
                source_node_labels,
                target_node_labels,
                progress_tracker,
                termination,
            )?
            .0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_multi_with_stats(
        &self,
        computation: &FilteredKnnComputationRuntime,
        graph_store: &(impl GraphStoreRead + ?Sized),
        node_properties: &[KnnNodePropertySpec],
        k: usize,
        sampled_k: usize,
        max_iterations: usize,
        similarity_cutoff: f64,
        perturbation_rate: f64,
        random_joins: usize,
        update_threshold: u64,
        random_seed: Option<u64>,
        initial_sampler: KnnSamplerType,
        source_node_labels: &[NodeLabel],
        target_node_labels: &[NodeLabel],
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<(Vec<FilteredKnnComputationResult>, KnnNnDescentStats), AlgorithmError> {
        let node_count = graph_store.node_count();
        progress_tracker.begin_subtask_with_volume(max_iterations.max(1));

        let result = (|| {
            if node_properties.is_empty() {
                return Err(AlgorithmError::InvalidGraph(
                    "Missing `node_properties`".to_string(),
                ));
            }

            let mut props: Vec<(String, Arc<dyn NodePropertyValues>, SimilarityMetric)> =
                Vec::with_capacity(node_properties.len());

            for spec in node_properties {
                let name = spec.name.trim();
                if name.is_empty() {
                    return Err(AlgorithmError::InvalidGraph(
                        "`node_properties` contains an empty property name".to_string(),
                    ));
                }
                let values = graph_store
                    .node_property_values(name)
                    .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;
                props.push((name.to_string(), values, spec.metric));
            }

            let similarity = <dyn SimilarityComputer>::of_properties(props)
                .map_err(|e| AlgorithmError::InvalidGraph(e.to_string()))?;

            let (source_allowed, target_allowed) =
                Self::build_filters(graph_store, source_node_labels, target_node_labels)?;

            let source_allowed = source_allowed.map(Arc::new);
            let target_allowed = target_allowed.map(Arc::new);

            let initial_neighbors = KnnStorageRuntime::build_initial_neighbors(
                graph_store,
                node_count,
                k,
                initial_sampler,
                random_seed.unwrap_or(0),
                source_allowed.clone(),
                target_allowed.clone(),
            );

            let cfg = KnnNnDescentConfig {
                k,
                sampled_k,
                max_iterations,
                similarity_cutoff,
                perturbation_rate,
                random_joins,
                update_threshold,
                random_seed: random_seed.unwrap_or(0),
            };
            let executor = Executor::new(Concurrency::of(self.concurrency.max(1)));

            computation
                .compute_nn_descent_with_stats(
                    node_count,
                    initial_neighbors,
                    cfg,
                    similarity,
                    source_allowed,
                    target_allowed,
                    &executor,
                    termination,
                )
                .map_err(|e| AlgorithmError::Execution(format!("Filtered KNN terminated: {e}")))
        })();

        match result {
            Ok(value) => {
                progress_tracker.log_progress(value.1.ran_iterations.max(1));
                progress_tracker.end_subtask();
                Ok(value)
            }
            Err(e) => {
                progress_tracker.end_subtask_with_failure();
                Err(e)
            }
        }
    }

    #[allow(clippy::type_complexity)]
    fn build_filters(
        graph_store: &(impl GraphStoreRead + ?Sized),
        source_node_labels: &[NodeLabel],
        target_node_labels: &[NodeLabel],
    ) -> Result<(Option<Vec<bool>>, Option<Vec<bool>>), AlgorithmError> {
        let source = Self::build_label_filter(graph_store, source_node_labels)?;
        let target = Self::build_label_filter(graph_store, target_node_labels)?;
        Ok((source, target))
    }

    fn build_label_filter(
        graph_store: &(impl GraphStoreRead + ?Sized),
        labels: &[NodeLabel],
    ) -> Result<Option<Vec<bool>>, AlgorithmError> {
        if labels.is_empty() || labels.iter().any(|l| l.is_all_nodes()) {
            return Ok(None);
        }

        for label in labels {
            if label.is_all_nodes() {
                continue;
            }
            if !graph_store.has_node_label(label) {
                return Err(AlgorithmError::InvalidGraph(format!(
                    "Unknown node label `{}`",
                    label.name()
                )));
            }
        }

        let label_set: HashSet<_> = labels.iter().cloned().collect();
        let mut allowed = vec![false; graph_store.node_count()];
        for mapped in graph_store.nodes().iter_with_labels(&label_set) {
            let index = mapped
                .to_usize()
                .expect("mapped node ID must fit the dense index domain");
            allowed[index] = true;
        }

        Ok(Some(allowed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::progress::{TaskProgressTracker, Tasks};
    use crate::types::graph::MappedNodeId;
    use crate::types::prelude::DefaultGraphStore;
    use crate::types::random::RandomGraphConfig;

    #[test]
    fn compute_single_respects_source_and_target_label_filters() {
        let config = RandomGraphConfig {
            node_count: 24,
            node_labels: vec!["A".to_string(), "B".to_string()],
            seed: Some(7),
            ..RandomGraphConfig::default()
        };
        let store = DefaultGraphStore::random(&config).unwrap();

        let node_count = store.node_count();
        let id_map = store.nodes();
        let a = NodeLabel::of("A");
        let b = NodeLabel::of("B");

        let a_count = (0..node_count)
            .filter(|&i| {
                id_map.has_label(
                    MappedNodeId::try_from(i).expect("node count must fit mapped IDs"),
                    &a,
                )
            })
            .count();
        let b_count = (0..node_count)
            .filter(|&i| {
                id_map.has_label(
                    MappedNodeId::try_from(i).expect("node count must fit mapped IDs"),
                    &b,
                )
            })
            .count();
        assert!(a_count > 0, "seeded graph should contain label A");
        assert!(b_count > 0, "seeded graph should contain label B");

        let runtime = FilteredKnnStorageRuntime::new(4);
        let computation = FilteredKnnComputationRuntime::new();

        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("filteredknn".to_string(), node_count),
            4,
        );
        let termination = TerminationFlag::running_true();

        let rows = runtime
            .compute_single(
                &computation,
                &store,
                "random_score",
                3,
                2,
                2,
                0.0,
                SimilarityMetric::Default,
                0.0,
                0,
                0,
                Some(7),
                KnnSamplerType::Uniform,
                &[a.clone()],
                &[b.clone()],
                &mut progress_tracker,
                &termination,
            )
            .unwrap();

        assert!(!rows.is_empty());
        for index in 0..node_count {
            let node = MappedNodeId::try_from(index).unwrap();
            if id_map.has_label(node, &a) {
                let self_is_target = id_map.has_label(node, &b);
                let expected = 3.min(b_count - usize::from(self_is_target));
                let actual = rows.iter().filter(|row| row.source == node.get()).count();
                assert_eq!(actual, expected, "candidate count for node {node}");
            }
        }

        // A sparse target mask still fills the available slot for either sampler.
        let mut sources = vec![false; node_count];
        sources[0] = true;
        let mut targets = vec![false; node_count];
        targets[1] = true;
        for sampler in [KnnSamplerType::Uniform, KnnSamplerType::RandomWalk] {
            let initial = KnnStorageRuntime::build_initial_neighbors(
                &store,
                node_count,
                1,
                sampler,
                7,
                Some(Arc::new(sources.clone())),
                Some(Arc::new(targets.clone())),
            );
            assert_eq!(initial[0], [1]);
            assert!(initial[1..].iter().all(Vec::is_empty));
        }

        for row in &rows {
            assert!(
                id_map.has_label(MappedNodeId::new(row.source), &a),
                "source {} must have label A",
                row.source
            );
            assert!(
                id_map.has_label(MappedNodeId::new(row.target), &b),
                "target {} must have label B",
                row.target
            );
        }

        use crate::algo::similarity::filtered_knn::FilteredKnnAlgorithmSpec;
        use crate::procedures::GraphFacade;
        use crate::projection::eval::algorithm::{AlgorithmSpec, ExecutionContext};
        use crate::shell::{
            components::builtin_component, procedure::ShellProcedureResult, ShellComponentMode,
        };

        let sort = |rows: Vec<FilteredKnnResultRow>| {
            let mut scores: Vec<_> = rows
                .into_iter()
                .map(|row| (row.source, row.target, row.similarity))
                .collect();
            scores.sort_by_key(|row| (row.0, row.1));
            scores
        };
        let expected = sort(rows.into_iter().map(FilteredKnnResultRow::from).collect());

        let store = Arc::new(store);
        let read_store: Arc<dyn GraphStoreRead> = store.clone();
        let native = GraphFacade::new(read_store)
            .filtered_knn("random_score")
            .source_labels(vec![a])
            .target_labels(vec![b])
            .k(3)
            .sampled_k(2)
            .max_iterations(2)
            .random_seed(Some(7))
            .stream()
            .unwrap()
            .collect();
        assert_eq!(sort(native), expected);

        let spec = FilteredKnnAlgorithmSpec::new("labeled".into());
        let parsed = spec
            .parse_config(&serde_json::json!({
                "nodeProperties": [{"name": "random_score"}],
                "sourceNodeLabels": ["A"],
                "targetNodeLabels": ["B"],
                "topK": 3,
                "sampledK": 2,
                "maxIterations": 2,
                "randomSeed": 7,
            }))
            .unwrap();
        let evaluated = spec
            .execute(store.as_ref(), &parsed, &ExecutionContext::new("test"))
            .unwrap();
        assert_eq!(sort(evaluated.into_result().rows), expected);

        let call = builtin_component("filtered_knn")
            .unwrap()
            .call(ShellComponentMode::Stream)
            .with_input("nodeProperties", ["random_score"])
            .with_input("sourceNodeLabel", "A")
            .with_input("targetNodeLabel", "B")
            .with_input("topK", 3_u64)
            .with_input("sampledK", 2_u64)
            .with_input("maxIterations", 2_u64)
            .with_input("randomSeed", 7_u64);
        let ShellProcedureResult::FilteredKnnStream(rows) = GraphFacade::new(store)
            .invoke_shell_component(&call)
            .unwrap()
        else {
            panic!("expected filtered KNN stream rows");
        };
        assert_eq!(sort(rows), expected);
    }
}
