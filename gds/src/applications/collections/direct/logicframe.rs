//! Interpret one realized Boolean Feature over a finite document domain.
use crate::collections::dataframe::{col, lit};
use crate::collections::dataset::{
    corpus::Corpus,
    logic_frame::LogicFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
};
use crate::ml::nlp::sem::{
    evaluate::{Assignment, Denotation, Model, Valuation},
    logic::{parse, Variable},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeSet, error::Error};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Program {
    documents: Vec<String>,
    threshold: u32,
    formulas: Vec<String>,
}

pub(super) fn collect(program: Program) -> Result<Value, Box<dyn Error>> {
    if !(1..=256).contains(&program.documents.len())
        || program
            .documents
            .iter()
            .any(|s| s.encode_utf16().count() > 4096)
        || program.threshold > 4096
    {
        return Err("Expected 1–256 documents and lengths bounded by 4096".into());
    }
    if !(1..=2).contains(&program.formulas.len())
        || program
            .formulas
            .iter()
            .any(|s| !matches!(s.as_str(), "all x.Long(x)" | "exists x.Long(x)"))
    {
        return Err("Expected one or two quantified Long claims".into());
    }
    let corpus = Corpus::from_texts(&program.documents)?;
    let meta = crate::meta_frame! {
        model: ModelSpec {
            id: ModelId("document-length".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None
        },
        features: { "long" => col("text").str().len_chars().gt(lit(program.threshold)) },
        plan: Plan::from_dataset(corpus.dataset().clone()).named("measure-documents"),
    }?;
    let frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let structure = frame.structure_from_feature("long")?;
    let judgment = structure
        .feature_judgment()
        .ok_or("Missing Feature judgment")?;
    let documents = frame.corpus().document_texts()?;
    let domain: BTreeSet<_> = documents.iter().map(|(id, _)| id.clone()).collect();
    let mut extension = BTreeSet::new();
    for id in &domain {
        match judgment.values.get(id).and_then(|v| v.as_deref()) {
            Some("true") => {
                extension.insert(vec![id.clone()]);
            }
            Some("false") => {}
            _ => return Err(format!("Missing Boolean determination for {id}").into()),
        }
    }
    let model = Model::new(
        domain.clone(),
        Valuation::from_pairs([("Long".into(), Denotation::Relation(extension))]),
    )?;
    let assignment = Assignment::new(domain);
    let witnesses = model.satisfiers(&parse("Long(x)")?, &Variable::new("x"), &assignment)?;
    let rows: Vec<_> = documents.into_iter().map(|(id, text)| {
        json!({"id":id, "text":text, "length":text.chars().count(), "long":witnesses.contains(&id)})
    }).collect();
    let mut claims = Vec::new();
    for formula in program.formulas {
        let truth = model
            .evaluate(&formula, &assignment)?
            .as_bool()
            .ok_or("Expected truth value")?;
        claims.push(json!({"formula":formula, "truth":truth}));
    }
    Ok(json!({"rows":rows, "claims":claims}))
}
