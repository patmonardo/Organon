//! Composition extends the Contact study. Reopen the admitted design before
//! projection and record each component's source before writing any files.
use super::*;
use typescript::Files;
mod business;
mod design;
mod gallery;
mod render;
mod study;

pub fn compose(language: &Architecture, contact: &str, source: &str, dir: &Path) -> Result<()> {
    generate(language, contact, dir, false)?;
    let folder = open(dir)?;
    fit(&folder, design::prepare(&folder, language, source)?)?;
    let app = folder.resume()?;
    let rows = Rows::of("MVC", "app", app.appearance.table());
    let sources = project(&rows)?;
    let design: design::Design = serde_json::from_str(&rows.text("composition")?[0])?;
    let marks = sources
        .into_iter()
        .map(|(name, files)| {
            let text = serde_json::to_string(&files)?;
            Ok(if let Some(inputs) = design.targets.get(&name) {
                design::derived(&name, inputs, text)
            } else {
                language.artifact(&name, text)
            })
        })
        .collect::<Result<Vec<_>>>()?;
    fit(
        &folder,
        app.then(mvc::model("MVC.Application"), marks, |p| {
            p.named("specialize the original Dashboard business components")
        })?,
    )?;
    verify(&folder, dir, true)?;
    inspect(dir)
}

fn project(rows: &Rows<'_>) -> Result<BTreeMap<String, Files>> {
    if rows.len() != 1 {
        return Err("Expected one admitted Dashboard design".into());
    }
    let language = Architecture::parse(&rows.text("architecture")?[0])?;
    let record: Record = serde_json::from_str(&rows.text("record")?[0])?;
    let design: design::Design = serde_json::from_str(&rows.text("composition")?[0])?;
    if record.module != "business.contacts"
        || record.concept != "Contact"
        || !record.fields.iter().any(|f| f.id == "email")
    {
        return Err("The business dashboard requires business.contacts with Contact.email".into());
    }
    let mut components =
        typescript::render(&record, &language.components, typescript::Target::Dashboard)?
            .into_iter()
            .collect();
    let spec: serde_json::Value = serde_json::from_str(&rows.text("Business")?[0])?;
    if spec != business::specification(&design) {
        return Err("Business specification differs from the admitted composition".into());
    }
    render::extend(&mut components, &design, &spec)?;
    if let Some(providers) = design.targets.get("Agent.Gallery") {
        let selection: Vec<String> = serde_json::from_str(&rows.text("Gallery")?[0])?;
        if selection != design.gallery {
            return Err("Gallery differs from the admitted composition".into());
        }
        let files = gallery::pages(&selection, providers, &components)?;
        components.insert("Agent.Gallery".into(), files);
    }
    if let Some(files) = components.get_mut("Agent.Study") {
        let sources = json!({
            "mvc.gdsl":rows.text("architecture")?[0],
            "contact.gdsl":rows.text("gdsl")?[0],
            "dashboard.gdsl":rows.text("dashboard_gdsl")?[0],
        });
        files.insert(
            "app/data/design.json".into(),
            serde_json::to_string_pretty(&sources)?,
        );
        files.insert("app/(controller)/dashboard/schema/route.ts".into(),
            "import { business } from '@data/business-program';\nexport function GET() { return Response.json(business); }\n".into());
    }
    Ok(components)
}

pub fn verify(folder: &FrameFolder, dir: &Path, write: bool) -> Result<()> {
    folder.verify()?;
    let data = folder.read_appearance(3)?;
    let rows = Rows::of("MVC", "app", &data);
    let mut paths = std::collections::BTreeSet::new();
    for (name, expected) in project(&rows)? {
        let files: Files = serde_json::from_str(&rows.text(&name)?[0])?;
        if files != expected {
            return Err(format!("{name} differs from the current Dashboard generator").into());
        }
        for (path, text) in files {
            if !paths.insert(path.clone()) {
                return Err(format!("Duplicate output {path}").into());
            }
            let file = dir.join(&path);
            if write {
                fs::create_dir_all(file.parent().unwrap())?;
                fs::write(file, text)?;
            } else {
                if fs::read_to_string(file)? != text {
                    return Err(format!("{path} differs from the recorded Dashboard source").into());
                }
                println!("  {name}  {path}");
            }
        }
    }
    if !write {
        println!("{} Dashboard files verified.", paths.len());
    }
    Ok(())
}
