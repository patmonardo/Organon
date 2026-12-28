//! Oculus · How does the Directory describe a Field?
//! cargo run -p gds --example dataset_directory
use gds::collections::dataset::{
    core::{FrameFolder, Rows},
    directory,
};
use std::{env, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dataset = env::args_os().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        let fixture = env!("CARGO_CRATE_NAME").replacen('_', "/", 1);
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(fixture)
    });

    // Give the Directory a persistent BaseFrame. Never replace an existing one.
    if !dataset.join(".frame").try_exists()? {
        FrameFolder::open(&dataset)?.store_base(&directory::build()?)?;
    }

    // Ask the saved graph itself. Follow Schema → HAS_FIELD → Field → OF_TYPE → Schema.
    let folder = FrameFolder::open_existing(&dataset)?;
    let base = folder.load_base()?;
    let answer = directory::fields(&base, "/schemas/Field")?;
    let rows = Rows::of_base("Directory", "fields", &answer);
    let names = rows.text("field")?;
    let types = rows.text("type_id")?;
    let positions = rows.opt_i64("position")?;
    println!("{}\n/schemas/Field", folder.path().display());
    for ((position, name), ty) in positions.iter().zip(&names).zip(&types) {
        println!(
            "  {}  {name}  {ty}",
            position.ok_or("missing field position")?
        );
    }

    // The Field named 'position' has a position of its own.
    assert_eq!(names, ["id", "name", "position"]);
    assert_eq!(positions, [Some(0), Some(1), Some(2)]);
    assert_eq!(
        types,
        ["/schemas/String", "/schemas/String", "/schemas/Int"]
    );

    // Realize the query again through its Path and compare the whole Node.
    let replay = answer.path().collect()?;
    assert!(replay.dataframe().equals(answer.node().dataframe()));
    println!(
        "Path replay reproduced all {} fields in order.",
        names.len()
    );
    Ok(())
}
