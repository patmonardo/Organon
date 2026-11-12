//! Corpus and MetaFrame dancing together.
//!
//! A dataset is a folder. `Corpus::from_folder` reads its `.txt` files; each
//! document's identity is its `fileid` (its place, as in NLTK) and each Source's
//! identity is its content hash (the witness). The corpus is a small set of
//! DataFrames: sources, documents, annotations, and a working text Dataset keyed
//! by `fileid`.
//!
//! A corpus build request is a MetaFrame stage over that working Dataset: a
//! Feature measures each document and a Plan keeps some. `Corpus::revise` reads
//! the appearance back as a new Corpus, narrowed by key, so every frame follows.
//!
//! Run with:
//!   cargo run -p gds --example dataset_corpus_metaframe

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::feature::role::Provenance;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("== Corpus x MetaFrame ==");
    println!();

    // A dataset is a folder.
    let root = std::env::temp_dir().join("gds-example-corpus-folder");
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in [
        ("plato/republic.txt", "justice is the virtue of the soul"),
        ("plato/meno.txt", "virtue"),
        ("aristotle/ethics.txt", "virtue is a mean between two vices"),
        ("aristotle/copy.txt", "virtue"),
    ] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().expect("parent"))?;
        std::fs::write(file, text)?;
    }

    let mut corpus = Corpus::from_folder(&root)?;
    corpus.annotate_tokens(
        &WhitespaceTokenizer,
        &Provenance::new("Observation", "example", "v1", "automatic"),
    )?;
    std::fs::remove_dir_all(&root)?;

    println!("-- the corpus --");
    println!("documents:\n{}", corpus.documents().dataframe().dataframe());
    println!(
        "{} documents over {} sources (two files say only \"virtue\"); {} annotations",
        corpus.document_count(),
        corpus.source_count(),
        corpus.annotation_count()
    );
    println!();

    // The build request: a MetaFrame stage over the working Dataset.
    let spec = ModelSpec {
        id: ModelId("example.length".to_string()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Tokens,
        output: ModelView::Features,
        description: None,
    };
    let words = Feature::additive(
        PlanSource::Var("corpus".to_string()),
        "words",
        col("text").str().split(lit(" ")).list().len(),
    );
    // The decision to keep a document is itself a Feature.
    let longer = Feature::additive(
        PlanSource::Var("corpus".to_string()),
        "longer_than_one_word",
        col("words").gt(lit(1_u32)),
    );
    let plan = Plan::from_dataset(corpus.dataset().clone())
        .named("keep-longer-than-one-word")
        .select_where("longer_than_one_word")
        .project(["fileid", "text", "words"]);
    let marks = vec![
        FeatureMark::contingent(words),
        FeatureMark::contingent(longer),
    ];
    let expanded =
        MetaFrame::build(spec, None, marks, plan)?.materialize(&PlanEnv::new(), EvalMode::Fit)?;

    println!("-- the stage's appearance --");
    println!("{}", expanded.appearance().table().dataframe());
    println!();

    // The appearance, read back as a new Corpus.
    let revised = corpus.revise(expanded.appearance())?;
    println!("-- the revised corpus: every frame followed, by key --");
    println!(
        "documents:\n{}",
        revised.documents().dataframe().dataframe()
    );
    println!(
        "{} documents over {} sources; {} annotations (was {} / {} / {})",
        revised.document_count(),
        revised.source_count(),
        revised.annotation_count(),
        corpus.document_count(),
        corpus.source_count(),
        corpus.annotation_count()
    );
    println!(
        "working dataset columns: {:?}",
        revised.dataset().column_names()
    );
    println!();

    // A revision cannot widen the horizon or alter a witness.
    println!("-- what a revision refuses --");
    let forged = Dataset::new(gds::tbl_def!(
        (fileid: ["plato/forged.txt"]),
        (text: ["justice"]),
    )?);
    match corpus.revise(&forged) {
        Ok(_) => println!("unexpectedly accepted"),
        Err(error) => println!("{error}"),
    }
    println!();
    println!("== done ==");
    Ok(())
}
