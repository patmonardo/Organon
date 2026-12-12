use super::super::{
    bindings::Bindings,
    gql_ir::{AstNode, BindingKind, Property},
    graph_source::GraphSources,
    kg::KnowledgeGraph,
    source_provider::{SourceArguments, SourceValue},
    statement::Statement,
};
use super::{BindingOperation as Op, Runner};
use crate::collections::dataset::dsl::functions::graph::{gql_arg, gql_col, matching, node};
use crate::tbl_def;

fn graph() -> GraphSources {
    let nodes = tbl_def!(
        (id: ["a", "b", "c"]),
        (label: ["Item", "Item", "Item"]),
        (score: i64 => [1, 2, 3]),
    )
    .unwrap();
    let links = tbl_def!((id: ["ab"]), (source: ["a"]), (target: ["b"]), (kind: ["USES"])).unwrap();
    KnowledgeGraph::new(nodes, links).unwrap().sources()
}

fn items(sources: &GraphSources) -> Statement {
    let query = matching(node("r").with_label("Item"), [])
        .returning([Property::new("r", "score").alias("score")]);
    Statement::new(query, sources.clone())
}

fn load(name: &str) -> AstNode {
    AstNode::LoadBinding {
        name: name.into(),
        variable: "r".into(),
    }
}

fn read(sources: &GraphSources, name: &str) -> Statement {
    Statement::new(
        load(name).returning([Property::new("r", "score").alias("answer")]),
        sources.clone(),
    )
}

fn args(minimum: f64) -> SourceArguments {
    [("minimum".into(), SourceValue::Number(minimum))].into()
}

#[test]
fn chained_let_uses_current_args_and_only_final_path_survives() {
    let sources = graph();
    let high = load("items")
        .where_expr(gql_col("r", "score").gt(gql_arg("minimum")))
        .returning([Property::new("r", "score").alias("score")]);
    let mut runner = Runner::program(
        [
            Op::bind("items", items(&sources)),
            Op::bind("high", Statement::new(high, sources.clone())),
        ],
        read(&sources, "high"),
        Some(args(1.0)),
    );
    let metadata = runner.metadata();
    assert_eq!(
        metadata.binding_names,
        ["items".into(), "high".into()].into()
    );
    assert_eq!(
        metadata.info.node_properties["Item"],
        ["score".into()].into()
    );
    assert_eq!(metadata.info.returns.len(), 1);
    let reference = metadata.info.returns["answer"].references.first().unwrap();
    assert_eq!(reference.kind, BindingKind::Record);
    assert!(reference.labels.is_empty());
    runner.run().unwrap();
    let first = runner.base().unwrap().clone();
    let answers: Vec<_> = first
        .node()
        .property("answer")
        .unwrap()
        .i64()
        .unwrap()
        .into_no_null_iter()
        .collect();
    assert_eq!(answers, [2, 3]);
    runner.set_args(Some(args(2.0)));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    assert_eq!(
        first.path().collect().unwrap().fingerprint(),
        first.node().fingerprint()
    );
    runner.set_args(None);
    assert!(runner.run().is_err());
    assert!(runner.plan().is_none());
    assert!(runner.results().is_none());
}

#[test]
fn refresh_reads_replaced_dependency_at_the_point_of_load() {
    let sources = graph();
    let mut bindings = Bindings::default();
    let mut runner = Runner::program(
        [
            Op::bind("items", items(&sources)),
            Op::refreshable(
                "cached",
                Statement::new(
                    load("items").returning([Property::new("r", "score").alias("score")]),
                    sources.clone(),
                ),
                3600000,
            ),
            Op::bind(
                "items",
                Statement::new(
                    load("items")
                        .where_expr(gql_col("r", "score").gt(gql_arg("minimum")))
                        .returning([Property::new("r", "score").alias("score")]),
                    sources.clone(),
                ),
            ),
            Op::Refresh("cached".into()),
        ],
        read(&sources, "cached"),
        Some(args(2.0)),
    );
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    assert!(bindings.is_refreshable("cached"));
    assert!(runner
        .run_with_bindings(&mut bindings)
        .unwrap_err()
        .to_string()
        .contains("already exists"));
    assert!(runner.base().is_none());
    assert!(runner.plan().is_none());
    let mut replace = Runner::program(
        [
            Op::Drop("cached".into()),
            Op::bind("cached", items(&sources)),
        ],
        read(&sources, "cached"),
        None,
    );
    replace.run_with_bindings(&mut bindings).unwrap();
    assert!(!bindings.is_refreshable("cached"));
    assert_eq!(replace.results().unwrap().row_count(), 3);
}

#[test]
fn failure_retains_prior_bindings_and_skips_later_operations() {
    let sources = graph();
    let mut registry = Bindings::default();
    let mut runner = Runner::program(
        [
            Op::bind("items", items(&sources)),
            Op::bind("broken", read(&sources, "absent")),
            Op::Drop("items".into()),
        ],
        read(&sources, "items"),
        None,
    );
    assert!(runner
        .run_with_bindings(&mut registry)
        .unwrap_err()
        .to_string()
        .contains("absent"));
    assert!(registry.has("items"));
    assert!(!registry.has("broken"));
    assert!(runner.results().is_none());
    assert!(runner.plan().is_none());
    registry.clear();
    runner.cancel();
    assert!(runner.run_with_bindings(&mut registry).is_err());
    assert!(!registry.has("items"));
}

#[test]
fn sink_receives_only_final_typed_rows_and_leaves_plan_replayable() {
    let sources = graph();
    let mut bindings = Bindings::default();
    let query = load("items")
        .where_expr(gql_col("r", "score").gt(gql_arg("minimum")))
        .returning([Property::new("r", "score").alias("answer")]);
    let mut runner = Runner::program(
        [Op::bind("items", items(&sources))],
        Statement::new(query, sources),
        Some(args(1.0)),
    );
    runner.run().unwrap();
    assert!(runner.base().is_some());
    let mut answers = Vec::new();
    let count = runner
        .run_with_bindings_and_row_sink(&mut bindings, |row| {
            assert_eq!(row.row_count(), 1);
            assert_eq!(row.column_names(), ["answer"]);
            answers.push(row.get_column("answer")?.i64()?.get(0).unwrap());
            Ok(())
        })
        .unwrap();
    assert_eq!(answers, [2, 3]);
    assert_eq!(count, 2);
    assert_eq!(
        bindings
            .get("items")
            .unwrap()
            .records()
            .unwrap()
            .row_count(),
        3
    );
    assert!(runner.base().is_none());
    assert!(runner.results().is_none());
    assert_eq!(runner.plan().unwrap().lazy().collect().unwrap().height(), 2);
    runner.set_args(Some(args(3.0)));
    assert_eq!(
        runner
            .run_with_row_sink(|_| panic!("empty projection"))
            .unwrap(),
        0
    );
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 0);
}

#[test]
fn sink_failure_and_cancellation_stop_delivery() {
    use super::super::source_provider::SourceError;
    let mut runner = Runner::new(items(&graph()), None);
    let mut seen = 0;
    let failure = runner.run_with_row_sink(|_| {
        seen += 1;
        if seen == 2 {
            return Err(SourceError::Request("sink stopped".into()));
        }
        Ok(())
    });
    assert!(matches!(failure, Err(SourceError::Request(message)) if message == "sink stopped"));
    assert_eq!(seen, 2);
    assert!(runner.results().is_none());
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 3);
    let signal = runner.signal();
    let mut seen = 0;
    let cancelled = runner.run_with_row_sink(|_| {
        seen += 1;
        signal.cancel();
        Ok(())
    });
    assert!(matches!(cancelled, Err(SourceError::Cancelled)));
    assert_eq!(seen, 1);
    assert!(runner.base().is_none());
}

#[test]
fn polars_sink_drives_every_batch_and_releases_producer_on_error() {
    use super::super::source_provider::{SourceError, SourceResult};
    use std::num::NonZeroUsize;
    let table = tbl_def!((n: i64 => [1,2,3,4,5,6,7])).unwrap();
    let batches = table
        .lazy()
        .collect_batches(true, NonZeroUsize::new(2))
        .unwrap();
    assert_eq!(
        batches
            .iter()
            .map(|batch| batch.height())
            .collect::<Vec<_>>(),
        [2, 2, 2, 1]
    );
    let failure: SourceResult<()> =
        table
            .lazy()
            .try_for_each_batch(true, NonZeroUsize::new(1), |_| {
                Err(SourceError::Request("stop after first batch".into()))
            });
    assert!(matches!(failure, Err(SourceError::Request(_))));
}

#[test]
fn scalar_let_is_read_per_run_and_frozen_in_the_path() {
    use crate::collections::dataframe::{lit, GDSDataFrame, GDSPlan};
    use crate::collections::dataset::dsl::functions::graph::{gql_binding, gql_var};
    let input = crate::gql_with!(matching(node("r"), []); minimum = lit(1i64));
    let query = crate::gql_return!(input.where_expr(gql_col("r","score").gt_eq(gql_binding("minimum")));
        score = gql_col("r","score"), local = gql_var("minimum"), arg = gql_arg("minimum"), threshold = gql_binding("minimum"));
    let mut runner = Runner::new(Statement::new(query, graph()), Some(args(9.0)));
    let mut registry = Bindings::default();
    registry.set("minimum", serde_json::json!(2)).unwrap();
    runner.run_with_bindings(&mut registry).unwrap();
    let first = runner.base().unwrap().clone();
    assert_eq!(runner.results().unwrap().row_count(), 2);
    for (name, expected) in [("local", 1.), ("arg", 9.), ("threshold", 2.)] {
        let column = first
            .node()
            .property(name)
            .unwrap()
            .cast(&crate::collections::dataframe::pl::DataType::Float64)
            .unwrap();
        assert_eq!(column.f64().unwrap().get(0), Some(expected));
    }
    registry.set("minimum", serde_json::json!(3)).unwrap();
    runner.run_with_bindings(&mut registry).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    registry.delete("minimum");
    let error = runner.run_with_bindings(&mut registry).unwrap_err();
    assert!(error
        .to_string()
        .contains("Binding 'minimum' is not defined"));
    assert!(runner.results().is_none());
    let plan = GDSPlan::from_bytes(&first.path().plan().to_bytes().unwrap()).unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        first.node().fingerprint()
    );
}

#[test]
fn scalar_let_preserves_load_witnesses_and_nulls() {
    use crate::collections::dataset::dsl::functions::graph::gql_binding;
    let sources = graph();
    let input = load("items")
        .where_expr(gql_binding("enabled").and(gql_col("r", "score").gt(gql_binding("minimum"))));
    let query = crate::gql_return!(input; score = gql_col("r","score"), tag = gql_binding("tag"), missing = gql_binding("blank"));
    let mut runner = Runner::program(
        [
            Op::scalar("enabled", true),
            Op::scalar("minimum", 2.5),
            Op::scalar("tag", "noun"),
            Op::scalar("blank", serde_json::Value::Null),
            Op::bind("items", items(&sources)),
        ],
        Statement::new(query, sources),
        None,
    )
    .with_provenance();
    assert_eq!(
        runner.metadata().binding_names,
        ["blank", "enabled", "items", "minimum", "tag"]
            .map(String::from)
            .into()
    );
    assert!(runner.metadata().info.returns["tag"].references.is_empty());
    runner.run().unwrap();
    let rows = runner.results().unwrap().dataframe();
    assert_eq!(rows.height(), 1);
    assert_eq!(
        rows.column("tag").unwrap().str().unwrap().get(0),
        Some("noun")
    );
    assert_eq!(rows.column("missing").unwrap().null_count(), 1);
    let origin = &runner.provenance()[0].data_sources[0];
    assert_eq!(
        origin.source.as_ref().unwrap().nodes[0].id.as_deref(),
        Some("c")
    );
}

#[test]
fn scalar_let_rejects_structures_and_records() {
    use crate::collections::dataset::dsl::functions::graph::gql_binding;
    let query = crate::gql_return!(matching(node("r"),[]); value = gql_binding("x"));
    let mut runner = Runner::new(Statement::new(query, graph()), None);
    let mut registry = Bindings::default();
    for value in [serde_json::json!([1]), serde_json::json!({"id":1})] {
        registry.set("x", value).unwrap();
        assert!(runner
            .run_with_bindings(&mut registry)
            .unwrap_err()
            .to_string()
            .contains("scalar"));
    }
    registry.set("x", tbl_def!((id: ["x"])).unwrap()).unwrap();
    assert!(runner
        .run_with_bindings(&mut registry)
        .unwrap_err()
        .to_string()
        .contains("use LOAD"));
}

#[test]
fn cached_query_reads_new_scalar_only_after_invalidation() {
    use crate::collections::dataset::dsl::functions::graph::gql_binding;
    let sources = graph();
    let query = matching(node("r"), [])
        .where_expr(gql_col("r", "score").gt(gql_binding("minimum")))
        .returning([Property::new("r", "score").alias("score")]);
    let mut registry = Bindings::default();
    let mut initial = Runner::program(
        [
            Op::scalar("minimum", 1),
            Op::refreshable("cached", Statement::new(query, sources.clone()), 3600000),
            Op::scalar("minimum", 2),
        ],
        read(&sources, "cached"),
        None,
    );
    initial.run_with_bindings(&mut registry).unwrap();
    assert_eq!(initial.results().unwrap().row_count(), 2);
    let mut refresh = Runner::program(
        [Op::Refresh("cached".into())],
        read(&sources, "cached"),
        None,
    );
    refresh.run_with_bindings(&mut registry).unwrap();
    assert_eq!(refresh.results().unwrap().row_count(), 1);
}

#[test]
fn json_load_tracks_sparse_rows_and_replays_nested_data() {
    use crate::collections::dataframe::{pl::DataType, GDSDataFrame, GDSPlan};
    use crate::collections::dataset::dsl::functions::graph::{gql_load, gql_var};
    let input = gql_load("corpus", "r").unwind(gql_col("r", "words"), "word");
    let query = crate::gql_return!(input; word = gql_var("word"), score = gql_col("r","score"), meta = gql_col("r","meta"), tag = gql_col("r","tag"));
    let mut runner = Runner::program(
        [Op::json(
            "corpus",
            serde_json::json!([
                {"words":[],"score":1,"meta":{"lang":"en"}},
                {"words":["birds","fly"],"score":2.5,"meta":{"lang":"en","source":1},"tag":"A"},
                {"words":["birds"],"score":3,"meta":{"source":2}}
            ]),
        )],
        Statement::new(query, graph()),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    let rows = runner.results().unwrap().dataframe();
    assert_eq!(rows.height(), 3);
    assert_eq!(
        rows.column("score").unwrap().f64().unwrap().get(2),
        Some(3.0)
    );
    assert_eq!(rows.column("tag").unwrap().null_count(), 1);
    assert!(
        matches!(rows.column("meta").unwrap().dtype(),DataType::Struct(fields) if fields.len()==2)
    );
    for (row, index) in runner.provenance().iter().zip([1, 1, 2]) {
        let source = &row.data_sources[0];
        assert_eq!(source.data_source.as_deref(), Some("let://corpus"));
        assert_eq!(source.source_index, Some(index));
        assert!(source.source.is_none());
    }
    let base = runner.base().unwrap();
    let plan = GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap()).unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
}

#[test]
fn json_load_cardinality_missing_properties_and_replacement() {
    use serde_json::json;
    let query =
        crate::gql_return!(load("data"); value = gql_col("r","value"), word = gql_col("r","word"));
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    let mut bindings = Bindings::default();
    for (input, count, nulls) in [
        (json!({"word":"birds"}), 1, 1),
        (json!([{"word":"fly"},null,{}]), 3, 3),
        (json!([1, null, 3]), 3, 1),
        (json!(false), 1, 0),
        (json!("local text"), 1, 0),
        (json!([null]), 1, 1),
        (json!([]), 0, 0),
        (json!(null), 0, 0),
    ] {
        bindings.set("data", input).unwrap();
        runner.run_with_bindings(&mut bindings).unwrap();
        let rows = runner.results().unwrap().dataframe();
        assert_eq!(rows.height(), count);
        assert_eq!(rows.column("value").unwrap().null_count(), nulls);
        assert_eq!(runner.provenance().len(), count);
    }
    for invalid in [
        json!([true, 1]),
        json!([{"word":1},{"word":"fly"}]),
        json!([{}, 1]),
    ] {
        bindings.set("data", invalid).unwrap();
        assert!(runner.run_with_bindings(&mut bindings).is_err());
        assert!(runner.results().is_none());
        assert!(runner.provenance().is_empty());
    }
}
