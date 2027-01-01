use super::super::{
    gql_ir::{AstNode, ExpressionItem, OrderItem, Property, Reducer},
    graph_source::GraphSources,
    kg::KnowledgeGraph,
    statement::Statement,
    statement_source::StatementSourceProvider,
    virtual_statement::VirtualStatement,
};
use super::{BindingOperation, Runner};
use crate::collections::dataframe::lit;
use crate::collections::dataset::dsl::functions::graph::{
    gql_col, gql_var, incoming, matching, node, outgoing,
};
use crate::{gql_return, tbl_def};
use std::sync::{Arc, Mutex};

fn graph() -> GraphSources {
    let nodes = tbl_def!((id: ["a", "b", "c"]), (label: ["Item", "Item", "Item"]), (score: i64 => [2, 4, 7])).unwrap();
    let links = tbl_def!(
        (id: ["ab1", "ab2", "bc"]), (source: ["a", "a", "b"]), (target: ["b", "b", "c"]),
        (kind: ["USES", "USES", "USES"]), (weight: i64 => [2, 3, 4]),
    )
    .unwrap();
    KnowledgeGraph::new(nodes, links).unwrap().sources()
}
fn traversal() -> AstNode {
    matching(
        node("a").with_label("Item"),
        [outgoing("r", node("b")).with_type("USES")],
    )
}

#[test]
fn match_boundaries_preserve_bindings_witnesses_and_replay() {
    use crate::collections::dataset::{
        base_frame::api::{BaseFrame, Link, Path},
        core::ConceptDriver,
        Rows,
    };

    let nodes = tbl_def!((id: ["t1", "t2", "run"]), (label: ["Token", "Token", "Lemma"])).unwrap();
    let links = tbl_def!(
        (id: ["a", "b", "c"]), (source: ["t1", "t1", "t2"]), (target: ["run", "run", "run"]),
        (kind: ["HAS_LEMMA", "HAS_LEMMA", "HAS_LEMMA"]),
    )
    .unwrap();
    let sources = KnowledgeGraph::new(nodes, links).unwrap().sources();
    let first = outgoing("r", node("m").with_label("Lemma")).with_type("HAS_LEMMA");
    let back = incoming("s", node("t")).with_type("HAS_LEMMA");
    let walk = matching(node("t").with_label("Token"), [first.clone()]);
    let two = vec!["ab", "ba"];
    for (pattern, expected) in [
        (matching(node("t"), [first, back.clone()]), two.clone()),
        (walk.clone().and_pattern(node("m"), [back.clone()]), two),
        (
            walk.clone().then_match(node("m"), [back]),
            vec!["aa", "ab", "ba", "bb", "cc"],
        ),
        (
            walk.and_pattern(node("m"), [incoming("s", node("u"))]),
            vec!["ab", "ac", "ba", "bc", "ca", "cb"],
        ),
    ] {
        let query = gql_return!(pattern; r.id as first, s.id as second);
        let local = BaseFrame::match_pattern(&query, &sources).unwrap();
        let deferred =
            BaseFrame::collect_link(Link::match_pattern(&query, &sources).unwrap()).unwrap();
        let statement = Statement::new(query, sources.clone());
        let bound = BaseFrame::gql(&statement, None, None).unwrap();
        let mut runner = Runner::new(statement, None).with_provenance();
        runner.run().unwrap();
        for base in [&local, &deferred, &bound, runner.base().unwrap()] {
            let pairs = Rows::of_base("match", "pairs", base)
                .text_pairs("first", "second")
                .unwrap();
            assert_eq!(
                pairs.into_iter().map(|(r, s)| r + &s).collect::<Vec<_>>(),
                expected
            );
            let reopened = Path::from_frames(&base.path().frames().unwrap()).unwrap();
            assert_eq!(
                reopened.collect().unwrap().fingerprint(),
                base.node().fingerprint()
            );
        }
        let pairs: Vec<_> = runner
            .provenance()
            .iter()
            .map(|row| {
                let r = row.binding("r").unwrap();
                let s = row.binding("s").unwrap();
                assert_eq!(r.path[1], s.path[0]);
                let end = if row.binding("u").is_some() { "u" } else { "t" };
                assert_eq!(row.binding(end).unwrap().id.as_ref(), Some(&s.path[1]));
                assert_eq!(row.nodes.len(), if end == "u" { 3 } else { 2 });
                r.id.clone().unwrap() + s.id.as_deref().unwrap()
            })
            .collect();
        assert_eq!(pairs, expected);
    }
}

#[test]
fn match_boundaries_keep_claims_local_and_validate_names() {
    let count = |pattern: AstNode| {
        let query = gql_return!(pattern; r.id as first);
        query
            .lower_sources(&graph())
            .map(|frame| frame.collect().unwrap().height())
    };
    let back = || incoming("s", node("a"));
    // Commas after the second MATCH share s's scope, never r's.
    let one = traversal()
        .then_match(node("b"), [back()])
        .and_pattern(node("a"), [outgoing("u", node("b"))]);
    assert_eq!(count(one).unwrap(), 4);
    let mut anonymous = back();
    anonymous.variable = None;
    assert_eq!(
        count(traversal().and_pattern(node("b"), [anonymous])).unwrap(),
        2
    );
    assert_eq!(
        count(traversal().then_match(node("b"), [incoming("r", node("a"))])).unwrap(),
        3
    );
    assert!(count(traversal().and_pattern(node("b"), [incoming("r", node("a"))])).is_err());
    assert!(count(traversal().then_match(node("r"), [])).is_err());
    let filtered = traversal().where_expr(gql_col("r", "weight").eq(lit(2i64)));
    assert_eq!(
        count(filtered.clone().then_match(node("b"), [back()])).unwrap(),
        2
    );
    assert!(count(filtered.and_pattern(node("b"), [back()])).is_err());
    assert_eq!(
        count(traversal().and_pattern(node("independent"), [])).unwrap(),
        9
    );
    assert_eq!(
        count(traversal().then_match(node("a").with_identity(lit("c")), [])).unwrap(),
        0
    );
}

#[test]
fn cross_binding_filter_replays_with_both_parallel_link_witnesses() {
    let query = traversal()
        .where_expr(gql_col("a", "score").lt(gql_col("b", "score")))
        .where_expr(gql_col("r", "weight").lt(gql_col("b", "score")))
        .where_expr(gql_col("a", "id").eq_missing(lit("a")))
        .returning([Property::new("b", "id").alias("target")]);
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let links: Vec<_> = runner
        .provenance()
        .iter()
        .map(|group| group.binding("r").unwrap().id.as_deref().unwrap())
        .collect();
    assert_eq!(links, ["ab1", "ab2"]);
    assert_eq!(
        base.path().collect().unwrap().fingerprint(),
        base.node().fingerprint()
    );
}

#[test]
fn equal_outputs_keep_distinct_link_ids_and_typed_cell_values() {
    let query = traversal().where_expr(gql_col("b", "score").eq(lit(4i64)));
    let query = gql_return!(query;
        n0_id = gql_col("b", "score"),
        weighted = gql_col("b", "score") * gql_col("r", "weight"),
        __fq_provenance_0 = lit("literal"),
    );
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    assert_eq!(
        base.dataframe().column_names(),
        ["n0_id", "weighted", "__fq_provenance_0"]
    );
    assert_eq!(
        base.path().collect().unwrap().column_names(),
        base.dataframe().column_names()
    );
    let report = runner.lineage().unwrap();
    assert_eq!(report.rows.len(), 2);
    assert!(runner.trace_row(2).is_err());
    let mut ids = Vec::new();
    for (index, trace) in report.rows.iter().enumerate() {
        let row = &runner.provenance()[index];
        assert_eq!(row.nodes[0].id.as_deref(), Some("a"));
        assert_eq!(row.nodes[0].label.as_deref(), Some("Item"));
        assert_eq!(row.links[0].path, ["a", "b"]);
        let id = row.links[0].id.as_deref().unwrap();
        ids.push(id);
        let weight = if id == "ab1" { 2 } else { 3 };
        assert_eq!(trace["n0_id"].value.i64().unwrap().get(0), Some(4));
        assert!(trace["__fq_provenance_0"].bindings.is_empty());
        let cell = &trace["weighted"];
        assert_eq!(cell.value.i64().unwrap().get(0), Some(4 * weight));
        assert_eq!(cell.bindings.len(), 2);
        let link = cell
            .bindings
            .iter()
            .find(|b| b.reference.alias == "r")
            .unwrap();
        assert_eq!(link.binding.id.as_deref(), Some(id));
        assert_eq!(link.value.i64().unwrap().get(0), Some(weight));
    }
    ids.sort();
    assert_eq!(ids, ["ab1", "ab2"]);
    runner.set_args(None);
    assert!(runner.provenance().is_empty());
    runner.run().unwrap();
    runner.cancel();
    assert!(runner.run().is_err());
    assert!(runner.provenance().is_empty());
    assert!(runner.lineage().unwrap().rows.is_empty());
}

#[test]
fn anonymous_incoming_and_optional_miss_preserve_slots() {
    let mut edge = incoming("ignored", node("a"));
    edge.variable = None;
    let query = AstNode::OptionalLink {
        input: Box::new(matching(node("b"), [edge])),
        source: "b".into(),
        target: "a".into(),
        variable: "s".into(),
        kind: Some("ABSENT".into()),
    }
    .returning([Property::new("s", "weight").alias("missing")]);
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.provenance().len(), 3);
    for row in runner.provenance() {
        let link = &row.links[0];
        assert!(link.alias.is_none());
        assert_eq!(link.path[0], row.nodes[0].id.as_deref().unwrap());
        assert_eq!(link.path[1], row.nodes[1].id.as_deref().unwrap());
        assert!(row.links[1].id.is_none());
        assert!(row.links[1].path.is_empty());
    }
    assert_eq!(
        runner.trace_row(0).unwrap()["missing"].bindings[0]
            .value
            .null_count(),
        1
    );
}

#[test]
fn filtered_load_traces_original_position_through_refresh_and_let() {
    let sources = graph();
    let first = gql_return!(matching(node("n"), []); n.score as score);
    let load = |name: &str| AstNode::LoadBinding {
        name: name.into(),
        variable: "item".into(),
    };
    let filtered = load("items").where_expr(gql_col("item", "score").gt(lit(5i64)));
    let middle = gql_return!(filtered; item.score as score);
    let last = gql_return!(load("high"); item.score as result);
    let mut runner = Runner::program(
        [
            BindingOperation::refreshable("items", Statement::new(first, sources.clone()), 60000),
            BindingOperation::Refresh("items".into()),
            BindingOperation::bind("high", Statement::new(middle, sources.clone())),
        ],
        Statement::new(last, sources),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.provenance().len(), 1);
    let high = &runner.provenance()[0].data_sources[0];
    assert_eq!(high.data_source.as_deref(), Some("let://high"));
    let items = &high.source.as_ref().unwrap().data_sources[0];
    assert_eq!(items.data_source.as_deref(), Some("let://items"));
    assert_eq!(
        items.source.as_ref().unwrap().nodes[0].id.as_deref(),
        Some("c")
    );
}

#[test]
fn virtual_node_and_link_sources_retain_the_inner_row() {
    let sources = graph();
    let provider = |query| {
        let mut definition = VirtualStatement::default();
        definition.set_statement(Some(Statement::new(query, sources.clone())));
        Arc::new(Mutex::new(definition))
    };
    let nodes =
        gql_return!(matching(node("n"), []); n.id as id, n.label as label, n.score as score);
    let links = gql_return!(traversal(); r.id as id, r.source as source, r.target as target, r.kind as kind);
    let query = gql_return!(traversal(); b.score as result);
    let statement = Statement::new(query, sources.clone())
        .with_node_provider(Arc::new(StatementSourceProvider::for_node(
            provider(nodes),
            None,
        )))
        .with_link_provider(Arc::new(StatementSourceProvider::for_link(
            provider(links),
            None,
        )));
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.provenance().len(), 3);
    assert_eq!(runner.source_stats().scans, 2);
    for row in runner.provenance() {
        let node = &row.nodes[1];
        let link = &row.links[0];
        assert_eq!(node.source.as_ref().unwrap().nodes[0].id, node.id);
        assert_eq!(link.source.as_ref().unwrap().links[0].id, link.id);
    }
}

#[test]
fn untraced_results_keep_structural_lineage_and_sink_requires_no_capture() {
    let query = gql_return!(traversal(); b.score as result);
    let mut runner = Runner::new(Statement::new(query, graph()), None);
    runner.run().unwrap();
    assert!(runner.provenance().is_empty());
    let trace = runner.trace_row(0).unwrap();
    assert!(trace["result"].bindings.is_empty());
    assert_eq!(trace["result"].lineage.references.len(), 1);
    let mut runner = runner.with_provenance();
    assert!(runner
        .run_with_row_sink(|_| panic!("no rows expected"))
        .is_err());
    assert!(runner.base().is_none());
}

#[test]
fn later_traced_load_follows_a_renamed_property_from_an_ordinary_let() {
    use super::super::bindings::Bindings;
    let sources = graph();
    let query = gql_return!(matching(node("n"), []); n.score as original);
    let load = AstNode::LoadBinding {
        name: "saved".into(),
        variable: "item".into(),
    };
    let read = Statement::new(gql_return!(load; item.original as answer), sources.clone());
    let mut bindings = Bindings::default();
    let mut producer = Runner::program(
        [BindingOperation::bind(
            "saved",
            Statement::new(query, sources),
        )],
        read.clone(),
        None,
    );
    producer.run_with_bindings(&mut bindings).unwrap();
    assert!(producer.provenance().is_empty());
    let mut consumer = Runner::new(read, None).with_provenance();
    consumer.run_with_bindings(&mut bindings).unwrap();
    let trace = consumer.trace_row(1).unwrap();
    let original = trace["answer"].bindings[0].trace_source().unwrap().unwrap();
    let read = &original.bindings[0];
    assert_eq!(read.reference.property, "score");
    assert_eq!(read.binding.id.as_deref(), Some("b"));
    assert_eq!(read.value.i64().unwrap().get(0), Some(4));
    assert!(read.trace_source().unwrap().is_none());
}

fn load_binding(name: &str) -> AstNode {
    AstNode::LoadBinding {
        name: name.into(),
        variable: "row".into(),
    }
}

fn definition(query: AstNode, sources: &GraphSources) -> Arc<Mutex<VirtualStatement>> {
    let mut definition = VirtualStatement::default();
    definition.set_statement(Some(Statement::new(query, sources.clone())));
    Arc::new(Mutex::new(definition))
}

#[test]
fn program_let_feeds_virtual_nodes_and_links_and_retains_both_origins() {
    let sources = graph();
    let items = gql_return!(matching(node("item"), []); item.id as id, item.score as score);
    let uses = gql_return!(traversal(); r.id as id, r.source as source, r.target as target, r.weight as weight);
    let nodes = gql_return!(load_binding("items"); row.id as id, row.score as amount);
    let links = gql_return!(load_binding("uses"); row.id as id, row.source as source, row.target as target, row.weight as cost);
    let query = gql_return!(matching(node("x"), [outgoing("edge", node("y"))]); y.amount as amount, edge.cost as cost);
    let statement = Statement::new(query, sources.clone())
        .with_node_provider(Arc::new(StatementSourceProvider::for_node(
            definition(nodes, &sources),
            None,
        )))
        .with_link_provider(Arc::new(StatementSourceProvider::for_link(
            definition(links, &sources),
            None,
        )));
    let mut runner = Runner::program(
        [
            BindingOperation::bind("items", Statement::new(items, sources.clone())),
            BindingOperation::bind("uses", Statement::new(uses, sources)),
        ],
        statement,
        None,
    )
    .with_provenance();
    for _ in 0..2 {
        runner.run().unwrap();
        assert_eq!(runner.source_stats().scans, 2);
        assert_eq!(runner.provenance().len(), 3);
        for cells in runner.lineage().unwrap().rows {
            for (column, name, property) in [
                ("amount", "let://items", "score"),
                ("cost", "let://uses", "weight"),
            ] {
                let outer = &cells[column].bindings[0];
                let through = outer.trace_source().unwrap().unwrap();
                let loaded = &through.bindings[0];
                assert_eq!(loaded.binding.data_source.as_deref(), Some(name));
                let origin = loaded.trace_source().unwrap().unwrap();
                assert_eq!(origin.bindings[0].reference.property, property);
                assert_eq!(origin.bindings[0].binding.id, outer.binding.id);
                assert_eq!(
                    origin.value.i64().unwrap().get(0),
                    outer.value.i64().unwrap().get(0)
                );
            }
        }
    }
}

fn read_virtual(name: &str) -> Statement {
    let sources = graph();
    let query = gql_return!(load_binding(name); row.id as id);
    let provider = StatementSourceProvider::for_node(definition(query, &sources), None);
    let read = gql_return!(matching(node("n"), []); n.id as id);
    Statement::new(read, sources).with_node_provider(Arc::new(provider))
}

#[test]
fn same_virtual_query_sees_current_registry_and_never_leaks_across_runs() {
    use super::super::bindings::Bindings;
    let mut runner = Runner::new(read_virtual("input"), None);
    let mut first = Bindings::default();
    let mut second = Bindings::default();
    first.set("input", tbl_def!((id: ["a"])).unwrap()).unwrap();
    second.set("input", tbl_def!((id: ["b"])).unwrap()).unwrap();
    let mut observed = Vec::new();
    for registry in [&mut first, &mut second] {
        runner
            .run_with_bindings_and_row_sink(registry, |row| {
                observed.push(row.get_column("id")?.str()?.get(0).unwrap().to_owned());
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(observed, ["a", "b"]);
    assert!(runner.run().unwrap_err().to_string().contains("input"));
    first
        .set("input", tbl_def!((id: ["c", "d"])).unwrap())
        .unwrap();
    runner.run_with_bindings(&mut first).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 2);
    assert!(first.has("input"));
}

#[test]
fn refresh_cycle_through_virtual_load_is_detected_and_recoverable() {
    use super::super::bindings::Bindings;
    let mut bindings = Bindings::default();
    let seed = tbl_def!((id: ["old"])).unwrap();
    bindings
        .register_refreshable("cached", seed.clone(), read_virtual("input"), 60000)
        .unwrap();
    bindings
        .register_refreshable("input", seed, read_virtual("cached"), 60000)
        .unwrap();
    bindings.invalidate("cached");
    bindings.invalidate("input");
    let error = bindings.materialize("cached").unwrap_err();
    assert!(error.to_string().contains("Cyclic refreshable"), "{error}");
    bindings.delete("input");
    bindings
        .set("input", tbl_def!((id: ["fresh"])).unwrap())
        .unwrap();
    bindings.materialize("cached").unwrap();
    let data = bindings.get("cached").unwrap().records().unwrap();
    assert_eq!(
        data.get_column("id").unwrap().str().unwrap().get(0),
        Some("fresh")
    );
    assert_eq!(bindings.get_entry("cached").unwrap().provenance.len(), 1);
}

#[test]
fn grouped_reducers_preserve_parallel_links_and_ordered_inputs() {
    let query = crate::gql_with!(traversal(); weight = gql_col("r","weight"));
    let query = query.aggregate(
        [ExpressionItem::new(gql_col("b", "id"), "target")],
        [
            Reducer::Count.of(lit(1i64), "n"),
            Reducer::Sum.of(gql_var("weight"), "total"),
            Reducer::Avg.of(gql_var("weight"), "average"),
            Reducer::Min.of(gql_var("weight"), "low"),
            Reducer::Max.of(gql_var("weight"), "high"),
            Reducer::Collect.of(gql_col("a", "score") * gql_var("weight"), "products"),
        ],
    );
    let mut runner = Runner::new(Statement::new(query.clone(), graph()), None).with_provenance();
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.row_count(), 2);
    assert_eq!(
        result.column_names(),
        ["target", "n", "total", "average", "low", "high", "products"]
    );
    let index = result
        .get_column("target")
        .unwrap()
        .str()
        .unwrap()
        .iter()
        .position(|x| x == Some("b"))
        .unwrap();
    let trace = runner.trace_row(index).unwrap();
    assert_eq!(trace["n"].value.u32().unwrap().get(0), Some(2));
    assert_eq!(trace["average"].value.f64().unwrap().get(0), Some(2.5));
    for (name, expected) in [("total", 5), ("low", 2), ("high", 3)] {
        assert_eq!(trace[name].value.i64().unwrap().get(0), Some(expected));
    }
    let products = trace["products"]
        .value
        .list()
        .unwrap()
        .get_as_series(0)
        .unwrap();
    let group = &runner.provenance()[index];
    assert_eq!(group.rows().len(), 2);
    assert_eq!(group.nodes.len(), 2);
    assert_eq!(group.links.len(), 2);
    assert_eq!(runner.provenance()[1 - index].rows().len(), 1);
    assert!(group.binding("r").is_none());
    let mut ids = Vec::new();
    for (i, segment) in group.rows().enumerate() {
        let link = segment.binding("r").unwrap();
        ids.push(link.id.as_deref().unwrap());
        let expected = if link.id.as_deref() == Some("ab1") {
            4
        } else {
            6
        };
        assert_eq!(products.i64().unwrap().get(i), Some(expected));
        assert_eq!(
            trace["products"].inputs.unwrap().i64().unwrap().get(i),
            Some(expected)
        );
        assert_eq!(
            trace["products"]
                .bindings
                .iter()
                .filter(|b| b.input_index == i)
                .count(),
            2
        );
    }
    ids.sort();
    assert_eq!(ids, ["ab1", "ab2"]);
    let base = runner.base().unwrap();
    assert_eq!(
        base.path().collect().unwrap().fingerprint(),
        base.node().fingerprint()
    );
    let plain = Statement::new(query, graph()).run(None, None).unwrap();
    assert_eq!(plain.row_count(), 2);
    assert_eq!(plain.column_names(), result.column_names());
}

#[test]
fn global_reducers_preserve_null_positions_and_empty_input() {
    use crate::collections::dataframe::{pl::NULL, when};
    for empty in [false, true] {
        let score = gql_col("n", "score");
        let value = when(score.clone().gt(lit(2i64)))
            .then(score)
            .otherwise(lit(NULL));
        let query = matching(node("n"), []).where_expr(lit(!empty)).aggregate(
            [],
            [
                Reducer::Count.of(lit(1i64), "rows"),
                Reducer::Count.of(value.clone(), "count"),
                Reducer::Sum.of(value.clone(), "total"),
                Reducer::Avg.of(value.clone(), "avg"),
                Reducer::Collect.of(value, "scores"),
            ],
        );
        let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
        runner.run().unwrap();
        let trace = runner.trace_row(0).unwrap();
        let n = if empty { 0 } else { 3 };
        assert_eq!(runner.provenance()[0].rows().len(), n);
        assert_eq!(trace["rows"].value.u32().unwrap().get(0), Some(n as u32));
        assert_eq!(
            trace["count"].value.u32().unwrap().get(0),
            Some(if empty { 0 } else { 2 })
        );
        assert_eq!(
            trace["total"].value.i64().unwrap().get(0),
            (!empty).then_some(11)
        );
        assert_eq!(
            trace["avg"].value.f64().unwrap().get(0),
            (!empty).then_some(11.0 / 3.0)
        );
        let values = trace["scores"].inputs.unwrap().i64().unwrap();
        assert_eq!(values.len(), n);
        let scores = trace["scores"]
            .value
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap();
        assert_eq!(
            scores.i64().unwrap().iter().collect::<Vec<_>>(),
            values
                .iter()
                .filter(Option::is_some)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn aggregate_traces_cross_let_and_load_in_both_directions() {
    let load = |name: &str| AstNode::LoadBinding {
        name: name.into(),
        variable: "row".into(),
    };
    let first = gql_return!(matching(node("n"),[]); n.score as score);
    let second = load("scores")
        .where_expr(gql_col("row", "score").gt(lit(2i64)))
        .aggregate([], [Reducer::Sum.of(gql_col("row", "score"), "total")]);
    let last = gql_return!(load("sums"); row.total as result);
    let mut runner = Runner::program(
        [
            BindingOperation::bind("scores", Statement::new(first, graph())),
            BindingOperation::bind("sums", Statement::new(second, graph())),
        ],
        Statement::new(last, graph()),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    let trace = runner.trace_row(0).unwrap();
    let inner = trace["result"].bindings[0].trace_source().unwrap().unwrap();
    assert_eq!(inner.value.i64().unwrap().get(0), Some(11));
    assert_eq!(inner.inputs.unwrap().len(), 2);
    let ids = inner
        .bindings
        .iter()
        .map(|b| {
            b.trace_source().unwrap().unwrap().bindings[0]
                .binding
                .id
                .clone()
                .unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(ids, ["b", "c"]);
}

#[test]
fn empty_keyed_reduction_and_invalid_aggregate_scopes() {
    let key = || ExpressionItem::new(gql_col("n", "label"), "kind");
    let input = matching(node("n"), []);
    let query = input
        .clone()
        .where_expr(lit(false))
        .aggregate([key()], [Reducer::Count.of(lit(1i64), "n")]);
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 0);
    assert!(runner.provenance().is_empty());
    for invalid in [
        input.clone().aggregate([], []),
        input.clone().returning_distinct([]),
        input
            .clone()
            .with_distinct([])
            .aggregate([], [Reducer::Count.of(lit(1i64), "n")]),
        input
            .clone()
            .aggregate([key()], [Reducer::Count.of(lit(1i64), "kind")]),
        input
            .clone()
            .aggregate([], [Reducer::Sum.of(gql_col("n", "score").sum(), "nested")]),
        input.aggregate([], [Reducer::Max.of(gql_col("missing", "score"), "x")]),
    ] {
        assert!(Statement::new(invalid, graph()).run(None, None).is_err());
    }
}

fn by_origin() -> AstNode {
    traversal().with_aggregates(
        [ExpressionItem::new(gql_col("a", "id"), "origin")],
        [
            Reducer::Sum.of(gql_col("r", "weight"), "weight"),
            Reducer::Count.of(lit(1i64), "n"),
        ],
    )
}

#[test]
fn grouped_with_filters_rebinds_and_replays_without_leaking_slots() {
    use super::super::source_provider::SourceValue;
    use crate::collections::dataset::dsl::functions::graph::{gql_arg, gql_var};
    let query = by_origin().where_expr(gql_var("n").gt(gql_arg("minimum")));
    let query =
        crate::gql_with!(query; saved = gql_var("weight"), weight = gql_var("weight") + lit(10i64));
    let query = gql_return!(query; origin = gql_var("origin"), total = gql_var("saved"),
        weight = gql_var("weight"), __fq_provenance_0 = gql_var("n"));
    let args = |n| Some([("minimum".into(), SourceValue::Number(n))].into());
    let mut runner =
        Runner::new(Statement::new(query.clone(), graph()), args(1.0)).with_provenance();
    assert_eq!(
        runner.metadata().info.returns["total"].kind,
        super::ColumnKind::Aggregate(Reducer::Sum)
    );
    runner.run().unwrap();
    let base = runner.base().unwrap();
    assert_eq!(base.row_count(), 1);
    assert_eq!(
        base.dataframe().column_names(),
        ["origin", "total", "weight", "__fq_provenance_0"]
    );
    let cells = runner.trace_row(0).unwrap();
    assert_eq!(cells["origin"].value.str().unwrap().get(0), Some("a"));
    assert_eq!(cells["total"].value.i64().unwrap().get(0), Some(5));
    assert_eq!(cells["total"].inputs.unwrap().len(), 2);
    assert_eq!(cells["weight"].value.i64().unwrap().get(0), Some(15));
    assert!(cells["weight"].inputs.is_none());
    assert_eq!(
        runner.provenance()[0].values["weight"]
            .i64()
            .unwrap()
            .get(0),
        Some(5)
    );
    assert_eq!(runner.provenance()[0].links.len(), 2);
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        crate::collections::dataframe::GDSDataFrame::new(plan.lazy().collect().unwrap())
            .fingerprint(),
        base.node().fingerprint()
    );
    let plain = Statement::new(query, graph())
        .run(args(1.0).as_ref(), None)
        .unwrap();
    assert_eq!(plain.fingerprint(), base.node().fingerprint());
    runner.set_args(args(2.0));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 0);
    assert!(runner.provenance().is_empty());
}

#[test]
fn chained_grouping_preserves_intermediate_inputs_and_parallel_link_ids() {
    let grouped = by_origin().with_aggregates([], [Reducer::Sum.of(gql_var("weight"), "weight")]);
    let query = gql_return!(grouped; total = gql_var("weight"));
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    let row = &runner.provenance()[0];
    assert_eq!(row.rows().len(), 3);
    assert_eq!(row.links.len(), 3);
    assert_eq!(row.groups.len(), 2);
    let cells = runner.trace_row(0).unwrap();
    let total = &cells["total"];
    assert_eq!(total.value.i64().unwrap().get(0), Some(9));
    assert_eq!(total.bindings.len(), 3);
    let inputs = total.inputs.unwrap().i64().unwrap();
    for (index, child) in row.groups.iter().enumerate() {
        let origin = child.values["origin"].str().unwrap().get(0).unwrap();
        let expected = if origin == "a" { 5 } else { 4 };
        assert_eq!(inputs.get(index), Some(expected));
        assert_eq!(child.inputs["weight"].len(), child.rows().len());
        assert_eq!(child.values["weight"].i64().unwrap().get(0), Some(expected));
        let ids = total
            .bindings
            .iter()
            .filter(|b| b.input_index == index)
            .map(|b| b.binding.id.as_deref().unwrap())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            ids,
            if origin == "a" {
                ["ab1", "ab2"].into()
            } else {
                ["bc"].into()
            }
        );
    }
    assert_eq!(
        runner
            .base()
            .unwrap()
            .path()
            .collect()
            .unwrap()
            .fingerprint(),
        runner.results().unwrap().fingerprint()
    );
}

#[test]
fn aggregated_with_closes_old_scope_and_distinguishes_no_groups_from_empty_global() {
    let input = crate::gql_with!(matching(node("a"), []); raw = gql_col("a","score"));
    let grouped = input
        .where_expr(lit(false))
        .with_aggregates([], [Reducer::Count.of(gql_var("raw"), "n")]);
    for invalid in [gql_col("a", "score"), gql_var("raw")] {
        let query = gql_return!(grouped.clone(); invalid = invalid);
        assert!(Statement::new(query, graph()).run(None, None).is_err());
    }
    for (query, n) in [(grouped, 1), (by_origin().where_expr(lit(false)), 0)] {
        let query = query.aggregate([], [Reducer::Count.of(gql_var("n"), "groups")]);
        let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
        runner.run().unwrap();
        assert_eq!(runner.provenance()[0].groups.len(), n);
        assert_eq!(runner.provenance()[0].rows().len(), 0);
        assert_eq!(
            runner.trace_row(0).unwrap()["groups"]
                .value
                .u32()
                .unwrap()
                .get(0),
            Some(n as u32)
        );
    }
}

fn repeated_values() -> GraphSources {
    use crate::collections::dataframe::{
        pl::{NamedFrom, Series},
        GDSDataFrame,
    };
    let nodes = tbl_def!(
        (id: ["a","b","c","d","e","f"]),
        (label: ["Item","Item","Item","Item","Item","Item"]),
        (bucket: ["x","x","x","x","y","y"]),
    )
    .unwrap();
    let mut nodes = nodes.dataframe().clone();
    nodes
        .with_column(
            Series::new(
                "value".into(),
                [Some(2i64), Some(1), Some(2), None, Some(1), None],
            )
            .into(),
        )
        .unwrap();
    KnowledgeGraph::new(
        GDSDataFrame::new(nodes),
        KnowledgeGraph::empty().unwrap().links().clone(),
    )
    .unwrap()
    .sources()
}

#[test]
fn return_distinct_uses_the_whole_tuple_and_retains_duplicate_rows() {
    let query = matching(node("n"), []).returning_distinct([
        ExpressionItem::new(gql_col("n", "bucket"), "bucket"),
        ExpressionItem::new(gql_col("n", "value"), "value"),
    ]);
    let plain = Statement::new(query.clone(), repeated_values())
        .run(None, None)
        .unwrap();
    let mut runner = Runner::new(Statement::new(query, repeated_values()), None).with_provenance();
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.fingerprint(), plain.fingerprint());
    assert_eq!(
        result
            .get_column("value")
            .unwrap()
            .i64()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [Some(2), Some(1), None, Some(1), None]
    );
    let row = &runner.provenance()[0];
    assert_eq!(row.inputs["value"].len(), 2);
    assert_eq!(
        row.rows()
            .map(|r| r.nodes[0].id.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["a", "c"]
    );
    assert_eq!(runner.trace_row(0).unwrap()["value"].bindings.len(), 2);
    assert_eq!(
        runner
            .base()
            .unwrap()
            .path()
            .collect()
            .unwrap()
            .fingerprint(),
        result.fingerprint()
    );
}

#[test]
fn with_distinct_collapses_parallel_matches_before_sum_without_losing_links() {
    let query = traversal()
        .with_distinct([ExpressionItem::new(gql_col("b", "score"), "score")])
        .aggregate([], [Reducer::Sum.of(gql_var("score"), "total")]);
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    let cells = runner.trace_row(0).unwrap();
    assert_eq!(cells["total"].value.i64().unwrap().get(0), Some(11));
    assert_eq!(cells["total"].inputs.unwrap().len(), 2);
    assert_eq!(cells["total"].bindings.len(), 3);
    let row = &runner.provenance()[0];
    assert_eq!(row.groups.len(), 2);
    let repeated = row
        .groups
        .iter()
        .find(|g| g.values["score"].i64().unwrap().get(0) == Some(4))
        .unwrap();
    assert_eq!(repeated.links.len(), 2);
    assert_eq!(repeated.rows().len(), 2);
}

#[test]
fn distinct_reducers_skip_nulls_keep_first_order_and_leave_other_inputs_intact() {
    for grouped in [false, true] {
        let keys = grouped.then(|| ExpressionItem::new(gql_col("n", "bucket"), "bucket"));
        let x = gql_col("n", "value");
        let query = matching(node("n"), []).aggregate(
            keys,
            [
                Reducer::Count.of(x.clone(), "all"),
                Reducer::CountDistinct.of(x.clone(), "unique"),
                Reducer::CollectDistinct.of(x, "values"),
            ],
        );
        let mut runner =
            Runner::new(Statement::new(query, repeated_values()), None).with_provenance();
        runner.run().unwrap();
        let cells = runner.trace_row(0).unwrap();
        assert_eq!(
            cells["all"].value.u32().unwrap().get(0),
            Some(if grouped { 3 } else { 4 })
        );
        assert_eq!(cells["unique"].value.u32().unwrap().get(0), Some(2));
        let values = cells["values"]
            .value
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap();
        assert_eq!(
            values.i64().unwrap().iter().collect::<Vec<_>>(),
            [Some(2), Some(1)]
        );
        let inputs = cells["values"].inputs.unwrap();
        assert_eq!(inputs.len(), if grouped { 4 } else { 6 });
        assert_eq!(inputs.null_count(), if grouped { 1 } else { 2 });
        assert_eq!(cells["values"].bindings.len(), inputs.len());
    }
}

#[test]
fn distinct_empty_input_and_null_keys_have_different_cardinality() {
    let value = gql_col("n", "value");
    for empty in [false, true] {
        let query = matching(node("n"), []).where_expr(value.clone().is_null().and(lit(!empty)));
        let distinct = query
            .clone()
            .returning_distinct([ExpressionItem::new(value.clone(), "x")]);
        let mut runner =
            Runner::new(Statement::new(distinct, repeated_values()), None).with_provenance();
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().row_count(), usize::from(!empty));
        if !empty {
            assert_eq!(runner.provenance()[0].rows().len(), 2);
        }
        let reduced = query.aggregate(
            [],
            [
                Reducer::CountDistinct.of(value.clone(), "n"),
                Reducer::CollectDistinct.of(value.clone(), "xs"),
            ],
        );
        let result = Statement::new(reduced, repeated_values())
            .run(None, None)
            .unwrap();
        assert_eq!(
            result.get_column("n").unwrap().u32().unwrap().get(0),
            Some(0)
        );
        assert_eq!(
            result
                .get_column("xs")
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(0)
                .unwrap()
                .len(),
            0
        );
    }
}

#[test]
fn ordered_projection_keeps_ties_nulls_and_original_scope_aligned() {
    let input = matching(node("n").with_label("Item"), []);
    // Alias collides with the physical id field. The original id and bucket
    // remain available to ORDER BY and provenance without leaking either key.
    let query = gql_return!(input; n0_id = gql_col("n","value") * lit(2i64)).order_by([
        OrderItem::asc(gql_var("n0_id")),
        OrderItem::desc(gql_col("n", "bucket")),
    ]);
    let mut runner =
        Runner::new(Statement::new(query.clone(), repeated_values()), None).with_provenance();
    assert!(runner.metadata().info.node_properties["Item"].contains("bucket"));
    assert_eq!(runner.metadata().info.returns["n0_id"].references.len(), 1);
    runner.run().unwrap();
    let ids = |r: &Runner| {
        r.provenance()
            .iter()
            .map(|row| row.nodes[0].id.clone().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&runner), ["f", "d", "e", "b", "a", "c"]);
    assert_eq!(runner.results().unwrap().column_names(), ["n0_id"]);
    let page = query.skip(1).limit(4);
    let mut runner =
        Runner::new(Statement::new(page.clone(), repeated_values()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(ids(&runner), ["d", "e", "b", "a"]);
    for (i, value) in [None, Some(2), Some(2), Some(4)].into_iter().enumerate() {
        let cells = runner.trace_row(i).unwrap();
        assert_eq!(cells["n0_id"].value.i64().unwrap().get(0), value);
        assert_eq!(
            cells["n0_id"].bindings[0]
                .value
                .i64()
                .unwrap()
                .get(0)
                .map(|x| x * 2),
            value
        );
    }
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        crate::collections::dataframe::GDSDataFrame::new(plan.lazy().collect().unwrap())
            .fingerprint(),
        base.node().fingerprint()
    );
    let mut plain = Runner::new(Statement::new(page, repeated_values()), None);
    let mut values = Vec::new();
    plain
        .run_with_row_sink(|row| {
            values.push(row.get_column("n0_id")?.i64()?.get(0));
            Ok(())
        })
        .unwrap();
    assert_eq!(values, [None, Some(2), Some(2), Some(4)]);
}

#[test]
fn order_by_source_expression_and_descending_nulls_before_return() {
    let input = matching(node("n"), []).order_by([OrderItem::desc(gql_col("n", "value"))]);
    let query = gql_return!(input; n.id as name);
    let result = Statement::new(query, repeated_values())
        .run(None, None)
        .unwrap();
    assert_eq!(
        result
            .get_column("name")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["a", "c", "b", "e", "d", "f"]
    );
    let query = gql_return!(traversal(); r.id as id)
        .order_by([OrderItem::desc(
            gql_col("r", "weight") * gql_col("b", "score"),
        )])
        .skip(1)
        .limit(1);
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.provenance()[0].links[0].id.as_deref(), Some("ab2"));
}

#[test]
fn ordered_groups_apply_limits_at_the_authored_boundary() {
    let query = by_origin()
        .order_by([OrderItem::asc(gql_var("weight"))])
        .limit(1)
        .aggregate([], [Reducer::Sum.of(gql_var("weight"), "total")]);
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(
        runner.trace_row(0).unwrap()["total"]
            .value
            .i64()
            .unwrap()
            .get(0),
        Some(4)
    );
    assert_eq!(
        runner.provenance()[0].groups[0].links[0].id.as_deref(),
        Some("bc")
    );

    let query = traversal()
        .aggregate(
            [ExpressionItem::new(gql_col("a", "id"), "source")],
            [Reducer::Sum.of(gql_col("r", "weight"), "total")],
        )
        .order_by([OrderItem::desc(gql_var("total") + lit(1i64))])
        .limit(1);
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.provenance()[0].links.len(), 2);
    assert_eq!(
        runner.trace_row(0).unwrap()["total"].inputs.unwrap().len(),
        2
    );
    let query = matching(node("n"), [])
        .returning_distinct([ExpressionItem::new(gql_col("n", "value"), "x")])
        .order_by([OrderItem::desc(gql_var("x"))])
        .skip(1)
        .limit(1);
    let mut runner = Runner::new(Statement::new(query, repeated_values()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(
        runner.provenance()[0]
            .rows()
            .map(|r| r.nodes[0].id.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["b", "e"]
    );
}

#[test]
fn pagination_edges_and_order_scope_are_checked() {
    let query = gql_return!(matching(node("n"),[]); n.id as name);
    for (q, n) in [
        (query.clone().limit(0), 0),
        (query.clone().skip(100), 0),
        (query.clone().skip(1), 2),
        (query.clone().limit(100), 3),
        (query.clone().limit(1).skip(1), 0),
    ] {
        let mut runner = Runner::new(Statement::new(q, graph()), None).with_provenance();
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().row_count(), n);
        assert_eq!(runner.provenance().len(), n);
    }
    for invalid in [
        query.clone().order_by([]),
        query.clone().order_by([OrderItem::asc(gql_var("missing"))]),
        query.order_by([OrderItem::asc(gql_col("n", "score").sum())]),
        by_origin()
            .aggregate([], [Reducer::Count.of(lit(1i64), "n")])
            .order_by([OrderItem::asc(gql_col("a", "id"))]),
    ] {
        assert!(Statement::new(invalid, graph()).run(None, None).is_err());
    }
}

#[test]
fn ordered_load_keeps_original_let_indices_when_the_page_changes() {
    use super::super::source_provider::SourceValue;
    use crate::collections::dataset::dsl::functions::graph::gql_arg;
    let first = gql_return!(matching(node("n"),[]); n.score as score);
    let input = AstNode::LoadBinding {
        name: "scores".into(),
        variable: "s".into(),
    };
    let query = gql_return!(input; result = gql_col("s","score"))
        .order_by([OrderItem::desc(gql_var("result") * gql_arg("direction"))])
        .limit(1);
    let mut runner = Runner::program(
        [BindingOperation::bind(
            "scores",
            Statement::new(first, graph()),
        )],
        Statement::new(query, graph()),
        None,
    )
    .with_provenance();
    for (direction, expected_id, expected_score) in [(1.0, "c", 7), (-1.0, "a", 2)] {
        runner.set_args(Some(
            [("direction".into(), SourceValue::Number(direction))].into(),
        ));
        runner.run().unwrap();
        let cells = runner.trace_row(0).unwrap();
        let source = cells["result"].bindings[0].trace_source().unwrap().unwrap();
        assert_eq!(source.bindings[0].binding.id.as_deref(), Some(expected_id));
        assert_eq!(
            source.bindings[0].value.i64().unwrap().get(0),
            Some(expected_score)
        );
    }
}

#[test]
fn unwind_load_skips_null_and_empty_lists_but_keeps_null_elements() {
    use super::super::bindings::Bindings;
    use crate::collections::dataframe::{
        pl::{DataFrame, NamedFrom, Series},
        GDSDataFrame,
    };
    let values = Series::new("".into(), [Some(1i64), None, Some(1)]);
    let lists = Series::new(
        "items".into(),
        [
            Some(values.clone()),
            Some(values.slice(0, 0)),
            None,
            Some(Series::new("".into(), [2i64])),
        ],
    );
    let mut bindings = Bindings::default();
    bindings
        .set(
            "lists",
            GDSDataFrame::new(DataFrame::new(4, vec![lists.into()]).unwrap()),
        )
        .unwrap();
    let input = AstNode::LoadBinding {
        name: "lists".into(),
        variable: "r".into(),
    };
    let query = input.unwind_indexed(gql_col("r", "items"), "x", "i");
    let query = gql_return!(query; value = gql_var("x"), offset = gql_var("i"));
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let result = runner.results().unwrap();
    assert_eq!(
        result
            .get_column("value")
            .unwrap()
            .i64()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [Some(1), None, Some(1), Some(2)]
    );
    assert_eq!(
        result
            .get_column("offset")
            .unwrap()
            .u32()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [0, 1, 2, 0]
    );
    let trace = runner.trace_row(1).unwrap();
    assert_eq!(
        trace["value"].bindings[0]
            .value
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap()
            .len(),
        3
    );
    assert_eq!(runner.provenance()[1].occurrences[0].value.null_count(), 1);
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(
        &runner.base().unwrap().path().plan().to_bytes().unwrap(),
    )
    .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        result.fingerprint()
    );
}

#[test]
fn nested_unwind_keeps_positions_after_filter_sort_and_rebinding() {
    use crate::collections::dataset::dsl::functions::graph::gql_split;
    let query = matching(node("s"), [])
        .where_expr(gql_col("s", "id").eq(lit("a")))
        .unwind(gql_split(lit("go now|go go"), lit("|")), "sentence")
        .unwind_indexed(gql_split(gql_var("sentence"), lit(" ")), "word", "pos")
        .where_expr(gql_var("word").eq(lit("go")));
    let query = crate::gql_with!(query; word = gql_var("word").str().to_uppercase());
    let query = gql_return!(query; word = gql_var("word"), pos = gql_var("pos"))
        .order_by([OrderItem::desc(gql_var("pos"))]);
    let plain = Statement::new(query.clone(), graph())
        .run(None, None)
        .unwrap();
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().fingerprint(), plain.fingerprint());
    assert_eq!(plain.row_count(), 3);
    assert_eq!(
        plain.get_column("word").unwrap().str().unwrap().get(0),
        Some("GO")
    );
    let positions = runner
        .provenance()
        .iter()
        .map(|row| {
            let path = &row.occurrences;
            assert_eq!(path[1].alias, "word");
            assert_eq!(path[1].value.str().unwrap().get(0), Some("go"));
            (path[0].index, path[1].index)
        })
        .collect::<Vec<_>>();
    assert_eq!(positions, [(1, 1), (0, 0), (1, 0)]);
}

#[test]
fn unwind_before_and_after_collect_preserves_group_and_token_evidence() {
    use crate::collections::dataset::dsl::functions::graph::gql_split;
    let query = matching(node("n"), [])
        .unwind(gql_split(gql_col("n", "id"), lit("")), "letter")
        .with_aggregates([], [Reducer::Collect.of(gql_var("letter"), "letters")])
        .unwind(gql_var("letters"), "again");
    let query = gql_return!(query; text = gql_var("again"));
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.provenance().len(), 3);
    for (i, row) in runner.provenance().iter().enumerate() {
        assert_eq!(row.occurrences[0].index, i as u32);
        assert_eq!(row.occurrences[0].alias, "again");
        assert_eq!(row.rows().len(), 3);
        let original = row.rows().nth(i).unwrap();
        assert_eq!(original.occurrences[0].alias, "letter");
        assert_eq!(original.occurrences[0].index, 0);
        assert_eq!(
            row.occurrences[0].value.str().unwrap().get(0),
            original.nodes[0].id.as_deref()
        );
        assert!(runner.trace_row(i).unwrap()["text"].inputs.is_none());
    }
}

#[test]
fn unwind_rejects_invalid_inputs_and_keeps_null_expansions_empty() {
    use crate::collections::dataframe::pl::NULL;
    let input = matching(node("n"), []);
    let query = gql_return!(input.clone().unwind(lit(NULL),"x"); x = gql_var("x"));
    let mut runner = Runner::new(Statement::new(query, graph()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 0);
    assert!(runner.provenance().is_empty());
    for invalid in [
        input.clone().unwind(gql_col("n", "score"), "x"),
        input.clone().unwind(lit(NULL), ""),
        input.clone().unwind(lit(NULL), "n"),
        input.clone().unwind_indexed(lit(NULL), "x", "x"),
        input.unwind(gql_var("unknown"), "x"),
    ] {
        assert!(Statement::new(gql_return!(invalid; x = lit(1i64)), graph())
            .run(None, None)
            .is_err());
    }
}
