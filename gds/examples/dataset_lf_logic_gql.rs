//! Logic: actual module admission, Corpus truth, proof attempts and GQL receipts.
//! Question: How do we follow the evidence for a saved Logic judgment?
//! Query Corpus, Language, and Logic in RAM, then ask the same questions on disk.
//! Layer: Logic. Target: conceptual validity and reproducible proof evidence.
//! cargo run -p gds --example dataset_lf_logic_gql
//! Saves a fresh .frame under the system temp directory for inspection.
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::{graph_source::GraphSources, statement::Statement},
    core::{
        folder::FrameFolder,
        frame::{ConceptDriver, ConceptFrames},
        taxonomy::Taxonomy,
    },
    corpus::{Corpus, CorpusFrames, LayerForm, ValueReading},
    dsl::functions::graph::{gql_col, matching, node, outgoing},
    language::{
        tagger::LookupTagger, tokenizer::WhitespaceTokenizer, CorpusSelection, Language,
        LanguageFrames, LanguageModule, ModuleKind, ModuleProvenance, Port,
    },
    logic::{Calculus, LogicFrames},
    logic_frame::{LogicFrame, LogicFrameComponent},
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
};
use gds::collections::graphframe::GraphFrame;
use gds::form::program::{ProgramFeature, ProgramFeatureKind};
use gds::projection::RelationshipType;
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStoreRead};
use gds::{gql_return, meta_frame};
use std::collections::HashMap;

fn stage_report(sources: GraphSources) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    sources.collect_graph()?;
    let components = gql_return!(matching(node("f").with_label("LogicFrame"), [
        outgoing("r", node("component")),
    ]); f.beginning as beginning, f.end as end, r.kind as relation, component.label as component);
    let judgments = gql_return!(matching(node("f").with_label("LogicFrame"), [
        outgoing("l", node("logic").with_label("Logic")).with_type("HAS_LOGIC"),
        outgoing("j", node("judgment").with_label("ModuleJudgment")).with_type("HAS_JUDGMENT"),
        outgoing("m", node("module").with_label("LanguageModule")).with_type("JUDGES_MODULE"),
    ]); module.name as module, module.kind as kind, judgment.status as status);
    let grounds = gql_return!(matching(node("f").with_label("LogicFrame"), [
        outgoing("l", node("logic").with_label("Logic")).with_type("HAS_LOGIC"),
        outgoing("p", node("proof").with_label("ProofAttempt")).with_type("HAS_PROOF"),
        outgoing("b", node("basis").with_label("PremiseBasis")).with_type("USES_PREMISES"),
        outgoing("r", node("layer").with_label("Layer")).with_type("REFERENCES_LAYER"),
    ]); proof.goal as goal, proof.proved as proved, layer.name as corpus_layer,
        basis.premise_count as premise_count);
    let dyad = gql_return!(matching(node("f").with_label("LogicFrame"), [
        outgoing("d", node("dyad").with_label("Dyad")).with_type("HAS_DYAD"),
        outgoing("r", node("member")),
    ]); r.kind as relation, member.label as frame, member.beginning as beginning, member.end as end);
    let mut fingerprints = Vec::new();
    for (title, query, expected) in [
        ("LogicFrame and what it holds", components, 4),
        ("The BaseFrame–MetaFrame Dyad", dyad, 2),
        ("Logic judgments of Language modules", judgments, 3),
        ("Proof attempts and their recorded Corpus layer", grounds, 2),
    ] {
        let result = Statement::new(query, sources.clone()).run_base(None, None)?;
        assert_eq!(result.row_count(), expected, "{title}");
        println!("{title}\n{}", result.dataframe().dataframe());
        fingerprints.push(result.fingerprint());
    }
    Ok(fingerprints)
}

fn proof_evidence(frames: &ConceptFrames) -> Result<[String; 2], Box<dyn std::error::Error>> {
    let basis_query = gql_return!(matching(node("p").with_label("ProofAttempt"), [
        outgoing("r", node("b").with_label("PremiseBasis")).with_type("USES_PREMISES"),
    ]); p.position as attempt, p.goal as goal, p.proved as proved, p.gave_up as gave_up,
        b.id as basis, b.layer as layer, b.premise_count as premise_count);
    let basis = frames.query::<LogicFrames>("proof_evidence", basis_query, None)?;
    assert_eq!(basis.row_count(), 2);
    let ids = basis.node().property("basis")?;
    assert_eq!(ids.str()?.get(0), ids.str()?.get(1));
    let proved = basis.node().property("proved")?;
    let outcomes: Vec<_> = proved.bool()?.into_iter().collect();
    assert!(outcomes.contains(&Some(true)) && outcomes.contains(&Some(false)));
    println!(
        "Two attempts share a recorded premise basis\n{}",
        basis.dataframe().dataframe()
    );
    let counts = basis.node().property("premise_count")?;
    println!("Premise counts in table order\n{counts}");

    let trace_query = gql_return!(matching(
        node("p").with_label("ProofAttempt").with_property("goal", lit("all x.(NN(x) -> word(x))")), [
        outgoing("r", node("line").with_label("TraceLine")).with_type("HAS_TRACE_LINE"),
    ]); line.position as line, line.text as prover_output);
    let trace = frames.query::<LogicFrames>("proof_evidence", trace_query, None)?;
    assert!(trace.row_count() > 0);
    println!(
        "Prover output for the first goal, with original line positions\n{}",
        trace.dataframe().dataframe()
    );
    Ok([basis.fingerprint(), trace.fingerprint()])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("1. Logic judges Language against Corpus evidence.");
    let taxonomy = Taxonomy::from_edges(
        [("NN", "N"), ("N", "word"), ("VBZ", "V"), ("V", "word")]
            .map(|(a, b)| (a.to_string(), b.to_string())),
    )?;
    let form =
        LayerForm::new("pos", taxonomy.clone(), "word")?.with_reading(ValueReading::After('/'));
    let mut corpus = Corpus::from_texts(&["dog barks"])?;
    let dictionary = LookupTagger::new(HashMap::from([
        ("dog".into(), "NN".into()),
        ("barks".into(), "VBZ".into()),
    ]));
    corpus.annotate_tags(
        &WhitespaceTokenizer,
        &dictionary,
        &form.provenance("dictionary", "lookup")?,
    )?;
    println!(
        "{}",
        corpus
            .annotations()
            .dataframe()
            .select_columns(&["document", "value", "layer"])?
            .dataframe()
    );
    let provider = LanguageModule::tagger_from_layer(
        "tagger",
        &corpus,
        &form,
        CorpusSelection::of(&corpus)?,
        "fit-tagger",
        "pos",
    )?;
    let authored =
        || ModuleProvenance::new(CorpusSelection::default(), "authored", "declared consumer");
    let consumer = LanguageModule::opaque(
        "syntax-consumer",
        ModuleKind::Parser,
        "syntax-v1",
        authored(),
    )
    .requiring(Port::new("pos", "word").in_tagset(taxonomy.clone()));
    let missing =
        LanguageModule::opaque("lemma-consumer", ModuleKind::Parser, "lemma-v1", authored())
            .requiring(Port::new("lemma", "word").in_tagset(taxonomy));
    println!("Submit the syntax consumer before its tagger provider, plus a consumer requiring absent lemma data.");
    println!(
        "Opaque consumers declare requirements; admission does not implement or run their parsers."
    );
    let language = Language::from_modules(vec![consumer, missing, provider]);
    let meta = meta_frame! {
        model: ModelSpec { id: ModelId("example.logic-gql".into()), kind: ModelKind::FeatureModel,
            input: ModelView::Tokens, output: ModelView::Features, description: None },
        features: { "chars" => col("text").str().len_chars() },
        plan: Plan::from_dataset(corpus.dataset().clone()).named("corpus-process"),
    }?;
    let mut frame =
        LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?.with_layer_form(form);
    println!(
        "LogicFrame realizes the BaseFrame/MetaFrame Dyad and retains Corpus, Language and Logic."
    );
    frame.admit_language(language)?;
    println!(
        "Admitted in dependency order: {:?}",
        frame
            .logic()
            .modules()
            .iter()
            .map(|m| m.id())
            .collect::<Vec<_>>()
    );
    for refusal in frame.refused_modules() {
        println!(
            "Refused {}: {} -- {}",
            refusal.module,
            refusal.reason.as_str(),
            refusal.ground
        );
    }

    println!("\n2. Read the accepted annotation layer as a first-order model.");
    let reading = frame.first_order("pos", true)?;
    println!("Annotated tokens are individuals; the tagset's sorts are unary predicates.");
    println!("dog is NN, hence N and word. barks is VBZ, hence V and word.");
    println!("These predicates come from the layer and its tagset; Language module ports do not automatically become FOL predicates.");
    frame.ingest_formulas(
        ["all x.(NN(x) -> word(x))", "all x.(word(x) -> N(x))"].map(|text| {
            ProgramFeature::new(
                ProgramFeatureKind::Judgment,
                text.to_string(),
                "example".to_string(),
            )
        }),
    );
    println!("Parsed {} submitted formulas.", frame.parse_formulas());
    let proofs = frame
        .prove_formulas("pos", Calculus::Resolution, true)?
        .to_vec();
    for (formula, proof) in frame.formulas().iter().zip(&proofs) {
        println!(
            "  {} | true of Corpus: {} | proved from facts/tagset: {}",
            formula.text,
            reading.holds(formula)?,
            proof.proved
        );
    }
    println!("Truth in this model and derivability from premises are separate operations.");
    println!("A bounded prover's 'not proved' outcome alone is not a refutation.\n");

    println!("3. Snapshot the actual admission, formulas and proof attempts into Logic's existing Frames.");
    let frames = frame.component_frames(LogicFrameComponent::Logic)?;
    for (name, base) in frames.bases() {
        println!("  {name}: {} row(s)", base.row_count());
    }
    println!(
        "The judgments graph preserves admitted and refused module occurrences, dependency edges,"
    );
    println!("Formula Objects, ProofAttempt Objects and their ordered assumptions.\n");
    println!("All three views are available through frame.query_component(Component, view, query, args).");
    println!("First, ask the Corpus Component for its Documents and Sources.\n");
    let witness_query = gql_return!(matching(node("d").with_label("Document"), [
        outgoing("r", node("s").with_label("Source")).with_type("GROUNDED_IN"),
    ]); d.fileid as document, s.hash as witness);
    println!(
        "{}",
        frame
            .query_component(
                LogicFrameComponent::Corpus,
                "provenance",
                witness_query.clone(),
                None
            )?
            .dataframe()
            .dataframe()
    );
    println!("\nThen inspect all submitted Language modules, including the one Logic refused.\n");
    let module_query = gql_return!(matching(node("m").with_label("LanguageModule"), []); m.name as module, m.kind as kind);
    println!(
        "{}",
        frame
            .query_component(
                LogicFrameComponent::Language,
                "modules",
                module_query.clone(),
                None
            )?
            .dataframe()
            .dataframe()
    );
    println!("\nNow ask Logic about its recorded dependency and judgments.\n");
    println!("MATCH (m:ModuleJudgment)-[:DEPENDS_ON]->(d:ModuleJudgment) RETURN m.name, d.name\n");
    let query = gql_return!(matching(node("m").with_label("ModuleJudgment"), [
        outgoing("r", node("d").with_label("ModuleJudgment")).with_type("DEPENDS_ON"),
    ]); m.name as module, d.name as dependency);
    println!(
        "{}",
        frame
            .query_component(LogicFrameComponent::Logic, "judgments", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("\nRead the refused module and its ground.\n");
    let query = gql_return!(matching(node("m").with_label("ModuleJudgment"), [])
        .where_expr(gql_col("m", "status").eq(lit("refused")));
        m.name as module, m.reason as reason, m.ground as ground);
    println!(
        "{}",
        frame
            .query_component(LogicFrameComponent::Logic, "judgments", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("\nRead recorded proof outcomes, including the unproved attempt.\n");
    let proof_query = gql_return!(matching(node("p").with_label("ProofAttempt"), []);
        p.goal as goal, p.proved as proved, p.calculus as calculus, p.premise_count as premises);
    println!(
        "{}",
        frame
            .query_component(
                LogicFrameComponent::Logic,
                "judgments",
                proof_query.clone(),
                None
            )?
            .dataframe()
            .dataframe()
    );
    println!("GQL inspected receipts. Those reads did not re-admit modules or re-run proofs.");
    println!("\nFollow the attempts to their premise basis and inspect the stored prover output.");
    let live_evidence = proof_evidence(&frames)?;
    println!("\nRead the whole LogicFrame as one Stage graph.");
    let live_stage = stage_report(frame.stage_sources()?)?;

    println!("\n4. Reconstruct the records, then explicitly replay each proof attempt.");
    let restored = LogicFrames::from_frames(&frames)?;
    for proof in &restored.proofs {
        println!("  {} -> {:?}", proof.goal, proof.replay(&reading)?);
    }
    println!("Replay::Holds means the premises and outcome agree on replay, including an unproved attempt.");
    println!("Admission verification needs the Language modules and Corpus; replay needs the layer reading.");
    println!("The graph view alone cannot certify those external grounds.");
    println!("\n5. Save the whole stage, then reopen and verify its record.");
    let output = std::env::temp_dir().join(format!("organon-logic-gql-{}", uuid::Uuid::new_v4()));
    let saved_stage = {
        let folder = FrameFolder::open(&output)?;
        folder.write_logic_frame(&frame)?
    };
    let folder = FrameFolder::open(&output)?;
    folder.verify()?;
    println!("Verified stage {saved_stage} with Corpus, Language, and Logic tables.");
    println!("{}", folder.inspect()?);
    println!("\n6. Ask the same GQL questions directly of the saved Component tables.");
    let corpus = folder.concept_frames::<CorpusFrames>("lf", saved_stage)?;
    let language = folder.concept_frames::<LanguageFrames>("lf", saved_stage)?;
    let logic = folder.concept_frames::<LogicFrames>("lf", saved_stage)?;
    let witnesses = corpus.query::<CorpusFrames>("provenance", witness_query, None)?;
    let modules = language.query::<LanguageFrames>("modules", module_query, None)?;
    let proofs = logic.query::<LogicFrames>("judgments", proof_query, None)?;
    println!("Document witnesses:\n{}", witnesses.dataframe().dataframe());
    println!("Language modules:\n{}", modules.dataframe().dataframe());
    println!(
        "Recorded proof outcomes:\n{}",
        proofs.dataframe().dataframe()
    );
    let saved_evidence = proof_evidence(&logic)?;
    assert_eq!(live_evidence, saved_evidence);
    println!("Live and saved proof evidence queries agree.");
    let reopened_stage = stage_report(LogicFrame::saved_stage_sources(&folder, saved_stage)?)?;
    assert_eq!(live_stage, reopened_stage);
    println!("All four LogicFrame Stage queries match after reopening.");

    let identity = GraphSnapshotIdentity::new("logic-gql", "component-inventory", 0);
    let component_graph = GraphFrame::from_dataset_stage(&folder, saved_stage, identity)?;
    let store = component_graph.store();
    let object_frames =
        store.relationship_count_for_type(&RelationshipType::of("HAS_OBJECT_FRAME"));
    assert_eq!(
        store.relationship_count_for_type(&RelationshipType::of("HAS_FRAME")),
        3
    );
    assert_eq!(
        store.relationship_count_for_type(&RelationshipType::of("HAS_COMPONENT")),
        9
    );
    assert!(object_frames >= 9);
    assert_eq!(component_graph.node_count()?, 13 + object_frames);
    assert_eq!(component_graph.relationship_count()?, 12 + object_frames);
    println!("GraphFrame sees 3 Pipeline Frames, 9 Components, and {object_frames} Object Frames.");
    println!("The query reads recorded outcomes. Verification uses Corpus and Language to check their grounds.");
    println!("Saved Dataset: {}", output.display());
    println!(
        "Inspect again with: cargo run -p gds --example dataset_dsl_frame_inspect -- {:?}",
        output
    );
    Ok(())
}
