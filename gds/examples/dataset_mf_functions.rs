//! A Plan of two fit/predict rounds. Both graphs are explicit observations.
//! Run with cargo run -p gds --example dataset_mf_functions.
//! The associated HOL Light laws are in dataset_mf_functions.ml.

use gds::collections::dataset::{Plan, Rows, Table};

enum Token {}
enum Word {}
enum Class {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spellings = Table::new("readings")
        .text("id", ["t1", "t2", "t3", "t4"])
        .text("word", ["concept", "judgment", "judgment", "syllogism"])
        .build_base()?;
    let vocabulary = Table::new("vocabulary")
        .text("word", ["concept", "judgment", "syllogism"])
        .text("class", ["term", "assertion", "inference"])
        .build_base()?;
    let cases = Table::new("selection")
        .text("id", ["t3", "t1", "t2"])
        .build_base()?;

    let spelling = Plan::function::<Token, Word>("id", "word", &spellings)?;
    let classify = Plan::function::<Word, Class>("word", "class", &vocabulary)?;
    let plan = spelling.then(classify)?;
    let run = plan.run(&cases)?;

    for round in run.rounds() {
        let fitted = round.meta_frame().last_fit().expect("a planned fit");
        println!(
            "{} · fit {} keys · predict {} rows",
            fitted.model,
            fitted.rows,
            round.base().row_count()
        );
    }
    let output = run.base();
    let rows = Rows::of_base("prediction", "classes", &output);
    for ((id, word), class) in rows
        .text_pairs("id", "word")?
        .into_iter()
        .zip(rows.text("class")?)
    {
        println!("{id} → {word} → {class}");
    }
    Ok(())
}
