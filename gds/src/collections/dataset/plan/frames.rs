//! The Plan as frames: its Concept driver for the `mf` Frame.
//!
//! The Plan of a stage is written as DataFrames and rebuilt from them, with no other format. What is stored is *our* Plan (its steps, as the
//! MetaFrame authored them), not the Polars plan they lowered to: that is derived each time from the Plan and the Features.
//!
//! | frame | what it is |
//! |---|---|
//! | `plan` | one row per Plan: `id`, `name` (null when the Plan is unnamed) |
//! | `steps` | one row per step: `position`, `kind` (`project`, `select_where`, `infer_subsort`, `raw`) and `name` |
//! | `columns` | the columns of each `project` step: `position` of the step, `column_position`, `column` |
//! | `inferences` | general sort and output column of each `infer_subsort` step; its premise is in `steps.name` |
//!
//! Steps, columns and inferences reference their Plan by `plan_id`.
//! A `select_where` step names its Feature in `name`. A `raw` step is one that carries a Polars expression (`filter`, `select`,
//! `with_columns`, `item`) or a control-plane hint (`split`, `batch`, `dataop`); `name` is its kind, and nothing else is stored: a Plan
//! with a raw step cannot be restored, but it is still recorded as one ([`PlanRecord::unrestorable`]).
//!
//! Reading back is checking: a step position out of order, a kind that is not one, a `project` with a `name` or a `select_where` without one, columns
//! for a step that is not a `project`, or an unknown Plan ID are refused with a ground.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::plan::{Admission, Plan, Refusal, Step};

impl Admission {
    /// The refusal Object Frame, with one row per Feature refusal.
    pub fn refusals_frame(&self) -> Result<BaseFrame, FrameError> {
        refusal_rows(Table::new("plan"), self.refused().iter()).build_base()
    }

    pub(crate) fn history_refusals_frame<'a>(
        history: impl IntoIterator<Item = (&'a str, &'a Self)>,
    ) -> Result<BaseFrame, FrameError> {
        let mut stages = Vec::new();
        let mut models = Vec::new();
        let mut refusals = Vec::new();
        for (index, (model, admission)) in history.into_iter().enumerate() {
            for refusal in admission.refused() {
                stages.push(Some(index as i64));
                models.push(model);
                refusals.push(refusal);
            }
        }
        let table = Table::new("plan").opt_i64("stage", stages).text("model", models);
        refusal_rows(table, refusals.into_iter()).build_base()
    }
}

fn refusal_rows<'a>(table: Table, rows: impl Iterator<Item = &'a Refusal> + Clone) -> Table {
    table
        .text("feature", rows.clone().map(|r| r.feature.as_str()))
        .text("reason", rows.clone().map(|r| r.reason.as_str()))
        .text("ground", rows.map(|r| r.ground.as_str()))
}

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
    pub plans: Vec<PlanRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRecord {
    pub id: String,
    pub name: Option<String>,
    pub steps: Vec<PlanStep>,
}

impl PlanFrames {
    /// Join the saved Plans, Models and Features by their declared IDs.
    /// The caller supplies Components from the same Dataset or stage.
    /// CONSIDERS includes refused proposals. Column references remain references.
    pub fn mediation_sources(
        plan: &ConceptFrames,
        model: &ConceptFrames,
        features: &ConceptFrames,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
        definition_graph(plan, Some((model, features)))
    }

    /// The Plan as it is stored.
    pub fn of(plan: &Plan) -> Self {
        Self {
            plans: vec![PlanRecord::of(plan)],
        }
    }

    pub fn into_single(mut self) -> Result<PlanRecord, FrameError> {
        if self.plans.len() != 1 {
            return Err(FrameError::refused(
                Self::COMPONENT,
                "a stage requires exactly one Plan",
            ));
        }
        Ok(self.plans.remove(0))
    }
}

impl PlanRecord {
    /// Numbered stages may contain one unnamed Plan.
    pub(crate) fn id_of(plan: &Plan) -> String {
        plan.name().unwrap_or("0").to_owned()
    }

    pub fn of(plan: &Plan) -> Self {
        Self {
            id: Self::id_of(plan),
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
    const COMPONENT: &'static str = "plan";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(PLAN, [("id", text()), ("name", text())]),
            FrameSchema::closed(
                STEPS,
                [
                    ("plan_id", text()),
                    ("position", DataType::UInt64),
                    ("kind", text()),
                    ("name", text()),
                ],
            ),
            FrameSchema::closed(
                COLUMNS,
                [
                    ("plan_id", text()),
                    ("position", DataType::UInt64),
                    ("column_position", DataType::UInt64),
                    ("column", text()),
                ],
            ),
            FrameSchema::closed(
                INFERENCES,
                [
                    ("plan_id", text()),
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
        let mut step_ids = Vec::new();
        let mut positions = Vec::new();
        let mut column_ids = Vec::new();
        let mut inference_ids = Vec::new();
        for plan in &self.plans {
            for (index, step) in plan.steps.iter().enumerate() {
                step_ids.push(&plan.id);
                positions.push(index as u64);
                match step {
                    PlanStep::Project(columns) => {
                        kind.push("project".to_string());
                        name.push(None);
                        for (at, c) in columns.iter().enumerate() {
                            column_ids.push(&plan.id);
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
                        inference_ids.push(&plan.id);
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
        }
        let c = Self::COMPONENT;
        Ok(ConceptFrames::new()
            .with_base(
                PLAN,
                Table::new(c)
                    .text("id", self.plans.iter().map(|p| &p.id))
                    .opt_text("name", self.plans.iter().map(|p| p.name.clone()).collect())
                    .build_base()?,
            )
            .with_base(
                STEPS,
                Table::new(c)
                    .text("plan_id", step_ids)
                    .u64("position", positions)
                    .text("kind", kind)
                    .opt_text("name", name)
                    .build_base()?,
            )
            .with_base(
                COLUMNS,
                Table::new(c)
                    .text("plan_id", column_ids)
                    .u64("position", column_step)
                    .u64("column_position", column_position)
                    .text("column", column)
                    .build_base()?,
            )
            .with_base(
                INFERENCES,
                Table::new(c)
                    .text("plan_id", inference_ids)
                    .u64("position", infer_step)
                    .text("general_sort", infer_sort)
                    .text("output", infer_output)
                    .build_base()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;
        let header = frames.rows(c, PLAN)?;
        let ids = header.distinct("id")?;
        let mut rows = BTreeMap::new();
        for id in &ids {
            if id.is_empty() {
                return Err(FrameError::refused(c, "empty Plan ID"));
            }
            rows.insert(id.as_str(), PlanRows::default());
        }
        let missing = |id: &str| FrameError::refused(c, format!("unknown Plan `{id}`"));
        let steps = frames.rows(c, STEPS)?;
        let positions = steps.u64("position")?;
        let kinds = steps.text("kind")?;
        let names = steps.opt_text("name")?;
        for (i, id) in steps.text("plan_id")?.iter().enumerate() {
            let plan = rows.get_mut(id.as_str()).ok_or_else(|| missing(id))?;
            if positions[i] != plan.steps.len() as u64 {
                return Err(FrameError::refused(
                    c,
                    format!("Plan `{id}`: steps not in order from 0"),
                ));
            }
            plan.steps.push((kinds[i].clone(), names[i].clone()));
        }
        let columns = frames.rows(c, COLUMNS)?;
        let positions = columns.u64("position")?;
        let offsets = columns.u64("column_position")?;
        let names = columns.text("column")?;
        for (i, id) in columns.text("plan_id")?.iter().enumerate() {
            rows.get_mut(id.as_str())
                .ok_or_else(|| missing(id))?
                .columns
                .entry(positions[i])
                .or_default()
                .push((offsets[i], names[i].clone()));
        }
        let inferences = frames.rows(c, INFERENCES)?;
        let positions = inferences.u64("position")?;
        let targets = inferences.text_pairs("general_sort", "output")?;
        for (i, id) in inferences.text("plan_id")?.iter().enumerate() {
            let plan = rows.get_mut(id.as_str()).ok_or_else(|| missing(id))?;
            if plan.inferences.insert(positions[i], targets[i].clone()).is_some() {
                return Err(FrameError::refused(
                    c,
                    format!("step {}: duplicate inference record", positions[i]),
                ));
            }
        }
        let mut plans = Vec::with_capacity(ids.len());
        for (id, name) in ids.iter().zip(header.opt_text("name")?) {
            let steps = rows.remove(id.as_str()).ok_or_else(|| missing(id))?.decode()?;
            plans.push(PlanRecord {
                id: id.clone(),
                name,
                steps,
            });
        }
        Ok(Self { plans })
    }

    /// The authored Plan, not its lowered operator tree. Column/sort nodes are
    /// references in this Plan; they do not reconstruct Feature Components.
    fn graph_sources(
        frames: &ConceptFrames,
        view: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
        if view != "definition" {
            return Err(FrameError::refused(
                Self::COMPONENT,
                format!("unknown graph view `{view}`"),
            ));
        }
        definition_graph(frames, None)
    }
}

#[derive(Default)]
struct PlanRows {
    steps: Vec<(String, Option<String>)>,
    columns: BTreeMap<u64, Vec<(u64, String)>>,
    inferences: BTreeMap<u64, (String, String)>,
}

impl PlanRows {
    fn decode(self) -> Result<Vec<PlanStep>, FrameError> {
        let c = PlanFrames::COMPONENT;
        let mut by_step = self.columns;
        let mut by_inference = self.inferences;
        let mut out = Vec::with_capacity(self.steps.len());
        for (row, (kind, name)) in self.steps.into_iter().enumerate() {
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
                    let (general_sort, output) = by_inference.remove(&(row as u64)).ok_or_else(|| {
                        FrameError::refused(
                            c,
                            format!("step {row}: an inference has no target sort and output"),
                        )
                    })?;
                    if premise.is_empty() || general_sort.is_empty() || output.is_empty() {
                        return Err(FrameError::refused(
                            c,
                            format!("step {row}: an inference has an empty premise, sort, or output"),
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
        Ok(out)
    }
}

fn definition_graph(
    frames: &ConceptFrames,
    context: Option<(&ConceptFrames, &ConceptFrames)>,
) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
    use crate::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
    let plans = PlanFrames::from_frames(frames)?.plans;
    let mut nodes = Vec::new();
    let mut links = Vec::<(String, &'static str, String)>::new();
    let mut forces = BTreeMap::new();
    let single = plans.len() == 1;
    let root = |id: &str| {
        if single {
            "plan".to_owned()
        } else {
            format!("plan:{id}")
        }
    };
    if let Some((model, features)) = context {
        use crate::collections::dataset::{
            feature::FeatureFrames,
            model::{ModelFeatureRole, ModelFrames},
        };
        let models = ModelFrames::from_frames(model)?.models;
        let features = FeatureFrames::from_frames(features)?;
        for feature in &features.features {
            let id = format!("feature:{}", feature.name);
            nodes.push((
                id.clone(),
                "Feature",
                Some(feature.name.clone()),
                None,
                None,
                Some(feature.status.clone()),
                feature.ground.clone(),
                Some(feature.modality.clone()),
                Some(feature.subject.clone()),
            ));
        }
        let names: BTreeMap<_, _> = features
            .features
            .iter()
            .map(|f| (f.feature_id.as_str(), f.name.as_str()))
            .collect();
        let mut considered = std::collections::BTreeSet::new();
        let plan_ids: std::collections::BTreeSet<_> = plans.iter().map(|p| p.id.as_str()).collect();
        for model in &models {
            model.resolve_seed(&features)?;
            let id = if models.len() == 1 {
                "model".to_owned()
            } else {
                format!("model:{}", model.spec.id.0)
            };
            nodes.push((
                id.clone(),
                "Model",
                Some(model.spec.id.0.clone()),
                None,
                None,
                None,
                None,
                None,
                None,
            ));
            let plan = model.plan_id.as_deref().map(root);
            if let Some(plan_id) = model.plan_id.as_deref() {
                if !plan_ids.contains(plan_id) {
                    return Err(FrameError::refused("plan", format!("unknown Plan `{plan_id}`")));
                }
                links.push((root(plan_id), "UNDER_MODEL", id.clone()));
            }
            for link in &model.features {
                let target = format!("feature:{}", names[link.feature_id.as_str()]);
                if let Some(plan) = &plan {
                    if considered.insert((plan.clone(), target.clone())) {
                        links.push((plan.clone(), "CONSIDERS", target.clone()));
                    }
                }
                let relation = match link.role {
                    ModelFeatureRole::Uses => "USES",
                    ModelFeatureRole::Seed(force) => {
                        forces.insert(links.len(), force.as_str().to_owned());
                        "SEED"
                    }
                };
                links.push((id.clone(), relation, target));
            }
        }
        for (reader, provider) in features.dependencies.edges() {
            links.push((
                format!("feature:{reader}"),
                "DEPENDS_ON",
                format!("feature:{provider}"),
            ));
        }
    }
    for plan in plans {
        let root = root(&plan.id);
        let prefix = if single {
            String::new()
        } else {
            format!("{}:{}:", plan.id.len(), plan.id)
        };
        nodes.push((
            root.clone(),
            "Plan",
            plan.name,
            None,
            None,
            None,
            None,
            None,
            None,
        ));
        for (index, step) in plan.steps.iter().enumerate() {
            let id = format!("{prefix}step:{index}");
            let (kind, name) = match step {
                PlanStep::Project(_) => ("project", None),
                PlanStep::SelectWhere(feature) => ("select_where", Some(feature.clone())),
                PlanStep::InferSubsort { premise, .. } => ("infer_subsort", Some(premise.clone())),
                PlanStep::Raw(kind) => ("raw", Some(kind.clone())),
            };
            nodes.push((
                id.clone(),
                "PlanStep",
                name,
                Some(kind.to_string()),
                Some(index as u64),
                None,
                None,
                None,
                None,
            ));
            links.push((root.clone(), "HAS_STEP", id.clone()));
            if index > 0 {
                links.push((format!("{prefix}step:{}", index - 1), "NEXT", id.clone()));
            }
            let references: Vec<(&str, &str, &str)> = match step {
                PlanStep::Project(columns) => columns
                    .iter()
                    .map(|column| ("PROJECTS", "ColumnRef", column.as_str()))
                    .collect(),
                PlanStep::SelectWhere(feature) => vec![("READS", "ColumnRef", feature)],
                PlanStep::InferSubsort {
                    premise,
                    general_sort,
                    output,
                } => vec![
                    ("READS", "ColumnRef", premise),
                    ("INFERS_SORT", "SortRef", general_sort),
                    ("WRITES", "ColumnRef", output),
                ],
                PlanStep::Raw(_) => Vec::new(),
            };
            for (position, (relation, label, name)) in references.into_iter().enumerate() {
                let reference = format!("{id}:ref:{position}");
                nodes.push((
                    reference.clone(),
                    label,
                    Some(name.to_owned()),
                    None,
                    Some(position as u64),
                    None,
                    None,
                    None,
                    None,
                ));
                links.push((id.clone(), relation, reference));
            }
        }
    }
    let nodes = Table::new(PlanFrames::COMPONENT)
        .text("id", nodes.iter().map(|n| n.0.clone()))
        .text("label", nodes.iter().map(|n| n.1))
        .opt_text("name", nodes.iter().map(|n| n.2.clone()).collect())
        .opt_text("kind", nodes.iter().map(|n| n.3.clone()).collect())
        .opt_u64("position", nodes.iter().map(|n| n.4).collect())
        .opt_text("status", nodes.iter().map(|n| n.5.clone()).collect())
        .opt_text("ground", nodes.iter().map(|n| n.6.clone()).collect())
        .opt_text("modality", nodes.iter().map(|n| n.7.clone()).collect())
        .opt_text("subject", nodes.iter().map(|n| n.8.clone()).collect())
        .build_base()?;
    let links = Table::new(PlanFrames::COMPONENT)
        .text("id", (0..links.len()).map(|i| format!("link:{i}")))
        .text("source", links.iter().map(|l| l.0.clone()))
        .text("kind", links.iter().map(|l| l.1))
        .text("target", links.iter().map(|l| l.2.clone()))
        .opt_text("force", (0..links.len()).map(|i| forces.remove(&i)).collect())
        .build_base()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.scan_appearance())?,
        LinkSource::from_lazy(links.scan_appearance())?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};

    fn plan() -> PlanFrames {
        PlanFrames {
            plans: vec![PlanRecord {
                id: "test".into(),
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
            }],
        }
    }

    #[test]
    fn definition_view_preserves_step_order_references_and_the_original_frames() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let original = plan();
        let frames = original.frames().unwrap();
        let fingerprint = frames.fingerprint();
        let graph = PlanFrames::graph_sources(&frames, "definition")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 13);
        let query = crate::gql_return!(matching(node("s").with_label("PlanStep"), [
            outgoing("r", node("t").with_label("PlanStep")).with_type("NEXT"),
        ]); s.position as before, t.position as after);
        let result = frames.query::<PlanFrames>("definition", query, None).unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of("plan", "result", result.dataframe());
        assert_eq!(rows.u64("before").unwrap(), [0, 1, 2, 3]);
        assert_eq!(rows.u64("after").unwrap(), [1, 2, 3, 4]);
        let query = crate::gql_return!(matching(node("s"), [
            outgoing("r", node("c")).with_type("PROJECTS"),
        ]); c.name as column, c.position as position);
        let result = frames.query::<PlanFrames>("definition", query, None).unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of("plan", "result", result.dataframe());
        assert_eq!(rows.text("column").unwrap(), ["fileid", "chars", "long"]);
        assert_eq!(rows.u64("position").unwrap(), [0, 1, 2]);
        assert_eq!(frames.fingerprint(), fingerprint);
        assert_eq!(PlanFrames::from_frames(&frames).unwrap(), original);
    }

    #[test]
    fn definition_view_distinguishes_declared_inference_and_opaque_raw_steps() {
        use crate::collections::dataset::dsl::functions::graph::{gql_col, matching, node, outgoing};
        let frames = plan().frames().unwrap();
        let query = crate::gql_return!(matching(node("s"), [
            outgoing("r", node("t")).with_type("INFERS_SORT"),
        ]); s.name as premise, t.name as sort);
        let result = frames.query::<PlanFrames>("definition", query, None).unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of("plan", "result", result.dataframe());
        assert_eq!(rows.text("premise").unwrap(), ["is_dog"]);
        assert_eq!(rows.text("sort").unwrap(), ["mammal"]);
        let query = crate::gql_return!(matching(node("s").with_label("PlanStep"), [])
            .where_expr(gql_col("s", "kind").eq(lit("raw"))); s.name as operation);
        let result = frames
            .query::<PlanFrames>("definition", query.clone(), None)
            .unwrap();
        assert_eq!(result.row_count(), 1);
        assert!(frames
            .query::<PlanFrames>("unknown", query.clone(), None)
            .is_err());
        let bad = frames.replacing(
            STEPS,
            frames
                .get(STEPS)
                .unwrap()
                .with_columns(&[lit("invalid").alias("kind")])
                .unwrap(),
        );
        assert!(bad.query::<PlanFrames>("definition", query, None).is_err());
    }

    #[test]
    fn definition_view_keeps_empty_plans_and_repeated_column_occurrences() {
        let empty = PlanFrames {
            plans: vec![PlanRecord {
                id: "test".into(),
                name: None,
                steps: vec![],
            }],
        };
        let graph = PlanFrames::graph_sources(&empty.frames().unwrap(), "definition")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 1);
        assert_eq!(graph.links().row_count(), 0);
        let repeated = PlanFrames {
            plans: vec![PlanRecord {
                id: "test".into(),
                name: None,
                steps: vec![
                    PlanStep::Project(vec!["x".into(), "x".into()]),
                    PlanStep::Project(vec!["x".into()]),
                ],
            }],
        };
        let graph = PlanFrames::graph_sources(&repeated.frames().unwrap(), "definition")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 6);
        assert_eq!(graph.links().row_count(), 6);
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
        assert_eq!(after.plans[0].unrestorable(), ["filter"]);

        // An unnamed, empty Plan is still a Plan.
        let bare = PlanFrames {
            plans: vec![PlanRecord {
                id: "test".into(),
                name: None,
                steps: vec![],
            }],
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
        assert_eq!(stored.plans[0].name.as_deref(), Some("p"));
        assert_eq!(
            stored.plans[0].steps,
            [
                PlanStep::Project(vec!["a".to_string(), "b".to_string()]),
                PlanStep::SelectWhere("ok".to_string()),
                PlanStep::Raw("filter".to_string()),
            ]
        );
    }

    #[test]
    fn shared_plans_resolve_positions_within_their_plan_id() {
        let mut records = plan();
        let mut second = records.plans[0].clone();
        second.id = "second".into();
        second.steps[0] = PlanStep::Project(vec!["title".into()]);
        records.plans.push(second);
        assert_eq!(round_trip(&records), records);
        let tables = records.frames().unwrap();
        PlanFrames::graph_sources(&tables, "definition")
            .unwrap()
            .collect_graph()
            .unwrap();
        for table in [STEPS, COLUMNS, INFERENCES] {
            let bad = tables
                .get(table)
                .unwrap()
                .with_columns(&[lit("unknown").alias("plan_id")])
                .unwrap();
            assert!(refusal::<PlanFrames>(&tables.replacing(table, bad)).contains("unknown Plan"));
        }
        records.plans[1].id = records.plans[0].id.clone();
        assert!(records.frames().is_err());
    }

    #[test]
    fn steps_that_are_out_of_order_unnamed_or_stray_are_refused_with_their_ground() {
        let frames = plan().frames().expect("frames");
        let steps = frames.get("steps").unwrap();
        let edited = |frame: &str, edit: crate::collections::dataframe::GDSExpr| {
            frames.replacing(frame, frames.get(frame).unwrap().with_columns(&[edit]).unwrap())
        };

        assert!(
            refusal::<PlanFrames>(&edited("steps", lit("explode").alias("kind")))
                .contains("`explode` is not a kind of step")
        );
        let shifted = steps
            .with_columns(&[(col("position") + lit(1u64)).alias("position")])
            .unwrap();
        assert!(refusal::<PlanFrames>(&frames.replacing("steps", shifted)).contains("not in order from 0"));
        let stray = lit(1).cast(DataType::UInt64).alias("position");
        assert!(refusal::<PlanFrames>(&edited("columns", stray)).contains("which is not a `project`"));
    }
}
