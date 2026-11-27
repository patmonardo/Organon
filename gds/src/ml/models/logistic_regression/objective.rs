use super::classifier::LogisticRegressionClassifier;
use super::data::LogisticRegressionData;
use crate::ml::core::batch::Batch;
use crate::ml::core::dimensions::COLUMNS_INDEX;
use crate::ml::core::functions::constant::Constant;
use crate::ml::core::functions::constant_scale::ConstantScale;
use crate::ml::core::functions::element_sum::ElementSum;
use crate::ml::core::functions::l2_norm_squared::L2NormSquared;
use crate::ml::core::functions::softmax_cross_entropy_loss::SoftmaxCrossEntropyLoss;
use crate::ml::core::functions::weights::Weights;
use crate::ml::core::variable::VariableRef;
use crate::ml::gradient_descent::batch_feature_matrix;
use crate::ml::gradient_descent::Objective;
use crate::ml::models::config::initialize_class_weights;
use crate::ml::models::Features;
use parking_lot::RwLock;
use std::sync::Arc;

/// Objective function for logistic regression training
pub struct LogisticRegressionObjective<'a> {
    classifier: LogisticRegressionClassifier,
    penalty: f64,
    features: &'a dyn Features,
    labels: Arc<RwLock<Vec<i32>>>,
    focus_weight: f64,
    class_weights: Vec<f64>,
}

impl<'a> LogisticRegressionObjective<'a> {
    /// Creates a new LogisticRegressionObjective
    pub fn new(
        classifier: LogisticRegressionClassifier,
        penalty: f64,
        features: &'a dyn Features,
        labels: Arc<RwLock<Vec<i32>>>,
        focus_weight: f64,
        class_weights: Vec<f64>,
    ) -> Self {
        assert!(features.size() > 0, "Features cannot be empty");
        let class_weights =
            initialize_class_weights(class_weights, classifier.data().number_of_classes());

        Self {
            classifier,
            penalty,
            features,
            labels,
            focus_weight,
            class_weights,
        }
    }

    fn regularization_loss(&self) -> VariableRef {
        let weights: VariableRef = self.classifier.data().weights().clone();
        let penalty_variable: VariableRef = Arc::new(L2NormSquared::new_ref(weights));
        Arc::new(ConstantScale::new_ref(penalty_variable, self.penalty))
    }

    /// Computes the cross-entropy loss for the batch
    fn cross_entropy_loss<B: Batch>(&self, batch: &B) -> VariableRef {
        let batch_labels = self.batch_label_vector(batch);
        let batch_features: VariableRef = Arc::new(batch_feature_matrix(batch, self.features));
        let logits = self.classifier.logits_variable(batch_features);
        let implicit_last_class =
            logits.dimension(COLUMNS_INDEX) < self.classifier.data().number_of_classes();
        Arc::new(SoftmaxCrossEntropyLoss::new(
            logits,
            batch_labels,
            self.class_weights.clone(),
            self.focus_weight,
            implicit_last_class,
        ))
    }

    /// Creates a vector of labels for the batch
    fn batch_label_vector<B: Batch>(&self, batch: &B) -> VariableRef {
        let labels = self.labels.read();
        let class_count = self.classifier.data().number_of_classes();
        let mut batched_targets = Vec::with_capacity(batch.size());

        for element_id in batch.element_ids() {
            let label = usize::try_from(element_id)
                .ok()
                .and_then(|index| labels.get(index))
                .copied()
                .unwrap_or_else(|| panic!("No class label for selected node {element_id}"));
            assert!(
                label >= 0 && (label as usize) < class_count,
                "Invalid class label {label} for selected node {element_id}; expected a class in 0..{class_count}"
            );
            batched_targets.push(f64::from(label));
        }

        Arc::new(Constant::vector(batched_targets))
    }
}

impl<'a> Objective for LogisticRegressionObjective<'a> {
    type ModelData = LogisticRegressionData;

    fn weights(&self) -> Vec<Arc<Weights>> {
        vec![
            self.classifier.data().weights().clone(),
            self.classifier.data().bias().clone(),
        ]
    }

    fn loss<B: Batch>(&self, batch: &B, _train_size: usize) -> VariableRef {
        let unpenalized_loss = self.cross_entropy_loss(batch);
        let penalty_variable = self.regularization_loss();

        Arc::new(ElementSum::new_ref(vec![
            unpenalized_loss,
            penalty_variable,
        ]))
    }

    fn model_data(&self) -> &Self::ModelData {
        self.classifier.data()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::core::{batch::ListBatch, ComputationContext};

    struct TestFeatures<'a>(&'a [f64]);

    impl Features for TestFeatures<'_> {
        fn size(&self) -> usize {
            self.0.len()
        }

        fn get(&self, id: usize) -> &[f64] {
            &self.0[id..id + 1]
        }
    }

    #[test]
    fn confidently_wrong_predictions_keep_a_large_loss_and_finite_gradient() {
        let features = TestFeatures(&[1.0]);
        let batch = ListBatch::new(vec![0]);
        for reduced in [false, true] {
            for focus in [0.0, 0.5, 2.0] {
                let data = if reduced {
                    LogisticRegressionData::with_reduced_class_count(1, 2)
                } else {
                    LogisticRegressionData::standard(1, 2)
                };
                data.bias().borrow_vector_mut().set_data_at(0, 1000.0);
                let objective = LogisticRegressionObjective::new(
                    LogisticRegressionClassifier::from(data),
                    0.0,
                    &features,
                    Arc::new(RwLock::new(vec![1])),
                    focus,
                    vec![1.0, 1.0],
                );
                let loss = objective.loss(&batch, 1);
                let ctx = ComputationContext::new();
                assert_eq!(ctx.forward(loss.as_ref()).data(), &[1000.0]);
                ctx.backward(loss.as_ref());

                let expected: &[f64] = if reduced { &[1.0] } else { &[1.0, -1.0] };
                for weights in objective.weights() {
                    assert_eq!(ctx.gradient(weights.as_ref()).unwrap().data(), expected);
                }
            }
        }
    }

    #[test]
    fn focal_loss_retains_a_finite_tail_when_probability_rounds_to_one() {
        let features = TestFeatures(&[1.0]);
        let data = LogisticRegressionData::with_reduced_class_count(1, 2);
        data.bias().borrow_vector_mut().set_data_at(0, 40.0);
        let objective = LogisticRegressionObjective::new(
            LogisticRegressionClassifier::from(data),
            0.0,
            &features,
            Arc::new(RwLock::new(vec![0])),
            0.5,
            vec![1.0, 1.0],
        );
        let loss = objective.loss(&ListBatch::new(vec![0]), 1);
        let ctx = ComputationContext::new();
        let value = ctx.forward(loss.as_ref()).data()[0];
        ctx.backward(loss.as_ref());
        let bias = ctx
            .gradient(objective.model_data().bias().as_ref())
            .unwrap();

        let asymptotic_loss = (-60.0_f64).exp();
        assert!((value / asymptotic_loss - 1.0).abs() < 1e-12);
        assert!((bias.data()[0] / (-1.5 * asymptotic_loss) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn weighted_logit_loss_matches_finite_differences_in_both_class_representations() {
        let features = TestFeatures(&[2.0, -1.0, 0.5]);
        let batch = ListBatch::new(vec![0, 1, 2]);
        for reduced in [false, true] {
            for focus in [0.0, 0.5, 2.0] {
                let data = if reduced {
                    LogisticRegressionData::with_reduced_class_count(1, 3)
                } else {
                    LogisticRegressionData::standard(1, 3)
                };
                let weight_rows = data.weights().borrow_matrix().rows();
                for row in 0..weight_rows {
                    data.weights()
                        .borrow_matrix_mut()
                        .set_data_at(row, 0, (row + 1) as f64 * 0.15);
                    data.bias()
                        .borrow_vector_mut()
                        .set_data_at(row, (row + 1) as f64 * 0.1);
                }
                let objective = LogisticRegressionObjective::new(
                    LogisticRegressionClassifier::from(data),
                    0.2,
                    &features,
                    Arc::new(RwLock::new(vec![0, 2, 1])),
                    focus,
                    vec![1.0, 2.0, 0.5],
                );
                let loss = objective.loss(&batch, 3);
                let ctx = ComputationContext::new();
                ctx.forward(loss.as_ref());
                ctx.backward(loss.as_ref());
                let step = 1e-6;

                for (tensor_index, weights) in objective.weights().into_iter().enumerate() {
                    let values = weights.borrow().data().to_vec();
                    let gradient = ctx.gradient(weights.as_ref()).unwrap();
                    for (index, value) in values.into_iter().enumerate() {
                        let set = |value| {
                            if tensor_index == 0 {
                                weights.borrow_matrix_mut().set_data_at_flat(index, value);
                            } else {
                                weights.borrow_vector_mut().set_data_at(index, value);
                            }
                        };
                        set(value + step);
                        let plus = ComputationContext::new().forward(loss.as_ref()).data()[0];
                        set(value - step);
                        let minus = ComputationContext::new().forward(loss.as_ref()).data()[0];
                        set(value);
                        let expected = (plus - minus) / (2.0 * step);
                        assert!((gradient.data()[index] - expected).abs() < 1e-8);
                    }
                }
            }
        }
    }
}
