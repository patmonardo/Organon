//! The inline Feature and tagger subset of dataset_meta_frame. Studio supplies the design.
//! The Kernel judges the marks and materializes the feature-based Plan.
use super::dataframe::{identifier, inline_frame, table, Expression, InputColumn};
use crate::collections::dataframe::{functions::col_exact, pl::DataType};
use crate::collections::dataset::{
    feature::SetOperation,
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
pub(super) struct Program {
    columns: Vec<InputColumn>,
    model: ModelInput,
    features: Vec<Mark>,
    plan: Projection,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelInput {
    id: String,
    pos: Option<Pos>,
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
    Length {
        len_chars: String,
    },
    Set {
        set_op: SetOperation,
        left: String,
        right: String,
    },
    Column(Expression),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    select_where: Option<String>,
    project: Vec<String>,
    image: Option<Image>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Image {
    input: String,
    output: String,
    predicates: Vec<String>,
    #[serde(default)]
    relation: bool,
}

pub(super) fn collect(program: Program) -> Result<Value, Box<dyn Error>> {
    let Program {
        columns,
        model,
        features,
        plan,
    } = program;
    if !identifier(&model.id) || !(1..=16).contains(&features.len()) {
        return Err("Expected a Model identifier and 1–16 Features".into());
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
        if mark.pos.is_some() && model.pos.is_none() {
            return Err("A part-of-speech mark requires a tagger".into());
        }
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
            Calculation::Set {
                set_op,
                left,
                right,
            } => {
                if fields.get(&left) != Some(&DataType::Boolean)
                    || fields.get(&right) != Some(&DataType::Boolean)
                {
                    return Err("set_op requires two Boolean columns".into());
                }
                (
                    set_op.apply(col_exact(&left), col_exact(&right)),
                    DataType::Boolean,
                )
            }
            Calculation::Column(expr) if expr.alias.is_none() => expr.lower(&fields)?,
            _ => return Err("Expected set_op, len_chars or an unaliased column expression".into()),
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
    let (kind, input, output) = match &model.pos {
        Some(_) => (ModelKind::Tagger, ModelView::Tokens, ModelView::Tags),
        None => (
            ModelKind::FeatureModel,
            ModelView::Features,
            ModelView::Features,
        ),
    };
    let spec = ModelSpec {
        id: ModelId(model.id),
        kind,
        input,
        output,
        description: None,
    };
    let mut meta = MetaFrame::build(
        spec,
        model.pos.as_ref().map(Pos::mark),
        marks,
        query.project(plan.project),
    )?;
    if model.pos.is_some() {
        meta = meta.with_schema(MeaningSchema::new().atoms("pos", ["noun", "verb"]));
    }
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
    let mut result =
        json!({"table": appearance, "admitted": admission.admitted(), "refused": refused});
    if let Some(image) = plan.image {
        if !(1..=16).contains(&image.predicates.len())
            || image.predicates.iter().collect::<HashSet<_>>().len() != image.predicates.len()
        {
            return Err("image requires 1–16 distinct predicates".into());
        }
        let trace = if image.relation {
            Plan::trace_relation_images
        } else {
            Plan::trace_images
        };
        result["images"] = json!(trace(
            &expanded.base(),
            &image.input,
            &image.output,
            &image.predicates,
        )?);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_operations_lower_boolean_features_and_reject_non_predicates() {
        let program = |op: &str, right: &str| {
            json!({
                "columns": [
                    {"name":"first","dtype":"i64","values":[2,2,1,0]},
                    {"name":"second","dtype":"i64","values":[2,1,2,0]}
                ],
                "model":{"id":"readings","pos":"noun"},
                "features":[
                    {"name":"a","expr":{"column":"first","ops":[{"op":"ge","value":2}]}},
                    {"name":"b","expr":{"column":"second","ops":[{"op":"ge","value":2}]}},
                    {"name":"selected","expr":{"set_op":op,"left":"a","right":right}}
                ],
                "plan":{"project":["selected"]}
            })
        };
        for (op, expected) in [
            ("intersection", [true, false, false, false]),
            ("union", [true, true, true, false]),
            ("difference", [false, true, false, false]),
            ("symmetric", [false, true, true, false]),
        ] {
            let result = collect(Program::deserialize(program(op, "b")).unwrap()).unwrap();
            assert_eq!(result["admitted"], json!(["a", "b", "selected"]));
            assert_eq!(
                result["table"]["rows"],
                json!(expected.map(|selected| json!({"selected": selected})))
            );
        }
        for right in ["first", "missing"] {
            let input = Program::deserialize(program("union", right)).unwrap();
            assert!(collect(input).unwrap_err().to_string().contains("Boolean"));
        }
        assert!(Program::deserialize(program("unknown", "b")).is_err());
    }
}

#[cfg(test)]
mod image_tests {
    use super::*;

    #[test]
    fn plan_returns_images_and_all_preimage_witnesses_by_id() {
        let program = json!({
            "columns":[
                {"name":"id","dtype":"str","values":["t3","t1","t2"]},
                {"name":"word","dtype":"str","values":["judgment","concept","judgment"]},
                {"name":"score","dtype":"i64","values":[0,1,2]}
            ],
            "model":{"id":"readings","pos":"noun"},
            "features":[{"name":"a","expr":{"column":"score","ops":[{"op":"ge","value":2}]}}],
            "plan":{"project":["id","word","a"],"image":{"input":"id","output":"word","predicates":["a"]}}
        });
        let output = collect(Program::deserialize(&program).unwrap()).unwrap();
        assert_eq!(
            output["images"],
            json!([{"predicate":"a","values":["judgment"],"preimage":["t2","t3"]}])
        );
        let mut invalid = program;
        invalid["columns"][0]["values"][1] = json!("t3");
        assert!(collect(Program::deserialize(&invalid).unwrap()).is_err());
    }
}
