//! Named Features with explicit NLTK-style feature structures, judged under a Model.
//!
//! A Taxonomy licenses sort values; the Model checks each Feature's partial
//! structure and the Plan executes admitted Features.
//!
//! Run with:
//!   cargo run -p gds --example dataset_language_form

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::language::taxonomy::Taxonomy;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::appropriateness::MeaningSchema;
use gds::collections::dataset::plan::prep::{prepare_model_in, JudgmentInput};
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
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
    // Box 1: explicit structures are checked against the Model and unified by the hierarchy.
    let feature = |name: &str| Feature::empty().named(name);
    let marked = |name: &str, content: &str| {
        JudgmentInput::optional(feature(name), parse_featstruct(content).expect("structure"))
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
            marked("noun", "[pos='N']"),
            marked("proper", "[pos='NNP', proper=True]"),
            marked("plural", "[pos='NNS']"),
            marked("noun_again", "[pos='N']"),
            marked("verb", "[pos='V']"),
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
    // The provider's structural content promises a sort; the reader's requires one.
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
                JudgmentInput::optional(
                    Feature::additive("is_name",
                        col("pos").eq(lit("NNP")),
                    ),
                    parse_featstruct(&format!("[pos='{requires}']")).expect("mark"),
                ),
                JudgmentInput::optional(
                    Feature::additive("pos",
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
