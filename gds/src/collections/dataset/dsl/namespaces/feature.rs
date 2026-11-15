//! Feature namespace for dataset-level DSL.
//!
//! This is the high-level Feature authoring surface. It keeps scripts close to
//! named features, slots, and rules instead of exposing the full
//! structural matching vocabulary as the primary interface.

use crate::collections::dataset::dsl::expressions::feature::{
    FeatureExpr, FeatureRef, FeatureRuleExpr, FeatureSlot,
};
use crate::collections::dataset::feature::Feature;
use crate::collections::dataset::plan::Plan;
use crate::collections::dataset::plan::PlanError;

#[derive(Debug, Clone, Default)]
pub struct FeatureNs;

impl FeatureNs {
    pub fn from_plan(plan: Plan) -> Feature {
        Feature::new(plan)
    }

    pub fn requiring_item(plan: Plan) -> Result<Feature, PlanError> {
        Feature::requiring_item(plan)
    }

    pub fn feature(name: impl Into<String>) -> FeatureRef {
        FeatureRef::new(name)
    }

    pub fn slot(feature: impl Into<String>) -> FeatureSlot {
        FeatureSlot::new(feature)
    }

    pub fn slot_view(feature: impl Into<String>, view: impl Into<String>) -> FeatureSlot {
        FeatureSlot::new(feature).viewed(view)
    }

    pub fn rule_expr(name: impl Into<String>) -> FeatureRuleExpr {
        FeatureRuleExpr::new(name)
    }
}

#[derive(Debug, Clone, Default)]
pub struct FeatureExprNs;

impl FeatureExprNs {
    pub fn new() -> Self {
        Self
    }

    pub fn feature(name: impl Into<String>) -> FeatureExpr {
        FeatureExpr::Ref(FeatureRef::new(name))
    }

    pub fn slot(feature: impl Into<String>) -> FeatureExpr {
        FeatureExpr::Slot(FeatureSlot::new(feature))
    }

    pub fn slot_view(feature: impl Into<String>, view: impl Into<String>) -> FeatureExpr {
        FeatureExpr::Slot(FeatureSlot::new(feature).viewed(view))
    }

    pub fn rule(rule: FeatureRuleExpr) -> FeatureExpr {
        FeatureExpr::Rule(rule)
    }

    pub fn mark(mark: impl Into<String>) -> FeatureExpr {
        FeatureExpr::Mark(mark.into())
    }
}
