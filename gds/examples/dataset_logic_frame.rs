//! The LogicFrame: the root container of the (BaseFrame, MetaFrame) Dyad, persisted and resumed.
//!
//! The LogicFrame builds the Corpus's working Dataset and the MetaFrame over it and realizes the Dyad
//! (what appeared, and what determined it); it holds the triad `<Corpus, Language, Logic>` the
//! sublation yields; and it has its own End:Beginning (`lf`): a fingerprint of the Corpus base (each
//! Document with its witness, each layer at its guideline), the admitted Language modules with their
//! edges, the formulas, and the proofs of them. It reads a tagged layer as a first-order model (what is
//! *true of the Corpus*) and asks what *follows from* the layer and its tagset, keeping each proof
//! replayable. The Model's Form licenses the Corpus layer, and the stage's Feature
//! reads a count made from that layer's accepted annotations. Its admitted judgment
//! is lifted into a Corpus-grounded Language module. The proof path still reads the
//! layer directly; relating a proof to that judgment is later work.
//! This runs one stage, writes it to `.frame/` whole (`lf/corpus`,
//! `lf/language`, `lf/logic`), drops everything, resumes in a new process, advances to a second stage,
//! and verifies the chain at both levels.
//!
//! Run with:
//!   cargo run -p gds --example dataset_logic_frame
//! The dot stays in `gds/fixtures/collections/dataset/dataset_logic_frame`.
//! Use `-- --reset` to replace its saved stages explicitly.

use std::collections::HashMap;

use gds::collections::dataframe::{col, lit, JoinType};
use gds::collections::dataset::core::folder::FrameFolder;
use gds::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
use gds::collections::dataset::language::module::CorpusSelection;
use gds::collections::dataset::language::tagger::LookupTagger;
use gds::collections::dataset::language::tokenizer::WhitespaceTokenizer;
use gds::collections::dataset::language::LanguageModule;
use gds::collections::dataset::logic::Calculus;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::plan::{EvalMode, Plan, PlanEnv, PlanSource};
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
    let dot = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/dataset_logic_frame");
    let saved_frame = dot.join(".frame");
    let reset = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--reset") => true,
        Some(other) => return Err(format!("unknown argument `{other}`; use --reset").into()),
    };
    if saved_frame.exists() && !reset {
        let folder = FrameFolder::open(&dot)?;
        folder.verify()?;
        println!(
            "saved dot: {} ({} verified stages)",
            dot.display(),
            folder.stage_count()?
        );
        return Ok(());
    }
    if reset && saved_frame.exists() {
        std::fs::remove_dir_all(&saved_frame)?;
    }
    std::fs::create_dir_all(&dot)?;
    let env = PlanEnv::new();

    {
        println!("== stage 0: build the Dyad and the triad ==");
        let mut builder = FormBuilder::new();
        builder.root_sort("word")?;
        for (sort, above) in [
            ("N", "word"),
            ("V", "word"),
            ("DET", "word"),
            ("NN", "N"),
            ("VBZ", "V"),
            ("DT", "DET"),
        ] {
            builder.sort_under(sort, above)?;
        }
        builder.license_sort("pos", "word")?;
        let model_form = builder.build()?;
        let form = LayerForm::from_form(&model_form, "pos")?.with_reading(ValueReading::After('/'));
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs", "barks purrs"])?;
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

        // One empirical bridge: the Model's Feature reads a count of the Corpus
        // annotations admitted under that same Form. The third document has no NN.
        let accepted = corpus.layer_valuation(&form)?;
        assert!(accepted.is_clean());
        let noun_counts = accepted
            .accepted()
            .filter(col("value").eq(lit("NN")))?
            .group_by(&["document"], &[col("value").count().alias("noun_count")])?
            .rename_columns(&[("document", "fileid")])?;
        let source =
            corpus
                .dataset()
                .table()
                .join_on(&noun_counts, &["fileid"], JoinType::Left, None)?;
        corpus = corpus.revise(&Dataset::new(source))?;

        let has_noun = FeatureMark::contingent(Feature::additive(
            PlanSource::Value(corpus.dataset().clone()),
            "has_noun",
            col("noun_count").fill_null(lit(0_u32)).gt(lit(0_u32)),
        ));
        let meta_frame = MetaFrame::build(
            spec("model:curation"),
            None,
            vec![has_noun],
            Plan::from_dataset(corpus.dataset().clone()),
        )?
        .with_schema(model_form);

        let mut frame = LogicFrame::open(corpus, meta_frame, &env, EvalMode::Fit)?
            .with_layer_form(form.clone());
        assert!(frame
            .realized()
            .expect("materialized")
            .admission()
            .is_admitted("has_noun"));
        let noun_judgments: Vec<Option<bool>> = frame
            .dyad()
            .appearance()
            .dataframe()
            .dataframe()
            .column("has_noun")?
            .bool()?
            .into_iter()
            .collect();
        assert_eq!(noun_judgments, [Some(true), Some(true), Some(false)]);
        let noun_language = frame.language_from_feature("has_noun", "noun-judgment")?;
        assert_eq!(
            noun_language
                .feature_judgment()
                .expect("Feature judgment")
                .values
                .values()
                .cloned()
                .collect::<Vec<_>>(),
            [Some(s("true")), Some(s("true")), Some(s("false"))]
        );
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
        let vocabulary = LanguageModule::vocabulary_from(
            "vocabulary",
            frame.corpus(),
            CorpusSelection::of(frame.corpus())?,
            "fit-vocabulary",
            &WhitespaceTokenizer,
            1,
        )?;
        frame.admit_modules(vec![vocabulary, tagger, noun_language])?;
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
    let restored_judgment = resumed
        .lf
        .logic
        .modules()
        .iter()
        .find(|module| module.id() == "noun-judgment")
        .and_then(LanguageModule::feature_judgment)
        .expect("persisted Feature judgment");
    assert_eq!(restored_judgment.feature, "has_noun");
    assert_eq!(restored_judgment.values.len(), 3);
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
        &resumed.lf.end[..16],
    );
    println!(
        "{} proof(s) came back; each replays over the stored Corpus when the folder is verified",
        resumed.lf.proofs.len()
    );

    println!("\n== stage 1: advance the chain ==");
    let next = resumed.then(
        spec("model:second"),
        vec![adds("long", col("text").str().len_chars().gt(lit(12_u32)))],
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
