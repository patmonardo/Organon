//! Kernel example of the Ideal:Real distinction through controlled comparisons.
//! A text observation stands in for the Real side of this experiment.
//! cargo run -p gds --example dataset_mf_ideal_real
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement, BaseFrame},
    core::folder::FrameFolder,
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

fn observe(text: &str) -> Result<BaseFrame, Box<dyn std::error::Error>> {
    let nodes = tbl_def!((id: ["a"]), (label: ["Document"]))?
        .with_columns_exprs(&[lit(text.to_owned()).alias("text")])?;
    let graph = KnowledgeGraph::new(nodes, KnowledgeGraph::empty()?.links().clone())?;
    let query = gql_return!(matching(node("d").with_label("Document"), []);
        d.id as document, d.text as text);
    Ok(Statement::new(query, graph.sources()).run_base(None, None)?)
}

fn measurement(
    base: BaseFrame,
    form: MeaningSchema,
) -> Result<MetaFrame, Box<dyn std::error::Error>> {
    let unit = |value: &str| FeatStruct::Dict([("unit".into(), FeatValue::text(value))].into());

    Ok(MetaFrame::build(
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
    .with_schema(form))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!("organon-ideal-real-{}", uuid::Uuid::new_v4()));
    let source = observe("café")?;
    let form = MeaningSchema::new().atoms("unit", ["characters", "bytes"]);
    let original = measurement(source, form.clone())?;
    let env = PlanEnv::new();

    // Each comparison starts from its own observation, so each has its own
    // stage chain. The baseline remains available for read-back.
    let baseline = root.join("baseline");
    FrameFolder::open(&baseline)?.write_stage(&original.materialize(&env, EvalMode::Fit)?)?;

    let new_observation = measurement(observe("cafés")?, form)?;
    let revised_form = original.with_schema(MeaningSchema::new().atoms("unit", ["bytes"]));
    for (name, frame) in [
        ("real-observation-changed", new_observation),
        ("ideal-form-revised", revised_form),
    ] {
        let stage = frame.materialize(&env, EvalMode::Fit)?;
        FrameFolder::open(root.join(name))?.write_stage(&stage)?;
    }

    for name in ["baseline", "real-observation-changed", "ideal-form-revised"] {
        let folder = FrameFolder::open(root.join(name))?;
        folder.verify()?;
        let model = folder.read_model(0)?;
        println!("\n{name}");
        if let Some(form) = model.schema {
            println!("Saved Form {:?}", form.entries());
        }
        println!("{}", folder.inspect()?);
        println!("{}", folder.read_base(0)?.dataframe().dataframe());
    }
    println!("The changed observation has a different Beginning and keeps the original Form.");
    println!(
        "The revised Form shares the baseline Beginning and changes the Feature that appears."
    );
    println!("The two comparisons are independent. Each store preserves the grounds of its own judgment.");
    println!("Saved stores under {}", root.display());
    Ok(())
}
