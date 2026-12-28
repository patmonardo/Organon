//! Write the Directory Dataset once. Pinakes opens the same folder read-only.
//! cargo run -p gds --example dataset_directory -- /path/to/directory
use gds::collections::dataset::{core::FrameFolder, directory};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Supply a Dataset folder")?,
    );
    if dot.join(".frame").exists() {
        return Err("This Dataset already exists. Supply a new folder.".into());
    }
    let base = directory::build()?;
    FrameFolder::open(&dot)?.store_base(&base)?;
    let saved = FrameFolder::open_existing(&dot)?;
    let base = saved.load_base()?;
    println!(
        "{} · {} nodes · {} schemas · {} stages",
        saved.path().display(),
        base.row_count(),
        directory::schemas(&base)?.row_count(),
        saved.stage_count()?,
    );
    Ok(())
}
