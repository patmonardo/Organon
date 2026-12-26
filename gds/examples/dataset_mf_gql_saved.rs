//! A GQL-fed BaseFrame–MetaFrame dyad saved, reopened and continued.
//!
//! Question: What can we ask of a saved MetaFrame?
//! Query the same Component objects in RAM and after reopening, then carry the saved End into another stage.
//! Layer: Kernel. Target: conceptual validity and empirical replay agreement.
//! cargo run -p gds --example dataset_mf_gql_saved
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement},
    core::{
        folder::FrameFolder,
        frame::{ConceptDriver, ConceptFrames},
        idea::FrameIdea,
    },
    dsl::functions::graph::{matching, node, outgoing},
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature, FeatureFrames,
    },
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelFrames, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv, PlanFrames},
};
use gds::{gql_return, tbl_def};
fn model(name: &str) -> ModelSpec {
    ModelSpec {
        id: ModelId(name.into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Tokens,
        output: ModelView::Features,
        description: None,
    }
}

fn read_modeling_objects(
    model: &ConceptFrames,
    features: &ConceptFrames,
    plan: &ConceptFrames,
) -> Result<(), Box<dyn std::error::Error>> {
    let query = gql_return!(matching(node("a").with_label("Attribute"), [
        outgoing("r", node("v").with_label("Meaning")).with_type("ALLOWS"),
    ]); a.name as attribute, v.value as meaning);
    let result = model.query::<ModelFrames>("form", query, None)?;
    println!(
        "Model Form licenses these values:\n{}",
        result.dataframe().dataframe()
    );

    let attribute = gql_return!(matching(node("parent").with_label("FeatStructNode"), [
        outgoing("r", node("child")).with_type("key"),
    ]); parent.struct_id as owner, parent.node_id as parent,
        r.edge_label as attribute, child.node_id as child, child.text_value as value);
    let result = model.query::<ModelFrames>("seed_and_essence", attribute.clone(), None)?;
    println!(
        "Model Seed and Essence attribute edges:\n{}",
        result.dataframe().dataframe()
    );

    let query = gql_return!(matching(node("reader").with_label("Feature"), [
        outgoing("r", node("provider").with_label("Feature")).with_type("DEPENDS_ON"),
    ]); reader.name as reader, provider.name as provider);
    let result = features.query::<FeatureFrames>("dependencies", query, None)?;
    println!(
        "Feature DAG: a reader points to its provider.\n{}",
        result.dataframe().dataframe()
    );
    let result = features.query::<FeatureFrames>("marks", attribute, None)?;
    println!(
        "Feature mark trees: parent and child IDs are local to each owner.\n{}",
        result.dataframe().dataframe()
    );

    let query = gql_return!(matching(node("first").with_label("PlanStep"), [
        outgoing("r", node("second").with_label("PlanStep")).with_type("NEXT"),
    ]); first.kind as first, second.kind as next);
    let result = plan.query::<PlanFrames>("definition", query, None)?;
    println!("Authored Plan order:\n{}", result.dataframe().dataframe());
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What can we ask of a saved MetaFrame?\n");

    let output = std::env::temp_dir().join(format!("organon-gql-dyad-{}", uuid::Uuid::new_v4()));
    println!(
        "Dataset saved under {} for later inspection.",
        output.display()
    );

    {
        println!("1. GQL produces a BaseFrame; MetaFrame defines work over that Base.");
        let nodes = tbl_def!((id: ["a", "b", "c"]),
            (label: ["Document", "Document", "Document"]),
            (text: ["concept", "judgment", "draft"]),
            (status: ["published", "published", "draft"]))?;
        let graph = KnowledgeGraph::new(nodes, KnowledgeGraph::empty()?.links().clone())?;
        let query = gql_return!(matching(node("d").with_label("Document")
            .with_property("status", lit("published")), []);
            d.id as fileid, d.text as text);
        let input = Statement::new(query, graph.sources()).run_base(None, None)?;
        println!("GQL input:\n{}", input.dataframe().dataframe());
        let meta = MetaFrame::build(
            model("published-text"),
            None,
            vec![
                JudgmentInput::contingent(Feature::additive("long", col("chars").gt(lit(7u32)))),
                JudgmentInput::optional(
                    Feature::additive("chars", col("text").str().len_chars()),
                    FeatStruct::Dict(
                        [(
                            "domain".into(),
                            FeatValue::Struct(FeatStruct::Dict(
                                [("kind".into(), FeatValue::text("text"))].into(),
                            )),
                        )]
                        .into(),
                    ),
                ),
            ],
            Plan::from_base(input)
                .named("long-text")
                .select_where("long")
                .project(["fileid", "text", "chars"]),
        )?
        .with_schema(
            MeaningSchema::new().node("domain", MeaningSchema::new().atoms("kind", ["text"])),
        );
        let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
        println!(
            "Realized result:\n{}",
            stage.appearance().table().dataframe()
        );

        println!("\n2. Query the Model–Feature–Plan objects in RAM.");
        read_modeling_objects(
            &ModelFrames::from_materialization(&stage).frames()?,
            &FeatureFrames::from_materialization(&stage).frames()?,
            &PlanFrames::of(meta.plan()).frames()?,
        )?;
        println!("Save this stage through its existing Component drivers.");
        let folder = FrameFolder::open(&output)?;
        let index = folder.write_stage(&stage)?;
        folder.verify()?;
        println!("Saved folder stage {index}; verification passed.");
        println!("BaseFrame contributes Node, Link and Path.");
        println!("MetaFrame contributes Model, Feature and Plan Objects.");
        println!("The instance record is written after the Component files.");
        println!("Leaving this scope drops the live graph, MetaFrame, realized stage and folder handle.\n");
    }

    println!("3. Open the folder again and reconstruct the saved BaseFrame.");
    let folder = FrameFolder::open(&output)?;
    folder.verify()?;
    let base = folder.read_base(0)?;
    println!("Saved Node appearance:\n{}", base.dataframe().dataframe());
    let replayed = base.path().collect()?;
    println!("Replayed saved Path:\n{}", replayed.dataframe().dataframe());
    println!(
        "Same appearance fingerprint: {}",
        replayed.fingerprint() == base.fingerprint()
    );
    println!("This Path includes the original GQL selection and Feature/Plan computation.");
    println!(
        "Our source here was an in-memory graph snapshot; replay does not fetch a changed graph."
    );
    println!("Other source plans may still refer to external resources.");

    println!("\n4. Ask the same questions of the saved Component tables.");
    let idea = FrameIdea::of::<FeatureFrames>().expect("Feature belongs to MetaFrame");
    println!(
        "{}: {:?}",
        idea.name,
        idea.concept.members().map(|d| d.component)
    );
    let saved = idea.read(&folder, 0)?;
    read_modeling_objects(&saved.a, &saved.u, &saved.m)?;
    println!("These queries read saved definitions and records. The Plan runs in the next step.");

    println!("\n5. Resume and author the next MetaFrame over the saved appearance.");
    let resumed = folder.resume()?;
    println!(
        "Resumed Model: {}; Form present: {}",
        resumed.model.spec.id.0,
        resumed.model.schema.is_some()
    );
    let next = resumed.then(
        model("scored-text"),
        vec![JudgmentInput::contingent(Feature::additive(
            "score",
            col("chars") * lit(2u32) + lit(1u32),
        ))],
        |plan| {
            plan.named("score-text")
                .project(["fileid", "text", "score"])
        },
    )?;
    let second = next.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!(
        "Second result:\n{}",
        second.appearance().table().dataframe()
    );
    println!("score is 8 * 2 + 1 = 17.");
    println!("This continuation starts at the saved Node appearance, an explicit stage boundary.");
    println!("It does not recompose the preceding GQL Path. Use Plan::from_base for explicit Path composition.");
    println!("\n{}", second.inspect());

    println!("\n6. Save the second stage and verify the persisted chain.");
    let index = folder.write_stage(&second)?;
    folder.verify()?;
    println!(
        "Saved folder stage {index}; {} stages verified.",
        folder.stage_count()?
    );
    println!("Folder stage numbers identify persisted slots; inspection indexes the current in-memory history.");
    println!("A resumed process can therefore have local history index 0 at folder stage 1.");
    println!("Stage 0 remains addressable after stage 1 is saved.");
    println!(
        "Its old Essence becomes the new Model's Seed. Read both stage slots to see the handoff."
    );
    for stage in 0..folder.stage_count()? {
        let saved = folder.read_concept::<ModelFrames>("mf", stage)?;
        println!(
            "  stage {stage} Model {} started with Seed {:?} and keeps Essence {:?}",
            saved.spec.id.0, saved.seed, saved.essence
        );
    }
    Ok(())
}
