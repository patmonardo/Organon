//! Walk through Features, their computed values, their Object Frames and GQL view.
//! cargo run -p gds --example dataset_mf_feature_frames
//! The example explains the current executable Feature; it does not define the
//! wider algebraic/logical doctrine. Tests live with the implementations.
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::dsl::functions::graph::{gql_col, matching, node, outgoing};
use gds::collections::dataset::{
    core::frame::ConceptDriver,
    feature::FeatureFrames,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
    Dataset,
};
use gds::{gql_return, meta_frame, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = Dataset::new(tbl_def!((token: ["concept", "judgment"]))?);
    println!("1. Start with a Dataset: two observations, with a token column.\n");
    println!("{}", source.table().dataframe());

    println!("2. Author two Features.\n");
    println!("Here a Feature names an ordered collection of operations.");
    println!("An additive Feature adds a named column by evaluating an expression:");
    println!("  chars := len_chars(token)");
    println!("  long  := chars > 7\n");
    println!("For each row, chars produces a character count; long produces a Boolean.");
    println!("The Feature names the operation. Each row receives its resulting value.");
    println!("These definitions are deferred; authoring them has not computed the columns.\n");
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("example.component-frames".into()), kind: ModelKind::FeatureModel,
            input: ModelView::Features, output: ModelView::Features, description: None,
        },
        features: {
            "chars" => col("token").str().len_chars(),
            "long" => col("chars").gt(lit(7u32)),
        },
        plan: Plan::from_dataset(source),
    }?;
    for marked in &meta.essence().features {
        println!(
            "  Feature {:?}: {} operation(s), modality {:?}",
            marked.feature.name(),
            marked.feature.operations().len(),
            marked.modality
        );
    }
    println!(
        "\nThe dependency inferred from the expressions is {:?}.",
        meta.dependencies().dag().edges()
    );
    println!("long reads chars, which the chars Feature supplies.\n");

    println!("3. Materialize the MetaFrame: the Plan checks admission and runs the work.\n");
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("Admitted Features: {:?}\n", stage.admission().admitted());
    println!("{}", stage.appearance().table().dataframe());
    println!("concept has 7 characters, so long is false; judgment has 8, so long is true.\n");

    println!("4. Ask Feature's adapter for its Object Frames.\n");
    let component = FeatureFrames::from_materialization(&stage);
    let frames = component.frames()?;
    for (name, base) in frames.bases() {
        println!("  {name}: {} row(s), held in a BaseFrame", base.row_count());
    }
    println!("\nfeatures records the operations' names and admission outcomes.");
    println!("dependencies records which Feature uses which earlier result.");
    println!("featstruct_nodes and featstruct_edges hold FeatStruct constraints when supplied;");
    println!("they are empty here because we supplied no structural marks.\n");

    println!("5. Feature's driver exposes a graph view of those same Frames.\n");
    let graph = FeatureFrames::graph_sources(&frames, "dependencies")?.collect_graph()?;
    println!("The graph Nodes represent Features:");
    println!(
        "{}",
        graph
            .nodes()
            .select_columns(&["id", "label", "status"])?
            .dataframe()
    );
    println!("The graph Links represent dependencies:");
    println!(
        "{}",
        graph
            .links()
            .select_columns(&["source", "kind", "target"])?
            .dataframe()
    );
    println!("The graph describes the operations and their relation.");
    println!("Their per-token values remain in the materialized Dataset shown above.\n");

    println!("6. Query that view through the shared Frame API.\n");
    println!("  MATCH (f:Feature)-[:DEPENDS_ON]->(dependency:Feature)");
    println!("  WHERE f.status = 'admitted'");
    println!("  RETURN f.name, dependency.name, f.status\n");
    let query = matching(
        node("f").with_label("Feature"),
        [outgoing("r", node("dependency").with_label("Feature")).with_type("DEPENDS_ON")],
    )
    .where_expr(gql_col("f", "status").eq(lit("admitted")));
    let query = gql_return!(query;
        feature = gql_col("f", "name"),
        depends_on = gql_col("dependency", "name"),
        status = gql_col("f", "status"),
    );
    // Same shared Frame API; Feature's driver defines what this view means.
    let result = frames.query::<FeatureFrames>("dependencies", query, None)?;
    println!("{}", result.dataframe().dataframe());
    println!("This answers which admitted Feature consumes another Feature's output.\n");

    println!("7. Reconstruct the Component's Object container from its Frames.\n");
    let restored = FeatureFrames::from_frames(&frames)?;
    println!(
        "Reconstructed Feature entries: {:?}",
        restored
            .features
            .iter()
            .map(|feature| feature.name.as_str())
            .collect::<Vec<_>>()
    );
    println!(
        "Reconstructed dependencies: {:?}",
        restored.dependencies.edges()
    );
    println!("The adapter checks its schemas and domain rules during reconstruction.");
    println!("This restores the Object container's records, not an executable MetaFrame.");
    println!("Everything in this walkthrough happened in memory; no folder was opened.");
    Ok(())
}
