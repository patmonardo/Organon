use crate::core::utils::queue::BoundedLongLongPriorityQueue;
use crate::ml::link_models::ExhaustiveLinkPredictionResult;
use crate::projection::eval::pipeline::link_pipeline::train::link_prediction_relationship_sampler::{known_pairs, LinkEndpoints};
use crate::projection::eval::pipeline::link_pipeline::train::link_prediction_train_pipeline_executor::{link_extractor, positive_probability, prepare_link_features};
use crate::projection::{Orientation, RelationshipType};
use std::collections::HashSet;
use std::sync::Arc;

use crate::ml::link_models::LinkPredictionResult;
use crate::ml::models::Classifier;
use crate::projection::eval::pipeline::link_pipeline::LinkPredictionPredictPipeline;
use crate::projection::eval::pipeline::PredictPipelineExecutorError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{Task, TaskProgressTracker, Tasks};
use crate::types::graph_store::{DefaultGraphStore, GraphStore};

use super::LinkPredictionPredictPipelineConfig;

pub struct LinkPredictionPredictPipelineExecutor<'a> {
    pipeline: &'a LinkPredictionPredictPipeline,
    configuration: &'a dyn LinkPredictionPredictPipelineConfig,
    graph_store: Arc<DefaultGraphStore>,
    progress_tracker: TaskProgressTracker,
    classifier: Arc<dyn Classifier>,
    termination_flag: TerminationFlag,
    relationship_types: Vec<RelationshipType>,
}

impl<'a> LinkPredictionPredictPipelineExecutor<'a> {
    pub fn new(
        pipeline: &'a LinkPredictionPredictPipeline,
        configuration: &'a dyn LinkPredictionPredictPipelineConfig,
        graph_store: Arc<DefaultGraphStore>,
        progress_tracker: TaskProgressTracker,
        classifier: Arc<dyn Classifier>,
        termination_flag: TerminationFlag,
        relationship_types: Vec<RelationshipType>,
    ) -> Self {
        Self {
            pipeline,
            configuration,
            graph_store,
            progress_tracker,
            classifier,
            termination_flag,
            relationship_types,
        }
    }

    pub fn progress_task(task_name: &str, graph_store: &DefaultGraphStore) -> Task {
        let volume = graph_store.node_count().saturating_mul(10);
        Tasks::leaf_with_volume(format!("{task_name} progress"), volume)
            .base()
            .clone()
    }

    pub fn compute(
        &mut self,
    ) -> Result<Box<dyn LinkPredictionResult>, PredictPipelineExecutorError> {
        self.predict()
            .map_err(PredictPipelineExecutorError::ExecutionFailed)
    }

    fn predict(&mut self) -> Result<Box<dyn LinkPredictionResult>, String> {
        let config = self.configuration;
        if config.sample_rate() != 1.0 {
            return Err(
                "Link Prediction currently supports exhaustive scoring with sampleRate 1".into(),
            );
        }
        let top_n = config.top_n().unwrap_or(100);
        if top_n == 0 || config.concurrency() == 0 {
            return Err("Link Prediction requires positive topN and concurrency".into());
        }
        let threshold = config.threshold_or_default();
        if !(0.0..=1.0).contains(&threshold) {
            return Err("Link Prediction threshold must be in [0, 1]".into());
        }
        let source = config.source_node_label().unwrap_or("*");
        let target = config.target_node_label().unwrap_or("*");
        let endpoints = LinkEndpoints::new(&self.graph_store, source, target)?;
        let stored_types = self.graph_store.relationship_types();
        let selected_types: HashSet<_> = self.relationship_types.iter().cloned().collect();
        let candidate_graph = self
            .graph_store
            .get_graph_with_types_and_orientation(&selected_types, Orientation::Natural)
            .map_err(|error| error.to_string())?;
        let known = known_pairs(candidate_graph.as_ref(), &endpoints);
        let feature_types = self
            .relationship_types
            .iter()
            .map(|ty| ty.name().to_owned())
            .collect();
        let working = prepare_link_features(
            Arc::clone(&self.graph_store),
            self.pipeline.node_property_steps(),
            source,
            target,
            feature_types,
            stored_types
                .into_iter()
                .map(|ty| ty.name().to_owned())
                .collect(),
            config.concurrency(),
        )?;
        let extractor = link_extractor(&working, self.pipeline.feature_steps().to_vec())?;
        if extractor.feature_dimension() != self.classifier.data().feature_dimension() {
            return Err("Link feature width differs from model training".into());
        }
        let mut best = BoundedLongLongPriorityQueue::max(top_n);
        let mut links_considered = 0;
        use crate::task::progress::ProgressTracker;
        self.progress_tracker.begin_subtask();
        let result: Result<(), String> = (|| {
            for (a, b) in endpoints.pairs() {
                if !self.termination_flag.running() {
                    return Err("Link prediction terminated".into());
                }
                if known.contains(&(a, b)) {
                    continue;
                }
                links_considered += 1;
                let features = extractor.extract_features_for_pair(a, b);
                if features.iter().any(|value| !value.is_finite()) {
                    return Err("Link features must be finite".into());
                }
                let score =
                    positive_probability(&self.classifier.predict_probabilities(&features))?;
                if score >= threshold {
                    best.offer(a.get() as i64, b.get() as i64, score);
                }
            }
            Ok(())
        })();
        self.progress_tracker.end_subtask();
        result?;
        Ok(Box::new(ExhaustiveLinkPredictionResult::new(
            Arc::new(best),
            links_considered,
        )))
    }
}
