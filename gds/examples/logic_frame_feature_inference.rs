//! A MetaFrame row judgment becomes an admitted Language premise; Logic
//! derives a broader judgment, and the LogicFrame carries both over a Corpus.
//!
//! Run with `cargo run -p gds --example logic_frame_feature_inference`.
//! Inspect the saved fixture if readable, otherwise run both stages in a temporary
//! Dataset. Use `-- --save <new-directory>` to choose a destination or
//! `-- --reset` to replace the fixture explicitly.

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::folder::FrameFolder;
use gds::collections::dataset::feature::featstruct::parse_featstruct;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::{component::Model, FormBuilder};
use gds::collections::dataset::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/logic_frame_feature_inference");
    let mut args = std::env::args_os().skip(1);
    let dot = match args.next() {
        None => {
            if fixture.join(".frame").try_exists()? {
                match FrameFolder::open_existing(&fixture).and_then(|folder| folder.inspect()) {
                    Ok(saved) => {
                        println!("{saved}");
                        return Ok(());
                    }
                    Err(error) => eprintln!("Cannot inspect saved fixture: {error}"),
                }
            }
            let path =
                std::env::temp_dir().join(format!("organon-module-form-{}", uuid::Uuid::new_v4()));
            println!("Running both stages in {}", path.display());
            path
        }
        Some(arg) if arg == "--reset" && args.len() == 0 => {
            let saved = fixture.join(".frame");
            if saved.try_exists()? {
                std::fs::remove_dir_all(saved)?;
            }
            fixture
        }
        Some(arg) if arg == "--save" && args.len() == 1 => {
            let path = std::path::PathBuf::from(args.next().unwrap());
            if path.join(".frame").try_exists()? {
                return Err("Choose a new Dataset folder for --save".into());
            }
            path
        }
        _ => {
            return Err(
                "usage: logic_frame_feature_inference [--reset | --save <new-directory>]".into(),
            )
        }
    };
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

    // Derive the FeatStruct and its Polars predicate from the same Form.
    let form = form.build()?;
    let dog = Model::of_sort("dog", form.clone(), "text", "dog")?.as_feature("is_dog")?;
    let model = ModelSpec::features("model:animals");
    let meta = MetaFrame::build(
        model,
        None,
        vec![dog],
        Plan::from_dataset(corpus.dataset().clone()),
    )?
    .with_schema(form);
    let mut frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;

    let structure = frame.structure_from_feature("is_dog")?;
    let premise = structure
        .module("dogs")
        .ok_or("missing realized judgment")?;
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
    // Return through the saved Module. This licenses both truth values of
    // is_dog in the next Form, without making every Document a dog.
    let folder = FrameFolder::open_existing(&dot)?;
    folder.verify()?;
    let saved = folder.resume_logic()?;
    let mark = parse_featstruct("[-is_dog]").expect("literal FeatStruct");
    let old = saved.resumed.model.schema.as_ref().ok_or("missing Form")?;
    assert!(!old.admits(&mark));
    let outside = JudgmentInput::optional(
        Feature::additive("outside", col("is_dog").eq(lit(false))),
        mark.clone(),
    )
    .of_each_row();
    let next = saved.then_from_module(
        "dogs",
        ModelSpec::features("model:classification"),
        vec![outside],
        |p| p.named("classify-documents"),
        &PlanEnv::new(),
        EvalMode::Fit,
    )?;
    let stage = folder.write_logic_frame(&next)?;
    folder.verify()?;
    let returned = folder
        .read_model(stage)?
        .schema
        .ok_or("missing returned Form")?;
    assert!(returned.admits(&mark));
    println!("The dogs Module licenses is_dog as a flag in the next Model Form.");
    let outside = next.structure_from_feature("outside")?;
    for (fileid, value) in &outside.feature_judgment().unwrap().values {
        println!("{fileid}  outside = {value:?}");
    }
    println!("\n{}", folder.inspect()?);
    Ok(())
}
