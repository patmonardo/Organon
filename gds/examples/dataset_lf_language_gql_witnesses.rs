//! Follow a MetaFrame Feature into Language and back to its Corpus witnesses.
//! Layer: Kernel, in LogicFrame. Target: conceptual validity grounded in recorded evidence.
//! cargo run -p gds --example dataset_lf_language_gql_witnesses
//! Append -- --record to refresh the Doctrine exercise.

#[path = "support/doctrine_fixture.rs"]
mod doctrine_fixture;
use serde_json::json;

use gds::collections::dataframe::{
    col, lit,
    pl::{DataType, Scalar},
    when,
};
use gds::collections::dataset::{
    core::{folder::FrameFolder, frame::ConceptFrames},
    corpus::Corpus,
    dsl::functions::graph::{matching, node, outgoing},
    language::LanguageFrames,
    logic_frame::{LogicFrame, LogicFrameComponent},
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
};
use gds::{gql_return, meta_frame};

fn report(
    frames: &ConceptFrames,
    corpus: &Corpus,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let query = gql_return!(matching(node("m").with_label("LanguageModule"), [
        outgoing("j", node("judgment").with_label("FeatureJudgment")).with_type("HAS_JUDGMENT"),
        outgoing("v", node("value").with_label("JudgmentValue")).with_type("HAS_VALUE"),
        outgoing("w", node("witness").with_label("CorpusWitness")).with_type("HAS_WITNESS"),
    ]); m.name as module, judgment.model as model, judgment.feature as feature,
        judgment.stage_end as stage_end, judgment.data_type as dtype,
        value.document as document, value.value as decision, witness.value as source_hash);
    let result = frames.query::<LanguageFrames>("judgment_values", query, None)?;
    assert_eq!(result.row_count(), 3);
    let decisions = result.node().property("decision")?;
    let decisions = decisions.str()?.into_iter().collect::<Vec<_>>();
    assert!(decisions.contains(&Some("true")));
    assert!(decisions.contains(&Some("false")));
    assert!(decisions.contains(&None));
    println!("{}", result.dataframe().dataframe());
    let ids = result.node().property("document")?;
    let hashes = result.node().property("source_hash")?;
    let documents = corpus.document_texts()?;
    let mut rows = Vec::new();
    for (i, decision) in decisions.iter().enumerate() {
        let id = ids.str()?.get(i).ok_or("missing document")?;
        let (_, text) = documents
            .iter()
            .find(|(key, _)| key == id)
            .ok_or("missing text")?;
        rows.push(json!({
            "id": id, "text": text, "source": hashes.str()?.get(i),
            "decision": decision.map(str::parse::<bool>).transpose()?,
        }));
    }
    Ok(json!({"fingerprint": result.fingerprint(), "rows": rows}))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corpus = Corpus::from_texts(&["café", "judgment", "unassessed"])?;
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("document-length".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        },
        features: {
            "long" => when(col("text").eq(lit("unassessed")))
                .then(lit(Scalar::null(DataType::Boolean)))
                .otherwise(col("text").str().len_chars().gt(lit(7u32))),
        },
        plan: Plan::from_dataset(corpus.dataset().clone()).named("measure-documents"),
    }?;
    let mut frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let structure = frame.structure_from_feature("long")?;
    let module = structure
        .module("document-length")
        .ok_or("missing realized module")?;
    assert!(frame.admit_modules(vec![module])?.is_empty());

    println!("Language carries the realized Feature judgment, including the unassessed document.");
    println!("Follow the module to its judgment, each value, and its recorded Corpus witness.");
    let live = report(
        &frame.component_frames(LogicFrameComponent::Language)?,
        frame.corpus(),
    )?;

    let path = std::env::temp_dir().join(format!("organon-language-gql-{}", uuid::Uuid::new_v4()));
    let stage = FrameFolder::open(&path)?.write_logic_frame(&frame)?;
    let folder = FrameFolder::open(&path)?;
    folder.verify()?;
    println!("Read the Language Component again from the verified stage.");
    let saved = report(
        &folder.concept_frames::<LanguageFrames>("lf", stage)?,
        &folder.read_corpus(stage)?,
    )?;
    assert_eq!(live, saved);
    println!(
        "Live and saved query results agree. Saved stage at {}",
        path.display()
    );
    doctrine_fixture::record(saved)
}
