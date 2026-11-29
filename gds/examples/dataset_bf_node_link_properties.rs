//! Save and reopen a Dataset with Node and Link property tables.
//! Layer: Kernel. Target: empirical adequacy through a verified stage replay.
//! cargo run -p gds --example dataset_bf_node_link_properties

use gds::collections::dataframe::col;
use gds::collections::dataset::{
    core::folder::FrameFolder,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
    Dataset,
};
use gds::{meta_frame, tbl_def};
use std::{env, fs};
use uuid::Uuid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory =
        env::temp_dir().join(format!("organon-baseframe-properties-{}", Uuid::new_v4()));
    fs::create_dir(&directory)?;

    let links = tbl_def!(
        (id: ["ab", "bc"]),
        (source: ["a", "b"]),
        (target: ["b", "c"]),
        (capacity: i64 => [4, 7]),
    )?;
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("model:route-destinations".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        },
        features: { "destination" => col("target") },
        plan: Plan::from_dataset(Dataset::new(links)).project(["destination", "capacity"]),
    }?;
    let stage = {
        let mut materialized = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
        materialized.materialize_link_column()?;
        FrameFolder::open(&directory)?.write_stage(&materialized)?
    };

    let folder = FrameFolder::open(&directory)?;
    folder.verify()?;
    let base = folder.read_base(stage)?;
    let node_column = base.node().column();
    let link_column = base.link().column().ok_or("missing saved Link column")?;
    assert_eq!(node_column.len(), 2);
    assert_eq!(link_column.len(), 2);
    assert!(base
        .path()
        .collect()?
        .dataframe()
        .equals(node_column.dataframe()));

    println!("Dataset saved at {}", folder.path().display());
    println!(
        "bf/node/{stage:04}.properties.parquet\n{}",
        node_column.dataframe().dataframe()
    );
    println!(
        "bf/link/{stage:04}.properties.parquet\n{}",
        link_column.dataframe().dataframe()
    );
    println!("bf/link/{stage:04}.computation.parquet holds the deferred Link computation.");
    println!("bf/path/{stage:04}.plan.parquet replayed the saved Node rows.");
    Ok(())
}
