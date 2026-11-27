use crate::task::concurrency::{install_with_concurrency, Concurrency};
use rayon::prelude::*;

pub(super) fn train_trees<T: Send>(
    tree_count: usize,
    concurrency: Concurrency,
    train: impl Fn(usize) -> T + Sync,
    mut consume: impl FnMut(usize, T),
) {
    let worker_count = concurrency.value().min(tree_count);
    if worker_count <= 1 {
        for tree_index in 0..tree_count {
            consume(tree_index, train(tree_index));
        }
        return;
    }

    // Keep pending tree results bounded and consume them in tree order.
    let concurrency = Concurrency::of(worker_count);
    for start in (0..tree_count).step_by(worker_count) {
        let end = start + worker_count.min(tree_count - start);
        let trees: Vec<_> = install_with_concurrency(concurrency, || {
            (start..end).into_par_iter().map(&train).collect()
        });
        for (tree_index, tree) in (start..end).zip(trees) {
            consume(tree_index, tree);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::collections::{HugeDoubleArray, HugeIntArray};
    use crate::core::LogLevel;
    use crate::ml::decision_tree::ClassifierImpurityCriterionType;
    use crate::ml::metrics::{ModelSpecificMetricsHandler, OutOfBagError};
    use crate::ml::models::random_forest::*;
    use crate::ml::models::{ClassifierTrainer, DenseFeatures, Features, RegressorTrainer};
    use crate::task::concurrency::{Concurrency, TerminationFlag};
    use crate::task::progress::tasks::{TaskProgressTracker, Tasks};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    struct TestFeatures {
        rows: DenseFeatures,
        pool_size: AtomicUsize,
    }

    impl Features for TestFeatures {
        fn size(&self) -> usize {
            self.rows.size()
        }

        fn get(&self, id: usize) -> &[f64] {
            if rayon::current_thread_index().is_some() {
                self.pool_size
                    .fetch_max(rayon::current_num_threads(), Ordering::Relaxed);
            }
            self.rows.get(id)
        }
    }

    fn fixture() -> (TestFeatures, Arc<Vec<u64>>, RandomForestConfig) {
        let rows = (0..31).map(|i| vec![i as f64, (i % 7) as f64]).collect();
        let features = TestFeatures {
            rows: DenseFeatures::new(rows),
            pool_size: AtomicUsize::new(0),
        };
        let train_set = Arc::new((0..31).rev().collect());
        let config = RandomForestConfig {
            max_features_ratio: Some(0.5),
            num_samples_ratio: 0.75,
            num_decision_trees: 11,
            max_depth: 4,
            ..RandomForestConfig::default()
        };
        (features, train_set, config)
    }

    #[test]
    fn classifier_preserves_predictions_and_oob_across_worker_counts() {
        let (features, train_set, forest) = fixture();
        let labels = HugeIntArray::from_vec((0..31).map(|i| (i / 3) % 2).collect());
        let train = |workers| {
            let captured = Arc::new(Mutex::new(Vec::new()));
            let metrics = {
                let captured = Arc::clone(&captured);
                ModelSpecificMetricsHandler::new(&[Box::new(OutOfBagError::new())], move |_, v| {
                    captured.lock().unwrap().push(v);
                })
            };
            let trainer = RandomForestClassifierTrainer::new(
                Concurrency::of(workers),
                2,
                RandomForestClassifierTrainerConfig {
                    forest: forest.clone(),
                    criterion: ClassifierImpurityCriterionType::Gini,
                },
                Some(42),
                TaskProgressTracker::new(Tasks::leaf("forest classifier".to_string())),
                TerminationFlag::default(),
                Arc::new(metrics),
            );
            let model = trainer.train(&features, &labels, &train_set);
            let predictions: Vec<_> = (0..features.size())
                .map(|i| model.predict_probabilities(features.get(i)))
                .collect();
            let scores = captured.lock().unwrap().clone();
            assert_eq!(scores.len(), 1);
            assert!(scores[0] > 0.0 && scores[0] < 1.0);
            (predictions, scores)
        };

        assert_eq!(train(1), train(4));
        assert_eq!(features.pool_size.load(Ordering::Relaxed), 4);
    }

    #[test]
    fn classifier_reports_zero_oob_error_only_with_observations() {
        let (features, train_set, forest) = fixture();
        let labels = HugeIntArray::from_vec(vec![0; features.size()]);
        for (sample_ratio, expected) in [(0.0, vec![]), (0.1, vec![0.0])] {
            let scores = Arc::new(Mutex::new(Vec::new()));
            let captured = Arc::clone(&scores);
            let metrics = ModelSpecificMetricsHandler::new(
                &[Box::new(OutOfBagError::new())],
                move |_, value| captured.lock().unwrap().push(value),
            );
            let trainer = RandomForestClassifierTrainer::new(
                Concurrency::single_threaded(),
                2,
                RandomForestClassifierTrainerConfig {
                    forest: RandomForestConfig {
                        num_samples_ratio: sample_ratio,
                        num_decision_trees: 1,
                        ..forest.clone()
                    },
                    criterion: ClassifierImpurityCriterionType::Gini,
                },
                Some(42),
                TaskProgressTracker::new(Tasks::leaf("forest classifier".to_string())),
                TerminationFlag::default(),
                Arc::new(metrics),
            );
            trainer.train(&features, &labels, &train_set);
            assert_eq!(*scores.lock().unwrap(), expected);
        }
    }

    #[test]
    fn regressor_preserves_predictions_across_worker_counts() {
        let (features, train_set, forest) = fixture();
        let targets =
            HugeDoubleArray::from_vec((0..31).map(|i| ((i * i) % 19) as f64 / 7.0).collect());
        let train = |workers| {
            let trainer = RandomForestRegressorTrainer::new(
                Concurrency::of(workers),
                RandomForestRegressorTrainerConfig {
                    forest: forest.clone(),
                },
                Some(42),
                TerminationFlag::default(),
                TaskProgressTracker::new(Tasks::leaf("forest regressor".to_string())),
                LogLevel::Info,
            );
            let model = trainer.train(&features, &targets, &train_set);
            (0..features.size())
                .map(|i| model.predict(features.get(i)))
                .collect::<Vec<_>>()
        };

        assert_eq!(train(1), train(4));
        assert_eq!(features.pool_size.load(Ordering::Relaxed), 4);
    }
}
