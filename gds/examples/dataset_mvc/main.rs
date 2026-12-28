//! Kernel and Agent study of conceptual validity. The design, Form Shape
//! and TypeScript are consecutive appearances of one saved Dataset.
mod dashboard;
mod form_target;
mod typescript;

use gds::collections::dataframe::lit;
use gds::collections::dataset::{
    core::{FrameFolder, Rows},
    feature::FeatureFrames,
    lab::mvc::{self, Architecture, Record},
    meta_frame::MetaFrame,
    prelude::*,
};
use serde_json::json;
use std::{collections::BTreeMap, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MVC: &str = include_str!("mvc.gdsl");

fn fit(folder: &FrameFolder, frame: MetaFrame) -> Result<()> {
    let stage = OculusHandle::new().sml(&frame, &PlanEnv::new(), EvalMode::Fit)?;
    let index = folder.write_stage(&stage)?;
    println!(
        "{index}  {}  {}",
        frame.model_anchor(),
        stage.admission().admitted().join(", ")
    );
    if let Some(first) = stage.admission().refused().first() {
        return Err(format!("{} refused: {}", first.feature, first.ground).into());
    }
    Ok(())
}

fn output(name: &str, text: String) -> JudgmentInput {
    JudgmentInput::contingent(Feature::additive(name, lit(text)))
}

fn open(dir: &Path) -> Result<FrameFolder> {
    if !dir.join(".frame/frame.parquet").is_file() {
        return Err("No saved MVC Dataset here".into());
    }
    Ok(FrameFolder::open(dir)?)
}

fn init(dir: &Path, source: &str) -> Result<()> {
    let language = Architecture::parse(source)?.language()?;
    fs::create_dir(dir)?;
    fit(&FrameFolder::open(dir)?, language)?;
    inspect(dir)
}

fn form_shape(record: &Record) -> serde_json::Value {
    let shape = record.shape();
    let declarations: Vec<_> = record
        .fields
        .iter()
        .map(|field| {
            let optional = if shape.optional_fields.contains(&field.id) {
                "?"
            } else {
                ""
            };
            format!(
                "{}{optional}: {}",
                field.id, shape.type_constraints[&field.id]
            )
        })
        .collect();
    json!({
        "required_fields": shape.required_fields, "optional_fields": shape.optional_fields,
        "type_constraints": BTreeMap::from_iter(shape.type_constraints),
        "validation_rules": BTreeMap::from_iter(shape.validation_rules),
        "features": declarations,
    })
}

fn generate(language: &Architecture, source: &str, dir: &Path, emit: bool) -> Result<()> {
    let design = mvc::prepare(language, source)?;
    fs::create_dir(dir)?;
    let folder = FrameFolder::open(dir)?;
    fit(&folder, design)?;

    if !language.components.iter().any(|c| c == "Kernel.Form") {
        return Err("This architecture does not provide Kernel.Form".into());
    }
    let record = Record::from_design(&folder)?;
    let shape = form_shape(&record);
    fit(
        &folder,
        folder.resume()?.then(
            mvc::model("MVC.Form"),
            vec![
                output("record", serde_json::to_string(&record)?),
                output("shape", shape.to_string()),
            ],
            |plan| plan.named("build business Form"),
        )?,
    )?;

    if !emit {
        return inspect(dir);
    }
    let form = folder.resume()?;
    let rows = Rows::of("MVC", "form", form.appearance.table());
    let saved: Record = serde_json::from_str(&rows.text("record")?[0])?;
    if rows.text("shape")? != [form_shape(&saved).to_string()] {
        return Err("The saved Form Shape disagrees with the record".into());
    }
    let components =
        typescript::render(&saved, &language.components, typescript::Target::Standalone)?;
    let artifacts = components
        .iter()
        .map(|(name, files)| Ok(language.artifact(name, serde_json::to_string(files)?)))
        .collect::<Result<Vec<_>>>()?;
    fit(
        &folder,
        form.then(mvc::model("MVC.TypeScript"), artifacts, |plan| {
            plan.named("generate Dashboard components")
        })?,
    )?;

    folder.verify()?;
    let emitted = folder.read_appearance(2)?;
    let rows = Rows::of("MVC", "TypeScript", &emitted);
    for (component, expected) in components {
        let files: typescript::Files = serde_json::from_str(&rows.text(&component)?[0])?;
        if files != expected {
            return Err(format!("Unexpected artifacts for {component}").into());
        }
        for (path, content) in files {
            let file = dir.join(path);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, content)?;
        }
    }
    inspect(dir)
}

fn inspect(dir: &Path) -> Result<()> {
    let folder = open(dir)?;
    folder.verify()?;
    println!("Verified Dataset in {}", dir.display());
    for stage in 0..folder.stage_count()? {
        let model = folder.read_model(stage)?;
        let features: FeatureFrames = folder.read_concept("mf", stage)?;
        let data = folder.read_appearance(stage)?;
        let rows = Rows::of("MVC", "appearance", &data);
        println!("{stage}  {}", model.spec.id.0);
        if model.spec.id.0 == "MVC" {
            println!("{}", serde_json::to_string_pretty(&model.schema)?);
        }
        for feature in features.features {
            let providers: Vec<_> = features
                .dependencies
                .above(&feature.name)
                .cloned()
                .collect();
            let detail = feature
                .ground
                .or_else(|| feature.featstruct.as_ref().map(format_featstruct));
            print!("  {}  {}", feature.name, feature.status);
            if let Some(detail) = detail {
                print!("  {detail}");
            }
            if !providers.is_empty() {
                print!("  depends on {}", providers.join(", "));
            }
            println!();
        }
        if model.spec.id.0 == "MVC.Form" {
            println!("{}", rows.text("shape")?[0]);
        }
        if model.spec.id.0 == "MVC.Application" {
            dashboard::verify(&folder, dir, false)?;
        }
        if model.spec.id.0 == "MVC.TypeScript" {
            let architecture = Architecture::parse(&rows.text("architecture")?[0])?;
            let saved: Record = serde_json::from_str(&rows.text("record")?[0])?;
            for (name, expected) in typescript::render(
                &saved,
                &architecture.components,
                typescript::Target::Standalone,
            )? {
                let files: typescript::Files = serde_json::from_str(&rows.text(&name)?[0])?;
                if expected != files {
                    return Err(format!("{name} differs from the current generator").into());
                }
                for (path, content) in files {
                    if fs::read_to_string(dir.join(&path))? != content {
                        return Err(format!("{path} differs from the recorded TypeScript").into());
                    }
                    println!("  {name}  {path}");
                }
            }
            println!("All Dashboard files match the recorded components.");
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, dir] if flag == "--verify-installed" => form_target::verify_installed(Path::new(dir), "MVC.Application"),
        [flag, dir] if flag == "--verify-standalone" => form_target::verify_installed(Path::new(dir), "MVC.TypeScript"),
        [flag, language, contact, source, dir] if flag == "--dashboard" => {
            let language = Architecture::read(&open(Path::new(language))?)?;
            dashboard::compose(&language, &fs::read_to_string(contact)?, &fs::read_to_string(source)?, Path::new(dir))
        }
        [flag, dir, contact, source] if flag == "--check-dashboard" => {
            let dir = Path::new(dir);
            let folder = open(dir)?;
            if folder.stage_count()? != 4 || folder.read_model(3)?.spec.id.0 != "MVC.Application" {
                return Err("Expected a complete Dashboard Dataset".into());
            }
            let data = folder.read_appearance(3)?;
            let rows = Rows::of("MVC", "app", &data);
            if rows.text("architecture")? != [MVC] || rows.text("gdsl")? != [fs::read_to_string(contact)?]
                || rows.text("dashboard_gdsl")? != [fs::read_to_string(source)?] {
                return Err("Saved Dashboard design differs. Run pnpm preview for a fresh generation.".into());
            }
            inspect(dir)
        }
        [flag, dir] if flag == "--inspect" => inspect(Path::new(dir)),
        [flag, dir, source, design @ ..] if flag == "--inspect" && design.len() <= 1 => {
            let folder = open(Path::new(dir))?;
            let program = folder.read_appearance(0)?;
            let architecture = match design.first() {
                Some(path) => fs::read_to_string(path)?,
                None => MVC.to_owned(),
            };
            if Rows::of("MVC", "program", &program).text("architecture")? != [architecture] {
                return Err("Saved Dashboard architecture differs from mvc.gdsl".into());
            }
            if folder.stage_count()? != 3 ||
                Rows::of("MVC", "program", &program).text("gdsl")? != [fs::read_to_string(source)?] {
                return Err("Expected the complete TypeScript Dataset for this GDSL source".into());
            }
            inspect(Path::new(dir))
        }
        [flag, dir] if flag == "--init" => init(Path::new(dir), MVC),
        [flag, dir, architecture] if flag == "--init" => init(Path::new(dir), &fs::read_to_string(architecture)?),
        [flag, language, source, dir] if matches!(flag.as_str(), "--form" | "--generate") => {
            let schema = Architecture::read(&open(Path::new(language))?)?;
            generate(&schema, &fs::read_to_string(source)?, Path::new(dir), flag == "--generate")
        }
        _ => Err("Use --dashboard <language-dir> <contact.gdsl> <dashboard.gdsl> <new-dir>, --check-dashboard <dir> <contact.gdsl> <dashboard.gdsl>, --init <dir> [mvc.gdsl], --inspect <dir> [file.gdsl [mvc.gdsl]], or --form / --generate <language-dir> <file.gdsl> <new-dir>".into()),
    }
}

#[cfg(test)]
mod tests;
