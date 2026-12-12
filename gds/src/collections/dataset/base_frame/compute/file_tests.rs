//! Execution-level checks against FlowQuery's local file cases.
use super::{BindingOperation, Runner};
use crate::collections::dataframe::{GDSDataFrame, GDSPlan};
use crate::collections::dataset::base_frame::{
    bindings::Bindings, gql_ir::FileFormat, kg::KnowledgeGraph, source_provider::SourceError,
    statement::Statement,
};
use crate::collections::dataset::dsl::functions::graph::{
    gql_col, gql_load, gql_load_file, gql_var,
};
use crate::gql_return;
use std::{fs, path::PathBuf};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("gds LOAD {}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        Self(dir.join("corpus.txt"))
    }
    fn uri(&self) -> String {
        format!("file://{}", self.0.display())
    }
    fn write(&self, bytes: impl AsRef<[u8]>) {
        fs::write(&self.0, bytes).unwrap();
    }
    fn runner(&self, format: FileFormat) -> Runner {
        let query =
            gql_return!(gql_load_file(self.uri(), format, "r"); value = gql_col("r","value"));
        Runner::new(
            Statement::new(query, KnowledgeGraph::empty().unwrap().sources()),
            None,
        )
        .with_provenance()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_dir(self.0.parent().unwrap());
    }
}

#[test]
fn file_rereads_but_the_serialized_path_keeps_its_snapshot() {
    let file = Fixture::new();
    let mut runner = file.runner(FileFormat::Json);
    assert_eq!(
        runner.metadata().files,
        [(file.uri(), FileFormat::Json)].into()
    );
    assert!(runner.metadata().binding_names.is_empty());
    assert!(runner.run().unwrap_err().to_string().contains(&file.uri()));
    file.write(r#"[{"value":"birds"},{"value":"fly"}]"#);
    runner.run().unwrap();
    let base = runner.base().unwrap().clone();
    assert_eq!(base.row_count(), 2);
    let bytes = base.path().plan().to_bytes().unwrap();
    file.write(r#"{"value":"changed"}"#);
    runner.run().unwrap();
    let rows = runner.results().unwrap().dataframe();
    assert_eq!(rows.height(), 1);
    assert_eq!(
        rows.column("value").unwrap().str().unwrap().get(0),
        Some("changed")
    );
    fs::remove_file(&file.0).unwrap();
    assert!(runner.run().is_err());
    assert!(
        runner.results().is_none() && runner.plan().is_none() && runner.provenance().is_empty()
    );
    let saved = GDSPlan::from_bytes(&bytes).unwrap();
    assert_eq!(
        GDSDataFrame::new(saved.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
}

#[test]
fn text_and_csv_emit_the_whole_utf8_document_including_newlines() {
    let file = Fixture::new();
    for format in [FileFormat::Text, FileFormat::Csv] {
        let mut runner = file.runner(format);
        for text in ["token,count\r\ncafé,2\r\n", ""] {
            file.write(text);
            runner.run().unwrap();
            let rows = runner.results().unwrap().dataframe();
            assert_eq!(rows.height(), 1);
            assert_eq!(
                rows.column("value").unwrap().str().unwrap().get(0),
                Some(text)
            );
            assert_eq!(runner.provenance()[0].data_sources[0].source_index, Some(0));
        }
    }
}

#[test]
fn file_json_dispatch_and_failures_are_distinct_from_let_values() {
    let file = Fixture::new();
    let mut runner = file.runner(FileFormat::Json);
    for (text, count) in [
        ("false", 0),
        ("42", 0),
        ("null", 0),
        ("[]", 0),
        ("[false,null]", 2),
        ("[1,2]", 2),
        (r#""hello""#, 1),
    ] {
        file.write(text);
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().row_count(), count);
    }
    for invalid in [&b"[{"[..], &[0xff][..]] {
        file.write(invalid);
        let error = runner.run().unwrap_err().to_string();
        assert!(error.contains(&file.uri()), "{error}");
        assert!(runner.results().is_none());
    }
    runner.cancel();
    assert!(matches!(runner.run(), Err(SourceError::Cancelled)));
    let query = gql_return!(gql_load_file("https://example.invalid", FileFormat::Text,"r"); value = gql_col("r","value"));
    let statement = Statement::new(query, KnowledgeGraph::empty().unwrap().sources());
    assert!(matches!(
        statement.run(None, None),
        Err(SourceError::Request(_))
    ));
}

#[test]
fn refresh_keeps_file_and_let_positions_through_unwind() {
    let file = Fixture::new();
    file.write(r#"[{"tokens":["time"]},{"tokens":["birds","birds"]}]"#);
    let sources = KnowledgeGraph::empty().unwrap().sources();
    let words =
        gql_load_file(file.uri(), FileFormat::Json, "s").unwind(gql_col("s", "tokens"), "word");
    let producer = gql_return!(words; token = gql_var("word"));
    let consumer = gql_return!(gql_load("words","r"); token = gql_col("r","token"));
    let read = Statement::new(consumer, sources.clone());
    let mut registry = Bindings::default();
    let mut runner = Runner::program(
        [BindingOperation::refreshable(
            "words",
            Statement::new(producer, sources),
            3600000,
        )],
        read.clone(),
        None,
    )
    .with_provenance();
    runner.run_with_bindings(&mut registry).unwrap();
    let last = &runner.provenance()[2].data_sources[0];
    assert_eq!(last.data_source.as_deref(), Some("let://words"));
    assert_eq!(last.source_index, Some(2));
    let origin = &last.source.as_ref().unwrap().data_sources[0];
    assert_eq!(origin.data_source.as_deref(), Some(file.uri().as_str()));
    assert_eq!(origin.source_index, Some(1));
    file.write(r#"{"tokens":["sing"]}"#);
    let mut cached = Runner::new(read.clone(), None);
    cached.run_with_bindings(&mut registry).unwrap();
    assert_eq!(cached.results().unwrap().row_count(), 3);
    let mut refresh =
        Runner::program([BindingOperation::Refresh("words".into())], read, None).with_provenance();
    refresh.run_with_bindings(&mut registry).unwrap();
    assert_eq!(refresh.results().unwrap().row_count(), 1);
    assert_eq!(
        refresh.provenance()[0].data_sources[0]
            .source
            .as_ref()
            .unwrap()
            .data_sources[0]
            .source_index,
        Some(0)
    );
}

#[test]
fn file_argument_rebinds_rows_and_witnesses_without_changing_the_saved_path() {
    use crate::collections::dataset::base_frame::source_provider::SourceValue;
    use crate::collections::dataset::dsl::functions::graph::gql_load_file_arg;
    let first = Fixture::new();
    let second = Fixture::new();
    first.write(r#"[{"value":"birds"},{"value":"sing"}]"#);
    second.write(r#"{"value":"flies"}"#);
    let input = gql_load_file_arg("corpus", FileFormat::Json, "row");
    let query = gql_return!(input; token = gql_col("row","value"));
    let mut runner = Runner::new(
        Statement::new(query, KnowledgeGraph::empty().unwrap().sources()),
        None,
    )
    .with_provenance();
    let metadata = runner.metadata().clone();
    assert!(metadata.files.is_empty() && metadata.binding_names.is_empty());
    assert_eq!(
        metadata.file_arguments,
        [("corpus".into(), FileFormat::Json)].into()
    );
    let args = |uri: String| Some([("corpus".into(), SourceValue::String(uri))].into());
    runner.set_args(args(first.uri()));
    runner.run().unwrap();
    let snapshot = runner.base().unwrap().clone();
    assert_eq!(snapshot.row_count(), 2);
    assert_eq!(
        runner.provenance()[1].data_sources[0]
            .data_source
            .as_deref(),
        Some(first.uri().as_str())
    );
    runner.set_args(args(second.uri()));
    assert!(runner.results().is_none() && runner.provenance().is_empty());
    runner.run().unwrap();
    let rows = runner.results().unwrap().dataframe();
    assert_eq!(rows.height(), 1);
    assert_eq!(
        rows.column("token").unwrap().str().unwrap().get(0),
        Some("flies")
    );
    assert_eq!(
        runner.provenance()[0].data_sources[0]
            .data_source
            .as_deref(),
        Some(second.uri().as_str())
    );
    assert_eq!(runner.metadata(), &metadata);
    drop(first);
    assert_eq!(
        snapshot.path().collect().unwrap().fingerprint(),
        snapshot.node().fingerprint()
    );

    for bad in [
        None,
        Some(SourceValue::Bool(true)),
        Some(SourceValue::Number(2.)),
        Some(SourceValue::String("file://".into())),
        Some(SourceValue::String("https://example.invalid".into())),
    ] {
        runner.set_args(bad.map(|value| [("corpus".into(), value)].into()));
        assert!(matches!(runner.run(), Err(SourceError::Request(_))));
        assert!(
            runner.results().is_none() && runner.plan().is_none() && runner.provenance().is_empty()
        );
    }
    runner.set_args(args(second.uri()));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
}

#[test]
fn file_argument_in_query_let_is_independent_of_same_named_scalar() {
    use crate::collections::dataset::base_frame::source_provider::SourceValue;
    use crate::collections::dataset::dsl::functions::graph::{gql_binding, gql_load_file_arg};
    let file = Fixture::new();
    file.write("birds sing");
    let input = gql_load_file_arg("corpus", FileFormat::Text, "r");
    let producer = gql_return!(input; text = gql_col("r","value"));
    let result = gql_return!(gql_load("docs","d"); text = gql_col("d","text"), label = gql_binding("corpus"));
    let sources = KnowledgeGraph::empty().unwrap().sources();
    let mut runner = Runner::program(
        [
            BindingOperation::scalar("corpus", "training"),
            BindingOperation::bind("docs", Statement::new(producer, sources.clone())),
        ],
        Statement::new(result, sources),
        Some([("corpus".into(), SourceValue::String(file.uri()))].into()),
    )
    .with_provenance();
    runner.run().unwrap();
    let rows = runner.results().unwrap().dataframe();
    assert_eq!(
        rows.column("label").unwrap().str().unwrap().get(0),
        Some("training")
    );
    assert_eq!(
        rows.column("text").unwrap().str().unwrap().get(0),
        Some("birds sing")
    );
    let loaded = &runner.provenance()[0].data_sources[0];
    assert_eq!(loaded.data_source.as_deref(), Some("let://docs"));
    assert_eq!(
        loaded.source.as_ref().unwrap().data_sources[0]
            .data_source
            .as_deref(),
        Some(file.uri().as_str())
    );
}

#[test]
fn template_resolves_scalar_expressions_before_load_and_records_the_actual_uri() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::base_frame::source_provider::SourceValue;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_arg, gql_load_file_template, gql_to_lower,
    };
    let a = Fixture::new();
    let b = Fixture::new();
    a.write(r#"{"value":"birds"}"#);
    b.write(r#"{"value":"sing"}"#);
    let source = gql_load_file_template(
        [
            gql_arg("root"),
            lit("/"),
            gql_to_lower(gql_arg("stem")),
            lit(".txt"),
        ],
        FileFormat::Json,
        "s",
    );
    let query = gql_return!(source; word = gql_col("s","value"), tag = gql_arg("tag"));
    let mut runner = Runner::new(
        Statement::new(query, KnowledgeGraph::empty().unwrap().sources()),
        None,
    )
    .with_provenance();
    assert_eq!(
        runner.metadata().file_arguments,
        [
            ("root".into(), FileFormat::Json),
            ("stem".into(), FileFormat::Json)
        ]
        .into()
    );
    assert!(runner.metadata().files.is_empty());
    for (file, expected) in [(&a, "birds"), (&b, "sing")] {
        let root = format!("file://{}", file.0.parent().unwrap().display());
        runner.set_args(Some(
            [
                ("root".into(), SourceValue::String(root)),
                ("stem".into(), SourceValue::String("CORPUS".into())),
                ("tag".into(), SourceValue::String("sample".into())),
            ]
            .into(),
        ));
        runner.run().unwrap();
        assert_eq!(
            runner
                .results()
                .unwrap()
                .dataframe()
                .column("word")
                .unwrap()
                .str()
                .unwrap()
                .get(0),
            Some(expected)
        );
        assert_eq!(
            runner.provenance()[0].data_sources[0]
                .data_source
                .as_deref(),
            Some(file.uri().as_str())
        );
    }
}

#[test]
fn template_refresh_reads_current_let_and_keeps_cached_file_witness_until_refresh() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{gql_binding, gql_load_file_template};
    let a = Fixture::new();
    let b = Fixture::new();
    a.write("old");
    b.write("new");
    let directory = |f: &Fixture| format!("file://{}", f.0.parent().unwrap().display());
    let source = gql_load_file_template(
        [gql_binding("dir"), lit("/corpus.txt")],
        FileFormat::Text,
        "r",
    );
    let producer = gql_return!(source; text = gql_col("r","value"));
    let query = gql_return!(gql_load("docs","d"); text = gql_col("d","text"));
    let sources = KnowledgeGraph::empty().unwrap().sources();
    let read = Statement::new(query, sources.clone());
    let mut registry = Bindings::default();
    let mut initial = Runner::program(
        [
            BindingOperation::scalar("dir", directory(&a)),
            BindingOperation::refreshable("docs", Statement::new(producer, sources), 3600000),
            BindingOperation::scalar("dir", directory(&b)),
        ],
        read.clone(),
        None,
    )
    .with_provenance();
    assert_eq!(
        initial.metadata().binding_names,
        ["dir".into(), "docs".into()].into()
    );
    let mut refreshed =
        Runner::program([BindingOperation::Refresh("docs".into())], read, None).with_provenance();
    for (runner, file, expected) in [(&mut initial, &a, "old"), (&mut refreshed, &b, "new")] {
        runner.run_with_bindings(&mut registry).unwrap();
        assert_eq!(
            runner
                .results()
                .unwrap()
                .dataframe()
                .column("text")
                .unwrap()
                .str()
                .unwrap()
                .get(0),
            Some(expected)
        );
        let origin = &runner.provenance()[0].data_sources[0]
            .source
            .as_ref()
            .unwrap()
            .data_sources[0];
        assert_eq!(origin.data_source.as_deref(), Some(file.uri().as_str()));
    }
}

#[test]
fn template_rejects_invalid_parts_before_reading_a_file() {
    use crate::collections::dataframe::{lit, pl::NULL};
    use crate::collections::dataset::dsl::functions::graph::{gql_arg, gql_load_file_template};
    for part in [
        gql_col("s", "name"),
        gql_var("unknown"),
        gql_arg("missing"),
        lit(NULL),
        lit(1i64),
    ] {
        let input = gql_load_file_template([lit("file:///missing/"), part], FileFormat::Text, "s");
        let query = gql_return!(input; text = gql_col("s","value"));
        let mut runner = Runner::new(
            Statement::new(query, KnowledgeGraph::empty().unwrap().sources()),
            None,
        )
        .with_provenance();
        assert!(
            matches!(runner.run(), Err(SourceError::Request(message)) if message.contains("part 1"))
        );
        assert!(runner.results().is_none() && runner.provenance().is_empty());
    }
}

#[test]
fn catalog_load_keeps_duplicate_visits_sparse_fields_and_both_row_positions() {
    use serde_json::json;
    let a = Fixture::new();
    let b = Fixture::new();
    let empty = Fixture::new();
    a.write(r#"[{"word":"time"},{"word":"flies","tag":"V"}]"#);
    b.write(r#"{"word":"birds"}"#);
    empty.write("[]");
    let catalog = json!([
        {"uri":b.uri(),"keep":true},{"uri":empty.uri(),"keep":true},
        {"uri":"file:///missing/skip","keep":false},
        {"uri":a.uri(),"keep":true},{"uri":b.uri(),"keep":true}
    ]);
    let input = gql_load("catalog", "c")
        .where_expr(gql_col("c", "keep"))
        .load_file_each([gql_col("c", "uri")], FileFormat::Json, "s");
    let query = gql_return!(input; uri = gql_col("c","uri"), word = gql_col("s","word"), tag = gql_col("s","tag"));
    let mut runner = Runner::program(
        [BindingOperation::json("catalog", catalog)],
        Statement::new(query, KnowledgeGraph::empty().unwrap().sources()),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    let rows = runner.results().unwrap().dataframe();
    assert_eq!(
        rows.column("word")
            .unwrap()
            .str()
            .unwrap()
            .into_no_null_iter()
            .collect::<Vec<_>>(),
        ["birds", "time", "flies", "birds"]
    );
    assert_eq!(rows.column("tag").unwrap().null_count(), 3);
    assert_eq!(runner.provenance().len(), 4);
    for (trace, (parent, file, index)) in
        runner
            .provenance()
            .iter()
            .zip([(0, &b, 0), (3, &a, 0), (3, &a, 1), (4, &b, 0)])
    {
        let sources = &trace.data_sources;
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].data_source.as_deref(), Some("let://catalog"));
        assert_eq!(sources[0].source_index, Some(parent));
        assert_eq!(sources[1].data_source.as_deref(), Some(file.uri().as_str()));
        assert_eq!(sources[1].source_index, Some(index));
        assert!(sources[1].source.is_none());
        assert!(sources[0].record.dataframe().column("word").is_err());
        assert!(sources[1].record.dataframe().column("uri").is_err());
    }
    let base = runner.base().unwrap();
    let bytes = base.path().plan().to_bytes().unwrap();
    drop((a, b, empty));
    let plan = GDSPlan::from_bytes(&bytes).unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
}

#[test]
fn row_load_uses_unwind_and_handles_empty_input_and_errors_on_rerun() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::base_frame::source_provider::SourceValue;
    use crate::collections::dataset::dsl::functions::graph::gql_arg;
    use serde_json::json;
    let file = Fixture::new();
    file.write("birds sing");
    let root = format!("file://{}", file.0.parent().unwrap().display());
    let input = gql_load("catalog", "c")
        .unwind(gql_col("c", "names"), "name")
        .load_file_each(
            [gql_arg("root"), lit("/"), gql_var("name")],
            FileFormat::Text,
            "doc",
        );
    let query = gql_return!(input; text = gql_col("doc","value"));
    let mut runner = Runner::new(
        Statement::new(query, KnowledgeGraph::empty().unwrap().sources()),
        Some([("root".into(), SourceValue::String(root))].into()),
    );
    assert!(runner
        .metadata()
        .file_arguments
        .contains(&("root".into(), FileFormat::Text)));
    let mut registry = Bindings::default();
    registry
        .set("catalog", json!({"names":["corpus.txt"]}))
        .unwrap();
    runner.run_with_bindings(&mut registry).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    registry
        .set("catalog", json!({"names":["corpus.txt","missing.txt"]}))
        .unwrap();
    assert!(runner
        .run_with_bindings(&mut registry)
        .unwrap_err()
        .to_string()
        .contains("missing.txt"));
    assert!(runner.results().is_none() && runner.plan().is_none());
    registry.set("catalog", json!({"names":[]})).unwrap();
    runner.run_with_bindings(&mut registry).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 0);
}

#[test]
fn chained_row_loads_keep_per_file_witnesses_in_grouped_results() {
    use crate::collections::dataset::base_frame::gql_ir::Reducer;
    use serde_json::json;
    let catalog = Fixture::new();
    let index = Fixture::new();
    let document = Fixture::new();
    catalog.write(json!([{"index":index.uri()}]).to_string());
    index.write(json!([{"uri":document.uri()}]).to_string());
    document.write(r#"[{"id":"s1"},{"id":"s2"}]"#);
    let query = gql_load_file(catalog.uri(), FileFormat::Json, "c")
        .load_file_each([gql_col("c", "index")], FileFormat::Json, "i")
        .load_file_each([gql_col("i", "uri")], FileFormat::Json, "d")
        .aggregate([], [Reducer::Count.of(gql_col("d", "id"), "sentences")]);
    let mut runner = Runner::new(
        Statement::new(query, KnowledgeGraph::empty().unwrap().sources()),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    let rows = &runner.provenance()[0];
    assert_eq!(rows.rows().len(), 2);
    for (position, row) in rows.rows().enumerate() {
        assert_eq!(row.data_sources.len(), 3);
        for (source, file) in row.data_sources.iter().zip([&catalog, &index, &document]) {
            assert_eq!(source.data_source.as_deref(), Some(file.uri().as_str()));
        }
        assert_eq!(row.data_sources[2].source_index, Some(position as u32));
    }
}
