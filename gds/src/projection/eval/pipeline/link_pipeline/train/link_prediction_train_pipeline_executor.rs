use std::collections::HashSet;
use std::sync::Arc;

use super::link_features_and_labels_extractor::extract_labeled_pairs;
use super::link_prediction_relationship_sampler::{LinkPair, LinkPredictionRelationshipSampler};
use super::{LinkPredictionTrain, LinkPredictionTrainConfig, NEGATIVE, POSITIVE};

use crate::ml::models::Classifier;
use crate::ml::training::statistics::TrainingStatistics;
use crate::projection::eval::pipeline::link_pipeline::{
    LinkFeatureExtractor, LinkFeatureStep, LinkPredictionPredictPipeline,
    LinkPredictionTrainingPipeline,
};
use crate::projection::eval::pipeline::{
    ExecutableNodePropertyStep, NodePropertyStepExecutor, Pipeline,
};
use crate::projection::RelationshipType;
use crate::task::concurrency::TerminationFlag;
use crate::types::graph_store::{DefaultGraphStore, GraphStore};
use crate::types::schema::Direction;

pub struct LinkPredictionTrainPipelineExecutor;

pub struct LinkPredictionTrainPipelineResult {
    pub model: Arc<dyn Classifier>,
    pub prediction_pipeline: LinkPredictionPredictPipeline,
    pub training_statistics: TrainingStatistics,
}

impl LinkPredictionTrainPipelineExecutor {
    pub fn execute(
        graph: &DefaultGraphStore,
        pipeline: &LinkPredictionTrainingPipeline,
        config: &LinkPredictionTrainConfig,
        concurrency: usize,
    ) -> Result<LinkPredictionTrainPipelineResult, String> {
        pipeline.validate_before_execution()?;
        config.validate()?;
        if concurrency == 0 {
            return Err("Link Prediction concurrency must be positive".into());
        }
        for step in pipeline.node_property_steps() {
            if step
                .config()
                .get("relationshipWeightProperty")
                .is_some_and(|value| !value.is_null())
            {
                return Err("Link Prediction feature-input splitting currently supports unweighted node-property steps".into());
            }
        }
        if config.metrics() != ["AUCPR"] {
            return Err("Link Prediction training currently supports AUCPR".into());
        }
        let splits = LinkPredictionRelationshipSampler::split_and_sample_relationships(
            graph,
            config,
            pipeline.split_config(),
        )?;
        let target = RelationshipType::of(config.target_relationship_type());
        let mut working = graph.clone();
        let available = graph
            .relationship_types()
            .into_iter()
            .filter(|ty| {
                *ty != target
                    && Some(ty.name()) != pipeline.split_config().negative_relationship_type()
            })
            .map(|ty| ty.name().to_owned())
            .collect();
        working
            .delete_relationships(&target)
            .map_err(|error| error.to_string())?;

        let feature_type = pipeline
            .split_config()
            .feature_input_relationship_type()
            .clone();
        if graph.has_relationship_type(&feature_type) {
            return Err(format!(
                "Feature-input Link type {feature_type} already exists"
            ));
        }
        let mut outgoing = vec![Vec::new(); working.node_count()];
        for (source, target) in splits.feature_input {
            outgoing[source.get() as usize].push(target);
            outgoing[target.get() as usize].push(source);
        }
        let working = working
            .with_added_relationship_type_preserve_name(
                feature_type.clone(),
                outgoing,
                Direction::Undirected,
            )
            .map_err(|error| error.to_string())?;
        let working = prepare_link_features(
            Arc::new(working),
            pipeline.node_property_steps(),
            config.source_node_label(),
            config.target_node_label(),
            vec![feature_type.name().to_owned()],
            available,
            concurrency,
        )?;
        let extractor = link_extractor(&working, pipeline.link_feature_steps())?;
        let termination = TerminationFlag::running_true();
        let train = extract_labeled_pairs(
            &extractor,
            splits.train.into_iter().map(label_pair),
            &termination,
        )?;
        let test = extract_labeled_pairs(
            &extractor,
            splits.test.into_iter().map(label_pair),
            &termination,
        )?;
        let (model, statistics) =
            LinkPredictionTrain::compute(train, test, pipeline, config, concurrency)?.into_parts();
        Ok(LinkPredictionTrainPipelineResult {
            model: Arc::from(model),
            prediction_pipeline: LinkPredictionPredictPipeline::from_training_pipeline(pipeline),
            training_statistics: statistics,
        })
    }
}

pub(crate) fn prepare_link_features(
    mut working: Arc<DefaultGraphStore>,
    steps: &[Box<dyn ExecutableNodePropertyStep>],
    source: &str,
    target: &str,
    relationship_types: Vec<String>,
    available: HashSet<String>,
    concurrency: usize,
) -> Result<Arc<DefaultGraphStore>, String> {
    if steps.is_empty() {
        return Ok(working);
    }
    let mut produced = HashSet::new();
    for step in steps {
        let name = step.mutate_node_property();
        if working.has_node_property(name) || !produced.insert(name) {
            return Err(format!(
                "Link Prediction node property step would overwrite {name}"
            ));
        }
    }
    let mut labels: Vec<_> = if source == "*" || target == "*" {
        working
            .node_labels()
            .into_iter()
            .map(|label| label.name().to_owned())
            .collect()
    } else if source == target {
        vec![source.to_owned()]
    } else {
        vec![source.to_owned(), target.to_owned()]
    };
    labels.sort();
    let mut executor =
        NodePropertyStepExecutor::new(labels, relationship_types, available, concurrency);
    executor
        .validate_node_property_steps_context_configs(&working, steps)
        .map_err(|e| e.to_string())?;
    executor
        .execute_node_property_steps(&mut working, steps)
        .map_err(|e| e.to_string())?;
    Ok(working)
}

pub(crate) fn link_extractor(
    graph: &DefaultGraphStore,
    steps: Vec<Box<dyn LinkFeatureStep>>,
) -> Result<LinkFeatureExtractor, String> {
    for property in steps.iter().flat_map(|step| step.input_node_properties()) {
        if !graph.has_node_property(&property) {
            return Err(format!("Link feature node property {property} is missing"));
        }
    }
    let extractor = LinkFeatureExtractor::of(graph.get_graph().as_ref(), steps);
    if extractor.feature_dimension() == 0 {
        return Err("Link Prediction requires at least one feature value per pair".into());
    }
    Ok(extractor)
}

pub(crate) fn positive_probability(probabilities: &[f64]) -> Result<f64, String> {
    probabilities
        .get(POSITIVE as usize)
        .copied()
        .filter(|p| (0.0..=1.0).contains(p))
        .ok_or_else(|| "Link classifier returned an invalid positive probability".into())
}

fn label_pair((pair, positive): (LinkPair, bool)) -> Result<(LinkPair, i32), String> {
    Ok((pair, if positive { POSITIVE } else { NEGATIVE }))
}
