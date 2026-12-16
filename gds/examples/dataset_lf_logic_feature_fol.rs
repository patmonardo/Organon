//! Logic layer. Interpret a realized Feature as a predicate and check the
//! judgment against its Corpus witnesses. Target: conceptual validity.
//! Append -- --record to refresh the Doctrine exercise.

#[path = "support/doctrine_fixture.rs"]
mod doctrine_fixture;
use serde_json::json;

use std::collections::BTreeSet;

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    corpus::Corpus,
    logic_frame::LogicFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
};
use gds::meta_frame;
use gds::ml::nlp::sem::{
    evaluate::{Assignment, Denotation, Model, Valuation},
    logic::{parse, Variable},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corpus = Corpus::from_texts(&["café", "judgment"])?;
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("document-length".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None
        },
        features: { "long" => col("text").str().len_chars().gt(lit(7u32)) },
        plan: Plan::from_dataset(corpus.dataset().clone()).named("measure-documents"),
    }?;
    let frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let structure = frame.structure_from_feature("long")?;
    let judgment = structure
        .feature_judgment()
        .ok_or("missing Feature judgment")?;
    println!("ML determines long by counting Unicode scalar values and testing > 7.");
    for (id, value) in &judgment.values {
        println!("  {id} -> {value:?}");
    }

    let documents = frame.corpus().document_texts()?;
    let domain: BTreeSet<_> = documents.iter().map(|(id, _)| id.clone()).collect();
    let mut extension = BTreeSet::new();
    // This lesson supplies the interpretation explicitly. Each true document
    // enters the unary relation. Missing evidence leaves the interpretation incomplete.
    for id in &domain {
        match judgment.values.get(id).and_then(|value| value.as_deref()) {
            Some("true") => {
                extension.insert(vec![id.clone()]);
            }
            Some("false") => {}
            other => {
                return Err(
                    format!("expected a Boolean determination for {id}, got {other:?}").into(),
                )
            }
        }
    }
    println!("Language interpretation over documents {domain:?}");
    println!("Long denotes {extension:?}");
    let model = Model::new(
        domain.clone(),
        Valuation::from_pairs([("Long".into(), Denotation::Relation(extension))]),
    )?;
    let assignment = Assignment::new(domain);
    let sentence = "all x.Long(x)";
    println!(
        "Logic evaluates {sentence} to {:?}",
        model.evaluate(sentence, &assignment)?
    );
    let counterexamples =
        model.satisfiers(&parse("-Long(x)")?, &Variable::new("x"), &assignment)?;
    let witnesses = model.satisfiers(&parse("Long(x)")?, &Variable::new("x"), &assignment)?;
    let mut claims = Vec::new();
    for (formula, expected) in [
        (sentence, counterexamples.is_empty()),
        ("exists x.Long(x)", !witnesses.is_empty()),
    ] {
        let truth = model
            .evaluate(formula, &assignment)?
            .as_bool()
            .ok_or("expected truth value")?;
        assert_eq!(truth, expected);
        claims.push(json!({"formula": formula, "truth": truth}));
    }
    let mut rows = Vec::new();
    for (id, text) in documents {
        assert_ne!(witnesses.contains(&id), counterexamples.contains(&id));
        rows.push(json!({"id": id, "text": text, "length": text.chars().count(), "long": witnesses.contains(&id)}));
        if counterexamples.contains(&id) {
            println!("  Counterexample {id}: {text:?}");
        }
    }
    doctrine_fixture::record(json!({"rows": rows, "claims": claims}))
}
