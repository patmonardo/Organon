//! Relational Games: the MetaFrame is the MetaFrame *of a DataFrame*, so it carries the
//! DataFrame's relations with it. Here are the traditional ones (join, group, order, distinct)
//! played over the annotated Corpus, and the one place they are not enough: a relational join
//! compares values for equality, and a tag is a sort in a hierarchy.
//!
//! Run with:
//!   cargo run -p gds --example dataset_lf_corpus_relational_games

use std::collections::HashMap;

use gds::collections::dataframe::{col, JoinType, PolarsSortMultipleOptions};
use gds::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
use gds::collections::dataset::language::tagger::LookupTagger;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::tbl_def;

fn s(text: &str) -> String {
    text.to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The Model's Form, then the Corpus annotated under it.
    let mut builder = FormBuilder::new();
    builder.root_sort("word")?;
    for (sort, under) in [
        ("N", "word"),
        ("V", "word"),
        ("DET", "word"),
        ("NN", "N"),
        ("VBZ", "V"),
        ("DT", "DET"),
    ] {
        builder.sort_under(sort, under)?;
    }
    builder.license_sort("pos", "word")?;
    let form = LayerForm::from_form(&builder.build()?, "pos")?.with_reading(ValueReading::After('/'));

    let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs", "the cat sees a dog"])?;
    let dictionary = LookupTagger::new(HashMap::from([
        (s("the"), s("DT")),
        (s("a"), s("DT")),
        (s("dog"), s("NN")),
        (s("cat"), s("NN")),
        (s("barks"), s("VBZ")),
        (s("purrs"), s("VBZ")),
        (s("sees"), s("VBZ")),
    ]));
    corpus.annotate_tags(&WhitespaceTokenizer, &dictionary, &form.provenance("lookup", "dictionary")?)?;
    let layer = corpus.layer_valuation(&form)?;
    let tags = layer.accepted().dataframe();
    println!("== the layer, as a relation ==\n{}", tags.dataframe());

    println!("== game 1: group and order ==");
    println!("{}", layer.counts()?.dataframe().dataframe());
    let busiest = tags
        .group_by_len(&["document"], Some("tokens"))?
        .sort(&["tokens"], PolarsSortMultipleOptions::default().with_order_descending(true))?;
    println!("tokens per document, busiest first:\n{}", busiest.dataframe());

    println!("== game 2: distinct ==");
    let sorts_per_document = tags.unique(Some(&["document", "value"]), Default::default())?;
    println!(
        "{} (document, sort) pairs among {} annotations",
        sorts_per_document.height(),
        tags.height()
    );

    println!("== game 3: a join on equality ==");
    // A lexical-class table keyed by sort: the open classes and the closed ones.
    let classes = tbl_def!(
        (sort: ["N", "V", "DET"]),
        (class: ["open", "open", "closed"]),
    )?;
    let by_equality = tags.join(&classes, &["value"], &["sort"], JoinType::Inner.into(), None)?;
    println!(
        "{} of {} annotations found their class by equality: NN, VBZ and DT are sorts *below* N, V, DET,\nso a relational join on equality loses them.",
        by_equality.height(),
        tags.height()
    );

    println!("== game 4: the same join, through the hierarchy ==");
    let rolled = layer.rolled_up()?; // (ancestor, n): every annotation counted at each level above it
    let by_subsumption = rolled
        .dataframe()
        .join(&classes, &["ancestor"], &["sort"], JoinType::Inner.into(), None)?
        .group_by(&["class"], &[col("n").sum()])?
        .sort(&["class"], PolarsSortMultipleOptions::default())?;
    println!("annotations per class, counted at the sort and every sort above it:\n{}", by_subsumption.dataframe());
    Ok(())
}
