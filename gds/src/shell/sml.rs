//! Declarative subset of the MetaFrame IR available to Form clients.
//! Preview prepares the Feature DAG. Only the task reads the GQL projection
//! or constructs the supplied Dataset and runs the Plan.
mod recognition;
use super::{FrameAnalysis, ShellCall};
use crate::collections::dataframe::{col, GDSDataFrame};
use crate::collections::dataset::{
    core::{DatasetOrb, FrameObject},
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature,
    },
    meta_frame::{Addition, CountSchema, MetaFrame},
    model::{EdgeTyping, MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
    Dataset,
};
use crate::collections::graphframe::plugins::{stage_vocabulary, GQL_OUTPUT};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

pub(crate) const OUTPUT: &str = "metaframe.sml.stage";

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Model {
    Recognition {
        study: recognition::Study,
    },
    Measure {
        unit: Unit,
    },
    Features {
        values: Vec<i32>,
        features: Vec<Addition>,
        schema: Option<CountSchema>,
        #[serde(rename = "previousSchema")]
        previous_schema: Option<CountSchema>,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Unit {
    Characters,
    Bytes,
    Both,
}

pub(super) enum PreparedModel {
    Recognition(Box<recognition::Prepared>),
    Measure(Unit),
    Features {
        frame: Arc<MetaFrame>,
        values: Vec<i32>,
        review: Value,
    },
}

fn spec(id: &str, input: ModelView) -> ModelSpec {
    ModelSpec {
        id: ModelId(id.into()),
        kind: ModelKind::FeatureModel,
        input,
        output: ModelView::Features,
        description: None,
    }
}

fn mark(unit: &str) -> FeatStruct {
    FeatStruct::Dict([("unit".into(), FeatValue::text(unit))].into())
}

impl PreparedModel {
    pub(super) fn prepare(call: &ShellCall) -> Result<Option<Self>, String> {
        if call.component().canonical_name() != "analytics.sml"
            || !call.config().contains_key("model")
        {
            return Ok(None);
        }
        if call.config().len() != 1 {
            return Err("supply only a model specification".into());
        }
        let model: Model =
            serde_json::from_value(call.config()["model"].clone()).map_err(|e| e.to_string())?;
        Ok(Some(match model {
            Model::Recognition { study } => {
                Self::Recognition(Box::new(study.prepare().map_err(|e| e.to_string())?))
            }
            Model::Measure { unit } => Self::Measure(unit),
            Model::Features {
                values,
                features,
                schema,
                previous_schema,
            } => {
                if !(1..=100).contains(&values.len()) {
                    return Err("expected 1–100 input values".into());
                }
                let (frame, revision) = MetaFrame::prepare_counts(
                    &features,
                    schema.as_ref(),
                    previous_schema.as_ref(),
                    Plan::from_var("values"),
                )?;
                let revision = revision.map(|p| {
                    json!({
                        "compatibility":p.compatibility().to_string(),
                        "newlyInappropriate":p.newly_inappropriate,
                        "newlyAppropriate":p.newly_appropriate,
                    })
                });
                let review = model_review(&frame, json!(revision));
                Self::Features {
                    frame: Arc::new(frame),
                    values,
                    review,
                }
            }
        }))
    }

    pub(super) fn review(&self) -> Option<&Value> {
        match self {
            Self::Recognition(study) => Some(&study.review),
            Self::Features { review, .. } => Some(review),
            Self::Measure(_) => None, // The projected column is known only at execution.
        }
    }

    pub(super) fn input(&self) -> Option<&'static str> {
        matches!(self, Self::Measure(_)).then_some(GQL_OUTPUT)
    }

    pub(super) fn run(&self, world: &mut Option<DatasetOrb>) -> Result<Value, String> {
        let mut env = PlanEnv::new();
        let frame = match self {
            Self::Recognition(study) => return study.run(world).map_err(|e| e.to_string()),
            Self::Measure(unit) => {
                let table = world
                    .as_ref()
                    .and_then(|w| w.artifact(GQL_OUTPUT))
                    .ok_or("missing GQL BaseFrame")?
                    .table();
                let [field] = table.dataframe().columns() else {
                    return Err("expected one projected field".into());
                };
                field.str().map_err(|e| e.to_string())?;
                let text = col(field.name().as_str());
                let units: &[&str] = match unit {
                    Unit::Characters => &["characters"],
                    Unit::Bytes => &["bytes"],
                    Unit::Both => &["characters", "bytes"],
                };
                let frame = MetaFrame::build(
                    spec("measure", ModelView::Tokens),
                    None,
                    vec![
                        JudgmentInput::optional(
                            Feature::additive("chars", text.clone().str().len_chars()),
                            mark("characters"),
                        ),
                        JudgmentInput::optional(
                            Feature::additive("bytes", text.str().len_bytes()),
                            mark("bytes"),
                        ),
                    ],
                    Plan::from_var(GQL_OUTPUT),
                )
                .map_err(|e| e.to_string())?;
                Arc::new(
                    frame.with_schema(MeaningSchema::new().atoms("unit", units.iter().copied())),
                )
            }
            Self::Features { frame, values, .. } => {
                let values: Vec<_> = values.iter().copied().map(i64::from).collect();
                let table =
                    GDSDataFrame::new(polars::df!("value" => values).map_err(|e| e.to_string())?);
                world.get_or_insert_with(|| DatasetOrb::named("values", table.clone()));
                env = env.bind_dataset("values", Dataset::new(table));
                frame.clone()
            }
        };
        let world = world.as_mut().ok_or("missing Dataset")?;
        let mut receipt = FrameAnalysis::Sml {
            frame,
            env,
            mode: EvalMode::Fit,
        }
        .run(OUTPUT, world)?;
        let Some(FrameObject::Meta(stage)) = world.artifact(OUTPUT).and_then(|a| a.frame()) else {
            return Err("missing MetaFrame stage".into());
        };
        let admission = stage.admission();
        let dag = stage.meta_frame().dependencies();
        let order: Vec<_> = dag.order().into_iter().map(|i| &dag.labels()[i]).collect();
        let links: Vec<_> = dag
            .links()
            .iter()
            .map(|edge| {
                json!({
                    "provider":edge.provider, "feature":edge.feature, "column":edge.column,
                })
            })
            .collect();
        let refusals: Vec<_> = admission
            .refused()
            .iter()
            .map(|r| {
                json!({
                    "feature": r.feature, "reason": r.reason.as_str(), "ground": r.ground,
                })
            })
            .collect();
        // The BaseFrame receipt already contains the projected strings.
        let table = stage.appearance().table();
        let mut columns = Vec::new();
        for column in table.dataframe().columns() {
            let values = if let Ok(numbers) = column.i64() {
                numbers.into_iter().take(100).collect::<Vec<_>>()
            } else if let Ok(numbers) = column.u32() {
                numbers
                    .into_iter()
                    .take(100)
                    .map(|v| v.map(i64::from))
                    .collect()
            } else {
                continue;
            };
            columns.push(json!({"name":column.name().as_str(), "values":values}));
        }
        receipt["result"] = json!({
            "order": order, "links": links, "admitted": admission.admitted(), "refusals": refusals,
            "columns": columns, "truncated": table.row_count() > 100,
        });
        Ok(receipt)
    }
}

fn model_review(frame: &MetaFrame, revision: Value) -> Value {
    let analysis = frame.review();
    let features: Vec<_> = analysis
        .features
        .iter()
        .map(|f| {
            json!({
                "name": f.name, "modality": format!("{:?}",f.modality),
                "ground":f.ground, "downstream": f.downstream,
            })
        })
        .collect();
    let links: Vec<_> = analysis
        .links
        .iter()
        .map(|edge| {
            let mut typing = json!({"status":edge.typing.as_str()});
            if let EdgeTyping::IllTyped {
                provides, requires, ..
            } = &edge.typing
            {
                typing["provides"] = json!(provides);
                typing["requires"] = json!(requires);
            }
            json!({"provider":edge.link.provider, "feature":edge.link.feature,
                        "column":edge.link.column, "typing":typing})
        })
        .collect();
    json!({"model":analysis.model, "features":features,
                    "order":analysis.order, "links":links, "revision":revision, "graph":stage_vocabulary()})
}
