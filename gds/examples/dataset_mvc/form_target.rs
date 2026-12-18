//! Original Dashboard components shared by the business and Doctrine targets.
use std::collections::BTreeMap;

pub fn shared(component: &str) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    macro_rules! original {
        ($($path:literal),+) => {{ $(
            files.insert(concat!("app/", $path).into(),
                include_str!(concat!("../../../model/dashboard/app/", $path)).into());
        )+ }};
    }
    match component {
        "Agent.Zod" => original!("data/schema/base.ts"),
        "Agent.Form" => original!(
            "graphics/style/theme.css",
            "graphics/schema/form.ts",
            "graphics/form/form.ts",
            "graphics/form/record.tsx",
            "graphics/adapter/index.ts",
            "graphics/adapter/jsx.tsx",
            "graphics/adapter/json.ts",
            "graphics/adapter/html.ts",
            "graphics/adapter/xml.ts"
        ),
        "Agent.View" => original!("view/form.ts"),
        "Agent.Controller" => original!("controller/record.ts"),
        _ => {}
    }
    files
}

// Compare with the installed Dataset before regeneration, independently of
// revisions to the design or templates. Only the generated Agent files matter.
pub fn verify_installed(dir: &std::path::Path, expected: &str) -> super::Result<()> {
    use gds::collections::dataset::{
        core::{FrameFolder, Rows},
        feature::FeatureFrames,
    };
    if !dir.join(".frame/frame.parquet").is_file() {
        return Err("Missing installed Dataset".into());
    }
    let folder = FrameFolder::open(dir)?;
    folder.verify()?;
    let (stage, namespace) = match expected {
        "MVC.TypeScript" => (2, "MVC"),
        "MVC.Application" => (3, "MVC"),
        "Doctrine.Application" => (0, "Doctrine"),
        _ => return Err("Unknown application target".into()),
    };
    if folder.stage_count()? != stage + 1 || folder.read_model(stage)?.spec.id.0 != expected {
        return Err(format!("Expected a complete {expected} Dataset").into());
    }
    let data = folder.read_appearance(stage)?;
    let rows = Rows::of(namespace, "app", &data);
    let targets: FeatureFrames = folder.read_concept("mf", stage)?;
    let mut recorded = std::collections::BTreeSet::new();
    for target in targets.features {
        if !target.name.starts_with("Agent.") {
            continue;
        }
        let values = rows.text(&target.name)?;
        let files: BTreeMap<String, String> =
            serde_json::from_str(values.first().ok_or("Missing component record")?)?;
        for (path, text) in files {
            recorded.insert(dir.join(&path));
            if std::fs::read_to_string(dir.join(&path))? != text {
                return Err(
                    format!("Local edits to {path}. Preserve them before regenerating.").into(),
                );
            }
        }
    }
    // A hand-written file has no row in the Dataset. Keep it in place too.
    let mut directories = vec![dir.join("app")];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                directories.push(entry.path());
            } else if !kind.is_file() || !recorded.contains(&entry.path()) {
                return Err(format!("Unrecorded or linked file {}", entry.path().display()).into());
            }
        }
    }
    Ok(())
}
