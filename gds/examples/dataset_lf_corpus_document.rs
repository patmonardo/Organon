//! A scripted document editor, tracing the schema boundaries of Node / Model / Corpus.
//!
//! Layer: Kernel. Target: conceptual validity and empirical adequacy.
//! Assertions check read-back; printed schema boundaries keep the flow explainable;
//! explicit snapshots preserve the distinction between edits and stage continuation.
//!
//! Run: cargo run -p gds --example dataset_lf_corpus_document
//! Files are kept in a fresh temporary directory printed by the example.
//!
//! Application metadata uses FormedFrame CRUD under a Model Form. Text and titles
//! remain ordinary strings: MeaningSchema currently has no unrestricted text kind.
//! Corpus::from_texts constructs Documents and immutable Source witnesses. Each edit
//! rebuilds a snapshot; this is an explicit example adapter, not a Corpus update API.
//! MetaFrame refuses feature-free stages. The example records this gap, then saves
//! object snapshots directly through the existing Component drivers and Parquet I/O.
//! These files are not FrameFolder stages. No Features or Language are authored.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use gds::collections::dataframe::pl::{DataFrame, DataType, NamedFrom, Series};
use gds::collections::dataframe::GDSDataFrame;
use gds::collections::dataset::base_frame::BaseFrame;
use gds::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameSchema};
use gds::collections::dataset::corpus::{Corpus, CorpusFrames};
use gds::collections::dataset::feature::featstruct::FeatValue;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::formed::{FormedFrame, Row};
use gds::collections::dataset::model::{
    MeaningSchema, ModelFrames, ModelId, ModelKind, ModelRecord, ModelSpec, ModelView,
};
use gds::collections::dataset::node::component::Node;
use gds::collections::dataset::plan::Plan;
use gds::collections::io::parquet;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone)]
struct DocumentDraft {
    key: i64,
    title: String,
    text: String,
}

fn metadata(key: i64, status: &str) -> Row {
    Row::from([
        ("document_key".into(), FeatValue::Number(key)),
        ("status".into(), FeatValue::text(status)),
    ])
}

fn save_snapshot(
    root: &Path,
    action: &str,
    drafts: &[DocumentDraft],
    editor: &FormedFrame,
) -> Result<()> {
    println!("\n== {action}: construct Documents, expose Node, save, reopen ==");
    // Corpus generates positional fileids. Stable editor keys are kept separately;
    // this example does not mistake doc/0 for an application-wide identity.
    let texts: Vec<&str> = drafts.iter().map(|d| d.text.as_str()).collect();
    let mut corpus = Corpus::from_texts(&texts)?;
    let mut statuses = Vec::new();
    for draft in drafts {
        let row = editor.read(&FeatValue::Number(draft.key))?;
        let FeatValue::Text(status) = &row["status"] else {
            return Err("status must be text".into());
        };
        statuses.push(status.clone());
    }
    // An explicit application adapter enriches Corpus's working appearance.
    // Corpus's own Document and Source tables remain responsible for witnesses.
    let mut df = corpus.dataset().table().dataframe().clone();
    df.with_column(
        Series::new(
            "document_key".into(),
            drafts.iter().map(|d| d.key).collect::<Vec<_>>(),
        )
        .into(),
    )?;
    df.with_column(
        Series::new(
            "title".into(),
            drafts.iter().map(|d| d.title.as_str()).collect::<Vec<_>>(),
        )
        .into(),
    )?;
    df.with_column(Series::new("status".into(), statuses).into())?;
    *corpus.dataset_mut().table_mut() = GDSDataFrame::new(df);

    // This shape is authored by the application, not derived from MeaningSchema.
    let shape = FrameSchema::open(
        "document_appearance",
        [
            ("fileid", DataType::String),
            ("text", DataType::String),
            ("title", DataType::String),
            ("document_key", DataType::Int64),
            ("status", DataType::String),
        ],
    );
    shape.check(corpus.dataset().table())?;
    println!("FrameSchema: physical columns checked explicitly by the app");
    println!("Node driver schema: {:?}", Node::schemas());

    let spec = ModelSpec {
        id: ModelId("document-editor".into()),
        kind: ModelKind::Custom("document".into()),
        input: ModelView::Graph,
        output: ModelView::Graph,
        description: Some("Document metadata Form; free text is held by Corpus".into()),
    };
    let attempt = MetaFrame::build(
        spec.clone(),
        None,
        vec![],
        Plan::from_dataset(corpus.dataset().clone()),
    );
    assert!(matches!(
        attempt,
        Err(gds::collections::dataset::meta_frame::MetaFrameError::MissingFeature)
    ));
    println!("Stage protocol gap: MetaFrame refuses a Model without Features (MissingFeature).");
    let base = BaseFrame::of(corpus.dataset().table().clone());
    let node = base.node();
    println!("Node appearance:\n{}", node.dataframe().dataframe());
    assert_eq!(node.row_count(), drafts.len());
    assert!(node.has_property("title"));
    assert_eq!(node.property("title")?.len(), drafts.len());
    let expected_fingerprint = node.dataframe().fingerprint();

    let dot = root.join(action);
    // Use existing Component drivers directly. These are plain object snapshots,
    // not FrameFolder stages; no history, resume, or transaction guarantee is claimed.
    let saved_model = ModelFrames {
        models: vec![ModelRecord {
            plan_id: None,
            spec,
            schema: Some(editor.form().clone()),
            features: vec![],
        }],
    };
    let restored_node: Node = round_trip(&dot, node)?;
    let model: ModelFrames = round_trip(&dot, &saved_model)?;
    let restored = round_trip(&dot, &CorpusFrames::new(corpus, vec![]))?.corpus;
    assert_eq!(
        restored_node.dataframe().fingerprint(),
        expected_fingerprint
    );
    assert_eq!(model.into_single()?.schema.as_ref(), Some(editor.form()));
    assert_eq!(restored_node.row_count(), drafts.len());
    assert_eq!(restored.document_count(), drafts.len());
    shape.check(restored_node.dataframe())?;
    assert_eq!(
        restored.dataset().table().fingerprint(),
        restored_node.dataframe().fingerprint()
    );
    for ((_, text), draft) in restored.document_texts()?.iter().zip(drafts) {
        assert_eq!(text, &draft.text);
    }
    println!(
        "Reopened Model Form, Node appearance, and Corpus witnesses: {}",
        dot.display()
    );
    Ok(())
}

// An example-only adapter makes the absent stage-free save API visible.
fn round_trip<D: ConceptDriver>(dot: &Path, value: &D) -> Result<D> {
    let directory = dot.join(D::COMPONENT);
    std::fs::create_dir_all(&directory)?;
    let frames = value.frames()?;
    let mut loaded = ConceptFrames::new();
    for (name, table) in frames.iter() {
        let path = directory.join(format!("{name}.parquet"));
        parquet::write_table(&path, table)?;
        loaded = loaded.with(name, parquet::read_table(&path)?);
    }
    D::check(&loaded)?;
    assert_eq!(frames.fingerprint(), loaded.fingerprint());
    println!(
        "  {}: {} object frames checked and read back",
        D::COMPONENT,
        loaded.names().count()
    );
    Ok(D::from_frames(&loaded)?)
}

fn main() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "dataset_lf_corpus_document-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    println!("Document editor snapshots: {}", root.display());
    let form = MeaningSchema::new()
        .number("document_key")
        .atoms("status", ["draft", "published"]);
    println!("MeaningSchema enters first: document_key is numeric; status is draft/published.");
    println!("It does not yet define a full Document schema or derive FrameSchema.");
    let mut editor = FormedFrame::define(form, Some("document_key"))?;
    let mut drafts = vec![
        DocumentDraft {
            key: 1,
            title: "Concurrency".into(),
            text: "Workers share the work.".into(),
        },
        DocumentDraft {
            key: 2,
            title: "Scratch note".into(),
            text: "A temporary document.".into(),
        },
    ];
    for draft in &drafts {
        editor.insert(metadata(draft.key, "draft"))?;
    }
    save_snapshot(&root, "create", &drafts, &editor)?;
    println!(
        "\nREAD document 1: {:?}; title={}",
        editor.read(&FeatValue::Number(1))?,
        drafts[0].title
    );

    // Same physical dtype, invalid meaning: FrameSchema accepts it, the Form refuses it.
    let invalid = GDSDataFrame::new(DataFrame::new_infer_height(vec![Series::new(
        "status".into(),
        ["archived"],
    )
    .into()])?);
    FrameSchema::closed("status", [("status", DataType::String)]).check(&invalid)?;
    let wrong_dtype = GDSDataFrame::new(DataFrame::new_infer_height(vec![Series::new(
        "status".into(),
        [7_i64],
    )
    .into()])?);
    let shape_refusal = FrameSchema::closed("status", [("status", DataType::String)])
        .check(&wrong_dtype)
        .expect_err("the physical schema must refuse an integer status");
    println!("FrameSchema refuses numeric status: {shape_refusal}");
    let before = editor.appearance()?.fingerprint();
    let refusal = editor
        .update(
            &FeatValue::Number(1),
            Row::from([("status".into(), FeatValue::text("archived"))]),
        )
        .expect_err("the Model Form must refuse archived");
    assert_eq!(editor.appearance()?.fingerprint(), before);
    println!("FrameSchema accepts string 'archived'; MeaningSchema refuses it: {refusal}");

    editor.update(
        &FeatValue::Number(1),
        Row::from([("status".into(), FeatValue::text("published"))]),
    )?;
    drafts[0].title = "Parallel work".into();
    drafts[0].text = "Workers share batches of graph work.".into();
    println!("UPDATE: edit title/text and publish; reconstruct Corpus with new Source content.");
    save_snapshot(&root, "update", &drafts, &editor)?;

    editor.delete(&FeatValue::Number(2))?;
    drafts.retain(|draft| draft.key != 2);
    assert!(editor.read(&FeatValue::Number(2)).is_err());
    save_snapshot(&root, "delete", &drafts, &editor)?;
    println!("\nObserved boundary: Model validates metadata, Corpus constructs witnesses, Node exposes columns.");
    println!(
        "Schema coordination and edit synchronization are explicit here, not a core CRUD protocol."
    );
    Ok(())
}
