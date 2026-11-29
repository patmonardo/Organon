//! Kernel experiment in empirical adequacy: compare two Model Forms over one GQL appearance.
//!
//! Question: What changes when we revise a Form?
//! Keep the GQL input fixed and compare the grounds before and after the proposed revision.
//! cargo run -p gds --example dataset_mf_model_gql_form_revision
use gds::collections::dataframe::col;
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement},
    dsl::functions::graph::{matching, node},
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature,
    },
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What changes when we revise a Form?\n");

    let nodes = tbl_def!((id: ["a"]), (label: ["Document"]), (text: ["café"]))?;
    let graph = KnowledgeGraph::new(nodes, KnowledgeGraph::empty()?.links().clone())?;
    let query = gql_return!(matching(node("d").with_label("Document"), []);
        d.id as document, d.text as text);
    let base = Statement::new(query, graph.sources()).run_base(None, None)?;

    let unit = |value: &str| FeatStruct::Dict([("unit".into(), FeatValue::text(value))].into());

    let meta = MetaFrame::build(
        ModelSpec {
            id: ModelId("document-measurement".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![
            JudgmentInput::optional(
                Feature::additive("chars", col("text").str().len_chars()),
                unit("characters"),
            ),
            JudgmentInput::optional(
                Feature::additive("bytes", col("text").str().len_bytes()),
                unit("bytes"),
            ),
        ],
        // Keep the available columns so a refusal remains visible on a completed stage.
        Plan::from_base(base).named("measure-available-text"),
    )?
    .with_schema(MeaningSchema::new().atoms("unit", ["characters", "bytes"]));

    let env = PlanEnv::new();
    let original = meta.materialize(&env, EvalMode::Fit)?;
    println!(
        "Original Form licenses characters and bytes. The first proposal establishes characters."
    );
    println!("{}", original.inspect());
    println!("Appearance:\n{}", original.appearance().table().dataframe());

    let byte_form = MeaningSchema::new().atoms("unit", ["bytes"]);
    let proposal = meta.propose_form(&byte_form)?;
    println!("\nPropose a Form for UTF-8 storage measurement.");
    println!("Compatibility {:?}", proposal.compatibility());
    println!("Newly inappropriate {:?}", proposal.newly_inappropriate);
    println!("Newly appropriate {:?}", proposal.newly_appropriate);
    println!("This comparison checks marks against Form. The bytes mark was already licensed.");
    println!("To find out whether bytes can now appear, adopt the Form and run the Plan again.");

    let revised = meta
        .with_schema(byte_form)
        .materialize(&env, EvalMode::Fit)?;
    println!("\nRevised Form, same GQL Base and Plan");
    println!("{}", revised.inspect());
    println!("Appearance:\n{}", revised.appearance().table().dataframe());
    println!("Compare the Beginning and End fingerprints, then compare the recorded grounds.");
    Ok(())
}
