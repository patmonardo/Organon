//! Two grounds for one determination in “Rose picked a rose.”
//! Run with cargo run --locked -p gds --example dataset_mf_marks
use gds::collections::dataset::{
    core::taxonomy::Taxonomy, format_featstruct, FeatureFrames, MeaningSchema, Model, Plan, Rows,
    SetOperation, Table,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The reader supplies a grammatical analysis. Each row is one occurrence.
    let words = ["Rose", "picked", "a", "rose"];
    let tags = ["ProperNoun", "Verb", "Determiner", "CommonNoun"];
    let tokens = Table::new("tokens")
        .text("word", words)
        .text("tag", tags)
        .build_base()?;

    // Model gives the terms their relations. Both kinds of noun fall under Noun.
    let sorts = Taxonomy::from_edges(
        [
            ("ProperNoun", "Noun"),
            ("CommonNoun", "Noun"),
            ("Noun", "Word"),
            ("Verb", "Word"),
            ("Determiner", "Word"),
        ]
        .map(|(specific, general)| (specific.into(), general.into())),
    )?;
    let form = MeaningSchema::new()
        .with_taxonomy(sorts)
        .sort("tag", "Word");
    let proper = Model::of_sort("is_proper", form.clone(), "tag", "ProperNoun")?;
    let common = Model::of_sort("is_common", form.clone(), "tag", "CommonNoun")?;
    let noun = Model::of_sort("is_noun", form.clone(), "tag", "Noun")?;

    // Feature · Concept as such. What can this operation determine?
    let predicate = proper.as_feature("is_proper")?;
    assert_eq!(predicate.feature.read_columns(), ["tag"]);
    assert_eq!(predicate.feature.added_columns(), ["is_proper"]);

    // Feature · Judgment. What does a positive result say about this occurrence?
    let mark = predicate.discriminate(&form)?;
    println!("is_proper   {}", format_featstruct(mark.mark()));

    // Feature · Syllogism. A judgment can supply a further determination.
    // The union computes an answer. Its mark lets the Form check that answer.
    let either = proper
        .combine(SetOperation::Union, &common, "is_noun")?
        .with_row_mark(noun.essence.clone().ok_or("missing noun mark")?);

    // Plan keeps the two grounds separate. A premise that does not hold
    // leaves its conclusion open, even when the other premise establishes it.
    let plan = Plan::from_var("tokens")
        .infer_subsort("is_proper", "Noun", "via_proper")
        .infer_subsort("is_common", "Noun", "via_common");
    let frame = either.as_model("grammar", plan)?;
    let stage = frame.process(&tokens)?;
    for name in ["is_proper", "is_common", "is_noun"] {
        let warrant = stage.judgment_warrant(name)?;
        let evidence = warrant
            .judgment
            .evaluation
            .as_ref()
            .map_err(String::as_str)?;
        assert!(evidence.disagreements.is_empty());
    }
    let features = FeatureFrames::from_materialization(&stage);
    let mut providers: Vec<_> = features.dependencies.above(&"is_noun".to_owned()).collect();
    providers.sort();
    assert_eq!(providers, ["is_common", "is_proper"]);
    assert_eq!(stage.history().last().unwrap().inferences.len(), 2);

    let output = stage.base();
    let rows = Rows::of_base("example", "tokens", &output);
    let nouns = rows.bool("is_noun")?;
    let via_proper = rows.opt_bool("via_proper")?;
    let via_common = rows.opt_bool("via_common")?;
    assert_eq!(nouns, [true, false, false, true]);
    assert_eq!(via_proper, [Some(true), None, None, None]);
    assert_eq!(via_common, [None, None, None, Some(true)]);

    println!(
        "is_noun     {}",
        format_featstruct(frame.discriminate("is_noun")?.mark())
    );
    println!("\nWord     Tag          is_noun   via_proper   via_common");
    let show = |value| match value {
        Some(true) => "true",
        Some(false) => "false",
        None => "—",
    };
    for i in 0..words.len() {
        println!(
            "{:<8} {:<12} {:<9} {:<12} {}",
            words[i],
            tags[i],
            nouns[i],
            show(via_proper[i]),
            show(via_common[i])
        );
    }
    println!("— means this premise supplies no conclusion.");

    // Can the inference be reversed? The common noun witnesses the difference.
    let converse = noun
        .combine(SetOperation::Difference, &proper, "noun_not_proper")?
        .as_model("converse", Plan::from_var("tokens"))?;
    let counterexamples = converse.predict(&tokens)?;
    let mask = Rows::of_base("example", "tokens", &counterexamples).bool("noun_not_proper")?;
    assert_eq!(mask, [false, false, false, true]);
    println!("Noun minus ProperNoun  {mask:?}");
    Ok(())
}
