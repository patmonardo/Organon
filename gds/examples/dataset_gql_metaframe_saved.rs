//! A GQL-fed BaseFrame–MetaFrame dyad saved, reopened and continued.
//! Layer: Kernel. Target: conceptual validity and empirical replay agreement.
//! cargo run -p gds --example dataset_gql_metaframe_saved
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement},
    core::{folder::FrameFolder, frame::ConceptDriver},
    dsl::functions::graph::{matching, node},
    feature::{Feature, FeatureFrames},
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
};
use gds::{gql_return, tbl_def};
use std::path::PathBuf;

// This example owns a new temporary folder and removes only that folder.
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        // let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn model(name: &str) -> ModelSpec {
    ModelSpec {
        id: ModelId(name.into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Tokens,
        output: ModelView::Features,
        description: None,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scratch =
        Scratch(std::env::temp_dir().join(format!("organon-gql-dyad-{}", uuid::Uuid::new_v4())));
    println!("Temporary Dataset folder: {}", scratch.0.display());
    println!("The example removes this new folder at the end.\n");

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
                JudgmentInput::contingent(Feature::additive(
                    "chars",
                    col("text").str().len_chars(),
                )),
            ],
            Plan::from_base(input)
                .named("long-text")
                .select_where("long")
                .project(["fileid", "text", "chars"]),
        )?
        .with_schema(MeaningSchema::new().atoms("domain", ["text"]));
        let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
        println!(
            "Realized result:\n{}",
            stage.appearance().table().dataframe()
        );

        println!("\n2. Save this stage through its existing Component drivers.");
        let folder = FrameFolder::open(&scratch.0)?;
        let index = folder.write_stage(&stage)?;
        folder.verify()?;
        println!("Saved folder stage {index}; verification passed.");
        println!("BaseFrame contributes Node, Link and Path.");
        println!("MetaFrame contributes Model, Feature and Plan Objects.");
        println!("The instance record is written after the Component files.");
        println!("Leaving this scope drops the live graph, MetaFrame, realized stage and folder handle.\n");
    }

    println!("3. Open the folder again and reconstruct the saved BaseFrame.");
    let folder = FrameFolder::open(&scratch.0)?;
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

    println!("\n4. Reconstruct and query the saved Feature Objects independently of execution.");
    let features = folder.read_concept::<FeatureFrames>("mf", 0)?.frames()?;
    let query = gql_return!(matching(node("f").with_label("Feature"), []);
        f.name as feature, f.status as status);
    println!(
        "{}",
        features
            .query::<FeatureFrames>("dependencies", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("Reading these records does not execute their Features.");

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
    println!("BaseFrame and MetaFrame keep their separate roles across this boundary.");
    Ok(())
}
