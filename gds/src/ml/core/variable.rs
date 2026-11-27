//! Variable trait for ML computations in GDS.
//!
//! Translated from Java GDS ml-core Variable.java.
//! This is a literal 1:1 translation following repository translation policy.
//!
//! ## Type Erasure Design
//!
//! This implementation uses full type erasure (Option C) to match Java's runtime behavior.
//! The Variable trait has NO generic parameter, and all Tensor returns are boxed.
//! This makes the trait fully object-safe, enabling heterogeneous variable trees.
//!
//! Java's `Variable<T extends Tensor<T>>` uses wildcards (`Variable<?>`) which erase
//! to just `Variable` at runtime. Our Rust equivalent: `Box<dyn Variable>` works
//! identically, with `Box<dyn Tensor>` for tensor values.

use crate::ml::core::ComputationContext;
use crate::ml::core::Tensor;
use std::any::Any;
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Trait for variables in ML computations.
///
/// This corresponds to the Variable interface in Java GDS.
/// All tensor values are type-erased via `Box<dyn Tensor>`.
/// Extends Any for downcasting.
pub trait Variable: fmt::Display + Any + Send + Sync {
    /// Return the ID assigned when this variable was constructed.
    /// The same variable must keep its ID when moved or shared through an `Arc`.
    fn id(&self) -> VariableId;

    /// Apply this variable to get its tensor value.
    fn apply(&self, ctx: &ComputationContext) -> Box<dyn Tensor>;

    /// Compute gradient with respect to a parent variable.
    fn gradient(&self, parent: &dyn Variable, ctx: &ComputationContext) -> Box<dyn Tensor>;

    /// Whether this variable requires gradient computation.
    fn require_gradient(&self) -> bool;

    /// Get parent variables.
    fn parents(&self) -> &[VariableRef];

    /// Get dimensions of this variable's output tensor.
    fn dimensions(&self) -> &[usize];

    /// Get a specific dimension by index.
    fn dimension(&self, i: usize) -> usize {
        self.dimensions()[i]
    }
}

/// Shared reference to a variable node.
///
/// This enables **DAG-shaped computation graphs** (shared parents) like Java object graphs.
pub type VariableRef = Arc<dyn Variable>;

/// Process-local identity of a computation graph variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VariableId(usize);

impl VariableId {
    /// Allocate once per variable instance. IDs are never reused within the process.
    pub fn allocate() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

        let mut id = NEXT_ID.load(Ordering::Relaxed);
        loop {
            let next = id.checked_add(1).expect("Variable ID space exhausted");
            match NEXT_ID.compare_exchange_weak(id, next, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return Self(id),
                Err(current) => id = current,
            }
        }
    }
}

/// Return the process-local identity of a variable instance.
pub fn variable_id(variable: &dyn Variable) -> VariableId {
    variable.id()
}

/// Helper function to traverse variable tree and collect all variables.
pub fn collect_variables(variable: &VariableRef) -> Vec<VariableRef> {
    let mut result = Vec::new();
    collect_variables_recursive(variable, &mut result);
    result
}

fn collect_variables_recursive(variable: &VariableRef, result: &mut Vec<VariableRef>) {
    for parent in variable.parents() {
        collect_variables_recursive(parent, result);
    }
    result.push(variable.clone());
}

/// Helper function to check if any parent requires gradient.
pub fn any_parent_requires_gradient(parents: &[VariableRef]) -> bool {
    parents.iter().any(|parent| parent.require_gradient())
}
