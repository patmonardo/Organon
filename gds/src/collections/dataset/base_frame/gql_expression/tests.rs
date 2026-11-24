use crate::collections::dataframe::pl::{NamedFrom, Series};
use crate::collections::dataframe::{col, lit, when, GDSDataFrame};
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
    gql_arg, gql_col, matching, node, outgoing,
};
use crate::{gql_return, tbl_def};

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
