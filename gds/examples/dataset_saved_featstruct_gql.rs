//! Kernel inspection of structural commitments saved in a Dataset.
//! Run with no arguments for the three-stage fixture, or pass a Dataset directory.
use std::path::PathBuf;

use gds::collections::dataset::{
    core::folder::FrameFolder,
    dsl::functions::graph::{matching, node, outgoing},
    feature::FeatureFrames,
    model::ModelFrames,
};
use gds::gql_return;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = std::env::args_os().nth(1).map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/dataset/dataset_frame_folder")
        },
        PathBuf::from,
    );
    if !dot.join(".frame/frame.parquet").is_file() {
        return Err(format!("{} has no saved .frame manifest", dot.display()).into());
    }
    let folder = FrameFolder::open(dot)?;
    let query = gql_return!(matching(node("parent").with_label("FeatStructNode"), [
        outgoing("edge", node("child")).with_type("key"),
    ]); parent.struct_id as structure, parent.node_id as parent,
        edge.edge_label as attribute, child.node_id as child, child.text_value as text);
    for stage in 0..folder.stage_count()? {
        let model = folder.concept_frames::<ModelFrames>("mf", stage)?;
        let features = folder.concept_frames::<FeatureFrames>("mf", stage)?;
        println!("Stage {stage} Model commitments");
        let result = model.query::<ModelFrames>("seed_and_essence", query.clone(), None)?;
        println!("{}", result.dataframe().dataframe());
        println!("Stage {stage} Feature marks");
        let result = features.query::<FeatureFrames>("marks", query.clone(), None)?;
        println!("{}", result.dataframe().dataframe());
    }
    Ok(())
}
