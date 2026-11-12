//! MetaFrame: `<Model, Feature, Plan>`, the Ideal DataFrame, materialized.
//!
//! A MetaFrame is deferred. Materializing it admits each additive Feature against
//! the frame as Polars resolves it, lowers the Plan on top of the admitted
//! Features as one Polars plan, and returns the expanded MetaFrame: the
//! appearance, the admission record (what did not appear, and why, as a
//! DataFrame), the lowered and optimized plan, and the relations among the triple.
//!
//! Run with:
//!   cargo run -p gds --example dataset_metaframe

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::appropriateness::MeaningSchema;
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;
use gds::tbl_def;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("== MetaFrame ==");
    println!();

    let dataset = Dataset::new(tbl_def!(
        (term_id: i64 => [1, 2, 3]),
        (token: ["concept", "judgment", "syllogism"]),
    )?);
    let source = || PlanSource::Value(dataset.clone());
    let noun = parse_featstruct("[pos='noun']").expect("featstruct");
    let verb = parse_featstruct("[pos='verb']").expect("featstruct");

    // Model: a tagger whose essence says every term is a noun.
    let spec = ModelSpec {
        id: ModelId("example.tagger".to_string()),
        kind: ModelKind::Tagger,
        input: ModelView::Tokens,
        output: ModelView::Tags,
        description: None,
    };

    // Features: additive columns. Two go wrong, in different ways. Even the
    // decision to keep a row is a Feature (`is_long`), so it has a name and a ground.
    let marks = vec![
        FeatureMark::contingent(Feature::additive(
            source(),
            "token_len",
            col("token").str().len_chars(),
        )),
        FeatureMark::contingent(Feature::additive(
            source(),
            "is_long",
            col("token_len").gt(lit(7_u32)),
        )),
        FeatureMark::contingent(Feature::additive(
            source(),
            "lemma_len",
            col("lemma").str().len_chars(),
        )),
        FeatureMark::required(
            Feature::additive(source(), "verb_flag", col("term_id").gt(lit(0_i64))),
            verb,
        ),
        // Unification would accept `tense` as new information; the Form does not.
        FeatureMark::optional(
            Feature::additive(source(), "tense_flag", col("term_id").gt(lit(1_i64))),
            parse_featstruct("[tense='past']").expect("featstruct"),
        ),
    ];

    // Plan: a relational composition over the frame the Features expand. It names
    // Features and carries no Polars expression: the Polars DSL enters only
    // through the Features above.
    let plan = Plan::from_dataset(dataset.clone())
        .named("long-tokens")
        .select_where("is_long")
        .project(["term_id", "token", "token_len"]);
    assert!(plan.is_feature_based());

    // The Model's Form: the meanings a tagger faculty can disclose. It persists to
    // every later stage.
    let schema = MeaningSchema::new().atoms("pos", ["noun", "verb"]);
    let meta_frame = MetaFrame::build(spec, Some(noun), marks, plan)?.with_schema(schema);
    println!("model:    {}", meta_frame.model_anchor());
    println!("features: {:?}", meta_frame.feature_anchors());
    println!();

    let expanded = meta_frame.materialize(&PlanEnv::new(), EvalMode::Fit)?;

    println!("-- appearance --");
    println!("{}", expanded.appearance().table().dataframe());
    println!();

    println!("-- admission --");
    println!("admitted: {:?}", expanded.admission().admitted());
    println!("{}", expanded.admission().refusals_frame()?.dataframe());
    println!();

    println!("-- the Polars plan --");
    println!("lowered:   {:?}", expanded.lowered().kinds());
    println!("optimized: {:?}", expanded.optimized()?.kinds());
    println!("{}", expanded.optimized()?.explain());
    println!();

    println!("-- relations among Model, Feature, Plan --");
    for binding in expanded.mediation().bindings() {
        println!(
            "  {}:{} --{}--> {}:{}",
            binding.from.kind().as_str(),
            binding.from.value(),
            binding.relation.as_str(),
            binding.to.kind().as_str(),
            binding.to.value()
        );
    }
    println!();

    // Closure: Plan(MetaFrame) -> MetaFrame'. The appearance is the next source.
    println!("-- then: the appearance becomes the next MetaFrame's source --");
    let second_spec = ModelSpec {
        id: ModelId("example.scorer".to_string()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    };
    let second = expanded
        .then(
            second_spec,
            vec![
                // Reads token_len, which the first stage's Feature added.
                FeatureMark::contingent(Feature::additive(
                    source(),
                    "score",
                    col("token_len") * lit(10_u32),
                )),
                // token_len already exists: a Feature adds a column, never overwrites one.
                FeatureMark::contingent(Feature::additive(
                    source(),
                    "token_len",
                    col("token_len") + lit(1_u32),
                )),
                // The first stage evidenced pos=noun, and the Model carries it: a mark
                // that says verb now contradicts the essence the doing established.
                FeatureMark::required(
                    Feature::additive(source(), "as_verb", col("term_id").gt(lit(0_i64))),
                    parse_featstruct("[pos='verb']").expect("featstruct"),
                ),
            ],
            |plan| plan.project(["token", "score"]),
        )?
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("{}", second.appearance().table().dataframe());
    println!();

    println!("-- history: every stage, oldest first --");
    for (index, stage) in second.history().iter().enumerate() {
        println!(
            "  {index}: {:<16} {} rows {:?}  admitted {:?}  refused {}",
            stage.model,
            stage.rows,
            stage.columns,
            stage.admission.admitted(),
            stage.admission.refused().len()
        );
    }
    println!();

    println!("-- nonappearance across every stage, as one DataFrame --");
    println!("{}", second.history_refusals_frame()?.dataframe());
    println!();
    println!("== done ==");
    Ok(())
}
