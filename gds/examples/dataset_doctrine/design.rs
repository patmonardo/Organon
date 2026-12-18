//! Doctrine's small GDSL vocabulary and its component implementations.
use super::*;
use gds::collections::dataframe::{col, lit, pl::NULL, when};
use gds::collections::dataset::{
    core::{FrameFolder, Rows, Table},
    lab::mvc,
    meta_frame::MetaFrame,
    prelude::*,
};
use std::{collections::BTreeSet, fs, path::Path};

pub struct Design<'a> {
    source: &'a str,
    feature: &'a str,
    sorts: Vec<&'a str>,
    fit: bool,
    components: Vec<(&'a str, Vec<&'a str>)>,
}

// Required inputs of the implementations below. The receipt is optional.
fn inputs(name: &str, fit: bool) -> Result<&'static [&'static str]> {
    Ok(match name {
        "Kernel.Form" => &["Doctrine"],
        "Kernel.AppFrame" => &["Kernel.Form"],
        "Agent.Zod" => &["Kernel.Form"],
        "Agent.Model" => &["Agent.Zod", "Kernel.AppFrame"],
        "Agent.Form" | "Agent.Review" => &["Agent.Zod"],
        "Agent.View" => &["Agent.Form"],
        "Agent.Receipt" if fit => &["Agent.Model"],
        "Agent.Controller" => &["Agent.Model", "Agent.View"],
        "Agent.Next" if fit => &["Agent.Controller", "Agent.Review", "Agent.Receipt"],
        "Agent.Next" => &["Agent.Controller", "Agent.Review"],
        _ => return Err(format!("Unsupported Doctrine component {name}").into()),
    })
}

impl<'a> Design<'a> {
    pub fn parse(source: &'a str) -> Result<Self> {
        let program = DatasetToolChain::program_features_from_gdsl_source(source)?;
        let lines: Vec<_> = source
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with("//"))
            .map(|s| s.trim_end_matches(';'))
            .collect();
        if program.program_name != "organon.doctrine"
            || lines.len() != program.features.len()
            || !lines.starts_with(&["module organon.doctrine", "use GDSL", "concept Doctrine"])
        {
            return Err("Expected the Doctrine GDSL module".into());
        }
        let [field, "procedure review", rest @ ..] = &lines[3..] else {
            return Err("Expected one provider declaration followed by review".into());
        };
        let (feature, choices) = field
            .strip_prefix("subfeature ")
            .and_then(|s| s.split_once(".provides: "))
            .ok_or("Expected FEATURE.provides")?;
        let sorts: Vec<_> = choices.split_whitespace().collect();
        let model: Value = serde_json::from_str(MODEL)?;
        if sorts.is_empty()
            || sorts.iter().collect::<BTreeSet<_>>().len() != sorts.len()
            || sorts.iter().any(|s| {
                !model["schema"]["sorts"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(s))
            })
            || !model["features"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["name"] == feature && f["provides"].is_string())
        {
            return Err(
                format!("Unknown provider, duplicate or unsupported sort in {field}").into(),
            );
        }
        let fit = rest.first() == Some(&"procedure fit");
        let rest = if fit { &rest[1..] } else { rest };
        let mut components = Vec::new();
        let mut available = BTreeSet::from(["Doctrine"]);
        for line in rest {
            let (name, rhs) = line
                .strip_prefix("derive ")
                .and_then(|s| s.split_once(" = "))
                .ok_or_else(|| format!("Expected a component derivation, got {line}"))?;
            let providers: Vec<_> = rhs.split_whitespace().collect();
            let required = inputs(name, fit)?;
            if providers.len() != required.len()
                || !required.iter().all(|p| providers.contains(p))
                || providers.iter().any(|p| !available.contains(p))
                || !available.insert(name)
            {
                return Err(format!("Invalid providers or duplicate component in {line}").into());
            }
            components.push((name, providers));
        }
        if !available.contains("Agent.Next") {
            return Err("Missing Next controller binding".into());
        }
        Ok(Self {
            source,
            feature,
            sorts,
            fit,
            components,
        })
    }

    fn propose(&self, sort: &str) -> Result<Value> {
        self.select(serde_json::from_str(MODEL)?, sort)
    }

    fn select(&self, mut model: Value, sort: &str) -> Result<Value> {
        if !self.sorts.contains(&sort) {
            return Err("Undeclared sort".into());
        }
        let target = model["features"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|f| f["name"] == self.feature)
            .ok_or("Missing provider")?;
        target["provides"] = json!(sort);
        Ok(model)
    }

    fn artifact(&self, name: &str) -> Result<String> {
        let paths: &[&str] = match name {
            "Kernel.Form" => return Ok(self.propose(self.sorts[0])?.to_string()),
            "Kernel.AppFrame" => {
                return Ok(run(self.propose(self.sorts[0])?, false)?["review"].to_string())
            }
            "Agent.Zod" => &["data/schema/doctrine.ts"],
            "Agent.Model" => &["model/doctrine.ts"],
            "Agent.Form" => &["graphics/form/doctrine.ts"],
            "Agent.View" => &["view/doctrine.ts"],
            "Agent.Review" => &["graphics/review.tsx"],
            "Agent.Receipt" => &["graphics/receipt.tsx", "(controller)/fit.ts"],
            "Agent.Controller" => &["controller/doctrine.ts"],
            "Agent.Next" => &[
                "layout.tsx",
                "globals.css",
                "(controller)/page.tsx",
                "(controller)/actions.ts",
            ],
            _ => return Err(format!("Missing implementation of {name}").into()),
        };
        let mut files = form_target::shared(name);
        for path in paths {
            let template = match *path {
                "data/schema/doctrine.ts" | "(controller)/page.tsx" => format!("{path}.in"),
                _ => path.to_string(),
            };
            let text = fs::read_to_string(Path::new("components").join(template))?
                .replace("{{sorts}}", &serde_json::to_string(&self.sorts)?)
                .replace("{{feature}}", &json!(self.feature).to_string())
                .replace(
                    "{{importReceipt}}",
                    if self.fit {
                        "import { Receipt } from '@graphics/receipt';"
                    } else {
                        ""
                    },
                )
                .replace(
                    "{{receipt}}",
                    if self.fit {
                        "<Receipt key={sort} sort={sort} />"
                    } else {
                        ""
                    },
                );
            files.insert(format!("app/{path}"), text);
        }
        Ok(serde_json::to_string(&files)?)
    }

    pub fn build(&self, dir: &str, write: bool) -> Result<()> {
        let dir = Path::new(dir);
        let mut artifacts = Vec::new();
        let mut features = Vec::new();
        for (name, providers) in &self.components {
            let text = self.artifact(name)?;
            let ready = providers
                .iter()
                .fold(lit(true), |all, p| all.and(col(*p).is_not_null()));
            features.push(JudgmentInput::contingent(Feature::additive(
                *name,
                when(ready).then(lit(text.clone())).otherwise(lit(NULL)),
            )));
            artifacts.push((*name, text));
        }
        if write {
            let table = Table::new("Doctrine")
                .text("Doctrine", [self.source])
                .build()?;
            let frame = MetaFrame::build(
                mvc::model("Doctrine.Application"),
                None,
                features,
                Plan::from_dataset(Dataset::new(table)).named("compose Doctrine"),
            )?;
            let stage = OculusHandle::new().sml(&frame, &PlanEnv::new(), EvalMode::Fit)?;
            if let Some(r) = stage.admission().refused().first() {
                return Err(format!("{} refused: {}", r.feature, r.ground).into());
            }
            fs::create_dir(dir)?;
            FrameFolder::open(dir)?.write_stage(&stage)?;
        } else if !dir.join(".frame/frame.parquet").is_file() {
            return Err("Missing Doctrine Dataset".into());
        }
        let folder = FrameFolder::open(dir)?;
        folder.verify()?;
        let saved = folder.resume()?;
        let rows = Rows::of("Doctrine", "app", saved.appearance.table());
        if rows.text("Doctrine")? != [self.source] {
            return Err("Doctrine design changed".into());
        }
        for (name, expected) in artifacts {
            let recorded = rows.text(name)?;
            if recorded != [expected] {
                return Err(format!("Stale component {name}").into());
            }
            println!("{name}");
            if name.starts_with("Agent.") {
                let files: std::collections::BTreeMap<String, String> =
                    serde_json::from_str(&recorded[0])?;
                for (path, contents) in files {
                    let file = dir.join(&path);
                    if write {
                        fs::create_dir_all(file.parent().unwrap())?;
                        fs::write(file, contents)?;
                    } else if fs::read_to_string(file)? != contents {
                        return Err(format!("Local edits to {path}").into());
                    }
                    println!("  {path}");
                }
            }
        }
        Ok(())
    }
}

// Runtime operations follow the installed Dataset. Editing a candidate GDSL
// file must never silently change the meaning of a running Form.
pub fn evaluate(sort: &str, fit: bool) -> Result<Value> {
    if !Path::new(".frame/frame.parquet").is_file() {
        return Err("Missing Doctrine Dataset".into());
    }
    let folder = FrameFolder::open(".")?;
    folder.verify()?;
    let saved = folder.resume()?;
    let rows = Rows::of("Doctrine", "app", saved.appearance.table());
    let source = &rows.text("Doctrine")?[0];
    let design = Design::parse(source)?;
    if fit && !design.fit {
        return Err("Fit is not a declared procedure".into());
    }
    let form = serde_json::from_str(&rows.text("Kernel.Form")?[0])?;
    if form != design.propose(design.sorts[0])? {
        return Err("The installed Form differs from the Doctrine model".into());
    }
    let mut response = run(design.select(form, sort)?, fit)?;
    response["design"] = json!(source);
    Ok(response)
}
