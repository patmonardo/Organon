//! The Dataset layer reaches Polars through `collections::dataframe::pl`, never by
//! a `polars::` path. This test keeps it that way, for the Dataset layer and for
//! every example.

use std::path::{Path, PathBuf};

/// The first Polars crate path on `line` (`polars::`, `polars_plan::`, ...), if any.
/// A path that is only the tail of another (`backends::polars::`) does not count,
/// and neither do comment lines.
fn polars_path(line: &str) -> Option<&str> {
    if line.trim_start().starts_with("//") {
        return None;
    }
    line.match_indices("polars").find_map(|(start, _)| {
        let before = line[..start].chars().next_back();
        if before.is_some_and(|c| c == ':' || c == '_' || c.is_alphanumeric()) {
            return None;
        }
        let rest = &line[start + "polars".len()..];
        let suffix_len = if let Some(tail) = rest.strip_prefix('_') {
            1 + tail.chars().take_while(|c| c.is_ascii_lowercase()).count()
        } else {
            0
        };
        rest[suffix_len..]
            .starts_with("::")
            .then(|| &line[start..start + "polars".len() + suffix_len + 2])
    })
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable directory") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn the_scanner_finds_polars_paths_and_ignores_the_rest() {
    assert_eq!(
        polars_path("use polars::prelude::Series;"),
        Some("polars::")
    );
    assert_eq!(
        polars_path("let x: polars_plan::dsl::DslPlan;"),
        Some("polars_plan::")
    );
    assert_eq!(
        polars_path("f(polars::prelude::col(\"a\"))"),
        Some("polars::")
    );
    // Our own backend module is not Polars proper.
    assert_eq!(
        polars_path("use crate::collections::backends::polars::X;"),
        None
    );
    // Names that merely contain the word, and comments, do not count.
    assert_eq!(polars_path("fn polars_backend(&self) {}"), None);
    assert_eq!(polars_path("let supports_polars_lazy = true;"), None);
    assert_eq!(polars_path("/// compiles to `polars::Expr`"), None);
    assert_eq!(
        polars_path("use crate::collections::dataframe::pl::Series;"),
        None
    );
}

#[test]
fn the_dataset_layer_and_the_examples_never_name_polars_by_path() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src/collections/dataset"), &mut files);
    rust_files(&root.join("examples"), &mut files);
    assert!(files.len() > 50, "scanned {} files", files.len());

    let mut offences = Vec::new();
    for file in files {
        // This file quotes Polars paths to test the scanner.
        if file.ends_with("dataset/polars_boundary.rs") {
            continue;
        }
        let source = std::fs::read_to_string(&file).expect("readable source");
        for (index, line) in source.lines().enumerate() {
            if let Some(path) = polars_path(line) {
                let relative = file.strip_prefix(root).unwrap_or(&file);
                offences.push(format!("{}:{}: {path}", relative.display(), index + 1));
            }
        }
    }

    assert!(
        offences.is_empty(),
        "reach Polars through `collections::dataframe::pl` instead:\n{}",
        offences.join("\n")
    );
}
