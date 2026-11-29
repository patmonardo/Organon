//! An annotation layer under a Form: the Corpus as the Valuation of a Model.
//!
//! A tag layer's Form is its tagset (a `Taxonomy`) and the sort it licenses. Reading the layer
//! under that Form accepts what the tagset has, refuses the rest *with its ground*, counts at
//! every level of the hierarchy, and says when annotations were made under another version of
//! the tagset (the Form's fingerprint is the guideline).
//!
//! Run with:
//!   cargo run -p gds --example dataset_lf_corpus_layer_form

use std::collections::HashMap;

use gds::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
use gds::collections::dataset::feature::role::Provenance;
use gds::collections::dataset::language::tagger::LookupTagger;
use gds::collections::dataset::core::taxonomy::Taxonomy;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;

fn s(text: &str) -> String {
    text.to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The tagset, as a hierarchy: NN and NNS are nouns, VB and VBZ verbs, DT a determiner.
    let tagset = Taxonomy::from_edges(
        [
            ("N", "word"),
            ("V", "word"),
            ("DET", "word"),
            ("NN", "N"),
            ("NNS", "N"),
            ("VB", "V"),
            ("VBZ", "V"),
            ("DT", "DET"),
        ]
        .map(|(a, b)| (s(a), s(b))),
    )?;
    let form = LayerForm::new("pos", tagset, "word")?.with_reading(ValueReading::After('/'));
    println!(
        "the layer's guideline (the Form's fingerprint): {}\n",
        form.guideline_version()?
    );

    // A Corpus, tagged by a dictionary tagger that does not know every word.
    let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs", "the dogs bark"])?;
    let tagger = LookupTagger::new(HashMap::from([
        (s("the"), s("DT")),
        (s("a"), s("DT")),
        (s("dog"), s("NN")),
        (s("cat"), s("NN")),
        (s("dogs"), s("NNS")),
        (s("barks"), s("VBZ")),
        (s("bark"), s("VB")),
    ]));
    corpus.annotate_tags(
        &WhitespaceTokenizer,
        &tagger,
        &form.provenance("lookup", "dictionary")?,
    )?;

    let valuation = corpus.layer_valuation(&form)?;
    println!(
        "{} annotations accepted, {} refused:\n{}\n",
        valuation.accepted().row_count(),
        valuation.refused().row_count(),
        valuation.refused().dataframe().dataframe()
    );
    println!("counts by tag:\n{}\n", valuation.counts()?.dataframe().dataframe());
    println!(
        "rolled up the hierarchy (each annotation counts once at every level above it):\n{}\n",
        valuation.rolled_up()?.dataframe().dataframe()
    );
    println!(
        "what the data supports at every level: {:?}\n",
        valuation.reflection()
    );

    // A second annotator who never pinned a guideline: stale to this Form.
    corpus.annotate_tags(
        &WhitespaceTokenizer,
        &LookupTagger::new(HashMap::new()).with_default("NN"),
        &Provenance::new("pos", "bob", "tagset-v0", "manual"),
    )?;
    let valuation = corpus.layer_valuation(&form)?;
    println!(
        "guidelines this Form cannot vouch for: {:?}",
        valuation.stale_guidelines()
    );
    Ok(())
}
