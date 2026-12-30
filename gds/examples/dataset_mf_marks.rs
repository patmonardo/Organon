//! A mark used as a ground for a further judgment.
//! Run with cargo run -p gds --example dataset_mf_marks
use gds::collections::dataset::{
    core::taxonomy::Taxonomy, format_featstruct, MeaningSchema, Model, Plan, Rows, SetOperation,
    Table,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sorts = Taxonomy::from_edges(
        [
            ("moo", "sound"),
            ("speech", "sound"),
            ("cow", "speaker"),
            ("human", "speaker"),
        ]
        .map(|(specific, general)| (specific.into(), general.into())),
    )?;
    let form = MeaningSchema::new()
        .with_taxonomy(sorts)
        .sort("sound", "sound")
        .sort("speaker", "speaker");
    let moos = Model::of_sort("moos", form.clone(), "sound", "moo")?;
    let cow = Model::of_sort("is_cow", form.clone(), "speaker", "cow")?;
    let cases = Table::new("voices")
        .text("speaker", ["cow", "human", "human"])
        .text("sound", ["moo", "moo", "speech"])
        .build_base()?;

    // The second predicate deliberately uses sound alone to judge the speaker.
    // Its claim can be checked independently of the expression that computes it.
    let sound = moos.as_feature("moos")?;
    let guess = sound
        .derive_under(&form, "cow_by_sound", |heard| heard)?
        .with_row_mark(cow.essence.clone().ok_or("missing cow mark")?)
        .as_model("recognition", Plan::from_var("voices"))?;
    for name in ["moos", "cow_by_sound"] {
        let mark = guess.discriminate(name)?;
        println!("{name:<16}{}", format_featstruct(mark.mark()));
    }
    let stage = guess.process(&cases)?;
    let heard = stage.judgment_warrant("moos")?;
    let sounds = heard.judgment.evaluation.as_ref().map_err(String::as_str)?;
    assert!(sounds.disagreements.is_empty());
    assert_eq!((sounds.true_rows, sounds.false_rows), (2, 1));
    let warrant = stage.judgment_warrant("cow_by_sound")?;
    let evidence = warrant
        .judgment
        .evaluation
        .as_ref()
        .map_err(String::as_str)?;
    assert_eq!(evidence.disagreements.len(), 1);
    let error = &evidence.disagreements[0];
    assert_eq!(error.row, 1);
    println!("{}", error.ground);

    // Ask for the extension of the difference on the same cases.
    let difference = moos
        .combine(SetOperation::Difference, &cow, "moos_without_being_a_cow")?
        .as_model("difference", Plan::from_var("voices"))?;
    let output = difference.predict(&cases)?;
    let answers = Rows::of_base("example", "voices", &output).bool("moos_without_being_a_cow")?;
    assert_eq!(answers, [false, true, false]);
    println!("Moos minus cows {answers:?}");
    Ok(())
}
