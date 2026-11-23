//! A MetaFrame row judgment becomes an admitted Language premise; Logic
//! derives a broader judgment, and the LogicFrame carries both over a Corpus.
//!
//! Run with `cargo run -p gds --example logic_frame_feature_inference`.
//! The dot stays in `gds/fixtures/collections/dataset/logic_frame_feature_inference`;
//! rerun to inspect it, or use `-- --reset` to replace it explicitly.

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::folder::FrameFolder;
use gds::collections::dataset::feature::featstruct::parse_featstruct;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/logic_frame_feature_inference");
    let saved_frame = dot.join(".frame");
    let reset = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--reset") => true,
        Some(other) => return Err(format!("unknown argument `{other}`; use --reset").into()),
    };
    if saved_frame.exists() && !reset {
        println!("{}", FrameFolder::open(&dot)?.inspect()?);
        return Ok(());
    }
    if reset && saved_frame.exists() {
        std::fs::remove_dir_all(&saved_frame)?;
    }
    std::fs::create_dir_all(&dot)?;

    let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/dataset_oculus/sources");
    let corpus = Corpus::from_folder(sources)?;
    let mut form = FormBuilder::new();
    form.root_sort("animal")?;
    form.sort_under("mammal", "animal")?;
    form.sort_under("dog", "mammal")?;
    form.sort_under("cat", "mammal")?;
    form.license_sort("text", "animal")?;

    let dog = JudgmentInput::optional(
        Feature::additive("is_dog",
            col("text").eq(lit("dog")),
        ),
        parse_featstruct("[text='dog']").expect("a literal Feature mark"),
    )
    .of_each_row();
    let model = ModelSpec {
        id: ModelId("model:animals".into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    };
    let meta = MetaFrame::build(
        model,
        None,
        vec![dog],
        Plan::from_dataset(corpus.dataset().clone()),
    )?
    .with_schema(form.build()?);
    let mut frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;

    let premise = frame.structure_from_feature("is_dog").map(|structure| structure.module("dogs").expect("realized Structure produces a module"))?;
    assert!(frame.admit_modules(vec![premise.clone()])?.is_empty());
    let conclusion = frame.infer_feature_subsort("dogs", "mammal", "mammals", "is_mammal")?;
    assert!(frame
        .admit_modules(vec![premise, conclusion.clone()])?
        .is_empty());

    println!("Rule: dog is below mammal in the Model's Form");
    println!("Premise module: dogs; conclusion module: mammals");
    for (fileid, value) in &conclusion.feature_judgment().unwrap().values {
        println!("{fileid}: is_mammal = {value:?}");
    }
    println!(
        "Conclusion depends on: {:?}",
        frame.logic().upstream("mammals")
    );
    let folder = FrameFolder::open(&dot)?;
    folder.write_logic_frame(&frame)?;
    println!("\n{}", folder.inspect()?);
    Ok(())
}
