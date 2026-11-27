use crate::collections::HugeDoubleArray;
use crate::ml::core::batch::from_array;
use crate::ml::gradient_descent::Objective;
use crate::ml::gradient_descent::Training;
use crate::ml::models::Features;
use crate::ml::models::Regressor;
use crate::ml::models::RegressorTrainer;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::{NoopProgressTracker, ProgressTracker, TaskProgressTracker};
use std::sync::Arc;

use super::{
    config::LinearRegressionTrainConfig, objective::LinearRegressionObjective,
    regressor::LinearRegressor,
};

/// Trainer for linear regression models.
///
/// This struct orchestrates the training process by:
/// 1. Creating a LinearRegressionObjective with the provided features, targets, and penalty
/// 2. Setting up batch queues for gradient descent
/// 3. Running the Training process
/// 4. Returning a trained LinearRegressor
pub struct LinearRegressionTrainer {
    concurrency: usize,
    termination_flag: TerminationFlag,
    train_config: LinearRegressionTrainConfig,
    progress_tracker: Option<TaskProgressTracker>,
}

impl LinearRegressionTrainer {
    /// Create a new LinearRegressionTrainer with the given configuration and resources.
    ///
    /// # Arguments
    /// * `concurrency` - Number of concurrent threads for training
    /// * `config` - Training configuration including gradient descent and penalty parameters
    /// * `termination_flag` - Flag to signal early termination
    pub fn new(
        concurrency: usize,
        config: LinearRegressionTrainConfig,
        termination_flag: impl Into<TerminationFlag>,
    ) -> Self {
        Self {
            concurrency,
            train_config: config,
            termination_flag: termination_flag.into(),
            progress_tracker: None,
        }
    }

    pub(crate) fn with_progress_tracker(mut self, progress_tracker: TaskProgressTracker) -> Self {
        self.progress_tracker = Some(progress_tracker);
        self
    }
}

impl RegressorTrainer for LinearRegressionTrainer {
    /// Train a linear regression model using gradient descent.
    ///
    /// This method mirrors the Java `LinearRegressionTrainer.train()` method:
    /// 1. Creates a LinearRegressionObjective with features, targets, and penalty
    /// 2. Sets up batch queues from the training set
    /// 3. Runs gradient descent training
    /// 4. Returns the trained LinearRegressor
    fn train(
        &self,
        features: &dyn Features,
        targets: &HugeDoubleArray,
        train_set: &Arc<Vec<u64>>,
    ) -> Box<dyn Regressor> {
        self.termination_flag.assert_running();
        let mut progress_tracker = self.progress_tracker.clone();
        let progress_tracker: &mut dyn ProgressTracker = match progress_tracker.as_mut() {
            Some(tracker) => tracker,
            None => &mut NoopProgressTracker,
        };

        // Create objective with features, targets, and penalty from config
        let objective =
            LinearRegressionObjective::new(features, targets, self.train_config.penalty());

        // Create batch queue supplier - matches Java's BatchQueue.fromArray(trainSet, batchSize)
        let train_ids = Arc::clone(train_set);
        let batch_size = self.train_config.batch_size();
        let queue_supplier = move || from_array(Arc::clone(&train_ids), batch_size);

        // Create training instance with config and progress tracking
        let training = Training::new(
            self.train_config.gradient().clone(),
            train_set.len(),
            self.termination_flag.clone(),
        );

        // Run gradient descent training
        training.train_with_progress(
            &objective,
            queue_supplier,
            self.concurrency,
            progress_tracker,
        );

        // Return trained regressor with the optimized model data
        Box::new(LinearRegressor::new(objective.model_data().clone()))
    }
}
