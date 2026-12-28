//! Populate a saved Organon Directory from its own declarations and the Rust
//! sources of the nine Oculus Components. Never replace the Directory graph.
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::api::{BaseFrame, gql_return, matching, node},
    core::{ConceptDriver, FrameFolder, Rows, idea::OCULUS},
    corpus::{Corpus, CorpusFrames},
    directory,
    feature::{FeatStruct, FeatValue, Feature, FeatureFrames},
    language::{CorpusSelection, LanguageFrames, LanguageModule, RegexpTokenizer},
    logic::{Logic, LogicFrames},
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelFrames, ModelSpec, SeedForce},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv, PlanFrames},
};
use std::path::{Path, PathBuf};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

type SavedMeta = (ModelFrames, FeatureFrames, PlanFrames);

fn classify(graph: &BaseFrame) -> Result<SavedMeta> {
    let id = "/schemas/Schema";
    directory::schema(graph, id)?;
    let declarations = directory::schemas(graph)?;
    let rows = Rows::of_base("Directory", "schemas", &declarations);
    let forms = rows.text("form")?;
    let count = forms.len();
    let expected = forms.iter().filter(|v| v.as_str() == "object").count();
    let form = MeaningSchema::new().atoms("form", forms);
    let table = FeatStruct::dict([("form".into(), FeatValue::text("object"))].into());
    let spec = ModelSpec {
        description: Some("Select table schemas in the Directory and classify their column and storage requirements.".into()),
        ..ModelSpec::features(id)
    };
    let table_test = JudgmentInput::optional(
        Feature::additive("is_table", col("form").eq(lit("object"))),
        table.clone(),
    )
    .of_each_row();
    let flag = |name: &str, column: &str, value: bool| {
        JudgmentInput::contingent(Feature::additive(
            name,
            col("is_table").and(col(column).eq(lit(value))),
        ))
    };
    let plan = Plan::from_base(declarations)
        .named("directory.table_schemas")
        .select_where("is_table")
        .project([
            "path",
            "name",
            "form",
            "is_open_table",
            "is_optional_table",
            "is_required_table",
        ]);
    println!("Schema · {expected} table schemas from {count} declarations");
    fit(
        MetaFrame::build(
            spec,
            Some(table),
            vec![
                table_test,
                flag("is_open_table", "open", true),
                flag("is_optional_table", "optional", true),
                flag("is_required_table", "optional", false),
            ],
            plan,
        )?
        .with_seed_force(SeedForce::Focus)
        .with_schema(form),
        expected,
    )
}

fn fields(graph: &BaseFrame) -> Result<SavedMeta> {
    let id = "/schemas/Field";
    let source = directory::query(
        graph,
        gql_return!(matching(node("f").with_label("Field"), []);
        f.id as id, f.name as name, f.position as position),
    )?;
    directory::schema(graph, id)?.check(source.dataframe())?;
    let positions = Rows::of_base("Field", "fields", &source).opt_i64("position")?;
    let expected = positions.iter().filter(|p| **p == Some(0)).count();
    let first = FeatStruct::dict([("position".into(), FeatValue::Number(0))].into());
    let feature = JudgmentInput::optional(
        Feature::additive("is_first_field", col("position").eq(lit(0i64))),
        first.clone(),
    )
    .of_each_row();
    let plan = Plan::from_base(source)
        .named("directory.first_fields")
        .select_where("is_first_field")
        .project(["id", "name", "position"]);
    let spec = ModelSpec {
        description: Some(
            "Find the first declared field of each schema by its zero-based position.".into(),
        ),
        ..ModelSpec::features(id)
    };
    fit(
        MetaFrame::build(spec, Some(first), vec![feature], plan)?
            .with_seed_force(SeedForce::Focus)
            .with_schema(MeaningSchema::new().number("position")),
        expected,
    )
}

fn namespaces(graph: &BaseFrame) -> Result<SavedMeta> {
    let id = "/schemas/Directory";
    let source = directory::query(
        graph,
        gql_return!(matching(node("d").with_label("Directory"), []);
        d.id as id, d.name as name),
    )?;
    directory::schema(graph, id)?.check(source.dataframe())?;
    let names = Rows::of_base("Directory", "namespaces", &source).text("name")?;
    let form = MeaningSchema::new().atoms("name", names);
    let frames = OCULUS.members();
    let is_frame = frames
        .iter()
        .map(|frame| col("id").eq(lit(format!("/schemas/{}", frame.name))))
        .reduce(|left, right| left.or(right))
        .expect("Oculus has three Frames");
    let feature = JudgmentInput::contingent(Feature::additive("is_frame", is_frame));
    let plan = Plan::from_base(source)
        .named("directory.frames")
        .select_where("is_frame")
        .project(["id", "name"]);
    let spec = ModelSpec {
        description: Some(
            "Find the three Oculus Frames among the namespaces in the Directory.".into(),
        ),
        ..ModelSpec::features(id)
    };
    fit(
        MetaFrame::build(spec, None, vec![feature], plan)?.with_schema(form),
        frames.len(),
    )
}

fn fit(meta: MetaFrame, expected: usize) -> Result<SavedMeta> {
    let result = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    let features = FeatureFrames::from_materialization(&result);
    let actual = result.appearance().table().height();
    if !features.refusals().is_empty() || actual != expected {
        return Err(format!(
            "Expected {expected} rows, found {actual}, refusals {:?}",
            features.refusals()
        )
        .into());
    }
    Ok((
        ModelFrames::from_materialization(&result),
        features,
        PlanFrames::of(result.meta_frame().plan()),
    ))
}

fn admit(language: &LanguageFrames, corpus: &CorpusFrames) -> Result<LogicFrames> {
    let admission = Logic::admit_all(language.modules.clone(), Some(&corpus.corpus))?;
    if !admission.refused.is_empty() {
        return Err(format!("Refused Directory modules: {:?}", admission.refused).into());
    }
    Ok(LogicFrames::of(
        &admission.logic,
        &admission.refused,
        vec![],
        vec![],
    ))
}

fn vocabulary(root: &Path) -> Result<(CorpusFrames, LanguageFrames, LogicFrames)> {
    let mut sources = Vec::new();
    let mut groups = Vec::new();
    for frame in OCULUS.members() {
        let paths = frame
            .concept
            .members()
            .map(|driver| root.join(driver.component).join("frames.rs"));
        sources.extend(paths.iter().cloned());
        groups.push((frame.name, paths));
    }
    let corpus = Corpus::from_text_files(&sources)?;
    let selection = CorpusSelection::of(&corpus)?;
    let tokenizer = RegexpTokenizer::new(r"[a-zA-Z_][a-zA-Z_0-9]*")?;
    let mut modules = Vec::new();
    for (frame, paths) in groups {
        let selected = selection
            .clone()
            .only(|id| paths.iter().any(|p| p == Path::new(id)));
        if selected.documents().len() != paths.len() {
            return Err(format!("Missing Corpus witnesses for {frame}").into());
        }
        modules.push(LanguageModule::vocabulary_from(
            format!("{frame}.vocabulary"),
            &corpus,
            selected,
            "Count identifier-shaped tokens in Component driver sources",
            &tokenizer,
            1,
        )?);
    }
    let language = LanguageFrames { modules };
    let corpus = CorpusFrames::new(corpus, vec![]);
    let logic = admit(&language, &corpus)?;
    Ok((corpus, language, logic))
}

// Check all objects before writing. An identical saved object is reusable.
// A different one needs an explicit decision from its owner.
fn prepare<D: ConceptDriver>(folder: &FrameFolder, object: &D) -> Result<bool> {
    let expected = object.frames()?.fingerprint();
    match folder.collect_optional::<D>()? {
        None => Ok(true),
        Some(old) if old.fingerprint()? == expected => Ok(false),
        Some(_) => Err(format!("{} already contains different records", D::COMPONENT).into()),
    }
}

fn verify<D: ConceptDriver>(folder: &FrameFolder, object: &D) -> Result<()> {
    let saved = folder.collect::<D>()?;
    if saved.fingerprint()? != object.fingerprint()? {
        return Err(format!("{} changed on readback", D::COMPONENT).into());
    }
    Ok(())
}

fn populate(path: &Path) -> Result<()> {
    let folder = FrameFolder::open_existing(path)?;
    println!("Directory {}", folder.path().display());
    let stages = folder.stage_count()?;
    let graph = folder.load_base()?;
    let models = [
        (folder.clone(), classify(&graph)?),
        (folder.for_model("Field")?, fields(&graph)?),
        (folder.for_model("Directory")?, namespaces(&graph)?),
    ];
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/collections/dataset");
    let (corpus, language, logic) = vocabulary(&root)?;
    let mut writes = Vec::new();
    for (scope, (model, features, plan)) in &models {
        writes.push((
            prepare(scope, model)?,
            prepare(scope, features)?,
            prepare(scope, plan)?,
        ));
    }
    let save_corpus = prepare(&folder, &corpus)?;
    let save_language = prepare(&folder, &language)?;
    let save_logic = prepare(&folder, &logic)?;
    for ((scope, (model, features, plan)), (m, f, p)) in models.iter().zip(writes) {
        if m {
            scope.store_component(model)?;
        }
        if f {
            scope.store_component(features)?;
        }
        if p {
            scope.store_component(plan)?;
        }
    }
    if save_corpus {
        folder.store_component(&corpus)?;
    }
    if save_language {
        folder.store_component(&language)?;
    }
    if save_logic {
        folder.store_component(&logic)?;
    }
    let saved = FrameFolder::open_existing(path)?;
    for (scope, (model, features, plan)) in &models {
        verify(scope, model)?;
        verify(scope, features)?;
        verify(scope, plan)?;
        println!(
            "Model {} · {} Features · Plan {:?} ({} steps)",
            model.spec.id.0,
            features.features.len(),
            plan.name,
            plan.steps.len()
        );
    }
    verify(&saved, &corpus)?;
    verify(&saved, &language)?;
    verify(&saved, &logic)?;
    let replay = admit(
        &saved.collect::<LanguageFrames>()?,
        &saved.collect::<CorpusFrames>()?,
    )?;
    if replay != logic || saved.stage_count()? != stages {
        return Err("Directory readback failed".into());
    }
    println!(
        "{} documents · {} Language modules · {} admitted · {stages} stages",
        corpus.corpus.document_count(),
        language.modules.len(),
        replay.admitted.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .or_else(|| std::env::var_os("ORGANON_DIRECTORY"))
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|p| p.join(".local/share/organon/directory")))
        .ok_or("Supply the Directory Dataset folder")?;
    populate(&path)
}
