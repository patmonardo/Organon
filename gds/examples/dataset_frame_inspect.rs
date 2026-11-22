//! Inspect any saved Dataset dot without running a new stage.
//!
//! Run with `cargo run -p gds --example dataset_frame_inspect -- <dot-path>`.

use gds::collections::dataset::core::folder::FrameFolder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = std::env::args()
        .nth(1)
        .ok_or("usage: dataset_frame_inspect <dot-path>")?;
    let dot = std::path::Path::new(&dot);
    if !dot.join(".frame/frame.parquet").is_file() {
        return Err(format!("{} has no saved .frame manifest", dot.display()).into());
    }
    let folder = FrameFolder::open(dot)?;
    println!("{}", folder.inspect()?);
    for stage in 0..folder.stage_count()? {
        let base = folder.read_base(stage)?;
        println!("Stage {stage} BaseFrame");
        println!(
            "  Node: {} rows, {:?}",
            base.node().row_count(),
            base.node().column_names()
        );
        println!("  Link: {:?}", base.link().lazyframe().plan().kinds());
        println!("  Path: {:?}", base.path().plan().kinds());
    }
    Ok(())
}
