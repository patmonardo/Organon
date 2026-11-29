//! Feature is the MetaFrame Component that proposes operations on a stage's
//! appearance.
//!
//! - **Authoring:** `Feature` holds identity and authored steps. It can be built
//!   from a Plan, built as an additive column, or composed from other Features.
//! - **Plan handoff:** Feature reports its input columns, output columns, and
//!   step constraints. Plan attaches the mark and modality during preparation,
//!   decides admission, and executes the admitted steps.
//! - **Oculus:** `dependency_sources` projects the recorded decisions and
//!   provider relationships for GQL. `frames.rs` owns what is saved and how it
//!   is checked on read.

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataframe::{col, concat_str, lit, GDSExpr as Expr};
use crate::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::feature::mediator::FeatureId;
use crate::collections::dataset::plan::{
    expr_output_names, expr_root_names, Plan, PlanError, Step,
};

pub use crate::collections::dataset::dsl::expressions::feature::FeatureExpr;
pub use crate::collections::dataset::dsl::namespaces::feature::{
    FeatureExprNs, FeatureNs as FeatureNamespace,
};

/// An executable proposal, in the order its operations were authored.
#[derive(Debug, Clone)]
pub struct Feature {
    name: Option<String>,
    operations: Vec<Step>,
    id: Option<FeatureId>,
}

impl Feature {
    pub fn empty() -> Self {
        Self {
            name: None,
            operations: Vec::new(),
            id: None,
        }
    }

    pub fn from_operations(name: impl Into<String>, operations: Vec<Step>) -> Self {
        Self {
            name: Some(name.into()),
            operations,
            id: None,
        }
    }

    /// Extract the authored steps and optional name from a Plan.
    pub fn new(plan: Plan) -> Self {
        Self {
            name: plan.name().map(str::to_string),
            operations: plan.steps().to_vec(),
            id: None,
        }
    }

    /// Propose one named column. Plan resolves its inputs at the point where
    /// the Feature applies, including columns added by earlier Features.
    pub fn additive(name: impl Into<String>, expr: Expr) -> Self {
        let name = name.into();
        Self {
            name: Some(name.clone()),
            operations: vec![Step::WithColumns(vec![expr.alias(name.as_str())])],
            id: None,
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

    /// Append the projection that produces the `item` feature map.
    pub fn project_item(mut self, item_expr: Expr) -> Feature {
        self.operations.push(Step::Item(item_expr));
        self
    }

    /// Append the next Feature's steps and clear the ID of the composed proposal.
    pub fn chain(self, next: &Feature) -> Feature {
        let mut operations = self.operations;
        operations.extend(next.operations.iter().cloned());
        Feature {
            name: self.name.or_else(|| next.name.clone()),
            operations,
            id: None,
        }
    }

    /// A borrowed variant of `chain`.
    pub fn chained(&self, next: &Feature) -> Feature {
        self.clone().chain(next)
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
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

    /// Operations authored by this Feature, independent of its current source.
    pub fn operations(&self) -> &[Step] {
        &self.operations
    }

    // What Plan reads when preparing this Feature.

    /// True when this Feature only adds columns or carries a streaming batch hint.
    pub fn is_additive(&self) -> bool {
        self.first_non_additive_step().is_none()
    }

    /// Columns this judgment would add to a frame. This answer is independent
    /// of the stage source.
    pub(crate) fn added_columns(&self) -> Vec<String> {
        self.operations
            .iter()
            .flat_map(|step| match step {
                Step::WithColumns(exprs) => expr_output_names(exprs),
                Step::Item(expr) => expr_output_names(std::slice::from_ref(expr)),
                _ => Vec::new(),
            })
            .collect()
    }

    /// Columns this judgment needs from its input or earlier judgments.
    pub(crate) fn read_columns(&self) -> Vec<String> {
        let added = self.added_columns();
        let mut read: Vec<String> = self
            .operations
            .iter()
            .flat_map(|step| match step {
                Step::WithColumns(exprs) => expr_root_names(exprs),
                Step::Item(expr) => expr_root_names(std::slice::from_ref(expr)),
                _ => Vec::new(),
            })
            .filter(|name| !added.contains(name))
            .collect();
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

    pub(crate) fn batch_hint(&self) -> Option<usize> {
        self.operations().iter().rev().find_map(|step| match step {
            Step::Batch(n) => Some(*n),
            _ => None,
        })
    }
}

/// Project Feature decisions and their provider relationships for MATCH.
pub(super) fn dependency_sources(
    features: &BaseFrame,
    dependencies: &BaseFrame,
) -> Result<GraphSources, FrameError> {
    // Query the stored appearances. An Object Frame's retained Path is
    // execution evidence, not an instruction to refresh the Component.
    let nodes = features
        .scan_appearance()
        .with_columns_exprs(vec![col("name").alias("id"), lit("Feature").alias("label")]);
    let links = dependencies
        .scan_appearance()
        .filter(col("above").is_not_null())
        .with_columns_exprs(vec![
            // Length-prefix the first name so arbitrary names cannot
            // collide when their directed endpoint pair is encoded.
            concat_str(
                &[
                    col("node").str().len_bytes().cast(DataType::String),
                    lit(":"),
                    col("node"),
                    col("above"),
                ],
                "",
                false,
            )
            .alias("id"),
            col("node").alias("source"),
            col("above").alias("target"),
            lit("DEPENDS_ON").alias("kind"),
        ]);
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes)?,
        LinkSource::from_lazy(links)?,
    ))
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
