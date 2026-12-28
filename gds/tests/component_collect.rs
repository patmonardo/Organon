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
use std::path::PathBuf;

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

fn call(name: &str, program: Value) -> Value {
    ApplicationServer::new().dispatch(&json!({
        "facade":"collections", "op":format!("{name}.collect"), "program":program,
        "user":{"username":"studio"}, "databaseId":"demo"
    }))
}

#[test]
fn all_component_routes_agree_with_the_directory_on_field_types() -> Result {
    let base = directory::build()?;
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
            assert_eq!(rows.text("dtype")?, ["str", "u64", "u64"]);
        }
    }
    Ok(())
}

#[test]
fn inline_filter_and_projection_check_the_input_against_the_owner_first() {
    let mut program = json!({"table":"dependencies","input":{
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
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/collections/dataset");
    let source = FrameFolder::open_existing(fixtures.join("dataset_logic_frame_folder"))?;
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
    save::<ModelFrames>(&folder, &source, "mf")?;
    save::<FeatureFrames>(&folder, &source, "mf")?;
    save::<PlanFrames>(&folder, &source, "mf")?;
    save::<CorpusFrames>(&folder, &source, "lf")?;
    save::<LanguageFrames>(&folder, &source, "lf")?;
    save::<LogicFrames>(&folder, &source, "lf")?;
    let marked = FrameFolder::open_existing(fixtures.join("dataset_frame_folder"))?;
    assert!(marked.collect::<FeatureFrames>().is_err());
    save::<FeatureFrames>(&folder, &marked, "mf")?;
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
        format_featstruct(feature.features[0].mark.as_ref().unwrap()),
        "[num=sg]"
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
    assert!(directory::schema(&saved, "/schemas/BaseFrame/node/properties")?.is_open());
    assert_eq!(directory::field_types(&saved, "node_id")?.row_count(), 3);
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
