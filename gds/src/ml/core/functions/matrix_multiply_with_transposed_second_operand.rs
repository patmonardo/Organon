//! Matrix multiplication with transposed second operand for ML in GDS.
//!
//! Translated from Java GDS ml-core functions MatrixMultiplyWithTransposedSecondOperand.java.
//!
//! ## Design Pattern: Composition + Delegation
//!
//! This function wraps an AbstractVariable (composition) to share dimension/parent tracking.
//! This matches Java's inheritance: MatrixMultiplyWithTransposedSecondOperand extends AbstractVariable<Matrix>
//!
//! - AbstractVariable provides: dimensions, parents, require_gradient tracking
//! - This function computes A * B^T and the gradients for its operands
//! - Delegates Variable trait methods to inner AbstractVariable

use crate::ml::core::dimensions::{self, COLUMNS_INDEX, ROWS_INDEX};
use crate::ml::core::size_in_bytes;
use crate::ml::core::AbstractVariable;
use crate::ml::core::ComputationContext;
use crate::ml::core::{Matrix, Tensor};
use crate::ml::core::{Variable, VariableId, VariableRef};
use std::fmt;

/// Matrix multiplication where the second operand is transposed: A * B^T
///
/// For dimensions (m, n) x (p, n)^T = (m, n) x (n, p) = (m, p)
///
/// A shared operand is registered once as a parent and receives both gradient contributions.
pub struct MatrixMultiplyWithTransposedSecondOperand {
    base: AbstractVariable, // COMPOSITION: wraps shared Variable logic
}

impl MatrixMultiplyWithTransposedSecondOperand {
    // ========================================================================
    // Constructors - match Java's constructor pattern
    // ========================================================================

    /// Create new matrix multiplication A * B^T.
    pub fn new(a: Box<dyn Variable>, b: Box<dyn Variable>) -> Self {
        Self::new_ref(a.into(), b.into())
    }

    /// Ref-based constructor for DAG-safe graph building.
    pub fn new_ref(a: VariableRef, b: VariableRef) -> Self {
        Self::assert_dimensions(a.as_ref(), b.as_ref());

        // Result dimensions: (m, n) x (p, n)^T = (m, p)
        let dimensions = dimensions::matrix(a.dimension(ROWS_INDEX), b.dimension(ROWS_INDEX));
        let parents = if a.id() == b.id() {
            vec![a]
        } else {
            vec![a, b]
        };
        let base = AbstractVariable::new(parents, dimensions);
        Self { base }
    }

    /// Get parent A (first operand).
    fn a(&self) -> &dyn Variable {
        self.base.parents()[0].as_ref()
    }

    /// Get parent B (second operand).
    fn b(&self) -> &dyn Variable {
        self.base
            .parents()
            .last()
            .expect("Missing operands")
            .as_ref()
    }

    /// Factory method.
    pub fn of(a: Box<dyn Variable>, b: Box<dyn Variable>) -> Self {
        Self::new(a, b)
    }

    /// Ref-based factory method.
    pub fn of_ref(a: VariableRef, b: VariableRef) -> Self {
        Self::new_ref(a, b)
    }

    // ========================================================================
    // Utility Methods
    // ========================================================================

    /// Calculate size in bytes for result matrix.
    pub fn size_in_bytes(left_matrix_num_rows: usize, right_matrix_num_rows: usize) -> usize {
        size_in_bytes(&[left_matrix_num_rows, right_matrix_num_rows])
    }

    /// Validate that matrices can be multiplied with transpose.
    fn assert_dimensions(a: &dyn Variable, b: &dyn Variable) {
        assert_eq!(
            a.dimension(COLUMNS_INDEX),
            b.dimension(COLUMNS_INDEX),
            "Cannot multiply matrix having dimensions ({}, {}) with transposed matrix of dimensions ({}, {})",
            a.dimension(COLUMNS_INDEX),
            a.dimension(ROWS_INDEX),
            b.dimension(ROWS_INDEX),
            b.dimension(COLUMNS_INDEX)
        );
    }
}

// ============================================================================
// Variable Trait Implementation - DELEGATION Pattern
// ============================================================================
//
// MatrixMultiply delegates dimension/parent/gradient tracking to VariableBase.
// Only implements function-specific logic (apply, gradient).
//
// This matches Java's inheritance where MatrixMultiply extends AbstractVariable.

impl Variable for MatrixMultiplyWithTransposedSecondOperand {
    fn id(&self) -> VariableId {
        self.base.id()
    }

    /// Compute A * B^T.
    fn apply(&self, ctx: &ComputationContext) -> Box<dyn Tensor> {
        let a_tensor = ctx.data(self.a()).expect("A data not computed");
        let a_matrix = a_tensor
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("A must be Matrix");

        let b_tensor = ctx.data(self.b()).expect("B data not computed");
        let b_matrix = b_tensor
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("B must be Matrix");

        Box::new(a_matrix.multiply_trans_b(b_matrix))
    }

    /// Compute gradient with respect to parent (A or B).
    fn gradient(&self, parent: &dyn Variable, ctx: &ComputationContext) -> Box<dyn Tensor> {
        let a = self.a();
        let b = self.b();
        let is_left_operand = parent.id() == a.id();
        let other_operand = if is_left_operand {
            b
        } else if parent.id() == b.id() {
            a
        } else {
            panic!("Gradient requested for unknown parent");
        };

        let upstream = ctx.gradient(self).expect("Gradient not computed");
        let upstream = upstream
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("Gradient must be Matrix");
        let operand_data = ctx.data(other_operand).expect("Operand data not computed");
        let operand = operand_data
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("Operand must be Matrix");

        if is_left_operand {
            let mut gradient = upstream.multiply(operand);
            if a.id() == b.id() {
                gradient.add_inplace(&upstream.multiply_trans_a(operand));
            }
            Box::new(gradient)
        } else {
            Box::new(upstream.multiply_trans_a(operand))
        }
    }

    // ========================================================================
    // DELEGATION: Forward to AbstractVariable
    // ========================================================================

    /// Check if gradient is required.
    fn require_gradient(&self) -> bool {
        self.base.require_gradient()
    }

    /// Get parent variables.
    fn parents(&self) -> &[VariableRef] {
        self.base.parents()
    }

    /// Get result dimensions.
    fn dimensions(&self) -> &[usize] {
        self.base.dimensions()
    }
}

// ============================================================================
// Display
// ============================================================================

impl fmt::Display for MatrixMultiplyWithTransposedSecondOperand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "MatrixMultiplyWithTransposedSecondOperand: {}, requireGradient: {}",
            self.base.render_dimensions(),
            self.require_gradient()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::core::{Constant, MeanSquareError, Weights};
    use std::sync::Arc;

    #[test]
    fn shared_operand_accumulates_both_gradients_once() {
        let values = vec![1.0, 2.0, 3.0, 4.0];
        let weights = Arc::new(Weights::new(Box::new(Matrix::new(values.clone(), 2, 2))));
        let product =
            MatrixMultiplyWithTransposedSecondOperand::new_ref(weights.clone(), weights.clone());
        assert_eq!(product.parents().len(), 1);
        let target = Arc::new(Constant::matrix(vec![5.0, 9.0, 11.0, 25.0], 2, 2));
        let loss = MeanSquareError::new_ref(Arc::new(product), target);
        let ctx = ComputationContext::new();
        assert_eq!(ctx.forward(&loss).data(), &[1.0]);
        ctx.backward(&loss);

        let gradient = ctx.gradient(weights.as_ref()).unwrap();
        assert_eq!(gradient.data(), &[3.0, 4.0, 1.0, 2.0]);

        let step = 1e-6;
        for (index, value) in values.into_iter().enumerate() {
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
            assert!((gradient.data()[index] - estimated).abs() < 1e-8);
        }
    }

    #[test]
    fn distinct_operands_receive_their_own_gradients() {
        let matrix = Matrix::new(vec![1.0, 2.0, 3.0, 4.0], 2, 2);
        let a = Arc::new(Weights::new(Box::new(matrix.clone())));
        let b = Arc::new(Weights::new(Box::new(matrix)));
        let product = MatrixMultiplyWithTransposedSecondOperand::new_ref(a.clone(), b.clone());
        assert_eq!(product.parents().len(), 2);
        let target = Arc::new(Constant::matrix(vec![5.0, 9.0, 11.0, 25.0], 2, 2));
        let loss = MeanSquareError::new_ref(Arc::new(product), target);
        let ctx = ComputationContext::new();
        assert_eq!(ctx.forward(&loss).data(), &[1.0]);
        ctx.backward(&loss);

        assert_eq!(
            ctx.gradient(a.as_ref()).unwrap().data(),
            &[3.0, 4.0, 0.0, 0.0]
        );
        assert_eq!(
            ctx.gradient(b.as_ref()).unwrap().data(),
            &[0.0, 0.0, 1.0, 2.0]
        );
    }
}
