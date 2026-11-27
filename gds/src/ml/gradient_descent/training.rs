use super::config::GradientDescentConfig;
use super::objective::Objective;
use super::stopper::factory;
use super::stopper::TrainingStopper;
use crate::ml::core::batch::{Batch, BatchQueue, ListBatch};
use crate::ml::core::computation_context::ComputationContext;
use crate::ml::core::functions::Weights;
use crate::ml::core::optimizer::AdamOptimizer;
use crate::ml::core::optimizer::Updater;
use crate::ml::core::tensor::Tensor;
use crate::task::concurrency::{install_with_concurrency, Concurrency, TerminationFlag};
use crate::task::progress::{NoopProgressTracker, ProgressTracker};
use rayon::prelude::*;
use std::sync::Arc;

/// Training implementation for gradient descent optimization
pub struct Training {
    config: GradientDescentConfig,
    train_size: usize,
    termination_flag: TerminationFlag,
}

impl Training {
    pub fn new(
        config: GradientDescentConfig,
        train_size: usize,
        termination_flag: impl Into<TerminationFlag>,
    ) -> Self {
        Self {
            config,
            train_size,
            termination_flag: termination_flag.into(),
        }
    }

    /// Train the objective using gradient descent
    ///
    /// Builds on Java's epoch-based update loop, with per-example reduction.
    pub fn train<O: Objective + Sync>(
        &self,
        objective: &O,
        queue_supplier: impl FnMut() -> Box<dyn BatchQueue>,
        concurrency: usize,
    ) {
        self.train_with_progress(
            objective,
            queue_supplier,
            concurrency,
            &mut NoopProgressTracker,
        );
    }

    pub(crate) fn train_with_progress<O: Objective + Sync>(
        &self,
        objective: &O,
        mut queue_supplier: impl FnMut() -> Box<dyn BatchQueue>,
        concurrency: usize,
        progress_tracker: &mut dyn ProgressTracker,
    ) {
        self.termination_flag.assert_running();

        self.config
            .validate()
            .expect("Invalid gradient descent configuration");
        let concurrency = Concurrency::of(concurrency);
        let weights = objective.weights();
        let mut updater = AdamOptimizer::new(weights.clone(), self.config.learning_rate());
        let mut stopper = factory::default_stopper(&self.config);

        let mut losses = Vec::new();

        let Some(mut previous) =
            self.execute_batches(concurrency, objective, &weights, queue_supplier())
        else {
            self.termination_flag.assert_running();
            log::info!("Training stopped before the initial pass completed with any examples");
            return;
        };
        let initial_loss = previous.loss;
        if !initial_loss.is_finite() {
            log::warn!("Training stopped at nonfinite initial loss {initial_loss}");
            return;
        }

        let message = format!("Initial loss {}", initial_loss);
        progress_tracker.log_info(&message);
        log::info!("{message}");

        let mut stopped_early = false;

        // Main training loop (Java: while (!stopper.terminated()))
        while !stopper.terminated() {
            self.termination_flag.assert_running();

            // Update weights with previous gradients BEFORE computing new ones
            // Java: updater.update(prevWeightGradients);
            updater.update(&previous.gradients);

            // Execute batches for this epoch
            // Java: consumers = executeBatches(concurrency, objective, queueSupplier.get());
            let Some(evaluation) =
                self.execute_batches(concurrency, objective, &weights, queue_supplier())
            else {
                stopped_early = true;
                break;
            };

            // Compute average loss for this epoch
            // Java: double loss = avgLoss(consumers);
            let loss = evaluation.loss;
            stopper.register_loss(loss);
            losses.push(loss);
            previous = evaluation;

            let message = format!("Epoch {} with loss {}", losses.len(), loss);
            progress_tracker.log_info(&message);
            log::info!("{message}");
            if !loss.is_finite() {
                log::warn!("Training stopped at nonfinite loss {loss}");
                stopped_early = true;
            }
        }

        // Final logging (Java: progressTracker.logMessage(...))
        let last_loss = losses.last().copied().unwrap_or(initial_loss);
        let epochs_ran = losses.len();

        self.termination_flag.assert_running();
        let message = format!(
            "{} after {} out of {} epochs. Initial loss: {}, Last loss: {}.{}",
            if stopper.converged() {
                "converged"
            } else {
                "terminated"
            },
            epochs_ran,
            self.config.max_epochs(),
            initial_loss,
            last_loss,
            if stopper.converged() {
                ""
            } else if stopped_early {
                " Terminated early"
            } else {
                " Did not converge"
            }
        );
        progress_tracker.log_info(&message);
        log::info!("{message}");
        self.termination_flag.assert_running();
    }

    fn execute_batches<O: Objective + Sync>(
        &self,
        concurrency: Concurrency,
        objective: &O,
        weights: &[Arc<Weights>],
        mut batches: Box<dyn BatchQueue>,
    ) -> Option<EpochEvaluation> {
        let worker_count = concurrency.value();
        let scheduled_examples = batches.total_size().max(1) as f64;
        let mut consumers: Vec<_> = (0..worker_count)
            .map(|_| {
                ObjectiveUpdateConsumer::new(
                    objective,
                    weights,
                    self.train_size,
                    scheduled_examples,
                )
            })
            .collect();
        let mut wave = Vec::with_capacity(worker_count);

        loop {
            while wave.len() < worker_count && self.termination_flag.running() {
                let Some(batch) = batches.pop() else { break };
                let batch = ListBatch::new(batch.element_ids_boxed().collect());
                if batch.size() > 0 {
                    wave.push(batch);
                }
            }
            if wave.is_empty() || !self.termination_flag.running() {
                break;
            }
            if worker_count == 1 {
                consumers[0].accept(&wave[0]);
            } else {
                install_with_concurrency(concurrency, || {
                    consumers
                        .par_iter_mut()
                        .zip(&wave)
                        .for_each(|(consumer, batch)| {
                            if self.termination_flag.running() {
                                consumer.accept(batch);
                            }
                        });
                });
            }
            wave.clear();
        }

        if !self.termination_flag.running() {
            return None;
        }
        let mut consumers = consumers.into_iter();
        let mut total = consumers.next()?;
        for consumer in consumers {
            total.merge(consumer);
        }
        if total.consumed_examples == 0 {
            return None;
        }
        let normalize = scheduled_examples / total.consumed_examples as f64;
        let mut gradients = total.summed_weight_gradients;
        if normalize != 1.0 {
            for gradient in &mut gradients {
                *gradient = gradient.scalar_multiply(normalize);
            }
        }
        Some(EpochEvaluation {
            gradients,
            loss: total.loss_sum * normalize,
        })
    }
}

struct EpochEvaluation {
    gradients: Vec<Box<dyn Tensor>>,
    loss: f64,
}

/// Consumer that processes batches and accumulates gradients
struct ObjectiveUpdateConsumer<'a, O: Objective> {
    objective: &'a O,
    weights: &'a [Arc<Weights>],
    train_size: usize,
    scheduled_examples: f64,
    summed_weight_gradients: Vec<Box<dyn Tensor>>,
    loss_sum: f64,
    consumed_examples: usize,
}

impl<'a, O: Objective> ObjectiveUpdateConsumer<'a, O> {
    fn new(
        objective: &'a O,
        weights: &'a [Arc<Weights>],
        train_size: usize,
        scheduled_examples: f64,
    ) -> Self {
        let summed_weight_gradients = weights
            .iter()
            .map(|weights| weights.borrow().create_with_same_dimensions())
            .collect();

        Self {
            objective,
            weights,
            train_size,
            scheduled_examples,
            summed_weight_gradients,
            loss_sum: 0.0,
            consumed_examples: 0,
        }
    }

    fn accept<B: Batch>(&mut self, batch: &B) {
        // Java: Variable<Scalar> loss = objective.loss(batch, trainSize);
        let loss_variable = self.objective.loss(batch, self.train_size);

        // Java: var ctx = new ComputationContext();
        let ctx = ComputationContext::new();

        let loss = ctx.forward(loss_variable.as_ref()).aggregate_sum();
        // Weight each batch mean by its share of the epoch before summing.
        let scale = batch.size() as f64 / self.scheduled_examples;
        self.loss_sum += loss * scale;
        self.consumed_examples += batch.size();
        if !loss.is_finite() {
            return;
        }

        // Java: ctx.backward(loss);
        ctx.backward(loss_variable.as_ref());

        for (sum, weights) in self.summed_weight_gradients.iter_mut().zip(self.weights) {
            if let Some(gradient) = ctx.gradient(weights.as_ref()) {
                sum.add_inplace(gradient.scalar_multiply(scale).as_ref());
            }
        }
    }

    fn merge(&mut self, other: Self) {
        for (sum, gradient) in self
            .summed_weight_gradients
            .iter_mut()
            .zip(other.summed_weight_gradients)
        {
            sum.add_inplace(gradient.as_ref());
        }
        self.loss_sum += other.loss_sum;
        self.consumed_examples += other.consumed_examples;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::HugeDoubleArray;
    use crate::ml::core::batch::consecutive_with_batch_size;
    use crate::ml::core::{ConstantScale, VariableRef};
    use crate::ml::models::{linear_regression::LinearRegressionObjective, Features};
    use parking_lot::RwLock;
    use std::sync::{Condvar, Mutex};
    use std::time::Duration;

    struct MeanObjective<'a> {
        weight: Arc<Weights>,
        inputs: &'a [f64],
        on_batch: &'a (dyn Fn() + Sync),
    }

    impl Objective for MeanObjective<'_> {
        type ModelData = ();

        fn weights(&self) -> Vec<Arc<Weights>> {
            vec![self.weight.clone()]
        }

        fn loss<B: Batch>(&self, batch: &B, _: usize) -> VariableRef {
            (self.on_batch)();
            let sum: f64 = batch.element_ids().map(|id| self.inputs[id as usize]).sum();
            Arc::new(ConstantScale::new_ref(
                self.weight.clone(),
                sum / batch.size() as f64,
            ))
        }

        fn model_data(&self) -> &Self::ModelData {
            &()
        }
    }

    fn one_epoch_training(train_size: usize) -> Training {
        let config = GradientDescentConfig::builder()
            .learning_rate(0.1)
            .max_epochs(1)
            .build()
            .unwrap();
        Training::new(config, train_size, Arc::new(RwLock::new(false)))
    }

    #[test]
    fn uneven_batches_give_each_example_equal_weight() {
        for (batch_size, concurrency) in [(3, 1), (2, 2)] {
            let objective = MeanObjective {
                weight: Arc::new(Weights::of_scalar(0.0)),
                inputs: &[1.0, 1.0, -1.0],
                on_batch: &|| {},
            };
            one_epoch_training(3).train(
                &objective,
                || consecutive_with_batch_size(3, batch_size),
                concurrency,
            );
            let expected = -0.1 * (1.0 / 3.0) / (1.0 / 3.0 + 1e-8);
            assert!((objective.weight.borrow_scalar().value() - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn empty_or_nonfinite_initial_pass_leaves_weights_untouched() {
        for inputs in [&[][..], &[f64::NAN][..]] {
            let objective = MeanObjective {
                weight: Arc::new(Weights::of_scalar(3.0)),
                inputs,
                on_batch: &|| {},
            };
            one_epoch_training(inputs.len()).train(
                &objective,
                || consecutive_with_batch_size(inputs.len() as u64, 1),
                1,
            );
            assert_eq!(objective.weight.borrow_scalar().value(), 3.0);
        }
    }

    #[test]
    fn runs_two_batch_evaluations_concurrently() {
        let started = Mutex::new(0);
        let ready = Condvar::new();
        let on_batch = || {
            let mut count = started.lock().unwrap();
            *count += 1;
            ready.notify_all();
            let (count, _) = ready
                .wait_timeout_while(count, Duration::from_secs(10), |count| *count < 2)
                .unwrap();
            assert_eq!(*count, 2, "Both batches must start before either finishes");
        };
        let objective = MeanObjective {
            weight: Arc::new(Weights::of_scalar(0.0)),
            inputs: &[1.0, 1.0],
            on_batch: &on_batch,
        };
        let evaluation = one_epoch_training(2)
            .execute_batches(
                Concurrency::of(2),
                &objective,
                &objective.weights(),
                consecutive_with_batch_size(2, 1),
            )
            .unwrap();
        assert_eq!(evaluation.gradients[0].data(), &[1.0]);
    }

    struct ZeroFeatures;

    impl Features for ZeroFeatures {
        fn size(&self) -> usize {
            3
        }

        fn get(&self, _: usize) -> &[f64] {
            &[0.0]
        }
    }

    #[test]
    fn l2_penalty_has_the_same_strength_for_whole_and_uneven_batches() {
        let targets = HugeDoubleArray::from_vec(vec![0.0; 3]);
        let objective = LinearRegressionObjective::new(&ZeroFeatures, &targets, 0.5);
        let weights = objective.weights();
        weights[0].borrow_matrix_mut().set_data_at(0, 0, 2.0);
        for batch_size in [3, 2] {
            let evaluation = one_epoch_training(3)
                .execute_batches(
                    Concurrency::of(2),
                    &objective,
                    &weights,
                    consecutive_with_batch_size(3, batch_size),
                )
                .unwrap();
            assert_eq!(evaluation.loss, 2.0);
            assert_eq!(evaluation.gradients[0].data(), &[2.0]);
        }
    }
}
