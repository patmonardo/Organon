//! Kernel checks for the nine Component owners, their declarations and their saved objects.
use gds::applications::services::ApplicationServer;
use gds::collections::dataset::{
    base_frame::api::{Link, Node, Path},
    core::{ComponentTable, ConceptDriver, FrameFolder, Rows, idea::OCULUS},
    corpus::CorpusFrames,
    directory,
    feature::{FeatureFrames, format_featstruct},
    language::LanguageFrames,
    logic::LogicFrames,
    model::ModelFrames,
    plan::PlanFrames,
};
use serde_json::{Value, json};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

fn node_id_fields() -> [(String, String); 4] {
    [
        ("/schemas/BaseFrame/path/steps", "str"),
        ("/schemas/LogicFrame/corpus/seed_nodes", "u64"),
        ("/schemas/LogicFrame/language/structure_nodes", "u64"),
        ("/schemas/MetaFrame/feature/featstruct_nodes", "u64"),
    ]
    .map(|(path, dtype)| (path.into(), dtype.into()))
}

fn call(name: &str, program: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":format!("{name}.collect"), "program":program,
        "user":{"username":"studio"}, "databaseId":"demo"
    }))
}

#[test]
fn each_collector_exposes_its_own_three_moments_and_both_axes() {
    let mut points = std::collections::BTreeSet::new();
    for (frame_slot, frame) in OCULUS.positions() {
        for (slot, driver) in frame.concept.positions() {
            let owner = driver.component;
            let whole = call(owner, json!({}));
            let cell = &whole["data"];
            assert_eq!(cell["coordinate"], format!("{frame_slot}{slot}"), "{whole}");
            assert_eq!(cell["moments"].as_array().unwrap().len(), 3);
            let definitions = driver.concept.as_ref().unwrap().positions();
            for (index, ((position, definition), name)) in definitions.into_iter()
                .zip(["concept", "judgment", "syllogism"]).enumerate()
            {
                let response = call(owner, json!({"moment": name}));
                let view = &response["data"];
                let moment = &view["moments"][0];
                assert_eq!(view["moments"].as_array().unwrap().len(), 1);
                assert_eq!(moment, &cell["moments"][index]);
                assert_eq!(moment["name"], name);
                assert_eq!(moment["question"], definition.question);
                let coordinate = format!("{frame_slot}{slot}{position}");
                assert_eq!(moment["coordinate"], coordinate);
                assert!(points.insert(coordinate));
                let tables: Vec<_> = view["tables"].as_array().unwrap().iter()
                    .map(|table| table["name"].as_str().unwrap()).collect();
                assert_eq!(moment["tables"], json!(tables));
                assert_eq!(tables.len(), definition.tables.len());
                assert!(tables.iter().all(|name| definition.tables.contains(name)));
            }
        }
    }
    assert_eq!(points.len(), 27);
    let corpus = call("corpus", json!({"moment": "judgment"}));
    assert_eq!(corpus["data"]["frameAxis"], json!(["node", "model", "corpus"]));
    assert_eq!(corpus["data"]["componentAxis"], json!(["corpus", "language", "logic"]));
    assert_eq!(corpus["data"]["moments"][0]["coordinate"], "MAU");
}

#[test]
fn moment_selection_intersects_the_requested_field_and_table() {
    let filtered = call("feature", json!({"moment":"syllogism","field":"above"}));
    assert_eq!(filtered["data"]["moments"][0]["tables"], json!(["dependencies"]));
    for program in [
        json!({"moment":"concept","table":"dependencies"}),
        json!({"moment":"unknown"}),
    ] {
        assert_eq!(call("feature", program)["error"]["code"], "INVALID_FEATURE");
    }
}

#[test]
fn all_component_routes_agree_with_the_directory_on_field_types() -> Result {
    let base = directory::live(&directory::build()?)?;
    for field in ["position", "node_id", "no_such_field"] {
        let mut found = Vec::new();
        for frame in OCULUS.members() {
            for driver in frame.concept.members() {
                let name = driver.component;
                let reply = call(name, json!({"field":field}));
                let data = &reply["data"];
                assert_eq!(data["frame"], frame.name, "{reply}");
                assert_eq!(data["name"], name);
                for table in data["tables"].as_array().unwrap() {
                    let path = format!(
                        "/schemas/{}/{name}/{}",
                        frame.name,
                        table["name"].as_str().unwrap()
                    );
                    let col = table["columns"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|c| c[0] == field)
                        .unwrap();
                    found.push((path, col[1].as_str().unwrap().to_string()));
                }
            }
        }
        found.sort();
        let result = directory::field_types(&base, field)?;
        let rows = Rows::of_base("Directory", "field_types", &result);
        assert_eq!(rows.text_pairs("path", "dtype")?, found);
        if field == "node_id" {
            assert_eq!(found, node_id_fields());
        }
    }
    Ok(())
}

#[test]
fn inline_filter_and_projection_check_the_input_against_the_owner_first() {
    let mut program = json!({"moment":"syllogism","table":"dependencies","input":{
        "columns":[{"name":"node","dtype":"str","values":["a","b"]},
            {"name":"above","dtype":"str","values":[null,"a"]}],
        "steps":[{"op":"filter","predicate":{"column":"above","ops":[{"op":"eq","value":"a"}]}},
                 {"op":"select","expressions":[{"column":"node","ops":[]}]}]
    }});
    let reply = call("feature", program.clone());
    assert_eq!(
        reply["data"]["data"]["rows"],
        json!([{"node":"b"}]),
        "{reply}"
    );
    assert_eq!(
        call("logic", program.clone())["error"]["code"],
        "INVALID_LOGIC"
    );
    program["input"]["columns"][1]["name"] = json!("missing");
    assert_eq!(call("feature", program)["error"]["code"], "INVALID_FEATURE");
    for invalid in [
        json!({"folder":"/tmp"}),
        json!({"table":"../features"}),
        json!({"table":"missing"}),
    ] {
        assert_eq!(call("feature", invalid)["error"]["code"], "INVALID_FEATURE");
    }
}

#[test]
fn unsigned_positions_use_nonnegative_safe_integers() {
    let mut program = json!({"table":"steps","input":{"columns":[
        {"name":"path_id","dtype":"str","values":["p"]},
        {"name":"position","dtype":"i64","values":[0]},
        {"name":"node_id","dtype":"str","values":["n"]},
        {"name":"incoming_link_id","dtype":"str","values":[null]}
    ],"steps":[]}});
    let reply = call("path", program.clone());
    assert_eq!(reply["data"]["data"]["rows"][0]["position"], 0, "{reply}");
    program["input"]["columns"][1]["values"] = json!([-1]);
    assert_eq!(call("path", program)["error"]["code"], "INVALID_PATH");
}

#[test]
fn all_nine_components_round_trip_without_a_stage() -> Result {
    fn save<D: ConceptDriver>(folder: &FrameFolder, source: &FrameFolder, level: &str) -> Result {
        let object = source.read_concept::<D>(level, 0)?;
        folder.store_component(&object)?;
        for schema in D::schemas() {
            let ComponentTable::Page { total, base } =
                folder.table_page::<D>(schema.name(), 0, 2)?
            else {
                panic!("expected a saved {} table", schema.name());
            };
            assert_eq!(base.row_count(), total.min(2));
            schema.check(base.dataframe())?;
        }
        let saved = FrameFolder::open_existing(folder.path().parent().unwrap())?.collect::<D>()?;
        assert_eq!(object.fingerprint()?, saved.fingerprint()?);
        Ok(())
    }
    let dot = std::env::temp_dir().join(format!("component-{}", uuid::Uuid::new_v4()));
    let folder = FrameFolder::open(&dot)?;
    // Build current Polars graph sources instead of loading serialized plans from an older version.
    let base = directory::build()?;
    folder.store_base(&base)?;
    let reopened = FrameFolder::open_existing(&dot)?;
    assert_eq!(
        base.node().fingerprint(),
        reopened.collect::<Node>()?.fingerprint()
    );
    assert_eq!(
        base.link().fingerprint()?,
        reopened.collect::<Link>()?.fingerprint()?
    );
    assert_eq!(
        base.path().fingerprint()?,
        reopened.collect::<Path>()?.fingerprint()?
    );
    // Build the MetaFrame from a real Directory projection.
    use gds::collections::dataframe::{col, lit};
    use gds::collections::dataset::{
        feature::{Feature, parse_featstruct},
        meta_frame::MetaFrame,
        model::{MeaningSchema, ModelSpec, SeedForce},
        plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
    };
    let mark = parse_featstruct("[form='object']").unwrap();
    let meta = MetaFrame::build_seeded(
        ModelSpec::features("/schemas/Schema"),
        "is_table",
        SeedForce::Focus,
        vec![JudgmentInput::optional(
            Feature::additive("is_table", col("form").eq(lit("object"))),
            mark.clone(),
        ).of_each_row()],
        Plan::from_base(directory::schemas(&base)?).select_where("is_table"),
    )?.with_schema(MeaningSchema::new().atoms("form", ["object"]));
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    let current = FrameFolder::open(dot.join("source"))?;
    current.write_stage(&stage)?;
    save::<ModelFrames>(&folder, &current, "mf")?;
    save::<FeatureFrames>(&folder, &current, "mf")?;
    save::<PlanFrames>(&folder, &current, "mf")?;
    let model = reopened.collect::<ModelFrames>()?.into_single()?;
    let features = reopened.collect::<FeatureFrames>()?;
    assert_eq!(model.seed_feature(), Some(("is_table", SeedForce::Focus)));
    assert_eq!(model.resolve_seed(&features)?, Some(&mark));
    assert!(!folder.path().join("mf/model/base.structure_nodes.parquet").exists());
    assert!(folder.path().join("mf/feature/base.featstruct_nodes.parquet").is_file());
    use gds::collections::dataset::{corpus::Corpus, logic_frame::LogicFrame};
    let mut frame = LogicFrame::build(
        Corpus::from_texts(&["noun", "verb"])?,
        ModelSpec::features("words"),
        None,
        vec![JudgmentInput::contingent(Feature::additive("is_noun", col("text").eq(lit("noun"))))],
        |plan| plan.named("classify"),
        &PlanEnv::new(),
        EvalMode::Fit,
    )?;
    let module = frame.structure_from_feature("is_noun")?.module("words").unwrap();
    assert!(frame.admit_modules(vec![module])?.is_empty());
    let source = FrameFolder::open(dot.join("language-source"))?;
    source.write_logic_frame(&frame)?;
    // Start from LogicFrame and ask for the middle Component first. Reading a
    // cell independently must recover precisely its contribution to the Frame.
    for idea in OCULUS.members().into_iter().rev() {
        let whole = idea.read(&source, 0)?;
        for index in [1, 2, 0] {
            let name = idea.concept.members()[index].component;
            let cell = OCULUS.cell(name).unwrap();
            assert_eq!(cell.read(&source, 0)?.fingerprint(), whole.members()[index].fingerprint());
        }
    }
    assert!(OCULUS.cell("corpus").unwrap().read(&current, 0).is_err());
    assert_eq!(source.read_lf(0)?.record.spec, *frame.logic().spec());
    save::<CorpusFrames>(&folder, &source, "lf")?;
    save::<LanguageFrames>(&folder, &source, "lf")?;
    save::<LogicFrames>(&folder, &source, "lf")?;
    assert!(current.collect::<FeatureFrames>().is_err());
    let logic = folder.collect::<LogicFrames>()?.fingerprint()?;
    directory::register(&folder, gds::frame_schema! { Section { name: String } })?;
    directory::revise(
        &folder,
        gds::frame_schema! { Section { name: String, position: Int64 } },
    )?;
    assert_eq!(logic, folder.collect::<LogicFrames>()?.fingerprint()?);
    std::fs::remove_file(folder.path().join("bf/node/base.properties.parquet"))?;
    let feature = folder.collect::<FeatureFrames>()?;
    assert_eq!(
        format_featstruct(feature.features[0].featstruct.as_ref().unwrap()),
        "[form=object]"
    );
    assert_eq!(folder.stage_count()?, 0);
    std::fs::remove_dir_all(dot)?;
    Ok(())
}

#[test]
fn edit_a_saved_application_schema_and_reopen_it() -> Result {
    use gds::frame_schema;
    let dot = std::env::temp_dir().join(format!("directory-{}", uuid::Uuid::new_v4()));
    let folder = FrameFolder::open(&dot)?;
    let book = frame_schema! { Book { title: String } };
    folder.store_base(&directory::build_with([book.clone()])?)?;
    let section = frame_schema! { Section { id: String, alias: String } };
    directory::register(&folder, section.clone())?;
    let saved = FrameFolder::open_existing(&dot)?.load_base()?;
    assert_eq!(
        directory::schema(&saved, "/schemas/Section")?.columns(),
        section.columns()
    );
    assert!(directory::register(&folder, section).is_err());
    assert!(directory::revise(&folder, frame_schema! { Missing { name: String } }).is_err());
    assert!(directory::revise(&folder, frame_schema! { Schema { id: String } }).is_err());
    assert!(directory::revise(&folder, frame_schema! { Int { id: String } }).is_err());
    assert!(
        directory::revise(&folder, frame_schema! { Section { id: String, id: Int64 } }).is_err()
    );
    assert!(folder.load_base()?.dataframe().equals(saved.dataframe()));

    let revised = frame_schema! { Section { name: String, id: Int64, position: Int64 } };
    directory::revise(&folder, revised.clone())?;
    let reopened = FrameFolder::open_existing(&dot)?;
    let saved = reopened.load_base()?;
    assert_eq!(
        directory::schema(&saved, "/schemas/Section")?.columns(),
        revised.columns()
    );
    assert_eq!(
        directory::schema(&saved, "/schemas/Book")?.columns(),
        book.columns()
    );
    let live = directory::live(&saved)?;
    assert!(directory::schema(&live, "/schemas/BaseFrame/node/properties")?.is_open());
    let fields = directory::field_types(&live, "node_id")?;
    let rows = Rows::of_base("Directory", "field_types", &fields);
    assert_eq!(rows.text_pairs("path", "dtype")?, node_id_fields());
    assert_eq!(reopened.stage_count()?, 0);
    std::fs::remove_dir_all(dot)?;
    Ok(())
}

#[test]
fn table_pages_use_the_named_driver_and_read_only_the_selected_table() -> Result {
    let dot = std::env::temp_dir().join(format!("pages-{}", uuid::Uuid::new_v4()));
    let folder = FrameFolder::open(&dot)?;
    let original = directory::build()?;
    folder.store_base(&original)?;
    assert!(
        folder
            .table_page::<Node>("../link/base.properties", 0, 2)
            .is_err()
    );
    assert!(folder.table_page::<Node>("computation", 0, 2).is_err());
    assert!(matches!(
        folder.table_page::<Path>("steps", 0, 2)?,
        ComponentTable::OmittedOptionalTable
    ));
    assert!(matches!(
        folder.table_page::<FeatureFrames>("features", 0, 2)?,
        ComponentTable::AbsentComponent
    ));
    let n = original.row_count();
    for offset in [0, 2, n - 1, n, n + 1] {
        let ComponentTable::Page { total, base } =
            folder.table_page::<Node>("properties", offset, 2)?
        else {
            panic!("expected a page");
        };
        assert_eq!(total, n);
        assert!(
            base.dataframe()
                .equals(&original.dataframe().slice(offset as i64, 2))
        );
    }
    std::fs::remove_file(folder.path().join("bf/link/base.computation.parquet"))?;
    assert!(matches!(
        folder.table_page::<Link>("properties", 0, 2)?,
        ComponentTable::Page { .. }
    ));
    assert!(folder.table_page::<Link>("computation", 0, 2).is_err());
    assert!(folder.collect_optional::<Link>().is_err());
    assert_eq!(folder.stage_count()?, 0);
    std::fs::remove_dir_all(dot)?;
    Ok(())
}

#[test]
fn three_models_share_one_saved_feature_and_plan() -> Result {
    use gds::collections::dataframe::{col, lit};
    use gds::collections::dataset::{
        feature::{parse_featstruct, Feature},
        meta_frame::MetaFrame,
        model::{MeaningSchema, ModelFeatureRole, ModelSpec, SeedForce},
        plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
    };
    let dot = std::env::temp_dir().join(format!("shared-{}", uuid::Uuid::new_v4()));
    let folder = FrameFolder::open(&dot)?;
    let base = directory::build()?;
    folder.store_base(&base)?;
    let mark = parse_featstruct("[form='object']").unwrap();
    let meta = MetaFrame::build_seeded(
        ModelSpec::features("focus"),
        "is_table",
        SeedForce::Focus,
        vec![JudgmentInput::optional(
            Feature::additive("is_table", col("form").eq(lit("object"))),
            mark.clone(),
        ).of_each_row()],
        Plan::from_base(directory::schemas(&base)?).named("tables").select_where("is_table"),
    )?.with_schema(MeaningSchema::new().atoms("form", ["object"]));
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    let mut models = ModelFrames::from_materialization(&stage);
    for (id, role) in [
        ("axiom", ModelFeatureRole::Seed(SeedForce::Axiom)),
        ("ordinary", ModelFeatureRole::Uses),
    ] {
        let mut model = models.models[0].clone();
        model.spec = ModelSpec::features(id);
        model.features[0].role = role;
        models.models.push(model);
    }
    let feature = FeatureFrames::from_materialization(&stage);
    let mut conflict = feature.clone();
    conflict.features[0].featstruct = None;
    assert!(FeatureFrames::merge([feature.clone(), conflict]).is_err());
    let features = FeatureFrames::merge([feature.clone(), feature.clone(), feature])?;
    folder.store_component(&features)?;
    folder.store_component(&models)?;
    folder.store_component(&PlanFrames::of(meta.plan()))?;

    let saved = FrameFolder::open_existing(&dot)?;
    let features = saved.collect::<FeatureFrames>()?;
    let models = saved.collect::<ModelFrames>()?;
    let plans = saved.collect::<PlanFrames>()?;
    assert_eq!(models.models.len(), 3);
    assert_eq!(features.features.len(), 1);
    assert_eq!(plans.plans.len(), 1);
    let seed = features.features[0].featstruct.as_ref().unwrap();
    for model in &models.models {
        assert_eq!(model.features[0].feature_id.as_str(), "is_table");
        assert_eq!(model.plan_id.as_deref(), Some("tables"));
        let resolved = model.resolve_seed(&features)?;
        if model.spec.id.0 == "ordinary" {
            assert_eq!(resolved, None);
        } else {
            assert!(std::ptr::eq(resolved.unwrap(), seed));
        }
    }
    let graph = PlanFrames::mediation_sources(&plans.frames()?, &models.frames()?, &features.frames()?)?
        .collect_graph()?;
    let links = Rows::of("plan", "links", graph.links());
    let kinds = links.text("kind")?;
    assert_eq!(kinds.iter().filter(|k| *k == "CONSIDERS").count(), 1);
    assert_eq!(kinds.iter().filter(|k| *k == "UNDER_MODEL").count(), 3);
    assert_eq!(kinds.iter().filter(|k| *k == "USES").count(), 1);
    assert_eq!(links.opt_text("force")?.into_iter().flatten().collect::<Vec<_>>(), ["focus", "axiom"]);
    assert_eq!(saved.stage_count()?, 0);
    std::fs::remove_dir_all(dot)?;
    Ok(())
}
