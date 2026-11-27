use std::collections::HashMap;
use std::sync::Arc;

use super::link_prediction_train_pipeline_executor::positive_probability;
use super::{FeaturesAndLabels, LinkPredictionTrainConfig, LinkPredictionTrainResult, POSITIVE};
use crate::collections::HugeIntArray;
use crate::ml::metrics::link::{LinkMetric, SignedProbabilitiesBuilder};
use crate::ml::metrics::{EvaluationScores, ModelCandidateStats, ModelSpecificMetricsHandler};
use crate::ml::models::{
    try_create_trainer_config_from_map, Classifier, ClassifierTrainerFactory, DenseFeatures,
    Features, TrainingMethod,
};
use crate::ml::splitting::StratifiedKFoldSplitter;
use crate::ml::training::statistics::TrainingStatistics;
use crate::projection::eval::pipeline::{LinkPredictionTrainingPipeline, TrainingPipeline};
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::progress::NoopProgressTracker;
use serde_json::json;

/// Selects a classifier on folds of the labeled training pairs, then fits it
/// to the full training split and scores the held-out pairs.
pub struct LinkPredictionTrain;

impl LinkPredictionTrain {
    pub fn compute(
        train: FeaturesAndLabels,
        test: FeaturesAndLabels,
        pipeline: &LinkPredictionTrainingPipeline,
        config: &LinkPredictionTrainConfig,
        concurrency: usize,
    ) -> Result<LinkPredictionTrainResult, String> {
        let (rows, labels) = train.into_parts();
        let features = DenseFeatures::try_new(rows).map_err(|error| error.to_string())?;
        let (test_rows, test_labels) = test.into_parts();
        let test_features = DenseFeatures::try_new(test_rows).map_err(|error| error.to_string())?;
        let fold_count = pipeline.split_config().validation_folds() as usize;
        let positive_count = labels.iter().filter(|&&label| label == POSITIVE).count();
        if positive_count.min(labels.len() - positive_count) < fold_count {
            return Err(format!(
                "Each Link class needs at least {fold_count} training examples for validation"
            ));
        }

        let ids = Arc::new((0..labels.len() as i64).collect::<Vec<_>>());
        let fold_labels = labels.clone();
        let folds = StratifiedKFoldSplitter::new(
            fold_count,
            Arc::clone(&ids),
            move |id| fold_labels[id as usize] as i64,
            config.random_seed(),
            [0, 1].into_iter().collect(),
        )
        .try_splits()
        .map_err(|error| error.to_string())?;
        let label_array = HugeIntArray::from_vec(labels);
        let termination = TerminationFlag::running_true();
        let fit = |candidate: &dyn crate::ml::models::TrainerConfigTrait, ids: &[i64]| {
            let mut progress = NoopProgressTracker;
            let metric_handler = ModelSpecificMetricsHandler::noop();
            let trainer = ClassifierTrainerFactory::create(
                candidate,
                2,
                &termination,
                &mut progress,
                &Concurrency::of(concurrency),
                config.random_seed(),
                false,
                &metric_handler,
            );
            trainer.train(
                &features,
                &label_array,
                &Arc::new(ids.iter().map(|&id| id as u64).collect()),
            )
        };
        let train_score = |model: &dyn Classifier, ids: &[i64]| {
            score_aucpr(
                model,
                &features,
                ids.iter()
                    .map(|&id| (id as usize, label_array.get(id as usize) == POSITIVE)),
                config.negative_class_weight(),
            )
        };
        let mut candidates = Vec::new();
        let mut methods: Vec<_> = pipeline.training_parameter_space().iter().collect();
        methods.sort_by_key(|(method, _)| method.to_string());
        for (method, configs) in methods {
            let ml_method = match method {
                crate::projection::eval::pipeline::TrainingMethod::LogisticRegression => {
                    TrainingMethod::LogisticRegression
                }
                crate::projection::eval::pipeline::TrainingMethod::RandomForestClassification => {
                    TrainingMethod::RandomForestClassification
                }
                crate::projection::eval::pipeline::TrainingMethod::MLPClassification => {
                    TrainingMethod::MLPClassification
                }
                _ => {
                    return Err(format!(
                        "Unsupported Link Prediction training method {method}"
                    ))
                }
            };
            for candidate in configs {
                if !candidate.is_concrete() {
                    return Err(
                        "Link Prediction currently requires fixed trainer parameters".into(),
                    );
                }
                let parameters = candidate.to_map();
                let config = try_create_trainer_config_from_map(parameters.clone(), ml_method)?;
                candidates.push((
                    json!({"method": method.to_string(), "config": parameters}),
                    config,
                ));
            }
        }
        if candidates.is_empty() {
            return Err("Link Prediction needs a model candidate".into());
        }
        let mut statistics = TrainingStatistics::new(&[Box::new(LinkMetric::AUCPR)]);
        for (parameters, candidate) in &candidates {
            let mut train = Vec::new();
            let mut validation = Vec::new();
            for fold in &folds {
                let fold_train = fold.train_set();
                let model = fit(candidate.as_ref(), &fold_train);
                train.push(train_score(model.as_ref(), &fold_train)?);
                validation.push(train_score(model.as_ref(), &fold.test_set())?);
            }
            statistics.add_candidate_stats(ModelCandidateStats::new(
                parameters.clone(),
                HashMap::from([("AUCPR".into(), summarize(&train))]),
                HashMap::from([("AUCPR".into(), summarize(&validation))]),
            ));
        }
        let model = fit(candidates[statistics.best_trial_idx()].1.as_ref(), &ids);
        statistics.add_outer_train_score("AUCPR".into(), train_score(model.as_ref(), &ids)?);
        statistics.add_test_score(
            "AUCPR".into(),
            score_aucpr(
                model.as_ref(),
                &test_features,
                test_labels
                    .iter()
                    .enumerate()
                    .map(|(i, &label)| (i, label == POSITIVE)),
                config.negative_class_weight(),
            )?,
        );
        Ok(LinkPredictionTrainResult::new(model, statistics))
    }
}

fn score_aucpr(
    classifier: &dyn Classifier,
    features: &DenseFeatures,
    rows: impl Iterator<Item = (usize, bool)>,
    weight: f64,
) -> Result<f64, String> {
    let mut signed = SignedProbabilitiesBuilder::new(rows.size_hint().0);
    for (index, positive) in rows {
        let vector = features.get(index);
        let probabilities = classifier.predict_probabilities(vector);
        let score = positive_probability(&probabilities)?;
        signed.add_probability(score, positive);
    }
    Ok(LinkMetric::AUCPR.compute(&signed.build(), weight))
}

fn summarize(values: &[f64]) -> EvaluationScores {
    EvaluationScores::new(
        values.iter().sum::<f64>() / values.len() as f64,
        values.iter().copied().fold(f64::INFINITY, f64::min),
        values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    )
}
