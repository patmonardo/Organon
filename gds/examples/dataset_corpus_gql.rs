//! Corpus's existing Objects, their witnesses and annotation provenance in GQL.
//! cargo run -p gds --example dataset_corpus_gql
use gds::collections::dataframe::lit;
use gds::collections::dataset::{
    core::{frame::ConceptDriver, taxonomy::Taxonomy},
    corpus::{Corpus, CorpusFrames, LayerForm, ValueReading},
    dsl::functions::graph::{gql_col, matching, node, outgoing},
    language::{tagger::LookupTagger, tokenizer::WhitespaceTokenizer},
    model::MeaningSchema,
};
use gds::gql_return;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("1. Corpus holds Sources, Document occurrences and Annotations.");
    println!(
        "A Source identifies content by hash. A Document identifies its occurrence by fileid."
    );
    println!("Two Documents below have identical text: two occurrences, one shared Source.\n");
    let mut corpus = Corpus::from_texts(&["dog barks", "dog barks", "cat sleeps"])?;
    println!("{}", corpus.dataset().table().dataframe());
    println!(
        "{} Documents, {} Sources",
        corpus.document_count(),
        corpus.source_count()
    );

    println!("\n2. Give the annotation layer a Form, derived from the Model's MeaningSchema.");
    let taxonomy = Taxonomy::from_edges(
        [("NN", "N"), ("N", "word"), ("VBZ", "V"), ("V", "word")]
            .map(|(a, b)| (a.to_string(), b.to_string())),
    )?;
    let model_form = MeaningSchema::new()
        .with_taxonomy(taxonomy)
        .sort("pos", "word");
    let layer = LayerForm::from_form(&model_form, "pos")?.with_reading(ValueReading::After('/'));
    println!("pos licenses word and its subsorts; dog/NN is read after '/'.");
    println!(
        "The guideline pin identifies this exact layer Form: {}",
        layer.guideline_version()?
    );

    println!("\n3. Annotate under two named provenance records.");
    let dictionary = LookupTagger::new(HashMap::from([
        ("dog".into(), "NN".into()),
        ("cat".into(), "NN".into()),
        ("barks".into(), "VBZ".into()),
        ("sleeps".into(), "VBZ".into()),
    ]));
    for annotator in ["dictionary-A", "dictionary-B"] {
        corpus.annotate_tags(
            &WhitespaceTokenizer,
            &dictionary,
            &layer.provenance(annotator, "lookup")?,
        )?;
    }
    println!(
        "{} annotation records. Both annotators used the same dictionary here.",
        corpus.annotation_count()
    );
    println!("Equal values from distinct annotators remain distinct Annotation Objects.");
    println!("Each carries document, span, value, layer, annotator, guideline and derivation.\n");

    println!("4. Ask Corpus's adapter for its existing six Object Frames.");
    let component = CorpusFrames::new(corpus, vec![layer]);
    let frames = component.frames()?;
    for (name, base) in frames.bases() {
        println!("  {name}: {} row(s), held in a BaseFrame", base.row_count());
    }
    println!(
        "The provenance view connects Corpus, Source, Document, Annotation and Layer Objects."
    );
    println!(
        "Working text, extra Feature columns and tagset edges remain in their original Frames.\n"
    );

    println!("MATCH (d:Document)-[:GROUNDED_IN]->(s:Source) RETURN d.fileid, s.hash, s.len\n");
    let query = gql_return!(matching(node("d").with_label("Document"), [
        outgoing("r", node("s").with_label("Source")).with_type("GROUNDED_IN"),
    ]); d.fileid as document, s.hash as source_hash, s.len as source_bytes);
    println!(
        "{}",
        frames
            .query::<CorpusFrames>("provenance", query, None)?
            .dataframe()
            .dataframe()
    );

    println!("\nMATCH (d:Document)-[:HAS_ANNOTATION]->(a:Annotation)");
    println!("WHERE a.value = 'dog/NN' RETURN d.fileid, a.value, a.annotator, a.span_start, a.span_end\n");
    let query = gql_return!(matching(node("d").with_label("Document"), [
        outgoing("r", node("a").with_label("Annotation")).with_type("HAS_ANNOTATION"),
    ]).where_expr(gql_col("a", "value").eq(lit("dog/NN")));
        d.fileid as document, a.value as value, a.annotator as annotator,
        a.span_start as start, a.span_end as end, a.span_unit as unit);
    println!(
        "{}",
        frames
            .query::<CorpusFrames>("provenance", query, None)?
            .dataframe()
            .dataframe()
    );

    println!("\nRead each dog annotation's layer and compare its recorded guideline with the current Form.\n");
    let query = gql_return!(matching(node("a").with_label("Annotation"), [
        outgoing("r", node("l").with_label("Layer")).with_type("IN_LAYER"),
    ]).where_expr(gql_col("a", "value").eq(lit("dog/NN")));
        value = gql_col("a", "value"), annotator = gql_col("a", "annotator"),
        layer = gql_col("l", "name"), licensed = gql_col("l", "licensed"),
        same_guideline = gql_col("a", "guideline_version").eq(gql_col("l", "guideline_version")));
    println!(
        "{}",
        frames
            .query::<CorpusFrames>("provenance", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("IN_LAYER records membership; a matching pin does not by itself validate an annotation's value.");

    println!("\n5. Reconstruct Corpus and its layer Forms from those same Frames.");
    let restored = CorpusFrames::from_frames(&frames)?;
    println!(
        "Restored: {} Documents, {} Sources, {} Annotations, {} declared layer Form(s).",
        restored.corpus.document_count(),
        restored.corpus.source_count(),
        restored.corpus.annotation_count(),
        restored.layers.len()
    );
    let valuation = restored.corpus.layer_valuation(&restored.layers[0])?;
    println!(
        "Existing layer valuation reports stale guidelines: {:?}",
        valuation.stale_guidelines()
    );
    println!("Corpus still owns the judgments. GQL provides a view of its existing records.");
    println!("The query projection builds in-memory tables; it does not modify the Object Frames.");
    println!("core/frame and core/folder continue to provide their existing services.");
    println!("No folder was opened and no files were saved by this walkthrough.");
    Ok(())
}
