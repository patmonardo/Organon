//! A GQL Base feeding a Model–Feature Plan, whose actual mediation is queried.
//!
//! Question: How does an ML judgment become queryable?
//! A GQL Base supplies evidence. MetaFrame determines what appears, then GQL reads the recorded mediation.
//! Layer: Kernel. Target: conceptual validity backed by actual execution.
//! cargo run -p gds --example dataset_mf_gql
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::{graph_source::GraphSources, kg::KnowledgeGraph, statement::Statement},
    core::{folder::FrameFolder, frame::Instance},
    dsl::functions::graph::{matching, node, outgoing},
    feature::{
        featstruct::{FeatDict, FeatStruct, FeatValue},
        Feature, FeatureFrames,
    },
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelFrames, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv, PlanFrames},
};
use gds::{gql_return, tbl_def};

fn inspect_stage(sources: GraphSources) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    sources.collect_graph()?;
    let model = gql_return!(matching(node("frame").with_label("MetaFrame"), [
        outgoing("r", node("model").with_label("Model")).with_type("HAS_MODEL"),
    ]); frame.beginning as beginning, frame.end as end, frame.mode as mode, model.name as model);
    let features = gql_return!(matching(node("frame").with_label("MetaFrame"), [
        outgoing("r", node("feature").with_label("Feature")).with_type("HAS_FEATURE"),
    ]); feature.name as feature, feature.status as decision, feature.ground as ground);
    let plan = gql_return!(matching(node("frame").with_label("MetaFrame"), [
        outgoing("r", node("plan").with_label("Plan")).with_type("HAS_PLAN"),
        outgoing("s", node("step").with_label("PlanStep")).with_type("HAS_STEP"),
    ]); plan.name as plan, step.position as position, step.kind as operation, step.name as argument);
    let mut fingerprints = Vec::new();
    for (title, query, expected) in [
        ("MetaFrame and its Model", model, 1),
        ("MetaFrame's Feature decisions", features, 4),
        ("MetaFrame's Plan steps", plan, 2),
    ] {
        let result = Statement::new(query, sources.clone()).run_base(None, None)?;
        assert_eq!(result.row_count(), expected);
        println!("{title}:\n{}", result.dataframe().dataframe());
        fingerprints.push(result.fingerprint());
    }
    Ok(fingerprints)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("How does an ML judgment become queryable?\n");

    println!("1. GQL produces the input BaseFrame.");
    let nodes = tbl_def!(
        (id: ["a", "b", "c"]), (label: ["Document", "Document", "Document"]),
        (text: ["concept", "judgment", "draft"]),
        (status: ["published", "published", "draft"])
    )?;
    let graph = KnowledgeGraph::new(nodes, KnowledgeGraph::empty()?.links().clone())?;
    println!("MATCH (d:Document {{status: 'published'}}) RETURN d.id AS fileid, d.text\n");
    let query = gql_return!(matching(node("d").with_label("Document")
        .with_property("status", lit("published")), []);
        d.id as fileid, d.text as text);
    let input = Statement::new(query, graph.sources()).run_base(None, None)?;
    println!("{}", input.dataframe().dataframe());

    println!("\n2. Author an ML Plan in terms of its Model and named Features.");
    println!("  chars := len_chars(text)");
    println!("  lower := lowercase(text)");
    println!("  long  := chars > 7");
    println!("chars and lower read the same input; long depends on chars.");
    println!("We submit long first: Plan will establish the dependency order.");
    let chars = Feature::additive("chars", col("text").str().len_chars());
    let lower = Feature::additive("lower", col("text").str().to_lowercase());
    let long = Feature::additive("long", col("chars").gt(lit(7u32)));

    println!("\nThe Model licenses kind=text. A fourth Feature proposes kind=number.");
    println!(
        "Its expression is executable; its structural proposal is inappropriate under this Form."
    );
    println!("kind here is a declared Model attribute, not a Polars dtype.");
    let incompatible = JudgmentInput::optional(
        Feature::additive("unsupported", lit(true)),
        FeatStruct::Dict(FeatDict::from([("kind".into(), FeatValue::text("number"))])),
    );
    let plan = Plan::from_base(input)
        .named("published-text-analysis")
        .select_where("long")
        .project(["fileid", "text", "chars", "lower"]);
    let meta = MetaFrame::build(
        ModelSpec {
            id: ModelId("text-model".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![
            JudgmentInput::contingent(long),
            JudgmentInput::contingent(lower),
            JudgmentInput::contingent(chars),
            incompatible,
        ],
        plan,
    )?
    .with_schema(MeaningSchema::new().atoms("kind", ["text"]));
    println!("Plan: select_where(long), then project the named outputs.");
    println!("Plan::from_base retains the GQL input's executable Path.");
    println!(
        "Feature dependencies: {:?}",
        meta.dependencies().dag().edges()
    );

    println!("\n3. Materialize the Model–Feature Plan.");
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("Admitted Features: {:?}", stage.admission().admitted());
    println!("This admission list follows definition order; it is not an execution trace.");
    println!(
        "Refusal with its ground:\n{}",
        stage.admission().refusals_frame()?.dataframe().dataframe()
    );
    println!("Actual result:\n{}", stage.appearance().table().dataframe());
    let chars = stage.appearance().table().get_column("chars")?;
    println!("Character counts for the selected documents\n{chars}");
    println!("judgment has 8 characters and passes long; concept has 7 and does not.");
    println!(
        "\nInspect both sides of this stage without executing it again:\n{}",
        stage.inspect()
    );

    println!("\n4. Query Plan's actual mediation report as a graph.");
    let report = stage.mediation();
    let sources = report.binding_sources()?;
    println!("MATCH (m:Model)-[:conditions]->(f:Feature)-[:projects]->(p:Plan)");
    println!("RETURN m.name, f.name, p.name\n");
    let query = gql_return!(matching(node("m").with_label("Model"), [
        outgoing("r", node("f").with_label("Feature")).with_type("conditions"),
        outgoing("s", node("p").with_label("Plan")).with_type("projects"),
    ]); m.name as model, f.name as feature, p.name as plan);
    println!(
        "{}",
        Statement::new(query, sources.clone())
            .run(None, None)?
            .dataframe()
    );
    println!("All admitted Features project toward the Plan, including long used for selection.");
    println!("\nNow read every Model-conditioned Feature, including the refused one.\n");
    let query = gql_return!(matching(node("m").with_label("Model"), [
        outgoing("r", node("f").with_label("Feature")).with_type("conditions"),
    ]); f.name as feature);
    println!(
        "{}",
        Statement::new(query, sources).run(None, None)?.dataframe()
    );
    println!("unsupported remains conditioned by the Model, but has no projects Link to Plan.");
    println!("These are the existing report's relations. Querying observes the decisions; it does not make them.");
    println!(
        "The view includes binding endpoints, not a complete inventory of every stage Object."
    );

    println!("\n5. Inspect the Polars realization through BaseFrame's Path.");
    let base = stage.base();
    println!("{}", base.path().optimized()?.explain());
    println!("The Model–Feature Plan remains our authored program. Path retains its lowered computation.");
    println!(
        "Replay that Path:\n{}",
        base.path().collect()?.dataframe().dataframe()
    );
    println!("\n6. Query the MetaFrame instance and its three Components together.");
    let live = inspect_stage(stage.stage_sources()?)?;
    println!("HAS_FEATURE includes both admitted and refused proposals; the decision and ground remain visible.");
    println!("Beginning and End describe the BaseFrame–MetaFrame stage, not the Model's Form.");

    println!("\n7. Save, verify, and query the same MetaFrame stage after reopening.");
    let path = std::env::temp_dir().join(format!("organon-metaframe-gql-{}", uuid::Uuid::new_v4()));
    let folder = FrameFolder::open(&path)?;
    let slot = folder.write_stage(&stage)?;
    drop(folder);
    let folder = FrameFolder::open(&path)?;
    folder.verify()?;
    let instance: Instance = folder
        .read_instances(slot)?
        .into_iter()
        .find(|instance| instance.level == "mf")
        .ok_or("missing MetaFrame instance")?;
    let saved = MetaFrame::stage_sources(
        &instance,
        &folder.concept_frames::<ModelFrames>("mf", slot)?,
        &folder.concept_frames::<FeatureFrames>("mf", slot)?,
        &folder.concept_frames::<PlanFrames>("mf", slot)?,
    )?;
    let reopened = inspect_stage(saved)?;
    assert_eq!(live, reopened, "MetaFrame queries changed after reopening");
    println!("All three queries match after reopening; folder verification passed.");
    println!("Saved stage: {}", path.display());
    Ok(())
}
