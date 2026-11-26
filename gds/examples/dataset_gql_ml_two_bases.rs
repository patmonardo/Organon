//! Kernel experiment in empirical adequacy: run one MetaFrame over two GQL appearances.
//!
//! Question: Which conditions come from the Base?
//! Keep the Model and Plan fixed and vary the GQL projection. Compare the two judgments.
//! cargo run -p gds --example dataset_gql_ml_two_bases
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
    Dataset,
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Which conditions come from the Base?\n");

    let nodes = tbl_def!((id: ["a"]), (label: ["Document"]), (text: ["café"]))?;
    let graph = KnowledgeGraph::new(nodes, KnowledgeGraph::empty()?.links().clone())?;
    let document = node("d").with_label("Document");
    let with_text = gql_return!(matching(document.clone(), []);
        d.id as document, d.text as text);
    let identity_only = gql_return!(matching(document, []); d.id as document);

    let unit = |value: &str| FeatStruct::Dict([("unit".into(), FeatValue::text(value))].into());

    // Both runs use this exact MetaFrame. The variable lets the caller
    // supply a different GQL appearance at execution time.
    let meta = MetaFrame::build(
        ModelSpec {
            id: ModelId("character-measurement".into()),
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
        Plan::from_var("documents").named("measure-available-text"),
    )?
    .with_schema(MeaningSchema::new().atoms("unit", ["characters", "bytes"]));

    println!("One Model, one Form, one Plan. Only the GQL projection changes.");
    for (label, query) in [
        ("Document with text", with_text),
        ("Document identity only", identity_only),
    ] {
        let base = Statement::new(query, graph.sources()).run_base(None, None)?;
        println!("\n{label}\n{}", base.dataframe().dataframe());

        // PlanEnv binds a Dataset. This handoff starts at the GQL result table.
        let env = PlanEnv::new().bind_dataset("documents", Dataset::new(base.dataframe().clone()));
        let stage = meta.materialize(&env, EvalMode::Fit)?;
        println!("{}", stage.inspect());
        println!("Appearance:\n{}", stage.appearance().table().dataframe());
    }

    println!("\nThe missing text accounts for the changed chars decision.");
    println!("The bytes proposal conflicts with the prepared character unit in both runs.");
    println!("The two Beginning/End pairs describe independent executions of the same Plan.");
    Ok(())
}
