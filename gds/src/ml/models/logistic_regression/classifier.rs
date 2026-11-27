use super::data::LogisticRegressionData;
use crate::ml::core::dimensions::COLUMNS_INDEX;
use crate::ml::core::functions::{
    Constant, MatrixMultiplyWithTransposedSecondOperand, MatrixVectorSum, ReducedSoftmax, Softmax,
};
use crate::ml::core::tensor::Matrix;
use crate::ml::core::variable::VariableRef;
use crate::ml::core::ComputationContext;
use crate::ml::models::Classifier;
use crate::ml::models::ClassifierData;
use crate::ml::models::Features;
use std::sync::Arc;

/// Logistic Regression classifier implementation
#[derive(Debug, Clone)]
pub struct LogisticRegressionClassifier {
    data: LogisticRegressionData,
    prediction_strategy: PredictionStrategy,
}

#[derive(Debug, Clone)]
enum PredictionStrategy {
    Binary,
    MultiClass,
}

impl LogisticRegressionClassifier {
    /// Creates a new LogisticRegressionClassifier from the given data
    pub fn from(data: LogisticRegressionData) -> Self {
        let prediction_strategy =
            if data.number_of_classes() == 2 && data.weights().borrow_matrix().rows() == 1 {
                // Binary classification case (e.g. link prediction)
                PredictionStrategy::Binary
            } else {
                // Multi-class case
                PredictionStrategy::MultiClass
            };

        Self {
            data,
            prediction_strategy,
        }
    }

    /// Accessor for the underlying model data
    pub fn data(&self) -> &LogisticRegressionData {
        &self.data
    }

    pub(crate) fn logits_variable(&self, batch_features: VariableRef) -> VariableRef {
        let weights_var: VariableRef = self.data.weights().clone();
        let weighted_features: VariableRef = Arc::new(
            MatrixMultiplyWithTransposedSecondOperand::new_ref(batch_features, weights_var),
        );

        let bias_var: VariableRef = self.data.bias().clone();
        Arc::new(MatrixVectorSum::new_ref(weighted_features, bias_var))
    }

    /// Creates the predictions variable for the computation graph
    pub(crate) fn predictions_variable(&self, batch_features: VariableRef) -> VariableRef {
        let logits = self.logits_variable(batch_features);

        if logits.dimension(COLUMNS_INDEX) == self.data.number_of_classes() {
            Arc::new(Softmax::new_ref(logits))
        } else {
            Arc::new(ReducedSoftmax::new_ref(logits))
        }
    }

    /// Probabilities for a learned logit and the implicit zero logit of the last class.
    fn binary_probabilities(logit: f64) -> [f64; 2] {
        let tail = (-logit.abs()).exp();
        let denominator = 1.0 + tail;
        let larger = 1.0 / denominator;
        let smaller = tail / denominator;
        if logit >= 0.0 {
            [larger, smaller]
        } else {
            [smaller, larger]
        }
    }

    /// Creates batch feature matrix from batch and features
    fn batch_feature_matrix_from_indices(
        &self,
        batch: &[usize],
        features: &dyn Features,
    ) -> Constant {
        let rows = batch.len();
        let cols = self.data.feature_dimension();
        let mut batch_features = Matrix::zeros(rows, cols);

        for (row, &element_id) in batch.iter().enumerate() {
            batch_features.set_row(row, features.get(element_id));
        }

        Constant::new(Box::new(batch_features))
    }
}

impl Classifier for LogisticRegressionClassifier {
    fn predict_probabilities(&self, features: &[f64]) -> Vec<f64> {
        let expected = self.data.feature_dimension();
        assert_eq!(
            features.len(),
            expected,
            "Logistic regression prediction expects {expected} features, got {}",
            features.len()
        );
        match self.prediction_strategy {
            PredictionStrategy::Binary => {
                let mut affinity = 0.0;
                let weights_matrix = self.data.weights().borrow_matrix();

                for (i, &feature) in features.iter().enumerate() {
                    affinity += weights_matrix[(0, i)] * feature;
                }

                let bias_value = self.data.bias().borrow_vector()[0];
                Self::binary_probabilities(affinity + bias_value).to_vec()
            }
            PredictionStrategy::MultiClass => {
                let ctx = ComputationContext::new();
                let features_variable = Constant::matrix(features.to_vec(), 1, features.len());
                let features_variable: VariableRef = Arc::new(features_variable);
                let predictions_variable = self.predictions_variable(features_variable);
                let result = ctx.forward(predictions_variable.as_ref());
                result.data().to_vec()
            }
        }
    }

    fn predict_probabilities_batch(&self, batch: &[usize], features: &dyn Features) -> Matrix {
        let ctx = ComputationContext::new();
        let batch_features = self.batch_feature_matrix_from_indices(batch, features);
        let batch_features: VariableRef = Arc::new(batch_features);
        if matches!(self.prediction_strategy, PredictionStrategy::Binary) {
            let logits = self.logits_variable(batch_features);
            let logits = ctx.forward(logits.as_ref());
            let probabilities = logits
                .data()
                .iter()
                .flat_map(|&logit| Self::binary_probabilities(logit))
                .collect();
            return Matrix::new(probabilities, batch.len(), 2);
        }

        let predictions = self.predictions_variable(batch_features);
        let result = ctx.forward(predictions.as_ref());
        let dimensions = result.dimensions();
        let rows = dimensions[0];
        let cols = dimensions[1];
        Matrix::new(result.data().to_vec(), rows, cols)
    }

    fn data(&self) -> &dyn ClassifierData {
        &self.data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    struct FeatureRows<'a>(&'a [f64]);

    impl Features for FeatureRows<'_> {
        fn size(&self) -> usize {
            self.0.len()
        }

        fn get(&self, id: usize) -> &[f64] {
            &self.0[id..id + 1]
        }
    }

    #[test]
    fn binary_single_and_batch_predictions_preserve_the_same_probability_tail() {
        let data = LogisticRegressionData::with_reduced_class_count(1, 2);
        data.weights().borrow_matrix_mut().set_data_at(0, 0, 1.0);
        let classifier = LogisticRegressionClassifier::from(data);
        let inputs = [0.0, 40.0, -40.0, 720.0, -720.0, 1000.0, -1000.0];
        let features = FeatureRows(&inputs);
        let ids: Vec<_> = (0..inputs.len()).collect();
        let batch = classifier.predict_probabilities_batch(&ids, &features);
        let tail_40 = 4.248354255291589e-18;
        let tail_720 = (-720.0_f64).exp();
        assert!(tail_720 > 0.0);

        for (row, expected) in [
            [0.5, 0.5],
            [1.0, tail_40],
            [tail_40, 1.0],
            [1.0, tail_720],
            [tail_720, 1.0],
            [1.0, 0.0],
            [0.0, 1.0],
        ]
        .into_iter()
        .enumerate()
        {
            let single = classifier.predict_probabilities(features.get(row));
            assert_eq!(single, expected);
            assert_eq!(batch.get_row(row), single);
        }
    }

    struct RaggedFeatures<'a>(&'a [&'a [f64]]);

    impl Features for RaggedFeatures<'_> {
        fn size(&self) -> usize {
            self.0.len()
        }

        fn get(&self, id: usize) -> &[f64] {
            self.0[id]
        }
    }

    #[test]
    fn single_and_batch_prediction_require_the_model_feature_width() {
        let features = RaggedFeatures(&[&[1.0], &[], &[1.0, 2.0]]);
        for model in [
            LogisticRegressionData::with_reduced_class_count(1, 2),
            LogisticRegressionData::standard(1, 3),
        ] {
            let class_count = model.number_of_classes();
            let classifier = LogisticRegressionClassifier::from(model);
            assert_eq!(
                classifier.predict_probabilities(features.get(0)).len(),
                class_count
            );
            let batch = classifier.predict_probabilities_batch(&[0], &features);
            assert_eq!((batch.rows(), batch.cols()), (1, class_count));

            for id in [1, 2] {
                assert!(catch_unwind(AssertUnwindSafe(
                    || classifier.predict_probabilities(features.get(id))
                ))
                .is_err());
                assert!(catch_unwind(AssertUnwindSafe(
                    || classifier.predict_probabilities_batch(&[0, id], &features)
                ))
                .is_err());
            }

            let empty = classifier.predict_probabilities_batch(&[], &RaggedFeatures(&[]));
            assert_eq!((empty.rows(), empty.cols()), (0, class_count));
        }
    }
}
