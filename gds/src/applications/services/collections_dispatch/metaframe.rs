//! The inline tagger subset of dataset_meta_frame. Studio supplies the design.
//! The Kernel judges the marks and materializes the feature-based Plan.
use super::dataframe::{identifier, inline_frame, table, Expression, InputColumn};
use crate::applications::response::{err, ok};
use crate::collections::dataframe::{functions::col_exact, pl::DataType};
use crate::collections::dataset::{
    meta_frame::MetaFrame,
    model::appropriateness::MeaningSchema,
    plan::{EvalMode, PlanEnv},
    prelude::*,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Program {
    columns: Vec<InputColumn>,
    model: Tagger,
    features: Vec<Mark>,
    plan: Projection,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tagger {
    id: String,
    pos: Pos,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Pos {
    Noun,
    Verb,
}

impl Pos {
    fn mark(&self) -> FeatStruct {
        parse_featstruct(match self {
            Self::Noun => "[pos='noun']",
            Self::Verb => "[pos='verb']",
        })
        .expect("static part of speech")
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mark {
    name: String,
    expr: Calculation,
    pos: Option<Pos>,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Calculation {
    Length { len_chars: String },
    Column(Expression),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    select_where: Option<String>,
    project: Vec<String>,
}

fn collect(program: Program) -> Result<Value, Box<dyn Error>> {
    let Program {
        columns,
        model,
        features,
        plan,
    } = program;
    if !identifier(&model.id) || !(1..=16).contains(&features.len()) {
        return Err("Expected a tagger identifier and 1–16 Features".into());
    }
    let frame = inline_frame(columns)?;
    let mut fields: HashMap<_, _> = frame
        .dataframe()
        .columns()
        .iter()
        .map(|c| (c.name().to_string(), c.dtype().clone()))
        .collect();
    let mut marks = Vec::new();
    for mark in features {
        if !identifier(&mark.name) || fields.contains_key(&mark.name) {
            return Err("Features must add distinct new columns".into());
        }
        let (expr, dtype) = match mark.expr {
            // Let admission report an absent word column, as in dataset_meta_frame.
            Calculation::Length { len_chars } if identifier(&len_chars) => {
                if fields
                    .get(&len_chars)
                    .is_some_and(|t| *t != DataType::String)
                {
                    return Err("len_chars requires a string column".into());
                }
                (
                    col_exact(&len_chars)
                        .str()
                        .len_chars()
                        .cast(DataType::Int64),
                    DataType::Int64,
                )
            }
            Calculation::Column(expr) if expr.alias.is_none() => expr.lower(&fields)?,
            _ => return Err("Expected len_chars or an unaliased column expression".into()),
        };
        fields.insert(mark.name.clone(), dtype);
        let feature = Feature::additive(mark.name, expr);
        marks.push(match mark.pos {
            Some(pos) => JudgmentInput::required(feature, pos.mark()),
            None => JudgmentInput::contingent(feature),
        });
    }
    let mut projected = HashSet::new();
    if !(1..=32).contains(&plan.project.len())
        || !plan
            .project
            .iter()
            .all(|n| fields.contains_key(n) && projected.insert(n))
    {
        return Err("Project 1–32 distinct declared columns".into());
    }
    let mut query = Plan::from_dataset(Dataset::new(frame));
    if let Some(predicate) = plan.select_where {
        if fields.get(&predicate) != Some(&DataType::Boolean) {
            return Err("select_where requires a Boolean column".into());
        }
        query = query.select_where(predicate);
    }
    let spec = ModelSpec {
        id: ModelId(model.id),
        kind: ModelKind::Tagger,
        input: ModelView::Tokens,
        output: ModelView::Tags,
        description: None,
    };
    let meta = MetaFrame::build(
        spec,
        Some(model.pos.mark()),
        marks,
        query.project(plan.project),
    )?
    .with_schema(MeaningSchema::new().atoms("pos", ["noun", "verb"]));
    let expanded = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    let admission = expanded.admission();
    let refused: Vec<_> = admission
        .refused()
        .iter()
        .map(|r| {
            json!({
                "feature": r.feature, "reason": r.reason.as_str(), "ground": r.ground
            })
        })
        .collect();
    let appearance = table(
        expanded.appearance().table(),
        expanded.lowered().explain(false)?,
        expanded.optimized()?.explain(),
    )?;
    Ok(json!({"table": appearance, "admitted": admission.admitted(), "refused": refused}))
}

pub(super) fn handle(request: &Value, op: &str) -> Value {
    match serde_json::from_value::<Program>(request["program"].clone())
        .map_err(|e| e.to_string())
        .and_then(|p| collect(p).map_err(|e| e.to_string()))
    {
        Ok(data) => ok(op, data),
        Err(error) => err(op, "INVALID_METAFRAME", error),
    }
}
