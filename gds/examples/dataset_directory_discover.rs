//! Discover the saved Directory's table schemas. Run directly in VS Code or use
//! cargo run -p gds --example dataset_directory_discover
//! Append `-- /path/to/directory` to read another Dataset.
use gds::collections::dataset::{
    core::{FrameFolder, Rows},
    directory,
};
use std::{env, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = env::args_os()
        .nth(1)
        .or_else(|| env::var_os("ORGANON_DIRECTORY").filter(|path| !path.is_empty()))
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".local/share/organon/directory")))
        .ok_or(
            "Cannot locate the home directory. Supply a Dataset folder or set ORGANON_DIRECTORY.",
        )?;
    eprintln!("Reading {}", folder.join(".frame").display());
    let base = FrameFolder::open_existing(&folder)?.load_base()?;

    // Each declaration supplies its own path. A primitive type has no table to inspect.
    let declarations = directory::schemas(&base)?;
    let rows = Rows::of_base("Directory", "schemas", &declarations);
    let paths = rows.text("path")?;
    let forms = rows.text("form")?;

    for (path, form) in paths.into_iter().zip(forms) {
        if form == "object" {
            let schema = directory::schema(&base, &path)?;
            println!("{path} {{");
            for (name, dtype) in schema.columns() {
                println!("    {name}: {dtype:?},");
            }
            println!("}}");
        }
    }
    Ok(())
}
