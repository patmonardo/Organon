use crate::ml::metrics::Metric;
use crate::ml::metrics::MetricConsumer;
use crate::ml::metrics::ModelCandidateStats;
use crate::ml::metrics::ModelSpecificMetricsHandler;
use crate::ml::metrics::ModelStatsBuilder;
use crate::ml::models::TrainerConfig;
use crate::ml::splitting::{StratifiedKFoldSplitter, StratifiedSplitError};
use crate::task::concurrency::TerminationFlag;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::Mutex;

use super::statistics::TrainingStatistics;

/// ReadOnlyHugeLongArray - simple wrapper for array of node IDs
/// This is a simplified version matching Java's ReadOnlyHugeLongArray
type ReadOnlyHugeLongArray = Arc<Vec<i64>>;

/// Cross validation for model selection
pub struct CrossValidation<MODEL> {
    termination_flag: TerminationFlag,
    metrics: Vec<Box<dyn Metric>>,
    validation_folds: usize,
    random_seed: Option<u64>,
    model_trainer: ModelTrainer<MODEL>,
    model_evaluator: ModelEvaluator<MODEL>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CrossValidationError {
    #[error("Cross-validation was terminated")]
    Terminated,
    #[error("Invalid cross-validation split: {0}")]
    InvalidSplit(#[from] StratifiedSplitError),
    #[error("No model candidate produced a complete, finite main validation score")]
    NoValidCandidate,
}

/// Model trainer function type
pub type ModelTrainer<MODEL> = Box<
    dyn Fn(ReadOnlyHugeLongArray, &dyn TrainerConfig, &ModelSpecificMetricsHandler, &str) -> MODEL
        + Send
        + Sync,
>;

/// Model evaluator function type
pub type ModelEvaluator<MODEL> =
    Box<dyn Fn(ReadOnlyHugeLongArray, &MODEL, &mut dyn MetricConsumer) + Send + Sync>;

struct LockedStatsConsumer {
    builder: Arc<Mutex<ModelStatsBuilder>>,
}

impl LockedStatsConsumer {
    fn new(builder: Arc<Mutex<ModelStatsBuilder>>) -> Self {
        Self { builder }
    }
}

impl MetricConsumer for LockedStatsConsumer {
    fn consume(&mut self, metric: &dyn Metric, value: f64) {
        if let Ok(mut builder) = self.builder.lock() {
            builder.update(metric, value);
        }
    }
}

impl<MODEL> CrossValidation<MODEL> {
    /// Creates a new CrossValidation instance
    pub fn new(
        termination_flag: impl Into<TerminationFlag>,
        metrics: Vec<Box<dyn Metric>>,
        validation_folds: usize,
        random_seed: Option<u64>,
        model_trainer: ModelTrainer<MODEL>,
        model_evaluator: ModelEvaluator<MODEL>,
    ) -> Self {
        Self {
            termination_flag: termination_flag.into(),
            metrics,
            validation_folds,
            random_seed,
            model_trainer,
            model_evaluator,
        }
    }

    /// Selects the best model through cross validation
    pub fn select_model(
        &self,
        outer_train_set: ReadOnlyHugeLongArray,
        targets: impl Fn(u64) -> i64 + Send + Sync + 'static,
        distinct_internal_targets: BTreeSet<i64>,
        training_statistics: &mut TrainingStatistics,
        model_candidates: impl Iterator<Item = Box<dyn TrainerConfig>>,
    ) -> Result<(), CrossValidationError> {
        self.check_termination()?;
        log::debug!("Creating validation folds");

        let validation_splits = StratifiedKFoldSplitter::new(
            self.validation_folds,
            outer_train_set,
            move |node_id: i64| targets(node_id as u64),
            self.random_seed,
            distinct_internal_targets,
        )
        .try_splits()?;

        log::debug!("Selecting best model");

        for (trial, model_params) in model_candidates.enumerate() {
            log::debug!("Starting trial {}", trial + 1);

            self.check_termination()?;

            log::info!(
                "Method: {:?}, Parameters: {:?}",
                model_params.method(),
                model_params.to_map()
            );

            let mut validation_stats_builder = ModelStatsBuilder::new(validation_splits.len());
            let mut train_stats_builder = ModelStatsBuilder::new(validation_splits.len());

            for (fold, split) in validation_splits.iter().enumerate() {
                self.check_termination()?;
                let validation_fold = Arc::new(Mutex::new(ModelStatsBuilder::new(1)));
                let metrics_handler = ModelSpecificMetricsHandler::for_stats_builder(
                    &self.metrics,
                    Arc::clone(&validation_fold),
                );
                let mut train_fold = ModelStatsBuilder::new(1);
                let train_set = split.train_set();
                let validation_set = split.test_set();

                log::debug!("Starting fold {} training", fold + 1);
                let trained_model = (self.model_trainer)(
                    train_set.clone(),
                    &*model_params,
                    &metrics_handler,
                    "DEBUG",
                );
                self.check_termination()?;
                log::debug!("Finished fold {} training", fold + 1);

                let mut validation_consumer =
                    LockedStatsConsumer::new(Arc::clone(&validation_fold));
                (self.model_evaluator)(validation_set, &trained_model, &mut validation_consumer);
                self.check_termination()?;
                (self.model_evaluator)(train_set, &trained_model, &mut train_fold);
                self.check_termination()?;
                let validation_fold = validation_fold
                    .lock()
                    .expect("validation fold stats builder mutex poisoned");
                validation_stats_builder.add_fold(&validation_fold);
                train_stats_builder.add_fold(&train_fold);
            }

            self.check_termination()?;
            let candidate_stats = ModelCandidateStats::new(
                serde_json::to_value(model_params.to_map()).unwrap(),
                train_stats_builder.build(),
                validation_stats_builder.build(),
            );
            training_statistics.add_candidate_stats(candidate_stats);

            let validation_stats = training_statistics.validation_metrics_avg(trial);
            let train_stats = training_statistics.train_metrics_avg(trial);
            let main_metric = training_statistics.get_main_metric(trial);

            if let Some(main_metric) = main_metric {
                log::info!(
                    "Main validation metric ({}): {:.4}",
                    training_statistics.evaluation_metric(),
                    main_metric
                );
            }
            log::info!("Validation metrics: {:?}", validation_stats);
            log::info!("Training metrics: {:?}", train_stats);

            log::debug!("Completed trial {}", trial + 1);
        }

        self.check_termination()?;
        let (best_trial, best_trial_score) = training_statistics
            .best_trial()
            .ok_or(CrossValidationError::NoValidCandidate)?;
        log::info!(
            "Best trial was Trial {} with main validation metric {:.4}",
            best_trial + 1,
            best_trial_score
        );
        Ok(())
    }

    fn check_termination(&self) -> Result<(), CrossValidationError> {
        if self.termination_flag.running() {
            Ok(())
        } else {
            Err(CrossValidationError::Terminated)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::metrics::regression::RegressionMetric;
    use crate::ml::metrics::OutOfBagError;
    use crate::ml::models::linear_regression::LinearRegressionTrainConfig;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const METRIC: RegressionMetric = RegressionMetric::MeanSquaredError;

    fn candidate() -> Box<dyn TrainerConfig> {
        Box::new(LinearRegressionTrainConfig::default())
    }

    #[test]
    fn cancellation_during_validation_does_not_record_an_incomplete_trial() {
        let termination = TerminationFlag::default();
        let evaluations = Arc::new(AtomicUsize::new(0));
        let cross_validation = CrossValidation::new(
            termination.clone(),
            vec![Box::new(METRIC)],
            2,
            Some(42),
            Box::new(|_, _, _, _| ()),
            Box::new({
                let evaluations = Arc::clone(&evaluations);
                move |_, _, metric_consumer| {
                    metric_consumer.consume(&METRIC, 0.5);
                    // Four evaluations finish the first trial. Stop during the next one.
                    if evaluations.fetch_add(1, Ordering::Relaxed) == 4 {
                        termination.request_termination();
                    }
                }
            }),
        );
        let mut stats = TrainingStatistics::new(&[Box::new(METRIC)]);
        let result = cross_validation.select_model(
            Arc::new(vec![0, 1, 2, 3]),
            |_| 0,
            BTreeSet::from([0]),
            &mut stats,
            [candidate(), candidate()].into_iter(),
        );
        assert_eq!(result, Err(CrossValidationError::Terminated));
        assert_eq!(evaluations.load(Ordering::Relaxed), 5);
        assert_eq!(stats.best_trial(), Some((0, 0.5)));
        assert_eq!(
            stats.to_map()["modelCandidates"].as_array().unwrap().len(),
            1
        );
    }

    #[test]
    fn model_selection_requires_a_finite_validation_score() {
        let cross_validation = CrossValidation::new(
            TerminationFlag::default(),
            vec![Box::new(METRIC)],
            2,
            Some(42),
            Box::new(|_, _, _, _| ()),
            Box::new(|_, _, consumer| consumer.consume(&METRIC, f64::NAN)),
        );
        let mut stats = TrainingStatistics::new(&[Box::new(METRIC)]);
        let result = cross_validation.select_model(
            Arc::new(vec![0, 1, 2, 3]),
            |_| 0,
            BTreeSet::from([0]),
            &mut stats,
            [candidate()].into_iter(),
        );
        assert_eq!(result, Err(CrossValidationError::NoValidCandidate));
    }

    #[test]
    fn each_fold_must_report_a_metric_exactly_once() {
        let fit_count = AtomicUsize::new(0);
        let cross_validation = CrossValidation::new(
            TerminationFlag::default(),
            vec![Box::new(METRIC), Box::new(OutOfBagError::new())],
            2,
            Some(42),
            Box::new(move |_, _, handler, _| {
                let fit = fit_count.fetch_add(1, Ordering::Relaxed);
                if fit >= 4 {
                    handler.handle(&OutOfBagError::new(), 0.25);
                }
                fit
            }),
            Box::new(|_, &fit, consumer| match fit {
                0 | 4 => consumer.consume(&METRIC, 0.5),
                2 => {
                    consumer.consume(&METRIC, 0.0);
                    consumer.consume(&METRIC, 0.0);
                }
                5 => consumer.consume(&METRIC, 0.75),
                _ => {}
            }),
        );
        let mut stats = TrainingStatistics::new(&[Box::new(METRIC)]);
        cross_validation
            .select_model(
                Arc::new(vec![0, 1, 2, 3]),
                |_| 0,
                BTreeSet::from([0]),
                &mut stats,
                [candidate(), candidate(), candidate()].into_iter(),
            )
            .unwrap();

        assert_eq!(stats.get_main_metric(0), None);
        assert_eq!(stats.get_main_metric(1), None);
        assert_eq!(stats.best_trial(), Some((2, 0.625)));
        let winner = stats.best_candidate();
        let score = &winner.validation_stats[METRIC.name()];
        assert_eq!((score.min, score.max, score.avg), (0.5, 0.75, 0.625));
        assert_eq!(winner.validation_stats[OutOfBagError::NAME].avg, 0.25);
        assert!(!winner.training_stats.contains_key(OutOfBagError::NAME));
    }
}
