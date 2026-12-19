//! Map the Model UI sources into the Agent components that own them.
//! The SDK and generated apps resolve @graphics against their own source tree.
use std::collections::BTreeMap;

pub fn shared(component: &str) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    macro_rules! original {
        ($($path:literal),+) => {{ $(
            files.insert(concat!("app/", $path).into(),
                include_str!(concat!("../../../model/dashboard/app/", $path)).into());
        )+ }};
    }
    macro_rules! ui {
        ($($src:literal => $dest:literal),+ $(,)?) => {{ $(
            files.insert(concat!("app/graphics/", $dest).into(),
                include_str!(concat!("../../../model/src/", $src)).into());
        )+ }};
    }
    match component {
        "Agent.Zod" => original!("data/schema/base.ts"),
        "Agent.Form" => {
            ui!(
                "ui/components/theme/theme.css" => "style/theme.css",
                "schema/graphics/form.ts" => "schema/form.ts",
                "ui/components/form/record.tsx" => "form/record.tsx",
                "ui/components/adapter/jsx.tsx" => "adapter/jsx.tsx",
            );
            original!(
                "graphics/form/form.ts",
                "graphics/adapter/index.ts",
                "graphics/adapter/json.ts",
                "graphics/adapter/html.ts",
                "graphics/adapter/xml.ts"
            );
        }
        "Agent.Table" => ui!(
            "schema/graphics/table.ts" => "schema/table.ts",
            "schema/graphics/button.ts" => "schema/button.ts",
            "ui/components/table/base.tsx" => "table/table.tsx",
            "ui/components/table/adapter.tsx" => "table/adapter.tsx",
            "ui/components/table/renderer.tsx" => "table/renderer.tsx",
            "ui/components/search/input.tsx" => "search/search.tsx",
            "ui/components/list/pages.tsx" => "list/pagination.tsx",
            "ui/components/button/renderer.tsx" => "button/renderer.tsx",
        ),
        "Agent.Navigation" => ui!(
            "schema/graphics/link.ts" => "schema/link.ts",
            "schema/graphics/list.ts" => "schema/list.ts",
            "ui/components/list/link.tsx" => "list/link.tsx",
            "ui/components/list/items.tsx" => "list/items.tsx",
            "ui/components/list/interactive.tsx" => "list/list.tsx",
            "ui/components/list/render.tsx" => "list/render.tsx",
        ),
        "Agent.Customers" => ui!(
            "schema/graphics/image.ts" => "schema/image.ts",
            "ui/components/image/renderer.tsx" => "image/renderer.tsx",
        ),
        "Agent.Overview" => ui!("ui/components/card/summary.tsx" => "card/card.tsx"),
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
