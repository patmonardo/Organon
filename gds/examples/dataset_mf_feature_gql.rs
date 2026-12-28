//! Inspect Feature decisions, dependencies, and marks through GQL.
//! Layer: Kernel. Target: conceptual validity and empirical replay agreement.
//! cargo run -p gds --example dataset_mf_feature_gql
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::gql_ir::AstNode,
    core::{
        folder::FrameFolder,
        frame::ConceptDriver,
    },
    dsl::functions::graph::{matching, node, outgoing},
    feature::{
        featstruct::{FeatDict, FeatStruct, FeatValue},
        Feature, FeatureFrames,
    },
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
    BaseFrame, Dataset,
};
use gds::{gql_return, tbl_def};

fn inspect(
    query_feature: impl Fn(&str, AstNode) -> Result<BaseFrame, Box<dyn std::error::Error>>,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let decisions = gql_return!(matching(node("f").with_label("Feature"), []);
        f.name as feature, f.modality as modality, f.subject as subject,
        f.status as decision, f.ground as ground);
    let dependencies = gql_return!(matching(node("reader").with_label("Feature"), [
        outgoing("r", node("provider").with_label("Feature")).with_type("DEPENDS_ON"),
    ]); reader.name as reader, provider.name as provider, reader.status as decision);
    let marks = gql_return!(matching(node("parent").with_label("FeatStructNode"), [
        outgoing("r", node("value").with_label("FeatStructNode")).with_type("key"),
    ]); parent.featstruct_id as feature, r.edge_label as attribute,
        value.kind as kind, value.text_value as value);
    let mut fingerprints = Vec::new();
    for (title, view, query) in [
        ("Feature decisions", "dependencies", decisions),
        (
            "Dependencies: reader to provider",
            "dependencies",
            dependencies,
        ),
        (
            "Mark attributes: structure owner identifies the Feature",
            "marks",
            marks,
        ),
    ] {
        let result = query_feature(view, query)?;
        println!("{title}:\n{}", result.dataframe().dataframe());
        fingerprints.push(result.fingerprint());
    }
    Ok(fingerprints)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("1. Feature operations and marks participate in a MetaFrame Plan.\n");
    let source = Dataset::new(tbl_def!((text: ["café", "judgment"]))?);
    let unit = FeatStruct::Dict(FeatDict::from([(
        "unit".into(),
        FeatValue::text("characters"),
    )]));
    let meta = MetaFrame::build(
        ModelSpec {
            id: ModelId("example.feature-gql".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![
            JudgmentInput::optional(
                Feature::additive("chars", col("text").str().len_chars()),
                unit.clone(),
            ),
            JudgmentInput::contingent(Feature::additive("long", col("chars").gt(lit(7u32)))),
            JudgmentInput::optional(
                Feature::additive("missing", col("absent").str().len_chars()),
                unit,
            ),
        ],
        Plan::from_dataset(source).named("inspect-features"),
    )?
    .with_schema(MeaningSchema::new().atoms("unit", ["characters"]));
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("Appearance:\n{}", stage.appearance().table().dataframe());
    println!("chars is admitted, long reads chars, and missing cannot resolve its input column.");
    for refusal in stage.admission().refused() {
        println!(
            "  {} — {}: {}",
            refusal.feature,
            refusal.reason.as_str(),
            refusal.ground
        );
    }
    println!("The mark is supplied Model-level content; it is not inferred from the expression.\n");

    println!("2. Feature owns four Object Frames for this stage.");
    let frames = FeatureFrames::from_materialization(&stage).frames()?;
    for (name, base) in frames.bases() {
        println!("  {name}: {} row(s)", base.row_count());
    }
    println!("\n3. Query the Feature Component's two graph views in memory.");
    let before = frames.fingerprint();
    let live = inspect(|view, query| Ok(frames.query::<FeatureFrames>(view, query, None)?))?;
    assert_eq!(before, frames.fingerprint());
    println!("The dependency view includes isolated Features and refusal grounds.");
    println!("The marks view contains structural occurrences; its owner is the Feature name.");
    println!("These views record decisions and structure, not executable Feature expressions.\n");

    println!("4. Save and reopen the stage through the Feature Component driver.");
    let path = std::env::temp_dir().join(format!("organon-feature-gql-{}", uuid::Uuid::new_v4()));
    let folder = FrameFolder::open(&path)?;
    let slot = folder.write_stage(&stage)?;
    drop(folder);
    let folder = FrameFolder::open(&path)?;
    folder.verify()?;
    let reopened = inspect(|view, query| {
        Ok(folder.query_concept::<FeatureFrames>("mf", slot, view, query, None)?)
    })?;
    assert_eq!(
        live, reopened,
        "Feature query results changed after reopening"
    );
    println!("The three query results match after reopening; folder verification passed.");
    println!("Saved stage: {}", path.display());
    Ok(())
}
