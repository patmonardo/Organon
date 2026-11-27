//! Float vector tensor utilities.
//!
//! Translated from Java GDS ml-core FloatVector.java.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct FloatVector {
    data: Vec<f32>,
}

impl FloatVector {
    /// Create a new float vector with the given size (filled with zeros).
    pub fn new(size: usize) -> Self {
        Self {
            data: vec![0.0; size],
        }
    }

    /// Create a new float vector from data.
    pub fn from_vec(data: Vec<f32>) -> Self {
        Self { data }
    }

    /// Borrow the underlying data.
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Compute the inner product over the length of the left vector, as in Java.
    /// Panics if the right vector is shorter.
    pub fn inner_product(&self, other: &FloatVector) -> f32 {
        assert!(
            other.data.len() >= self.data.len(),
            "Right vector must have at least {} elements, got {}",
            self.data.len(),
            other.data.len()
        );

        let mut result = 0.0f32;
        for (&left, &right) in self.data.iter().zip(&other.data) {
            result += left * right;
        }
        result
    }
}

impl fmt::Display for FloatVector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inner_product() {
        let a = FloatVector::from_vec(vec![1.0, 2.0, 3.0]);
        let b = FloatVector::from_vec(vec![4.0, 5.0, 6.0]);
        assert!((a.inner_product(&b) - 32.0).abs() < 1e-6);
    }

    #[test]
    fn inner_product_uses_left_operand_length() {
        let left = FloatVector::from_vec(vec![2.0]);
        let right = FloatVector::from_vec(vec![3.0, 4.0]);
        assert_eq!(left.inner_product(&right), 6.0);
    }

    #[test]
    #[should_panic(expected = "Right vector must have at least 2 elements, got 1")]
    fn inner_product_rejects_shorter_right_operand() {
        let left = FloatVector::from_vec(vec![3.0, 4.0]);
        let right = FloatVector::from_vec(vec![2.0]);
        left.inner_product(&right);
    }
}
