//! A Plan's authored declaration. The Model refers to it by plan_id.
//! Binding supplies the source. MetaFrame still judges the Features under its Form.

use super::{Plan, PlanSource, Step};
use crate::collections::dataset::core::frame::Concept;

/// One step of a stored Plan: what survives of it. Only a Feature-based step can be run again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanStep {
    /// Keep these columns, named by Feature or source column.
    Project(Vec<String>),
    /// Keep the rows where this boolean Feature is true.
    SelectWhere(String),
    InferSubsort {
        premise: String,
        general_sort: String,
        output: String,
    },
    /// A step that carries a raw expression or is a control-plane hint: recorded by its kind, not restorable.
    Raw(String),
}

/// A named or anonymous sequence of operations over Features. The ID is
/// local to the saved Component. A raw step records only why replay is unavailable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanSpec {
    pub id: String,
    pub name: Option<String>,
    pub steps: Vec<PlanStep>,
}

impl PlanSpec {
    /// Numbered stages may contain one unnamed Plan.
    pub(crate) fn id_of(plan: &Plan) -> String {
        plan.name().unwrap_or("0").to_owned()
    }

    pub fn of(plan: &Plan) -> Self {
        let content = plan.conceive();
        Self {
            id: Self::id_of(plan),
            name: content.name.map(str::to_string),
            steps: content
                .steps
                .iter()
                .map(|step| match step {
                    Step::Project(columns) => PlanStep::Project(columns.clone()),
                    Step::SelectWhere(feature) => PlanStep::SelectWhere(feature.clone()),
                    Step::InferSubsort {
                        premise,
                        general_sort,
                        output,
                    } => PlanStep::InferSubsort {
                        premise: premise.clone(),
                        general_sort: general_sort.clone(),
                        output: output.clone(),
                    },
                    other => PlanStep::Raw(other.kind_name().to_string()),
                })
                .collect(),
        }
    }

    /// The kinds of the raw steps: the reasons this Plan cannot be restored. Empty for a Feature-based Plan.
    pub fn unrestorable(&self) -> Vec<String> {
        self.steps
            .iter()
            .filter_map(|step| match step {
                PlanStep::Raw(kind) => Some(kind.clone()),
                _ => None,
            })
            .collect()
    }

    /// Supply a new source without repeating the original decisions or execution.
    /// Refuse the whole declaration if any step was only recorded by kind.
    pub fn bind(&self, source: PlanSource) -> Result<Plan, Vec<String>> {
        let mut plan = Plan::new(source);
        if let Some(name) = &self.name {
            plan = plan.named(name);
        }
        for step in &self.steps {
            plan = match step {
                PlanStep::Project(columns) => plan.project(columns.iter().cloned()),
                PlanStep::SelectWhere(feature) => plan.select_where(feature),
                PlanStep::InferSubsort {
                    premise,
                    general_sort,
                    output,
                } => plan.infer_subsort(premise, general_sort, output),
                PlanStep::Raw(_) => return Err(self.unrestorable()),
            };
        }
        Ok(plan)
    }
}

impl Plan {
    pub fn spec(&self) -> PlanSpec {
        PlanSpec::of(self)
    }
}
