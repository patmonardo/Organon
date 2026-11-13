//! A Corpus presupposes a Model: the Layer Form is read off the Model's Form.
//!
//! A Corpus layer is an analytic artifact: its tags are only tags under a Form that says which
//! sorts exist and which the layer may hold. That Form is the Model's. So the order is the
//! Model's Form first, then the Layer Form read off it, then the annotated Corpus, then the
//! Features marked under the Form, then the MetaFrame that realizes them.
//!
//! The Form is written with a `FormBuilder`. It is not a table builder: each verb is a proposal
//! the Form judges, refused with a ground if it would leave the Form malformed, and otherwise
//! returned with its Compatibility (do the marks and tags made under the older Form still mean what
//! they meant?).
//!
//! Run with:
//!   cargo run -p gds --example dataset_corpus_from_model

use std::collections::HashMap;

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::frame::ConceptDriver;
use gds::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
use gds::collections::dataset::language::tagger::LookupTagger;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::model::ModelFrames;
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;

fn s(text: &str) -> String {
    text.to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("== 1. the Model's Form, one judged edit at a time ==");
    let mut builder = FormBuilder::new();
    let edits = [
        builder.root_sort("word"),
        builder.sort_under("N", "word"),
        builder.sort_under("V", "word"),
        builder.sort_under("DET", "word"),
        builder.sort_under("NN", "N"),
        builder.sort_under("VBZ", "V"),
        builder.sort_under("DT", "DET"),
        builder.license_sort("pos", "word"),
    ];
    for judgment in edits {
        let judgment = judgment?;
        println!("  {:<36} {}", judgment.edit, judgment.compatibility);
    }

    println!("\n== 2. what the Form refuses (and is left as it was) ==");
    for refusal in [
        builder.license_sort("tag", "ADJ").unwrap_err(), // a sort that is not declared yet
        builder.sort_under("JJ", "modifier").unwrap_err(), // under a sort that is not there
        builder.sort_under("NN", "N").unwrap_err(),      // already there
        builder.drop_sort("word").unwrap_err(),          // an attribute still licenses it
    ] {
        println!("  {refusal}");
    }
    let form = builder.build()?;
    println!(
        "  the Form still licenses {:?} over {} sorts",
        form.entries().keys().collect::<Vec<_>>(),
        form.taxonomy().map_or(0, |t| t.len())
    );

    println!("\n== 3. the Layer Form is read off the Model's Form ==");
    // The Form says which sorts the layer may hold; how a value writes its sort (`dog/NN`) is the
    // Corpus's own convention, so the reading is added here, not taken from the Model.
    let layer_form = LayerForm::from_form(&form, "pos")?.with_reading(ValueReading::After('/'));
    println!(
        "  layer `{}` licenses `{}`; guideline {}",
        layer_form.layer(),
        layer_form.licensed(),
        layer_form.guideline_version()?
    );

    println!("\n== 4. the Corpus, annotated under it ==");
    let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"])?;
    let dictionary = LookupTagger::new(HashMap::from([
        (s("the"), s("DT")),
        (s("a"), s("DT")),
        (s("dog"), s("NN")),
        (s("cat"), s("NNP")), // a tag the Form does not have
        (s("barks"), s("VBZ")),
        (s("purrs"), s("VBZ")),
    ]));
    corpus.annotate_tags(
        &WhitespaceTokenizer,
        &dictionary,
        &layer_form.provenance("lookup", "dictionary")?,
    )?;
    let valuation = corpus.layer_valuation(&layer_form)?;
    println!(
        "  accepted {} tags; refused {} (clean: {})",
        valuation.accepted().height(),
        valuation.refused().height(),
        valuation.is_clean()
    );
    println!("{}", valuation.refused().dataframe());

    println!("== 5. the Features marked under the Form, and the MetaFrame ==");
    let source = || PlanSource::Value(corpus.dataset().clone());
    let marks = vec![
        FeatureMark::optional(
            Feature::additive(source(), "chars", col("text").str().len_chars()),
            parse_featstruct("[pos='NN']").expect("featstruct"),
        ),
        FeatureMark::optional(
            Feature::additive(source(), "long", col("chars").gt(lit(11_u32))),
            parse_featstruct("[pos='N']").expect("featstruct"),
        ),
        // `tense` is not an attribute the Form licenses
        FeatureMark::optional(
            Feature::additive(source(), "past", col("chars").gt(lit(0_u32))),
            parse_featstruct("[tense='past']").expect("featstruct"),
        ),
    ];
    let spec = ModelSpec {
        id: ModelId("model:pos".to_string()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    };
    let meta_frame = MetaFrame::build(
        spec.clone(),
        Some(parse_featstruct("[pos='word']").expect("featstruct")),
        marks,
        Plan::from_dataset(corpus.dataset().clone()),
    )?
    .with_schema(form.clone());
    let expanded = meta_frame.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("  admitted: {:?}", expanded.admission().admitted());
    println!("{}", expanded.admission().refusals_frame()?.dataframe());

    println!("== 6. revising the Form: what would it do? ==");
    let mut revision = FormBuilder::revising(form.clone());
    revision.sort_under("NNS", "N")?;
    revision.drop_sort("NN")?;
    for judgment in revision.judgments() {
        println!("  {:<36} {}", judgment.edit, judgment.compatibility);
    }
    let proposal = meta_frame.propose_form(&revision.build()?)?;
    println!(
        "  as a whole: {}; marks that stop being appropriate: {:?}",
        revision.compatibility(),
        proposal.newly_inappropriate
    );
    let revised_layer =
        LayerForm::from_form(&revision.build()?, "pos")?.with_reading(ValueReading::After('/'));
    println!(
        "  the layer under the revised Form is {} the guideline the Corpus was annotated under",
        if revised_layer.guideline_version()? == layer_form.guideline_version()? {
            "still"
        } else {
            "no longer"
        }
    );

    println!("\n== 7. the Model as it is stored: tables ==");
    let frames = ModelFrames {
        spec,
        schema: Some(form),
        seed: None,
        seed_force: Default::default(),
        seed_input: None,
        essence: None,
    }
    .frames()?;
    for (name, frame) in frames.iter() {
        println!("  {name:<18} {} rows", frame.height());
    }
    Ok(())
}
