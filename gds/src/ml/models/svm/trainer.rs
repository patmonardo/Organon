use crate::collections::HugeIntArray;
use crate::ml::models::svm::compute;
use crate::ml::models::svm::PlattScaler;
use crate::ml::models::svm::SVMClassifier;
use crate::ml::models::svm::SVMClassifierData;
use crate::ml::models::svm::SVMClassifierTrainConfig;
use crate::ml::models::svm::SVMKernelType;
use crate::ml::models::svm::SVMOneVsRestModel;
use crate::ml::models::Classifier;
use crate::ml::models::ClassifierTrainer;
use crate::ml::models::Features;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct SVMClassifierTrainer {
    number_of_classes: usize,
    config: SVMClassifierTrainConfig,
}

impl SVMClassifierTrainer {
    pub fn new(number_of_classes: usize, config: SVMClassifierTrainConfig) -> Self {
        Self {
            number_of_classes,
            config,
        }
    }
}

impl ClassifierTrainer for SVMClassifierTrainer {
    fn train(
        &self,
        features: &dyn Features,
        labels: &HugeIntArray,
        train_set: &Arc<Vec<u64>>,
    ) -> Box<dyn Classifier> {
        let feature_dimension = features.feature_dimension();
        assert!(
            self.number_of_classes > 0,
            "SVM requires at least one class"
        );
        assert!(
            self.config.c.is_finite() && self.config.c > 0.0,
            "SVM C must be finite and positive"
        );
        assert!(
            self.config.tolerance.is_finite() && self.config.tolerance >= 0.0,
            "SVM tolerance must be finite and nonnegative"
        );
        if let SVMKernelType::Rbf { gamma } = self.config.kernel {
            assert!(
                gamma.is_finite() && gamma > 0.0,
                "SVM gamma must be finite and positive"
            );
        }

        let train_indices = train_set
            .iter()
            .map(|&index| usize::try_from(index).expect("SVM training row index must fit usize"))
            .collect::<Vec<_>>();

        let train_features = train_indices
            .iter()
            .map(|&index| {
                let row = features.get(index);
                let label = labels.get(index);
                assert!(
                    label >= 0 && (label as usize) < self.number_of_classes,
                    "Invalid SVM class label {label} at row {index}"
                );
                assert_eq!(
                    row.len(),
                    feature_dimension,
                    "Invalid SVM feature width at row {index}"
                );
                assert!(
                    row.iter().all(|value| value.is_finite()),
                    "Nonfinite SVM feature at row {index}"
                );
                row.to_vec()
            })
            .collect::<Vec<_>>();

        let models = (0..self.number_of_classes)
            .map(|class_id| {
                let binary_labels = train_indices
                    .iter()
                    .map(|&index| {
                        if labels.get(index) == class_id as i32 {
                            1.0
                        } else {
                            -1.0
                        }
                    })
                    .collect::<Vec<f64>>();

                train_binary_svm(&train_features, &binary_labels, &self.config)
            })
            .collect::<Vec<SVMOneVsRestModel>>();

        let data = SVMClassifierData::new(models, self.number_of_classes, feature_dimension);

        Box::new(SVMClassifier::new(data))
    }
}

fn train_binary_svm(
    train_features: &[Vec<f64>],
    binary_labels: &[f64],
    config: &SVMClassifierTrainConfig,
) -> SVMOneVsRestModel {
    let sample_count = train_features.len();
    let positive_count = binary_labels.iter().filter(|&&label| label > 0.0).count();

    if sample_count < 2 || positive_count == 0 || positive_count == sample_count {
        return SVMOneVsRestModel {
            support_vectors: Vec::new(),
            support_alphas: Vec::new(),
            support_labels: Vec::new(),
            bias: if positive_count > 0 { 1.0 } else { -1.0 },
            kernel: config.kernel.clone(),
            platt_scaler: PlattScaler::from_class_counts(
                positive_count,
                sample_count - positive_count,
            ),
        };
    }

    let kernel = config.kernel.clone();
    let kernel_matrix = precompute_kernel_matrix(train_features, &kernel);

    let mut alphas = vec![0.0; sample_count];
    let mut errors: Vec<_> = binary_labels.iter().map(|&label| -label).collect();
    let mut bias = 0.0;
    let mut passes_without_change = 0;

    for _ in 0..config.max_iterations {
        if passes_without_change >= config.max_passes {
            break;
        }
        let mut alpha_updates = 0;

        for i in 0..sample_count {
            let alpha_i = alphas[i];
            let label_i = binary_labels[i];
            let signed_error = label_i * errors[i];
            let violates_kkt = (signed_error < -config.tolerance && alpha_i < config.c)
                || (signed_error > config.tolerance && alpha_i > 0.0);
            if !violates_kkt {
                continue;
            }

            let mut best = None;
            let mut best_gain = 0.0;
            for j in 0..sample_count {
                if j == i {
                    continue;
                }
                let alpha_j = alphas[j];
                let label_j = binary_labels[j];
                let (lower, upper) = if label_i == label_j {
                    let sum = alpha_i + alpha_j;
                    ((sum - config.c).max(0.0), sum.min(config.c))
                } else {
                    let difference = alpha_j - alpha_i;
                    (difference.max(0.0), (config.c + difference).min(config.c))
                };
                if lower >= upper {
                    continue;
                }

                // Maximize the exact two-variable dual gain along the feasible segment.
                let slope = label_j * (errors[i] - errors[j]);
                let curvature = (kernel_matrix[i][i] - kernel_matrix[i][j])
                    + (kernel_matrix[j][j] - kernel_matrix[i][j]);
                let gain = |candidate: f64| {
                    let step = candidate - alpha_j;
                    step * (slope - 0.5 * curvature * step)
                };
                let candidate = if curvature > 0.0 {
                    (alpha_j + slope / curvature).clamp(lower, upper)
                } else if gain(lower) > gain(upper) {
                    lower
                } else {
                    upper
                };
                let improvement = gain(candidate);
                if improvement > best_gain {
                    best_gain = improvement;
                    best = Some((j, candidate));
                }
            }
            let Some((j, alpha_j_new)) = best else {
                continue;
            };

            let label_j = binary_labels[j];
            let step_j = alpha_j_new - alphas[j];
            let alpha_i_new = (alpha_i - label_i * label_j * step_j).clamp(0.0, config.c);
            let step_i = alpha_i_new - alpha_i;
            let change_i = label_i * step_i;
            let change_j = label_j * step_j;
            let b1 =
                bias - errors[i] - change_i * kernel_matrix[i][i] - change_j * kernel_matrix[i][j];
            let b2 =
                bias - errors[j] - change_i * kernel_matrix[i][j] - change_j * kernel_matrix[j][j];
            let new_bias = if alpha_i_new > 0.0 && alpha_i_new < config.c {
                b1
            } else if alpha_j_new > 0.0 && alpha_j_new < config.c {
                b2
            } else {
                b1.midpoint(b2)
            };

            for (k, error) in errors.iter_mut().enumerate() {
                *error += change_i * kernel_matrix[i][k]
                    + change_j * kernel_matrix[j][k]
                    + (new_bias - bias);
            }
            alphas[i] = alpha_i_new;
            alphas[j] = alpha_j_new;
            bias = new_bias;
            alpha_updates += 1;
        }

        if alpha_updates == 0 {
            passes_without_change += 1;
        } else {
            passes_without_change = 0;
        }
    }

    let mut lower_bias = f64::NEG_INFINITY;
    let mut upper_bias = f64::INFINITY;
    for (i, &label) in binary_labels.iter().enumerate() {
        let margin_bias = bias - errors[i];
        if (label > 0.0 && alphas[i] < config.c) || (label < 0.0 && alphas[i] > 0.0) {
            lower_bias = lower_bias.max(margin_bias);
        }
        if (label < 0.0 && alphas[i] < config.c) || (label > 0.0 && alphas[i] > 0.0) {
            upper_bias = upper_bias.min(margin_bias);
        }
    }
    if lower_bias.is_finite() && upper_bias.is_finite() {
        bias = lower_bias.midpoint(upper_bias);
    }

    let mut support_vectors = Vec::new();
    let mut support_alphas = Vec::new();
    let mut support_labels = Vec::new();

    for index in 0..sample_count {
        if alphas[index] > 0.0 {
            support_vectors.push(train_features[index].clone());
            support_alphas.push(alphas[index]);
            support_labels.push(binary_labels[index]);
        }
    }

    let mut model = SVMOneVsRestModel {
        support_vectors,
        support_alphas,
        support_labels,
        bias,
        kernel,
        platt_scaler: PlattScaler::default(),
    };

    let decision_values = train_features
        .iter()
        .map(|feature_row| SVMClassifier::decision_value(&model, feature_row))
        .collect::<Vec<f64>>();
    model.platt_scaler = PlattScaler::fit(&decision_values, binary_labels);

    model
}

fn precompute_kernel_matrix(features: &[Vec<f64>], kernel: &SVMKernelType) -> Vec<Vec<f64>> {
    let n = features.len();
    let mut matrix = vec![vec![0.0; n]; n];

    for i in 0..n {
        for j in i..n {
            let value = compute(kernel, &features[i], &features[j]);
            assert!(
                value.is_finite(),
                "Nonfinite SVM kernel value at rows {i}, {j}"
            );
            matrix[i][j] = value;
            matrix[j][i] = value;
        }
    }

    matrix
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_class_fold_uses_a_smoothed_probability() {
        let features = vec![vec![0.0], vec![1.0], vec![3.0]];
        for (label, expected) in [(-1.0, 0.2), (1.0, 0.8)] {
            let model =
                train_binary_svm(&features, &[label; 3], &SVMClassifierTrainConfig::default());
            assert!(model.support_vectors.is_empty());
            assert!((model.platt_scaler.calibrate(model.bias) - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn smo_finds_the_linear_margin_when_adjacent_pairs_stall() {
        let features = vec![vec![-3.0], vec![-2.0], vec![0.0], vec![-1.0]];
        let labels = [-1.0, -1.0, 1.0, 1.0];
        let config = SVMClassifierTrainConfig {
            c: 10.0,
            tolerance: 1e-8,
            ..Default::default()
        };
        let model = train_binary_svm(&features, &labels, &config);

        let scores: Vec<_> = features
            .iter()
            .map(|row| SVMClassifier::decision_value(&model, row))
            .collect();
        for (score, expected) in scores.iter().zip([-3.0, -1.0, 3.0, 1.0]) {
            assert!((score - expected).abs() < 1e-7, "{scores:?}");
        }
        assert_eq!(model.support_vectors, vec![vec![-2.0], vec![-1.0]]);
        assert_eq!(model.support_alphas, vec![2.0, 2.0]);
    }

    #[test]
    fn smo_optimizes_zero_curvature_at_a_feasible_endpoint() {
        let features = vec![vec![1.0], vec![1.0]];
        let labels = [-1.0, 1.0];
        let config = SVMClassifierTrainConfig {
            c: 1e-9,
            ..Default::default()
        };
        let model = train_binary_svm(&features, &labels, &config);
        assert_eq!(model.support_alphas, vec![config.c; 2]);
        assert_eq!(model.support_labels, labels);
        assert_eq!(SVMClassifier::decision_value(&model, &features[0]), 0.0);
    }

    #[test]
    fn rbf_xor_satisfies_the_dual_constraints_and_margin_conditions() {
        let features = vec![
            vec![0.0, 0.0],
            vec![0.0, 1.0],
            vec![1.0, 0.0],
            vec![1.0, 1.0],
        ];
        let labels = [-1.0, 1.0, 1.0, -1.0];
        let config = SVMClassifierTrainConfig {
            kernel: SVMKernelType::Rbf { gamma: 1.0 },
            c: 10.0,
            tolerance: 1e-6,
            ..Default::default()
        };
        let model = train_binary_svm(&features, &labels, &config);
        assert_eq!(model.support_vectors, features);
        assert!(model
            .support_alphas
            .iter()
            .all(|alpha| *alpha > 0.0 && *alpha < config.c));
        let equality_residual: f64 = model
            .support_alphas
            .iter()
            .zip(labels)
            .map(|(alpha, label)| alpha * label)
            .sum();
        assert!(equality_residual.abs() < 1e-12);
        for (row, label) in features.iter().zip(labels) {
            let margin = label * SVMClassifier::decision_value(&model, row);
            assert!((margin - 1.0).abs() < 2e-6, "margin = {margin}");
        }
    }
}
