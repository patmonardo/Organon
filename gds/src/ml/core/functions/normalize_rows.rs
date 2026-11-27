//! Normalize rows function for ML in GDS.
//!
//! Translated from Java GDS ml-core functions NormalizeRows.java.
//! The backward pass differentiates the epsilon-adjusted forward formula.

use crate::ml::core::AbstractVariable;
use crate::ml::core::ComputationContext;
use crate::ml::core::{Matrix, Tensor};
use crate::ml::core::{Variable, VariableId, VariableRef};
use std::fmt;

const EPSILON: f64 = 1e-10;

/// Divides each row of a matrix by its L2 norm plus epsilon.
///
/// Corresponds to NormalizeRows in Java GDS, extends SingleParentVariable.
/// Uses composition pattern: VariableBase holds parent (matrix to normalize).
pub struct NormalizeRows {
    base: AbstractVariable,
}

impl NormalizeRows {
    pub fn new(parent: Box<dyn Variable>) -> Self {
        Self::new_ref(parent.into())
    }

    /// Ref-based constructor for DAG-safe graph building.
    pub fn new_ref(parent: VariableRef) -> Self {
        let dimensions = parent.dimensions().to_vec();
        let base = AbstractVariable::new(vec![parent], dimensions);
        Self { base }
    }

    /// Helper to access parent matrix
    fn parent(&self) -> &dyn Variable {
        self.base.parents()[0].as_ref()
    }

    fn gradient_for_parent(&self, ctx: &ComputationContext) -> Box<dyn Tensor> {
        let parent_tensor = ctx.data(self.parent()).expect("Parent data not computed");
        let parent_data = parent_tensor
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("Parent must be Matrix");

        let gradient_tensor = ctx.gradient(self).expect("Gradient not computed");
        let normalize_rows_gradient = gradient_tensor
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("Gradient must be Matrix");

        let rows = parent_data.rows();
        let cols = parent_data.cols();
        let mut parent_gradient = Matrix::with_dimensions(rows, cols);

        for row in 0..rows {
            let input = parent_data.get_row(row);
            let upstream = normalize_rows_gradient.get_row(row);
            let norm = row_l2_norm(input);
            let denominator = norm + EPSILON;

            if norm == 0.0 {
                for (col, &gradient) in upstream.iter().enumerate() {
                    parent_gradient.set_data_at(row, col, gradient / denominator);
                }
                continue;
            }

            // For u = input / norm, split the gradient into components along u and
            // perpendicular to u. The component along u has an extra epsilon / denominator factor.
            let projection: f64 = input
                .iter()
                .zip(upstream)
                .map(|(&value, &gradient)| (value / norm) * gradient)
                .sum();
            let parallel_scale = EPSILON / denominator;
            for (col, (&value, &gradient)) in input.iter().zip(upstream).enumerate() {
                let parallel = (value / norm) * projection;
                let perpendicular = gradient - parallel;
                let adjusted = perpendicular + parallel * parallel_scale;
                parent_gradient.set_data_at(row, col, adjusted / denominator);
            }
        }

        Box::new(parent_gradient)
    }
}

impl Variable for NormalizeRows {
    fn id(&self) -> VariableId {
        self.base.id()
    }

    fn apply(&self, ctx: &ComputationContext) -> Box<dyn Tensor> {
        let parent_tensor = ctx.data(self.parent()).expect("Parent data not computed");
        let parent_matrix = parent_tensor
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("Parent must be Matrix");

        let rows = parent_matrix.rows();
        let cols = parent_matrix.cols();

        let mut result = Matrix::with_dimensions(rows, cols);

        for row in 0..rows {
            let input = parent_matrix.get_row(row);
            let denominator = row_l2_norm(input) + EPSILON;
            for (col, &value) in input.iter().enumerate() {
                result.set_data_at(row, col, value / denominator);
            }
        }

        Box::new(result)
    }

    fn gradient(&self, parent: &dyn Variable, ctx: &ComputationContext) -> Box<dyn Tensor> {
        assert!(
            std::ptr::eq(parent, self.parent()),
            "Gradient requested for unknown parent"
        );
        self.gradient_for_parent(ctx)
    }

    fn require_gradient(&self) -> bool {
        self.base.require_gradient()
    }

    fn parents(&self) -> &[VariableRef] {
        self.base.parents()
    }

    fn dimensions(&self) -> &[usize] {
        self.base.dimensions()
    }
}

fn row_l2_norm(row: &[f64]) -> f64 {
    row.iter().map(|value| value * value).sum::<f64>().sqrt()
}

impl fmt::Display for NormalizeRows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NormalizeRows")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::core::{ElementSum, Weights};
    use std::sync::Arc;

    #[test]
    fn gradient_matches_forward_at_zero_and_near_epsilon() {
        let features = vec![0.0, 0.0, 3.0 * EPSILON, 4.0 * EPSILON];
        let weights = Arc::new(Weights::new(Box::new(Matrix::new(features.clone(), 2, 2))));
        let normalize = Arc::new(NormalizeRows::new_ref(weights.clone()));
        let loss = ElementSum::new_ref(vec![normalize]);
        let ctx = ComputationContext::new();
        ctx.forward(&loss);
        ctx.backward(&loss);
        let gradient = ctx.gradient(weights.as_ref()).unwrap();
        assert_eq!(&gradient.data()[..2], &[1.0 / EPSILON; 2]);

        let step = EPSILON * 1e-6;
        for (index, &value) in features.iter().enumerate() {
            weights
                .borrow_matrix_mut()
                .set_data_at_flat(index, value + step);
            let plus = ComputationContext::new().forward(&loss).data()[0];
            weights
                .borrow_matrix_mut()
                .set_data_at_flat(index, value - step);
            let minus = ComputationContext::new().forward(&loss).data()[0];
            weights.borrow_matrix_mut().set_data_at_flat(index, value);

            let estimated = (plus - minus) / (2.0 * step);
            let actual = gradient.data()[index];
            assert!(
                (actual - estimated).abs() <= estimated.abs() * 1e-5,
                "gradient at index {index}: expected approximately {estimated}, got {actual}"
            );
        }
    }
}
