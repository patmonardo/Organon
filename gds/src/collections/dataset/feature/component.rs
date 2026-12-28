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
use crate::collections::dataset::meta_frame::{MetaFrame, MetaFrameError};
use crate::collections::dataset::model::ModelSpec;
use crate::collections::dataset::plan::{
    expr_output_names, expr_root_names, Determination, JudgmentInput, Plan, PlanError, RefusalReason, Step,
};

pub use crate::collections::dataset::dsl::expressions::feature::FeatureExpr;
pub use crate::collections::dataset::dsl::namespaces::feature::{
    FeatureExprNs, FeatureNs as FeatureNamespace,
};

/// Pointwise composition of two Boolean predicates on the same carrier.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SetOperation {
    Intersection,
    Union,
    Difference,
    Symmetric,
}

impl SetOperation {
    pub(crate) fn apply(self, left: Expr, right: Expr) -> Expr {
        match self {
            Self::Intersection => left.and(right),
            Self::Union => left.or(right),
            Self::Difference => left.and(right.not()),
            Self::Symmetric => left.xor(right),
        }
    }
}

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

    /// A total finite text lookup. A key outside the graph must fail.
    pub(crate) fn lookup(
        input: &str,
        output: &str,
        graph: &std::collections::BTreeMap<String, String>,
    ) -> Self {
        use crate::collections::dataframe::pl::{NamedFrom, Series};
        use crate::collections::dataframe::col_exact;

        let keys = graph.keys().map(String::as_str).collect::<Vec<_>>();
        let values = graph.values().map(String::as_str).collect::<Vec<_>>();
        let expr = col_exact(input).replace_strict(
            lit(Series::new("".into(), keys)),
            lit(Series::new("".into(), values)),
            None,
            Some(DataType::String),
        );
        Self::additive(output, expr)
    }

    /// The characteristic predicate of a finite set of text keys. Capture
    /// the identities, leaving record order and other attributes to the Base.
    pub fn membership(name: &str, key: &str, members: &std::collections::BTreeSet<String>) -> Self {
        Self::additive(name, Self::membership_expr(key, members))
    }

    pub(crate) fn membership_expr(key: &str, members: &std::collections::BTreeSet<String>) -> Expr {
        use crate::collections::dataframe::pl::{NamedFrom, Series};
        use crate::collections::dataframe::{col_exact, lit};

        let values: Vec<_> = members.iter().map(String::as_str).collect();
        let keys = lit(Series::new("".into(), values)).implode(false);
        col_exact(key).is_in(keys, false)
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

    /// ID used for Model links and FeatStruct ownership within a Feature Component.
    /// A named Feature without an explicit ID uses its output name.
    pub fn binding_id(&self) -> Option<&str> {
        self.id().map(FeatureId::as_str).or_else(|| self.name())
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

impl Feature {
    /// Bind this operation as the sole row Feature of a Model. The Model
    /// identity may differ from the name of the column it predicts.
    pub fn as_model(&self, id: &str, plan: Plan) -> Result<MetaFrame, MetaFrameError> {
        let name = self
            .name()
            .ok_or(MetaFrameError::MissingFeatureName { index: 0 })?;
        if self.is_additive() && self.added_columns().is_empty() {
            return Err(MetaFrameError::RefusedPrediction {
                feature: name.into(),
                reason: RefusalReason::Unrealizable,
                ground: "a prediction needs an output column".into(),
            });
        }
        let frame = MetaFrame::build(
            ModelSpec::features(id),
            None,
            vec![JudgmentInput::contingent(self.clone()).of_each_row()],
            plan,
        )?;
        Ok(frame.require_prediction(name))
    }

    fn standalone(&self) -> Result<MetaFrame, MetaFrameError> {
        let name = self
            .name()
            .ok_or(MetaFrameError::MissingFeatureName { index: 0 })?;
        self.as_model(name, Plan::from_var("cases").named(name))
    }
}

impl Determination for Feature {
    fn fit(&self, observations: &BaseFrame) -> Result<MetaFrame, MetaFrameError> {
        self.standalone()?.fit(observations)
    }

    fn predict(&self, cases: &BaseFrame) -> Result<BaseFrame, MetaFrameError> {
        self.standalone()?.predict(cases)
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
