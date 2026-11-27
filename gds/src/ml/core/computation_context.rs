//! Computation context for ML operations in GDS.
//!
//! This is the **heart of the ML platform** - it manages forward and backward propagation
//! over computation graphs consisting of Variables.
//!
//! ## Key Features
//! - **Forward Pass**: Computes variable values with caching
//! - **Backward Pass**: Computes gradients via backpropagation using topological sorting
//! - **Identity**: Uses IDs that remain stable when variables move
//! - **Interior Mutability**: Allows caching during forward/backward passes
//!
//! ## Thread Safety
//! ⚠️ **This implementation is NOT thread-safe!** Use with caution in concurrent contexts.
//!
//! ## Usage
//! ```rust
//! let ctx = ComputationContext::new();
//! let result = ctx.forward(&my_variable);
//! ctx.backward(&loss_variable);
//! let gradient = ctx.gradient(&weight_variable);
//! ```

use crate::ml::core::{dimensions, Tensor, Variable, VariableId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;

/// The computation context manages forward and backward propagation over computation graphs.
///
/// ## Architecture
/// - **Data Cache**: Stores computed variable values by variable ID
/// - **Gradient Cache**: Stores computed gradients by variable ID
/// - **Interior Mutability**: Uses `RefCell` to allow caching with immutable references
///
/// ## Thread Safety
/// ⚠️ **NOT thread-safe** - uses `RefCell` for interior mutability
pub struct ComputationContext {
    data: RefCell<HashMap<VariableId, Box<dyn Tensor>>>,
    gradients: RefCell<HashMap<VariableId, Box<dyn Tensor>>>,
}

impl ComputationContext {
    pub fn new() -> Self {
        Self {
            data: RefCell::new(HashMap::new()),
            gradients: RefCell::new(HashMap::new()),
        }
    }

    /// Forward pass - compute variable value with caching.
    /// Use a fresh context after updating trainable weights.
    ///
    /// ## Process
    /// 1. Check cache for existing result
    /// 2. Recursively compute all parent variables
    /// 3. Compute this variable using `variable.apply()`
    /// 4. Cache and return the result
    ///
    /// ## Thread Safety
    /// Uses interior mutability (`RefCell`) to allow caching with immutable references.
    pub fn forward(&self, variable: &dyn Variable) -> Box<dyn Tensor> {
        let id = variable.id();

        // Check cache first
        if let Some(cached) = self.data.borrow().get(&id) {
            return cached.clone_box();
        }

        // Compute parents first (recursive)
        for parent in variable.parents() {
            self.forward(parent.as_ref());
        }

        // Compute this variable
        let result = variable.apply(self);
        self.data.borrow_mut().insert(id, result.clone_box());
        result
    }

    /// Get cached data for a variable.
    pub fn data(&self, variable: &dyn Variable) -> Option<Box<dyn Tensor>> {
        self.data
            .borrow()
            .get(&variable.id())
            .map(|tensor| tensor.clone_box())
    }

    /// Get cached gradient for a variable.
    pub fn gradient(&self, variable: &dyn Variable) -> Option<Box<dyn Tensor>> {
        self.gradients
            .borrow()
            .get(&variable.id())
            .map(|tensor| tensor.clone_box())
    }

    /// Get the number of computed variables (for debugging).
    pub fn computed_variables_count(&self) -> usize {
        self.data.borrow().len()
    }

    /// Backward pass - compute gradients via backpropagation.
    ///
    /// ## Algorithm
    /// 1. **Validate**: Ensure root is scalar and requires gradients
    /// 2. **Initialize**: Set root gradient to 1.0
    /// 3. **Topological Sort**: Collect variables in dependency order
    /// 4. **Reverse Topological Pass**: For each variable with a gradient, propagate to its parents
    /// 5. **Gradient Accumulation**: Accumulate gradients from multiple children
    ///
    /// ## Key Detail
    /// Uses the same stable variable IDs as the forward pass.
    ///
    /// ## Thread Safety
    /// ⚠️ **NOT thread-safe** - modifies internal state
    pub fn backward(&self, function: &dyn Variable) {
        assert!(
            dimensions::is_scalar(function.dimensions()),
            "Root variable must be scalar."
        );
        assert!(
            function.require_gradient(),
            "Root variable must have requireGradient==true"
        );

        self.gradients.borrow_mut().clear();

        // Initialize root variable gradient to 1
        let root_data = self.data(function).expect("Root variable not computed");
        let root_gradient = root_data.map(|_| 1.0);
        self.update_gradient(function, root_gradient);

        // Collect all variables in topological order (parents before children).
        let mut execution_order = Vec::new();
        let mut visited = HashSet::new();
        Self::collect_variables_topological(function, &mut visited, &mut execution_order);

        // Single reverse-topological pass:
        // - Each edge (variable -> parent) is visited once.
        // - If a parent has multiple children, `update_gradient` will accumulate.
        for variable in execution_order.into_iter().rev() {
            // Check readiness without cloning the cached gradient tensor.
            if !self.gradients.borrow().contains_key(&variable.id()) {
                continue;
            }

            for parent in variable.parents() {
                if !parent.require_gradient() {
                    continue;
                }

                let parent_gradient = variable.gradient(parent.as_ref(), self);
                self.update_gradient(parent.as_ref(), parent_gradient);
            }
        }
    }

    /// Collect parents before children so the backward pass can traverse in reverse order.
    fn collect_variables_topological<'a>(
        variable: &'a dyn Variable,
        visited: &mut HashSet<VariableId>,
        result: &mut Vec<&'a dyn Variable>,
    ) {
        if !visited.insert(variable.id()) {
            return;
        }

        for parent in variable.parents() {
            if parent.require_gradient() {
                Self::collect_variables_topological(parent.as_ref(), visited, result);
            }
        }

        result.push(variable);
    }

    /// Update gradient for a variable (accumulate if already exists)
    fn update_gradient(&self, variable: &dyn Variable, gradient: Box<dyn Tensor>) {
        let id = variable.id();
        let mut gradients = self.gradients.borrow_mut();
        if let Some(existing_gradient) = gradients.get_mut(&id) {
            // Accumulate gradients
            existing_gradient.add_inplace(gradient.as_ref());
        } else {
            // Store new gradient
            gradients.insert(id, gradient);
        }
    }
}

impl Default for ComputationContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::core::{ConstantScale, ElementSum, Scalar, Weights};
    use std::sync::Arc;

    #[test]
    fn test_context_creation() {
        let ctx = ComputationContext::new();
        assert!(ctx.data.borrow().is_empty());
        assert!(ctx.gradients.borrow().is_empty());
    }

    #[test]
    fn test_update_gradient_accumulates() {
        let ctx = ComputationContext::new();
        let leaf = Weights::of_scalar(0.0);

        ctx.update_gradient(&leaf, Box::new(Scalar::new(1.25)));
        ctx.update_gradient(&leaf, Box::new(Scalar::new(2.75)));

        let grad = ctx
            .gradient(&leaf)
            .expect("Expected gradient to be present")
            .as_any()
            .downcast_ref::<Scalar>()
            .expect("Expected Scalar gradient")
            .value();

        assert!((grad - 4.0).abs() < 1e-12);
    }

    #[test]
    fn replacement_at_same_address_has_its_own_cache_entries() {
        let ctx = ComputationContext::new();
        let mut weight = Weights::of_scalar(2.0);
        let address = std::ptr::from_ref(&weight);
        let original_id = weight.id();
        assert_eq!(ctx.forward(&weight).data(), &[2.0]);
        ctx.backward(&weight);
        assert_eq!(ctx.gradient(&weight).unwrap().data(), &[1.0]);

        weight = Weights::of_scalar(7.0);
        assert_eq!(std::ptr::from_ref(&weight), address);
        assert_ne!(weight.id(), original_id);
        assert!(ctx.data(&weight).is_none());
        assert!(ctx.gradient(&weight).is_none());
        assert_eq!(ctx.forward(&weight).data(), &[7.0]);
    }

    #[test]
    fn backward_uses_cached_forward_after_root_is_moved() {
        let ctx = ComputationContext::new();
        let weight = Arc::new(Weights::of_scalar(2.0));
        let loss = ConstantScale::new_ref(weight.clone(), 3.0);
        let address = std::ptr::from_ref(&loss);
        let id = loss.id();
        assert_eq!(ctx.forward(&loss).data(), &[6.0]);

        let loss = Box::new(loss);
        assert_ne!(std::ptr::from_ref(loss.as_ref()), address);
        assert_eq!(loss.id(), id);
        ctx.backward(loss.as_ref());
        assert_eq!(ctx.gradient(weight.as_ref()).unwrap().data(), &[3.0]);
    }

    #[test]
    fn accumulates_shared_branch_gradients_before_propagating() {
        let ctx = ComputationContext::new();
        let weight = Arc::new(Weights::of_scalar(2.0));
        let shared = Arc::new(ConstantScale::new_ref(weight.clone(), 3.0));
        let left = Arc::new(ConstantScale::new_ref(shared.clone(), 5.0));
        let right = Arc::new(ConstantScale::new_ref(shared.clone(), 7.0));
        let loss = ElementSum::new_ref(vec![left, right]);
        assert_eq!(ctx.forward(&loss).data(), &[72.0]);
        assert_eq!(ctx.computed_variables_count(), 5);

        ctx.backward(&loss);
        assert_eq!(ctx.gradient(shared.as_ref()).unwrap().data(), &[12.0]);
        assert_eq!(ctx.gradient(weight.as_ref()).unwrap().data(), &[36.0]);
    }
}
