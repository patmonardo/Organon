use super::config::validate_penalty;
use crate::collections::HugeDoubleArray;
use crate::ml::core::functions::{
    Constant, ConstantScale, ElementSum, L2NormSquared, MeanSquareError, Weights,
};
use crate::ml::core::Batch;
use crate::ml::core::VariableRef;
use crate::ml::gradient_descent::batch_feature_matrix;
use crate::ml::gradient_descent::Objective;
use crate::ml::models::linear_regression::LinearRegressionData;
use crate::ml::models::linear_regression::LinearRegressor;
use crate::ml::models::Features;
use std::sync::Arc;

/// Objective used by gradient descent training of linear regression.
pub struct LinearRegressionObjective<'a> {
    features: &'a dyn Features,
    targets: &'a HugeDoubleArray,
    model_data: LinearRegressionData,
    penalty: f64,
}

impl<'a> LinearRegressionObjective<'a> {
    /// Create a new objective wrapping feature and target stores.
    pub fn new(features: &'a dyn Features, targets: &'a HugeDoubleArray, penalty: f64) -> Self {
        validate_penalty(penalty).expect("Invalid linear regression penalty");
        let model_data = LinearRegressionData::of(features.feature_dimension());
        Self {
            features,
            targets,
            model_data,
            penalty,
        }
    }

    fn regularization_loss(&self) -> VariableRef {
        let weights: VariableRef = self.model_data.weights().clone();
        let penalty_variable: VariableRef = Arc::new(L2NormSquared::new_ref(weights));
        Arc::new(ConstantScale::new_ref(penalty_variable, self.penalty))
    }

    fn batch_targets<B: Batch>(&self, batch: &B) -> VariableRef {
        let mut batched_targets = Vec::with_capacity(batch.size());
        for element_id in batch.element_ids() {
            let target = self.targets.get(element_id as usize);
            assert!(
                target.is_finite(),
                "Linear regression target for selected node {element_id} must be finite, got {target}"
            );
            batched_targets.push(target);
        }
        Arc::new(Constant::vector(batched_targets))
    }

    pub fn penalty(&self) -> f64 {
        self.penalty
    }
}

impl<'a> Objective for LinearRegressionObjective<'a> {
    type ModelData = LinearRegressionData;

    fn weights(&self) -> Vec<Arc<Weights>> {
        vec![
            self.model_data.weights().clone(),
            self.model_data.bias().clone(),
        ]
    }

    fn loss<B: Batch>(&self, batch: &B, _train_size: usize) -> VariableRef {
        let targets = self.batch_targets(batch);
        let batch_features: VariableRef = Arc::new(batch_feature_matrix(batch, self.features));
        let regressor = LinearRegressor::new(self.model_data.clone());

        // Use the same Weights instances that are returned by weights() method
        let weights_var: VariableRef = self.model_data.weights().clone();
        let bias_var: VariableRef = self.model_data.bias().clone();
        let predictions =
            regressor.predictions_variable_with_weights(batch_features, weights_var, bias_var);

        let mse: VariableRef = Arc::new(MeanSquareError::new_ref(predictions, targets));
        let penalty = self.regularization_loss();

        Arc::new(ElementSum::new_ref(vec![mse, penalty]))
    }

    fn model_data(&self) -> &Self::ModelData {
        &self.model_data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::core::{batch::ListBatch, ComputationContext};
    use std::panic::{catch_unwind, AssertUnwindSafe};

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
    #[should_panic(expected = "penalty must be finite and >= 0")]
    fn rejects_nonfinite_penalty_before_building_the_objective() {
        let targets = HugeDoubleArray::from_vec(vec![0.0; 4]);
        LinearRegressionObjective::new(&UnitFeatures, &targets, f64::NAN);
    }

    #[test]
    fn validates_targets_only_for_selected_nodes() {
        let targets =
            HugeDoubleArray::from_vec(vec![f64::NAN, f64::INFINITY, 2.0, f64::NEG_INFINITY]);
        let objective = LinearRegressionObjective::new(&UnitFeatures, &targets, 0.0);

        let loss = objective.loss(&ListBatch::new(vec![2]), 1);
        assert_eq!(
            ComputationContext::new().forward(loss.as_ref()).data(),
            &[4.0]
        );

        for node_id in [0, 1, 3] {
            let batch = ListBatch::new(vec![node_id]);
            let error = catch_unwind(AssertUnwindSafe(|| objective.loss(&batch, 1)))
                .err()
                .expect("Expected nonfinite target to fail before evaluating loss");
            let message = error.downcast_ref::<String>().unwrap();
            assert!(message.contains(&format!("selected node {node_id} must be finite")));
        }
    }
}
