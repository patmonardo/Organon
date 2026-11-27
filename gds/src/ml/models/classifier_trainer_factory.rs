use crate::collections::HugeIntArray;
use crate::ml::metrics::ModelSpecificMetricsHandler;
use crate::ml::models::logistic_regression::{
    LogisticRegressionTrainConfig, LogisticRegressionTrainer,
};
use crate::ml::models::mlp::{MLPClassifierTrainConfig, MLPClassifierTrainer};
use crate::ml::models::random_forest::{
    RandomForestClassifierTrainer, RandomForestClassifierTrainerConfig,
};
use crate::ml::models::svm::{SVMClassifierTrainConfig, SVMClassifierTrainer};
use crate::ml::models::{
    base::TrainerConfigTrait, Classifier, ClassifierTrainer, Features, TrainingMethod,
};
use crate::task::concurrency::Concurrency;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use parking_lot::Mutex;
use std::sync::Arc;

/// Factory for creating classifier trainers from configuration.
pub struct ClassifierTrainerFactory;

impl ClassifierTrainerFactory {
    /// Create a classifier trainer from configuration.
    #[allow(clippy::too_many_arguments)]
    pub fn create<'a>(
        config: &dyn TrainerConfigTrait,
        number_of_classes: usize,
        termination_flag: &TerminationFlag,
        progress_tracker: &'a mut dyn ProgressTracker,
        concurrency: &Concurrency,
        random_seed: Option<u64>,
        reduce_class_count: bool,
        metrics_handler: &ModelSpecificMetricsHandler,
    ) -> Box<dyn ClassifierTrainer + 'a> {
        let trainer: Box<dyn ClassifierTrainer> = match config.method() {
            TrainingMethod::LogisticRegression => {
                let lr_config = (config as &dyn std::any::Any)
                    .downcast_ref::<LogisticRegressionTrainConfig>()
                    .expect("Invalid config type for LogisticRegression");
                Box::new(LogisticRegressionTrainer::new(
                    lr_config.clone(),
                    number_of_classes,
                    reduce_class_count,
                    termination_flag.clone(),
                    concurrency.value(),
                ))
            }
            TrainingMethod::RandomForestClassification => {
                // In Java: new RandomForestClassifierTrainer(...)
                let rf_config = (config as &dyn std::any::Any)
                    .downcast_ref::<RandomForestClassifierTrainerConfig>()
                    .expect("Invalid config type for RandomForestClassification");

                Box::new(RandomForestClassifierTrainer::for_training(
                    *concurrency,
                    number_of_classes,
                    rf_config.clone(),
                    random_seed,
                    None,
                    termination_flag.clone(),
                    Arc::new(metrics_handler.clone()),
                ))
            }
            TrainingMethod::MLPClassification => {
                // In Java: new MLPClassifierTrainer(numberOfClasses, (MLPClassifierTrainConfig) config, randomSeed, ...)
                let mlp_config = (config as &dyn std::any::Any)
                    .downcast_ref::<MLPClassifierTrainConfig>()
                    .expect("Invalid config type for MLPClassification");
                Box::new(
                    MLPClassifierTrainer::new(
                        number_of_classes,
                        mlp_config.clone(),
                        random_seed,
                        concurrency.value(),
                    )
                    .with_termination_flag(termination_flag.clone()),
                )
            }
            TrainingMethod::SVMClassification => {
                let svm_config = (config as &dyn std::any::Any)
                    .downcast_ref::<SVMClassifierTrainConfig>()
                    .expect("Invalid config type for SVMClassification");
                Box::new(SVMClassifierTrainer::new(
                    number_of_classes,
                    svm_config.clone(),
                ))
            }
            _ => panic!(
                "No such training method for classifier: {:?}",
                config.method()
            ),
        };
        Box::new(TrackedClassifierTrainer {
            trainer,
            progress_tracker: Mutex::new(progress_tracker),
        })
    }
}

struct TrackedClassifierTrainer<'a> {
    trainer: Box<dyn ClassifierTrainer>,
    progress_tracker: Mutex<&'a mut dyn ProgressTracker>,
}

impl ClassifierTrainer for TrackedClassifierTrainer<'_> {
    fn train(
        &self,
        features: &dyn Features,
        labels: &HugeIntArray,
        train_set: &Arc<Vec<u64>>,
    ) -> Box<dyn Classifier> {
        self.trainer.train_with_progress(
            features,
            labels,
            train_set,
            &mut **self.progress_tracker.lock(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::HugeDoubleArray;
    use crate::ml::decision_tree::ClassifierImpurityCriterionType;
    use crate::ml::models::linear_regression::LinearRegressionTrainConfig;
    use crate::ml::models::{DenseFeatures, RandomForestConfig, RegressionTrainerFactory};
    use crate::task::memory::MemoryRange;
    use crate::task::progress::tasks::LogLevel;
    use crate::task::progress::{TaskProgressTracker, Tasks};
    use std::panic::{catch_unwind, AssertUnwindSafe};

    #[derive(Default)]
    struct RecordingTracker {
        messages: Vec<String>,
        cancel_on_message: Option<TerminationFlag>,
    }

    impl ProgressTracker for RecordingTracker {
        fn log_message(&mut self, _: LogLevel, message: &str) {
            self.messages.push(message.to_owned());
            if let Some(flag) = &self.cancel_on_message {
                flag.request_termination();
            }
        }

        fn set_estimated_resource_footprint(&mut self, _: MemoryRange) {}
        fn requested_concurrency(&mut self, _: Concurrency) {}
        fn begin_subtask(&mut self) {}
        fn end_subtask(&mut self) {}
        fn end_subtask_with_failure(&mut self) {}
        fn log_progress(&mut self, _: usize) {}
        fn log_progress_with_message(&mut self, _: usize, _: &str) {}
        fn set_volume(&mut self, _: usize) {}
        fn current_volume(&mut self) -> usize {
            0
        }
        fn log_debug(&mut self, _: &dyn Fn() -> String) {}
        fn release(&mut self) {}
        fn set_steps(&mut self, _: usize) {}
        fn log_steps(&mut self, _: usize) {}
    }

    fn assert_cancelled(fit: impl FnOnce()) {
        let error =
            catch_unwind(AssertUnwindSafe(fit)).expect_err("cancelled fit returned a model");
        let message = error.downcast_ref::<String>().expect("termination message");
        assert!(message.contains("terminated"), "{message}");
    }

    #[test]
    fn classifier_factory_reports_progress_and_observes_cancellation_during_fit() {
        let logistic = LogisticRegressionTrainConfig::default();
        let mlp = MLPClassifierTrainConfig::default();
        let features = DenseFeatures::new(vec![vec![0.0], vec![1.0]]);
        let labels = HugeIntArray::from_vec(vec![0, 1]);
        let train_set = Arc::new(vec![0, 1]);

        for config in [&logistic as &dyn TrainerConfigTrait, &mlp] {
            let termination_flag = TerminationFlag::default();
            let mut tracker = RecordingTracker {
                cancel_on_message: Some(termination_flag.clone()),
                ..Default::default()
            };
            let trainer = ClassifierTrainerFactory::create(
                config,
                2,
                &termination_flag,
                &mut tracker,
                &Concurrency::single_threaded(),
                Some(42),
                false,
                &ModelSpecificMetricsHandler::noop(),
            );
            assert_cancelled(|| {
                trainer.train(&features, &labels, &train_set);
            });
            drop(trainer);
            assert_eq!(tracker.messages.len(), 1);
            assert!(tracker.messages[0].starts_with("Initial loss"));
        }
    }

    #[test]
    fn classifier_factory_logs_forest_training_to_the_callers_tracker() {
        let config = RandomForestClassifierTrainerConfig {
            forest: RandomForestConfig {
                num_decision_trees: 2,
                max_features_ratio: Some(1.0),
                ..Default::default()
            },
            criterion: ClassifierImpurityCriterionType::Gini,
        };
        let features = DenseFeatures::new(vec![vec![0.0], vec![1.0]]);
        let labels = HugeIntArray::from_vec(vec![0, 1]);
        let mut tracker = RecordingTracker::default();
        let trainer = ClassifierTrainerFactory::create(
            &config,
            2,
            &TerminationFlag::default(),
            &mut tracker,
            &Concurrency::of(2),
            Some(42),
            false,
            &ModelSpecificMetricsHandler::noop(),
        );
        trainer.train(&features, &labels, &Arc::new(vec![0, 1]));
        drop(trainer);
        assert_eq!(
            tracker.messages,
            [
                "Trained decision tree 1 out of 2",
                "Trained decision tree 2 out of 2"
            ]
        );
    }

    #[test]
    fn regression_factory_observes_cancellation_requested_after_creation() {
        let termination_flag = TerminationFlag::default();
        let trainer = RegressionTrainerFactory::create(
            &LinearRegressionTrainConfig::default(),
            &termination_flag,
            TaskProgressTracker::new(Tasks::leaf("linear regression".to_string())),
            &Concurrency::single_threaded(),
            None,
        );
        termination_flag.request_termination();
        let features = DenseFeatures::new(vec![vec![0.0], vec![1.0]]);
        let targets = HugeDoubleArray::from_vec(vec![0.0, 1.0]);
        assert_cancelled(|| {
            trainer.train(&features, &targets, &Arc::new(vec![0, 1]));
        });
    }
}
