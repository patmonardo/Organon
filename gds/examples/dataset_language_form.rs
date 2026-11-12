//! A Feature written as a description, its Mark derived from the Model's Form.
//!
//! The Language modules: a `Taxonomy` (a type hierarchy of sorts), a Form that holds it
//! (`pos` is any word sort), the Form written as a `Signature`, and `Description`s over it
//! (ALE's attribute-value logic). A description's most general satisfier is the Mark of the
//! Feature; Box 1 then unifies Marks by the hierarchy, so `pos:NNP` refines `pos:N`.
//!
//! Run with:
//!   cargo run -p gds --example dataset_language_form

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::language::description::Description;
use gds::collections::dataset::language::taxonomy::Taxonomy;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::appropriateness::MeaningSchema;
use gds::collections::dataset::model::prep::{prepare_model_in, FeatureMark, MarkRequirement};
use gds::collections::dataset::plan::{EvalMode, PlanEnv, PlanSource};
use gds::collections::dataset::prelude::*;
use gds::tbl_def;

fn s(text: &str) -> String {
    text.to_string()
}

fn main() {
    // A type hierarchy: NNPS is both proper and plural, so NNP and NNS unify to it.
    let tags = Taxonomy::from_edges(
        [
            ("N", "word"),
            ("V", "word"),
            ("NN", "N"),
            ("NNS", "N"),
            ("NNP", "N"),
            ("NNPS", "NNP"),
            ("NNPS", "NNS"),
            ("VB", "V"),
        ]
        .map(|(a, b)| (s(a), s(b))),
    )
    .expect("a bounded-complete hierarchy");
    println!("NNP unify NNS  = {:?}", tags.unify("NNP", "NNS").unwrap());
    println!(
        "NN  unify NNS  = {:?} (a clash)",
        tags.unify("NN", "NNS").unwrap()
    );
    println!(
        "NN  generalize VB = {:?}",
        tags.generalize("NN", "VB").unwrap()
    );
    println!(
        "unify table:\n{}\n",
        tags.unify_table().unwrap().dataframe()
    );

    // The Model's Form: what the tagger can disclose. `pos` is any word sort.
    let form = MeaningSchema::new()
        .with_taxonomy(tags)
        .sort("pos", "word")
        .node("agr", MeaningSchema::new().atoms("num", ["sg", "pl"]))
        .flag("proper");
    let signature = form.signature().expect("the Form as a Signature");
    println!(
        "the Form as a Signature: record has {:?}\n",
        signature.features("record")
    );

    // Descriptions, and the Marks they say.
    for text in [
        "pos:NNP",
        "pos:NNP, agr:num:sg, proper:true",
        "[pos]==[agr,num]",
        "pos:(NN;VB)",
        "pos:VB, pos:NN",
    ] {
        let description = Description::parse(text).expect("parsed");
        match form.marks(&signature, &description) {
            Ok(marks) if marks.is_empty() => println!("{text:<36} no structure satisfies it"),
            Ok(marks) => {
                for mark in marks {
                    println!("{text:<36} says {}", format_featstruct(&mark));
                }
            }
            Err(error) => println!("{text:<36} {error}"),
        }
    }

    // Box 1: Features written as descriptions, their Marks unified by the hierarchy.
    let feature =
        |name: &str| Feature::new(Plan::new(PlanSource::Var("x".to_string()))).named(name);
    let described = |name: &str, text: &str| {
        FeatureMark::described(
            feature(name),
            &form,
            &signature,
            text,
            MarkRequirement::Optional,
        )
        .expect("described")
    };
    let spec = ModelSpec {
        id: ModelId("example.tagger".to_string()),
        kind: ModelKind::Tagger,
        input: ModelView::Tokens,
        output: ModelView::Tags,
        description: None,
    };
    let essence = prepare_model_in(
        spec,
        None,
        vec![
            described("noun", "pos:N"),
            described("proper", "pos:NNP, proper:true"),
            described("plural", "pos:NNS"),
            described("noun_again", "pos:N"),
            described("verb", "pos:V"),
        ],
        None,
        Some(&form),
    )
    .expect("prepared");
    println!("\nBox 1, one Feature at a time:");
    for marked in &essence.features {
        println!(
            "  {:<12} {:?}: {}",
            marked.feature.name().unwrap_or("?"),
            marked.modality,
            marked.derivation.note
        );
    }
    println!(
        "essence: {}",
        format_featstruct(essence.accumulated.as_ref().expect("essence"))
    );

    // Typed Feature edges: one Feature adds the `pos` column, another reads it. The
    // provider's mark is its promise about the column, the reader's its requirement.
    println!("\ntyped Feature edges (provider promises, reader requires):");
    for (promises, requires, provides_in_data) in [
        ("NNPS", "NNP", "NNPS"),
        ("N", "NNP", "NNP"),
        ("N", "word", "VB"),
    ] {
        let numbers = Dataset::new(tbl_def!((value: i64 => [1, 2, 3])).expect("table"));
        let stage = MetaFrame::build(
            ModelSpec {
                id: ModelId("example.typed".to_string()),
                kind: ModelKind::Tagger,
                input: ModelView::Tokens,
                output: ModelView::Tags,
                description: None,
            },
            None,
            vec![
                FeatureMark::optional(
                    Feature::additive(
                        PlanSource::Var("ds".to_string()),
                        "is_name",
                        col("pos").eq(lit("NNP")),
                    ),
                    parse_featstruct(&format!("[pos='{requires}']")).expect("mark"),
                ),
                FeatureMark::optional(
                    Feature::additive(
                        PlanSource::Var("ds".to_string()),
                        "pos",
                        lit(provides_in_data.to_string()),
                    ),
                    parse_featstruct(&format!("[pos='{promises}']")).expect("mark"),
                ),
            ],
            Plan::from_dataset(numbers),
        )
        .expect("MetaFrame")
        .with_schema(form.clone())
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage");
        println!(
            "  provider promises {promises:<4} reader requires {requires:<4} data holds {provides_in_data:<5} -> {:?}",
            stage.meta_frame().typed_dependencies()[0].typing
        );
        for refusal in stage.admission().refused() {
            println!(
                "      refused {}: {} ({})",
                refusal.feature,
                refusal.reason.as_str(),
                refusal.ground
            );
        }
        for broken in stage.broken_promises() {
            println!(
                "      broken promise: `{}` promised {} for `{}`, but the data has {:?}",
                broken.feature, broken.promised, broken.column, broken.offending
            );
        }
    }
}
