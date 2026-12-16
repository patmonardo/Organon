//! Corpus curation, end to end: a folder Corpus served by a Model, persisted, resumed, and curated.
//!
//! The Corpus is the evidence (Sources, Documents, Annotations); the Model is what serves it.
//! This runs the whole chain the Dataset now has:
//!
//! 1. a folder of `.txt` files becomes a `Corpus` (Documents keyed by place, Sources by hash);
//! 2. a tag layer is annotated under a `LayerForm` (a tagset hierarchy): what the tagset does
//!    not have is *refused with its ground*, not dropped;
//! 3. a MetaFrame stage computes Features over the Documents (written backwards: a Feature
//!    that reads another's column still runs after it), and the stage is written to `.frame/`
//!    with the Corpus and the layer's Form in `lf/corpus`;
//! 4. everything in memory is dropped; a new process resumes from the folder and finds the
//!    Corpus, the Form and the refusals as they were;
//! 5. the curator decides: the refused tag becomes a sort. The proposal is judged first
//!    (`Compatibility`), the new Form is a new guideline version, the old annotations are stale
//!    *by version only*, and the next stage is written under it.
//!
//! Run with:
//!   cargo run -p gds --example dataset_lf_corpus_curation
//! Append -- --record to refresh the Doctrine exercise.

#[path = "support/doctrine_fixture.rs"]
mod doctrine_fixture;
use serde_json::json;

use std::collections::HashMap;

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::folder::FrameFolder;
use gds::collections::dataset::core::taxonomy::Taxonomy;
use gds::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
use gds::collections::dataset::language::tagger::LookupTagger;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;

fn s(text: &str) -> String {
    text.to_string()
}

fn spec(id: &str) -> ModelSpec {
    ModelSpec {
        id: ModelId(id.to_string()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    }
}

fn adds(name: &str, expr: gds::collections::dataframe::GDSExpr) -> JudgmentInput {
    JudgmentInput::contingent(Feature::additive(name, expr))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = std::env::temp_dir().join(format!(
        "gds-example-corpus-curation-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir(&dot)?;
    std::fs::create_dir_all(dot.join("corpus/news"))?;
    std::fs::write(dot.join("corpus/a.txt"), "the dog barks")?;
    std::fs::write(dot.join("corpus/b.txt"), "a cat purrs loudly")?;
    std::fs::write(dot.join("corpus/news/c.txt"), "the dogs bark")?;

    // ---- the tag layer's Form: a tagset hierarchy ----------------------------------------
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

    {
        println!("== 1. a folder becomes a Corpus ==");
        let mut corpus = Corpus::from_folder(dot.join("corpus"))?;
        println!(
            "{} documents, {} sources",
            corpus.document_count(),
            corpus.source_count()
        );

        println!("\n== 2. a tag layer under its Form ==");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("dogs"), s("NNS")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
            (s("bark"), s("VB")),
            (s("purrs"), s("VBZ")),
            // `loudly` is not in the dictionary: it comes back UNK, a tag the tagset lacks.
        ]));
        corpus.annotate_tags(
            &WhitespaceTokenizer,
            &tagger,
            &form.provenance("lookup", "dictionary")?,
        )?;
        let valuation = corpus.layer_valuation(&form)?;
        println!(
            "guideline {} : {} accepted, {} refused",
            form.guideline_version()?,
            valuation.accepted().row_count(),
            valuation.refused().row_count()
        );
        println!("{}", valuation.refused().dataframe().dataframe());

        println!("\n== 3. a stage, served by a Model, written with the Corpus ==");
        // Written backwards: `long` reads `chars`, which is added after it.
        let stage = MetaFrame::build(
            spec("model:curation"),
            None,
            vec![
                adds("long", col("chars").gt(lit(14_u32))),
                adds("chars", col("text").str().len_chars()),
            ],
            Plan::from_dataset(corpus.dataset().clone()),
        )?
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
        println!(
            "Features run as {:?}",
            stage.meta_frame().dependencies().order()
        );
        println!("{}", stage.appearance().table().dataframe());

        let folder = FrameFolder::open(&dot)?;
        folder.write_stage(&stage)?;
        folder.write_corpus(0, &corpus.revise(stage.appearance())?, &[form.clone()])?;
        folder.verify()?;
        println!("stage 0 written; verified. Dropping everything in memory.");
    }

    // ---- a new process: nothing is remembered but the folder ---------------------------------
    println!("\n== 4. resumed from the folder ==");
    let folder = FrameFolder::open(&dot)?;
    folder.verify()?;
    let resumed = folder.resume()?;
    let corpus = folder.read_corpus(resumed.stage)?;
    let forms = folder.read_layer_forms(resumed.stage)?;
    println!(
        "stage {}: corpus of {} documents, {} annotations, layers {:?}",
        resumed.stage,
        corpus.document_count(),
        corpus.annotation_count(),
        corpus.layers()?
    );
    let valuation = corpus.layer_valuation(&forms[0])?;
    println!(
        "the Form came back pinned as {}; the layer still refuses {} annotation(s): {:?}",
        forms[0].guideline_version()?,
        valuation.refused().row_count(),
        valuation
            .refused()
            .dataframe()
            .get_column("ground")?
            .str()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    );

    let refused = valuation.refused().dataframe();
    assert_eq!(refused.row_count(), 1);
    let document = refused.get_column("document")?;
    let id = document.str()?.get(0).ok_or("missing document")?;
    let (_, text) = corpus
        .document_texts()?
        .into_iter()
        .find(|(key, _)| key == id)
        .ok_or("missing text")?;
    let prior = json!({
        "guideline": forms[0].guideline_version()?,
        "accepted": valuation.accepted().row_count(),
        "refused": refused.row_count(),
        "ground": refused.get_column("ground")?.str()?.get(0),
    });
    let annotation = json!({
        "document": id, "text": text,
        "tag": refused.get_column("value")?.str()?.get(0),
        "unit": refused.get_column("span_unit")?.str()?.get(0),
        "start": refused.get_column("span_start")?.u64()?.get(0),
        "end": refused.get_column("span_end")?.u64()?.get(0),
    });

    println!("\n== 5. the curator decides: UNK is a sort ==");
    let (newer, diff) = forms[0].extended_with([(s("UNK"), s("word"))])?;
    println!(
        "proposal: add UNK under word -> {} (added {:?})",
        diff.compatibility(),
        diff.added_sorts
    );
    let valuation = corpus.layer_valuation(&newer)?;
    println!(
        "new guideline {} : {} accepted, {} refused; old annotations stale by version only: {}",
        newer.guideline_version()?,
        valuation.accepted().row_count(),
        valuation.refused().row_count(),
        valuation.stale_but_conformant(&forms[0])?
    );

    let next = resumed
        .then(
            spec("model:curation-2"),
            vec![adds("shout", col("chars") * lit(2_u32))],
            |plan| plan,
        )?
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
    let index = folder.write_stage(&next)?;
    folder.write_corpus(index, &corpus.revise(next.appearance())?, &[newer])?;
    folder.verify()?;
    println!(
        "stage {index} written under the new guideline; the chain verifies ({} stages).",
        folder.stage_count()?
    );
    println!("\n.frame/lf/corpus now holds:");
    let mut files: Vec<String> = std::fs::read_dir(dot.join(".frame/lf/corpus"))?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    for file in files {
        println!("  {file}");
    }
    let revised = folder.read_layer_forms(index)?;
    let checked = folder.read_corpus(index)?.layer_valuation(&revised[0])?;
    assert_eq!(checked.refused().row_count(), 0);
    assert!(checked.stale_but_conformant(&forms[0])?);
    doctrine_fixture::record(json!({
        "annotation": annotation, "documents": corpus.document_count(),
        "annotations": corpus.annotation_count(), "original": prior,
        "revised": {
            "guideline": revised[0].guideline_version()?,
            "accepted": checked.accepted().row_count(), "refused": checked.refused().row_count(),
            "compatibility": diff.compatibility().to_string(),
            "stale": checked.stale_guidelines(), "conformant": checked.stale_but_conformant(&forms[0])?,
        }
    }))
}
