//! Language modules: fit them, inspect their Objects through GQL, run a tagger.
//! cargo run -p gds --example dataset_lf_language_gql
use gds::collections::dataframe::lit;
use gds::collections::dataset::{
    core::{frame::ConceptDriver, taxonomy::Taxonomy},
    corpus::{Corpus, LayerForm, ValueReading},
    dsl::functions::graph::{gql_col, matching, node, outgoing},
    language::{
        tagger::{LookupTagger, Tagger},
        tokenizer::{Tokenizer, WhitespaceTokenizer},
        CorpusSelection, Language, LanguageFrames, LanguageModule, ModuleKind, ModuleProvenance,
        Port,
    },
};
use gds::gql_return;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("1. Start from Corpus evidence, with a pinned part-of-speech layer.");
    let taxonomy = Taxonomy::from_edges(
        [("NN", "N"), ("N", "word"), ("VBZ", "V"), ("V", "word")]
            .map(|(a, b)| (a.to_string(), b.to_string())),
    )?;
    let form =
        LayerForm::new("pos", taxonomy.clone(), "word")?.with_reading(ValueReading::After('/'));
    let mut corpus = Corpus::from_texts(&["dog barks", "dog sleeps"])?;
    println!("{}", corpus.dataset().table().dataframe());
    let dictionary = LookupTagger::new(HashMap::from([
        ("dog".into(), "NN".into()),
        ("barks".into(), "VBZ".into()),
        ("sleeps".into(), "VBZ".into()),
    ]));
    corpus.annotate_tags(
        &WhitespaceTokenizer,
        &dictionary,
        &form.provenance("dictionary", "lookup")?,
    )?;

    println!("\n2. Fit two Language modules from those witnesses.");
    let selection = CorpusSelection::of(&corpus)?;
    let vocabulary = LanguageModule::vocabulary_from(
        "vocabulary",
        &corpus,
        selection.clone(),
        "fit-vocab",
        &WhitespaceTokenizer,
        1,
    )?;
    let tagger = LanguageModule::tagger_from_layer(
        "tagger",
        &corpus,
        &form,
        selection,
        "fit-tagger",
        "pos",
    )?;
    println!("Vocabulary counts token observations. The tagger fits each word's most frequent accepted tag.");
    println!("Their module records retain Corpus witnesses, derivation, ports and fingerprints.");
    let consumer = LanguageModule::opaque(
        "syntax-consumer",
        ModuleKind::Parser,
        "syntax-v1",
        ModuleProvenance::new(CorpusSelection::default(), "authored", "declared consumer"),
    )
    .requiring(Port::new("pos", "word").in_tagset(taxonomy));
    println!("A third module declares a pos requirement. Its opaque payload supplies no executable parser here.");
    let language = Language::from_modules(vec![consumer, tagger, vocabulary]);
    let component = LanguageFrames {
        modules: language.modules().to_vec(),
    };
    let frames = component.frames()?;
    println!(
        "\n3. Language's existing {} Object Frames expose a modules graph view.",
        frames.names().count()
    );
    println!(
        "Language owns modules; modules own Corpus witness references, ports and fitted entries."
    );
    println!("The references record the fitted base; their presence does not establish that the Corpus is still current.\n");
    println!("MATCH (m:LanguageModule)-[:FITTED_FROM]->(w:CorpusWitness) RETURN m.name, w.kind, w.key, w.value\n");
    let query = gql_return!(matching(node("m").with_label("LanguageModule"), [
        outgoing("r", node("w").with_label("CorpusWitness")).with_type("FITTED_FROM"),
    ]); m.name as module, w.kind as witness_kind, w.key as key, w.value as pin);
    println!(
        "{}",
        frames
            .query::<LanguageFrames>("modules", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("\nRead the declared ports. Logic will judge whether requirements are supplied.\n");
    let query = gql_return!(matching(node("m"), [outgoing("r", node("p").with_label("Port")).with_type("HAS_PORT")]);
        m.name as module, p.direction as direction, p.attribute as attribute, p.sort as sort);
    println!(
        "{}",
        frames
            .query::<LanguageFrames>("modules", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("\nRead vocabulary entries with at least two observations.\n");
    let query = gql_return!(matching(node("m"), [outgoing("r", node("v").with_label("VocabularyEntry")).with_type("COUNTS")])
        .where_expr(gql_col("v", "count").gt_eq(lit(2u64)));
        m.name as module, v.token as token, v.count as observations);
    let vocabulary_counts = frames.query::<LanguageFrames>("modules", query, None)?;
    println!("{}", vocabulary_counts.dataframe().dataframe());
    let observations = vocabulary_counts.node().property("observations")?;
    println!("Vocabulary observation counts in table order\n{observations}");
    println!("\nRead the fitted tagger's lexicon entries.\n");
    let query = gql_return!(matching(node("m"), [outgoing("r", node("e").with_label("LexiconEntry")).with_type("MAPS")]);
        m.name as module, e.word as word, e.tag as tag);
    println!(
        "{}",
        frames
            .query::<LanguageFrames>("modules", query, None)?
            .dataframe()
            .dataframe()
    );

    println!("\n4. Reconstruct the modules, checking their recorded fingerprints, and run the fitted tagger.");
    let restored = LanguageFrames::from_frames(&frames)?;
    let fitted = restored
        .modules
        .iter()
        .find(|m| m.id() == "tagger")
        .and_then(LanguageModule::tagger)
        .ok_or("the restored tagger has no fitted tagger payload")?;
    let tags = fitted.tag_tokens(&WhitespaceTokenizer.tokenize("dog sleeps"));
    println!(
        "dog sleeps -> {:?}",
        tags.iter().map(|t| (t.text(), t.tag())).collect::<Vec<_>>()
    );
    println!("The GQL queries inspected the fitted records; this last operation used the restored runtime payload.");
    println!("Taxonomies and Feature-judgment payloads remain in their existing Frames; this view does not expand them.");
    println!(
        "No Object Frames were modified, no files saved, and no frame/folder services changed."
    );
    Ok(())
}
