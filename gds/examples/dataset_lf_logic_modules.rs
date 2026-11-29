//! Language modules and the Logic that relates them.
//!
//! A tagger is *fitted from a tag layer* of a Corpus: its base is the Documents it learned from (place
//! and witness) and the layer's guideline; it provides the attribute `pos` at the sort the layer
//! licenses, in the layer's tagset. A parser (opaque to us) requires `pos` at `N`. The Logic admits a
//! module only if what it requires is provided, in a type it accepts, by an admitted module; refuses
//! with the ground otherwise; and notices when the Corpus has moved on from a module's base.
//!
//! Run with:
//!   cargo run -p gds --example dataset_lf_logic_modules

use std::collections::HashMap;

use gds::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
use gds::collections::dataset::language::module::{ModuleProvenance, Port};
use gds::collections::dataset::language::tagger::LookupTagger;
use gds::collections::dataset::core::taxonomy::Taxonomy;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;
use gds::collections::dataset::language::{CorpusSelection, LanguageModule, ModuleKind};
use gds::collections::dataset::logic::Logic;

fn s(text: &str) -> String {
    text.to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tagset = Taxonomy::from_edges(
        [
            ("N", "word"),
            ("V", "word"),
            ("DET", "word"),
            ("NN", "N"),
            ("VBZ", "V"),
            ("DT", "DET"),
        ]
        .map(|(a, b)| (s(a), s(b))),
    )?;
    let form =
        LayerForm::new("pos", tagset.clone(), "word")?.with_reading(ValueReading::After('/'));

    let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"])?;
    let dictionary = LookupTagger::new(HashMap::from([
        (s("the"), s("DT")),
        (s("a"), s("DT")),
        (s("dog"), s("NN")),
        (s("cat"), s("NN")),
        (s("barks"), s("VBZ")),
        (s("purrs"), s("VBZ")),
    ]));
    corpus.annotate_tags(
        &WhitespaceTokenizer,
        &dictionary,
        &form.provenance("lookup", "dictionary")?,
    )?;

    // A tagger fitted from the layer, and a parser that needs nouns.
    let selection = CorpusSelection::of(&corpus)?;
    let tagger = LanguageModule::tagger_from_layer(
        "tagger",
        &corpus,
        &form,
        selection.clone(),
        "fit-unigram",
        "pos",
    )?;
    println!("tagger  fingerprint {}", &tagger.fingerprint()[..16]);
    println!(
        "        base: {} documents, layer pinned at {}",
        tagger.provenance().selection.documents().len(),
        form.guideline_version()?
    );
    println!("        provides pos at `{}`\n", tagger.provides()[0].sort);

    let parser = |requires: &str| {
        LanguageModule::opaque(
            "parser",
            ModuleKind::Parser,
            "parser-v1",
            ModuleProvenance::new(CorpusSelection::default(), "authored", "by hand"),
        )
        .requiring(Port::new("pos", requires).in_tagset(tagset.clone()))
    };

    println!("== the parser requires `pos` at `N`: but the tagger promises any `word` ==");
    let admission = Logic::admit_all(vec![tagger.clone(), parser("N")], Some(&corpus))?;
    println!(
        "admitted: {:?}",
        admission
            .logic
            .modules()
            .iter()
            .map(|m| m.id())
            .collect::<Vec<_>>()
    );
    for refusal in &admission.refused {
        println!("{refusal}");
    }

    println!("\n== the parser requires only `word`: well typed ==");
    let admission = Logic::admit_all(vec![parser("word"), tagger.clone()], Some(&corpus))?;
    println!(
        "admitted, in dependency order (written parser first): {:?}",
        admission
            .logic
            .modules()
            .iter()
            .map(|m| m.id())
            .collect::<Vec<_>>()
    );
    println!("edges: {:?}", admission.logic.dag().edges());
    println!("Logic fingerprint {}", &admission.logic.fingerprint()[..16]);

    println!("\n== the Corpus moves on: a document is edited ==");
    let edited = Corpus::from_texts(&["the dog barks", "a cat purrs LOUDLY"])?;
    let drift = tagger.drift(&edited)?;
    println!("drift: {drift}");
    let admission = Logic::admit_all(vec![tagger, parser("word")], Some(&edited))?;
    let refusals = admission.refusals_frame()?;
    println!("{}", refusals.dataframe().dataframe());
    Ok(())
}
