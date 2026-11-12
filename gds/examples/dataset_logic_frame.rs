//! The LogicFrame: the root container of the (BaseFrame, MetaFrame) Dyad, persisted and resumed.
//!
//! The LogicFrame builds the Corpus's working Dataset and the MetaFrame over it and realizes the Dyad
//! (what appeared, and what determined it); it holds the triad `<Corpus, Language, Logic>` the
//! sublation yields; and it has its own End:Beginning (`lf`): a fingerprint of the Corpus base (each
//! Document with its witness, each layer at its guideline), the admitted Language modules with their
//! edges, the formulas, and the proofs of them. It reads a tagged layer as a first-order model (what is
//! *true of the Corpus*) and asks what *follows from* the layer and its tagset, keeping each proof
//! replayable. This runs one stage, writes it to `.frame/` whole (`lf/corpus`,
//! `lf/language`, `lf/logic`), drops everything, resumes in a new process, advances to a second stage,
//! and verifies the chain at both levels.
//!
//! Run with:
//!   cargo run -p gds --example dataset_logic_frame

use std::collections::HashMap;

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::folder::FrameFolder;
use gds::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
use gds::collections::dataset::language::module::{CorpusSelection, ModuleProvenance, Port};
use gds::collections::dataset::language::tagger::LookupTagger;
use gds::collections::dataset::language::taxonomy::Taxonomy;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;
use gds::collections::dataset::language::{LanguageModule, ModuleKind};
use gds::collections::dataset::logic::Calculus;
use gds::collections::dataset::plan::{EvalMode, PlanEnv, PlanSource};
use gds::collections::dataset::prelude::*;
use gds::form::program::{ProgramFeature, ProgramFeatureKind};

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

fn adds(name: &str, expr: gds::collections::dataframe::GDSExpr) -> FeatureMark {
    FeatureMark::contingent(Feature::additive(
        PlanSource::Var("ds".to_string()),
        name,
        expr,
    ))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = std::env::temp_dir().join("gds-example-logic-frame");
    let _ = std::fs::remove_dir_all(&dot);
    std::fs::create_dir_all(&dot)?;
    let env = PlanEnv::new();

    {
        println!("== stage 0: build the Dyad and the triad ==");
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

        let mut frame = LogicFrame::build(
            corpus,
            spec("model:curation"),
            None,
            vec![adds("chars", col("text").str().len_chars())],
            |plan| plan,
            &env,
            EvalMode::Fit,
        )?
        .with_layer_form(form.clone());
        println!(
            "Dyad: appearance {:?}, determination `{}`",
            frame.dyad().appearance().column_names(),
            frame.dyad().determination().model_anchor()
        );

        let tagger = LanguageModule::tagger_from_layer(
            "tagger",
            frame.corpus(),
            &form,
            CorpusSelection::of(frame.corpus())?,
            "fit-unigram",
            "pos",
        )?;
        let parser = LanguageModule::opaque(
            "parser",
            ModuleKind::Parser,
            "parser-v1",
            ModuleProvenance::new(CorpusSelection::default(), "authored", "by hand"),
        )
        .requiring(Port::new("pos", "word").in_tagset(tagset));
        frame.admit_modules(vec![parser, tagger])?;
        println!(
            "Logic admitted (dependency order): {:?}",
            frame
                .logic()
                .modules()
                .iter()
                .map(|m| m.id())
                .collect::<Vec<_>>()
        );
        frame.ingest_formulas(
            [
                "all x. (NN(x) -> word(x))",
                "exists x. N(x)",
                "all x. (word(x) -> N(x))",
                "exists x. (N(x) & V(x))",
            ]
            .map(|text| {
                ProgramFeature::new(
                    ProgramFeatureKind::Judgment,
                    text.to_string(),
                    "example".to_string(),
                )
            }),
        );
        println!("formulas parsed: {}", frame.parse_formulas());

        println!("\n== stage 3: what is true of the layer, and what follows from it ==");
        let reading = frame.first_order("pos", true)?;
        println!(
            "the layer as a model: {} tokens, {} facts, {} tagset axioms",
            reading.tokens().len(),
            reading.facts().len(),
            reading.axioms().len()
        );
        let proofs = frame
            .prove_formulas("pos", Calculus::Resolution, true)?
            .to_vec();
        for (formula, proof) in frame.formulas().iter().zip(&proofs) {
            println!(
                "  {:<28} true of the Corpus: {:<5}  follows from layer + tagset: {}",
                formula.text,
                reading.holds(formula)?,
                proof.proved
            );
        }
        println!(
            "as a logic artifact: {}",
            proofs[0].to_element("proof-0").form()
        );
        println!("replay: {:?}", frame.replay_proofs()?);
        println!(
            "lf Beginning {}\nlf End       {}",
            &frame.lf_beginning()[..16],
            &frame.lf_end()?[..16]
        );

        let folder = FrameFolder::open(&dot)?;
        folder.write_logic_frame(&frame)?;
        folder.verify()?;
        println!("written and verified; dropping everything in memory.");
    }

    println!("\n== a new process: resume from the folder ==");
    let folder = FrameFolder::open(&dot)?;
    let resumed = folder.resume_logic()?;
    println!(
        "stage {}: {} documents, layers {:?}, modules {:?}, {} formula(s); lf End {}",
        resumed.resumed.stage,
        resumed.lf.corpus.document_count(),
        resumed
            .lf
            .layers
            .iter()
            .map(|f| f.layer())
            .collect::<Vec<_>>(),
        resumed
            .lf
            .logic
            .modules()
            .iter()
            .map(|m| m.id())
            .collect::<Vec<_>>(),
        resumed.lf.formulas.len(),
        &resumed.lf.record.end[..16],
    );
    println!(
        "{} proof(s) came back; each replays over the stored Corpus when the folder is verified",
        resumed.lf.proofs.len()
    );

    println!("\n== stage 1: advance the chain ==");
    let next = resumed.then(
        spec("model:second"),
        vec![adds("long", col("chars").gt(lit(12_u32)))],
        |plan| plan,
        &env,
        EvalMode::Fit,
    )?;
    println!(
        "lf Beginning {} (the End before it); {} proof(s) carried, the rest left in stage 0",
        &next.lf_beginning()[..16],
        next.proofs().len()
    );
    println!("{}", next.dyad().appearance().dataframe().dataframe());
    let stage = folder.write_logic_frame(&next)?;
    folder.verify()?;
    println!("stage {stage} written; the chain verifies at the Frame level and at the lf level ({} stages).", folder.stage_count()?);
    Ok(())
}
