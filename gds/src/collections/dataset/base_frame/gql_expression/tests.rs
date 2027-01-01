use crate::collections::dataframe::pl::{NamedFrom, Series};
use crate::collections::dataframe::{coalesce, col, lit, when, GDSDataFrame};
use crate::collections::dataset::base_frame::{
    bindings::Bindings,
    compute::Runner,
    gql_ir::{AstNode, ExpressionItem},
    graph_source::GraphSources,
    kg::KnowledgeGraph,
    source_provider::{SourceArguments, SourceValue},
    statement::Statement,
};
use crate::collections::dataset::dsl::functions::graph::{
    gql_all, gql_any, gql_arg, gql_at, gql_case, gql_col, gql_filter, gql_head, gql_in, gql_join,
    gql_last, gql_log, gql_log10, gql_map, gql_none, gql_pow, gql_range, gql_replace, gql_round,
    gql_round_to, gql_round_to_expr, gql_single, gql_size, gql_slice, gql_split,
    gql_string_distance, gql_substring, gql_sum, gql_sum_where, gql_tail, gql_to_float,
    gql_to_integer, gql_to_lower, gql_to_string, gql_trim, gql_var, matching, node, outgoing,
};
use crate::{gql_return, gql_with, tbl_def};

fn graph() -> KnowledgeGraph {
    let nodes = tbl_def!(
        (id: ["a", "b", "c"]),
        (label: ["Item", "Item", "Item"]),
        (name: ["alpha", "beta", "gamma"]),
        (score: i64 => [2, 4, 7]),
    )
    .unwrap();
    let mut data = nodes.dataframe().clone();
    data.with_column(Series::new("enabled".into(), [true, false, true]).into())
        .unwrap();
    data.with_column(Series::new("nickname".into(), [Some("A"), None, Some("C")]).into())
        .unwrap();
    let nodes = GDSDataFrame::new(data);
    let links = tbl_def!(
        (id: ["ab1", "ab2", "bc"]),
        (source: ["a", "a", "b"]),
        (target: ["b", "b", "c"]),
        (kind: ["USES", "USES", "USES"]),
        (weight: i64 => [2, 3, 4]),
    )
    .unwrap();
    KnowledgeGraph::new(nodes, links).unwrap()
}
fn args(minimum: f64) -> SourceArguments {
    [("minimum".into(), SourceValue::Number(minimum))].into()
}
fn read(query: AstNode, sources: GraphSources) -> GDSDataFrame {
    Statement::new(query, sources).run(None, None).unwrap()
}

#[test]
fn computed_return_and_where_use_node_link_properties_and_current_arguments() {
    let graph = graph();
    let query = matching(node("a"), [outgoing("r", node("b"))]).where_expr(
        gql_col("b", "score")
            .gt_eq(gql_arg("minimum"))
            .and(gql_col("a", "enabled")),
    );
    let query = gql_return!(query;
        target = gql_col("b", "name").str().to_uppercase(),
        weighted = gql_col("b", "score") * gql_col("r", "weight") + gql_col("a", "score"),
        chars = gql_col("b", "name").str().len_chars(),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), Some(args(4.0)));
    runner.run().unwrap();
    let base = runner.base().unwrap();
    assert_eq!(base.row_count(), 2); // Both parallel links survive.
    let mut weighted: Vec<_> = base
        .node()
        .property("weighted")
        .unwrap()
        .i64()
        .unwrap()
        .no_null_iter()
        .collect();
    weighted.sort_unstable();
    assert_eq!(weighted, [10, 14]);
    assert_eq!(
        base.node()
            .property("target")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("BETA")
    );
    assert_eq!(
        base.path().collect().unwrap().fingerprint(),
        base.node().fingerprint()
    );
    // Lowered expressions remain serializable in the existing Path protocol.
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(plan.lazy().collect().unwrap().height(), 2);
    runner.set_args(Some(args(5.0)));
    runner.run().unwrap();
    assert_eq!(runner.base().unwrap().row_count(), 0);
    runner.set_args(None);
    assert!(runner.run().is_err());
    assert!(runner.results().is_none());
}

#[test]
fn literal_projections_preserve_match_cardinality_including_empty_matches() {
    let graph = graph();
    let query = gql_return!(matching(node("n"), []); value = lit(1i64), text = lit("n.score"));
    let result = read(query, graph.sources());
    assert_eq!(result.row_count(), 3);
    assert_eq!(
        result.get_column("text").unwrap().str().unwrap().get(0),
        Some("n.score")
    );
    let query = gql_return!(matching(node("n"), []).where_expr(lit(false)); value = lit(1i64));
    assert_eq!(read(query, graph.sources()).row_count(), 0);
}

#[test]
fn null_checks_fill_null_and_conditionals_remain_row_expressions() {
    let graph = graph();
    let query = matching(node("n"), []).where_expr(gql_col("n", "nickname").is_null());
    let query = gql_return!(query;
        name = gql_col("n", "name"),
        nickname = gql_col("n", "nickname").fill_null(lit("unknown")),
        class = when(gql_col("n", "score").gt(lit(3i64))).then(lit("high")).otherwise(lit("low")),
        starts_b = gql_col("n", "name").str().starts_with(lit("b")),
    );
    let result = read(query, graph.sources());
    assert_eq!(result.row_count(), 1);
    assert_eq!(
        result.get_column("name").unwrap().str().unwrap().get(0),
        Some("beta")
    );
    assert_eq!(
        result.get_column("nickname").unwrap().str().unwrap().get(0),
        Some("unknown")
    );
    assert_eq!(
        result.get_column("class").unwrap().str().unwrap().get(0),
        Some("high")
    );
    assert_eq!(
        result
            .get_column("starts_b")
            .unwrap()
            .bool()
            .unwrap()
            .get(0),
        Some(true)
    );
}

#[test]
fn expressions_work_on_loaded_record_bindings_and_are_discovered_under_where() {
    let graph = graph();
    let mut bindings = Bindings::default();
    bindings.set("items", graph.nodes().clone()).unwrap();
    let query = AstNode::LoadBinding {
        name: "items".into(),
        variable: "row".into(),
    }
    .where_expr(gql_col("row", "score").gt(lit(3i64)));
    let query = gql_return!(query; doubled = gql_col("row", "score") * lit(2i64));
    let result = Statement::new(query, graph.sources())
        .run_with_bindings(None, None, &mut bindings)
        .unwrap();
    assert_eq!(result.row_count(), 2);
    let values: Vec<_> = result
        .get_column("doubled")
        .unwrap()
        .i64()
        .unwrap()
        .no_null_iter()
        .collect();
    assert_eq!(values, [8, 14]);
}

#[test]
fn scope_predicate_type_aliases_and_non_row_operations_are_checked() {
    let graph = graph();
    for expression in [
        gql_col("unknown", "score"),
        gql_col("n", "missing"),
        col("n0_score"),
        gql_col("n", "score").sum(),
    ] {
        let query = gql_return!(matching(node("n"), []); result = expression);
        assert!(Statement::new(query, graph.sources())
            .run(None, None)
            .is_err());
    }
    let query =
        gql_return!(matching(node("n"), []).where_expr(gql_col("n", "score")); value = lit(1i64));
    assert!(Statement::new(query, graph.sources())
        .run(None, None)
        .is_err());
    for aliases in [vec!["same", "same"], vec![""]] {
        let query = matching(node("n"), []).returning_exprs(
            aliases
                .into_iter()
                .map(|alias| ExpressionItem::new(gql_col("n", "score"), alias)),
        );
        assert!(Statement::new(query, graph.sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn runner_metadata_matches_flowquery_before_execution_and_survives_reruns() {
    use super::super::{compute::ColumnKind, gql_ir::BindingKind};

    // FQ: MATCH (a:Item)-[r:USES]->(b:Item) WHERE a.enabled = true
    // RETURN b.name AS target, b.score * r.weight + a.score AS weighted, 1 AS k
    let query = matching(
        node("a").with_label("Item"),
        [outgoing("r", node("b").with_label("Item")).with_type("USES")],
    )
    .where_expr(gql_col("a", "enabled").eq(lit(true)));
    let query = gql_return!(query;
        target = gql_col("b", "name"),
        weighted = gql_col("b", "score") * gql_col("r", "weight") + gql_col("a", "score"),
        k = lit(1i64),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None);
    assert!(runner.plan().is_none());
    let metadata = runner.metadata().clone();
    let info = &metadata.info;
    assert_eq!(info.node_labels, ["Item".into()].into());
    assert_eq!(info.relationship_types, ["USES".into()].into());
    assert_eq!(
        info.node_properties["Item"],
        ["enabled".into(), "name".into(), "score".into()].into()
    );
    assert_eq!(
        info.relationship_properties["USES"],
        ["weight".into()].into()
    );
    assert_eq!(info.returns["target"].kind, ColumnKind::Property);
    assert_eq!(info.returns["k"].kind, ColumnKind::Literal);
    assert!(info.returns["k"].references.is_empty());
    let weighted = &info.returns["weighted"];
    assert_eq!(weighted.kind, ColumnKind::Expression);
    let reads: Vec<_> = weighted
        .references
        .iter()
        .map(|r| {
            (
                r.alias.as_str(),
                r.kind,
                r.labels.first().unwrap().as_str(),
                r.property.as_str(),
            )
        })
        .collect();
    assert_eq!(
        reads,
        [
            ("a", BindingKind::Node, "Item", "score"),
            ("b", BindingKind::Node, "Item", "score"),
            ("r", BindingKind::Link, "USES", "weight"),
        ]
    );
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.row_count(), 2);
    for name in info.returns.keys() {
        assert!(result.get_column(name).is_ok());
    }
    runner.set_args(Some(args(7.0)));
    runner.cancel();
    assert!(runner.run().is_err());
    assert_eq!(runner.metadata(), &metadata);
    assert!(runner.results().is_none());
}

#[test]
fn metadata_separates_record_reads_from_graph_properties_and_arguments() {
    use super::super::gql_ir::BindingKind;

    let query = AstNode::LoadBinding {
        name: "items".into(),
        variable: "row".into(),
    };
    let score = gql_col("row", "item.score");
    let query = gql_return!(query; total = score.clone() + score + gql_arg("minimum"));
    let runner = Runner::new(Statement::new(query, graph().sources()), None);
    let metadata = runner.metadata();
    assert_eq!(metadata.binding_names, ["items".into()].into());
    assert!(metadata.info.node_properties.is_empty());
    let reads = &metadata.info.returns["total"].references;
    assert_eq!(reads.len(), 1);
    let read = reads.first().unwrap();
    assert_eq!(read.kind, BindingKind::Record);
    assert_eq!(read.property, "item.score");
    assert!(read.labels.is_empty());
}

#[test]
fn loaded_list_expressions_preserve_fields_nulls_and_source_cells() {
    use crate::collections::dataframe::pl::DataFrame;
    let text = Series::new(
        "text".into(),
        [
            Some("one|two|three"),
            Some("one"),
            Some("a||b"),
            Some(""),
            None,
        ],
    );
    let table = GDSDataFrame::new(DataFrame::new(5, vec![text.into()]).unwrap());
    let mut bindings = Bindings::default();
    bindings.set("texts", table).unwrap();
    let query = AstNode::LoadBinding {
        name: "texts".into(),
        variable: "s".into(),
    };
    let text = gql_col("s", "text");
    let parts = gql_split(text.clone(), lit("|"));
    let query = gql_return!(query;
        first = gql_head(parts.clone()),
        ending = gql_last(parts.clone()),
        n = gql_size(parts.clone()),
        has_two = gql_in(lit("two"), parts.clone()),
        rest = gql_join(gql_tail(parts), lit("/")),
        display = coalesce(&[text, lit("missing")]),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let base = runner.base().unwrap();
    for (name, expected) in [
        (
            "first",
            [Some("one"), Some("one"), Some("a"), Some(""), None],
        ),
        (
            "ending",
            [Some("three"), Some("one"), Some("b"), Some(""), None],
        ),
        (
            "rest",
            [Some("two/three"), Some(""), Some("/b"), Some(""), None],
        ),
        (
            "display",
            [
                Some("one|two|three"),
                Some("one"),
                Some("a||b"),
                Some(""),
                Some("missing"),
            ],
        ),
    ] {
        let column = base.node().property(name).unwrap();
        assert_eq!(
            column.str().unwrap().iter().collect::<Vec<_>>(),
            expected,
            "{name}"
        );
    }
    let membership = base.node().property("has_two").unwrap();
    assert_eq!(
        membership.bool().unwrap().iter().collect::<Vec<_>>(),
        [Some(true), Some(false), Some(false), Some(false), None]
    );
    assert_eq!(
        base.node()
            .property("n")
            .unwrap()
            .u32()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [Some(3), Some(1), Some(3), Some(1), None]
    );
    let trace = runner.trace_row(2).unwrap();
    assert_eq!(trace["rest"].bindings.len(), 1);
    assert_eq!(
        trace["rest"].bindings[0].value.str().unwrap().get(0),
        Some("a||b")
    );
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
}

#[test]
fn membership_rebinds_and_handles_empty_lists() {
    let chars = gql_split(gql_col("n", "name"), lit(""));
    let empty = gql_split(lit(""), lit(""));
    let query = matching(node("n"), []).where_expr(gql_in(gql_arg("letter"), chars.clone()));
    let query = gql_return!(query;
        word = gql_join(chars.clone(), lit("")),
        lacks_b = gql_in(lit("b"), chars).not(),
        first = gql_head(empty.clone()),
        ending = gql_last(empty.clone()),
        remaining = gql_size(gql_tail(empty)),
    );
    let letter = |s: &str| Some([("letter".into(), SourceValue::String(s.into()))].into());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), letter("b"));
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.row_count(), 1);
    assert_eq!(
        result.get_column("word").unwrap().str().unwrap().get(0),
        Some("beta")
    );
    assert_eq!(
        result.get_column("lacks_b").unwrap().bool().unwrap().get(0),
        Some(false)
    );
    for name in ["first", "ending"] {
        assert_eq!(result.get_column(name).unwrap().null_count(), 1);
    }
    assert_eq!(
        result
            .get_column("remaining")
            .unwrap()
            .u32()
            .unwrap()
            .get(0),
        Some(0)
    );
    runner.set_args(letter("a"));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 3);
    runner.set_args(letter("z"));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 0);
}

#[test]
fn join_retains_null_element_positions_and_list_evaluation_is_scoped() {
    let mut data = graph().nodes().dataframe().clone();
    let tokens = Series::new("".into(), [Some("a"), None, Some("b")]);
    data.with_column(Series::new("tokens".into(), [tokens.clone(), tokens.clone(), tokens]).into())
        .unwrap();
    let graph = KnowledgeGraph::new(GDSDataFrame::new(data), graph().links().clone()).unwrap();
    let items = gql_col("n", "tokens");
    let query = gql_return!(matching(node("n"), []); text = gql_join(items.clone(), lit("|")));
    let result = read(query, graph.sources());
    assert_eq!(
        result.get_column("text").unwrap().str().unwrap().get(0),
        Some("a||b")
    );
    for expr in [
        items.list().eval(lit(1i64)),
        gql_size(gql_col("n", "name")),
        coalesce(&[]),
        gql_join(col("tokens"), lit(",")),
    ] {
        let query = gql_return!(matching(node("n"), []); invalid = expr);
        assert!(Statement::new(query, graph.sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn with_rebinds_simultaneously_and_traces_original_node_and_link() {
    use crate::collections::dataset::base_frame::compute::ColumnKind;
    let query = matching(node("a"), [outgoing("r", node("b"))]);
    let query = gql_with!(query; y = gql_col("a","score") + lit(1i64), name = gql_col("b","name"));
    let query = gql_with!(query; y = gql_var("y") + gql_col("r","weight"), old = gql_var("y"));
    let query = gql_with!(query; delta = gql_var("y") - gql_var("old"));
    let query = gql_return!(query.where_expr(gql_var("y").gt(gql_arg("minimum")));
        current = gql_var("y"), previous = gql_var("old"), change = gql_var("delta"),
        target = gql_var("name"), source = gql_col("a","name"),
    );
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(6.0))).with_provenance();
    let info = &runner.metadata().info;
    assert_eq!(info.returns["current"].kind, ColumnKind::Expression);
    assert_eq!(info.returns["target"].kind, ColumnKind::Property);
    assert_eq!(info.returns["previous"].references.len(), 1);
    assert_eq!(info.returns["current"].references.len(), 2);
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    let row = runner.trace_row(0).unwrap();
    for (name, expected) in [("current", 9), ("previous", 5), ("change", 4)] {
        assert_eq!(row[name].value.i64().unwrap().get(0), Some(expected));
    }
    assert_eq!(
        row["current"]
            .bindings
            .iter()
            .map(|b| (b.reference.alias.as_str(), b.value.i64().unwrap().get(0)))
            .collect::<Vec<_>>(),
        [("a", Some(4)), ("r", Some(4))]
    );
    assert_eq!(row["target"].value.str().unwrap().get(0), Some("gamma"));
    runner.set_args(Some(args(4.0)));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 3);
}

#[test]
fn with_on_load_broadcasts_constants_and_replays_lists() {
    let mut bindings = Bindings::default();
    bindings.set("items", graph().nodes().clone()).unwrap();
    let input = AstNode::LoadBinding {
        name: "items".into(),
        variable: "row".into(),
    };
    let query =
        gql_with!(input; letters = gql_split(gql_col("row","name"),lit("")), one = lit(1i64));
    let query = gql_return!(query.where_expr(gql_in(lit("b"), gql_var("letters")));
        first = gql_head(gql_var("letters")), one = gql_var("one"),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let row = runner.trace_row(0).unwrap();
    assert_eq!(row["first"].value.str().unwrap().get(0), Some("b"));
    assert_eq!(
        row["first"].bindings[0].value.str().unwrap().get(0),
        Some("beta")
    );
    assert!(row["one"].bindings.is_empty());
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    let empty = gql_with!(matching(node("n"), []).where_expr(lit(false)); one = lit(1i64));
    assert_eq!(
        read(
            gql_return!(empty; result = gql_var("one")),
            graph().sources()
        )
        .row_count(),
        0
    );
}

#[test]
fn with_checks_scope_even_for_unused_aliases() {
    let input = matching(node("n"), []);
    for query in [
        input.clone().with_exprs([]),
        input
            .clone()
            .with_exprs([ExpressionItem::new(lit(1i64), "")]),
        gql_with!(input.clone(); x = lit(1i64), x = lit(2i64)),
        gql_with!(input.clone(); x = lit(1i64), y = gql_var("x")),
        gql_with!(input.clone(); n = lit(1i64)),
        gql_with!(input.clone(); x = gql_col("n","missing")),
        gql_with!(input.clone(); x = gql_col("n","score").sum()),
        input.where_expr(gql_var("missing")),
    ] {
        let query = gql_return!(query; value = lit(1i64));
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn list_predicates_follow_flowquery_on_empty_null_and_repeated_elements() {
    use crate::collections::dataframe::pl::DataFrame;
    let words = |values: &[Option<&str>]| Some(Series::new("".into(), values));
    let sing = Some("sing");
    let lists = Series::new(
        "words".into(),
        [
            words(&[sing, sing]),
            words(&[sing, Some("fly")]),
            words(&[]),
            None,
            words(&[sing, None]),
            words(&[None]),
        ],
    );
    let mut bindings = Bindings::default();
    bindings
        .set(
            "lines",
            GDSDataFrame::new(DataFrame::new(6, vec![lists.into()]).unwrap()),
        )
        .unwrap();
    let query = AstNode::LoadBinding {
        name: "lines".into(),
        variable: "s".into(),
    };
    let items = gql_col("s", "words");
    let query = gql_return!(query;
        has = gql_any(items.clone(), |x| x.eq(lit("sing"))),
        every = gql_all(items.clone(), |x| x.eq(lit("sing"))),
        missing = gql_none(items.clone(), |x| x.eq(lit("sing"))),
        once = gql_single(items.clone(), |x| x.eq(lit("sing"))),
        one_null = gql_single(items.clone(), |x| x.is_null()),
        mapped = gql_map(items.clone(), |_| lit(7i64)),
        kept = gql_filter(items, |x| x.is_null()),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.row_count(), 6);
    for (name, expected) in [
        ("has", [true, true, false, false, true, false]),
        ("every", [true, false, true, true, false, false]),
        ("missing", [false, false, true, true, false, true]),
        ("once", [false, true, false, false, true, false]),
        ("one_null", [false, false, false, false, true, true]),
    ] {
        assert_eq!(
            result
                .get_column(name)
                .unwrap()
                .bool()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            expected.map(Some),
            "{name}"
        );
    }
    let mapped = result.get_column("mapped").unwrap();
    let mapped = mapped.list().unwrap();
    assert_eq!(mapped.get_as_series(0).unwrap().len(), 2);
    assert_eq!(mapped.get_as_series(2).unwrap().len(), 0);
    assert!(mapped.get_as_series(3).is_none());
    assert_eq!(
        result
            .get_column("kept")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(4)
            .unwrap()
            .null_count(),
        1
    );
    let trace = runner.trace_row(0).unwrap();
    assert_eq!(trace["once"].bindings.len(), 1);
    assert_eq!(
        trace["once"].bindings[0]
            .value
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn list_comprehension_filters_before_mapping_and_rebinds_arguments() {
    let sentences = tbl_def!(
        (id: ["s1","s2","s3"]),
        (label: ["Sentence","Sentence","Sentence"]),
        (text: ["birds sing sing","birds fly","sing"]),
    )
    .unwrap();
    let graph =
        KnowledgeGraph::new(sentences, KnowledgeGraph::empty().unwrap().links().clone()).unwrap();
    let query = gql_with!(matching(node("s").with_label("Sentence"),[]); words = gql_split(gql_col("s","text"),lit(" ")));
    let query = query.where_expr(gql_any(gql_var("words"), |word| word.eq(gql_arg("target"))));
    let hits = gql_filter(gql_var("words"), |word| word.eq(gql_arg("target")));
    let query = gql_return!(query;
        sentence = gql_col("s","id"),
        hits = gql_map(hits, |word| word.str().to_uppercase()),
        once = gql_single(gql_var("words"), |word| word.eq(gql_arg("target"))),
    );
    let target = |word: &str| Some([("target".into(), SourceValue::String(word.into()))].into());
    let mut runner =
        Runner::new(Statement::new(query, graph.sources()), target("sing")).with_provenance();
    assert_eq!(runner.metadata().info.returns["hits"].references.len(), 1);
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.row_count(), 2);
    assert_eq!(
        result
            .get_column("hits")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["SING", "SING"]
    );
    assert_eq!(
        result
            .get_column("once")
            .unwrap()
            .bool()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [Some(false), Some(true)]
    );
    let trace = runner.trace_row(0).unwrap();
    assert_eq!(
        trace["hits"].bindings[0].value.str().unwrap().get(0),
        Some("birds sing sing")
    );
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    runner.set_args(target("fly"));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    assert_eq!(runner.provenance()[0].nodes[0].id.as_deref(), Some("s2"));
    runner.set_args(None);
    assert!(runner.run().is_err());
    assert!(runner.provenance().is_empty());
}

#[test]
fn element_scope_rejects_unbound_and_non_scalar_expressions() {
    use crate::collections::dataframe::GDSExpr;
    let items = gql_split(gql_col("n", "name"), lit(""));
    for invalid in [
        GDSExpr::Element,
        gql_any(items.clone(), |x| x.eq(gql_col("missing", "name"))),
        gql_map(items.clone(), |x| gql_map(items.clone(), |y| x.eq(y).sum())),
        gql_filter(items.clone(), |x| x.eq(gql_var("other"))),
        gql_map(items.clone(), |x| x.sum()),
        gql_filter(items.clone(), |x| x),
        gql_all(items.clone(), |x| x),
        gql_any(gql_col("n", "name"), |x| x.is_null()),
        items.filter(lit(true)),
    ] {
        let query = gql_return!(matching(node("n"),[]); result = invalid);
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn grouped_with_filters_collected_scores_and_preserves_input_rows() {
    use super::super::gql_ir::Reducer;
    let query = matching(node("n"), []).with_aggregates(
        [ExpressionItem::new(gql_col("n", "label"), "kind")],
        [Reducer::Collect.of(gql_col("n", "score"), "scores")],
    );
    let scores = gql_var("scores");
    let query = query.where_expr(
        gql_all(scores.clone(), |s| s.gt(lit(0i64)))
            .and(gql_single(scores.clone(), |s| s.gt(lit(5i64)))),
    );
    let kept = gql_filter(scores, |s| s.gt(lit(2i64)));
    let query = gql_return!(query; squares = gql_map(kept, |s| s.clone() * s));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let trace = runner.trace_row(0).unwrap();
    let squares = &trace["squares"];
    assert_eq!(
        squares
            .value
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [16, 49]
    );
    assert_eq!(squares.bindings.len(), 3);
    assert_eq!(runner.provenance()[0].inputs["scores"].len(), 3);
}

#[test]
fn searched_case_reports_the_first_match_even_when_labels_are_equal() {
    use super::super::gql_ir::OrderItem;
    let score = gql_col("n", "score");
    let decision = gql_case(score.clone().gt(gql_arg("minimum")), lit("yes"))
        .when(score.clone().gt(lit(3i64)), lit("yes"))
        .end();
    let input = gql_with!(matching(node("n"),[]); decision = decision);
    let input = gql_with!(input; old = gql_var("decision"), decision = lit("replaced"));
    let query = gql_return!(input; name = gql_col("n","name"), choice = gql_var("old"), current = gql_var("decision"))
        .order_by([OrderItem::desc(score)]);
    let plain = Statement::new(query.clone(), graph().sources())
        .run(Some(&args(5.0)), None)
        .unwrap();
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(5.0))).with_provenance();
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.fingerprint(), plain.fingerprint());
    assert_eq!(result.column_names(), ["name", "choice", "current"]);
    assert_eq!(
        result
            .get_column("choice")
            .unwrap()
            .str()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [Some("yes"), Some("yes"), None]
    );
    for (i, path) in [
        vec![Some(true)],
        vec![Some(false), Some(true)],
        vec![Some(false), Some(false)],
    ]
    .iter()
    .enumerate()
    {
        let cells = runner.trace_row(i).unwrap();
        assert_eq!(cells["choice"].case_path, path);
        assert!(cells["current"].case_path.is_empty());
    }
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    runner.set_args(Some(args(3.0)));
    runner.run().unwrap();
    assert_eq!(
        runner.trace_row(1).unwrap()["choice"].case_path,
        [Some(true)]
    );
}

#[test]
fn nested_case_distinguishes_unknown_predicates_from_false_and_tracks_let_sources() {
    use super::super::compute::BindingOperation;
    let name = gql_col("n", "nickname");
    let label = gql_case(
        name.clone().eq(lit("A")),
        gql_case(gql_col("n", "enabled"), lit("active")).otherwise(lit("inactive")),
    )
    .when(name.is_null(), lit("missing"))
    .otherwise(lit("other"));
    let first = gql_return!(matching(node("n"),[]); label = label);
    let load = AstNode::LoadBinding {
        name: "labels".into(),
        variable: "r".into(),
    };
    let query = gql_return!(load; label = gql_col("r","label"), flag = gql_case(gql_col("r","label").eq(lit("missing")),lit(true)).otherwise(lit(false)));
    let mut runner = Runner::program(
        [BindingOperation::bind(
            "labels",
            Statement::new(first, graph().sources()),
        )],
        Statement::new(query, graph().sources()),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    for (i, (label, path)) in [
        ("active", [Some(true), Some(true)]),
        ("missing", [None, Some(true)]),
        ("other", [Some(false), Some(false)]),
    ]
    .into_iter()
    .enumerate()
    {
        let trace = runner.trace_row(i).unwrap();
        let inner = trace["label"].bindings[0].trace_source().unwrap().unwrap();
        assert_eq!(inner.case_path, path);
        assert_eq!(inner.value.str().unwrap().get(0), Some(label));
        assert_eq!(trace["flag"].case_path, [Some(i == 1)]);
        assert!(trace["label"].case_path.is_empty());
    }
}

#[test]
fn case_follows_grouped_results_and_rejects_invalid_branches() {
    use super::super::gql_ir::Reducer;
    let query = matching(node("n"), [])
        .with_aggregates([], [Reducer::Sum.of(gql_col("n", "score"), "total")]);
    let query = gql_return!(query; __fq_input_0 = gql_case(gql_var("total").gt(lit(10i64)),lit("high")).otherwise(lit("low")));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let trace = runner.trace_row(0).unwrap();
    assert_eq!(trace["__fq_input_0"].case_path, [Some(true)]);
    assert_eq!(trace["__fq_input_0"].bindings.len(), 3);
    assert_eq!(runner.results().unwrap().column_names(), ["__fq_input_0"]);
    let empty = gql_return!(matching(node("n"),[]).where_expr(lit(false)); x = gql_case(lit(true),lit(1i64)).end());
    assert_eq!(read(empty, graph().sources()).row_count(), 0);
    for invalid in [
        gql_case(gql_col("n", "score"), lit(1i64)).end(),
        gql_case(lit(true), lit(1i64)).otherwise(gql_col("unknown", "score")),
        gql_case(lit(false), gql_col("n", "score").sum()).end(),
    ] {
        let query = gql_return!(matching(node("n"),[]); value = invalid);
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn case_null_condition_falls_through_but_a_matched_null_stops() {
    use crate::collections::dataframe::pl::NULL;
    let query = gql_return!(matching(node("n"),[]);
        skipped = gql_case(lit(NULL), lit("wrong")).otherwise(lit("ok")),
        stopped = gql_case(lit(true), lit(NULL)).when(lit(true), lit("wrong")).end()
    );
    let plain = read(query.clone(), graph().sources());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().fingerprint(), plain.fingerprint());
    let trace = runner.trace_row(0).unwrap();
    assert_eq!(trace["skipped"].value.str().unwrap().get(0), Some("ok"));
    assert_eq!(trace["skipped"].case_path, [None]);
    assert_eq!(trace["stopped"].value.null_count(), 1);
    assert_eq!(trace["stopped"].case_path, [Some(true)]);
}

#[test]
fn rounding_distinguishes_omitted_precision_from_zero_on_negative_ties() {
    use crate::collections::dataframe::pl::DataFrame;
    let values = Series::new(
        "x".into(),
        [
            Some(-2.5),
            Some(-1.25),
            Some(-0.5),
            Some(0.5),
            Some(1.25),
            Some(2.5),
            Some(15.0),
            Some(0.49999999999999994),
            None,
        ],
    );
    let table = GDSDataFrame::new(DataFrame::new(values.len(), vec![values.into()]).unwrap());
    let mut bindings = Bindings::default();
    bindings.set("numbers", table).unwrap();
    let load = AstNode::LoadBinding {
        name: "numbers".into(),
        variable: "r".into(),
    };
    let x = gql_col("r", "x");
    let query = gql_return!(load;
        nearest = gql_round(x.clone()),
        units = gql_round_to(x.clone(),0),
        tenths = gql_round_to(x.clone(),1),
        tens = gql_round_to(x,-1),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let result = runner.results().unwrap();
    for (column, expected) in [
        ("nearest", [-2., -1., -0., 1., 1., 3., 15., 0.]),
        ("units", [-3., -1., -1., 1., 1., 3., 15., 0.]),
        ("tenths", [-2.5, -1.3, -0.5, 0.5, 1.3, 2.5, 15., 0.5]),
        ("tens", [-0., -0., -0., 0., 0., 0., 20., 0.]),
    ] {
        let series = result.get_column(column).unwrap();
        let actual = series.f64().unwrap();
        assert_eq!(actual.get(8), None);
        for (i, want) in expected.into_iter().enumerate() {
            assert_eq!(
                actual.get(i).unwrap().to_bits(),
                f64::to_bits(want),
                "{column} row {i}"
            );
        }
    }
    let trace = runner.trace_row(0).unwrap();
    assert_eq!(trace["nearest"].bindings.len(), 1);
    assert_eq!(
        trace["nearest"].bindings[0].value.f64().unwrap().get(0),
        Some(-2.5)
    );
    assert!(trace["nearest"].case_path.is_empty());
}

#[test]
fn logarithms_and_powers_replay_with_current_numeric_inputs() {
    let query = gql_with!(matching(node("n"),[]); probability = gql_pow(gql_col("n","score"),gql_arg("minimum")));
    let query = gql_return!(query;
        surprise = -gql_log(gql_var("probability")),
        decimal = gql_log10(gql_var("probability")),
        bits = gql_round_to(-gql_log(gql_var("probability")) / gql_log(lit(2i64)), 3),
    );
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(-1.0))).with_provenance();
    for exponent in [-1.0, -0.5] {
        runner.set_args(Some(args(exponent)));
        runner.run().unwrap();
        let base = runner.base().unwrap();
        let plan = crate::collections::dataframe::GDSPlan::from_bytes(
            &base.path().plan().to_bytes().unwrap(),
        )
        .unwrap();
        assert_eq!(
            GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
            base.node().fingerprint()
        );
        for (i, score) in [2.0f64, 4., 7.].into_iter().enumerate() {
            let trace = runner.trace_row(i).unwrap();
            let value = |name: &str| trace[name].value.f64().unwrap().get(0).unwrap();
            assert!((value("surprise") + exponent * score.ln()).abs() < 1e-12);
            assert!((value("decimal") - exponent * score.log10()).abs() < 1e-12);
            // Allow one ULP for the final rescaling of these positive scores.
            let expected = (-exponent * score.log2() * 1000.).round() / 1000.;
            assert!(value("bits").to_bits().abs_diff(expected.to_bits()) <= 1);
            assert_eq!(trace["bits"].bindings.len(), 1);
        }
    }
}

#[test]
fn numeric_functions_preserve_nulls_and_log_domain_results() {
    use crate::collections::dataframe::pl::NULL;
    let query = gql_return!(matching(node("n"),[]);
        a = gql_log(lit(NULL)), b = gql_log10(lit(NULL)),
        c = gql_pow(lit(NULL),lit(2i64)), d = gql_pow(lit(2i64),lit(NULL)),
        e = gql_round(lit(NULL)), f = gql_round_to(lit(NULL),2),
        zero = gql_log(lit(0i64)), negative = gql_log10(lit(-1i64)),
        root = gql_pow(lit(9i64),lit(0.5f64)),
    );
    let result = read(query, graph().sources());
    for name in ["a", "b", "c", "d", "e", "f"] {
        assert_eq!(result.get_column(name).unwrap().null_count(), 3);
    }
    let value = |name: &str| {
        result
            .get_column(name)
            .unwrap()
            .f64()
            .unwrap()
            .get(0)
            .unwrap()
    };
    assert_eq!(value("zero"), f64::NEG_INFINITY);
    assert!(value("negative").is_nan());
    assert_eq!(value("root"), 3.);
}

#[test]
fn scalar_conversion_rebinds_argument_types_and_preserves_text() {
    let x = gql_arg("x");
    let query = gql_return!(matching(node("n"),[]);
        i = gql_to_integer(x.clone()), f = gql_to_float(x.clone()), s = gql_to_string(x),
        flag = gql_to_integer(gql_col("n","enabled")), number = gql_to_string(gql_col("n","score")),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    for (input, i, f, s) in [
        (SourceValue::Bool(true), 1, 1., "true"),
        (SourceValue::Bool(false), 0, 0., "false"),
        (SourceValue::Number(42.), 42, 42., "42"),
        (SourceValue::Number(-3.75), -3, -3.75, "-3.75"),
        (
            SourceValue::String("  -2.75 ".into()),
            -2,
            -2.75,
            "  -2.75 ",
        ),
        (SourceValue::String("1.5e2".into()), 150, 150., "1.5e2"),
        (SourceValue::String("42.0".into()), 42, 42., "42.0"),
        (SourceValue::String("  ".into()), 0, 0., "  "),
    ] {
        runner.set_args(Some([("x".into(), input)].into()));
        runner.run().unwrap();
        let cells = runner.trace_row(1).unwrap();
        assert_eq!(cells["i"].value.i64().unwrap().get(0), Some(i));
        assert_eq!(cells["f"].value.f64().unwrap().get(0), Some(f));
        assert_eq!(cells["s"].value.str().unwrap().get(0), Some(s));
        assert_eq!(cells["flag"].value.i64().unwrap().get(0), Some(0));
        assert_eq!(cells["number"].value.str().unwrap().get(0), Some("4"));
        assert!(cells["s"].case_path.is_empty());
    }
}

#[test]
fn scalar_conversion_load_preserves_nulls_lineage_and_plan_replay() {
    use crate::collections::dataframe::pl::{DataFrame, NULL};
    let scores = Series::new(
        "raw".into(),
        [Some(" 0.92 "), None, Some("5.5e-1"), Some("")],
    );
    let mut bindings = Bindings::default();
    bindings
        .set(
            "tags",
            GDSDataFrame::new(DataFrame::new(scores.len(), vec![scores.into()]).unwrap()),
        )
        .unwrap();
    let load = AstNode::LoadBinding {
        name: "tags".into(),
        variable: "t".into(),
    };
    let query = gql_with!(load; raw = gql_col("t","raw"));
    let query = gql_with!(query; confidence = gql_to_float(gql_var("raw")));
    let query = gql_return!(query;
        percent = gql_to_integer(gql_var("confidence") * lit(100.0f64)),
        text = gql_to_string(gql_var("confidence")),
        absent = gql_to_integer(lit(NULL)),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    for (i, (p, t)) in [
        (Some(92), Some("0.92")),
        (None, None),
        (Some(55), Some("0.55")),
        (Some(0), Some("0")),
    ]
    .into_iter()
    .enumerate()
    {
        let row = runner.trace_row(i).unwrap();
        assert_eq!(row["percent"].value.i64().unwrap().get(0), p);
        assert_eq!(row["text"].value.str().unwrap().get(0), t);
        assert_eq!(row["absent"].value.null_count(), 1);
        assert_eq!(row["percent"].bindings.len(), 1);
    }
    assert_eq!(
        runner.trace_row(0).unwrap()["percent"].bindings[0]
            .value
            .str()
            .unwrap()
            .get(0),
        Some(" 0.92 ")
    );
}

#[test]
fn scalar_conversion_rejects_invalid_numeric_text_and_aggregate_operands() {
    for text in ["true", "NaN", "3x", "1 2"] {
        for value in [gql_to_float(lit(text)), gql_to_integer(lit(text))] {
            let query = gql_return!(matching(node("n"),[]); x = value);
            assert!(
                Statement::new(query, graph().sources())
                    .run(None, None)
                    .is_err(),
                "{text}"
            );
        }
    }
    let query = gql_return!(matching(node("n"),[]); x = gql_to_string(gql_col("n","score").sum()));
    assert!(Statement::new(query, graph().sources())
        .run(None, None)
        .is_err());
}

#[test]
fn scalar_conversion_maps_text_inside_list_scope() {
    let query = gql_return!(matching(node("n"),[]);
        scores = gql_map(gql_split(lit("1, 2.9,-3.5"),lit(",")),gql_to_integer),
        integer = gql_to_string(lit(42i64)),
    );
    let out = read(query, graph().sources());
    assert_eq!(
        out.get_column("integer").unwrap().str().unwrap().get(0),
        Some("42")
    );
    let first = out
        .get_column("scores")
        .unwrap()
        .list()
        .unwrap()
        .get_as_series(0)
        .unwrap();
    assert_eq!(
        first.i64().unwrap().iter().collect::<Vec<_>>(),
        [Some(1), Some(2), Some(-3)]
    );
}

#[test]
fn string_distance_ranks_tokens_and_replays_with_provenance() {
    use super::super::gql_ir::OrderItem;
    let tokens = tbl_def!(
        (id: ["t1","t2","t3","t4","t5"]),
        (label: ["Token","Token","Token","Token","Token"]),
        (word: ["sing","birds"," Bird ","bard","bird"]),
    )
    .unwrap();
    let graph =
        KnowledgeGraph::new(tokens, KnowledgeGraph::empty().unwrap().links().clone()).unwrap();
    let query =
        gql_with!(matching(node("t"),[]); normalized = gql_to_lower(gql_trim(gql_col("t","word"))));
    let query = gql_return!(query;
        original = gql_col("t","word"),
        distance = gql_string_distance(gql_var("normalized"),gql_arg("target")),
    )
    .order_by([OrderItem::asc(gql_var("distance"))]);
    let args = |target: &str| Some([("target".into(), SourceValue::String(target.into()))].into());
    let mut runner =
        Runner::new(Statement::new(query, graph.sources()), args("bird")).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    for (i, (word, d)) in [
        (" Bird ", 0.),
        ("bird", 0.),
        ("birds", 0.2),
        ("bard", 0.25),
        ("sing", 0.75),
    ]
    .into_iter()
    .enumerate()
    {
        let cells = runner.trace_row(i).unwrap();
        let distance = &cells["distance"];
        assert_eq!(distance.value.f64().unwrap().get(0), Some(d));
        assert_eq!(distance.bindings[0].value.str().unwrap().get(0), Some(word));
    }
    runner.set_args(args("sing"));
    runner.run().unwrap();
    assert_eq!(
        runner.trace_row(0).unwrap()["original"]
            .value
            .str()
            .unwrap()
            .get(0),
        Some("sing")
    );
}

#[test]
fn string_distance_handles_utf16_empty_strings_and_nulls() {
    use crate::collections::dataframe::pl::NULL;
    let query = gql_return!(matching(node("n"),[]);
        edits = gql_string_distance(lit("kitten"),lit("sitting")),
        emoji = gql_string_distance(lit("😀"),lit("😃")),
        empty = gql_string_distance(lit(""),lit("")),
        one = gql_string_distance(lit(""),gql_col("n","name")),
        both = gql_string_distance(gql_col("n","name"),gql_col("n","nickname")),
        absent = gql_string_distance(lit(NULL),lit("a")),
        list = gql_map(gql_split(lit("cat,bats"),lit(",")),|word|gql_string_distance(word,lit("bat"))),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None);
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    let out = GDSDataFrame::new(plan.lazy().collect().unwrap());
    assert_eq!(out.fingerprint(), base.node().fingerprint());
    for (name, expected) in [
        ("edits", 3. / 7.),
        ("emoji", 0.5),
        ("empty", 0.),
        ("one", 1.),
    ] {
        assert_eq!(
            out.get_column(name)
                .unwrap()
                .f64()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            [Some(expected); 3]
        );
    }
    assert_eq!(out.get_column("absent").unwrap().null_count(), 3);
    assert_eq!(out.get_column("both").unwrap().null_count(), 1);
    let list = out
        .get_column("list")
        .unwrap()
        .list()
        .unwrap()
        .get_as_series(0)
        .unwrap();
    assert_eq!(
        list.f64().unwrap().iter().collect::<Vec<_>>(),
        [Some(1. / 3.), Some(0.25)]
    );
    let empty = gql_return!(matching(node("n"),[]).where_expr(lit(false)); x = gql_string_distance(gql_col("n","name"),lit("a")));
    assert_eq!(read(empty, graph().sources()).row_count(), 0);
    for bad in [gql_col("n", "score"), gql_col("n", "name").first()] {
        let query = gql_return!(matching(node("n"),[]); x = gql_string_distance(bad,lit("a")));
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn string_cleanup_and_substring_follow_flowquery_boundaries() {
    use crate::collections::dataframe::pl::NULL;
    let query = gql_return!(matching(node("n"),[]);
        clean = gql_to_lower(gql_trim(lit("\u{feff}\tBIRDS \n"))),
        replaced = gql_replace(lit("bird1 bird23"),lit("[0-9]+"),lit("!")),
        left = gql_substring(lit("birds"),-2,Some(4)),
        swapped = gql_substring(lit("birds"),4,Some(-2)),
        suffix = gql_substring(lit("birds"),2,None),
        zero = gql_substring(lit("birds"),1,Some(0)),
        beyond = gql_substring(lit("birds"),20,None),
        a = gql_substring(lit(NULL),1,None), b = gql_replace(lit(NULL),lit("a"),lit("b")),
        c = gql_trim(lit(NULL)), d = gql_to_lower(lit(NULL)),
    );
    let out = read(query, graph().sources());
    for (name, expected) in [
        ("clean", "birds"),
        ("replaced", "bird! bird!"),
        ("left", "bi"),
        ("swapped", "rd"),
        ("suffix", "rds"),
        ("zero", ""),
        ("beyond", ""),
    ] {
        assert_eq!(
            out.get_column(name).unwrap().str().unwrap().get(0),
            Some(expected),
            "{name}"
        );
    }
    for name in ["a", "b", "c", "d"] {
        assert_eq!(out.get_column(name).unwrap().null_count(), 3);
    }
}

#[test]
fn collection_ranges_include_endpoints_and_replay_lookup_and_sums() {
    use crate::collections::dataframe::pl::NULL;
    let query = gql_with!(matching(node("n"),[]); xs = gql_range(lit(1i64),gql_col("n","score")));
    let xs = gql_var("xs");
    let query = gql_return!(query;
        total = gql_sum(xs.clone(),|i|i),
        doubled = gql_sum_where(xs.clone(),|i|i.gt(gql_arg("minimum")),|i|i*lit(2i64)),
        middle = gql_slice(xs.clone(),Some(1),Some(-1)),
        full = gql_slice(xs.clone(),None,Some(0)),
        reversed = gql_slice(xs.clone(),Some(3),Some(1)),
        tail_sum = gql_sum(gql_range(gql_arg("minimum"),gql_col("n","score")),|i|i),
        negative = gql_at(xs.clone(),lit(-1i64)),
        third = gql_at(xs,lit(2i64)),
        fraction = gql_range(lit(1.5f64),lit(3.7f64)),
        singleton = gql_range(lit(i64::MAX),lit(i64::MAX)),
        descending = gql_range(lit(3i64),lit(1i64)),
        empty_sum = gql_sum(gql_range(lit(2i64),lit(1i64)),|i|i),
        absent = gql_range(lit(NULL),lit(3i64)),
    );
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(2.))).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    for (row, (total, doubled, third)) in [(3, 0, None), (10, 14, Some(3)), (28, 50, Some(3))]
        .into_iter()
        .enumerate()
    {
        let trace = runner.trace_row(row).unwrap();
        let number = |name: &str| trace[name].value.i64().unwrap().get(0);
        assert_eq!(number("total"), Some(total));
        assert_eq!(number("doubled"), Some(doubled));
        assert_eq!(number("third"), third);
        assert_eq!(number("negative"), None);
        assert_eq!(number("empty_sum"), Some(0));
        assert_eq!(trace["absent"].value.null_count(), 1);
        assert_eq!(trace["total"].bindings.len(), 1);
    }
    let trace = runner.trace_row(1).unwrap();
    let list = |name: &str| trace[name].value.list().unwrap().get_as_series(0).unwrap();
    assert_eq!(
        list("middle")
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [2, 3]
    );
    assert_eq!(
        list("fraction")
            .f64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [1.5, 2.5, 3.5]
    );
    assert_eq!(list("singleton").i64().unwrap().get(0), Some(i64::MAX));
    assert!(list("descending").is_empty());
    assert_eq!(list("full").len(), 4);
    assert!(list("reversed").is_empty());
    assert_eq!(trace["tail_sum"].value.f64().unwrap().get(0), Some(9.));
    runner.set_args(Some(args(9.)));
    runner.run().unwrap();
    assert_eq!(
        runner.trace_row(2).unwrap()["doubled"]
            .value
            .i64()
            .unwrap()
            .get(0),
        Some(0)
    );
}

#[test]
fn collection_sum_preserves_occurrences_and_range_unwinds_with_source_indices() {
    let tokens = tbl_def!((id: ["s1","s2"]), (label: ["Sentence","Sentence"]), (text: ["birds sing sing","birds fly"])).unwrap();
    let graph =
        KnowledgeGraph::new(tokens, KnowledgeGraph::empty().unwrap().links().clone()).unwrap();
    let query = gql_with!(matching(node("s"),[]); words = gql_split(gql_col("s","text"),lit(" ")));
    let words = gql_var("words");
    let query = gql_with!(query;
        hits = gql_sum_where(words.clone(),|w|w.eq(lit("sing")),|_|lit(1i64)),
        positions = gql_range(lit(0i64),gql_size(words.clone()).cast(crate::collections::dataframe::pl::DataType::Int64)-lit(1i64)),
    );
    let rows = query.unwind(gql_var("positions"), "i");
    let query = gql_return!(rows; word = gql_at(words,gql_var("i")), hits = gql_var("hits"));
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 5);
    for (i, (word, index, hits)) in [
        ("birds", 0, 2),
        ("sing", 1, 2),
        ("sing", 2, 2),
        ("birds", 0, 0),
        ("fly", 1, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let row = runner.trace_row(i).unwrap();
        assert_eq!(row["word"].value.str().unwrap().get(0), Some(word));
        assert_eq!(row["hits"].value.i32().unwrap().get(0), Some(hits));
        assert_eq!(
            runner.provenance()[i].rows().next().unwrap().occurrences[0].index,
            index
        );
    }
}

#[test]
fn collection_sum_skips_null_elements_and_rejects_missing_lists_and_invalid_inputs() {
    use crate::collections::dataframe::pl::NULL;
    let query = gql_return!(matching(node("n"),[]);
        mixed = gql_sum(gql_range(lit(1i64),lit(3i64)),|n|gql_case(n.clone().neq(lit(2i64)),n).end()),
        filtered = gql_sum_where(gql_split(lit("3,x,4"),lit(",")),|x|x.neq(lit("x")),gql_to_integer),
    );
    let out = read(query, graph().sources());
    assert_eq!(
        out.get_column("mixed").unwrap().i64().unwrap().get(0),
        Some(4)
    );
    assert_eq!(
        out.get_column("filtered").unwrap().i64().unwrap().get(0),
        Some(7)
    );
    for value in [
        gql_sum(gql_range(lit(NULL), lit(1i64)), |i| i),
        gql_sum(gql_split(lit("a,b"), lit(",")), |w| w),
        gql_sum(gql_range(lit(1i64), lit(3i64)), |i| i.sum()),
        gql_range(lit("1"), lit(2i64)),
        gql_range(lit(i64::MIN), lit(i64::MAX)),
    ] {
        let query = gql_return!(matching(node("n"),[]); x = value);
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn collection_sum_after_grouped_with_keeps_the_input_bindings() {
    use super::super::gql_ir::Reducer;
    let groups = matching(node("n"), []).with_aggregates(
        [ExpressionItem::new(gql_col("n", "label"), "kind")],
        [
            Reducer::Collect.of(gql_col("n", "score"), "scores"),
            Reducer::Sum.of(gql_col("n", "score"), "total"),
        ],
    );
    let query = gql_return!(groups;
        across_rows = gql_var("total"),
        within_list = gql_sum(gql_var("scores"), |x| x),
        squares = gql_sum_where(gql_var("scores"), |x|x.gt(lit(2i64)), |x|x.clone()*x),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let trace = runner.trace_row(0).unwrap();
    for (name, expected) in [("across_rows", 13), ("within_list", 13), ("squares", 65)] {
        assert_eq!(trace[name].value.i64().unwrap().get(0), Some(expected));
        assert_eq!(trace[name].bindings.len(), 3);
    }
    assert_eq!(runner.provenance()[0].inputs["scores"].len(), 3);
}

#[test]
fn correlated_token_predicates_read_each_nodes_target_and_trace_both_fields() {
    let tokens = tbl_def!(
        (id: ["s1","s2","s3"]), (label: ["Sentence","Sentence","Sentence"]),
        (text: ["birds sing sing","birds sing sing","birds sing sing"]),
        (target: ["sing","birds","fly"]),
    )
    .unwrap();
    let graph =
        KnowledgeGraph::new(tokens, KnowledgeGraph::empty().unwrap().links().clone()).unwrap();
    let query = gql_with!(matching(node("s"),[]);
        words = gql_split(gql_col("s","text"),lit(" ")), target = gql_col("s","target"),
    );
    let words = gql_var("words");
    let hit = |w: crate::collections::dataframe::GDSExpr| w.eq(gql_var("target"));
    let query = gql_return!(query;
        hits = gql_filter(words.clone(), |w|w.eq(gql_col("s","target"))),
        n = gql_sum_where(words.clone(),hit, |_|lit(1i64)),
        found = gql_any(words.clone(),hit), once = gql_single(words.clone(),hit),
        none = gql_none(words.clone(),hit), every = gql_all(words,hit),
    );
    let plain = read(query.clone(), graph.sources());
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    assert_eq!(base.node().fingerprint(), plain.fingerprint());
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        plain.fingerprint()
    );
    for (i, (target, n)) in [("sing", 2), ("birds", 1), ("fly", 0)]
        .into_iter()
        .enumerate()
    {
        let row = runner.trace_row(i).unwrap();
        let hits = row["hits"].value.list().unwrap().get_as_series(0).unwrap();
        assert_eq!(
            hits.str().unwrap().iter().collect::<Vec<_>>(),
            vec![Some(target); n]
        );
        assert_eq!(row["n"].value.i32().unwrap().get(0), Some(n as i32));
        for (name, value) in [
            ("found", n > 0),
            ("once", n == 1),
            ("none", n == 0),
            ("every", false),
        ] {
            assert_eq!(row[name].value.bool().unwrap().get(0), Some(value));
        }
        for key in ["hits", "n", "found"] {
            assert_eq!(row[key].bindings.len(), 2);
            assert!(row[key]
                .bindings
                .iter()
                .any(|b| b.value.str().unwrap().get(0) == Some(target)));
        }
    }
}

#[test]
fn correlated_constant_lists_broadcast_over_joined_nodes_and_links() {
    let query = matching(node("a"), [outgoing("r", node("b"))]);
    let values = gql_range(lit(1i64), lit(3i64));
    let keep = |x: crate::collections::dataframe::GDSExpr| x.gt_eq(gql_col("r", "weight"));
    let query = gql_return!(query;
        products = gql_map(gql_filter(values.clone(),keep), |x|x*gql_col("r","weight")),
        weighted = gql_sum_where(values.clone(),keep, |x|x*gql_col("r","weight")),
        shifted = gql_map(values.clone(),|x|x+gql_col("a","score")+gql_col("b","score")+gql_col("r","weight")),
        repeated = gql_map(values, |_|gql_col("r","weight")),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 3);
    for i in 0..3 {
        let row = runner.trace_row(i).unwrap();
        let list = |name: &str| {
            row[name]
                .value
                .list()
                .unwrap()
                .get_as_series(0)
                .unwrap()
                .i64()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>()
        };
        let weight = row["weighted"].bindings[0]
            .value
            .i64()
            .unwrap()
            .get(0)
            .unwrap();
        assert_eq!(list("repeated"), vec![weight; 3]);
        assert_eq!(
            list("products"),
            (weight..=3).map(|x| x * weight).collect::<Vec<_>>()
        );
        assert_eq!(
            row["weighted"].value.i64().unwrap().get(0),
            Some(list("products").iter().sum())
        );
        assert_eq!(row["shifted"].bindings.len(), 3);
        let shift = weight + if weight == 4 { 11 } else { 6 };
        assert_eq!(list("shifted"), vec![shift + 1, shift + 2, shift + 3]);
    }
}

#[test]
fn correlated_load_preserves_empty_lists_null_lists_and_null_elements() {
    use crate::collections::dataframe::pl::DataFrame;
    let values = |v: &[Option<i64>]| Some(Series::new("".into(), v));
    let lists = Series::new(
        "xs".into(),
        [
            values(&[Some(9)]),
            values(&[]),
            None,
            values(&[None, Some(2)]),
            values(&[Some(3)]),
        ],
    );
    let scales = Series::new(
        "scale".into(),
        [Some(0i64), Some(1), Some(2), Some(3), None],
    );
    let frame = DataFrame::new(5, vec![lists.into(), scales.into()])
        .unwrap()
        .slice(1, 4);
    let mut bindings = Bindings::default();
    bindings.set("samples", GDSDataFrame::new(frame)).unwrap();
    let load = AstNode::LoadBinding {
        name: "samples".into(),
        variable: "r".into(),
    };
    let query = gql_return!(load;
        scaled = gql_map(gql_col("r","xs"),|x|x*gql_col("r","scale")),
        selected = gql_filter(gql_col("r","xs"),|x|x.lt(gql_col("r","scale"))),
    );
    let out = Statement::new(query, graph().sources())
        .run_with_bindings(None, None, &mut bindings)
        .unwrap();
    for key in ["scaled", "selected"] {
        let column = out.get_column(key).unwrap();
        let lists = column.list().unwrap();
        assert!(lists.get_as_series(0).unwrap().is_empty());
        assert!(lists.get_as_series(1).is_none());
        let elements = |i| {
            lists
                .get_as_series(i)
                .unwrap()
                .i64()
                .unwrap()
                .iter()
                .collect::<Vec<_>>()
        };
        if key == "scaled" {
            assert_eq!(elements(2), [None, Some(6)]);
            assert_eq!(elements(3), [None]);
        } else {
            assert_eq!(elements(2), [Some(2)]);
            assert!(elements(3).is_empty());
        }
    }
}

#[test]
fn correlated_group_uses_current_argument_and_with_alias_and_rejects_expired_names() {
    use super::super::gql_ir::Reducer;
    let groups = matching(node("n"), []).with_aggregates(
        [],
        [
            Reducer::Collect.of(gql_col("n", "score"), "scores"),
            Reducer::Sum.of(gql_col("n", "score"), "total"),
        ],
    );
    let query =
        gql_with!(groups.clone(); threshold = gql_to_float(gql_var("total")) / gql_arg("minimum"));
    let query = query.where_expr(gql_any(gql_var("scores"), |x| x.gt(gql_var("threshold"))));
    let query = gql_return!(query;
        above = gql_filter(gql_var("scores"),|x|x.gt(gql_var("threshold"))),
        scaled = gql_map(gql_var("scores"),|x|gql_to_float(x)*gql_to_float(gql_var("total"))),
    );
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(3.))).with_provenance();
    runner.run().unwrap();
    let trace = runner.trace_row(0).unwrap();
    let list = |name: &str| trace[name].value.list().unwrap().get_as_series(0).unwrap();
    assert_eq!(
        list("above")
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [7]
    );
    assert_eq!(
        list("scaled")
            .f64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [26., 52., 91.]
    );
    runner.set_args(Some(args(1.)));
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 0);
    assert!(runner.provenance().is_empty());
    let bad = gql_return!(groups; bad = gql_map(gql_var("scores"),|x|x+gql_col("n","score")));
    assert!(Statement::new(bad, graph().sources())
        .run(None, None)
        .is_err());
}

#[test]
fn nested_quantifiers_and_sums_distinguish_words_from_search_terms() {
    let nodes = tbl_def!(
        (id:["q1","q2","q3"]), (label:["Question","Question","Question"]),
        (text:["birds sing sing","birds sing sing","fly fly"]), (terms:["birds sing","birds fly","fly"]),
    ).unwrap();
    let graph =
        KnowledgeGraph::new(nodes, KnowledgeGraph::empty().unwrap().links().clone()).unwrap();
    let query = gql_with!(matching(node("q"),[]);
        words = gql_split(gql_col("q","text"),lit(" ")),
        terms = gql_split(gql_col("q","terms"),lit(" ")),
    );
    let query = gql_return!(query;
        counts = gql_map(gql_var("terms"), |term| gql_sum_where(gql_var("words"), |word|word.eq(term), |_|lit(1i64))),
        covered = gql_all(gql_var("terms"), |term| gql_any(gql_var("words"), |word|word.eq(term))),
        missing = gql_filter(gql_var("terms"), |term| gql_none(gql_var("words"), |word|word.eq(term))),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    for (i, (counts, covered, missing)) in [
        (vec![1, 2], true, vec![]),
        (vec![1, 0], false, vec!["fly"]),
        (vec![2], true, vec![]),
    ]
    .into_iter()
    .enumerate()
    {
        let row = runner.trace_row(i).unwrap();
        let list = |name: &str| row[name].value.list().unwrap().get_as_series(0).unwrap();
        assert_eq!(
            list("counts")
                .i32()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            counts
        );
        assert_eq!(row["covered"].value.bool().unwrap().get(0), Some(covered));
        assert_eq!(
            list("missing")
                .str()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            missing
        );
        for key in ["counts", "covered", "missing"] {
            assert_eq!(row[key].bindings.len(), 2);
        }
    }
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
}

#[test]
fn nested_ranges_keep_the_outer_source_and_three_lexical_levels_distinct() {
    let pair = || gql_range(lit(1i64), lit(2i64));
    let cube = || {
        gql_map(pair(), |x| {
            gql_map(pair(), |y| {
                gql_map(pair(), |z| x * lit(100i64) + y * lit(10i64) + z)
            })
        })
    };
    // Temporary authoring identities must not affect an expression's identity.
    assert_eq!(cube(), cube());
    let query = gql_return!(matching(node("n"),[]);
        cube = cube(),
        triangle = gql_map(gql_range(lit(1i64),lit(3i64)),|x|gql_map(gql_range(lit(1i64),x),|y|y)),
        repeated = gql_map(pair(),|x| gql_map(pair(),|_|x)),
        shadowed = gql_map(pair(),|_|gql_map(pair(),|x|x)),
        larger = gql_map(pair(), |x|gql_filter(pair(), |y|y.gt(x))),
    );
    let result = read(query, graph().sources());
    let first = |name: &str| {
        result
            .get_column(name)
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap()
    };
    let matrix = |s: Series| {
        s.list()
            .unwrap()
            .series_iter()
            .map(|row| {
                row.unwrap()
                    .i64()
                    .unwrap()
                    .no_null_iter()
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        matrix(first("triangle")),
        vec![vec![1], vec![1, 2], vec![1, 2, 3]]
    );
    assert_eq!(matrix(first("repeated")), vec![vec![1, 1], vec![2, 2]]);
    assert_eq!(matrix(first("shadowed")), vec![vec![1, 2], vec![1, 2]]);
    assert_eq!(matrix(first("larger")), vec![vec![2], vec![]]);
    let cube = first("cube");
    assert_eq!(
        matrix(cube.list().unwrap().get_as_series(0).unwrap()),
        vec![vec![111, 112], vec![121, 122]]
    );
    assert_eq!(
        matrix(cube.list().unwrap().get_as_series(1).unwrap()),
        vec![vec![211, 212], vec![221, 222]]
    );
}

#[test]
fn nested_sum_reads_both_elements_the_current_row_and_rebound_arguments() {
    let query = gql_with!(matching(node("n"),[]); k = gql_col("n","score"));
    let query = gql_return!(query;
        totals = gql_map(gql_range(lit(1i64),lit(2i64)),|x| gql_sum_where(
            gql_range(lit(1i64),lit(3i64)),|y|y.gt(x.clone()), |y|x.clone()*lit(10i64)+y+gql_var("k")+gql_arg("minimum")
        )),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    for delta in [0., 1.] {
        runner.set_args(Some(args(delta)));
        runner.run().unwrap();
        for (i, (left, right)) in [(29., 25.), (33., 27.), (39., 30.)].into_iter().enumerate() {
            let trace = runner.trace_row(i).unwrap();
            let cell = &trace["totals"];
            assert_eq!(cell.bindings.len(), 1);
            let values = cell.value.list().unwrap().get_as_series(0).unwrap();
            assert_eq!(
                values
                    .f64()
                    .unwrap()
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [left + 2. * delta, right + delta]
            );
        }
    }
}

#[test]
fn nested_empty_quantifiers_and_invalid_captures_respect_scope() {
    let empty = || gql_range(lit(1i64), lit(0i64));
    let query = gql_return!(matching(node("n"),[]);
        every = gql_all(empty(),|x|gql_any(empty(),|y|x.eq(y))),
        some = gql_any(empty(),|x|gql_all(empty(),|y|x.eq(y))),
        missing = gql_all(gql_range(lit(1i64),lit(2i64)), |x|gql_any(empty(),|y|y.eq(x))),
    );
    let result = read(query, graph().sources());
    for (name, want) in [("every", true), ("some", false), ("missing", false)] {
        assert_eq!(
            result.get_column(name).unwrap().bool().unwrap().get(0),
            Some(want)
        );
    }
    let mut escaped = None;
    let _ = gql_map(empty(), |x| {
        escaped = Some(x.clone());
        x
    });
    for bad in [
        escaped.unwrap(),
        gql_map(empty(), |_| gql_map(empty(), |y| y + gql_var("unbound"))),
    ] {
        let query = gql_return!(matching(node("n"),[]); invalid = bad);
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn nested_quantifier_order_distinguishes_corpus_coverage_from_one_sentence() {
    use super::super::gql_ir::Reducer;
    let nodes = tbl_def!(
        (id: ["s1","s2"]), (label: ["Sentence","Sentence"]),
        (text: ["birds sing","birds fly"]),
    )
    .unwrap();
    let graph =
        KnowledgeGraph::new(nodes, KnowledgeGraph::empty().unwrap().links().clone()).unwrap();
    let grouped = matching(node("s"), []).with_aggregates(
        [],
        [Reducer::Collect.of(gql_split(gql_col("s", "text"), lit(" ")), "sentences")],
    );
    let query = gql_with!(grouped; terms = gql_split(gql_arg("terms"),lit(" ")));
    let query = gql_return!(query;
        across = gql_all(gql_var("terms"), |term|
            gql_any(gql_var("sentences"), |sentence|
                gql_any(sentence,|word| word.eq(term)))),
        together = gql_any(gql_var("sentences"), |sentence|
            gql_all(gql_var("terms"), |term|
                gql_any(sentence,|word| word.eq(term)))),
        witnesses = gql_filter(gql_var("sentences"), |sentence|
            gql_all(gql_var("terms"), |term|
                gql_any(sentence,|word| word.eq(term)))),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    for (terms, across, together, witnesses) in [
        ("sing fly", true, false, 0),
        ("birds sing", true, true, 1),
        ("birds", true, true, 2),
        ("birds swim", false, false, 0),
    ] {
        runner.set_args(Some(
            [("terms".into(), SourceValue::String(terms.into()))].into(),
        ));
        runner.run().unwrap();
        let cells = runner.trace_row(0).unwrap();
        for (name, expected) in [("across", across), ("together", together)] {
            assert_eq!(
                cells[name].value.bool().unwrap().get(0),
                Some(expected),
                "{terms} {name}"
            );
            assert_eq!(cells[name].bindings.len(), 2);
        }
        let matches = cells["witnesses"]
            .value
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap();
        assert_eq!(matches.len(), witnesses);
        assert_eq!(together, !matches.is_empty());
        let base = runner.base().unwrap();
        let plan = crate::collections::dataframe::GDSPlan::from_bytes(
            &base.path().plan().to_bytes().unwrap(),
        )
        .unwrap();
        assert_eq!(
            GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
            base.node().fingerprint()
        );
    }
}

#[test]
fn correlated_exists_filters_witnesses_without_exporting_them() {
    let outer = matching(node("a").with_label("Item"), []);
    let witness = matching(
        node("a"),
        [outgoing("edge", node("b").with_label("Item")).with_type("USES")],
    )
    .where_expr(gql_col("b", "score").gt_eq(gql_arg("minimum")));
    let query = gql_return!(outer.where_exists(witness); name = gql_col("a", "name"));
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(4.))).with_provenance();
    runner.run().unwrap();
    let info = &runner.metadata().info;
    assert!(info.relationship_types.contains("USES"));
    assert!(info.node_properties["Item"].contains("score"));
    let base = runner.base().unwrap();
    let names = base.node().property("name").unwrap();
    let names = names.str().unwrap();
    assert_eq!(
        names.no_null_iter().collect::<Vec<_>>(),
        ["alpha", "beta"]
    );
    assert_eq!(runner.provenance().len(), 2);
    assert_eq!(
        runner.provenance()[0].binding("a").unwrap().id.as_deref(),
        Some("a")
    );
    assert!(runner.provenance()[0].binding("edge").is_none());
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    runner.set_args(Some(args(7.)));
    runner.run().unwrap();
    let base = runner.base().unwrap();
    assert_eq!(base.row_count(), 1);
    assert_eq!(
        base.node().property("name").unwrap().str().unwrap().get(0),
        Some("beta")
    );
}

#[test]
fn exists_correlates_all_shared_ids_and_preserves_outer_duplicates() {
    let outer = matching(node("a"), [outgoing("r", node("b"))]);
    let path = matching(
        node("a"),
        [outgoing("x", node("mid")), outgoing("y", node("b"))],
    );
    // a reaches c in two hops, but no direct edge has that same endpoint pair.
    let query = gql_return!(outer.clone().where_not_exists(path); id = gql_col("r", "id"));
    assert_eq!(read(query, graph().sources()).dataframe().height(), 3);
    let witness = matching(node("b"), [outgoing("x", node("c"))]);
    let query = gql_return!(outer.clone().where_exists(witness.clone()); id = gql_col("r", "id"));
    let result = read(query, graph().sources());
    let mut ids: Vec<_> = result
        .dataframe()
        .column("id")
        .unwrap()
        .str()
        .unwrap()
        .no_null_iter()
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, ["ab1", "ab2"]);
    let query = gql_return!(outer.where_not_exists(witness); id = gql_col("r","id"));
    let result = read(query, graph().sources());
    assert_eq!(result.dataframe().height(), 1);
    assert_eq!(
        result
            .dataframe()
            .column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("bc")
    );
}

#[test]
fn exists_rejects_disconnected_conflicting_and_escaping_bindings() {
    let outer = matching(node("a"), []);
    for pattern in [
        matching(node("x"), [outgoing("edge", node("b"))]),
        matching(node("x"), [outgoing("a", node("b"))]),
        matching(node("a"), []),
    ] {
        let query = gql_return!(outer.clone().where_exists(pattern); name = gql_col("a","name"));
        assert!(query.lower(&graph()).is_err());
    }
    let pattern = matching(node("a"), [outgoing("edge", node("b"))]);
    let query = gql_return!(outer.where_exists(pattern); name = gql_col("b","name"));
    assert!(query.lower(&graph()).is_err());
}

#[test]
fn subquery_values_preserve_rows_null_positions_and_replay() {
    let pattern = matching(
        node("a"),
        [outgoing("r", node("b").with_label("Item")).with_type("USES")],
    )
    .where_expr(gql_col("r", "weight").gt_eq(gql_arg("minimum")));
    let input = matching(node("a").with_label("Item"), [])
        .with_exists(pattern.clone(), "found")
        .with_count(pattern.clone(), "n")
        .with_collect(pattern.clone(), gql_col("r", "weight"), "weights")
        .with_collect(pattern, gql_col("b", "nickname"), "names");
    let query = gql_return!(input;
        found = gql_var("found"), n = gql_var("n"), weights = gql_var("weights"), names = gql_var("names"),
        large = gql_any(gql_var("weights"), |w| w.gt(lit(3i64))));
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(2.))).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let frame = runner.results().unwrap().dataframe();
    assert_eq!(frame.height(), 3);
    let weights = frame.column("weights").unwrap().list().unwrap();
    for (i, expected) in [&[2i64, 3][..], &[4], &[]].into_iter().enumerate() {
        let values = weights.get_as_series(i).unwrap();
        assert_eq!(
            values
                .i64()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            frame.column("n").unwrap().u32().unwrap().get(i),
            Some(expected.len() as u32)
        );
        assert_eq!(
            frame.column("found").unwrap().bool().unwrap().get(i),
            Some(!expected.is_empty())
        );
        assert_eq!(
            frame.column("large").unwrap().bool().unwrap().get(i),
            Some(i == 1)
        );
    }
    let names = frame.column("names").unwrap().list().unwrap();
    assert_eq!(names.get_as_series(0).unwrap().null_count(), 2);
    assert_eq!(
        names.get_as_series(1).unwrap().str().unwrap().get(0),
        Some("C")
    );
    assert!(names.get_as_series(2).unwrap().is_empty());
    assert!(runner.metadata().info.node_properties["Item"].contains("nickname"));
    let trace = runner.trace_row(0).unwrap();
    assert_eq!(trace["names"].bindings.len(), 1);
    assert_eq!(trace["names"].bindings[0].binding.id.as_deref(), Some("a"));
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        base.node().fingerprint()
    );
    runner.set_args(Some(args(10.)));
    runner.run().unwrap();
    let frame = runner.results().unwrap().dataframe();
    assert_eq!(frame.height(), 3);
    assert!(frame
        .column("n")
        .unwrap()
        .u32()
        .unwrap()
        .iter()
        .all(|n| n == Some(0)));
    assert!(frame
        .column("weights")
        .unwrap()
        .list()
        .unwrap()
        .get_as_series(0)
        .unwrap()
        .is_empty());
}

#[test]
fn correlated_lists_feed_membership_and_preserve_parallel_outer_rows() {
    let pattern = matching(node("b"), [outgoing("next", node("c"))]);
    let outer = matching(node("a"), [outgoing("edge", node("b"))]);
    let input = outer
        .clone()
        .with_collect(pattern.clone(), gql_col("c", "name"), "targets")
        .where_expr(gql_in(lit("gamma"), gql_var("targets")));
    let query = gql_return!(input; edge = gql_col("edge","id"));
    assert_eq!(read(query, graph().sources()).row_count(), 2);
    for invalid in [
        outer.clone().with_count(pattern.clone(), "a"),
        outer.clone().with_count(pattern.clone(), ""),
        outer.with_collect(pattern, gql_col("missing", "name"), "invalid"),
    ] {
        let query = gql_return!(invalid; id = gql_col("a","id"));
        assert!(query.lower(&graph()).is_err());
    }
}

#[test]
fn nested_counts_keep_parallel_witnesses_and_distinguish_empty_scopes() {
    use crate::collections::dataset::base_frame::compute::SubqueryKind;
    let next = matching(node("b"), [outgoing("second", node("c"))]);
    let direct = matching(node("a"), [outgoing("first", node("b"))]);
    let counts = direct.clone().with_count(next.clone(), "degree");
    let input = matching(node("a"), [])
        .with_collect(counts, gql_var("degree"), "degrees")
        .with_collect(
            direct.where_exists(next),
            gql_col("b", "name"),
            "continuing",
        );
    let query =
        gql_return!(input; degrees = gql_var("degrees"), continuing = gql_var("continuing"));
    let plain = read(query.clone(), graph().sources());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(plain.fingerprint(), runner.results().unwrap().fingerprint());
    let frame = plain.dataframe();
    for (i, expected) in [&[1u32, 1][..], &[0], &[]].into_iter().enumerate() {
        let list = frame
            .column("degrees")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            list.u32().unwrap().no_null_iter().collect::<Vec<_>>(),
            expected
        );
        let rows = &runner.provenance()[i].subqueries;
        assert_eq!(rows[0].alias.as_deref(), Some("degrees"));
        assert_eq!(rows[0].witnesses.len(), expected.len());
        let forms = frame
            .column("continuing")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(forms.len(), if i == 0 { 2 } else { 0 });
        assert_eq!(rows[1].witnesses.len(), forms.len());
    }
    let row = &runner.provenance()[0];
    assert!(row.binding("b").is_none());
    for (i, id) in ["ab1", "ab2"].into_iter().enumerate() {
        let direct = &row.subqueries[0].witnesses[i];
        assert_eq!(direct.binding("first").unwrap().id.as_deref(), Some(id));
        assert_eq!(direct.subqueries[0].kind, SubqueryKind::Count);
        let nested = &direct.subqueries[0].witnesses[0];
        assert_eq!(nested.binding("second").unwrap().path, ["b", "c"]);
        assert!(nested.binding("first").is_none());
        assert_eq!(
            row.subqueries[1].witnesses[i].subqueries[0].kind,
            SubqueryKind::Exists
        );
    }
    assert!(
        runner.provenance()[1].subqueries[0].witnesses[0].subqueries[0]
            .witnesses
            .is_empty()
    );
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        plain.fingerprint()
    );
}

#[test]
fn grouped_witnesses_keep_negative_evidence_per_contributor() {
    use crate::collections::dataset::base_frame::{compute::SubqueryKind, gql_ir::Reducer};
    let pattern = matching(node("a"), [outgoing("edge", node("b"))]);
    let absent = pattern
        .clone()
        .where_expr(gql_col("b", "score").gt(lit(100i64)));
    let query = matching(node("a"), [])
        .where_not_exists(absent)
        .with_count(pattern, "n")
        .aggregate([], [Reducer::Sum.of(gql_var("n"), "total")]);
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let rows = runner.provenance()[0].rows();
    assert_eq!(rows.len(), 3);
    for (row, n) in rows.zip([2, 1, 0]) {
        assert_eq!(row.subqueries[0].kind, SubqueryKind::NotExists);
        assert!(row.subqueries[0].witnesses.is_empty());
        assert_eq!(row.subqueries[1].witnesses.len(), n);
    }
}

#[test]
fn distant_sentence_binding_constrains_each_shared_subject_and_its_trace() {
    let nodes = tbl_def!(
        (id: ["s1", "s2", "w", "v1", "v2"]),
        (label: ["Sentence", "Sentence", "Word", "Verb", "Verb"]),
        (text: ["sing", "fly", "birds", "sing", "fly"]),
    )
    .unwrap();
    let links = tbl_def!(
        (id: ["p1", "p2", "p3", "a1", "a2", "v1", "v2"]),
        (source: ["s1", "s1", "s2", "w", "w", "s1", "s2"]),
        (target: ["w", "w", "w", "v1", "v2", "v1", "v2"]),
        (kind: ["SUBJECT", "SUBJECT", "SUBJECT", "ACTION", "ACTION", "VERB", "VERB"]),
    )
    .unwrap();
    let graph = KnowledgeGraph::new(nodes, links).unwrap();
    let outer = matching(
        node("s").with_label("Sentence"),
        [outgoing("p", node("w")).with_type("SUBJECT")],
    );
    let actions = matching(node("w"), [outgoing("a", node("v")).with_type("ACTION")]);
    let actual = matching(node("s"), [outgoing("r", node("v")).with_type("VERB")]);
    let input = outer
        .with_collect(
            actions.clone().where_exists(actual),
            gql_col("v", "text"),
            "verbs",
        )
        .with_collect(
            actions.where_expr(gql_col("s", "text").eq(gql_col("v", "text"))),
            gql_col("p", "id"),
            "subjects",
        );
    let query = gql_return!(input; sentence = gql_col("s","text"), verbs = gql_var("verbs"), subjects = gql_var("subjects"));
    let plain = read(query.clone(), graph.sources());
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().fingerprint(), plain.fingerprint());
    assert_eq!(plain.row_count(), 3);
    for (i, (sentence, verb, edge)) in [
        ("s1", "sing", "p1"),
        ("s1", "sing", "p2"),
        ("s2", "fly", "p3"),
    ]
    .into_iter()
    .enumerate()
    {
        for (name, expected) in [("verbs", verb), ("subjects", edge)] {
            let values = plain
                .dataframe()
                .column(name)
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(i)
                .unwrap();
            assert_eq!(
                values
                    .str()
                    .unwrap()
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [expected]
            );
        }
        let row = &runner.provenance()[i];
        assert_eq!(row.subqueries[0].witnesses.len(), 1);
        let action = &row.subqueries[0].witnesses[0];
        let witness = &action.subqueries[0].witnesses[0];
        assert_eq!(witness.binding("s").unwrap().id.as_deref(), Some(sentence));
        assert_eq!(
            witness.binding("v").unwrap().id,
            action.binding("v").unwrap().id
        );
        assert!(row.binding("v").is_none());
        let trace = runner.trace_row(i).unwrap();
        assert!(trace["verbs"]
            .bindings
            .iter()
            .any(|b| b.reference.alias == "s"));
    }
    let path = runner.base().unwrap().path();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&path.plan().to_bytes().unwrap())
        .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        plain.fingerprint()
    );
}

#[test]
fn with_lists_and_scalars_are_correlated_by_occurrence_and_keep_lineage() {
    let outer = matching(node("a").with_label("Item"), [])
        .where_expr(gql_col("a", "id").eq(lit("a")))
        .unwind(gql_split(lit("beta gamma beta"), lit(" ")), "term");
    let input = gql_with!(outer;
        allowed = gql_split(gql_var("term"),lit(",")),
        threshold = gql_col("a","score") + gql_arg("minimum")
    );
    let targets = matching(node("a"), [outgoing("r", node("b"))]).where_expr(
        gql_in(gql_col("b", "name"), gql_var("allowed"))
            .and(gql_col("r", "weight").gt_eq(gql_var("threshold"))),
    );
    let input = input.with_collect(
        targets,
        gql_col("r", "weight") - gql_var("threshold"),
        "offsets",
    );
    let query = gql_return!(input; offsets = gql_var("offsets"));
    let mut runner =
        Runner::new(Statement::new(query, graph().sources()), Some(args(1.))).with_provenance();
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.row_count(), 3);
    let lists = result
        .dataframe()
        .column("offsets")
        .unwrap()
        .list()
        .unwrap();
    for (i, n) in [1, 0, 1].into_iter().enumerate() {
        let values = lists.get_as_series(i).unwrap();
        assert_eq!(values.len(), n);
        let trace = &runner.provenance()[i];
        assert_eq!(trace.occurrences[0].index, i as u32);
        assert_eq!(trace.subqueries[0].witnesses.len(), n);
        if n > 0 {
            assert_eq!(values.f64().unwrap().get(0), Some(0.));
            assert_eq!(
                trace.subqueries[0].witnesses[0]
                    .binding("r")
                    .unwrap()
                    .id
                    .as_deref(),
                Some("ab2")
            );
        }
    }
    assert!(runner.trace_row(0).unwrap()["offsets"]
        .bindings
        .iter()
        .any(|b| b.reference.property == "score"));
    let path = runner.base().unwrap().path();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&path.plan().to_bytes().unwrap())
        .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        result.fingerprint()
    );
    runner.set_args(Some(args(0.)));
    runner.run().unwrap();
    assert_eq!(runner.provenance()[0].subqueries[0].witnesses.len(), 2);
}

#[test]
fn nested_subqueries_resolve_free_values_and_keep_local_aliases_private() {
    let outer = matching(node("a"), [])
        .where_expr(gql_col("a", "id").eq(lit("a")))
        .unwind(gql_split(lit("gamma beta"), lit(" ")), "wanted");
    let input =
        gql_with!(outer; degree = lit(99i32), terms = gql_split(gql_var("wanted"),lit(",")));
    let second = matching(node("b"), [outgoing("next", node("c"))])
        .where_expr(gql_in(gql_col("c", "name"), gql_var("terms")));
    let first = matching(node("a"), [outgoing("r", node("b"))]).with_count(second, "degree");
    let query = gql_return!(input.with_collect(first,gql_var("degree"),"counts");
        counts = gql_var("counts"), original = gql_var("degree"));
    let result = read(query, graph().sources());
    for (i, expected) in [[1, 1], [0, 0]].into_iter().enumerate() {
        let counts = result
            .dataframe()
            .column("counts")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            counts
                .u32()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            result
                .dataframe()
                .column("original")
                .unwrap()
                .i32()
                .unwrap()
                .get(i),
            Some(99)
        );
    }
    let bad = matching(node("a"), []).with_count(
        matching(node("a"), [outgoing("r", node("b"))]).where_expr(gql_var("unknown")),
        "n",
    );
    assert!(gql_return!(bad; n = gql_var("n")).lower(&graph()).is_err());
}

#[test]
fn local_with_snapshots_siblings_before_rebinding_and_keeps_the_outer_value() {
    let outer = gql_with!(matching(node("a").with_label("Item"), []);
        score = gql_col("a","score"));
    let branch = matching(node("a"), [outgoing("r", node("b").with_label("Item"))]);
    let branch = gql_with!(branch;
        score = gql_col("r","weight"),
        original = gql_var("score"),
        names = gql_split(gql_col("b","name"), lit(",")));
    let branch = gql_with!(branch;
        score = gql_var("score") + lit(1i64),
        keep = gql_var("score").gt_eq(gql_var("original")));
    let query = gql_return!(outer.with_collect(branch.where_expr(gql_var("keep")), gql_var("score"), "scores");
        original = gql_var("score"), scores = gql_var("scores"));
    let plain = read(query.clone(), graph().sources());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(plain.fingerprint(), runner.results().unwrap().fingerprint());
    let frame = plain.dataframe();
    assert_eq!(
        frame
            .column("original")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [2, 4, 7]
    );
    let scores = frame.column("scores").unwrap().list().unwrap();
    for (i, expected) in [&[3i64, 4][..], &[5], &[]].into_iter().enumerate() {
        assert_eq!(
            scores
                .get_as_series(i)
                .unwrap()
                .i64()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            expected
        );
    }
    let row = &runner.provenance()[0];
    assert!(row.local_with.is_empty());
    let values = &row.subqueries[0].witnesses[1].local_with;
    assert_eq!(values.len(), 2);
    assert_eq!(values[0]["score"].i64().unwrap().get(0), Some(3));
    assert_eq!(values[0]["original"].i64().unwrap().get(0), Some(2));
    assert_eq!(
        values[0]["names"]
            .list()
            .unwrap()
            .get_as_series(0)
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("beta")
    );
    assert_eq!(values[1]["score"].i64().unwrap().get(0), Some(4));
    assert!(runner.metadata().info.node_properties["Item"].contains("name"));
    assert!(runner.trace_row(0).unwrap()["scores"]
        .bindings
        .iter()
        .any(|b| b.reference.property == "score"));
    let path = runner.base().unwrap().path();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&path.plan().to_bytes().unwrap())
        .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        plain.fingerprint()
    );
}

#[test]
fn a_local_with_can_supply_a_deeper_predicate_without_leaking_its_names() {
    let input = matching(node("a"), []);
    let first = matching(node("a"), [outgoing("r", node("b"))]);
    let first = gql_with!(first; threshold = gql_col("r","weight") + lit(2i64));
    let second = matching(node("b"), [outgoing("next", node("c"))]);
    let second =
        gql_with!(second; qualifies = gql_col("next","weight").gt_eq(gql_var("threshold")));
    let branch = first.where_exists(second.where_expr(gql_var("qualifies")));
    let query = gql_return!(input.clone().with_count(branch.clone(),"count"); n = gql_var("count"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let counts = runner
        .results()
        .unwrap()
        .dataframe()
        .column("n")
        .unwrap()
        .u32()
        .unwrap();
    assert_eq!(counts.no_null_iter().collect::<Vec<_>>(), [1, 0, 0]);
    let witness = &runner.provenance()[0].subqueries[0].witnesses[0];
    assert_eq!(witness.binding("r").unwrap().id.as_deref(), Some("ab1"));
    let nested = &witness.subqueries[0].witnesses[0];
    assert_eq!(
        nested.local_with[0]["qualifies"].bool().unwrap().get(0),
        Some(true)
    );
    assert!(!nested.local_with[0].contains_key("threshold"));
    let leaked = gql_return!(input.clone().with_exists(branch,"ok"); leaked = gql_var("threshold"));
    assert!(leaked.lower(&graph()).is_err());
    let local = matching(node("a"), [outgoing("r", node("b"))]);
    let bad = gql_with!(local; a_new = lit(1i64), sibling = gql_var("a_new"));
    let bad = gql_return!(input.with_count(bad,"n"); n = gql_var("n"));
    assert!(bad.lower(&graph()).is_err());
}

#[test]
fn local_global_aggregation_keeps_empty_invocations_and_real_nulls_distinct() {
    use super::super::gql_ir::Reducer;
    let pattern = matching(node("a"), [outgoing("r", node("b"))]);
    let summary = pattern.with_aggregates(
        [],
        [
            Reducer::Count.of(gql_col("r", "id"), "n"),
            Reducer::Collect.of(gql_col("b", "nickname"), "names"),
            Reducer::Sum.of(gql_col("r", "weight"), "total"),
        ],
    );
    let query = gql_return!(matching(node("a"),[]).with_collect(summary, gql_var("n"),"counts"); counts = gql_var("counts"));
    let plain = read(query.clone(), graph().sources());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(plain.fingerprint(), runner.results().unwrap().fingerprint());
    let counts = plain.dataframe().column("counts").unwrap().list().unwrap();
    for (i, n) in [2usize, 1, 0].into_iter().enumerate() {
        let count = counts.get_as_series(i).unwrap();
        assert_eq!(count.len(), 1);
        assert_eq!(count.u32().unwrap().get(0), Some(n as u32));
        let trace = &runner.provenance()[i].subqueries[0];
        assert_eq!(trace.witnesses.len(), 1);
        let group = &trace.witnesses[0];
        assert_eq!(group.rows().len(), n);
        assert_eq!(group.inputs["names"].len(), n);
        assert_eq!(
            group.values["total"].i64().unwrap().get(0),
            [Some(5), Some(4), None][i]
        );
        assert_eq!(
            group.values["names"]
                .list()
                .unwrap()
                .get_as_series(0)
                .unwrap()
                .len(),
            usize::from(i == 1)
        );
        assert_eq!(
            group.inputs["names"].null_count(),
            if i == 0 { 2 } else { 0 }
        );
        assert!(runner.trace_row(i).unwrap()["counts"]
            .bindings
            .iter()
            .any(|b| b.reference.alias == "a"));
    }
    let path = runner.base().unwrap().path();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&path.plan().to_bytes().unwrap())
        .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        plain.fingerprint()
    );
}

#[test]
fn grouped_with_filters_per_occurrence_and_traces_group_inputs() {
    use super::super::gql_ir::Reducer;
    let outer = matching(node("a"), [])
        .where_expr(gql_col("a", "id").eq(lit("a")))
        .unwind(gql_split(lit("beta miss beta"), lit(" ")), "wanted");
    let branch = matching(node("a"), [outgoing("r", node("b"))])
        .where_expr(gql_col("b", "name").eq(gql_var("wanted")));
    let branch = gql_with!(branch; weight = gql_col("r","weight"));
    let grouped = branch.with_aggregates(
        [ExpressionItem::new(gql_col("b", "name"), "word")],
        [Reducer::Sum.of(gql_var("weight"), "total")],
    );
    let eligible = gql_with!(grouped.clone(); enough = gql_var("total").gt(lit(4i64)))
        .where_expr(gql_var("enough"));
    let query = gql_return!(outer.with_collect(eligible,gql_var("word"),"words").with_count(grouped.clone(),"n").with_exists(grouped,"exists");
        words = gql_var("words"), n = gql_var("n"), exists = gql_var("exists"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let frame = runner.results().unwrap().dataframe();
    for (i, n) in [1usize, 0, 1].into_iter().enumerate() {
        assert_eq!(
            frame.column("n").unwrap().u32().unwrap().get(i),
            Some(n as u32)
        );
        assert_eq!(
            frame.column("exists").unwrap().bool().unwrap().get(i),
            Some(n == 1)
        );
        let words = frame
            .column("words")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(words.len(), n);
        let groups = &runner.provenance()[i].subqueries[0].witnesses;
        assert_eq!(groups.len(), n);
        if n == 1 {
            assert_eq!(words.str().unwrap().get(0), Some("beta"));
            let group = &groups[0];
            assert_eq!(
                group.local_with[0]["enough"].bool().unwrap().get(0),
                Some(true)
            );
            assert_eq!(group.values["total"].i64().unwrap().get(0), Some(5));
            assert_eq!(
                group.inputs["total"]
                    .i64()
                    .unwrap()
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2, 3]
            );
            assert_eq!(
                group
                    .rows()
                    .map(|row| row.binding("r").unwrap().id.as_deref().unwrap())
                    .collect::<Vec<_>>(),
                ["ab1", "ab2"]
            );
            assert_eq!(
                group.rows().next().unwrap().local_with[0]["weight"]
                    .i64()
                    .unwrap()
                    .get(0),
                Some(2)
            );
        }
    }
}

#[test]
fn regrouping_local_distinct_values_preserves_each_groups_link_evidence() {
    use super::super::gql_ir::Reducer;
    let targets = matching(node("a"), [outgoing("r", node("b"))])
        .with_distinct([ExpressionItem::new(gql_col("b", "name"), "target")])
        .with_aggregates([], [Reducer::Count.of(gql_var("target"), "unique_targets")]);
    let input = matching(node("a"), []).with_collect(targets, gql_var("unique_targets"), "counts");
    let query = gql_return!(input; counts = gql_var("counts"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    for (i, n) in [1usize, 1, 0].into_iter().enumerate() {
        let group = &runner.provenance()[i].subqueries[0].witnesses[0];
        assert_eq!(
            group.values["unique_targets"].u32().unwrap().get(0),
            Some(n as u32)
        );
        assert_eq!(group.groups.len(), n);
        assert_eq!(group.rows().len(), [2, 1, 0][i]);
    }
    let beta = &runner.provenance()[0].subqueries[0].witnesses[0].groups[0];
    assert_eq!(beta.values["target"].str().unwrap().get(0), Some("beta"));
    assert_eq!(
        beta.rows()
            .map(|row| row.binding("r").unwrap().id.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["ab1", "ab2"]
    );
}

#[test]
fn local_unwind_preserves_null_elements_and_distinguishes_empty_and_missing_lists() {
    use crate::collections::dataframe::pl::DataFrame;
    let list = |v: &[Option<i64>]| Some(Series::new("".into(), v));
    let lists = Series::new(
        "xs".into(),
        [list(&[None, Some(7), Some(7)]), list(&[]), None],
    );
    let frame = DataFrame::new(3, vec![lists.into()]).unwrap();
    let mut bindings = Bindings::default();
    bindings.set("samples", GDSDataFrame::new(frame)).unwrap();
    let load = AstNode::LoadBinding {
        name: "samples".into(),
        variable: "row".into(),
    };
    let items = AstNode::OuterRow.unwind_indexed(gql_col("row", "xs"), "x", "i");
    let input = load
        .with_count(items.clone(), "n")
        .with_collect(items.clone(), gql_var("x"), "values")
        .with_collect(
            items.where_expr(gql_var("x").is_not_null()),
            gql_var("i"),
            "positions",
        );
    let query = gql_return!(input; n = gql_var("n"), xs = gql_var("values"), positions = gql_var("positions"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let result = runner.results().unwrap();
    assert_eq!(
        result
            .get_column("n")
            .unwrap()
            .u32()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [3, 0, 0]
    );
    let xs = result.get_column("xs").unwrap();
    assert_eq!(
        xs.list()
            .unwrap()
            .get_as_series(0)
            .unwrap()
            .i64()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [None, Some(7), Some(7)]
    );
    for i in [1, 2] {
        assert!(xs.list().unwrap().get_as_series(i).unwrap().is_empty());
        assert!(runner.provenance()[i].subqueries[1].witnesses.is_empty());
    }
    let positions = result
        .get_column("positions")
        .unwrap()
        .list()
        .unwrap()
        .get_as_series(0)
        .unwrap();
    assert_eq!(
        positions
            .u32()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [1, 2]
    );
    let row = &runner.provenance()[0];
    assert!(row.occurrences.is_empty());
    assert_eq!(
        row.subqueries[1].witnesses[0].occurrences[0]
            .value
            .null_count(),
        1
    );
    assert_eq!(row.subqueries[2].witnesses[0].occurrences[0].index, 1);
    assert_eq!(
        runner.trace_row(0).unwrap()["xs"].bindings[0]
            .reference
            .property,
        "xs"
    );
    let path = runner.base().unwrap().path();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&path.plan().to_bytes().unwrap())
        .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        result.fingerprint()
    );
}

#[test]
fn local_unwind_can_shadow_its_input_and_feed_a_nested_graph_predicate() {
    let outer =
        gql_with!(matching(node("a"),[]); terms = gql_split(lit("beta gamma beta"),lit(" ")));
    let exists = matching(node("a"), [outgoing("r", node("b"))])
        .where_expr(gql_col("b", "name").eq(gql_var("terms")));
    let inner = AstNode::OuterRow
        .unwind_indexed(gql_var("terms"), "terms", "i")
        .where_exists(exists);
    let query = gql_return!(outer.with_collect(inner,gql_var("i"),"hits");
        hits = gql_var("hits"), original = gql_var("terms"));
    let plain = read(query.clone(), graph().sources());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(plain.fingerprint(), runner.results().unwrap().fingerprint());
    for (i, expected) in [&[0u32, 2][..], &[1], &[]].into_iter().enumerate() {
        let hits = plain
            .get_column("hits")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            hits.u32().unwrap().no_null_iter().collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            plain
                .get_column("original")
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(i)
                .unwrap()
                .len(),
            3
        );
    }
    let beta = &runner.provenance()[0].subqueries[0].witnesses[1];
    assert_eq!(beta.occurrences[0].index, 2);
    assert_eq!(beta.subqueries[0].witnesses.len(), 2);
    assert_eq!(
        beta.subqueries[0].witnesses[1]
            .binding("r")
            .unwrap()
            .id
            .as_deref(),
        Some("ab2")
    );
}

#[test]
fn local_unwind_before_and_after_grouping_keeps_each_position_at_its_own_level() {
    use super::super::gql_ir::Reducer;
    let branch = matching(node("a"), [outgoing("r", node("b"))])
        .unwind(gql_split(gql_col("b", "name"), lit("")), "letter")
        .where_expr(gql_var("letter").eq(lit("a")))
        .with_aggregates([], [Reducer::Collect.of(gql_var("letter"), "letters")])
        .unwind_indexed(gql_var("letters"), "letter", "position");
    let input = matching(node("a"), []).with_collect(branch, gql_var("position"), "positions");
    let query = gql_return!(input; positions = gql_var("positions"));
    let plain = read(query.clone(), graph().sources());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(plain.fingerprint(), runner.results().unwrap().fingerprint());
    for (i, offsets) in [&[3u32, 3][..], &[1, 4], &[]].into_iter().enumerate() {
        let witnesses = &runner.provenance()[i].subqueries[0].witnesses;
        assert_eq!(witnesses.len(), offsets.len());
        for (j, witness) in witnesses.iter().enumerate() {
            assert_eq!(witness.occurrences[0].index, j as u32);
            assert_eq!(
                witness
                    .rows()
                    .map(|row| row.occurrences[0].index)
                    .collect::<Vec<_>>(),
                offsets
            );
        }
    }
}

#[test]
fn local_unwind_requires_an_enclosing_scope_and_valid_local_bindings() {
    let words = gql_split(lit("one two"), lit(" "));
    let invalid = gql_return!(AstNode::OuterRow.unwind(words.clone(),"x"); x = gql_var("x"));
    assert!(invalid.lower(&graph()).is_err());
    let input = matching(node("a"), []);
    for branch in [
        AstNode::OuterRow,
        AstNode::OuterRow.unwind(lit(1i64), "x"),
        AstNode::OuterRow.unwind_indexed(words.clone(), "x", "x"),
        AstNode::OuterRow.unwind(gql_var("missing"), "x"),
    ] {
        let query = gql_return!(input.clone().with_count(branch,"n"); n = gql_var("n"));
        assert!(query.lower(&graph()).is_err());
    }
    let input = input.with_count(AstNode::OuterRow.unwind(words, "x"), "n");
    let query = gql_return!(input; x = gql_var("x"));
    assert!(query.lower(&graph()).is_err());
}

#[test]
fn local_pages_rank_graph_matches_per_parent_and_replay_the_selected_links() {
    use super::super::gql_ir::OrderItem;
    let links = matching(node("a"), [outgoing("r", node("b"))]);
    let best = links
        .clone()
        .order_by([OrderItem::desc(gql_col("r", "weight"))])
        .limit(1);
    let input = matching(node("a"), [])
        .with_collect(best, gql_col("r", "id"), "best")
        .with_count(links.clone().limit(1), "first")
        .with_exists(links.skip(1), "more");
    let query = gql_return!(input; best = gql_var("best"), first = gql_var("first"), more = gql_var("more"));
    let plain = read(query.clone(), graph().sources());
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(plain.fingerprint(), runner.results().unwrap().fingerprint());
    let frame = plain.dataframe();
    assert_eq!(frame.height(), 3);
    for (i, expected) in [Some("ab2"), Some("bc"), None].into_iter().enumerate() {
        let list = frame
            .column("best")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(list.len(), usize::from(expected.is_some()));
        assert_eq!(list.str().unwrap().iter().next().flatten(), expected);
        assert_eq!(
            frame.column("first").unwrap().u32().unwrap().get(i),
            Some(u32::from(expected.is_some()))
        );
        assert_eq!(
            frame.column("more").unwrap().bool().unwrap().get(i),
            Some(i == 0)
        );
        let trace = &runner.provenance()[i].subqueries[0];
        assert_eq!(trace.witnesses.len(), list.len());
        assert_eq!(
            trace
                .witnesses
                .first()
                .and_then(|row| row.binding("r").unwrap().id.as_deref()),
            expected
        );
    }
    let path = runner.base().unwrap().path();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&path.plan().to_bytes().unwrap())
        .unwrap();
    assert_eq!(
        GDSDataFrame::new(plan.lazy().collect().unwrap()).fingerprint(),
        plain.fingerprint()
    );
}

#[test]
fn local_order_uses_outer_values_preserves_ties_and_respects_modifier_order() {
    use super::super::gql_ir::OrderItem;
    let outer = matching(node("a"), [])
        .where_expr(gql_col("a", "id").eq(lit("a")))
        .unwind(gql_split(lit("b a"), lit(" ")), "preferred");
    let words = AstNode::OuterRow.unwind_indexed(gql_split(lit("b a b"), lit(" ")), "word", "pos");
    let ranked = words
        .clone()
        .order_by([OrderItem::desc(gql_var("word").eq(gql_var("preferred")))]);
    let input = outer
        .with_collect(ranked.clone().skip(1).limit(1), gql_var("pos"), "next")
        .with_count(ranked.limit(1).skip(1), "empty")
        .with_count(words.clone().skip(99), "past")
        .with_exists(words.limit(0), "none");
    let query = gql_return!(input; next = gql_var("next"), empty = gql_var("empty"), past = gql_var("past"), none = gql_var("none"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let result = runner.results().unwrap().dataframe();
    assert_eq!(result.height(), 2);
    for (i, expected) in [2u32, 0].into_iter().enumerate() {
        let positions = result
            .column("next")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            positions
                .u32()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            [expected]
        );
        assert_eq!(
            runner.provenance()[i].subqueries[0].witnesses[0].occurrences[0].index,
            expected
        );
        for name in ["empty", "past"] {
            assert_eq!(result.column(name).unwrap().u32().unwrap().get(i), Some(0));
        }
        assert_eq!(
            result.column("none").unwrap().bool().unwrap().get(i),
            Some(false)
        );
    }
}

#[test]
fn local_group_ranking_keeps_all_contributors_of_the_selected_group() {
    use super::super::gql_ir::{OrderItem, Reducer};
    let outer = matching(node("a"), [])
        .limit(1)
        .unwind(gql_split(lit("sing fly sing|walk fly"), lit("|")), "text");
    let ranked = AstNode::OuterRow
        .unwind(gql_split(gql_var("text"), lit(" ")), "word")
        .with_aggregates(
            [ExpressionItem::new(gql_var("word"), "term")],
            [Reducer::Count.of(gql_var("word"), "n")],
        )
        .order_by([
            OrderItem::desc(gql_var("n")),
            OrderItem::asc(gql_var("term")),
        ])
        .limit(1);
    let query =
        gql_return!(outer.with_collect(ranked,gql_var("term"),"terms"); terms = gql_var("terms"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    for (i, (term, indices)) in [("sing", &[0u32, 2][..]), ("fly", &[1][..])]
        .into_iter()
        .enumerate()
    {
        let terms = runner
            .results()
            .unwrap()
            .get_column("terms")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            terms.str().unwrap().no_null_iter().collect::<Vec<_>>(),
            [term]
        );
        let witness = &runner.provenance()[i].subqueries[0].witnesses[0];
        assert_eq!(
            witness
                .rows()
                .map(|row| row.occurrences[0].index)
                .collect::<Vec<_>>(),
            indices
        );
    }
}

#[test]
fn rounding_by_row_preserves_both_inputs_nulls_and_plan_replay() {
    use crate::collections::dataframe::pl::DataFrame;
    let values = Series::new(
        "x".into(),
        [Some(-2.5), Some(-1.25), Some(1.0), Some(15.0), None],
    );
    let digits = Series::new(
        "p".into(),
        [Some(0.0), Some(1.0), None, Some(-1.0), Some(0.0)],
    );
    let table = DataFrame::new(values.len(), vec![values.into(), digits.into()]).unwrap();
    let mut bindings = Bindings::default();
    bindings.set("numbers", GDSDataFrame::new(table)).unwrap();
    let load = AstNode::LoadBinding {
        name: "numbers".into(),
        variable: "r".into(),
    };
    let query = gql_with!(load; digits = gql_col("r", "p"));
    let query = gql_return!(query;
        rounded = gql_round_to_expr(gql_col("r","x"), gql_var("digits")),
        constant = gql_round_to_expr(lit(-1.25f64), gql_var("digits")),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run_with_bindings(&mut bindings).unwrap();
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    let replay = GDSDataFrame::new(plan.lazy().collect().unwrap());
    assert_eq!(replay.fingerprint(), base.node().fingerprint());
    for (name, expected) in [
        ("rounded", [Some(-3.0), Some(-1.3), None, Some(20.0), None]),
        (
            "constant",
            [Some(-1.0), Some(-1.3), None, Some(-0.0), Some(-1.0)],
        ),
    ] {
        let column = replay.get_column(name).unwrap();
        let actual = column.f64().unwrap();
        for (index, want) in expected.into_iter().enumerate() {
            assert_eq!(
                actual.get(index).map(f64::to_bits),
                want.map(f64::to_bits),
                "{name} row {index}"
            );
        }
    }
    let trace = runner.trace_row(1).unwrap();
    let mut inputs = trace["rounded"]
        .bindings
        .iter()
        .map(|b| b.reference.property.as_str())
        .collect::<Vec<_>>();
    inputs.sort_unstable();
    assert_eq!(inputs, ["p", "x"]);
}

#[test]
fn rounding_precision_broadcasts_and_rebinds() {
    use crate::collections::dataframe::pl::NULL;
    let query = gql_return!(matching(node("n"), []);
        by_row = gql_round_to_expr(lit(-1.25f64), gql_col("n","score") - lit(3i64)),
        by_arg = gql_round_to_expr(gql_col("n","score") / lit(4.0f64), gql_arg("minimum")),
        absent = gql_round_to_expr(lit(1i64),lit(NULL)),
        missing_value = gql_round_to_expr(lit(NULL),lit(0.5f64)),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None);
    for (digits, expected) in [(0., [1., 1., 2.]), (1., [0.5, 1., 1.8])] {
        runner.set_args(Some(args(digits)));
        runner.run().unwrap();
        let result = runner.results().unwrap();
        let numbers = |name: &str| {
            result
                .get_column(name)
                .unwrap()
                .f64()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>()
        };
        assert_eq!(numbers("by_row"), [-0.0, -1.3, -1.25]);
        assert_eq!(numbers("by_arg"), expected);
        for name in ["absent", "missing_value"] {
            assert_eq!(result.get_column(name).unwrap().null_count(), 3);
        }
    }
}

#[test]
fn rounding_precision_rejects_invalid_numbers_types_and_aggregates() {
    for precision in [
        gql_col("n", "score") / lit(2.0f64),
        lit(f64::NAN),
        lit(f64::INFINITY),
        lit("1"),
        lit(true),
        gql_col("n", "score").sum(),
    ] {
        let query = gql_return!(matching(node("n"),[]);
            rounded = gql_round_to_expr(lit(1.25f64), precision),
        );
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn list_slice_resolves_bounds_per_row_and_replays_with_their_sources() {
    use crate::collections::dataset::base_frame::compute::BindingOperation;
    use crate::collections::dataset::dsl::functions::graph::{gql_load, gql_slice_expr};
    let source = gql_load("rows", "r");
    let query = gql_with!(source; i = gql_col("r","index"));
    let items = gql_col("r", "xs");
    let query = gql_return!(query;
        left = gql_slice_expr(items.clone(), Some(gql_var("i")), Some(lit(3i64))),
        right = gql_slice_expr(items.clone(), Some(lit(1i64)), Some(gql_var("i"))),
        suffix = gql_slice_expr(items.clone(), Some(gql_var("i")), None),
        prefix = gql_slice_expr(items, None, Some(gql_var("i"))),
    );
    let data = serde_json::json!([
        {"xs":[1,2,3,4],"index":1}, {"xs":[1,2,3,4],"index":2},
        {"xs":[1,2,3,4],"index":-2}, {"xs":[1,2,3,4],"index":0},
        {"xs":[1,2,3,4],"index":null}, {"xs":[1,2],"index":-10},
        {"xs":[],"index":3}, {"xs":null,"index":1}
    ]);
    let mut runner = Runner::program(
        [BindingOperation::json("rows", data)],
        Statement::new(query, graph().sources()),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    let out = GDSDataFrame::new(plan.lazy().collect().unwrap());
    assert_eq!(out.fingerprint(), base.node().fingerprint());
    let expected: [(&str, [&[i64]; 7]); 4] = [
        (
            "left",
            [&[2, 3], &[3], &[3], &[1, 2, 3], &[1, 2, 3], &[1, 2], &[]],
        ),
        ("right", [&[], &[2], &[2], &[2, 3, 4], &[2, 3, 4], &[], &[]]),
        (
            "suffix",
            [
                &[2, 3, 4],
                &[3, 4],
                &[3, 4],
                &[1, 2, 3, 4],
                &[1, 2, 3, 4],
                &[1, 2],
                &[],
            ],
        ),
        (
            "prefix",
            [
                &[1],
                &[1, 2],
                &[1, 2],
                &[1, 2, 3, 4],
                &[1, 2, 3, 4],
                &[],
                &[],
            ],
        ),
    ];
    for (name, rows) in expected {
        let column = out.get_column(name).unwrap();
        let lists = column.list().unwrap();
        for (i, expected) in rows.into_iter().enumerate() {
            let list = lists.get_as_series(i).unwrap();
            assert_eq!(
                list.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
                expected,
                "{name} row {i}"
            );
        }
        assert!(lists.get_as_series(7).is_none());
    }
    let trace = runner.trace_row(0).unwrap();
    let mut names = trace["left"]
        .bindings
        .iter()
        .map(|b| b.reference.property.as_str())
        .collect::<Vec<_>>();
    names.sort_unstable();
    assert_eq!(names, ["index", "xs"]);
}

#[test]
fn conditional_conversions_preserve_selected_errors_and_replay() {
    use super::super::compute::BindingOperation;
    use crate::collections::dataset::dsl::functions::graph::gql_load;
    use serde_json::json;

    let x = gql_col("r", "x");
    let parsed = gql_to_integer(gql_col("r", "s"));
    let choice = gql_case(x.clone().is_not_null(), x.clone()).otherwise(parsed.clone());
    let fallback = coalesce(&[x.clone(), parsed.clone()]);
    let rows = json!([{"x":7, "s":"bad"}, {"x":null, "s":"8"}]);
    let input = gql_load("rows", "r");
    let program = |query, data| {
        Runner::program(
            [BindingOperation::json("rows", data)],
            Statement::new(query, graph().sources()),
            None,
        )
    };
    let query = gql_return!(input.clone();
        choice = choice.clone(),
        fallback = fallback.clone(),
        nested = gql_case(x.clone().is_not_null(), x.clone())
            .when(parsed.clone().gt(lit(0i64)), parsed.clone()).end(),
        later = coalesce(&[x.clone(), parsed.clone(), gql_to_integer(lit("unused"))]),
    );
    let mut plain = program(query.clone(), rows.clone());
    plain.run().unwrap();
    let mut runner = program(query, rows).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    assert!(base.dataframe().equals(plain.results().unwrap()));
    for name in ["choice", "fallback", "nested", "later"] {
        let column = base.dataframe().get_column(name).unwrap();
        let values = column.i64().unwrap();
        assert_eq!(values.iter().collect::<Vec<_>>(), [Some(7), Some(8)]);
    }
    assert_eq!(
        runner.trace_row(0).unwrap()["nested"].case_path,
        [Some(true)]
    );
    assert_eq!(
        runner.trace_row(1).unwrap()["nested"].case_path,
        [Some(false), Some(true)]
    );
    let saved = base.path().plan().to_bytes().unwrap();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&saved).unwrap();
    assert!(plan.collect_frame().unwrap().equals(base.dataframe()));

    let later_condition = gql_case(x.is_not_null(), lit(1i64))
        .when(parsed.gt(lit(0i64)), lit(2i64))
        .end();
    for selected in [choice, fallback, later_condition] {
        let query = gql_return!(input.clone(); selected = selected);
        let mut runner = program(query, json!([{"x":null, "s":"bad"}, {"x":7, "s":"8"}]));
        let error = runner.run().unwrap_err().to_string();
        assert!(error.contains("bad"), "{error}");
    }
}

#[test]
fn conditional_conversions_keep_row_and_element_masks_separate() {
    use super::super::compute::BindingOperation;
    use crate::collections::dataset::dsl::functions::graph::gql_load;
    use serde_json::json;

    let rows = json!([
        {"flag":true,"xs":["7","skip"]},
        {"flag":null,"xs":["bad"]},
        {"flag":false,"xs":["bad"]}
    ]);
    let numbers = gql_map(gql_col("r", "xs"), |item| {
        gql_case(item.clone().eq(lit("skip")), lit(0i64)).otherwise(gql_to_integer(item))
    });
    let picked = gql_case(gql_col("r", "flag"), numbers).end();
    let input = gql_with!(gql_load("rows", "r"); picked = picked);
    let query = gql_return!(input; output = gql_var("picked"));
    let mut runner = Runner::program(
        [BindingOperation::json("rows", rows)],
        Statement::new(query, graph().sources()),
        None,
    )
    .with_provenance();
    runner.run().unwrap();
    let frame = runner.results().unwrap();
    let column = frame.get_column("output").unwrap();
    let lists = column.list().unwrap();
    let first = lists.get_as_series(0).unwrap();
    assert_eq!(
        first.i64().unwrap().iter().collect::<Vec<_>>(),
        [Some(7), Some(0)]
    );
    assert_eq!(lists.null_count(), 2);
    for (row, flag) in [Some(true), None, Some(false)].into_iter().enumerate() {
        assert_eq!(runner.trace_row(row).unwrap()["output"].case_path, [flag]);
    }
}

#[test]
fn entity_functions_preserve_parallel_ids_label_order_and_replay() {
    use super::super::gql_ir::{EntityField, OrderItem};
    use crate::collections::dataset::dsl::functions::graph::{
        gql_element_id, gql_id, gql_labels, gql_type,
    };
    let nodes = tbl_def!((id: ["1","2"]),(label:["Wrong","Wrong"])).unwrap();
    let mut nodes = nodes.dataframe().clone();
    nodes
        .with_column(
            Series::new(
                "_labels".into(),
                [
                    Series::new("".into(), ["Item", "Token"]),
                    Series::new("".into(), Vec::<&str>::new()),
                ],
            )
            .into(),
        )
        .unwrap();
    let links = tbl_def!((id: ["3","4"]), (source:["1","1"]), (target:["2","2"]),
        (kind:["Wrong","USES"]))
    .unwrap();
    let mut links = links.dataframe().clone();
    links
        .with_column(Series::new("_type".into(), [Some("USES"), None]).into())
        .unwrap();
    let graph = KnowledgeGraph::new(nodes.into(), links.into()).unwrap();
    let input = matching(node("a"), [outgoing("r", node("b"))])
        .where_expr(gql_in(lit("Token"), gql_labels("a")).and(gql_type("r").eq(lit("USES"))));
    let input = gql_with!(input; tags = gql_labels("a"), edge = gql_id("r"));
    let query = gql_return!(input;
        aid = gql_id("a"), ae = gql_element_id("a"), labs = gql_var("tags"),
        empty = gql_labels("b"), rid = gql_var("edge"), re = gql_element_id("r"),
        kind = gql_type("r"), raw = gql_col("r","kind"),
    )
    .order_by([OrderItem::asc(gql_var("rid"))]);
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    for (name, expected) in [
        ("aid", ["1", "1"]),
        ("ae", ["1", "1"]),
        ("rid", ["3", "4"]),
        ("re", ["3", "4"]),
        ("kind", ["USES", "USES"]),
        ("raw", ["Wrong", "USES"]),
    ] {
        let column = frame.get_column(name).unwrap();
        assert_eq!(
            column.str().unwrap().no_null_iter().collect::<Vec<_>>(),
            expected
        );
    }
    for i in 0..2 {
        let tags = frame
            .get_column("labs")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            tags.str().unwrap().no_null_iter().collect::<Vec<_>>(),
            ["Item", "Token"]
        );
        assert_eq!(
            frame
                .get_column("empty")
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(i)
                .unwrap()
                .len(),
            0
        );
        let trace = runner.trace_row(i).unwrap();
        let input = &trace["kind"].bindings[0];
        assert_eq!(input.reference.entity, Some(EntityField::Type));
        assert_eq!(input.binding.id.as_deref(), Some(["3", "4"][i]));
        assert_eq!(input.value.str().unwrap().get(0), Some("USES"));
        assert_eq!(
            trace["labs"].bindings[0].reference.entity,
            Some(EntityField::Labels)
        );
    }
    let bytes = base.path().plan().to_bytes().unwrap();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&bytes).unwrap();
    assert!(plan.collect_frame().unwrap().equals(frame));
}

#[test]
fn entity_functions_respect_scope_and_optional_misses() {
    use super::super::compute::BindingOperation;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_element_id, gql_id, gql_labels, gql_load, gql_type,
    };
    let input = matching(node("a"), [outgoing("r", node("b"))]);
    let optional = AstNode::OptionalLink {
        input: Box::new(input.clone()),
        source: "b".into(),
        target: "a".into(),
        variable: "missing".into(),
        kind: None,
    };
    let query = gql_return!(optional;
        id = gql_id("missing"), element = gql_element_id("missing"), kind = gql_type("missing"),
        label = gql_head(gql_labels("a")),
    );
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let frame = runner.results().unwrap();
    assert_eq!(frame.height(), 3);
    for name in ["id", "element", "kind"] {
        assert_eq!(frame.get_column(name).unwrap().null_count(), 3);
        assert_eq!(
            runner.trace_row(1).unwrap()[name].bindings[0]
                .value
                .null_count(),
            1
        );
    }
    assert_eq!(
        frame.get_column("label").unwrap().str().unwrap().get(0),
        Some("Item")
    );
    for invalid in [gql_type("a"), gql_labels("r"), gql_id("unknown")] {
        let query = gql_return!(input.clone(); bad = invalid);
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
    let query = gql_return!(gql_load("rows","x"); bad = gql_id("x"));
    let mut runner = Runner::program(
        [BindingOperation::json(
            "rows",
            serde_json::json!([{"id":"spoof"}]),
        )],
        Statement::new(query, graph().sources()),
        None,
    );
    assert!(runner.run().unwrap_err().to_string().contains("Record"));
}

#[test]
fn entity_functions_keep_outer_rows_and_separate_user_columns() {
    use crate::collections::dataset::dsl::functions::graph::{gql_id, gql_labels, gql_type};
    let nodes = tbl_def!((id: ["a", "b"]), (labels: ["user-a", "user-b"])).unwrap();
    let mut data = nodes.dataframe().clone();
    data.with_column(Series::new("_label".into(), [Some("Item"), None]).into())
        .unwrap();
    let links = tbl_def!((id: ["ab"]), (source:["a"]), (target:["b"])).unwrap();
    let graph = KnowledgeGraph::new(data.into(), links.clone()).unwrap();
    let local = AstNode::OuterRow.unwind(gql_labels("n"), "label");
    let nodes = matching(node("n"), []).with_collect(local, gql_var("label"), "tags");
    let query = gql_return!(nodes;
        tags = gql_head(gql_var("tags")), name = gql_id("n"), raw = gql_col("n","labels"),
    );
    let frame = read(query, graph.sources());
    for i in 0..2 {
        let a = frame.get_column("name").unwrap().str().unwrap().get(i) == Some("a");
        assert_eq!(
            frame.get_column("tags").unwrap().str().unwrap().get(i),
            Some(if a { "Item" } else { "user-b" })
        );
        assert_eq!(
            frame.get_column("raw").unwrap().str().unwrap().get(i),
            Some(if a { "user-a" } else { "user-b" })
        );
    }
    let bare = KnowledgeGraph::new(tbl_def!((id: ["a","b"])).unwrap(), links).unwrap();
    let query = gql_return!(matching(node("n"),[]); tags = gql_labels("n"));
    let labels = read(query, bare.sources()).get_column("tags").unwrap();
    assert_eq!(labels.len(), 2);
    assert!(labels
        .list()
        .unwrap()
        .amortized_iter()
        .all(|entry| entry.is_some_and(|items| items.as_ref().is_empty())));
    let input = matching(node("a"), [outgoing("r", node("b"))]);
    let query = gql_return!(input; kind = gql_type("r"));
    let kind = read(query, bare.sources()).get_column("kind").unwrap();
    assert_eq!(kind.null_count(), 1);
}

#[test]
fn entity_functions_properties_keep_typed_fields_and_their_owner() {
    use super::super::gql_ir::EntityField;
    use crate::collections::dataset::dsl::functions::graph::{gql_field, gql_properties};
    let nodes = tbl_def!((id:["1","2"]), (label:["Item","Item"]), (name:["alpha","beta"]), (score:i64 => [2,5])).unwrap();
    let mut data = nodes.dataframe().clone();
    data.with_column(Series::new("enabled".into(), [true, false]).into())
        .unwrap();
    let links =
        tbl_def!((id:["3"]), (source:["1"]), (target:["2"]), (kind:["USES"]), (weight:i64 => [7]))
            .unwrap();
    let graph = KnowledgeGraph::new(data.into(), links).unwrap();
    let input = matching(node("a"), [outgoing("r", node("b"))])
        .where_expr(gql_field(gql_properties("r"), "weight").eq(lit(7i64)));
    let input = gql_with!(input; fields = gql_properties("a"));
    let query = gql_return!(input;
        item = gql_var("fields"), edge = gql_properties("r"),
        name = gql_field(gql_var("fields"), "name"),
        score = gql_field(gql_var("fields"), "score"),
        enabled = gql_field(gql_var("fields"), "enabled"),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    assert_eq!(frame.height(), 1);
    assert_eq!(
        frame.get_column("name").unwrap().str().unwrap().get(0),
        Some("alpha")
    );
    assert_eq!(
        frame.get_column("score").unwrap().i64().unwrap().get(0),
        Some(2)
    );
    assert_eq!(
        frame.get_column("enabled").unwrap().bool().unwrap().get(0),
        Some(true)
    );
    let trace = runner.trace_row(0).unwrap();
    for (column, id, fields) in [
        ("item", "1", vec!["name", "score", "enabled"]),
        ("edge", "3", vec!["weight"]),
    ] {
        let value = frame.get_column(column).unwrap();
        assert_eq!(
            value
                .struct_()
                .unwrap()
                .struct_fields()
                .iter()
                .map(|f| f.name().as_str())
                .collect::<Vec<_>>(),
            fields
        );
        let input = &trace[column].bindings[0];
        assert_eq!(input.binding.id.as_deref(), Some(id));
        assert_eq!(input.reference.entity, Some(EntityField::Properties));
        assert!(input.value.equals_missing(&value));
    }
    let bytes = base.path().plan().to_bytes().unwrap();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&bytes).unwrap();
    assert!(plan.collect_frame().unwrap().equals(frame));
}

#[test]
fn entity_functions_properties_distinguish_empty_nullable_and_missing() {
    use crate::collections::dataframe::pl::DataType;
    use crate::collections::dataset::dsl::functions::graph::{gql_field, gql_properties};
    let nodes = tbl_def!((id:["a","b"]), (label:["Item","Item"])).unwrap();
    let links = tbl_def!((id:["ab"]), (source:["a"]), (target:["b"]), (kind:["USES"])).unwrap();
    let bare = KnowledgeGraph::new(nodes, links).unwrap();
    let input = matching(node("a"), [outgoing("r", node("b"))]);
    let optional = AstNode::OptionalLink {
        input: Box::new(input),
        source: "b".into(),
        target: "a".into(),
        variable: "missing".into(),
        kind: None,
    };
    let query = gql_return!(optional;
        item = gql_properties("a"), edge = gql_properties("r"), absent = gql_properties("missing"),
    );
    let frame = read(query, bare.sources());
    assert_eq!(frame.height(), 1);
    for (name, nulls) in [("item", 0), ("edge", 0), ("absent", 1)] {
        let value = frame.get_column(name).unwrap();
        assert_eq!(value.dtype(), &DataType::Struct(vec![]));
        assert_eq!(value.null_count(), nulls);
    }
    let query = gql_return!(matching(node("n"), []);
        item = gql_properties("n"), nickname = gql_field(gql_properties("n"),"nickname"),
    );
    let frame = read(query, graph().sources());
    assert_eq!(frame.get_column("item").unwrap().null_count(), 0);
    assert_eq!(frame.get_column("nickname").unwrap().null_count(), 1);
}

#[test]
fn entity_functions_trace_the_measure_and_the_observation() {
    use super::super::gql_ir::OrderItem;
    use crate::collections::dataset::dsl::functions::graph::{gql_field, gql_properties};
    let nodes = tbl_def!((id:["a","b","c"]), (threshold:i64 => [0,5,9])).unwrap();
    let links =
        tbl_def!((id:["ab","ac"]), (source:["a","a"]), (target:["b","c"]), (weight:i64 => [7,7]))
            .unwrap();
    let graph = KnowledgeGraph::new(nodes, links).unwrap();
    let input = matching(node("a"), [outgoing("r", node("b"))]);
    let input = gql_with!(input; edge = gql_properties("r"), item = gql_properties("b"));
    let weight = gql_field(gql_var("edge"), "weight");
    let threshold = gql_field(gql_var("item"), "threshold");
    let query = gql_return!(input; weight = weight.clone(), threshold = threshold.clone(),
        meets = weight.gt_eq(threshold),
    )
    .order_by([OrderItem::asc(gql_var("threshold"))]);
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let results = runner.results().unwrap();
    assert_eq!(results.height(), 2);
    let meets = results.get_column("meets").unwrap();
    for (i, node, link, limit, expected) in [(0, "b", "ab", 5, true), (1, "c", "ac", 9, false)] {
        assert_eq!(meets.bool().unwrap().get(i), Some(expected));
        let trace = runner.trace_row(i).unwrap();
        let inputs = &trace["meets"].bindings;
        assert_eq!(inputs.len(), 2);
        for (id, field, value) in [(link, "weight", 7), (node, "threshold", limit)] {
            let input = inputs
                .iter()
                .find(|b| b.binding.id.as_deref() == Some(id))
                .unwrap();
            let property = input.value.struct_().unwrap().field_by_name(field).unwrap();
            assert_eq!(property.i64().unwrap().get(0), Some(value));
        }
    }
}

#[test]
fn named_path_keeps_revisits_anonymous_links_direction_and_replay() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_length, gql_nodes, gql_relationships, incoming,
    };
    let nodes = tbl_def!((id:["1","2"]), (name:["alpha","beta"])).unwrap();
    let links = tbl_def!((id:["3","4"]), (source:["1","1"]), (target:["2","2"]),
        (kind:["USES","USES"]), (weight:i64 => [7,9]))
    .unwrap();
    let graph = KnowledgeGraph::new(nodes, links).unwrap();
    let mut back = incoming("back", node("a"));
    back.variable = None;
    let walk = matching(node("a"), [outgoing("first", node("b")), back])
        .named_path("p")
        .where_expr(gql_length("p").eq(lit(2i64)));
    let walk = gql_with!(walk; edges = gql_relationships("p"));
    let end = gql_last(gql_var("edges"));
    let query = gql_return!(walk;
        path = gql_var("p"), hops = gql_length("p"),
        names = gql_join(gql_map(gql_nodes("p"), |n| gql_field(n, "name")), lit("/")),
        ids = gql_join(gql_map(gql_var("edges"), |r| gql_field(r, "id")), lit("/")),
        start = gql_field(gql_field(end.clone(), "startNode"), "id"),
        finish = gql_field(gql_field(end.clone(), "endNode"), "id"),
        source = gql_field(end.clone(), "source"), target = gql_field(end.clone(), "target"),
        kind = gql_field(end.clone(), "type"), weight = gql_field(gql_field(end, "properties"), "weight"),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    assert_eq!(frame.height(), 2);
    for (i, (ids, weight)) in [("3/4", 9), ("4/3", 7)].into_iter().enumerate() {
        for (column, expected) in [
            ("names", "alpha/beta/alpha"),
            ("ids", ids),
            ("start", "2"),
            ("finish", "1"),
            ("source", "1"),
            ("target", "2"),
            ("kind", "USES"),
        ] {
            assert_eq!(
                frame.get_column(column).unwrap().str().unwrap().get(i),
                Some(expected),
                "{column}"
            );
        }
        assert_eq!(
            frame.get_column("hops").unwrap().i64().unwrap().get(i),
            Some(2)
        );
        assert_eq!(
            frame.get_column("weight").unwrap().i64().unwrap().get(i),
            Some(weight)
        );
        let trace = runner.trace_row(i).unwrap();
        for (position, id) in ids.split('/').enumerate() {
            let input = trace["ids"]
                .bindings
                .iter()
                .find(|b| b.reference.path_link == Some(position))
                .unwrap();
            assert_eq!(input.binding.id.as_deref(), Some(id));
            if position == 1 {
                assert!(input.binding.alias.is_none());
                assert_eq!(input.binding.path, ["2", "1"]);
            }
        }
    }
    let bytes = base.path().plan().to_bytes().unwrap();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&bytes).unwrap();
    assert!(plan.collect_frame().unwrap().equals(frame));
}

#[test]
fn named_path_single_node_has_a_typed_empty_link_list() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_length, gql_nodes, gql_relationships,
    };
    let walk = matching(node("n"), []).named_path("p");
    let query = gql_return!(walk; hops = gql_length("p"), ns = gql_size(gql_nodes("p")),
        rs = gql_relationships("p"), kind = gql_field(gql_head(gql_relationships("p")), "type"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None);
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let result = base.dataframe();
    let bytes = base.path().plan().to_bytes().unwrap();
    let plan = crate::collections::dataframe::GDSPlan::from_bytes(&bytes).unwrap();
    assert!(plan.collect_frame().unwrap().equals(result));
    assert_eq!(result.height(), 3);
    assert_eq!(result.get_column("kind").unwrap().null_count(), 3);
    for i in 0..3 {
        assert_eq!(
            result.get_column("hops").unwrap().i64().unwrap().get(i),
            Some(0)
        );
        assert_eq!(
            result.get_column("ns").unwrap().u32().unwrap().get(i),
            Some(1)
        );
        assert_eq!(
            result
                .get_column("rs")
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(i)
                .unwrap()
                .len(),
            0
        );
    }
}

#[test]
fn named_path_scopes_follow_pattern_and_clause_boundaries() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_length, gql_nodes, gql_relationships,
    };
    let first = matching(node("a"), [outgoing("r", node("b"))]);
    for invalid in [
        first.clone().named_path("r"),
        first.clone().named_path(""),
        first.clone().where_expr(lit(true)).named_path("p"),
        first
            .clone()
            .named_path("p")
            .then_match(node("a"), [])
            .named_path("p"),
    ] {
        let query = gql_return!(invalid; one = lit(1i64));
        assert!(Statement::new(query, graph().sources())
            .run(None, None)
            .is_err());
    }
    let first = first.named_path("p");
    let walk = first
        .clone()
        .and_pattern(node("b"), [outgoing("s", node("c"))])
        .named_path("q");
    let query = gql_return!(walk; x = gql_length("p"), y = gql_length("q"),
        first = gql_field(gql_head(gql_nodes("q")),"name"),
        edge = gql_field(gql_head(gql_relationships("q")),"id"));
    let frame = read(query, graph().sources());
    assert_eq!(frame.height(), 2);
    for name in ["x", "y"] {
        assert_eq!(
            frame.get_column(name).unwrap().i64().unwrap().get(0),
            Some(1)
        );
    }
    assert_eq!(
        frame.get_column("first").unwrap().str().unwrap().get(0),
        Some("beta")
    );
    assert_eq!(
        frame.get_column("edge").unwrap().str().unwrap().get(0),
        Some("bc")
    );
    let repeated = first
        .clone()
        .and_pattern(node("a"), [outgoing("r", node("b"))]);
    let query = gql_return!(repeated; x = gql_length("p"));
    assert!(Statement::new(query, graph().sources())
        .run(None, None)
        .is_err());
    let second = first
        .then_match(node("a"), [outgoing("r", node("b"))])
        .named_path("q");
    let query = gql_return!(second; x = gql_relationships("q"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().height(), 3);
    let trace = runner.trace_row(0).unwrap();
    assert!(trace["x"]
        .bindings
        .iter()
        .any(|b| b.reference.path_link == Some(1)));
}

#[test]
fn named_path_survives_correlated_patterns_and_unwind() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_nodes, gql_relationships,
    };
    let outer = matching(node("a").with_identity(lit("a")), []);
    let outer = gql_with!(outer; min = lit(3_i64));
    let inner = matching(node("a"), [outgoing("r", node("b"))])
        .named_path("p")
        .and_pattern(node("b"), [outgoing("s", node("c"))])
        .named_path("q")
        .where_expr(gql_field(gql_head(gql_relationships("p")), "weight").gt_eq(gql_var("min")));
    let input = outer.with_collect(inner, gql_field(gql_last(gql_nodes("q")), "name"), "hits");
    let query = gql_return!(input; hits = gql_join(gql_var("hits"),lit("/")));
    let frame = read(query, graph().sources());
    assert_eq!(
        frame.get_column("hits").unwrap().str().unwrap().get(0),
        Some("gamma")
    );

    let walk = matching(node("a"), [outgoing("r", node("b"))]).named_path("p");
    let local = AstNode::OuterRow.unwind(gql_nodes("p"), "step");
    let input = walk.with_collect(local, gql_field(gql_var("step"), "id"), "visits");
    let query = gql_return!(input; ids = gql_join(gql_var("visits"),lit("/")));
    let frame = read(query, graph().sources());
    assert_eq!(
        frame
            .get_column("ids")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["a/b", "a/b", "b/c"]
    );
}

#[test]
fn named_path_range_matches_the_live_cursor_and_replays_every_prefix() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_length, gql_nodes, gql_relationships, matching_range,
    };
    use crate::collections::dataset::{
        base_frame::data_resolver::DataResolver,
        link::{component::Link, hops::Hops},
        node::component::Node,
        path::{component::Path, match_operation::MatchBinding, pattern::Pattern},
    };
    let graph = graph();
    let sources = graph.sources();
    let mut a = Node::new(graph.nodes().clone());
    a.set_identity(Some(lit("a")));
    let mut edge = Link::new(graph.links().lazy());
    edge.set_type("USES");
    edge.set_hops(Hops { min: 0, max: 2 });
    let mut pattern = Pattern::new();
    pattern.set_identifier(Some("p".into()));
    pattern.add_element(a).unwrap();
    pattern.add_element(edge).unwrap();
    pattern
        .add_element(Node::new(graph.nodes().clone()))
        .unwrap();
    let mut path = Path::from_graph(sources.clone());
    path.add_pattern(pattern);
    let mut resolver = DataResolver::new(&sources);
    let mut observed = Vec::new();
    for row in path.matches_with_resolver(&mut resolver, None).unwrap() {
        let row = row.unwrap();
        let MatchBinding::Path(walk) = &row["p"] else {
            panic!("missing path")
        };
        let names = walk
            .nodes()
            .map(|n| n.property("name").unwrap().get_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        let weights = walk
            .relationships()
            .map(|r| {
                r.record
                    .property("weight")
                    .unwrap()
                    .extract::<i64>()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        observed.push((walk.length(), names.join("/"), weights));
    }
    assert_eq!(
        observed,
        [
            (0, "alpha".into(), vec![]),
            (1, "alpha/beta".into(), vec![2]),
            (2, "alpha/beta/gamma".into(), vec![2, 4]),
            (1, "alpha/beta".into(), vec![3]),
            (2, "alpha/beta/gamma".into(), vec![3, 4]),
        ]
    );

    let walk = matching_range(
        "p",
        node("a").with_identity(lit("a")),
        outgoing("r", node("b")).with_type("USES"),
        0..=2,
    );
    let query = gql_return!(walk;
        hops = gql_length("p"),
        names = gql_join(gql_map(gql_nodes("p"), |n| gql_field(n,"name")),lit("/")),
        weights = gql_map(gql_relationships("p"), |r| gql_field(r,"weight")),
        ids = gql_join(gql_map(gql_var("r"), |r| gql_field(r,"id")),lit("/")),
        endpoint = gql_col("b","name"),
    );
    let mut runner = Runner::new(Statement::new(query, sources), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    assert_eq!(frame.height(), observed.len());
    for (i, (hops, names, weights)) in observed.into_iter().enumerate() {
        assert_eq!(
            frame.get_column("hops").unwrap().i64().unwrap().get(i),
            Some(hops as i64)
        );
        assert_eq!(
            frame.get_column("names").unwrap().str().unwrap().get(i),
            Some(names.as_str())
        );
        assert_eq!(
            frame.get_column("endpoint").unwrap().str().unwrap().get(i),
            names.split('/').next_back()
        );
        let actual = frame
            .get_column("weights")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            actual.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
            weights
        );
        let ids = ["", "ab1", "ab1/bc", "ab2", "ab2/bc"][i];
        assert_eq!(
            frame.get_column("ids").unwrap().str().unwrap().get(i),
            Some(ids)
        );
        let trace = runner.trace_row(i).unwrap();
        let witnesses = trace["weights"]
            .bindings
            .iter()
            .filter(|b| b.reference.path_link.is_some())
            .map(|b| b.binding.id.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(witnesses.len(), hops);
        assert_eq!(witnesses.join("/"), ids);
        let row = &runner.provenance()[i];
        assert_eq!(row.links.len(), hops);
        if hops == 2 {
            assert_eq!(row.nodes[1].id.as_deref(), Some("b"));
        }
    }
    let bytes = base.path().plan().to_bytes().unwrap();
    let replay = crate::collections::dataframe::GDSPlan::from_bytes(&bytes).unwrap();
    assert!(replay.collect_frame().unwrap().equals(frame));
}

#[test]
fn named_path_range_constrains_endpoints_without_filtering_intermediate_nodes() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_length, incoming, matching_range,
    };
    let walk = matching_range(
        "p",
        node("a"),
        outgoing("r", node("b").with_property("name", lit("gamma"))),
        0..=2,
    );
    let query = gql_return!(walk; start = gql_col("a","id"), hops = gql_length("p"));
    let frame = read(query, graph().sources());
    assert_eq!(
        frame
            .get_column("start")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["a", "a", "b", "c"]
    );
    assert_eq!(
        frame
            .get_column("hops")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [2, 2, 1, 0]
    );
    let walk = matching_range(
        "p",
        node("c").with_identity(lit("c")),
        incoming("r", node("a")),
        1..=2,
    );
    let query = gql_return!(walk; end = gql_col("a","id"), hops = gql_length("p"));
    let frame = read(query, graph().sources());
    assert_eq!(
        frame
            .get_column("end")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["b", "a", "a"]
    );
    assert_eq!(
        frame
            .get_column("hops")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [1, 2, 2]
    );
}

#[test]
fn named_path_range_zero_bounds_cycles_and_invalid_inputs() {
    use crate::collections::dataset::dsl::functions::graph::{gql_length, matching_range};
    let nodes = tbl_def!((id:["a","b"])).unwrap();
    let links = tbl_def!((id:["ab","ba"]),(source:["a","b"]),(target:["b","a"])).unwrap();
    let graph = KnowledgeGraph::new(nodes, links).unwrap();
    let walk = |hops| {
        matching_range(
            "p",
            node("x").with_identity(lit("a")),
            outgoing("r", node("x")),
            hops,
        )
    };
    let query = gql_return!(walk(0..=0); len = gql_length("p"));
    assert_eq!(
        read(query, graph.sources())
            .get_column("len")
            .unwrap()
            .i64()
            .unwrap()
            .get(0),
        Some(0)
    );
    let query = gql_return!(walk(0..=4); len = gql_length("p"));
    assert_eq!(
        read(query, graph.sources())
            .get_column("len")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [0, 2]
    );
    for bad in [
        walk(std::ops::RangeInclusive::new(2, 1)),
        matching_range("r", node("x"), outgoing("r", node("y")), 0..=1),
        matching_range("p", node("x"), outgoing("x", node("y")), 0..=1),
    ] {
        let query = gql_return!(bad; one = lit(1i64));
        assert!(Statement::new(query, graph.sources())
            .run(None, None)
            .is_err());
    }
}

#[test]
fn named_path_range_keeps_later_match_slots_and_clause_uniqueness() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_length, gql_relationships, matching_range,
    };
    let walk = matching_range(
        "p",
        node("a").with_identity(lit("a")),
        outgoing("r", node("b")),
        0..=2,
    );
    let same = walk
        .clone()
        .and_pattern(node("a"), [outgoing("s", node("c"))]);
    let next = walk.then_match(node("a"), [outgoing("s", node("c"))]);
    for (pattern, expected) in [(same, 6), (next, 10)] {
        let query = gql_return!(pattern.named_path("q"); len = gql_length("p"), edges = gql_relationships("q"));
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().height(), expected);
        for i in 0..expected {
            let trace = runner.trace_row(i).unwrap();
            let edge = trace["edges"]
                .bindings
                .iter()
                .find(|b| b.reference.path_link == Some(2))
                .unwrap();
            assert_eq!(edge.binding.alias.as_deref(), Some("s"));
            assert_eq!(
                runner.provenance()[i].links.last().unwrap().id,
                edge.binding.id
            );
        }
    }
}

#[test]
fn named_path_range_preserves_node_namespace_when_testing_zero_hops() {
    use crate::collections::dataset::base_frame::graph_source::NodeSource;
    use crate::collections::dataset::dsl::functions::graph::{gql_length, matching_range};
    let mut nodes = tbl_def!((id:["a","a","b"]),(name:["first","second","third"]))
        .unwrap()
        .dataframe()
        .clone();
    nodes
        .with_column(Series::new("_graph".into(), [Some("one"), Some("two"), None]).into())
        .unwrap();
    let mut graph = KnowledgeGraph::empty().unwrap().sources();
    graph.nodes = NodeSource::from_lazy(GDSDataFrame::new(nodes).lazy()).unwrap();
    let input = matching_range(
        "p",
        node("s"),
        outgoing("r", node("t").with_property("name", lit("third"))),
        0..=1,
    );
    let query = gql_return!(input; who = gql_col("s","name"), len = gql_length("p"));
    let frame = read(query, graph.clone());
    assert_eq!(frame.height(), 1);
    assert_eq!(
        frame.get_column("who").unwrap().str().unwrap().get(0),
        Some("third")
    );
    let input = matching_range(
        "p",
        node("s"),
        outgoing("r", node("t").with_identity(lit("a"))),
        0..=0,
    );
    let query = gql_return!(input; who = gql_col("s","name"));
    assert_eq!(read(query, graph).height(), 2);
}

#[test]
fn named_path_range_correlated_collect_preserves_short_walk_evidence() {
    use crate::collections::dataset::dsl::functions::graph::{gql_length, matching_range};
    let start = matching(node("a").with_identity(lit("a")), []);
    let inner = matching_range("p", node("a"), outgoing("r", node("b")), 0..=2);
    let query =
        gql_return!(start.with_collect(inner,gql_length("p"),"hits"); lengths = gql_var("hits"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let values = runner
        .results()
        .unwrap()
        .get_column("lengths")
        .unwrap()
        .list()
        .unwrap()
        .get_as_series(0)
        .unwrap();
    assert_eq!(
        values.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
        [0, 1, 2, 1, 2]
    );
    let rows = &runner.provenance()[0].subqueries[0].witnesses;
    assert_eq!(
        rows.iter().map(|row| row.links.len()).collect::<Vec<_>>(),
        [0, 1, 2, 1, 2]
    );
}

fn mixed_path_graph() -> KnowledgeGraph {
    let nodes = tbl_def!((id:["a","b","c","d","e"]), (name:["alpha","beta","gamma","delta","end"]))
        .unwrap();
    let edges = tbl_def!(
        (id:["f","u","v","w","x","y","z"]),
        (source:["a","b","b","c","b","c","d"]),
        (target:["b","c","c","d","e","e","e"]),
        (kind:["ENTERS","USES","USES","USES","EXITS","EXITS","EXITS"]),
        (weight:i64 => [1,2,3,4,5,6,7]),
    )
    .unwrap();
    KnowledgeGraph::new(nodes, edges).unwrap()
}

#[test]
fn mixed_path_range_matches_flowquery_and_preserves_the_fixed_links_on_replay() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_id, gql_length, gql_nodes, gql_relationships, matching_range_between,
    };
    let graph = mixed_path_graph();
    let walk = matching_range_between(
        "p",
        node("a"),
        [outgoing("f", node("b")).with_type("ENTERS")],
        outgoing("r", node("x")).with_type("USES"),
        0..=2,
        [outgoing("s", node("e")).with_type("EXITS")],
    );
    let query = gql_return!(walk;
        hops = gql_length("p"),
        names = gql_join(gql_map(gql_nodes("p"), |n| gql_field(n,"name")),lit("/")),
        weights = gql_map(gql_relationships("p"), |r| gql_field(r,"weight")),
        segment = gql_map(gql_var("r"), |r| gql_field(r,"weight")),
        fixed = gql_id("f"), last = gql_id("s"), junction = gql_id("x"),
        exit_weight = gql_col("s","weight"), end = gql_col("e","name"),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let result = base.dataframe();
    assert_eq!(result.height(), 5);
    let expected = [
        ("alpha/beta/end", "b", "x", vec![1, 5]),
        ("alpha/beta/gamma/end", "c", "y", vec![1, 2, 6]),
        ("alpha/beta/gamma/delta/end", "d", "z", vec![1, 2, 4, 7]),
        ("alpha/beta/gamma/end", "c", "y", vec![1, 3, 6]),
        ("alpha/beta/gamma/delta/end", "d", "z", vec![1, 3, 4, 7]),
    ];
    for (i, (names, junction, last, weights)) in expected.into_iter().enumerate() {
        let hops = weights.len();
        for (column, value) in [
            ("names", names),
            ("junction", junction),
            ("fixed", "f"),
            ("last", last),
            ("end", "end"),
        ] {
            assert_eq!(
                result.get_column(column).unwrap().str().unwrap().get(i),
                Some(value),
                "{column} at {i}"
            );
        }
        assert_eq!(
            result.get_column("hops").unwrap().i64().unwrap().get(i),
            Some(hops as i64)
        );
        assert_eq!(
            result
                .get_column("exit_weight")
                .unwrap()
                .i64()
                .unwrap()
                .get(i),
            weights.last().copied()
        );
        for (name, expected) in [
            ("weights", weights.as_slice()),
            ("segment", &weights[1..hops - 1]),
        ] {
            let list = result
                .get_column(name)
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(i)
                .unwrap();
            assert_eq!(
                list.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
                expected
            );
        }
        let row = &runner.provenance()[i];
        assert_eq!(row.links.len(), hops);
        assert_eq!(row.links.last().unwrap().id.as_deref(), Some(last));
        let trace = runner.trace_row(i).unwrap();
        let mut positions = trace["weights"]
            .bindings
            .iter()
            .filter_map(|b| {
                b.reference
                    .path_link
                    .map(|slot| (slot, b.binding.id.as_deref().unwrap()))
            })
            .collect::<Vec<_>>();
        positions.sort();
        assert_eq!(positions.len(), hops);
        assert_eq!(positions.last(), Some(&(3, last)));
        let segment = trace["segment"]
            .bindings
            .iter()
            .filter_map(|b| b.reference.path_link)
            .collect::<Vec<_>>();
        assert_eq!(segment, (1..hops - 1).collect::<Vec<_>>());
    }
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert!(plan.collect_frame().unwrap().equals(result));
}

#[test]
fn mixed_path_range_applies_zero_hop_constraints_and_prevents_link_reuse() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, gql_length, incoming, matching_range_between,
    };
    let start = || node("a").with_identity(lit("a"));
    // A return over the entering Link would reuse it. The other
    // parallel Link is a valid return, including on the zero-hop branch.
    let query = matching_range_between(
        "p",
        start(),
        [outgoing("f", node("b"))],
        incoming("r", node("x")),
        0..=1,
        [incoming("s", node("a"))],
    );
    let result = read(
        gql_return!(query; len = gql_length("p"), first = gql_id("f"), last = gql_id("s")),
        graph().sources(),
    );
    assert_eq!(result.height(), 2);
    for i in 0..2 {
        assert_eq!(
            result.get_column("len").unwrap().i64().unwrap().get(i),
            Some(2)
        );
        assert_ne!(
            result.get_column("first").unwrap().str().unwrap().get(i),
            result.get_column("last").unwrap().str().unwrap().get(i)
        );
    }
    let return_walk = matching_range_between(
        "p",
        start(),
        [outgoing("f", node("b"))],
        incoming("r", node("a")),
        0..=1,
        [],
    );
    let result = read(
        gql_return!(return_walk; len = gql_length("p")),
        graph().sources(),
    );
    assert_eq!(
        result
            .get_column("len")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [2, 2]
    );

    let walk = matching_range_between(
        "p",
        start(),
        [outgoing("f", node("b"))],
        outgoing("r", node("x").with_identity(lit("b"))),
        0..=2,
        [outgoing("s", node("c"))],
    );
    let result = read(
        gql_return!(walk.clone(); last = gql_id("s")),
        graph().sources(),
    );
    assert_eq!(
        result
            .get_column("last")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["bc", "bc"]
    );
    let conflict = walk.and_pattern(node("b"), [outgoing("s", node("c"))]);
    assert!(
        Statement::new(gql_return!(conflict; last = gql_id("s")), graph().sources())
            .run(None, None)
            .is_err()
    );
}

#[test]
fn mixed_path_range_orders_parallel_suffixes_before_continuations() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_relationships, matching_range_between,
    };
    let walk = matching_range_between(
        "p",
        node("a").with_identity(lit("a")),
        [],
        outgoing("r", node("b")),
        0..=1,
        [outgoing("s", node("c"))],
    );
    let query = gql_return!(walk;
        ids = gql_join(gql_map(gql_relationships("p"), |r| gql_field(r, "id")),lit("/"))
    );
    let result = read(query, graph().sources());
    assert_eq!(
        result
            .get_column("ids")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["ab1", "ab2", "ab1/bc", "ab2/bc"]
    );
}

#[test]
fn multiple_path_ranges_preserve_every_split_and_trace_disjoint_gaps_on_replay() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_id, gql_length, gql_nodes, gql_relationships, matching_ranges,
    };
    let walk = matching_ranges(
        "p",
        node("b").with_identity(lit("b")),
        [
            outgoing("r", node("x")).with_type("USES").hops(0..=2),
            outgoing("s", node("y")).with_type("USES").hops(0..=2),
            outgoing("t", node("e")).with_type("EXITS").fixed(),
        ],
    );
    let ids = |list| gql_join(gql_map(list, |item| gql_field(item, "id")), lit(""));
    let query = gql_return!(walk;
        path = ids(gql_relationships("p")), visits = ids(gql_nodes("p")),
        first = ids(gql_var("r")), second = ids(gql_var("s")),
        middle = gql_id("x"), last = gql_id("t"), hops = gql_length("p")
    );
    let mut runner =
        Runner::new(Statement::new(query, mixed_path_graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let result = base.dataframe();
    // Each two-Link walk admits three distinct bindings of the junction.
    let expected = [
        ("", "", "x", "be", "b"),
        ("", "u", "y", "bce", "b"),
        ("", "uw", "z", "bcde", "b"),
        ("", "v", "y", "bce", "b"),
        ("", "vw", "z", "bcde", "b"),
        ("u", "", "y", "bce", "c"),
        ("u", "w", "z", "bcde", "c"),
        ("uw", "", "z", "bcde", "d"),
        ("v", "", "y", "bce", "c"),
        ("v", "w", "z", "bcde", "c"),
        ("vw", "", "z", "bcde", "d"),
    ];
    assert_eq!(result.height(), expected.len());
    for (i, (first, second, last, visits, middle)) in expected.into_iter().enumerate() {
        let path = format!("{first}{second}{last}");
        for (key, value) in [
            ("path", path.as_str()),
            ("visits", visits),
            ("first", first),
            ("second", second),
            ("last", last),
            ("middle", middle),
        ] {
            assert_eq!(
                result.get_column(key).unwrap().str().unwrap().get(i),
                Some(value),
                "{key} at {i}"
            );
        }
        assert_eq!(
            result.get_column("hops").unwrap().i64().unwrap().get(i),
            Some(path.len() as i64)
        );
        let trace = runner.trace_row(i).unwrap();
        for (key, expected) in [
            ("first", first),
            ("second", second),
            ("path", path.as_str()),
        ] {
            let mut observed = trace[key]
                .bindings
                .iter()
                .filter_map(|b| {
                    b.reference
                        .path_link
                        .map(|pos| (pos, b.binding.id.as_deref().unwrap()))
                })
                .collect::<Vec<_>>();
            observed.sort();
            assert_eq!(
                observed.iter().map(|(_, id)| *id).collect::<String>(),
                expected,
                "{key} evidence at {i}"
            );
            if key == "path" {
                assert_eq!(observed.last(), Some(&(4, last)));
            }
        }
    }
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert!(plan.collect_frame().unwrap().equals(result));
}

#[test]
fn multiple_path_ranges_agree_with_flowquery_for_positive_bounds() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_relationships, matching_ranges,
    };
    let walk = matching_ranges(
        "p",
        node("b").with_identity(lit("b")),
        [
            outgoing("r", node("x")).with_type("USES").hops(1..=2),
            outgoing("s", node("y")).with_type("EXITS").hops(1..=2),
        ],
    );
    let query = gql_return!(walk;
        weights = gql_map(gql_relationships("p"), |r| gql_field(r,"weight"))
    );
    let result = read(query, mixed_path_graph().sources());
    assert_eq!(result.height(), 4);
    for (i, expected) in [vec![2, 6], vec![2, 4, 7], vec![3, 6], vec![3, 4, 7]]
        .into_iter()
        .enumerate()
    {
        let row = result
            .get_column("weights")
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap();
        assert_eq!(
            row.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn multiple_path_ranges_share_link_uniqueness_and_reset_it_at_the_next_match() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_length, gql_relationships, incoming, matching_ranges,
    };
    let walk = matching_ranges(
        "p",
        node("a").with_identity(lit("a")),
        [
            outgoing("out", node("b")).hops(0..=1),
            incoming("back", node("a")).hops(0..=1),
        ],
    );
    // Both segments can stay at a. A nonempty return must use the other
    // parallel Link. Only a new MATCH can then use either Link again.
    let same = walk
        .clone()
        .and_pattern(node("a"), [outgoing("s", node("c"))]);
    let next = walk.then_match(node("a"), [outgoing("s", node("c"))]);
    for (pattern, expected) in [(same, vec![0, 0]), (next, vec![0, 0, 2, 2, 2, 2])] {
        let query = gql_return!(pattern.named_path("q"); len = gql_length("p"), edges = gql_relationships("q"));
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run().unwrap();
        let frame = runner.results().unwrap();
        assert_eq!(
            frame
                .get_column("len")
                .unwrap()
                .i64()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            expected
        );
        for i in 0..frame.height() {
            let row = &runner.provenance()[i];
            if row.links.len() == 3 {
                assert_ne!(row.links[0].id, row.links[1].id);
            }
            let trace = runner.trace_row(i).unwrap();
            let last = trace["edges"]
                .bindings
                .iter()
                .find(|b| b.reference.path_link == Some(2))
                .unwrap();
            assert_eq!(last.binding.id, row.links.last().unwrap().id);
        }
    }
}

#[test]
fn multiple_path_ranges_correlate_across_a_fixed_link_and_reject_bad_bindings() {
    use crate::collections::dataset::dsl::functions::graph::{gql_length, matching_ranges};
    let inner = matching_ranges(
        "p",
        node("a"),
        [
            outgoing("left", node("x")).hops(0..=1),
            outgoing("middle", node("y")).fixed(),
            outgoing("right", node("z").with_identity(lit("c"))).hops(0..=1),
        ],
    );
    let outer = matching(node("a").with_identity(lit("a")), []);
    let query =
        gql_return!(outer.with_collect(inner, gql_length("p"), "hits"); lengths = gql_var("hits"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let rows = &runner.provenance()[0].subqueries[0].witnesses;
    let middle: Vec<_> = rows
        .iter()
        .map(|row| row.binding("middle").unwrap().id.as_deref().unwrap())
        .collect();
    assert_eq!(middle, ["ab1", "ab2", "bc", "bc"]);
    let lengths = runner
        .results()
        .unwrap()
        .get_column("lengths")
        .unwrap()
        .list()
        .unwrap()
        .get_as_series(0)
        .unwrap();
    assert_eq!(
        lengths.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
        [2; 4]
    );

    for last in [
        outgoing("left", node("z")).hops(1..=1),
        outgoing("p", node("z")).fixed(),
        outgoing("bad", node("left")).hops(0..=0),
        outgoing("bad", node("z")).hops(std::ops::RangeInclusive::new(2, 1)),
    ] {
        let invalid = matching_ranges(
            "p",
            node("a"),
            [outgoing("left", node("b")).hops(0..=0), last],
        );
        assert!(Statement::new(
            gql_return!(invalid; len = gql_length("p")),
            graph().sources()
        )
        .run(None, None)
        .is_err());
    }
}

#[test]
fn multiple_path_ranges_distinguish_zero_and_exactly_one_from_fixed_links() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_length, gql_nodes, matching_ranges,
    };
    let walk = matching_ranges(
        "p",
        node("a").with_identity(lit("a")),
        [
            outgoing("r", node("x")).hops(0..=0),
            outgoing("s", node("y")).hops(1..=1),
            outgoing("t", node("z").with_identity(lit("b"))).hops(0..=0),
        ],
    );
    let query = gql_return!(walk;
        len = gql_length("p"), visits = gql_size(gql_nodes("p")),
        first = gql_size(gql_var("r")), middle = gql_size(gql_var("s")), last = gql_size(gql_var("t"))
    );
    let result = read(query, graph().sources());
    assert_eq!(result.height(), 2);
    for (name, n) in [
        ("len", 1),
        ("visits", 2),
        ("first", 0),
        ("middle", 1),
        ("last", 0),
    ] {
        let column = result
            .get_column(name)
            .unwrap()
            .cast(&crate::collections::dataframe::pl::DataType::Int64)
            .unwrap();
        assert_eq!(
            column.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
            [n; 2],
            "{name}"
        );
    }
}

#[test]
fn optional_path_distinguishes_missing_and_zero_hops_on_replay() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, gql_length, gql_nodes, gql_relationships,
    };
    // MATCH (a) OPTIONAL MATCH p=(a)-[r:USES*0..2]->(b) WHERE b.name = 'gamma'
    let walk = matching(node("a"), [])
        .optional_path(
            "p",
            node("a"),
            [outgoing("r", node("b")).with_type("USES").hops(0..=2)],
        )
        .where_expr(gql_col("b", "name").eq(lit("gamma")));
    let query = gql_return!(walk;
        src = gql_id("a"), dst = gql_id("b"), path = gql_var("p"),
        hops = gql_length("p"), visits = gql_nodes("p"), edges = gql_relationships("p"),
        segment = gql_var("r")
    );
    let mut runner =
        Runner::new(Statement::new(query, mixed_path_graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let result = base.dataframe();
    let expected = [
        ("a", None),
        ("b", Some("u")),
        ("b", Some("v")),
        ("c", Some("")),
        ("d", None),
        ("e", None),
    ];
    assert_eq!(result.height(), expected.len());
    for (i, (src, edge)) in expected.into_iter().enumerate() {
        let hops = edge.map(str::len);
        assert_eq!(
            result.get_column("src").unwrap().str().unwrap().get(i),
            Some(src)
        );
        assert_eq!(
            result.get_column("dst").unwrap().str().unwrap().get(i),
            edge.map(|_| "c")
        );
        assert_eq!(
            result.get_column("path").unwrap().is_null().get(i),
            Some(edge.is_none())
        );
        assert_eq!(
            result.get_column("hops").unwrap().i64().unwrap().get(i),
            hops.map(|n| n as i64)
        );
        for (key, len) in [
            ("visits", hops.map(|n| n + 1)),
            ("edges", hops),
            ("segment", hops),
        ] {
            let list = result
                .get_column(key)
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(i);
            assert_eq!(list.map(|s| s.len()), len, "{key} at {i}");
        }
        let row = &runner.provenance()[i];
        assert_eq!(row.binding("a").unwrap().id.as_deref(), Some(src));
        assert_eq!(row.links.len(), hops.unwrap_or_default());
        if let Some(id) = edge.filter(|id| !id.is_empty()) {
            assert_eq!(row.links[0].id.as_deref(), Some(id));
        }
        let trace = runner.trace_row(i).unwrap();
        assert_eq!(
            trace["path"]
                .bindings
                .iter()
                .filter(|b| b.reference.path_link.is_some())
                .count(),
            row.links.len()
        );
    }
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert!(plan.collect_frame().unwrap().equals(result));
}

#[test]
fn optional_path_where_rejects_the_whole_chain_once_per_input() {
    use crate::collections::dataset::dsl::functions::graph::{gql_id, gql_length};
    let walk = matching(node("a"), [])
        .optional_path(
            "p",
            node("a"),
            [
                outgoing("r", node("b")).with_type("USES").fixed(),
                outgoing("t", node("e")).with_type("EXITS").fixed(),
            ],
        )
        .where_expr(gql_col("r", "weight").gt(lit(2i64)));
    let query = gql_return!(walk;
        src = gql_id("a"), first = gql_id("r"), last = gql_id("t"), mid = gql_id("b"), end = gql_id("e"), hops = gql_length("p")
    );
    let mut runner =
        Runner::new(Statement::new(query, mixed_path_graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.height(), 5);
    let expected = [
        ("a", None),
        ("b", Some(("v", "y", "c"))),
        ("c", Some(("w", "z", "d"))),
        ("d", None),
        ("e", None),
    ];
    for (i, (src, hit)) in expected.into_iter().enumerate() {
        for (key, value) in [
            ("src", Some(src)),
            ("first", hit.map(|h| h.0)),
            ("last", hit.map(|h| h.1)),
            ("mid", hit.map(|h| h.2)),
            ("end", hit.map(|_| "e")),
        ] {
            assert_eq!(
                result.get_column(key).unwrap().str().unwrap().get(i),
                value,
                "{key} at {i}"
            );
        }
        assert_eq!(
            result.get_column("hops").unwrap().i64().unwrap().get(i),
            hit.map(|_| 2)
        );
        let trace = runner.trace_row(i).unwrap();
        assert_eq!(
            trace["hops"]
                .bindings
                .iter()
                .filter(|b| b.reference.path_link.is_some())
                .count(),
            if hit.is_some() { 2 } else { 0 }
        );
        assert_eq!(
            trace["first"].bindings[0].binding.id.as_deref(),
            hit.map(|h| h.0)
        );
    }
}

#[test]
fn optional_path_keeps_duplicate_inputs_separate_and_filters_after_with() {
    use crate::collections::dataset::dsl::functions::graph::{gql_id, gql_length};
    let input = matching(
        node("a").with_identity(lit("a")),
        [outgoing("outer", node("b"))],
    );
    let input = gql_with!(input; threshold = gql_col("outer","weight"));
    let walk = input
        .optional_path("p", node("a"), [outgoing("inner", node("b")).fixed()])
        .where_expr(gql_col("inner", "weight").gt(gql_var("threshold")));
    let query = gql_return!(walk.clone(); first = gql_id("outer"), second = gql_id("inner"), end = gql_id("b"), len = gql_length("p"));
    let frame = read(query, graph().sources());
    assert_eq!(frame.height(), 2);
    assert_eq!(
        frame
            .get_column("first")
            .unwrap()
            .str()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [Some("ab1"), Some("ab2")]
    );
    assert_eq!(
        frame
            .get_column("second")
            .unwrap()
            .str()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [Some("ab2"), None]
    );
    assert_eq!(
        frame.get_column("end").unwrap().str().unwrap().get(1),
        Some("b")
    );
    let filtered = gql_with!(walk; size = gql_length("p")).where_expr(gql_var("size").is_null());
    let frame = read(
        gql_return!(filtered; id = gql_id("outer")),
        graph().sources(),
    );
    assert_eq!(frame.height(), 1);
    assert_eq!(
        frame.get_column("id").unwrap().str().unwrap().get(0),
        Some("ab2")
    );
}

#[test]
fn optional_path_miss_preserves_the_row_when_only_another_graph_matches() {
    use crate::collections::dataset::base_frame::graph_source::{LinkSource, NodeSource};
    use crate::collections::dataset::dsl::functions::graph::{gql_id, gql_length};
    let nodes = tbl_def!((id:["a","a","b"]),(name:["first","second","target"]),(_graph:["one","two","two"])).unwrap();
    let links = tbl_def!((id:["ab"]),(source:["a"]),(target:["b"]),(_graph:["two"])).unwrap();
    let graph = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    );
    let walk = matching(node("a").with_identity(lit("a")), []).optional_path(
        "p",
        node("a"),
        [outgoing("r", node("b")).fixed()],
    );
    let query =
        gql_return!(walk; name = gql_col("a","name"), target = gql_id("b"), hops = gql_length("p"));
    let frame = read(query, graph);
    assert_eq!(frame.height(), 2);
    assert_eq!(
        frame.get_column("name").unwrap().str().unwrap().get(0),
        Some("first")
    );
    assert_eq!(
        frame.get_column("target").unwrap().str().unwrap().get(0),
        None
    );
    assert_eq!(
        frame.get_column("target").unwrap().str().unwrap().get(1),
        Some("b")
    );
}

#[test]
fn optional_path_multiple_ranges_and_later_match_keep_their_own_link_evidence() {
    use crate::collections::dataset::dsl::functions::graph::{gql_length, gql_relationships};
    let walk = matching(node("a").with_identity(lit("a")), [])
        .optional_path(
            "p",
            node("a"),
            [
                outgoing("r", node("b")).hops(0..=2),
                outgoing("s", node("c")).hops(0..=2),
            ],
        )
        .where_expr(gql_length("p").eq(lit(2i64)))
        .optional_path("q", node("c"), [outgoing("none", node("d")).fixed()])
        .then_match(node("a"), [outgoing("e", node("b2"))])
        .named_path("next");
    let query = gql_return!(walk; first = gql_length("p"),missing = gql_length("q"), last = gql_relationships("next"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let result = runner.results().unwrap();
    assert_eq!(result.height(), 12);
    assert_eq!(result.get_column("missing").unwrap().null_count(), 12);
    for i in 0..12 {
        let trace = runner.trace_row(i).unwrap();
        assert_eq!(
            trace["first"]
                .bindings
                .iter()
                .filter(|b| b.reference.path_link.is_some())
                .count(),
            2
        );
        assert!(trace["missing"]
            .bindings
            .iter()
            .all(|b| b.reference.path_link.is_none()));
        let edge = trace["last"]
            .bindings
            .iter()
            .find(|b| b.reference.path_link == Some(5))
            .unwrap();
        assert_eq!(edge.binding.alias.as_deref(), Some("e"));
        assert_eq!(
            edge.binding.id,
            runner.provenance()[i].binding("e").unwrap().id
        );
    }
}

#[test]
fn optional_path_single_node_has_no_links_and_preserves_fresh_alias_rules() {
    use crate::collections::dataset::dsl::functions::graph::{gql_length, gql_nodes};
    let start = matching(node("a"), []);
    let path = start
        .clone()
        .optional_path("p", node("a").with_identity(lit("b")), []);
    let query = gql_return!(path; len = gql_length("p"), visits = gql_size(gql_nodes("p")));
    let result = read(query, graph().sources());
    assert_eq!(
        result
            .get_column("len")
            .unwrap()
            .i64()
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        [None, Some(0), None]
    );
    assert_eq!(result.get_column("visits").unwrap().null_count(), 2);

    let with_value = gql_with!(start.clone(); keep = lit(1i64));
    for invalid in [
        start.clone().optional_path("a", node("a"), []),
        with_value.clone().optional_path("keep", node("a"), []),
        with_value.optional_path("p", node("a"), [outgoing("keep", node("b")).hops(0..=1)]),
        start
            .optional_path("p", node("a"), [])
            .where_expr(gql_length("p")),
    ] {
        assert!(
            Statement::new(gql_return!(invalid; x = lit(1i64)), graph().sources())
                .run(None, None)
                .is_err()
        );
    }
}

#[test]
fn unbounded_path_resumes_after_a_cycle_and_replays_the_real_traversals() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_id, gql_length, gql_nodes, gql_relationships, matching_range,
    };
    // Same graph as the live cursor in path/tests.rs.
    let graph = KnowledgeGraph::new(
        tbl_def!((id:["a","b","c","d"])).unwrap(),
        tbl_def!((id:["ab","ba","bc","cd"]),(source:["a","b","b","c"]),(target:["b","a","c","d"]),(kind:["KNOWS","KNOWS","KNOWS","KNOWS"])).unwrap()
    ).unwrap();
    let walk = matching_range(
        "p",
        node("s").with_identity(lit("a")),
        outgoing("r", node("t")).with_type("KNOWS"),
        2..,
    );
    let ids = |items| gql_join(gql_map(items, |n| gql_field(n, "id")), lit("/"));
    let query = gql_return!(walk; hops = gql_length("p"), visits = ids(gql_nodes("p")), step_ids = ids(gql_relationships("p")), links = ids(gql_var("r")), end = gql_id("t"));
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    assert_eq!(frame.height(), 3);
    for (i, (visits, links, end)) in [
        ("a/b/a", "ab/ba", "a"),
        ("a/b/c", "ab/bc", "c"),
        ("a/b/c/d", "ab/bc/cd", "d"),
    ]
    .into_iter()
    .enumerate()
    {
        for (k, v) in [
            ("visits", visits),
            ("step_ids", links),
            ("links", links),
            ("end", end),
        ] {
            assert_eq!(
                frame.get_column(k).unwrap().str().unwrap().get(i),
                Some(v),
                "{k} at {i}"
            );
        }
        let row = &runner.provenance()[i];
        assert_eq!(
            row.nodes
                .iter()
                .map(|n| n.id.as_deref().unwrap())
                .collect::<Vec<_>>()
                .join("/"),
            visits
        );
        let trace = runner.trace_row(i).unwrap();
        for k in ["links", "step_ids"] {
            let ids = trace[k]
                .bindings
                .iter()
                .filter(|b| b.reference.path_link.is_some())
                .map(|b| b.binding.id.as_deref().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(ids.join("/"), links);
        }
    }
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert!(plan.collect_frame().unwrap().equals(frame));
}

#[test]
fn unbounded_path_zero_and_one_match_flowquery_parallel_prefixes() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_length, gql_relationships, matching_range,
    };
    for min in [0, 1, 3] {
        let walk = matching_range(
            "p",
            node("b").with_identity(lit("b")),
            outgoing("r", node("x")).with_type("USES"),
            min..,
        );
        let query = gql_return!(walk; len = gql_length("p"), weights = gql_map(gql_relationships("p"),|r|gql_field(r,"weight")));
        let frame = read(query, mixed_path_graph().sources());
        let expected = [vec![], vec![2], vec![2, 4], vec![3], vec![3, 4]];
        let expected: Vec<_> = expected.into_iter().filter(|p| p.len() >= min).collect();
        assert_eq!(frame.height(), expected.len());
        for (i, weights) in expected.into_iter().enumerate() {
            let actual = frame
                .get_column("weights")
                .unwrap()
                .list()
                .unwrap()
                .get_as_series(i)
                .unwrap();
            assert_eq!(
                actual.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
                weights
            );
        }
    }
}

#[test]
fn unbounded_path_goes_past_255_and_constrains_only_the_destination() {
    use crate::collections::dataset::dsl::functions::graph::{gql_length, matching_range};
    let nodes = (0..=260).map(|n| n.to_string()).collect::<Vec<_>>();
    let graph = KnowledgeGraph::new(
        crate::collections::dataframe::TableBuilder::new()
            .with_string_column("id", &nodes)
            .build()
            .unwrap(),
        crate::collections::dataframe::TableBuilder::new()
            .with_string_column("id", &nodes[..260])
            .with_string_column("source", &nodes[..260])
            .with_string_column("target", &nodes[1..])
            .build()
            .unwrap(),
    )
    .unwrap();
    let query = matching_range(
        "p",
        node("s").with_identity(lit("0")),
        outgoing("edges", node("t").with_identity(lit("260"))),
        256..,
    );
    let result = read(gql_return!(query; hops = gql_length("p")), graph.sources());
    assert_eq!(result.height(), 1);
    assert_eq!(
        result.get_column("hops").unwrap().i64().unwrap().get(0),
        Some(260)
    );
}

#[test]
fn unbounded_path_keeps_link_uniqueness_across_segment_and_clause_boundaries() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_length, gql_relationships, incoming, matching_ranges,
    };
    // The reverse segment can only use the other parallel Link.
    for (first, second) in [
        (
            outgoing("f", node("b")).fixed(),
            incoming("s", node("a")).hops(1..),
        ),
        (
            outgoing("f", node("b")).hops(1..),
            incoming("s", node("a")).fixed(),
        ),
        (
            outgoing("f", node("b")).hops(1..),
            incoming("s", node("a")).hops(1..),
        ),
    ] {
        let walk = matching_ranges("p", node("a").with_identity(lit("a")), [first, second]);
        let same = walk
            .clone()
            .and_pattern(node("a"), [outgoing("after", node("b"))]);
        assert_eq!(
            read(gql_return!(same; len = gql_length("p")), graph().sources()).height(),
            0
        );
        let fresh = walk
            .then_match(node("a"), [outgoing("after", node("b"))])
            .named_path("q");
        let query = gql_return!(fresh; len = gql_length("p"), after = gql_relationships("q"));
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().height(), 4);
        for (i, row) in runner.provenance().iter().enumerate() {
            assert_eq!(row.links.len(), 3);
            assert_ne!(row.links[0].id, row.links[1].id);
            assert_eq!(row.links[1].path, ["b", "a"]);
            let trace = runner.trace_row(i).unwrap();
            let last = trace["after"]
                .bindings
                .iter()
                .find(|b| b.reference.path_link.is_some())
                .unwrap();
            assert_eq!(last.binding.id, row.links[2].id);
        }
    }
}

#[test]
fn unbounded_path_optional_empty_and_repeated_endpoint() {
    use crate::collections::dataset::dsl::functions::graph::{gql_length, matching_range};
    let graph = graph();
    for (min, expected) in [(0, Some(0)), (1, None)] {
        let walk = matching(node("a"), []).optional_path(
            "p",
            node("a"),
            [outgoing("r", node("x")).with_type("ABSENT").hops(min..)],
        );
        let query = gql_return!(walk; len = gql_length("p"));
        let mut runner =
            Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
        runner.run().unwrap();
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 3);
        assert_eq!(
            frame
                .get_column("len")
                .unwrap()
                .i64()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            [expected; 3]
        );
        for i in 0..3 {
            assert!(runner.trace_row(i).unwrap()["len"]
                .bindings
                .iter()
                .all(|b| b.reference.path_link.is_none()));
        }
    }
    let cycle = KnowledgeGraph::new(
        tbl_def!((id:["a","b"])).unwrap(),
        tbl_def!((id:["ab","ba"]),(source:["a","b"]),(target:["b","a"])).unwrap(),
    )
    .unwrap();
    let walk = matching_range(
        "p",
        node("a").with_identity(lit("a")),
        outgoing("r", node("a")),
        0..,
    );
    let frame = read(gql_return!(walk; len = gql_length("p")), cycle.sources());
    assert_eq!(
        frame
            .get_column("len")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [0, 2]
    );
}

#[test]
fn unbounded_path_scopes_local_ids_by_graph_and_effective_type() {
    use crate::collections::dataset::base_frame::graph_source::{LinkSource, NodeSource};
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_length, gql_nodes, matching_range,
    };
    // Both Node and Link IDs recur. A different namespace or type makes
    // a distinct Link. The start in graph two has no outgoing edge.
    let nodes = tbl_def!((id:["a","a","b","b","c"]),(name:["a1","a2","b1","b2","c2"]),(_graph:["one","two","one","two","two"])).unwrap();
    let links = tbl_def!((id:["1","1","1"]),(source:["a","b","b"]),(target:["b","b","c"]),
        (_graph:["one","one","two"]), (_type:["R","S","S"]), (kind:["R","R","R"]),
        (_leftGraph:["one","one","two"]),(_rightGraph:["one","two","two"]))
    .unwrap();
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    );
    let walk = matching_range(
        "p",
        node("a").with_identity(lit("a")),
        outgoing("r", node("t")),
        1..,
    );
    let query = gql_return!(walk; visits = gql_join(gql_map(gql_nodes("p"),|v|gql_field(v,"name")),lit("/")), len = gql_length("p"));
    let frame = read(query, sources);
    assert_eq!(
        frame
            .get_column("visits")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["a1/b1", "a1/b1/b2", "a1/b1/b2/c2"]
    );
}

#[test]
fn undirected_path_keeps_parallel_links_and_visits_a_self_loop_once() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_id, gql_relationships, undirected,
    };
    let graph = KnowledgeGraph::new(
        tbl_def!((id:["a","b"])).unwrap(),
        tbl_def!((id:["ab1","ab2","bb"]),(source:["a","a","b"]),(target:["b","b","b"]),(kind:["USES","USES","USES"])).unwrap()
    ).unwrap();
    let hops = [undirected("r", node("b")).with_type("USES")];
    graph.check_match_expansion(&node("a"), &hops, 5).unwrap();
    assert!(graph.check_match_expansion(&node("a"), &hops, 4).is_err());
    let walk = matching(node("a"), hops).named_path("p");
    let edge = gql_head(gql_relationships("p"));
    let query = gql_return!(walk;
        id = gql_id("r"), src = gql_col("r","source"), dst = gql_col("r","target"),
        first = gql_field(gql_field(edge.clone(),"startNode"),"id"),
        last = gql_field(gql_field(edge,"endNode"),"id")
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    assert_eq!(frame.height(), 5);
    for (i, (id, first, last)) in [
        ("ab1", "a", "b"),
        ("ab2", "a", "b"),
        ("ab1", "b", "a"),
        ("ab2", "b", "a"),
        ("bb", "b", "b"),
    ]
    .into_iter()
    .enumerate()
    {
        for (key, value) in [
            ("id", id),
            ("first", first),
            ("last", last),
            ("src", if id == "bb" { "b" } else { "a" }),
            ("dst", "b"),
        ] {
            assert_eq!(
                frame.get_column(key).unwrap().str().unwrap().get(i),
                Some(value),
                "{key} at {i}"
            );
        }
        let link = runner.provenance()[i].binding("r").unwrap();
        assert_eq!(link.path, [first, last]);
        assert_eq!(link.id.as_deref(), Some(id));
    }
    let plan =
        crate::collections::dataframe::GDSPlan::from_bytes(&base.path().plan().to_bytes().unwrap())
            .unwrap();
    assert!(plan.collect_frame().unwrap().equals(frame));

    let repeated = matching(node("x"), [undirected("r", node("x"))]);
    let frame = read(gql_return!(repeated; id = gql_id("r")), graph.sources());
    assert_eq!(frame.height(), 1);
    assert_eq!(
        frame.get_column("id").unwrap().str().unwrap().get(0),
        Some("bb")
    );
}

#[test]
fn undirected_path_ranges_cannot_retrace_the_same_link() {
    use crate::collections::dataset::base_frame::gql_ir::HopRange;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_nodes, matching_range, undirected,
    };
    for range in [HopRange::from(0..=2), HopRange::from(0..)] {
        let walk = matching_range(
            "p",
            node("a").with_identity(lit("a")),
            undirected("r", node("t")),
            range,
        );
        let query = gql_return!(walk;
            visits = gql_join(gql_map(gql_nodes("p"), |n| gql_field(n,"id")), lit("/")),
            edges = gql_join(gql_map(gql_var("r"), |r| gql_field(r,"id")),lit("/"))
        );
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run().unwrap();
        let base = runner.base().unwrap();
        let frame = base.dataframe();
        assert_eq!(frame.height(), 7);
        for (i, (nodes, edges)) in [
            ("a", ""),
            ("a/b", "ab1"),
            ("a/b/a", "ab1/ab2"),
            ("a/b/c", "ab1/bc"),
            ("a/b", "ab2"),
            ("a/b/a", "ab2/ab1"),
            ("a/b/c", "ab2/bc"),
        ]
        .into_iter()
        .enumerate()
        {
            for (key, value) in [("visits", nodes), ("edges", edges)] {
                assert_eq!(
                    frame.get_column(key).unwrap().str().unwrap().get(i),
                    Some(value),
                    "{key} at {i}"
                );
            }
            let row = &runner.provenance()[i];
            let visits = nodes.split('/').collect::<Vec<_>>();
            assert_eq!(row.links.len(), visits.len() - 1);
            for (link, pair) in row.links.iter().zip(visits.windows(2)) {
                assert_eq!(link.path, pair);
            }
        }
        let plan = crate::collections::dataframe::GDSPlan::from_bytes(
            &base.path().plan().to_bytes().unwrap(),
        )
        .unwrap();
        assert!(plan.collect_frame().unwrap().equals(frame));
    }
}

#[test]
fn undirected_path_distinguishes_equal_ids_in_different_graphs() {
    use crate::collections::dataset::base_frame::graph_source::{LinkSource, NodeSource};
    use crate::collections::dataset::dsl::functions::graph::undirected;
    let nodes = tbl_def!((id:["x","x"]),(_graph:["one","two"])).unwrap();
    let links =
        tbl_def!((id:["cross","loop"]),(source:["x","x"]),(target:["x","x"]),(kind:["R","R"]),
        (_leftGraph:["one","two"]),(_rightGraph:["two","two"]))
        .unwrap();
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    );
    let walk = matching(node("a"), [undirected("r", node("b"))]);
    let result = read(
        gql_return!(walk; src = gql_col("a","_graph"), dst = gql_col("b","_graph"), id = gql_col("r","id")),
        sources,
    );
    assert_eq!(result.height(), 3);
    for (i, (src, dst, id)) in [
        ("one", "two", "cross"),
        ("two", "one", "cross"),
        ("two", "two", "loop"),
    ]
    .into_iter()
    .enumerate()
    {
        for (key, value) in [("src", src), ("dst", dst), ("id", id)] {
            assert_eq!(
                result.get_column(key).unwrap().str().unwrap().get(i),
                Some(value)
            );
        }
    }
}

#[test]
fn undirected_path_optional_keeps_reverse_walks_and_null_misses() {
    use crate::collections::dataset::dsl::functions::graph::{gql_id, undirected};
    let walk = matching(node("a"), []).optional_path(
        "p",
        node("a"),
        [undirected("r", node("b").with_identity(lit("a"))).fixed()],
    );
    let query = gql_return!(walk; id = gql_id("r"));
    let mut runner = Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
    runner.run().unwrap();
    let column = runner.results().unwrap().get_column("id").unwrap();
    let ids = column.str().unwrap().iter().collect::<Vec<_>>();
    assert_eq!(ids, [None, Some("ab1"), Some("ab2"), None]);
    for (i, id) in ids.into_iter().enumerate() {
        let row = &runner.provenance()[i];
        let link = row.binding("r").unwrap();
        if id.is_some() {
            assert_eq!(link.path, ["b", "a"]);
        } else {
            assert!(link.path.is_empty());
        }
    }
}

#[test]
fn undirected_path_respects_match_boundaries_after_a_directed_range() {
    use crate::collections::dataset::dsl::functions::graph::{gql_id, matching_range, undirected};
    let first = matching_range(
        "p",
        node("a").with_identity(lit("a")),
        outgoing("r", node("b")),
        1..=1,
    );
    let back = undirected("s", node("a"));
    let same = first.clone().and_pattern(node("b"), [back.clone()]);
    let next = first.then_match(node("b"), [back]);
    for (walk, expected) in [
        (same, vec!["ab2", "ab1"]),
        (next, vec!["ab1", "ab2", "ab1", "ab2"]),
    ] {
        let query = gql_return!(walk; id = gql_id("s"));
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run().unwrap();
        let column = runner.results().unwrap().get_column("id").unwrap();
        assert_eq!(
            column.str().unwrap().no_null_iter().collect::<Vec<_>>(),
            expected
        );
        for row in runner.provenance() {
            assert_eq!(row.binding("s").unwrap().path, ["b", "a"]);
        }
    }
}

mod shortest_paths {
    use super::*;
    use crate::collections::dataset::base_frame::api::{
        all_shortest_paths, shortest_path, undirected, NodePattern,
    };
    use crate::collections::dataset::dsl::functions::graph::{
        gql_field, gql_id, gql_length, gql_relationships, incoming, matching_ranges,
    };

    fn routes() -> KnowledgeGraph {
        KnowledgeGraph::new(
            tbl_def!((id:["s","x","y","t","z","isolated"])).unwrap(),
            tbl_def!((id:["sx1","sx2","xt","sy","yt","sz","zx","direct"]),
                (source:["s","s","x","s","y","s","z","s"]),
                (target:["x","x","t","y","t","z","x","t"]),
                (kind:["R","R","R","R","R","R","R","OTHER"]))
            .unwrap(),
        )
        .unwrap()
    }

    fn at(name: &str, id: &'static str) -> NodePattern {
        node(name).with_identity(lit(id))
    }

    fn check(walk: AstNode, graph: &KnowledgeGraph, expected: &[&str]) {
        let ids = |items| gql_join(gql_map(items, |r| gql_field(r, "id")), lit("/"));
        let query = gql_return!(walk; edges = ids(gql_relationships("p")), list = ids(gql_var("r")), hops = gql_length("p"));
        let mut runner =
            Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
        runner.run().unwrap();
        let base = runner.base().unwrap();
        let frame = base.dataframe();
        assert_eq!(frame.height(), expected.len());
        for (i, &path) in expected.iter().enumerate() {
            for key in ["edges", "list"] {
                assert_eq!(
                    frame.get_column(key).unwrap().str().unwrap().get(i),
                    Some(path)
                );
            }
            let row = &runner.provenance()[i];
            assert_eq!(
                row.links
                    .iter()
                    .map(|link| link.id.as_deref().unwrap())
                    .collect::<Vec<_>>()
                    .join("/"),
                path
            );
            assert_eq!(
                frame.get_column("hops").unwrap().i64().unwrap().get(i),
                Some(row.links.len() as i64)
            );
            let trace = runner.trace_row(i).unwrap();
            assert_eq!(
                trace["edges"]
                    .bindings
                    .iter()
                    .filter(|b| b.reference.path_link.is_some())
                    .count(),
                row.links.len()
            );
        }
        let plan = crate::collections::dataframe::GDSPlan::from_bytes(
            &base.path().plan().to_bytes().unwrap(),
        )
        .unwrap();
        assert!(plan.collect_frame().unwrap().equals(frame));
    }

    #[test]
    fn typed_hops_keep_parallel_ties_and_replay() {
        let g = routes();
        let to = outgoing("r", at("b", "t")).with_type("R");
        check(
            shortest_path("p", at("a", "s"), to.clone(), 1..),
            &g,
            &["sx1/xt"],
        );
        check(
            all_shortest_paths("p", at("a", "s"), to.clone(), 1..=2),
            &g,
            &["sx1/xt", "sx2/xt", "sy/yt"],
        );
        check(all_shortest_paths("p", at("a", "s"), to, 1..=1), &g, &[]);
        check(
            all_shortest_paths(
                "p",
                at("a", "t"),
                incoming("r", at("b", "s")).with_type("R"),
                1..,
            ),
            &g,
            &["xt/sx1", "xt/sx2", "yt/sy"],
        );
        check(
            shortest_path("p", at("a", "s"), undirected("r", at("b", "isolated")), 1..),
            &g,
            &[],
        );
    }

    #[test]
    fn select_per_pair_and_distinguish_zero_hops_from_positive_cycles() {
        let g = graph();
        let walk = shortest_path("p", node("a"), outgoing("r", node("b")), 1..);
        check(walk, &g, &["ab1", "ab1/bc", "bc"]);
        let back = undirected("r", node("a"));
        check(
            all_shortest_paths("p", at("a", "a"), back.clone(), 0..),
            &g,
            &[""],
        );
        check(
            all_shortest_paths("p", at("a", "a"), back.clone(), 1..),
            &g,
            &["ab1/ab2", "ab2/ab1"],
        );
        check(shortest_path("p", at("a", "c"), back, 1..), &g, &[]);
    }

    #[test]
    fn where_restricts_candidates_before_selection_but_with_closes_the_search() {
        let g = routes();
        let to = outgoing("r", at("b", "t"));
        let walk = shortest_path("p", at("a", "s"), to.clone(), 1..);
        check(walk.clone(), &g, &["direct"]);
        check(
            walk.clone()
                .where_expr(gql_field(gql_head(gql_var("r")), "id").eq(lit("sy"))),
            &g,
            &["sy/yt"],
        );
        let indirect = gql_length("p").gt(lit(1i64));
        check(walk.clone().where_expr(indirect.clone()), &g, &["sx1/xt"]);
        check(
            all_shortest_paths("p", at("a", "s"), to.clone(), 1..=2).where_expr(indirect.clone()),
            &g,
            &["sx1/xt", "sx2/xt", "sy/yt"],
        );
        check(
            all_shortest_paths("p", at("a", "s"), to, 2..),
            &g,
            &["sx1/xt", "sx2/xt", "sy/yt"],
        );
        let projected = gql_with!(walk; hops = gql_length("p"));
        let query = gql_return!(projected.where_expr(gql_var("hops").gt(lit(1i64))); hops = gql_var("hops"));
        assert_eq!(read(query, g.sources()).height(), 0);
    }

    #[test]
    fn optional_filters_before_null_extension() {
        let walk = matching(node("a"), [])
            .optional_path(
                "p",
                node("a"),
                [outgoing("r", at("b", "c")).shortest(1..=2)],
            )
            .where_expr(gql_length("p").gt(lit(1i64)));
        let query = gql_return!(walk; start = gql_id("a"), hops = gql_length("p"));
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run().unwrap();
        let result = runner.results().unwrap();
        assert_eq!(
            result
                .get_column("hops")
                .unwrap()
                .i64()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            [Some(2), None, None]
        );
        assert_eq!(runner.provenance()[0].links.len(), 2);
        assert!(runner.provenance()[1].links.is_empty());
    }

    #[test]
    fn shortest_pairs_include_the_graph_namespace() {
        use crate::collections::dataset::base_frame::graph_source::{LinkSource, NodeSource};
        let nodes =
            tbl_def!((id:["a","b","a","x","b"]),(_graph:["one","one","two","two","two"])).unwrap();
        let links = tbl_def!((id:["ab","ax","xb"]),(source:["a","a","x"]),(target:["b","x","b"]),
            (_graph:["one","two","two"]))
        .unwrap();
        let sources = GraphSources::new(
            NodeSource::from_lazy(nodes.lazy()).unwrap(),
            LinkSource::from_lazy(links.lazy()).unwrap(),
        );
        let walk = shortest_path("p", at("s", "a"), outgoing("r", at("t", "b")), 1..);
        for query in [walk.clone(), walk.where_expr(gql_length("p").gt(lit(0i64)))] {
            let result = read(gql_return!(query; hops = gql_length("p")), sources.clone());
            assert_eq!(
                result
                    .get_column("hops")
                    .unwrap()
                    .i64()
                    .unwrap()
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [1, 2]
            );
        }
    }

    #[test]
    fn reject_a_multi_segment_search_or_reversed_bounds() {
        let invalid = matching_ranges(
            "p",
            node("a"),
            [
                outgoing("r", node("b")).shortest(1..),
                outgoing("s", node("c")).fixed(),
            ],
        );
        let bad = shortest_path(
            "p",
            node("a"),
            outgoing("r", node("b")),
            std::ops::RangeInclusive::new(2, 1),
        );
        for walk in [invalid, bad] {
            let query = gql_return!(walk; len = gql_length("p"));
            assert!(query.lower(&graph()).is_err());
        }
    }
}

mod scalar_patterns {
    use super::*;
    use crate::collections::dataset::base_frame::api::{
        gql_pattern, incoming, undirected, GraphPattern,
    };

    fn uses(name: &str) -> GraphPattern {
        gql_pattern(
            node(name),
            [outgoing("", node("").with_label("Item")).with_type("USES")],
        )
    }

    fn names(walk: AstNode) -> Vec<String> {
        let query = gql_return!(walk; name = gql_col("a","name"));
        read(query, graph().sources())
            .get_column("name")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn where_composes_pattern_tests_and_row_expressions() {
        let rows = matching(node("a"), []);
        assert_eq!(
            names(rows.clone().where_pattern(uses("a"))),
            ["alpha", "beta"]
        );
        assert_eq!(
            names(rows.clone().where_patterns(|p| p.exists(uses("a")).not())),
            ["gamma"]
        );
        let to_gamma = gql_pattern(
            node("a"),
            [outgoing("", node("").with_property("name", lit("gamma"))).with_type("USES")],
        );
        let walk = rows
            .clone()
            .where_patterns(|p| p.exists(to_gamma).or(gql_col("a", "name").eq(lit("gamma"))));
        assert_eq!(names(walk), ["beta", "gamma"]);
        let from = gql_pattern(node("a"), [incoming("", node(""))]);
        let middle = rows
            .clone()
            .where_patterns(|p| p.exists(uses("a")).and(p.exists(from)));
        assert_eq!(names(middle), ["beta"]);
        let next = rows
            .where_patterns(|p| p.size(uses("a")).gt(lit(1u32)))
            .where_pattern(uses("a"));
        assert_eq!(names(next), ["alpha"]);
    }

    #[test]
    fn projections_keep_parallel_witnesses_and_private_anonymous_positions() {
        let two = gql_pattern(node("a"), [outgoing("", node("")), outgoing("", node(""))]);
        let rows = matching(node("a").with_label("Item"), [])
            .with_pattern(uses("a"), "found")
            .with_pattern_size(uses("a"), "degree")
            .with_pattern_size(two, "two");
        let query =
            gql_return!(rows; found=gql_var("found"), degree=gql_var("degree"), two=gql_var("two"));
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run().unwrap();
        let base = runner.base().unwrap();
        let frame = base.dataframe();
        assert_eq!(frame.height(), 3);
        for (i, (degree, two)) in [(2, 2), (1, 0), (0, 0)].into_iter().enumerate() {
            assert_eq!(
                frame.get_column("found").unwrap().bool().unwrap().get(i),
                Some(degree != 0)
            );
            for (key, n) in [("degree", degree), ("two", two)] {
                assert_eq!(
                    frame.get_column(key).unwrap().u32().unwrap().get(i),
                    Some(n)
                );
            }
            let row = &runner.provenance()[i];
            assert!(row.links.is_empty());
            assert_eq!(row.nodes.len(), 1);
            assert_eq!(row.subqueries.len(), 3);
            assert_eq!(row.subqueries[0].witnesses.len(), degree as usize);
            assert_eq!(row.subqueries[2].witnesses.len(), two as usize);
        }
        let paths = &runner.provenance()[0].subqueries[2].witnesses;
        assert_eq!(paths[0].links[0].id.as_deref(), Some("ab1"));
        assert_eq!(paths[1].links[0].id.as_deref(), Some("ab2"));
        assert_eq!(paths[0].links[1].id.as_deref(), Some("bc"));
        assert_eq!(paths[0].nodes.len(), 3);
        assert!(paths[0].nodes[1..].iter().all(|node| node.alias.is_none()));
        assert!(runner.metadata().info.relationship_types.contains("USES"));
        let plan = crate::collections::dataframe::GDSPlan::from_bytes(
            &base.path().plan().to_bytes().unwrap(),
        )
        .unwrap();
        assert!(plan.collect_frame().unwrap().equals(frame));
    }

    #[test]
    fn correlate_both_endpoints_and_keep_repeated_input_rows() {
        let pairs = matching(node("a"), []).and_pattern(node("b"), []);
        let edge = gql_pattern(node("a"), [outgoing("", node("b"))]);
        let query =
            gql_return!(pairs.where_pattern(edge); src=gql_col("a","id"), dst=gql_col("b","id"));
        let frame = read(query, graph().sources());
        assert_eq!(frame.height(), 2);
        for (key, values) in [("src", ["a", "b"]), ("dst", ["b", "c"])] {
            assert_eq!(
                frame
                    .get_column(key)
                    .unwrap()
                    .str()
                    .unwrap()
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                values
            );
        }
        let outer = matching(node("a"), [outgoing("r", node("b"))]);
        let back = gql_pattern(node("b"), [incoming("r", node("a"))]);
        assert_eq!(
            names(outer.where_pattern(back).where_pattern(uses("b"))),
            ["alpha", "alpha"]
        );
    }

    #[test]
    fn optional_null_is_unknown_and_a_present_dead_end_is_false() {
        let walk = matching(node("a"), []).optional_path(
            "p",
            node("a"),
            [outgoing("r", node("b")).fixed()],
        );
        let rows = walk
            .clone()
            .with_pattern(uses("b"), "ok")
            .with_pattern_size(uses("b"), "n");
        let query = gql_return!(rows; ok=gql_var("ok"), n=gql_var("n"));
        let frame = read(query, graph().sources());
        assert_eq!(
            frame
                .get_column("ok")
                .unwrap()
                .bool()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            [Some(true), Some(true), Some(false), None]
        );
        assert_eq!(
            frame
                .get_column("n")
                .unwrap()
                .u32()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            [Some(1), Some(1), Some(0), None]
        );
        assert_eq!(
            names(walk.where_patterns(|p| p.exists(uses("b")).not())),
            ["beta"]
        );
    }

    #[test]
    fn bounded_and_open_patterns_match_once_per_row_and_count_walks() {
        let rows = matching(node("a"), []);
        let target = || node("").with_identity(lit("c"));
        let bounded = gql_pattern(node("a"), [outgoing("", target()).hops(1..=2)]);
        let open = gql_pattern(node("a"), [outgoing("", target()).hops(1..)]);
        let count = rows
            .clone()
            .where_patterns(|p| p.exists(open).and(p.size(bounded).eq(lit(2u32))));
        assert_eq!(names(count), ["alpha"]);
        let any = gql_pattern(
            node("a"),
            [undirected("", node("").with_identity(lit("a")))],
        );
        assert_eq!(names(rows.where_pattern(any)), ["beta"]);
    }

    #[test]
    fn match_namespace_and_effective_type_even_when_local_ids_collide() {
        use crate::collections::dataset::base_frame::graph_source::{LinkSource, NodeSource};
        let nodes = tbl_def!((id:["a","b","a","b"]),(_graph:["one","one","two","two"])).unwrap();
        let edges = tbl_def!((id:["1","1","1"]),(source:["a","a","a"]),(target:["b","b","b"]),
            (kind:["R","R","R"]),(_type:["R","S","S"]),(_graph:["one","one","two"]))
        .unwrap();
        let sources = GraphSources::new(
            NodeSource::from_lazy(nodes.lazy()).unwrap(),
            LinkSource::from_lazy(edges.lazy()).unwrap(),
        );
        let refs = |r| gql_pattern(node("a"), [outgoing(r, node("b")).with_type("R")]);
        let limited = matching(node("a"), [outgoing("x", node("b")).with_type("R")]).limit(1);
        let rows = matching(node("a"), [outgoing("r", node("b"))])
            .with_pattern(refs(""), "pair")
            .with_pattern(refs("r"), "same")
            .with_count(limited, "n");
        let query = gql_return!(rows; pair=gql_var("pair"), same=gql_var("same"), n=gql_var("n"));
        let result = read(query, sources);
        for (column, values) in [
            ("pair", [true, true, false]),
            ("same", [true, false, false]),
        ] {
            assert_eq!(
                result
                    .get_column(column)
                    .unwrap()
                    .bool()
                    .unwrap()
                    .iter()
                    .flatten()
                    .collect::<Vec<_>>(),
                values
            );
        }
        assert_eq!(
            result
                .get_column("n")
                .unwrap()
                .u32()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            [1, 1, 0]
        );
    }

    #[test]
    fn no_fresh_names_disconnected_nodes_or_link_lists_in_scalar_scope() {
        let outer = matching(node("a"), []);
        for pattern in [
            gql_pattern(node("a"), [outgoing("", node("fresh"))]),
            gql_pattern(node("a"), [outgoing("new", node(""))]),
            gql_pattern(node(""), [outgoing("", node(""))]),
            gql_pattern(node("a"), [outgoing("links", node("")).hops(1..)]),
            gql_pattern(
                node("a"),
                Vec::<crate::collections::dataset::base_frame::api::LinkPattern>::new(),
            ),
        ] {
            let query = gql_return!(outer.clone().where_pattern(pattern); id=gql_col("a","id"));
            assert!(query.lower(&graph()).is_err());
        }
    }
}

mod pattern_comprehensions {
    use super::*;
    use crate::collections::dataset::base_frame::api::{gql_pattern, GraphPattern};
    use crate::collections::dataset::dsl::functions::graph::{gql_id, gql_length};

    fn uses() -> GraphPattern {
        gql_pattern(
            node("a"),
            [outgoing("r", node("b").with_label("Item")).with_type("USES")],
        )
    }
    fn list(frame: &GDSDataFrame, name: &str, i: usize) -> Series {
        frame
            .get_column(name)
            .unwrap()
            .list()
            .unwrap()
            .get_as_series(i)
            .unwrap()
    }
    fn ints(frame: &GDSDataFrame, name: &str, i: usize) -> Vec<i64> {
        list(frame, name, i).i64().unwrap().no_null_iter().collect()
    }

    #[test]
    fn preserves_duplicates_nulls_empty_lists_scopes_and_replay() {
        let rows = matching(node("a").with_label("Item"), [])
            .with_comprehension(uses().project(gql_col("b", "nickname")), "names");
        let scores = uses()
            .project(gql_col("b", "score") * gql_col("r", "weight"))
            .where_expr(gql_col("r", "weight").gt_eq(gql_arg("minimum")));
        let query = gql_return!(rows; |p|
            names = gql_var("names"),
            targets = p.collect(uses().project(gql_col("b","name"))),
            scores = p.collect(scores)
        );
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), Some(args(3.))).with_provenance();
        runner.run().unwrap();
        let base = runner.base().unwrap();
        let frame = base.dataframe();
        assert_eq!(frame.height(), 3);
        assert_eq!(
            list(frame, "names", 0)
                .str()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            [None, None]
        );
        assert_eq!(
            list(frame, "targets", 0)
                .str()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["beta", "beta"]
        );
        assert_eq!(ints(frame, "scores", 0), [12]);
        assert_eq!(ints(frame, "scores", 1), [28]);
        for name in ["names", "targets", "scores"] {
            assert!(list(frame, name, 2).is_empty());
        }
        let info = &runner.metadata().info;
        assert!(info.node_properties["Item"].contains("score"));
        assert!(info.relationship_properties["USES"].contains("weight"));
        let row = &runner.provenance()[0];
        assert!(row.binding("b").is_none() && row.binding("r").is_none());
        assert_eq!(row.subqueries[0].alias.as_deref(), Some("names"));
        assert_eq!(row.subqueries[1].witnesses.len(), 2);
        let selected = &row.subqueries[2].witnesses;
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].binding("r").unwrap().id.as_deref(), Some("ab2"));
        assert_eq!(
            runner.trace_row(0).unwrap()["scores"].bindings[0]
                .binding
                .id
                .as_deref(),
            Some("a")
        );
        let plan = crate::collections::dataframe::GDSPlan::from_bytes(
            &base.path().plan().to_bytes().unwrap(),
        )
        .unwrap();
        assert!(plan.collect_frame().unwrap().equals(frame));
        runner.set_args(Some(args(20.)));
        runner.run().unwrap();
        assert!(list(runner.results().unwrap(), "scores", 0).is_empty());
    }

    #[test]
    fn reads_outer_values_per_occurrence_in_where_and_projection() {
        let rows = matching(node("a").with_identity(lit("a")), [])
            .unwind(gql_range(lit(2i64), lit(4i64)), "minimum");
        let offsets = uses()
            .project(gql_col("r", "weight") - gql_var("minimum"))
            .where_expr(gql_col("r", "weight").gt_eq(gql_var("minimum")));
        let query = gql_return!(rows.clone(); |p| offsets = p.collect(offsets.clone()));
        let out = read(query, graph().sources());
        assert_eq!(ints(&out, "offsets", 0), [0, 1]);
        assert_eq!(ints(&out, "offsets", 1), [0]);
        assert!(list(&out, "offsets", 2).is_empty());
        let filtered = rows.where_patterns(|p| gql_size(p.collect(offsets)).eq(lit(1u32)));
        let query = gql_return!(filtered; |p| minimum=gql_var("minimum"), n=gql_size(p.collect(uses().project(gql_id("r")))));
        let result = read(query, graph().sources());
        assert_eq!(result.height(), 1);
        assert_eq!(
            result.get_column("minimum").unwrap().i64().unwrap().get(0),
            Some(3)
        );
        assert_eq!(
            result.get_column("n").unwrap().u32().unwrap().get(0),
            Some(2)
        );
    }

    #[test]
    fn local_paths_and_link_lists_cover_fixed_zero_bounded_and_open_walks() {
        let start = matching(node("a").with_identity(lit("a")), []);
        let fixed = uses().project(gql_length("p")).named_path("p");
        let open = gql_pattern(node("a"), [outgoing("steps", node("end")).hops(0..)])
            .project(gql_length("p"))
            .named_path("p");
        let bounded = gql_pattern(node("a"), [outgoing("steps", node("end")).hops(0..=2)])
            .project(gql_size(gql_var("steps")))
            .named_path("p")
            .where_expr(gql_length("p").gt(lit(1i64)));
        let query = gql_return!(start; |p| one=p.collect(fixed), all=p.collect(open), two=p.collect(bounded));
        let frame = read(query, graph().sources());
        assert_eq!(ints(&frame, "one", 0), [1, 1]);
        assert_eq!(ints(&frame, "all", 0), [0, 1, 2, 1, 2]);
        assert_eq!(
            list(&frame, "two", 0)
                .u32()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            [2, 2]
        );
    }

    #[test]
    fn local_pattern_can_read_an_outer_threshold_without_sharing_an_endpoint() {
        let rows = matching(node("x"), []);
        let local = uses().project(gql_col("r", "weight"));
        let query = gql_return!(rows; |p|
            all=p.collect(local.clone()),
            filtered=p.collect(local.clone().where_expr(gql_col("r","weight").gt_eq(gql_col("x","score")))),
            missing=p.collect(local.where_expr(lit(false)))
        );
        let frame = read(query, graph().sources());
        assert_eq!(frame.height(), 3);
        for i in 0..3 {
            assert_eq!(ints(&frame, "all", i), [2, 3, 4]);
            assert!(list(&frame, "missing", i).is_empty());
        }
        assert_eq!(ints(&frame, "filtered", 0), [2, 3, 4]);
        assert_eq!(ints(&frame, "filtered", 1), [4]);
        assert!(ints(&frame, "filtered", 2).is_empty());
    }

    #[test]
    fn loaded_thresholds_have_field_lineage_without_an_id() {
        let mut bindings = Bindings::default();
        bindings
            .set("limits", tbl_def!((minimum: i64 => [3, 5, 3])).unwrap())
            .unwrap();
        let rows = AstNode::LoadBinding {
            name: "limits".into(),
            variable: "row".into(),
        };
        let values = uses()
            .project(gql_col("r", "weight"))
            .where_expr(gql_col("r", "weight").gt_eq(gql_col("row", "minimum")));
        let query = gql_return!(rows; |p| weights=p.collect(values));
        let mut runner =
            Runner::new(Statement::new(query, graph().sources()), None).with_provenance();
        runner.run_with_bindings(&mut bindings).unwrap();
        let refs = &runner.metadata().info.returns["weights"].references;
        assert_eq!(refs.len(), 1);
        assert_eq!(refs.first().unwrap().property, "minimum");
        let frame = runner.results().unwrap();
        assert_eq!(ints(frame, "weights", 0), [3, 4]);
        assert!(ints(frame, "weights", 1).is_empty());
        assert_eq!(ints(frame, "weights", 2), [3, 4]);
    }

    #[test]
    fn shared_anchor_and_local_predicate_limit_which_values_are_evaluated() {
        let rows = matching(node("a").with_identity(lit("a")), []);
        let parsed = gql_to_integer(
            gql_case(gql_id("r").eq(lit("ab2")), lit("3")).otherwise(lit("invalid")),
        );
        let values = uses()
            .project(parsed)
            .where_expr(gql_col("r", "weight").gt_eq(lit(3i64)));
        let query = gql_return!(rows; |p| weights=p.collect(values));
        assert_eq!(ints(&read(query, graph().sources()), "weights", 0), [3]);
    }

    #[test]
    fn names_do_not_escape_or_rebind_an_outer_value() {
        let outer = matching(node("a"), []);
        let item = uses().project(gql_col("b", "name"));
        let projected = outer.clone().with_comprehension(item.clone(), "names");
        for query in [
            gql_return!(projected.clone(); leaked=gql_id("r")),
            gql_return!(projected; leaked=gql_col("b","name")),
            gql_return!(outer.clone(); |p| bad=p.collect(item.clone().named_path("a"))),
            gql_return!(outer.clone(); |p| bad=p.collect(uses().project(gql_id("missing")))),
            gql_return!(outer.clone(); |p| bad=p.collect(item.clone().where_expr(lit(1i64)))),
            gql_return!(outer.with_comprehension(item,"a"); name=gql_id("a")),
        ] {
            assert!(query.lower(&graph()).is_err());
        }
    }
}
