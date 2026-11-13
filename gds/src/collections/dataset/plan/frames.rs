//! The Plan as frames: its Concept driver for the `mf` Frame.
//!
//! The Plan of a stage is written as DataFrames and rebuilt from them, with no other format. What is stored is *our* Plan (its steps, as the
//! MetaFrame authored them), not the Polars plan they lowered to: that is derived each time from the Plan and the Features.
//!
//! | frame | what it is |
//! |---|---|
//! | `plan` | one row: `name` (null when the Plan is unnamed) |
//! | `plan_steps` | one row per step: `position`, `kind` (`project`, `select_where`, `raw`) and `name` |
//! | `plan_columns` | the columns of each `project` step: `position` of the step, `column_position`, `column` |
//!
//! A `select_where` step names its Feature in `name`. A `raw` step is one that carries a Polars expression (`filter`, `select`,
//! `with_columns`, `item`) or a control-plane hint (`split`, `batch`, `dataop`); `name` is its kind, and nothing else is stored: a Plan
//! with a raw step cannot be restored, but it is still recorded as one ([`PlanFrames::unrestorable`]).
//!
//! Reading back is checking: a step position out of order, a kind that is not one, a `project` with a `name` or a `select_where` without one, columns
//! for a step that is not a `project`, or a plan that is not one row are refused with a ground.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::{DataFrame, DataType, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::frame::{
    strings, u64s, ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};
use crate::collections::dataset::plan::{Plan, Step};

const PLAN: &str = "plan";
const STEPS: &str = "plan_steps";
const COLUMNS: &str = "plan_columns";

/// One step of a stored Plan: what survives of it. Only a Feature-based step can be run again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanStep {
    /// Keep these columns, named by Feature or source column.
    Project(Vec<String>),
    /// Keep the rows where this boolean Feature is true.
    SelectWhere(String),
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

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::Refused {
        concept: PlanFrames::CONCEPT.to_string(),
        ground: ground.into(),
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
                [("position", DataType::UInt64), ("kind", text()), ("name", text())],
            ),
            FrameSchema::closed(
                COLUMNS,
                [
                    ("position", DataType::UInt64),
                    ("column_position", DataType::UInt64),
                    ("column", text()),
                ],
            ),
        ]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let plan = DataFrame::new(
            1,
            vec![Series::new("name".into(), vec![self.name.clone()]).into()],
        )?;
        let (mut position, mut kind, mut name) = (vec![], vec![], vec![]);
        let (mut column_step, mut column_position, mut column) = (vec![], vec![], vec![]);
        for (index, step) in self.steps.iter().enumerate() {
            position.push(index as u64);
            match step {
                PlanStep::Project(columns) => {
                    kind.push(Some("project".to_string()));
                    name.push(None);
                    for (at, c) in columns.iter().enumerate() {
                        column_step.push(index as u64);
                        column_position.push(at as u64);
                        column.push(Some(c.clone()));
                    }
                }
                PlanStep::SelectWhere(feature) => {
                    kind.push(Some("select_where".to_string()));
                    name.push(Some(feature.clone()));
                }
                PlanStep::Raw(raw) => {
                    kind.push(Some("raw".to_string()));
                    name.push(Some(raw.clone()));
                }
            }
        }
        let steps = DataFrame::new(
            position.len(),
            vec![
                Series::new("position".into(), position).into(),
                Series::new("kind".into(), kind).into(),
                Series::new("name".into(), name).into(),
            ],
        )?;
        let columns = DataFrame::new(
            column_step.len(),
            vec![
                Series::new("position".into(), column_step).into(),
                Series::new("column_position".into(), column_position).into(),
                Series::new("column".into(), column).into(),
            ],
        )?;
        let frames = ConceptFrames::new()
            .with(PLAN, GDSDataFrame::new(plan))
            .with(STEPS, GDSDataFrame::new(steps))
            .with(COLUMNS, GDSDataFrame::new(columns));
        Self::check(&frames)?;
        Ok(frames)
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let get = |name: &str| frames.get(name).expect("checked");
        let plan = get(PLAN);
        if plan.row_count() != 1 {
            return Err(refused(format!("`{PLAN}` has {} rows, not one", plan.row_count())));
        }
        let name = strings(plan, "name")?.remove(0);

        let steps = get(STEPS);
        let (positions, kinds, names) = (
            u64s(steps, "position")?,
            strings(steps, "kind")?,
            strings(steps, "name")?,
        );
        let mut columns: BTreeMap<u64, Vec<(u64, String)>> = BTreeMap::new();
        let (column_steps, column_positions, column_names) = (
            u64s(get(COLUMNS), "position")?,
            u64s(get(COLUMNS), "column_position")?,
            strings(get(COLUMNS), "column")?,
        );
        for row in 0..column_steps.len() {
            let (Some(step), Some(at), Some(column)) = (
                column_steps[row],
                column_positions[row],
                column_names[row].clone(),
            ) else {
                return Err(refused(format!("`{COLUMNS}` has a null in row {row}")));
            };
            columns.entry(step).or_default().push((at, column));
        }

        let mut out = Vec::with_capacity(positions.len());
        for row in 0..positions.len() {
            if positions[row] != Some(row as u64) {
                return Err(refused(format!(
                    "`{STEPS}` row {row} is step {:?}: the steps are not in order from 0",
                    positions[row]
                )));
            }
            let kind = kinds[row].as_deref().ok_or_else(|| refused("a step has no kind"))?;
            let step = match (kind, names[row].clone()) {
                ("project", None) => {
                    let mut own = columns.remove(&(row as u64)).unwrap_or_default();
                    own.sort_by_key(|(at, _)| *at);
                    if own.iter().enumerate().any(|(i, (at, _))| *at != i as u64) {
                        return Err(refused(format!("step {row}: the column positions are not 0..{}", own.len())));
                    }
                    PlanStep::Project(own.into_iter().map(|(_, c)| c).collect())
                }
                ("project", Some(extra)) => {
                    return Err(refused(format!("step {row}: a `project` has a name `{extra}`")))
                }
                ("select_where", Some(feature)) => PlanStep::SelectWhere(feature),
                ("select_where", None) => {
                    return Err(refused(format!("step {row}: a `select_where` names no Feature")))
                }
                ("raw", Some(raw)) => PlanStep::Raw(raw),
                ("raw", None) => return Err(refused(format!("step {row}: a `raw` step has no kind name"))),
                (other, _) => return Err(refused(format!("step {row}: `{other}` is not a kind of step"))),
            };
            out.push(step);
        }
        if let Some(stray) = columns.keys().next() {
            return Err(refused(format!("`{COLUMNS}` has columns for step {stray}, which is not a `project`")));
        }
        Ok(Self { name, steps: out })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};

    fn plan() -> PlanFrames {
        PlanFrames {
            name: Some("curation".to_string()),
            steps: vec![
                PlanStep::Project(vec!["fileid".to_string(), "chars".to_string(), "long".to_string()]),
                PlanStep::SelectWhere("long".to_string()),
                PlanStep::Raw("filter".to_string()),
                PlanStep::Project(vec![]),
            ],
        }
    }

    fn with(frames: &ConceptFrames, name: &str, replacement: GDSDataFrame) -> ConceptFrames {
        let mut out = ConceptFrames::new();
        for (existing, frame) in frames.iter() {
            out = out.with(existing, if existing == name { replacement.clone() } else { frame.clone() });
        }
        out
    }

    #[test]
    fn a_plan_round_trips_through_three_frames_and_says_what_cannot_be_restored() {
        let before = plan();
        let frames = before.to_frames().expect("frames");
        assert_eq!(frames.names().collect::<Vec<_>>(), ["plan", "plan_steps", "plan_columns"]);
        assert_eq!(frames.get("plan_columns").unwrap().row_count(), 3);
        let after = PlanFrames::from_frames(&frames).expect("back");
        assert_eq!(after, before);
        assert_eq!(after.unrestorable(), ["filter"]);
        assert_eq!(after.fingerprint().unwrap(), before.fingerprint().unwrap());

        // An unnamed, empty Plan is still a Plan.
        let bare = PlanFrames { name: None, steps: vec![] };
        assert_eq!(PlanFrames::from_frames(&bare.to_frames().unwrap()).unwrap(), bare);
        assert_ne!(bare.fingerprint().unwrap(), before.fingerprint().unwrap());
    }

    #[test]
    fn a_plan_made_of_steps_is_stored_by_what_survives_of_each() {
        use crate::collections::dataset::plan::Plan;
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
        let frames = plan().to_frames().expect("frames");
        let refusal = |frames: &ConceptFrames| match PlanFrames::from_frames(frames) {
            Err(FrameError::Refused { ground, .. }) => ground,
            other => panic!("expected a refusal, got {other:?}"),
        };
        let steps = frames.get("plan_steps").unwrap();

        // A kind that is not one.
        let broken = with(&frames, "plan_steps", steps.with_columns(&[lit("explode").alias("kind")]).unwrap());
        assert!(refusal(&broken).contains("`explode` is not a kind of step"));

        // A step out of order.
        let shifted = steps
            .with_columns(&[(col("position") + lit(1u64)).alias("position")])
            .unwrap();
        assert!(refusal(&with(&frames, "plan_steps", shifted)).contains("not in order from 0"));

        // Columns for a step that is not a `project`.
        let columns = frames.get("plan_columns").unwrap();
        let stray = columns
            .with_columns(&[lit(1).cast(DataType::UInt64).alias("position")])
            .unwrap();
        assert!(refusal(&with(&frames, "plan_columns", stray)).contains("which is not a `project`"));
    }
}
