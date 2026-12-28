//! Plan's authored Objects, their GQL definition view, and execution via Path.
//! cargo run -p gds --example dataset_mf_plan_gql
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::statement::Statement,
    core::{
        folder::FrameFolder,
        frame::{ConceptDriver, ConceptFrames},
    },
    dsl::functions::graph::{incoming, matching, node, outgoing},
    feature::FeatureFrames,
    model::{ModelFrames, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv, PlanFrames},
    Dataset,
};
use gds::{gql_return, meta_frame, tbl_def};

fn inspect_mediation(
    plan: &ConceptFrames,
    model: &ConceptFrames,
    features: &ConceptFrames,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let sources = PlanFrames::mediation_sources(plan, model, features)?;
    sources.collect_graph()?; // Check graph identities and endpoints as well as Component records.
    let proposals = gql_return!(matching(node("model").with_label("Model"), [
        incoming("m", node("p").with_label("Plan")).with_type("UNDER_MODEL"),
        outgoing("f", node("feature").with_label("Feature")).with_type("CONSIDERS"),
    ]); p.name as plan, model.name as model, feature.name as feature,
        feature.status as decision, feature.ground as ground);
    let dependencies = gql_return!(matching(node("reader").with_label("Feature"), [
        outgoing("r", node("provider").with_label("Feature")).with_type("DEPENDS_ON"),
    ]); reader.name as reader, provider.name as provider);
    let mut fingerprints = Vec::new();
    for (title, query, expected) in [
        (
            "Plan under its Model considers Feature decisions",
            proposals,
            3,
        ),
        ("Feature dependencies", dependencies, 1),
    ] {
        let result = Statement::new(query, sources.clone()).run_base(None, None)?;
        assert_eq!(result.row_count(), expected);
        if title.starts_with("Plan under") {
            let names_column = result.node().property("feature")?;
            let decisions_column = result.node().property("decision")?;
            let names = names_column.str()?;
            let decisions = decisions_column.str()?;
            let entries: Vec<_> = names.iter().zip(decisions.iter()).collect();
            assert!(entries.contains(&(Some("chars"), Some("admitted"))));
            assert!(entries.contains(&(Some("long"), Some("admitted"))));
            assert!(entries.contains(&(Some("ghost"), Some("unrealizable"))));
        }
        println!("{title}:\n{}", result.dataframe().dataframe());
        fingerprints.push(result.fingerprint());
    }
    Ok(fingerprints)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("1. A Plan orders authored work; Features supply the column computations.");
    let source = Dataset::new(tbl_def!((token: ["concept", "judgment"]))?);
    println!("Source:\n{}", source.table().dataframe());
    println!("Features: chars := len_chars(token); long := chars > 7; ghost := len_chars(absent).");
    println!("Plan: keep rows where long, then project token and chars.\n");
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("example.plan-gql".into()), kind: ModelKind::FeatureModel,
            input: ModelView::Tokens, output: ModelView::Features, description: None,
        },
        features: {
            "chars" => col("token").str().len_chars(),
            "long" => col("chars").gt(lit(7u32)),
            "ghost" => col("absent").str().len_chars(),
        },
        plan: Plan::from_dataset(source).named("long-token-analysis")
            .select_where("long").project(["token", "chars"]),
    }?;

    println!("2. Inspect the authored Plan before executing it.");
    let component = PlanFrames::of(meta.plan());
    let frames = component.frames()?;
    for (name, base) in frames.bases() {
        println!("  {name}: {} row(s)", base.row_count());
    }
    println!("These are the existing plan, steps, columns and inferences Object Frames.");
    println!("The definition view adds queryable ownership, order and references.\n");
    println!(
        "MATCH (p:Plan)-[:HAS_STEP]->(s:PlanStep) RETURN p.name, s.position, s.kind, s.name\n"
    );
    let query = gql_return!(matching(node("p").with_label("Plan"), [
        outgoing("r", node("s").with_label("PlanStep")).with_type("HAS_STEP"),
    ]); p.name as plan, s.position as position, s.kind as operation, s.name as argument);
    println!(
        "{}",
        frames
            .query::<PlanFrames>("definition", query, None)?
            .dataframe()
            .dataframe()
    );
    println!(
        "\nMATCH (s:PlanStep)-[:PROJECTS]->(c:ColumnRef) RETURN s.position, c.name, c.position\n"
    );
    let query = gql_return!(matching(node("s").with_label("PlanStep"), [
        outgoing("r", node("c").with_label("ColumnRef")).with_type("PROJECTS"),
    ]); s.position as step, c.name as column, c.position as column_position);
    println!(
        "{}",
        frames
            .query::<PlanFrames>("definition", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("ColumnRef records a name used by the Plan, not the Feature Object that computes it.");
    println!("NEXT connects successive steps; HAS_STEP connects every step to its owning Plan.");

    println!("\n3. Materialize: Plan admits Features and lowers their work with its own steps.");
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("Admitted Features: {:?}", stage.admission().admitted());
    println!("Actual result:\n{}", stage.appearance().table().dataframe());

    println!("\n3a. GQL sees the Plan in its Model:Feature stage context.");
    let model_frames = ModelFrames::from_materialization(&stage).frames()?;
    let feature_frames = FeatureFrames::from_materialization(&stage).frames()?;
    let live = inspect_mediation(&frames, &model_frames, &feature_frames)?;
    println!("CONSIDERS records stage proposals, including any refusals; it does not mean every Feature was admitted.");
    println!("ColumnRef nodes remain authored column references, not resolved Feature identities.");

    println!("\n4. Inspect the executable Path produced by that work.");
    let base = stage.base();
    let path = base.path();
    println!(
        "Lowered operators (output toward source): {:?}",
        path.plan().kinds()
    );
    println!(
        "\nPolars' optimized explanation:\n{}",
        path.optimized()?.explain()
    );
    println!(
        "Plan's authored definition graph and Path's executable plan answer different questions."
    );
    println!(
        "GQL reads the authored steps; the optimizer explains how their lowered computation runs."
    );
    println!("There is no new GQL optimizer or automatic reasoning engine here.\n");
    println!(
        "Replay the executable Path:\n{}",
        path.collect()?.dataframe().dataframe()
    );

    println!("\n5. Reconstruct Plan's Object container from its unchanged Frames.");
    let restored = PlanFrames::from_frames(&frames)?.into_single()?;
    println!("Restored authored steps: {:?}", restored.steps);
    println!("Raw operations would retain their kind names only, not executable expressions.");
    println!(
        "Rebuilding an executable Plan also needs its source and the Component's restore rules."
    );
    println!("This read-only view does not modify Plan, and the folder format is unchanged.");

    println!("\n6. Reopen the same stage and query its Model:Feature Plan again.");
    let path = std::env::temp_dir().join(format!("organon-plan-gql-{}", uuid::Uuid::new_v4()));
    let folder = FrameFolder::open(&path)?;
    let slot = folder.write_stage(&stage)?;
    drop(folder);
    let folder = FrameFolder::open(&path)?;
    folder.verify()?;
    let saved = inspect_mediation(
        &folder.concept_frames::<PlanFrames>("mf", slot)?,
        &folder.concept_frames::<ModelFrames>("mf", slot)?,
        &folder.concept_frames::<FeatureFrames>("mf", slot)?,
    )?;
    assert_eq!(live, saved, "mediation queries changed after reopening");
    println!("Both query results match after reopening; folder verification passed.");
    println!("Saved stage: {}", path.display());
    Ok(())
}
