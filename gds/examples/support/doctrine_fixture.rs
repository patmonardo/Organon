//! Each BaseFrame lesson owns one JSON recording. Reading a lesson is read-only.
use std::{error::Error, fs, path::Path};

pub fn record(value: serde_json::Value) -> Result<(), Box<dyn Error>> {
    if std::env::args().any(|arg| arg == "--record") {
        let directory =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/collections/dataset/baseframe");
        fs::create_dir_all(&directory)?;
        let file = directory.join(concat!(env!("CARGO_CRATE_NAME"), ".json"));
        fs::write(&file, serde_json::to_string_pretty(&value)? + "\n")?;
        println!("Recorded {}", file.display());
    }
    Ok(())
}
