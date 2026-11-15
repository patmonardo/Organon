//! The Plan as frames: its Concept driver for the `mf` Frame.
//!
//! The Plan of a stage is written as DataFrames and rebuilt from them, with no other format. What is stored is *our* Plan (its steps, as the
//! MetaFrame authored them), not the Polars plan they lowered to: that is derived each time from the Plan and the Features.
//!
//! | frame | what it is |
//! |---|---|
//! | `plan` | one row: `name` (null when the Plan is unnamed) |
//! | `steps` | one row per step: `position`, `kind` (`project`, `select_where`, `infer_subsort`, `raw`) and `name` |
//! | `columns` | the columns of each `project` step: `position` of the step, `column_position`, `column` |
//! | `inferences` | general sort and output column of each `infer_subsort` step; its premise is in `steps.name` |
//!
//! A `select_where` step names its Feature in `name`. A `raw` step is one that carries a Polars expression (`filter`, `select`,
//! `with_columns`, `item`) or a control-plane hint (`split`, `batch`, `dataop`); `name` is its kind, and nothing else is stored: a Plan
//! with a raw step cannot be restored, but it is still recorded as one ([`PlanFrames::unrestorable`]).
//!
//! Reading back is checking: a step position out of order, a kind that is not one, a `project` with a `name` or a `select_where` without one, columns
//! for a step that is not a `project`, or a plan that is not one row are refused with a ground.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{
    ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::plan::{Plan, Step};

const PLAN: &str = "plan";
const STEPS: &str = "steps";
const COLUMNS: &str = "columns";
const INFERENCES: &str = "inferences";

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

/// What the `mf` Frame's Plan Concept holds at a stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanFrames {
    pub name: Option<String>,
    pub steps: Vec<PlanStep>,
}

impl PlanFrames {
    /// The Plan as it is stored.
    pub fn of(plan: &Plan) -> Self {
        Self {
            name: plan.name().map(str::to_string),
            steps: plan
                .steps()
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
}

impl ConceptDriver for PlanFrames {
    const CONCEPT: &'static str = "plan";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(PLAN, [("name", text())]),
            FrameSchema::closed(
                STEPS,
                [
                    ("position", DataType::UInt64),
                    ("kind", text()),
                    ("name", text()),
                ],
            ),
            FrameSchema::closed(
                COLUMNS,
                [
                    ("position", DataType::UInt64),
                    ("column_position", DataType::UInt64),
                    ("column", text()),
                ],
            ),
            FrameSchema::closed(
                INFERENCES,
                [
                    ("position", DataType::UInt64),
                    ("general_sort", text()),
                    ("output", text()),
                ],
            ),
        ]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let (mut kind, mut name) = (vec![], vec![]);
        let (mut column_step, mut column_position, mut column) = (vec![], vec![], vec![]);
        let (mut infer_step, mut infer_sort, mut infer_output) = (vec![], vec![], vec![]);
        for (index, step) in self.steps.iter().enumerate() {
            match step {
                PlanStep::Project(columns) => {
                    kind.push("project".to_string());
                    name.push(None);
                    for (at, c) in columns.iter().enumerate() {
                        column_step.push(index as u64);
                        column_position.push(at as u64);
                        column.push(c.clone());
                    }
                }
                PlanStep::SelectWhere(feature) => {
                    kind.push("select_where".to_string());
                    name.push(Some(feature.clone()));
                }
                PlanStep::InferSubsort {
                    premise,
                    general_sort,
                    output,
                } => {
                    kind.push("infer_subsort".to_string());
                    name.push(Some(premise.clone()));
                    infer_step.push(index as u64);
                    infer_sort.push(general_sort.clone());
                    infer_output.push(output.clone());
                }
                PlanStep::Raw(raw) => {
                    kind.push("raw".to_string());
                    name.push(Some(raw.clone()));
                }
            }
        }
        let c = Self::CONCEPT;
        Ok(ConceptFrames::new()
            .with(
                PLAN,
                Table::new(c)
                    .opt_text("name", vec![self.name.clone()])
                    .build()?,
            )
            .with(
                STEPS,
                Table::new(c)
                    .positions("position", kind.len())
                    .text("kind", kind)
                    .opt_text("name", name)
                    .build()?,
            )
            .with(
                COLUMNS,
                Table::new(c)
                    .u64("position", column_step)
                    .u64("column_position", column_position)
                    .text("column", column)
                    .build()?,
            )
            .with(
                INFERENCES,
                Table::new(c)
                    .u64("position", infer_step)
                    .text("general_sort", infer_sort)
                    .text("output", infer_output)
                    .build()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::CONCEPT;
        let header = frames.rows(c, PLAN)?;
        header.one()?;
        let name = header.opt_text("name")?.remove(0);

        let steps = frames.rows(c, STEPS)?;
        steps.in_order("position")?;
        let (kinds, names) = (steps.text("kind")?, steps.opt_text("name")?);

        let columns = frames.rows(c, COLUMNS)?;
        let inferences = frames.rows(c, INFERENCES)?;
        let mut by_inference: BTreeMap<u64, (String, String)> = BTreeMap::new();
        for ((position, general_sort), output) in inferences
            .u64("position")?
            .into_iter()
            .zip(inferences.text("general_sort")?)
            .zip(inferences.text("output")?)
        {
            if by_inference
                .insert(position, (general_sort, output))
                .is_some()
            {
                return Err(FrameError::refused(
                    c,
                    format!("step {position}: duplicate inference record"),
                ));
            }
        }
        let mut by_step: BTreeMap<u64, Vec<(u64, String)>> = BTreeMap::new();
        for ((step, at), column) in columns
            .u64("position")?
            .into_iter()
            .zip(columns.u64("column_position")?)
            .zip(columns.text("column")?)
        {
            by_step.entry(step).or_default().push((at, column));
        }

        let mut out = Vec::with_capacity(kinds.len());
        for (row, (kind, name)) in kinds.iter().zip(names).enumerate() {
            let step = match (kind.as_str(), name) {
                ("project", None) => {
                    let mut own = by_step.remove(&(row as u64)).unwrap_or_default();
                    own.sort_by_key(|(at, _)| *at);
                    if own.iter().enumerate().any(|(i, (at, _))| *at != i as u64) {
                        return Err(FrameError::refused(
                            c,
                            format!("step {row}: the column positions are not 0..{}", own.len()),
                        ));
                    }
                    PlanStep::Project(own.into_iter().map(|(_, column)| column).collect())
                }
                ("project", Some(extra)) => {
                    return Err(FrameError::refused(
                        c,
                        format!("step {row}: a `project` has a name `{extra}`"),
                    ))
                }
                ("select_where", Some(feature)) => PlanStep::SelectWhere(feature),
                ("select_where", None) => {
                    return Err(FrameError::refused(
                        c,
                        format!("step {row}: a `select_where` names no Feature"),
                    ))
                }
                ("infer_subsort", Some(premise)) => {
                    let (general_sort, output) =
                        by_inference.remove(&(row as u64)).ok_or_else(|| {
                            FrameError::refused(
                                c,
                                format!("step {row}: an inference has no target sort and output"),
                            )
                        })?;
                    if premise.is_empty() || general_sort.is_empty() || output.is_empty() {
                        return Err(FrameError::refused(
                            c,
                            format!(
                                "step {row}: an inference has an empty premise, sort, or output"
                            ),
                        ));
                    }
                    PlanStep::InferSubsort {
                        premise,
                        general_sort,
                        output,
                    }
                }
                ("infer_subsort", None) => {
                    return Err(FrameError::refused(
                        c,
                        format!("step {row}: an inference names no premise"),
                    ))
                }
                ("raw", Some(raw)) => PlanStep::Raw(raw),
                ("raw", None) => {
                    return Err(FrameError::refused(
                        c,
                        format!("step {row}: a `raw` step has no kind name"),
                    ))
                }
                (other, _) => {
                    return Err(FrameError::refused(
                        c,
                        format!("step {row}: `{other}` is not a kind of step"),
                    ))
                }
            };
            out.push(step);
        }
        if let Some(stray) = by_step.keys().next() {
            return Err(FrameError::refused(
                c,
                format!("`{COLUMNS}` has columns for step {stray}, which is not a `project`"),
            ));
        }
        if let Some(stray) = by_inference.keys().next() {
            return Err(FrameError::refused(
                c,
                format!("`{INFERENCES}` has a record for step {stray}, which is not an inference"),
            ));
        }
        Ok(Self { name, steps: out })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};

    fn plan() -> PlanFrames {
        PlanFrames {
            name: Some("curation".to_string()),
            steps: vec![
                PlanStep::Project(vec![
                    "fileid".to_string(),
                    "chars".to_string(),
                    "long".to_string(),
                ]),
                PlanStep::SelectWhere("long".to_string()),
                PlanStep::InferSubsort {
                    premise: "is_dog".to_string(),
                    general_sort: "mammal".to_string(),
                    output: "inferred_mammal".to_string(),
                },
                PlanStep::Raw("filter".to_string()),
                PlanStep::Project(vec![]),
            ],
        }
    }

    #[test]
    fn a_plan_round_trips_through_four_frames_and_says_what_cannot_be_restored() {
        let before = plan();
        let frames = before.frames().expect("frames");
        assert_eq!(
            frames.names().collect::<Vec<_>>(),
            ["plan", "steps", "columns", "inferences"]
        );
        assert_eq!(frames.get("columns").unwrap().row_count(), 3);
        assert_eq!(frames.get("inferences").unwrap().row_count(), 1);
        let after = round_trip(&before);
        assert_eq!(after, before);
        assert_eq!(after.unrestorable(), ["filter"]);

        // An unnamed, empty Plan is still a Plan.
        let bare = PlanFrames {
            name: None,
            steps: vec![],
        };
        assert_eq!(round_trip(&bare), bare);
        assert_ne!(bare.fingerprint().unwrap(), before.fingerprint().unwrap());
    }

    #[test]
    fn a_plan_made_of_steps_is_stored_by_what_survives_of_each() {
        let stored = PlanFrames::of(
            &Plan::from_var("ds")
                .named("p")
                .project(["a", "b"])
                .select_where("ok")
                .filter(col("a").gt(lit(1))),
        );
        assert_eq!(stored.name.as_deref(), Some("p"));
        assert_eq!(
            stored.steps,
            [
                PlanStep::Project(vec!["a".to_string(), "b".to_string()]),
                PlanStep::SelectWhere("ok".to_string()),
                PlanStep::Raw("filter".to_string()),
            ]
        );
    }

    #[test]
    fn steps_that_are_out_of_order_unnamed_or_stray_are_refused_with_their_ground() {
        let frames = plan().frames().expect("frames");
        let steps = frames.get("steps").unwrap();
        let edited = |frame: &str, edit: crate::collections::dataframe::GDSExpr| {
            frames.replacing(
                frame,
                frames.get(frame).unwrap().with_columns(&[edit]).unwrap(),
            )
        };

        assert!(
            refusal::<PlanFrames>(&edited("steps", lit("explode").alias("kind")))
                .contains("`explode` is not a kind of step")
        );
        let shifted = steps
            .with_columns(&[(col("position") + lit(1u64)).alias("position")])
            .unwrap();
        assert!(refusal::<PlanFrames>(&frames.replacing("steps", shifted))
            .contains("not in order from 0"));
        let stray = lit(1).cast(DataType::UInt64).alias("position");
        assert!(
            refusal::<PlanFrames>(&edited("columns", stray)).contains("which is not a `project`")
        );
    }
}
