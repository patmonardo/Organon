//! Inspect the saved stage records and Parquet tables of a Dataset.
//!
//! Run with `cargo run -p gds --example dataset_dsl_frame_inspect` for the fixture.
//! Pass `-- <dot-path>` to inspect another directory containing a saved .frame.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use gds::collections::{dataset::core::folder::FrameFolder, io::parquet};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = std::env::args_os().nth(1).map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/dataset/dataset_logic_frame_folder")
        },
        PathBuf::from,
    );
    if !dot.join(".frame/frame.parquet").is_file() {
        return Err(format!("{} has no saved .frame manifest", dot.display()).into());
    }
    let folder = FrameFolder::open(&dot)?;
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
    println!("\nSaved DataFrames (paths relative to .frame)");
    print_saved_tables(folder.path(), folder.path())?;
    Ok(())
}

fn print_saved_tables(root: &Path, directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, io::Error>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            print_saved_tables(root, &path)?;
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "parquet") {
            let name = path.strip_prefix(root)?;
            let table = parquet::read_table(&path)
                .map_err(|error| format!("could not read {}: {error}", path.display()))?;
            println!("\n{}\n{}", name.display(), table.dataframe());
        }
    }
    Ok(())
}
