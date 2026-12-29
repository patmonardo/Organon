//! Populate a saved Organon Directory from its own declarations and the Rust
//! sources of the nine Oculus Components. Never replace the Directory graph.
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::api::{gql_return, matching, node, BaseFrame},
    core::{idea::OCULUS, ConceptDriver, FrameFolder, Rows},
    corpus::{Corpus, CorpusFrames, CorpusSpec},
    directory,
    feature::{FeatStruct, FeatValue, Feature, FeatureFrames},
    language::{CorpusSelection, LanguageFrames, LanguageModule, RegexpTokenizer},
    logic::{Logic, LogicFrames},
    logic_frame::LogicFrame,
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelFrames, ModelRecord, ModelSpec, SeedForce},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv, PlanFrames, PlanSpec},
};
use std::path::{Path, PathBuf};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

type SavedMeta = (ModelRecord, FeatureFrames, PlanSpec);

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
        description: Some(
            "Select table schemas in the Directory and classify their column and storage requirements."
                .into(),
        ),
        ..ModelSpec::features(id)
    };
    let table_test = JudgmentInput::optional(
        Feature::additive("is_table", col("form").eq(lit("object"))),
        table,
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
        MetaFrame::build_seeded(
            spec,
            "is_table",
            SeedForce::Focus,
            vec![
                table_test,
                flag("is_open_table", "open", true),
                flag("is_optional_table", "optional", true),
                flag("is_required_table", "optional", false),
            ],
            plan,
        )?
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
        first,
    )
    .of_each_row();
    let plan = Plan::from_base(source)
        .named("directory.first_fields")
        .select_where("is_first_field")
        .project(["id", "name", "position"]);
    let spec = ModelSpec {
        description: Some("Find the first declared field of each schema by its zero-based position.".into()),
        ..ModelSpec::features(id)
    };
    fit(
        MetaFrame::build_seeded(spec, "is_first_field", SeedForce::Focus, vec![feature], plan)?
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
        description: Some("Find the three Oculus Frames among the namespaces in the Directory.".into()),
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
        ModelRecord::from_materialization(&result),
        features,
        PlanSpec::of(result.meta_frame().plan()),
    ))
}

fn admit(language: &LanguageFrames, corpus: &CorpusFrames) -> Result<LogicFrames> {
    let admission = Logic::admit_all(language.modules().to_vec(), Some(&corpus.corpus))?;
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
    let corpus = Corpus::from_text_files(&sources)?.with_spec(CorpusSpec::new(
        "directory.oculus",
        "Oculus Component schemas",
        "The frames.rs source of each Component in BaseFrame, MetaFrame and LogicFrame",
    ));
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
    // Interpret a document Feature over the same nine witnesses as the vocabularies.
    let driver = root.join(LanguageFrames::COMPONENT).join("frames.rs").display().to_string();
    let mark = FeatStruct::dict([("fileid".into(), FeatValue::text(&driver))].into());
    let feature = JudgmentInput::optional(
        Feature::additive("is_language_driver", col("fileid").eq(lit(driver))),
        mark,
    )
    .of_each_row();
    let meta = MetaFrame::build(
        ModelSpec::features("directory.drivers"),
        None,
        vec![feature],
        Plan::from_dataset(corpus.dataset().clone()).named("directory.identify_language"),
    )?
    .with_schema(MeaningSchema::new().atoms("fileid", selection.documents().keys().cloned()));
    let frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let structure = frame.structure_from_feature("is_language_driver")?;
    modules.push(structure.module("Oculus.language_driver").ok_or("Missing driver judgment")?);
    let language = LanguageFrames::from_modules(modules);
    let corpus = CorpusFrames::new(frame.corpus().clone(), vec![]);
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
    let graph = directory::live(&folder.load_base()?)?;
    let mut models = ModelFrames { models: Vec::new() };
    let mut plans = PlanFrames { plans: Vec::new() };
    let mut features = Vec::new();
    for (model, entries, plan) in [classify(&graph)?, fields(&graph)?, namespaces(&graph)?] {
        models.models.push(model);
        features.push(entries);
        plans.plans.push(plan);
    }
    let features = FeatureFrames::merge(features)?;
    for model in &models.models {
        model.resolve_seed(&features)?;
        if !plans.plans.iter().any(|p| Some(&p.id) == model.plan_id.as_ref()) {
            return Err(format!("Missing Plan for {}", model.spec.id.0).into());
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/collections/dataset");
    let (corpus, language, logic) = vocabulary(&root)?;
    let save_models = prepare(&folder, &models)?;
    let save_features = prepare(&folder, &features)?;
    let save_plans = prepare(&folder, &plans)?;
    let save_corpus = prepare(&folder, &corpus)?;
    let save_language = prepare(&folder, &language)?;
    let save_logic = prepare(&folder, &logic)?;
    if save_models {
        folder.store_component(&models)?;
    }
    if save_features {
        folder.store_component(&features)?;
    }
    if save_plans {
        folder.store_component(&plans)?;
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
    verify(&saved, &models)?;
    verify(&saved, &features)?;
    verify(&saved, &plans)?;
    let saved_features = saved.collect::<FeatureFrames>()?;
    for model in saved.collect::<ModelFrames>()?.models {
        model.resolve_seed(&saved_features)?;
    }
    println!(
        "{} Models · {} Features · {} Plans",
        models.models.len(),
        features.features.len(),
        plans.plans.len()
    );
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
        "{} documents · {} Structures · {} Language modules · {} admitted · {stages} stages",
        corpus.corpus.document_count(),
        language.structures().len(),
        language.modules().len(),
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
