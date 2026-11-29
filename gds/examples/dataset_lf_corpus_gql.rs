//! Corpus witnesses, annotation provenance and Layer Forms in GQL.
//! Layer: Kernel, serving LogicFrame. Target: conceptual validity grounded in Corpus evidence.
//! cargo run -p gds --example dataset_lf_corpus_gql
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::gql_ir::AstNode,
    core::{folder::FrameFolder, taxonomy::Taxonomy},
    corpus::{Corpus, CorpusFrames, LayerForm, ValueReading},
    dsl::functions::graph::{gql_col, matching, node, outgoing},
    feature::Feature,
    language::{tagger::LookupTagger, tokenizer::WhitespaceTokenizer},
    logic_frame::{LogicFrame, LogicFrameComponent},
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
    BaseFrame,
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
        "The guideline pin records the layer, its tagset and licensed sort: {}",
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

    println!("4. Pass the evidence through MetaFrame into LogicFrame.");
    let meta = MetaFrame::build(
        ModelSpec {
            id: ModelId("model:corpus-gql".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![JudgmentInput::contingent(Feature::additive("chars", col("text").str().len_chars()))],
        Plan::from_dataset(corpus.dataset().clone()),
    )?.with_schema(model_form);
    let frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?
        .with_layer_form(layer);
    let frames = frame.component_frames(LogicFrameComponent::Corpus)?;
    for (name, base) in frames.bases() {
        println!("  {name}: {} row(s), held in a BaseFrame", base.row_count());
    }
    assert!(frame.corpus().dataset().column_names().iter().any(|name| name == "chars"));

    println!("\n5. Query the live Corpus through Oculus GQL.");
    let live = inspect(|view, query| {
        Ok(frame.query_component(LogicFrameComponent::Corpus, view, query, None)?)
    })?;
    println!("\n6. Reopen the stage and ask the same questions.");
    let path = std::env::temp_dir().join(format!("organon-corpus-gql-{}", uuid::Uuid::new_v4()));
    let slot = FrameFolder::open(&path)?.write_logic_frame(&frame)?;
    let reopened = FrameFolder::open(&path)?;
    reopened.verify()?;
    let saved = inspect(|view, query| {
        Ok(reopened.query_concept::<CorpusFrames>("lf", slot, view, query, None)?)
    })?;
    assert_eq!(live, saved);
    println!("All five query results match after reopening. Saved stage: {}", path.display());
    Ok(())
}

fn inspect(
    query_corpus: impl Fn(&str, AstNode) -> Result<BaseFrame, Box<dyn std::error::Error>>,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut results = Vec::new();
    println!("MATCH (d:Document)-[:GROUNDED_IN]->(s:Source) RETURN d.fileid, s.hash, s.len\n");
    let query = gql_return!(matching(node("d").with_label("Document"), [
        outgoing("r", node("s").with_label("Source")).with_type("GROUNDED_IN"),
    ]); d.fileid as document, s.hash as source_hash, s.len as source_bytes);
    let result = query_corpus("provenance", query)?;
    println!("{}", result.dataframe().dataframe());
    results.push(result.fingerprint());

    println!("\nMATCH (d:Document)-[:HAS_ANNOTATION]->(a:Annotation)");
    println!("WHERE a.value = 'dog/NN' RETURN d.fileid, a.value, a.annotator, a.span_start, a.span_end\n");
    let query = gql_return!(matching(node("d").with_label("Document"), [
        outgoing("r", node("a").with_label("Annotation")).with_type("HAS_ANNOTATION"),
    ]).where_expr(gql_col("a", "value").eq(lit("dog/NN")));
        d.fileid as document, a.value as value, a.annotator as annotator,
        a.span_start as start, a.span_end as end, a.span_unit as unit);
    let spans = query_corpus("provenance", query)?;
    results.push(spans.fingerprint());
    println!("{}", spans.dataframe().dataframe());
    let start = spans.node().property("start")?;
    let end = spans.node().property("end")?;
    println!("Annotation span offsets in table order\n{start}\n{end}");

    println!("\nRead each dog annotation's layer and compare its recorded guideline with the current Form.\n");
    let query = gql_return!(matching(node("a").with_label("Annotation"), [
        outgoing("r", node("l").with_label("Layer")).with_type("IN_LAYER"),
    ]).where_expr(gql_col("a", "value").eq(lit("dog/NN")));
        value = gql_col("a", "value"), annotator = gql_col("a", "annotator"),
        layer = gql_col("l", "name"), licensed = gql_col("l", "licensed"),
        same_guideline = gql_col("a", "guideline_version").eq(gql_col("l", "guideline_version")));
    let result = query_corpus("provenance", query)?;
    println!("{}", result.dataframe().dataframe());
    results.push(result.fingerprint());
    println!("IN_LAYER records membership; a matching pin does not by itself validate an annotation's value.");

    println!("\nFollow an annotation into the current layer's tagset.");
    let query = gql_return!(matching(node("a").with_label("Annotation"), [
        outgoing("r", node("s").with_label("Sort")).with_type("READS_AS"),
        outgoing("p", node("parent").with_label("Sort")).with_type("SUBTYPE_OF"),
    ]).where_expr(gql_col("a", "value").eq(lit("dog/NN")));
        a.document as document, a.annotator as annotator, a.value as annotation,
        s.name as read_sort, parent.name as direct_supersort);
    let result = query_corpus("layer_form", query)?;
    results.push(result.fingerprint());
    assert_eq!(result.row_count(), 4);
    assert!(result
        .node()
        .property("direct_supersort")?
        .str()?
        .into_iter()
        .all(|sort| sort == Some("N")));
    println!("{}", result.dataframe().dataframe());
    let query = gql_return!(matching(node("layer").with_label("Layer"), [
        outgoing("r", node("sort").with_label("Sort")).with_type("LICENSES_SORT"),
    ]); layer.name as layer, sort.name as licensed_sort);
    let result = query_corpus("layer_form", query)?;
    results.push(result.fingerprint());
    println!(
        "Declared licensing sort:\n{}",
        result.dataframe().dataframe()
    );
    assert_eq!(
        result.node().property("licensed_sort")?.str()?.get(0),
        Some("word")
    );
    println!("READS_AS uses the current Layer Form's reading. Corpus valuation checks licensing and reports guideline currency separately.");
    Ok(results)
}
