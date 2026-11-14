//! A MetaFrame row judgment becomes an admitted Language premise; Logic
//! derives a broader judgment, and the LogicFrame carries both over a Corpus.
//!
//! Run with `cargo run -p gds --example logic_frame_feature_inference`.

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::feature::featstruct::parse_featstruct;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corpus = Corpus::from_texts(&["dog", "cat", "dog"])?;
    let mut form = FormBuilder::new();
    form.root_sort("animal")?;
    form.sort_under("mammal", "animal")?;
    form.sort_under("dog", "mammal")?;
    form.sort_under("cat", "mammal")?;
    form.license_sort("text", "animal")?;

    let dog = FeatureMark::optional(
        Feature::additive(
            PlanSource::Var("ds".into()),
            "is_dog",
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

    let premise = frame.language_from_feature("is_dog", "dogs")?;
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
    Ok(())
}
