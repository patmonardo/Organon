//! The executable Feature: an optional name and an ordered list of operations.
//!
//! A Feature adds columns when it is admitted by the Plan. The constructor
//! accepts operations from an authored Plan, but keeps neither its source nor
//! its controller state. Structural constraints and modality are attached
//! during Plan preparation; they are not fields of this type.
//!
//! The wider Feature doctrine is described in `gds/doc/SEMANTIC-DATASET.md`.
//! Its proposed roles and lattice are not implemented by this type.

use crate::collections::dataframe::GDSExpr as Expr;

use crate::collections::dataset::feature::mediator::FeatureId;
use crate::collections::dataset::plan::{
    Plan, PlanError, Step,
};

pub use crate::collections::dataset::dsl::expressions::feature::FeatureExpr;
pub use crate::collections::dataset::dsl::namespaces::feature::{
    FeatureExprNs, FeatureNs as FeatureNamespace,
};
pub use crate::collections::dataset::feature::spec::{
    FeatureCondition, FeaturePath, FeaturePosition, FeatureRule, FeatureSpec, FeatureTemplate,
    FeatureValue,
};

#[derive(Debug, Clone)]
pub struct Feature {
    name: Option<String>,
    operations: Vec<Step>,
    id: Option<FeatureId>,
}

impl Feature {
    pub fn empty() -> Self {
        Self { name: None, operations: Vec::new(), id: None }
    }

    pub fn from_operations(name: impl Into<String>, operations: Vec<Step>) -> Self {
        Self { name: Some(name.into()), operations, id: None }
    }
    /// Extract a named judgment from an authored Plan. The Plan's source,
    /// principle, and controller state do not become part of the Feature.
    pub fn new(plan: Plan) -> Self {
        Self { name: plan.name().map(str::to_string), operations: plan.steps().to_vec(), id: None }
    }

    /// An additive Feature: one named column derived from the frame's existing
    /// columns. Additive Features compose, because each only adds a column and
    /// later ones may read earlier ones, and each can be checked against the
    /// schema Polars resolves at the point where it applies.
    pub fn additive(name: impl Into<String>, expr: Expr) -> Self {
        let name = name.into();
        Self { name: Some(name.clone()), operations: vec![Step::WithColumns(vec![expr.alias(name.as_str())])], id: None }
    }

    /// True when this Feature only adds columns or carries a streaming batch hint.
    pub fn is_additive(&self) -> bool {
        self.first_non_additive_step().is_none()
    }

    /// Columns this judgment would add to a frame. This answer is independent
    /// of the stage source.
    pub(crate) fn added_columns(&self) -> Vec<String> {
        self.operations.iter().flat_map(|step| match step {
            Step::WithColumns(exprs) => crate::collections::dataset::plan::expr_output_names(exprs),
            Step::Item(expr) => crate::collections::dataset::plan::expr_output_names(std::slice::from_ref(expr)),
            _ => Vec::new(),
        }).collect()
    }

    /// Columns this judgment needs from its input or earlier judgments.
    pub(crate) fn read_columns(&self) -> Vec<String> {
        let added = self.added_columns();
        let mut read: Vec<String> = self.operations.iter().flat_map(|step| match step {
            Step::WithColumns(exprs) => crate::collections::dataset::plan::expr_root_names(exprs),
            Step::Item(expr) => crate::collections::dataset::plan::expr_root_names(std::slice::from_ref(expr)),
            _ => Vec::new(),
        }).filter(|name| !added.contains(name)).collect();
        read.sort();
        read.dedup();
        read
    }

    /// A step the Plan cannot admit as an additive Feature.
    pub(crate) fn first_non_additive_step(&self) -> Option<(usize, &'static str)> {
        self.operations
            .iter()
            .enumerate()
            .find(|(_, step)| !step.is_additive_feature_step())
            .map(|(index, step)| (index, step.kind_name()))
    }

    /// Operations authored by this Feature, independent of its current source.
    pub fn operations(&self) -> &[Step] {
        &self.operations
    }

    pub(crate) fn batch_hint(&self) -> Option<usize> {
        self.operations().iter().rev().find_map(|step| match step {
            Step::Batch(n) => Some(*n),
            _ => None,
        })
    }

    pub fn id(&self) -> Option<&FeatureId> {
        self.id.as_ref()
    }

    pub fn with_id(mut self, id: impl Into<FeatureId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set the feature's name.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// A borrowed variant of `named`.
    pub fn with_name(&self, name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            operations: self.operations.clone(),
            id: self.id.clone(),
        }
    }

    /// Create a `Feature` and enforce that the plan ends in an `item` step.
    pub fn requiring_item(plan: Plan) -> Result<Self, PlanError> {
        if !plan.ends_with_item() {
            return Err(PlanError::Message(
                "Feature::requiring_item requires the plan to end with an (item ...) step"
                    .to_string(),
            ));
        }

        Ok(Self::new(plan))
    }

    /// Project into the canonical `item` feature-map artifact.
    ///
    /// This is the bridge from "feature-oriented" pipelines into a stable
    /// tabular representation for well-known DataFrame processing.
    pub fn project_item(mut self, item_expr: Expr) -> Feature {
        self.operations.push(Step::Item(item_expr));
        self
    }

    /// Compose two feature pipelines by chaining their underlying plans.
    ///
    /// This is the core "feature-chain" idea: raw data can be progressively
    /// featured into richer representations (text → tokens → embeddings, image
    /// → augmentations → embeddings, etc.).
    pub fn chain(self, next: &Feature) -> Feature {
        let mut operations = self.operations;
        operations.extend(next.operations.iter().cloned());
        Feature { name: self.name.or_else(|| next.name.clone()), operations, id: None }
    }

    /// A borrowed variant of `chain`.
    pub fn chained(&self, next: &Feature) -> Feature {
        self.clone().chain(next)
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn feature_named(name: &str) -> Feature {
        Feature::empty().named(name)
    }

    #[test]
    fn feature_id_round_trip() {
        let feature = feature_named("tokens").with_id("feature:tokens");

        assert_eq!(feature.id().map(FeatureId::as_str), Some("feature:tokens"));
        assert_eq!(feature.with_name("renamed").id(), feature.id());
        assert!(feature.chained(&feature_named("next")).id().is_none());
    }
}
