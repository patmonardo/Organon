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
    gql_round_to, gql_single, gql_size, gql_slice, gql_split, gql_string_distance, gql_substring,
    gql_sum, gql_sum_where, gql_tail, gql_to_float, gql_to_integer, gql_to_lower, gql_to_string,
    gql_trim, gql_var, matching, node, outgoing,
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
        .into_no_null_iter()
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
        .into_no_null_iter()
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
            column.str().unwrap().into_iter().collect::<Vec<_>>(),
            expected,
            "{name}"
        );
    }
    let membership = base.node().property("has_two").unwrap();
    assert_eq!(
        membership.bool().unwrap().into_iter().collect::<Vec<_>>(),
        [Some(true), Some(false), Some(false), Some(false), None]
    );
    assert_eq!(
        base.node()
            .property("n")
            .unwrap()
            .u32()
            .unwrap()
            .into_iter()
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
                .into_iter()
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
            .into_no_null_iter()
            .collect::<Vec<_>>(),
        ["SING", "SING"]
    );
    assert_eq!(
        result
            .get_column("once")
            .unwrap()
            .bool()
            .unwrap()
            .into_iter()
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
            .into_no_null_iter()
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
            .into_iter()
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
        first.i64().unwrap().into_iter().collect::<Vec<_>>(),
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
                .into_iter()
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
        list.f64().unwrap().into_iter().collect::<Vec<_>>(),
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
            .into_no_null_iter()
            .collect::<Vec<_>>(),
        [2, 3]
    );
    assert_eq!(
        list("fraction")
            .f64()
            .unwrap()
            .into_no_null_iter()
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
            hits.str().unwrap().into_iter().collect::<Vec<_>>(),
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
                .into_no_null_iter()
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
                .into_iter()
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
            .into_no_null_iter()
            .collect::<Vec<_>>(),
        [7]
    );
    assert_eq!(
        list("scaled")
            .f64()
            .unwrap()
            .into_no_null_iter()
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
                .into_no_null_iter()
                .collect::<Vec<_>>(),
            counts
        );
        assert_eq!(row["covered"].value.bool().unwrap().get(0), Some(covered));
        assert_eq!(
            list("missing")
                .str()
                .unwrap()
                .into_no_null_iter()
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
            .into_iter()
            .map(|row| {
                row.unwrap()
                    .i64()
                    .unwrap()
                    .into_no_null_iter()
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
                    .into_no_null_iter()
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
        names.into_no_null_iter().collect::<Vec<_>>(),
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
        .into_no_null_iter()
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
                .into_no_null_iter()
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
        .into_iter()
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
            list.u32().unwrap().into_no_null_iter().collect::<Vec<_>>(),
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
                    .into_no_null_iter()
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
                .into_no_null_iter()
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
            .into_no_null_iter()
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
                .into_no_null_iter()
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
    assert_eq!(counts.into_no_null_iter().collect::<Vec<_>>(), [1, 0, 0]);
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
                    .into_no_null_iter()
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
            .into_no_null_iter()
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
            .into_iter()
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
            .into_no_null_iter()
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
            hits.u32().unwrap().into_no_null_iter().collect::<Vec<_>>(),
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
        assert_eq!(list.str().unwrap().into_iter().next().flatten(), expected);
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
                .into_no_null_iter()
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
            terms.str().unwrap().into_no_null_iter().collect::<Vec<_>>(),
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
