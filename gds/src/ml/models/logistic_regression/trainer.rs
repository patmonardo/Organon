use super::classifier::LogisticRegressionClassifier;
use super::config::LogisticRegressionTrainConfig;
use super::data::LogisticRegressionData;
use super::objective::LogisticRegressionObjective;
use crate::collections::HugeIntArray;
use crate::ml::core::batch::from_array;
use crate::ml::gradient_descent::GradientDescentConfig;
use crate::ml::gradient_descent::Training;
use crate::ml::models::Classifier;
use crate::ml::models::ClassifierTrainer;
use crate::ml::models::Features;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{NoopProgressTracker, ProgressTracker};
use parking_lot::RwLock;
use std::sync::Arc;

/// Trainer for logistic regression models
#[derive(Debug)]
pub struct LogisticRegressionTrainer {
    train_config: LogisticRegressionTrainConfig,
    number_of_classes: usize,
    termination_flag: TerminationFlag,
    reduce_class_count: bool,
    concurrency: usize,
}

impl LogisticRegressionTrainer {
    /// Creates a new LogisticRegressionTrainer
    pub fn new(
        train_config: LogisticRegressionTrainConfig,
        number_of_classes: usize,
        reduce_class_count: bool,
        termination_flag: impl Into<TerminationFlag>,
        concurrency: usize,
    ) -> Self {
        Self {
            train_config,
            number_of_classes,
            termination_flag: termination_flag.into(),
            reduce_class_count,
            concurrency,
        }
    }
}

impl ClassifierTrainer for LogisticRegressionTrainer {
    fn train(
        &self,
        features: &dyn Features,
        labels: &HugeIntArray,
        train_set: &Arc<Vec<u64>>,
    ) -> Box<dyn Classifier> {
        self.train_with_progress(features, labels, train_set, &mut NoopProgressTracker)
    }

    fn train_with_progress(
        &self,
        features: &dyn Features,
        labels: &HugeIntArray,
        train_set: &Arc<Vec<u64>>,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Box<dyn Classifier> {
        self.termination_flag.assert_running();
        let data = if self.reduce_class_count {
            LogisticRegressionData::with_reduced_class_count(
                features.feature_dimension(),
                self.number_of_classes,
            )
        } else {
            LogisticRegressionData::standard(features.feature_dimension(), self.number_of_classes)
        };

        let classifier = LogisticRegressionClassifier::from(data);

        // Convert HugeIntArray to Vec<i32> for labels
        let labels_vec: Vec<i32> = (0..labels.size()).map(|i| labels.get(i)).collect();
        let labels_arc = Arc::new(RwLock::new(labels_vec));

        let objective = LogisticRegressionObjective::new(
            classifier.clone(),
            self.train_config.penalty,
            features,
            labels_arc,
            self.train_config.focus_weight,
            self.train_config.class_weights.clone().unwrap_or_default(),
        );

        let training = Training::new(
            GradientDescentConfig::builder()
                .batch_size(self.train_config.batch_size)
                .learning_rate(self.train_config.learning_rate)
                .max_epochs(self.train_config.max_epochs)
                .tolerance(self.train_config.tolerance)
                .build()
                .unwrap(),
            train_set.len(),
            self.termination_flag.clone(),
        );

        let queue_supplier = || from_array(Arc::clone(train_set), self.train_config.batch_size);

        training.train_with_progress(
            &objective,
            queue_supplier,
            self.concurrency,
            progress_tracker,
        );

        Box::new(classifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct UnitFeatures;

    impl Features for UnitFeatures {
        fn size(&self) -> usize {
            4
        }

        fn get(&self, _: usize) -> &[f64] {
            &[1.0]
        }
    }

    #[test]
    fn trains_only_on_selected_node_ids() {
        let config = LogisticRegressionTrainConfig {
            max_epochs: 8,
            learning_rate: 0.2,
            ..Default::default()
        };
        let trainer =
            LogisticRegressionTrainer::new(config, 2, false, Arc::new(RwLock::new(false)), 1);
        let labels = HugeIntArray::from_vec(vec![0, 0, 1, 1]);
        for (class_id, ids) in [vec![0, 1], vec![2, 3]].into_iter().enumerate() {
            let classifier = trainer.train(&UnitFeatures, &labels, &Arc::new(ids));
            assert!(classifier.predict_probabilities(&[1.0])[class_id] > 0.9);
        }
    }

    #[test]
    fn default_class_weights_allow_unlabeled_nodes_outside_the_selection() {
        let labels = HugeIntArray::from_vec(vec![-1, -1, 1, 1]);
        let selected = Arc::new(vec![2, 3]);
        let train = |class_weights| {
            let config = LogisticRegressionTrainConfig {
                class_weights,
                max_epochs: 8,
                learning_rate: 0.2,
                ..Default::default()
            };
            let trainer =
                LogisticRegressionTrainer::new(config, 2, false, Arc::new(RwLock::new(false)), 1);
            trainer
                .train(&UnitFeatures, &labels, &selected)
                .predict_probabilities(&[1.0])
        };
        let explicit = train(Some(vec![1.0, 1.0]));
        assert!(explicit[1] > 0.9);
        assert_eq!(train(None), explicit);
        assert_eq!(train(Some(vec![])), explicit);
    }

    #[test]
    #[should_panic(expected = "classWeights list [1.0] has 1 entries, but it should have 2")]
    fn rejects_wrong_weight_count_before_evaluating_any_batch() {
        let config = LogisticRegressionTrainConfig {
            class_weights: Some(vec![1.0]),
            ..Default::default()
        };
        let trainer =
            LogisticRegressionTrainer::new(config, 2, false, Arc::new(RwLock::new(false)), 1);
        trainer.train(
            &UnitFeatures,
            &HugeIntArray::from_vec(vec![0; 4]),
            &Arc::new(vec![]),
        );
    }

    #[test]
    #[should_panic(
        expected = "Invalid class label -1 for selected node 2; expected a class in 0..2"
    )]
    fn rejects_negative_labels_on_selected_nodes() {
        let trainer = LogisticRegressionTrainer::new(
            LogisticRegressionTrainConfig::default(),
            2,
            false,
            Arc::new(RwLock::new(false)),
            1,
        );
        let labels = HugeIntArray::from_vec(vec![0, 0, -1, 1]);
        trainer.train(&UnitFeatures, &labels, &Arc::new(vec![2, 3]));
    }
}
