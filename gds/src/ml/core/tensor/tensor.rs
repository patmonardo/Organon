//! Tensor trait for ML computations.
//!
//! Translated from Java GDS ml-core Tensor.java.
//! This provides a trait object-safe interface for ML functions.

use std::any::Any;
use std::fmt;

/// Core tensor trait that is object-safe for use in ML functions.
///
/// This trait provides the interface needed by ML functions while being
/// compatible with trait objects (Box<dyn Tensor>).
pub trait Tensor: fmt::Debug + fmt::Display + Send + Sync {
    /// Downcast support for dynamic tensor types.
    ///
    /// Rust: replaces Java's runtime type checks and instanceof usage.
    fn as_any(&self) -> &dyn Any;

    /// Mutable downcast support for dynamic tensor types.
    fn as_any_mut(&mut self) -> &mut dyn Any;
    /// Get the dimensions of this tensor.
    fn dimensions(&self) -> &[usize];

    /// Get the raw data array.
    fn data(&self) -> &[f64];

    /// Get value at flat index.
    fn data_at(&self, idx: usize) -> f64;

    /// Get a specific dimension by index.
    fn dimension(&self, dimension_index: usize) -> usize;

    /// Calculate total size (product of all dimensions).
    fn total_size(&self) -> usize {
        self.dimensions().iter().product()
    }

    /// Sum all elements in the tensor.
    fn aggregate_sum(&self) -> f64 {
        self.data().iter().sum()
    }

    /// Compare finite values within tolerance. Infinities match only with the same sign,
    /// and NaN never compares equal.
    fn equals(&self, other: &dyn Tensor, tolerance: f64) -> bool;

    /// Get short description for display.
    fn short_description(&self) -> String;

    /// Clone this tensor as a boxed trait object.
    fn clone_box(&self) -> Box<dyn Tensor>;

    /// Create a new tensor with the same dimensions but zero data.
    fn create_with_same_dimensions(&self) -> Box<dyn Tensor>;

    /// Add another tensor element-wise.
    fn add(&self, other: &dyn Tensor) -> Box<dyn Tensor>;

    /// Apply function to each element, return new tensor.
    fn map(&self, f: fn(f64) -> f64) -> Box<dyn Tensor>;

    /// Multiply by scalar (immutable).
    fn scalar_multiply(&self, scalar: f64) -> Box<dyn Tensor>;

    /// Element-wise product (immutable).
    fn elementwise_product(&self, other: &dyn Tensor) -> Box<dyn Tensor>;

    /// Create a tensor filled with ones, same dimensions as this tensor.
    fn ones_like(&self) -> Box<dyn Tensor>;

    /// Add another tensor to this one in-place (mutable operation).
    /// This is used for gradient accumulation.
    fn add_inplace(&mut self, other: &dyn Tensor);
}

pub(super) fn equal_within_tolerance(left: f64, right: f64, tolerance: f64) -> bool {
    if left.is_finite() && right.is_finite() {
        (left - right).abs() <= tolerance
    } else {
        left == right && tolerance >= 0.0
    }
}

/// Helper function to calculate size in bytes.
pub fn size_in_bytes(dimensions: &[usize]) -> usize {
    let total_elements: usize = dimensions.iter().product();
    total_elements * std::mem::size_of::<f64>()
}

#[cfg(test)]
mod tests {
    use super::Tensor;
    use crate::ml::core::{Matrix, Scalar, Vector};

    #[test]
    fn tolerance_equality_handles_nonfinite_values_consistently() {
        let make_tensors: [fn(f64) -> Box<dyn Tensor>; 3] = [
            |value| Box::new(Scalar::new(value)),
            |value| Box::new(Vector::new(vec![value])),
            |value| Box::new(Matrix::create(value, 1, 1)),
        ];
        for make in make_tensors {
            let positive = make(f64::INFINITY);
            let negative = make(f64::NEG_INFINITY);
            let nan = make(f64::NAN);
            let finite = make(1.0);
            assert!(positive.equals(make(f64::INFINITY).as_ref(), 0.0));
            assert!(negative.equals(make(f64::NEG_INFINITY).as_ref(), 0.0));
            assert!(!positive.equals(negative.as_ref(), f64::INFINITY));
            assert!(!positive.equals(finite.as_ref(), f64::INFINITY));
            assert!(!nan.equals(nan.as_ref(), 0.0));
            assert!(!nan.equals(finite.as_ref(), 0.0));
            assert!(!finite.equals(nan.as_ref(), 0.0));
            assert!(finite.equals(make(1.5).as_ref(), 0.5));
            assert!(!finite.equals(make(1.5).as_ref(), 0.25));
        }
    }
}
