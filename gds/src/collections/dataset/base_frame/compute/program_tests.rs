use super::super::write_set::WriteAction;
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

#[test]
fn runner_flushes_writes_before_let_and_final_match_and_retains_the_first_snapshot() {
    use crate::collections::dataset::dsl::functions::graph::outgoing;
    use serde_json::json;
    let mut target = KnowledgeGraph::empty().unwrap();
    let tokens =
        crate::gql_return!(matching(node("t").with_label("Token"), []); t.text as form, t.id as id);
    let pattern = matching(
        node("t").with_label("Token"),
        [outgoing("r", node("m").with_label("Lemma")).with_type("HAS_LEMMA")],
    );
    let final_query =
        crate::gql_return!(pattern; t.text as form, r.origin as origin, m.text as lemma);
    let mut runner = Runner::program([
        Op::Write(json!({"op":"createNode","label":"Token","ref":"$token","properties":{"text":"ran"}})),
        Op::bind("first",Statement::new(tokens,graph())),
        Op::Write(json!({"op":"setProperties","label":"Token","target":"$token","properties":{"text":"runs"}})),
        Op::Write(json!({"op":"mergeNode","label":"Lemma","ref":"$lemma","key":{"text":"run"}})),
        Op::Write(json!({"op":"createRelationship","ref":"$analysis","type":"HAS_LEMMA","start":"$token","end":"$lemma","properties":{"origin":"$token"}})),
    ], Statement::new(final_query,graph()),None).with_provenance();
    let mut bindings = Bindings::default();
    runner
        .run_on_with_bindings(&mut target, &mut bindings)
        .unwrap();
    let result = runner.write_result().unwrap();
    let token = result.ids["$token"].as_str().unwrap();
    assert_eq!(result.stats["nodesCreated"], 2.0);
    assert_eq!(result.stats["relationshipsCreated"], 1.0);
    assert_eq!(result.changes[3]["start"], "$token");
    let origins = runner.write_provenance();
    assert_eq!(origins.len(), result.changes.len());
    assert_eq!(origins[3].operation, 4);
    let text = runner.trace_property_writes(0, "t", "text").unwrap();
    assert_eq!(text.len(), 1);
    assert_eq!(text[0].write.index, 1);
    let token_history = runner.trace_writes(0, "t").unwrap();
    assert_eq!(
        token_history
            .iter()
            .map(|t| (t.index, t.action))
            .collect::<Vec<_>>(),
        [(0, WriteAction::Created), (1, WriteAction::Updated)]
    );
    assert!(token_history.iter().all(|t| t.id == token));
    assert_eq!(runner.trace_writes(0, "m").unwrap()[0].index, 2);
    assert_eq!(runner.trace_writes(0, "r").unwrap()[0].index, 3);
    assert!(origins.iter().all(|origin| origin.input.is_none()));
    let earlier = bindings.get_entry("first").unwrap().provenance[0]
        .trace_snapshot_writes("form")
        .unwrap();
    let original = earlier[0].writer.as_ref().unwrap();
    assert_eq!(original.write.index, 0);
    assert_eq!(original.write.id, token);
    assert_eq!(original.write.change["properties"]["text"], "ran");
    let first = bindings.get("first").unwrap().records().unwrap();
    let published = runner.results().unwrap();
    for (frame, column, expected) in [
        (first, "form", "ran"),
        (first, "id", token),
        (published, "form", "runs"),
        (published, "origin", token),
        (published, "lemma", "run"),
    ] {
        assert_eq!(
            frame.get_column(column).unwrap().str().unwrap().get(0),
            Some(expected)
        );
    }
    assert_eq!(
        runner.provenance()[0].links[0].id.as_deref(),
        result.ids["$analysis"].as_str()
    );
    assert_eq!(target.link_component().outgoing(token).count(), 1);
    let base = runner.base().unwrap();
    assert_eq!(
        base.path().collect().unwrap().fingerprint(),
        base.node().fingerprint()
    );
    runner.cancel();
    assert!(runner.run_on(&mut target).is_err());
    assert_eq!(target.nodes().row_count(), 2);
    assert!(
        runner.write_result().is_none() && runner.plan().is_none() && runner.results().is_none()
    );
    assert!(runner.provenance().is_empty());
    assert!(runner.write_provenance().is_empty());
}

#[test]
fn failed_write_program_keeps_graph_and_caller_bindings_unchanged() {
    use serde_json::json;
    let mut target = KnowledgeGraph::empty().unwrap();
    let mut bindings = Bindings::default();
    bindings.set("tag", json!("original")).unwrap();
    let invalid = crate::gql_return!(matching(node("t"),[]); t.missing as missing);
    let valid = crate::gql_return!(matching(node("t"),[]); t.id as id);
    let mut runner = Runner::program(
        [
            Op::scalar("tag", "changed"),
            Op::Write(json!({"op":"createNode","label":"Token","ref":"$t"})),
            Op::bind("staged", Statement::new(valid, graph())),
        ],
        Statement::new(invalid, graph()),
        None,
    );
    assert!(runner
        .run_with_bindings(&mut bindings)
        .unwrap_err()
        .to_string()
        .contains("run_on"));
    assert_eq!(bindings.get("tag").unwrap().json().unwrap(), "original");
    assert!(runner
        .run_on_with_bindings(&mut target, &mut bindings)
        .unwrap_err()
        .to_string()
        .contains("missing"));
    assert_eq!(bindings.get("tag").unwrap().json().unwrap(), "original");
    assert!(!bindings.has("staged"));
    assert_eq!(target.nodes().row_count(), 0);
    assert!(runner.write_result().is_none() && runner.plan().is_none());
}

fn lemma_program() -> Runner {
    use crate::collections::dataset::dsl::functions::graph::outgoing;
    let tokens = crate::gql_return!(matching(node("t").with_label("Token"), []);
        t.id as token, t.analysis as analysis, t.lemma as lemma, t.form as form, t.position as position);
    let pattern = matching(
        node("t").with_label("Token"),
        [outgoing("r", node("m").with_label("Lemma")).with_type("HAS_LEMMA")],
    );
    let result = crate::gql_return!(pattern; r.form as form, r.position as position, m.id as lemma);
    Runner::program([
        Op::bind("tokens", Statement::new(tokens, graph())),
        Op::write_each("tokens", serde_json::json!({
            "op":"createRelationship", "type":"HAS_LEMMA",
            "ref":{"$column":"analysis"}, "start":{"$column":"token"}, "end":{"$column":"lemma"},
            "properties":{"form":{"$column":"form"}, "position":{"$column":"position"}}
        })),
        Op::scalar("tokens", "replaced"),
    ], Statement::new(result, graph()), None).with_provenance()
}

macro_rules! corpus { ($second_lemma:literal) => {{
    let nodes = tbl_def!(
        (id: ["t1","t2","run"]),
        (label: ["Token","Token","Lemma"]),
        (analysis: ["$a1","$a2",""]),
        (lemma: ["run",$second_lemma,""]),
        (form: ["runs","ran",""]),
        (position: i64 => [1,2,0]),
    )
    .unwrap();
    KnowledgeGraph::new(nodes, KnowledgeGraph::empty().unwrap().links().clone()).unwrap()
}}; }

#[test]
fn let_records_materialize_lemma_links_in_one_program() {
    let mut runner = lemma_program();
    assert!(runner.metadata().binding_names.contains("tokens"));
    assert!(runner.run().unwrap_err().to_string().contains("run_on"));
    let mut target = corpus!("run");
    let mut bindings = Bindings::default();
    runner
        .run_on_with_bindings(&mut target, &mut bindings)
        .unwrap();
    assert_eq!(bindings.get("tokens").unwrap().json().unwrap(), "replaced");
    let writes = runner.write_result().unwrap();
    assert_eq!(runner.write_provenance().len(), writes.changes.len());
    for (row, origin) in runner.write_provenance().iter().enumerate() {
        assert_eq!(origin.operation, 1);
        let input = origin.input.as_ref().unwrap();
        assert_eq!(&*input.binding, "tokens");
        assert_eq!(input.row, row);
        assert_eq!(input.column("/start"), Some("token"));
        assert!(input.trace_field("/type").unwrap().is_none());
        let field = input.trace_field("/properties/form").unwrap().unwrap();
        assert_eq!(field.value.len(), 1);
        assert_eq!(
            field.value.str().unwrap().get(0),
            writes.changes[row]["properties"]["form"].as_str()
        );
        assert_eq!(
            field.bindings[0].binding.id.as_deref(),
            writes.changes[row]["start"].as_str()
        );
    }
    assert_eq!(writes.stats["relationshipsCreated"], 2.0);
    assert_eq!(writes.changes[0]["properties"]["form"], "runs");
    assert_eq!(writes.changes[1]["properties"]["position"], 2);
    let rows = runner.results().unwrap();
    assert_eq!(rows.row_count(), 2);
    let forms = rows.get_column("form").unwrap();
    let positions = rows.get_column("position").unwrap();
    for (i, form) in forms.str().unwrap().into_no_null_iter().enumerate() {
        let (position, reference) = match form {
            "runs" => (1, "$a1"),
            "ran" => (2, "$a2"),
            _ => panic!("unexpected form {form}"),
        };
        assert_eq!(positions.i64().unwrap().get(i), Some(position));
        let cells = runner.trace_cell_writes(i, "form").unwrap();
        assert_eq!(cells.len(), 1);
        let writer = cells[0].writer.as_ref().unwrap();
        assert_eq!(writer.write.change["ref"], reference);
        let source = writer.trace_source().unwrap().unwrap();
        assert_eq!(source.value.str().unwrap().get(0), Some(form));
        let properties = runner.trace_property_writes(i, "r", "form").unwrap();
        assert_eq!(properties.len(), 1);
        let trace = &properties[0];
        assert_eq!(trace.pointer.as_deref(), Some("/properties/form"));
        assert!(!trace.cleared);
        let cell = trace.trace_source().unwrap().unwrap();
        assert_eq!(cell.value.str().unwrap().get(0), Some(form));
        let history = runner.trace_writes(i, "r").unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].change["ref"], reference);
        assert_eq!(history[0].action, WriteAction::Created);
        let input = history[0].origin.input.as_ref().unwrap();
        let cell = input.trace_field("/properties/form").unwrap().unwrap();
        assert_eq!(cell.value.str().unwrap().get(0), Some(form));
        assert!(runner.trace_writes(i, "t").unwrap().is_empty());
        assert_eq!(
            runner.provenance()[i].links[0].id.as_deref(),
            writes.ids[reference].as_str()
        );
    }
    assert_eq!(target.links().row_count(), 2);
    assert!(runner.trace_writes(2, "r").is_err());
    runner.set_args(None);
    assert!(runner.trace_writes(0, "r").is_err());
    assert!(runner.write_provenance().is_empty());
}

#[test]
fn invalid_second_lemma_rolls_back_first_link_and_let() {
    let mut target = corpus!("missing");
    let mut bindings = Bindings::default();
    let mut runner = lemma_program();
    let err = runner
        .run_on_with_bindings(&mut target, &mut bindings)
        .unwrap_err();
    assert!(err.to_string().contains("missing"), "{err}");
    assert_eq!(target.links().row_count(), 0);
    assert!(!bindings.has("tokens"));
    assert!(runner.write_result().is_none() && runner.results().is_none());
    assert!(runner.provenance().is_empty());
    assert!(runner.write_provenance().is_empty());
}

#[test]
fn row_writes_validate_templates_before_iteration() {
    use serde_json::json;
    let mut target = KnowledgeGraph::empty().unwrap();
    let mut bindings = Bindings::default();
    bindings.set("input", target.nodes().clone()).unwrap();
    let statement = || {
        Statement::new(
            crate::gql_return!(matching(node("t"),[]); t.id as id),
            graph(),
        )
    };
    let program = |change| Runner::program([Op::write_each("input", change)], statement(), None);
    for (change, expected) in [
        (json!({"op":{"$column":"id"}}), "string op"),
        (
            json!({"op":"deleteNode","target":{"$column":"absent"}}),
            "absent",
        ),
    ] {
        let err = program(change)
            .run_on_with_bindings(&mut target, &mut bindings)
            .unwrap_err();
        assert!(err.to_string().contains(expected), "{err}");
    }
    let mut runner = program(json!({"op":"deleteNode","target":{"$column":"id"}}));
    runner
        .run_on_with_bindings(&mut target, &mut bindings)
        .unwrap();
    assert!(runner.write_result().is_none());
    bindings.set("input", json!([])).unwrap();
    assert!(runner
        .run_on_with_bindings(&mut target, &mut bindings)
        .unwrap_err()
        .to_string()
        .contains("record binding"));
}

#[test]
fn caller_records_identify_write_inputs_without_inventing_witnesses() {
    use serde_json::json;
    let mut bindings = Bindings::default();
    bindings
        .set("input", tbl_def!((key:["$token"]), (word:["ran"])).unwrap())
        .unwrap();
    let query = crate::gql_return!(matching(node("t"),[]); t.id as id);
    let mut runner = Runner::program(
        [
            Op::Write(json!({"op":"createNode","label":"Lemma","ref":"$lemma"})),
            Op::write_each(
                "input",
                json!({"op":"createNode","ref":{"$column":"key"},
            "label":"Token","properties":{"form":{"$column":"word"}}}),
            ),
            Op::Drop("input".into()),
        ],
        Statement::new(query, graph()),
        None,
    );
    runner
        .run_on_with_bindings(&mut KnowledgeGraph::empty().unwrap(), &mut bindings.clone())
        .unwrap();
    assert!(runner.write_provenance().is_empty());
    let mut runner = runner.with_provenance();
    runner
        .run_on_with_bindings(&mut KnowledgeGraph::empty().unwrap(), &mut bindings)
        .unwrap();
    assert!(!bindings.has("input"));
    let origins = runner.write_provenance();
    assert_eq!(origins.len(), 2);
    assert!(origins[0].input.is_none());
    let input = origins[1].input.as_ref().unwrap();
    assert_eq!(input.column("/properties/form"), Some("word"));
    assert!(input.source.is_none());
    assert!(input.trace_field("/properties/form").unwrap().is_none());
}

#[test]
fn grouped_write_trace_resolves_actual_targets_once_in_change_order() {
    use super::super::gql_ir::Reducer;
    use crate::collections::dataset::dsl::functions::graph::outgoing;
    use serde_json::json;
    let mut target = corpus!("run");
    let query = matching(
        node("t").with_label("Token"),
        [outgoing("r", node("m").with_label("Lemma")).with_type("HAS_LEMMA")],
    )
    .aggregate([], [Reducer::Sum.of(gql_col("t", "position"), "total")]);
    let mut runner = Runner::program([
        Op::Write(json!({"op":"mergeNode","label":"Lemma","key":{"position":0},"ref":"$m"})),
        Op::Write(json!({"op":"createRelationship","type":"HAS_LEMMA","start":"t2","end":"$m","ref":"$b","properties":{"reviewed":false}})),
        Op::Write(json!({"op":"createRelationship","type":"HAS_LEMMA","start":"t1","end":"$m","ref":"$a"})),
        Op::Write(json!({"op":"mergeRelationship","type":"HAS_LEMMA","start":"t2","end":"run","ref":"$again","onMatch":{"reviewed":true}})),
        Op::Write(json!({"op":"setProperties","type":"HAS_LEMMA","target":{"left_id":"t1","right_id":"run"},"properties":{"reviewed":true}})),
    ],Statement::new(query,graph()),None).with_provenance();
    runner.run_on(&mut target).unwrap();
    let totals = runner.trace_cell_writes(0, "total").unwrap();
    assert_eq!(totals.len(), 2);
    assert!(totals.iter().all(|c| c.writer.is_none()));
    let reviewed = runner.trace_property_writes(0, "r", "reviewed").unwrap();
    assert_eq!(
        reviewed
            .iter()
            .map(|t| (t.write.index, t.pointer.as_deref()))
            .collect::<Vec<_>>(),
        [
            (3, Some("/onMatch/reviewed")),
            (4, Some("/properties/reviewed"))
        ]
    );
    assert!(runner
        .trace_property_writes(0, "m", "position")
        .unwrap()
        .is_empty());
    let links = runner.trace_writes(0, "r").unwrap();
    assert_eq!(
        links.iter().map(|t| t.index).collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    assert_eq!(links[0].id, links[2].id);
    assert_eq!(links[1].id, links[3].id);
    assert_ne!(links[0].id, links[1].id);
    assert_eq!(links[2].action, WriteAction::Matched);
    assert_eq!(links[3].action, WriteAction::Updated);
    let lemma = runner.trace_writes(0, "m").unwrap();
    assert_eq!(lemma.len(), 1);
    assert_eq!(lemma[0].action, WriteAction::Matched);
}

#[test]
fn provider_node_with_same_id_has_no_local_write_history() {
    use super::super::{
        statement_source::StatementSourceProvider, virtual_statement::VirtualStatement,
    };
    use std::sync::{Arc, Mutex};
    let mut target = corpus!("run");
    let read = crate::gql_return!(matching(node("t"),[]); t.id as id);
    let mut definition = VirtualStatement::default();
    definition.set_statement(Some(Statement::new(read.clone(), target.sources())));
    let provider = StatementSourceProvider::for_node(Arc::new(Mutex::new(definition)), None);
    let mut runner = Runner::program([
        Op::Write(serde_json::json!({"op":"setProperties","target":"t1","label":"Token","properties":{"form":"running"}}))
    ], Statement::new(read,graph()).with_node_provider(Arc::new(provider)),None).with_provenance();
    runner.run_on(&mut target).unwrap();
    let row = runner
        .provenance()
        .iter()
        .position(|row| row.nodes[0].id.as_deref() == Some("t1"))
        .unwrap();
    assert!(runner.trace_writes(row, "t").unwrap().is_empty());
}

#[test]
fn property_history_follows_merge_branches_and_escaped_keys() {
    use serde_json::json;
    let mut target = KnowledgeGraph::empty().unwrap();
    let read = crate::gql_return!(matching(node("t"),[]); t.form as form, t.pos as pos);
    let mut runner = Runner::program([
        Op::Write(json!({"op":"mergeNode","ref":"$t","label":"Token",
            "key":{"form":"runs","pos":"unknown","rank":2},
            "onCreate":{"pos":"N","rank":null,"a/b~c":"surface"}})),
        Op::Write(json!({"op":"mergeNode","ref":"$again","label":"Token",
            "key":{"form":"runs"},"onCreate":{"form":"ignored"},"onMatch":{"pos":"V"}})),
        Op::Write(json!({"op":"addLabels","target":"$t","label":"Word","properties":{"pos":"ignored"}})),
    ], Statement::new(read,graph()),None).with_provenance();
    runner.run_on(&mut target).unwrap();
    for (name, index, pointer) in [
        ("form", 0, "/key/form"),
        ("pos", 1, "/onMatch/pos"),
        ("a/b~c", 0, "/onCreate/a~1b~0c"),
    ] {
        let traces = runner.trace_property_writes(0, "t", name).unwrap();
        assert_eq!(traces.len(), 1);
        let trace = &traces[0];
        assert_eq!(trace.write.index, index);
        assert_eq!(trace.pointer.as_deref(), Some(pointer));
        assert_eq!(
            trace.write.change.pointer(pointer).unwrap().as_str(),
            target
                .nodes()
                .get_column(name)
                .unwrap()
                .str()
                .unwrap()
                .get(0)
        );
        assert!(trace.trace_source().unwrap().is_none());
    }
    assert!(runner
        .trace_property_writes(0, "t", "rank")
        .unwrap()
        .is_empty());
}

#[test]
fn replacement_and_explicit_null_have_distinct_property_traces() {
    use serde_json::json;
    let mut target = corpus!("run");
    let read = crate::gql_return!(matching(node("t").with_label("Lemma"),[]); t.form as form, t.position as position, t.lemma as lemma);
    let mut runner = Runner::program([
        Op::Write(json!({"op":"replaceProperties","target":"run","properties":{"form":"run","lemma":"run"}})),
        Op::Write(json!({"op":"setProperties","target":"run","properties":{"lemma":null,"absent":null}})),
        Op::Write(json!({"op":"setProperties","target":"t1","properties":{"later":"new"}})),
    ], Statement::new(read,graph()),None).with_provenance();
    runner.run_on(&mut target).unwrap();
    for (name, index, pointer, cleared) in [
        ("form", 0, Some("/properties/form"), false),
        ("position", 0, None, true),
        ("lemma", 1, Some("/properties/lemma"), true),
    ] {
        let traces = runner.trace_property_writes(0, "t", name).unwrap();
        assert_eq!(traces.len(), 1);
        let trace = &traces[0];
        assert_eq!(trace.write.index, index);
        assert_eq!(trace.pointer.as_deref(), pointer);
        assert_eq!(trace.cleared, cleared);
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column(name)
                .unwrap()
                .null_count(),
            usize::from(cleared)
        );
    }
    for name in ["id", "label", "absent", "later"] {
        assert!(runner
            .trace_property_writes(0, "t", name)
            .unwrap()
            .is_empty());
    }
}

#[test]
fn computed_cell_follows_selected_case_inputs_through_with_rebinding() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{gql_case, gql_var};
    use serde_json::json;
    let choice = gql_case(gql_col("t", "position").eq(lit(1i64)), gql_col("t", "form"))
        .when(
            gql_col("t", "position").eq(lit(2i64)),
            gql_col("t", "lemma"),
        )
        .otherwise(gql_col("t", "analysis"));
    let tokens = crate::gql_with!(matching(node("t").with_label("Token"),[]); choice = choice);
    let tokens = crate::gql_with!(tokens; old = gql_var("choice"), choice = lit("new"));
    let read = crate::gql_return!(tokens; word = gql_var("old"), current = gql_var("choice"),
        doubled = gql_col("t","position") * lit(2i64));
    let mut runner = Runner::program([
        Op::Write(json!({"op":"setProperties","target":"t1","properties":{"form":"run","lemma":"run","analysis":"run","position":1}})),
        Op::Write(json!({"op":"setProperties","target":"t2","properties":{"form":"run","lemma":"run","analysis":"run","position":2}})),
    ],Statement::new(read,graph()),None).with_provenance();
    let mut target = corpus!("run");
    runner.run_on(&mut target).unwrap();
    for i in 0..2 {
        let structural = runner.trace_row(i).unwrap();
        assert_eq!(structural["word"].bindings.len(), 4);
        let word = runner.trace_cell_writes(i, "word").unwrap();
        let id = word[0].input.binding.id.as_deref().unwrap();
        let (index, selected) = if id == "t1" {
            (0, "form")
        } else {
            (1, "lemma")
        };
        assert_eq!(word.len(), 2);
        for trace in word {
            assert!([selected, "position"].contains(&trace.input.reference.property.as_str()));
            assert_eq!(trace.writer.unwrap().write.index, index);
        }
        assert!(runner.trace_cell_writes(i, "current").unwrap().is_empty());
        let doubled = runner.trace_cell_writes(i, "doubled").unwrap();
        assert_eq!(doubled[0].writer.as_ref().unwrap().write.index, index);
    }
    assert!(runner.trace_cell_writes(2, "word").is_err());
    assert!(runner.trace_cell_writes(0, "unknown").is_err());
}

#[test]
fn reducer_cell_preserves_occurrences_of_the_same_writer() {
    use super::super::gql_ir::Reducer;
    use crate::collections::dataset::dsl::functions::graph::outgoing;
    use serde_json::json;
    let query = matching(node("t"), [outgoing("r", node("m")).with_type("HAS_LEMMA")])
        .aggregate([], [Reducer::Sum.of(gql_col("m", "position"), "total")]);
    let mut runner = Runner::program(
        [
            Op::Write(json!({"op":"setProperties","target":"run","properties":{"position":4}})),
            Op::Write(
                json!({"op":"createRelationship","ref":"$one","type":"HAS_LEMMA","start":"t1","end":"run"}),
            ),
            Op::Write(
                json!({"op":"createRelationship","ref":"$two","type":"HAS_LEMMA","start":"t2","end":"run"}),
            ),
        ],
        Statement::new(query, graph()),
        None,
    );
    assert!(runner.trace_cell_writes(0, "total").is_err());
    runner = runner.with_provenance();
    let mut target = corpus!("run");
    runner.run_on(&mut target).unwrap();
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("total")
            .unwrap()
            .i64()
            .unwrap()
            .get(0),
        Some(8)
    );
    assert_eq!(
        runner
            .trace_property_writes(0, "m", "position")
            .unwrap()
            .len(),
        1
    );
    let walk = runner.walk_cell_writes(0, "total", 2).unwrap();
    assert_eq!(
        walk.iter()
            .map(|(depth, trace)| (*depth, trace.input.input_index))
            .collect::<Vec<_>>(),
        [(0, 0), (0, 1)]
    );
    let cells = runner.trace_cell_writes(0, "total").unwrap();
    assert_eq!(cells.len(), 2);
    for (i, cell) in cells.iter().enumerate() {
        assert_eq!(cell.input.input_index, i);
        assert_eq!(cell.writer.as_ref().unwrap().write.index, 0);
    }
}

#[test]
fn refreshed_let_retains_its_graph_writers_across_runs() {
    use serde_json::json;
    let mut graph_store = corpus!("run");
    let mut bindings = Bindings::default();
    let lemma = crate::gql_return!(matching(node("m").with_label("Lemma"),[]); m.form as form, m.position as position);
    let loaded = crate::gql_return!(load("earlier"); r.form as word, r.position as number);
    let mut first = Runner::program([
        Op::Write(json!({"op":"setProperties","target":"run","properties":{"form":"run"}})),
        Op::refreshable("earlier",Statement::new(lemma,graph()),60_000),
        Op::Write(json!({"op":"setProperties","target":"run","properties":{"form":"running","position":7}})),
        Op::Refresh("earlier".into()),
    ],Statement::new(loaded.clone(),graph()),None).with_provenance();
    first
        .run_on_with_bindings(&mut graph_store, &mut bindings)
        .unwrap();
    drop(first);
    let mut second = Runner::program([
        Op::Write(json!({"op":"setProperties","target":"run","properties":{"form":"ran","position":8}})),
        Op::Refresh("earlier".into()),
    ],Statement::new(loaded,graph()),None).with_provenance();
    second
        .run_on_with_bindings(&mut graph_store, &mut bindings)
        .unwrap();
    assert_eq!(
        second.write_result().unwrap().changes[0]["properties"]["form"],
        "ran"
    );
    let walk = second.walk_cell_writes(0, "word", 2).unwrap();
    assert_eq!(walk.len(), 2);
    assert_eq!(
        walk[1].1.writer.as_ref().unwrap().write.change["properties"]["form"],
        "run"
    );
    let word = second.trace_cell_writes(0, "word").unwrap();
    assert!(word[0].writer.is_none());
    let source = word[0].input.trace_source_writes().unwrap().unwrap();
    let before = source[0].writer.as_ref().unwrap();
    assert_eq!(before.write.index, 0);
    assert_eq!(before.write.change["properties"]["form"], "run");
    assert_eq!(source[0].input.value.str().unwrap().get(0), Some("run"));
    let number = second.trace_cell_writes(0, "number").unwrap();
    let inherited = number[0].input.trace_source_writes().unwrap().unwrap();
    assert!(inherited[0].writer.is_none());
    assert_eq!(inherited[0].input.value.i64().unwrap().get(0), Some(0));
}

#[test]
fn snapshot_keeps_row_driven_writer_and_its_source_after_replacement() {
    use serde_json::json;
    let mut target = corpus!("run");
    let tokens =
        crate::gql_return!(matching(node("t").with_label("Token"),[]); t.id as id, t.form as form);
    let read = crate::gql_return!(load("saved"); r.form as word);
    let mut runner = Runner::program([
        Op::bind("tokens",Statement::new(tokens.clone(),graph())),
        Op::write_each("tokens",json!({"op":"setProperties","target":{"$column":"id"},"properties":{"form":{"$column":"form"}}})),
        Op::bind("saved",Statement::new(tokens,graph())),
        Op::Drop("tokens".into()),
        Op::Write(json!({"op":"replaceProperties","target":"t1","properties":{"form":"replaced"}})),
    ],Statement::new(read,graph()),None).with_provenance();
    runner.run_on(&mut target).unwrap();
    for row in 0..2 {
        let walk = runner.walk_cell_writes(row, "word", 3).unwrap();
        assert_eq!(
            walk.iter()
                .map(|(depth, input)| (*depth, input.writer.is_some()))
                .collect::<Vec<_>>(),
            [(0, false), (1, true), (2, false)]
        );
        assert_eq!(walk[1].1.input.binding.id, walk[2].1.input.binding.id);
        assert!(runner.walk_cell_writes(row, "word", 2).is_err());
        let result = runner.trace_cell_writes(row, "word").unwrap();
        let saved = result[0].input.trace_source_writes().unwrap().unwrap();
        let writer = saved[0].writer.as_ref().unwrap();
        assert_eq!(writer.write.origin.operation, 1);
        let token = writer.trace_source().unwrap().unwrap();
        assert_eq!(
            token.bindings[0].binding.id.as_deref(),
            Some(writer.write.id)
        );
        assert_eq!(
            token.value.str().unwrap().get(0),
            result[0].input.value.str().unwrap().get(0)
        );
    }
}
