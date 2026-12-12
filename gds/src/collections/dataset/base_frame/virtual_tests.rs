use super::{
    data_resolver::DataResolver,
    database::Database,
    gql_ir::{AstNode, Direction, LinkPattern, NodePattern, Property, ReturnItem},
    graph_source::{GraphSources, LinkSource, NodeSource},
    source_access::NodeSourceAccess,
    source_context::SourceContext,
    source_provider::*,
    statement::Statement,
    virtual_statement::VirtualStatement,
};
use crate::collections::dataframe::{
    pl::{DataFrame, NamedFrom, Series},
    GDSDataFrame,
};
use crate::collections::dataset::{
    core::frame::ConceptDriver,
    link::{component::Link, physical::PhysicalLink},
    node::{component::Node, physical::PhysicalNode},
    path::{component::Path, match_operation::MatchBinding, pattern::Pattern, patterns::Patterns},
};
use std::{collections::BTreeMap, sync::Arc};

fn graph() -> GraphSources {
    let nodes = GDSDataFrame::new(
        DataFrame::new(
            3,
            vec![
                Series::new("id".into(), ["a", "b", "c"]).into(),
                Series::new("label".into(), ["Person", "Person", "Person"]).into(),
                Series::new("name".into(), ["Ada", "Ben", "Cy"]).into(),
            ],
        )
        .unwrap(),
    );
    let links = GDSDataFrame::new(
        DataFrame::new(
            3,
            vec![
                Series::new("id".into(), ["ab1", "ab2", "bc"]).into(),
                Series::new("source".into(), ["a", "a", "b"]).into(),
                Series::new("target".into(), ["b", "b", "c"]).into(),
                Series::new("kind".into(), ["KNOWS", "KNOWS", "KNOWS"]).into(),
            ],
        )
        .unwrap(),
    );
    GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    )
}
fn property(variable: &str, name: &str) -> Property {
    Property {
        variable: variable.into(),
        name: name.into(),
    }
}
fn returns(input: AstNode, columns: &[(&str, &str, &str)]) -> AstNode {
    AstNode::Return {
        input: Box::new(input),
        columns: columns
            .iter()
            .map(|(variable, name, alias)| ReturnItem {
                property: property(variable, name),
                alias: (*alias).into(),
            })
            .collect(),
    }
}
fn node_statement(parameter: bool) -> Statement {
    let mut input = AstNode::Match {
        start: NodePattern::new("n", Some("Person".into())),
        links: Vec::new(),
    };
    if parameter {
        input = AstNode::ArgumentEquals {
            input: Box::new(input),
            property: property("n", "name"),
            argument: "name".into(),
        };
    }
    Statement::new(
        returns(input, &[("n", "id", "id"), ("n", "name", "name")]),
        graph(),
    )
}
fn link_statement() -> Statement {
    let input = AstNode::Match {
        start: NodePattern::new("a", None),
        links: vec![LinkPattern {
            variable: Some("r".into()),
            label: Some("KNOWS".into()),
            direction: Direction::Outgoing,
            target: NodePattern::new("b", None),
        }],
    };
    Statement::new(
        returns(
            input,
            &[
                ("r", "id", "id"),
                ("a", "id", "source"),
                ("b", "id", "target"),
            ],
        ),
        graph(),
    )
}
fn node() -> Node {
    let mut node = Node::new(GDSDataFrame::new(DataFrame::empty()));
    node.set_label("Person");
    node
}
fn link() -> Link {
    let mut link = Link::new(GDSDataFrame::new(DataFrame::empty()).lazy());
    link.set_type("DERIVED");
    link
}
fn physical_node(static_: bool) -> PhysicalNode {
    let mut physical = PhysicalNode::new(node());
    physical.set_statement(Some(node_statement(false)));
    physical.set_is_static(static_);
    physical
}
fn physical_link(static_: bool) -> PhysicalLink {
    let mut physical = PhysicalLink::new(link());
    physical.set_statement(Some(link_statement()));
    physical.set_is_static(static_);
    physical
}
fn name_args(name: &str) -> SourceArguments {
    BTreeMap::from([("name".into(), SourceValue::String(name.into()))])
}

#[test]
fn existing_ast_executes_aliased_node_and_link_result_tables_without_a_parser() {
    let nodes = node_statement(false).run(None, None).unwrap();
    assert_eq!(nodes.column_names(), ["id", "name"]);
    assert_eq!(nodes.row_count(), 3);
    let links = link_statement().run(None, None).unwrap();
    assert_eq!(links.column_names(), ["id", "source", "target"]);
    assert_eq!(links.row_count(), 3);
    assert_eq!(
        links.get_column("source").unwrap().str().unwrap().get(0),
        Some("a")
    );
}
#[test]
fn statement_arguments_are_bound_per_execution_and_missing_values_are_refused() {
    let statement = node_statement(true);
    assert!(statement
        .run(None, None)
        .unwrap_err()
        .to_string()
        .contains("missing statement argument"));
    for (name, id) in [("Ada", "a"), ("Ben", "b")] {
        let result = statement.run(Some(&name_args(name)), None).unwrap();
        assert_eq!(result.row_count(), 1);
        assert_eq!(
            result.get_column("id").unwrap().str().unwrap().get(0),
            Some(id)
        );
    }
    let input = AstNode::Match {
        start: NodePattern::new("n", None),
        links: Vec::new(),
    };
    assert!(Statement::new(
        returns(input, &[("n", "id", "same"), ("n", "name", "same")]),
        graph()
    )
    .run(None, None)
    .is_err());
}
#[test]
fn virtual_statement_static_cache_bypass_refresh_and_replacement_follow_fq() {
    let mut virtual_ = VirtualStatement::default();
    virtual_.set_statement(Some(node_statement(false)));
    virtual_.set_is_static(true);
    virtual_.data(None, false, None).unwrap();
    virtual_.data(None, false, None).unwrap();
    assert_eq!(virtual_.execution_count(), 1);
    virtual_
        .data(Some(&SourceArguments::new()), false, None)
        .unwrap();
    assert_eq!(virtual_.execution_count(), 2);
    virtual_.data(None, false, None).unwrap();
    assert_eq!(virtual_.execution_count(), 2); // Empty args did not replace the ordinary cache.
    virtual_.set_refresh_every_ms(Some(0));
    virtual_.data(None, false, None).unwrap();
    virtual_.data(None, false, None).unwrap();
    assert_eq!(virtual_.execution_count(), 4);
    virtual_.set_refresh_every_ms(None);
    virtual_.invalidate_cache();
    virtual_.data(None, false, None).unwrap();
    assert_eq!(virtual_.execution_count(), 5);
    virtual_.set_statement(Some(node_statement(false)));
    virtual_.data(None, false, None).unwrap();
    assert_eq!(virtual_.execution_count(), 6);
    let mut clone = virtual_.clone();
    assert_eq!(clone.execution_count(), 0);
    clone.data(None, false, None).unwrap();
    assert_eq!(clone.execution_count(), 1);
    let signal = CancellationToken::default();
    signal.cancel();
    assert!(matches!(
        virtual_.data(None, false, Some(&signal)),
        Err(SourceError::Cancelled)
    ));
    assert!(matches!(
        virtual_.data(None, true, None),
        Err(SourceError::Unsupported(_))
    ));
    assert!(!virtual_.streamable());
}
#[test]
fn failed_or_argument_bound_executions_do_not_populate_a_static_cache() {
    let mut virtual_ = VirtualStatement::default();
    virtual_.set_statement(Some(node_statement(true)));
    virtual_.set_is_static(true);
    assert!(virtual_.data(None, false, None).is_err());
    assert!(virtual_.data(None, false, None).is_err());
    assert_eq!(virtual_.execution_count(), 2);
    assert_eq!(
        virtual_
            .data(Some(&name_args("Ada")), false, None)
            .unwrap()
            .row_count(),
        1
    );
    assert_eq!(
        virtual_
            .data(Some(&name_args("Ben")), false, None)
            .unwrap()
            .get_column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("b")
    );
    assert!(virtual_.data(None, false, None).is_err());
}
#[test]
fn physical_wrappers_choose_statement_before_provider_and_forward_parameter_requests() {
    let native = Arc::new(super::polars_source::PolarsSourceProvider::new(graph()));
    let mut physical = PhysicalNode::new(node());
    physical.set_provider(Some(native.clone())).unwrap();
    assert!(physical
        .data(None, false, None)
        .unwrap()
        .get_column("label")
        .is_ok());
    physical.set_statement(Some(node_statement(false)));
    assert_eq!(
        physical.data(None, false, None).unwrap().column_names(),
        ["id", "name"]
    );
    physical.set_statement(Some(node_statement(true)));
    assert_eq!(
        physical
            .data(Some(&name_args("Ben")), false, None)
            .unwrap()
            .row_count(),
        1
    );
    physical.set_statement(None);
    assert!(physical
        .data(None, false, None)
        .unwrap()
        .get_column("label")
        .is_ok());
    let mut edge = link();
    edge.set_type("KNOWS");
    let mut physical = PhysicalLink::new(edge);
    physical.set_provider(Some(native)).unwrap();
    assert!(physical
        .data(None, false, None)
        .unwrap()
        .get_column("kind")
        .is_ok());
    physical.set_statement(Some(link_statement()));
    assert_eq!(
        physical.data(None, false, None).unwrap().column_names(),
        ["id", "source", "target"]
    );
}
#[test]
fn statement_source_scan_executes_afresh_pages_results_and_uses_scan_fallback() {
    let physical = physical_node(true);
    physical.data(None, false, None).unwrap();
    let provider = physical.statement_provider();
    assert!(!provider.capabilities().lookup);
    assert!(!provider.capabilities().base.streaming);
    let access = NodeSourceAccess::new(provider.clone()).unwrap();
    let mut context = SourceContext::default();
    let mut request = NodeScanRequest::default();
    request.label = Some("Person".into());
    request.options.page_size = 1;
    let pages: Vec<_> = context
        .scan_nodes(&provider, request.clone())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(pages.len(), 3);
    assert_eq!(
        access
            .lookup(&mut context, &["b".into()], &request, None)
            .unwrap()
            .row_count(),
        1
    );
    assert_eq!(
        physical
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        3
    );
    physical.data(None, false, None).unwrap();
    assert_eq!(
        physical
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        3
    ); // request did not disturb static data cache.
    let mut filtered = PhysicalNode::new(node());
    filtered.set_statement(Some(node_statement(true)));
    let access = NodeSourceAccess::new(filtered.statement_provider()).unwrap();
    request.options.args = Some(name_args("Ada"));
    assert_eq!(
        access
            .scan(&mut context, &request, None)
            .unwrap()
            .get_column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("a")
    );
}
#[test]
fn database_registers_endpoint_scoped_definitions_and_protects_static_replacement() {
    let mut database = Database::default();
    database.add_node(physical_node(true)).unwrap();
    assert!(database.add_node(physical_node(false)).is_err());
    assert!(database.get_node("Person").is_some());
    database
        .get_node("Person")
        .unwrap()
        .data(None, false, None)
        .unwrap();
    database.refresh_node("Person").unwrap();
    database
        .get_node("Person")
        .unwrap()
        .data(None, false, None)
        .unwrap();
    assert_eq!(
        database
            .get_node("Person")
            .unwrap()
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        2
    );
    assert!(database.refresh_node("Missing").is_err());
    database.remove_node("Person").unwrap();
    database.add_node(physical_node(false)).unwrap();
    database.add_link(physical_link(true)).unwrap();
    assert!(database.add_link(physical_link(false)).is_err());
    let mut specific = physical_link(false);
    specific.link_mut().set_source(Some(node()));
    specific.link_mut().set_target(Some(node()));
    database.add_link(specific).unwrap();
    assert_eq!(database.links()["DERIVED"].len(), 2);
    database.remove_link("DERIVED", None, None).unwrap();
    assert!(database
        .get_link("DERIVED", Some("Person"), Some("Person"))
        .is_some());
    database
        .refresh_link("DERIVED", Some("Person"), Some("Person"))
        .unwrap();
    assert!(database.refresh_link("DERIVED", None, None).is_err());
}
#[test]
fn registered_computed_definitions_feed_match_and_materialized_path_frames() {
    let mut database = Database::default();
    database.add_node(physical_node(true)).unwrap();
    database.add_link(physical_link(true)).unwrap();
    let physical_node = database.get_node("Person").unwrap();
    let physical_link = database.get_link("DERIVED", None, None).unwrap();
    let mut resolver = DataResolver::from_definitions(physical_node.clone(), physical_link.clone());
    let mut a = node();
    a.set_identifier("a");
    let mut b = node();
    b.set_identifier("b");
    let mut r = link();
    r.set_identifier("r");
    let mut pattern = Pattern::new();
    pattern.add_element(a).unwrap();
    pattern.add_element(r).unwrap();
    pattern.add_element(b).unwrap();
    let mut patterns = Patterns::new(vec![pattern]);
    patterns.initialize_with_resolver(&mut resolver).unwrap();
    resolver.close().unwrap();
    assert_eq!(
        physical_node
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        1
    );
    assert_eq!(
        physical_link
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        1
    );
    let mut path = Path::from_link(&Link::new(GDSDataFrame::new(DataFrame::empty()).lazy()));
    path.set_patterns(patterns);
    let frames = path.frames().unwrap();
    let mut restored = Path::from_frames(&frames).unwrap();
    let mut count = 0;
    while restored.next_match().unwrap() {
        match &restored.match_value().unwrap()["r"] {
            MatchBinding::Link(link) => assert_eq!(link.kind.as_deref(), Some("DERIVED")),
            _ => unreachable!(),
        }
        count += 1;
    }
    assert_eq!(count, 3);
    // A new query cache can reuse the definition's explicit static cache.
    let mut another = DataResolver::from_definitions(physical_node.clone(), physical_link);
    another.get_node_data().unwrap();
    assert_eq!(
        physical_node
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        1
    );
}

#[test]
fn compute_runner_executes_the_same_ast_and_rebinds_arguments_without_stale_results() {
    use super::compute::Runner;
    let mut runner = Runner::new(node_statement(true), Some(name_args("Ada")));
    assert!(runner.results().is_none());
    assert!(runner.plan().is_none());
    runner.run().unwrap();
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("a")
    );
    assert!(runner.plan().unwrap().kinds().contains(&"Select"));
    runner.set_args(Some(name_args("Ben")));
    assert!(runner.results().is_none());
    runner.run().unwrap();
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("b")
    );
    runner.set_args(None);
    assert!(runner.run().is_err());
    assert!(runner.results().is_none());
}
#[test]
fn compute_runner_cancellation_clears_previous_output_and_requires_a_successful_run() {
    use super::compute::Runner;
    let mut runner = Runner::new(node_statement(false), None);
    runner.run().unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 3);
    runner.signal().cancel();
    assert!(matches!(runner.run(), Err(SourceError::Cancelled)));
    assert!(runner.results().is_none());
    assert!(runner.into_results().is_err());
    assert!(Runner::new(node_statement(false), None)
        .into_results()
        .is_err());
    let signal = CancellationToken::default();
    let mut runner = Runner::new(node_statement(false), None).with_signal(signal.clone());
    signal.cancel();
    assert!(matches!(runner.run(), Err(SourceError::Cancelled)));
}

fn load_statement(name: &str) -> Statement {
    Statement::new(
        returns(
            AstNode::LoadBinding {
                name: name.into(),
                variable: "row".into(),
            },
            &[("row", "id", "id"), ("row", "name", "name")],
        ),
        graph(),
    )
}
#[test]
fn runner_loads_a_record_binding_without_a_parser_and_sees_replacements_on_rerun() {
    use super::{bindings::Bindings, compute::Runner};
    let mut bindings = Bindings::default();
    bindings
        .set("people", node_statement(false).run(None, None).unwrap())
        .unwrap();
    let mut runner = Runner::new(load_statement("people"), None);
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 3);
    let replacement = node_statement(true)
        .run(Some(&name_args("Ben")), None)
        .unwrap();
    bindings.set("people", replacement).unwrap();
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("b")
    );
    assert!(runner
        .run()
        .unwrap_err()
        .to_string()
        .contains("not defined"));
    assert!(runner.results().is_none());
}
#[test]
fn runner_refreshes_invalidated_bindings_before_loading_and_follows_dependencies() {
    use super::{bindings::Bindings, compute::Runner};
    let mut bindings = Bindings::default();
    let seed = node_statement(true)
        .run(Some(&name_args("Ada")), None)
        .unwrap();
    bindings.set("source", seed.clone()).unwrap();
    bindings
        .register_refreshable("derived", seed, load_statement("source"), 100_000)
        .unwrap();
    let replacement = node_statement(true)
        .run(Some(&name_args("Cy")), None)
        .unwrap();
    bindings.set("source", replacement).unwrap();
    let mut runner = Runner::new(load_statement("derived"), None);
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("a")
    ); // fresh cached LET
    bindings.invalidate("derived");
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("id")
            .unwrap()
            .str()
            .unwrap()
            .get(0),
        Some("c")
    );
}
#[test]
fn real_ast_binding_cycles_are_refused_and_failed_refresh_guards_recover() {
    use super::{bindings::Bindings, compute::Runner};
    let mut bindings = Bindings::default();
    let seed = node_statement(false).run(None, None).unwrap();
    bindings
        .register_refreshable("a", seed.clone(), load_statement("b"), 0)
        .unwrap();
    bindings
        .register_refreshable("b", seed.clone(), load_statement("a"), 0)
        .unwrap();
    let mut runner = Runner::new(load_statement("a"), None);
    for _ in 0..2 {
        assert!(runner
            .run_with_bindings(&mut bindings)
            .unwrap_err()
            .to_string()
            .contains("Cyclic refreshable"));
        assert!(runner.results().is_none());
    }
    bindings.delete("b");
    bindings.set("b", seed).unwrap();
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 3);
}
#[test]
fn load_argument_filter_uses_record_columns_and_does_not_treat_rows_as_graph_nodes() {
    use super::{bindings::Bindings, compute::Runner};
    let mut bindings = Bindings::default();
    bindings
        .set("people", node_statement(false).run(None, None).unwrap())
        .unwrap();
    let loaded = AstNode::LoadBinding {
        name: "people".into(),
        variable: "p".into(),
    };
    let filtered = AstNode::ArgumentEquals {
        input: Box::new(loaded.clone()),
        property: property("p", "name"),
        argument: "name".into(),
    };
    let mut runner = Runner::new(
        Statement::new(returns(filtered, &[("p", "id", "id")]), graph()),
        Some(name_args("Ada")),
    );
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    let invalid = AstNode::OptionalLink {
        input: Box::new(loaded),
        source: "p".into(),
        target: "p".into(),
        variable: "r".into(),
        kind: None,
    };
    let mut runner = Runner::new(
        Statement::new(returns(invalid, &[("p", "id", "id")]), graph()),
        None,
    );
    assert!(runner
        .run_with_bindings(&mut bindings)
        .unwrap_err()
        .to_string()
        .contains("optional endpoints must name nodes"));
}
#[test]
fn json_binding_loads_and_cancellation_prevents_refresh() {
    use super::{bindings::Bindings, compute::Runner};
    let mut bindings = Bindings::default();
    bindings
        .set("people", serde_json::json!([{"id":"a","name":"Ada"}]))
        .unwrap();
    let mut runner = Runner::new(load_statement("people"), None);
    runner.run_with_bindings(&mut bindings).unwrap();
    assert_eq!(runner.results().unwrap().row_count(), 1);
    bindings.delete("people");
    let seed = node_statement(false).run(None, None).unwrap();
    bindings
        .register_refreshable("people", seed, node_statement(false), 0)
        .unwrap();
    bindings.invalidate("people");
    runner.cancel();
    assert!(matches!(
        runner.run_with_bindings(&mut bindings),
        Err(SourceError::Cancelled)
    ));
    assert!(!bindings.get_entry("people").unwrap().primed);
}

#[test]
fn catalog_selects_virtual_or_bound_graph_and_caches_by_origin() {
    use super::default_graph::DefaultGraph;
    let mut db = Database::default();
    for name in ["default", "corpus"] {
        db.bind_graph(name, Some(DefaultGraph::new(name, graph()).unwrap()))
            .unwrap();
    }
    db.add_node(physical_node(false)).unwrap();
    let definition = db.get_node("Person").unwrap();
    let mut resolver = DataResolver::from_database(&db);
    db.remove_node("Person");
    let mut n = node();
    for (graph, expected) in [
        (None, "virtual"),
        (Some("corpus"), "corpus"),
        (Some("default"), "default"),
        (None, "virtual"),
    ] {
        n.set_graph(graph.map(str::to_owned));
        let mut data = resolver.resolve_node(Some(&n), None).unwrap();
        assert!(data.find("a", 0));
        assert_eq!(data.current(0).unwrap().namespace(), expected);
    }
    assert_eq!(
        definition
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        1
    );
    assert_eq!(resolver.source_context().stats().scans, 2);
    let all = resolver.get_node_data().unwrap();
    assert_eq!(all.records().row_count(), 9);
    assert_eq!(
        all.records()
            .dataframe()
            .column("_graph")
            .unwrap()
            .null_count(),
        3
    );
    assert_eq!(resolver.source_context().stats().scans, 2);
    let mut next = DataResolver::from_database(&db);
    let mut fallback = next.resolve_node(Some(&node()), None).unwrap();
    assert!(fallback.next(0));
    assert_eq!(fallback.current(0).unwrap().namespace(), "default");
    n.set_graph(Some("unknown".into()));
    assert!(resolver
        .resolve_node(Some(&n), None)
        .err()
        .unwrap()
        .to_string()
        .contains("Graph unknown is not bound"));
    resolver.close().unwrap();
    assert!(resolver.get_node_data().is_err());
}

#[test]
fn catalog_paths_do_not_join_equal_ids_across_graphs() {
    use super::default_graph::DefaultGraph;
    let mut db = Database::default();
    for name in ["default", "corpus"] {
        db.bind_graph(name, Some(DefaultGraph::new(name, graph()).unwrap()))
            .unwrap();
    }
    let mut resolver = DataResolver::from_database(&db);
    for (edge_origin, end_origin, count) in [
        ("corpus", "corpus", 3),
        ("default", "corpus", 0),
        ("corpus", "default", 0),
    ] {
        let mut a = node();
        a.set_identifier("a");
        a.set_graph(Some("corpus".into()));
        let mut b = node();
        b.set_identifier("b");
        b.set_graph(Some(end_origin.into()));
        let mut r = link();
        r.set_type("KNOWS");
        r.set_graph(Some(edge_origin.into()));
        let mut pattern = Pattern::new();
        pattern.add_element(a).unwrap();
        pattern.add_element(r).unwrap();
        pattern.add_element(b).unwrap();
        pattern.fetch_data_with(&mut resolver).unwrap();
        let mut matches = 0;
        while pattern.next().unwrap() {
            assert_eq!(pattern.bindings()["a"].namespace(), "corpus");
            assert_eq!(pattern.bindings()["b"].namespace(), "corpus");
            matches += 1;
        }
        assert_eq!(matches, count);
    }
    assert_eq!(resolver.source_context().stats().scans, 4);
}

#[test]
fn catalog_keeps_qualified_link_definitions_and_reverses_incoming_endpoints() {
    use super::default_graph::DefaultGraph;
    let mut db = Database::default();
    for name in ["one", "two"] {
        db.bind_graph(name, Some(DefaultGraph::new(name, graph()).unwrap()))
            .unwrap();
        let mut from = node();
        from.set_graph(Some(name.into()));
        let mut to = node();
        to.set_label("Token");
        let mut definition = physical_link(false);
        definition.link_mut().set_source(Some(from));
        definition.link_mut().set_target(Some(to));
        db.add_link(definition).unwrap();
    }
    assert_eq!(db.links()["DERIVED"].len(), 2);
    assert!(db
        .get_link("DERIVED", Some("one.Person"), Some("Token"))
        .is_some());
    let mut resolver = DataResolver::from_database(&db);
    let mut relation = link();
    relation.set_direction(Direction::Incoming);
    let mut token = node();
    token.set_label("Token");
    let person = node();
    assert!(resolver
        .resolve_link(Some(&relation), Some(&person), Some(&token), None)
        .is_err());
    let mut data = resolver
        .resolve_link(Some(&relation), Some(&token), Some(&person), None)
        .unwrap();
    assert_eq!(data.records().row_count(), 6);
    let mut origins = Vec::new();
    while data.next(0) {
        let row = data.current(0).unwrap();
        assert_eq!(row.endpoint_namespace(Direction::Incoming, true), "virtual");
        origins.push(
            row.endpoint_namespace(Direction::Incoming, false)
                .to_owned(),
        );
    }
    assert_eq!(origins, ["one", "one", "one", "two", "two", "two"]);
}

#[test]
fn pattern_properties_reach_virtual_nodes_before_traversal_and_bypass_both_caches() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::gql_trim;
    let mut db = Database::default();
    let mut definition = physical_node(true);
    definition.set_statement(Some(node_statement(true)));
    db.add_node(definition).unwrap();
    let mut resolver = DataResolver::from_database(&db);
    for (name, id) in [(" Ada ", "a"), (" Ben ", "b"), (" Ada ", "a")] {
        let mut n = node();
        n.set_identifier("person");
        n.set_property("name", gql_trim(lit(name)));
        let mut pattern = Pattern::new();
        pattern.add_element(n).unwrap();
        pattern.fetch_data_with(&mut resolver).unwrap();
        let data = pattern.start_node().unwrap().get_data().unwrap();
        assert_eq!(data.records().row_count(), 1);
        assert!(pattern.next().unwrap());
        assert_eq!(pattern.bindings()["person"].id().unwrap(), id);
        assert!(!pattern.next().unwrap());
    }
    assert_eq!(
        db.get_node("Person")
            .unwrap()
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        3
    );
}

#[test]
fn virtual_link_property_filters_the_definition_before_path_matching() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_arg, gql_col, gql_to_lower, matching, node as vertex, outgoing,
    };
    let query = matching(vertex("a"), [outgoing("r", vertex("b"))])
        .where_expr(gql_col("r", "id").eq(gql_arg("id")));
    let query = crate::gql_return!(query; id = gql_col("r","id"), source = gql_col("a","id"), target = gql_col("b","id"));
    let mut definition = physical_link(true);
    definition.link_mut().set_source(Some(node()));
    definition.link_mut().set_target(Some(node()));
    definition.set_statement(Some(Statement::new(query, graph())));
    let mut db = Database::default();
    db.add_link(definition).unwrap();
    db.add_node(physical_node(false)).unwrap();
    let mut resolver = DataResolver::from_database(&db);
    for (id, expected) in [("AB2", "b"), ("BC", "c")] {
        let mut edge = link();
        edge.set_property("id", gql_to_lower(lit(id)));
        let mut last = node();
        last.set_identifier("end");
        let mut pattern = Pattern::new();
        pattern.add_element(node()).unwrap();
        pattern.add_element(edge).unwrap();
        pattern.add_element(last).unwrap();
        pattern.fetch_data_with(&mut resolver).unwrap();
        assert!(pattern.next().unwrap());
        assert_eq!(pattern.bindings()["end"].id().unwrap(), expected);
        assert!(!pattern.next().unwrap());
    }
}

#[test]
fn property_pass_down_preserves_unparameterized_cache_and_local_checks() {
    use crate::collections::dataframe::{lit, pl::NULL};
    use crate::collections::dataset::dsl::functions::graph::gql_col;
    let mut db = Database::default();
    db.add_node(physical_node(true)).unwrap();
    let definition = db.get_node("Person").unwrap();
    let calls = || {
        definition
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count()
    };
    let mut resolver = DataResolver::from_database(&db);
    assert_eq!(resolver.get_node_data().unwrap().records().row_count(), 3);
    let mut n = node();
    n.set_property("name", lit("absent"));
    let mut pattern = Pattern::new();
    pattern.add_element(n).unwrap();
    pattern.fetch_data_with(&mut resolver).unwrap();
    assert_eq!(calls(), 2);
    // The definition ignores arguments. The Component must still reject every row.
    assert!(!pattern.next().unwrap());
    let mut wildcard = node();
    wildcard.set_labels(vec![]);
    wildcard.set_property("name", lit("Ada"));
    resolver.resolve_node(Some(&wildcard), None).unwrap();
    resolver.resolve_node(Some(&node()), None).unwrap();
    assert_eq!(calls(), 2);
    for invalid in [
        lit(NULL),
        gql_col("p", "name"),
        lit(9_007_199_254_740_993i64),
    ] {
        let mut bad = node();
        bad.set_property("name", invalid);
        let error = resolver.resolve_node(Some(&bad), None).err().unwrap();
        assert!(
            error.to_string().contains("virtual property `name`"),
            "{error}"
        );
        assert_eq!(calls(), 2);
    }
}

#[test]
fn explicitly_selected_definitions_evaluate_properties_with_supplied_arguments() {
    use crate::collections::dataset::dsl::functions::graph::{gql_arg, gql_trim};
    let mut definition = physical_node(false);
    definition.set_statement(Some(node_statement(true)));
    let mut resolver =
        DataResolver::from_definitions(Arc::new(definition), Arc::new(physical_link(false)));
    let mut n = node();
    n.set_property("name", gql_trim(gql_arg("requested")));
    let args = [("requested".into(), SourceValue::String(" Cy ".into()))].into();
    let mut data = resolver.resolve_node(Some(&n), Some(&args)).unwrap();
    assert!(data.find("c", 0));
    assert_eq!(data.records().row_count(), 1);
}

#[test]
fn traced_path_keeps_virtual_endpoints_and_parallel_link_sources_after_close() {
    use crate::collections::dataset::path::pattern::PatternItem;
    let nodes = Arc::new(physical_node(true));
    let links = Arc::new(physical_link(true));
    let mut resolver = DataResolver::from_definitions(nodes.clone(), links.clone());
    let mut plain = resolver.get_node_data().unwrap();
    assert!(plain.next(0));
    assert!(plain.current(0).unwrap().provenance().is_none());
    resolver.get_link_data().unwrap();
    let mut resolver = resolver.with_provenance();
    let mut pattern = Pattern::new();
    pattern.add_element(node()).unwrap();
    pattern.add_element(link()).unwrap();
    pattern.add_element(node()).unwrap();
    pattern.fetch_data_with(&mut resolver).unwrap();
    resolver.close().unwrap();
    let mut seen = Vec::new();
    while pattern.next().unwrap() {
        for item in pattern.values() {
            match item {
                PatternItem::Node(value) => {
                    let row = value.provenance().unwrap();
                    assert_eq!(row.nodes[0].id.as_deref(), Some(value.id().unwrap()));
                }
                PatternItem::Link(edge) => {
                    let row = edge.record.provenance().unwrap();
                    seen.push(row.links[0].id.clone().unwrap());
                }
            }
        }
    }
    assert_eq!(seen, ["ab1", "ab2", "bc"]);
    let mut plain = DataResolver::from_definitions(nodes.clone(), links.clone());
    plain.get_node_data().unwrap();
    plain.get_link_data().unwrap();
    // Ordinary static snapshots survive both endpoint reads and the Link read.
    assert_eq!(
        nodes.virtual_statement().lock().unwrap().execution_count(),
        3
    );
    assert_eq!(
        links.virtual_statement().lock().unwrap().execution_count(),
        2
    );
}

#[test]
fn catalog_provenance_follows_occurrences_across_duplicate_ids_and_plain_graph_rows() {
    use super::default_graph::DefaultGraph;
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{gql_col, matching, node as vertex};
    let query = matching(vertex("n"), []);
    let query = crate::gql_return!(query; id = lit("a"), name = gql_col("n","name"));
    let mut definition = physical_node(true);
    definition.set_statement(Some(Statement::new(query, graph())));
    let mut db = Database::default();
    db.add_node(definition).unwrap();
    db.bind_graph(
        "corpus",
        Some(DefaultGraph::new("corpus", graph()).unwrap()),
    )
    .unwrap();
    let mut resolver = DataResolver::from_database(&db).with_provenance();
    let mut data = resolver.get_node_data().unwrap();
    for expected in ["a", "b", "c"] {
        assert!(data.find("a", 0));
        let row = data.current(0).unwrap();
        assert_eq!(
            row.provenance().unwrap().nodes[0].id.as_deref(),
            Some(expected)
        );
    }
    assert!(data.find("a", 0));
    let plain = data.current(0).unwrap();
    assert_eq!(plain.namespace(), "corpus");
    assert!(plain.provenance().is_none());
}

#[test]
fn caller_arguments_rebind_a_path_without_overwriting_the_authored_constraints() {
    use crate::collections::dataset::dsl::functions::graph::{gql_arg, gql_to_lower, gql_trim};
    let mut first = node();
    first.set_identifier("first");
    first.set_property("name", gql_trim(gql_arg("name")));
    let mut edge = link();
    edge.set_property("id", gql_to_lower(gql_arg("edge")));
    let mut last = node();
    last.set_identity(Some(gql_arg("target")));
    let mut pattern = Pattern::new();
    pattern.add_element(first).unwrap();
    pattern.add_element(edge).unwrap();
    pattern.add_element(last).unwrap();
    // Both definitions ignore arguments. Local constraints must still hold.
    let nodes = physical_node(true);
    let mut resolver =
        DataResolver::from_definitions(Arc::new(nodes), Arc::new(physical_link(true)))
            .with_provenance();
    for (name, edge, target, expected) in [
        (" Ada ", "AB2", "b", Some("a")),
        (" Ben ", "BC", "c", Some("b")),
        (" Ada ", "BC", "c", None),
        (" Ada ", "AB1", "c", None),
        (" Ada ", "AB1", "b", Some("a")),
    ] {
        let mut args = name_args(name);
        args.insert("edge".into(), SourceValue::String(edge.into()));
        args.insert("target".into(), SourceValue::String(target.into()));
        pattern
            .fetch_data_with_args(&mut resolver, Some(&args))
            .unwrap();
        for _ in 0..2 {
            assert_eq!(pattern.next().unwrap(), expected.is_some());
            if let Some(id) = expected {
                let bindings = pattern.bindings();
                assert_eq!(
                    bindings["first"].provenance().unwrap().nodes[0]
                        .id
                        .as_deref(),
                    Some(id)
                );
                assert!(!pattern.next().unwrap());
            }
            pattern.reset();
        }
    }
}

#[test]
fn patterns_preflight_caller_scope_and_keep_property_overrides_local() {
    use crate::collections::dataset::dsl::functions::graph::{gql_arg, gql_trim};
    let mut definition = physical_node(true);
    definition.set_statement(Some(node_statement(true)));
    let mut db = Database::default();
    db.add_node(definition).unwrap();
    let definition = db.get_node("Person").unwrap();
    let calls = || {
        definition
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count()
    };
    let mut resolver = DataResolver::from_database(&db);
    let mut left = node();
    left.set_identifier("left");
    left.set_property("name", gql_trim(gql_arg("other")));
    let mut right = node();
    right.set_identifier("right");
    right.set_identity(Some(gql_arg("required")));
    let mut a = Pattern::new();
    a.add_element(left).unwrap();
    let mut b = Pattern::new();
    b.add_element(right).unwrap();
    let mut patterns = Patterns::new(vec![a, b]);
    let mut args = name_args("Ben");
    args.insert("other".into(), SourceValue::String(" Ada ".into()));
    for run in 0..2 {
        let err = patterns
            .initialize_with_args(&mut resolver, Some(&args))
            .unwrap_err();
        assert!(err.to_string().contains("required"));
        assert_eq!(calls(), run * 2);
        assert!(!patterns.next().unwrap());
        patterns.reset();
        assert!(!patterns.next().unwrap());
        args.insert("required".into(), SourceValue::String("b".into()));
        patterns
            .initialize_with_args(&mut resolver, Some(&args))
            .unwrap();
        assert!(patterns.next().unwrap());
        assert_eq!(patterns.patterns()[0].bindings()["left"].id().unwrap(), "a");
        assert_eq!(
            patterns.patterns()[1].bindings()["right"].id().unwrap(),
            "b"
        );
        assert!(!patterns.next().unwrap());
        args.remove("required");
    }
}

#[test]
fn path_stages_argument_changes_and_preserves_the_last_match_on_failure() {
    use crate::collections::dataset::dsl::functions::graph::gql_arg;
    let mut person = node();
    person.set_identifier("p");
    person.set_property("name", gql_arg("name"));
    let mut pattern = Pattern::new();
    pattern.add_element(person).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern);
    let mut resolver = DataResolver::new(&graph());
    for (name, id) in [("Ada", "a"), ("Cy", "c")] {
        path.initialize_patterns_with_args(&mut resolver, Some(&name_args(name)))
            .unwrap();
        assert!(path.next_match().unwrap());
        assert!(path
            .initialize_patterns_with_resolver(&mut resolver)
            .is_err());
        let MatchBinding::Node(bound) = &path.match_value().unwrap()["p"] else {
            panic!("expected a Node")
        };
        assert_eq!(bound.id().unwrap(), id);
        assert!(!path.next_match().unwrap());
    }
}

#[test]
fn correlated_node_reads_are_independent_and_optional_nulls_skip_the_definition() {
    use crate::collections::dataset::{
        dsl::functions::graph::{gql_arg, gql_col, gql_trim},
        path::match_operation::MatchRow,
    };
    let mut db = Database::default();
    let mut definition = physical_node(true);
    definition.set_statement(Some(node_statement(true)));
    db.add_node(definition).unwrap();
    let definition = db.get_node("Person").unwrap();
    let mut resolver = DataResolver::from_database(&db).with_provenance();
    let mut data = DataResolver::new(&graph()).get_node_data().unwrap();
    let mut input = |id: &str| {
        assert!(data.find(id, 0));
        MatchRow::from([("prior".into(), MatchBinding::Node(data.current(0).unwrap()))])
    };
    let mut person = node();
    person.set_identifier("hit");
    person.set_property(
        "name",
        gql_trim(gql_col("prior", "name") + gql_arg("suffix")),
    );
    let mut pattern = Pattern::new();
    pattern.add_element(person).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern);
    path.set_optional_match(true);
    let args = SourceArguments::from([("suffix".into(), SourceValue::String(" ".into()))]);
    assert!(path
        .matches_for_input(MatchRow::new(), &mut resolver, Some(&args))
        .is_err());
    let null = MatchRow::from([("prior".into(), MatchBinding::Null)]);
    let rows = path
        .matches_for_input(null, &mut resolver, Some(&args))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert!(matches!(rows[0]["hit"], MatchBinding::Null));
    let a = path
        .matches_for_input(input("a"), &mut resolver, Some(&args))
        .unwrap();
    let b = path
        .matches_for_input(input("b"), &mut resolver, Some(&args))
        .unwrap();
    resolver.close().unwrap();
    assert_eq!(
        definition
            .virtual_statement()
            .lock()
            .unwrap()
            .execution_count(),
        2
    );
    for (mut cursor, expected) in [(b, "b"), (a, "a")] {
        let row = cursor.next().unwrap().unwrap();
        for key in ["hit", "prior"] {
            let MatchBinding::Node(value) = &row[key] else {
                panic!("expected Node")
            };
            assert_eq!(value.id().unwrap(), expected);
            if key == "hit" {
                assert_eq!(
                    value.provenance().unwrap().nodes[0].id.as_deref(),
                    Some(expected)
                );
            }
        }
        assert!(cursor.next().is_none());
    }
}

#[test]
fn prior_link_properties_select_a_virtual_link_and_constrain_its_target() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_arg, gql_col, matching, node as vertex, outgoing,
    };
    let mut first = Path::from_graph(graph());
    let mut prior = Pattern::new();
    let mut edge = link();
    edge.set_type("KNOWS");
    edge.set_identifier("prior");
    prior.add_element(node()).unwrap();
    prior.add_element(edge).unwrap();
    prior.add_element(node()).unwrap();
    first.add_pattern(prior);
    let query = matching(vertex("a"), [outgoing("r", vertex("b"))])
        .where_expr(gql_col("r", "id").eq(gql_arg("id")));
    let query = crate::gql_return!(query; id=gql_col("r","id"),source=gql_col("a","id"),target=gql_col("b","id"));
    let mut definition = physical_link(true);
    definition.set_statement(Some(Statement::new(query, graph())));
    let mut resolver =
        DataResolver::from_definitions(Arc::new(physical_node(true)), Arc::new(definition))
            .with_provenance();
    let mut pattern = Pattern::new();
    let mut edge = link();
    edge.set_identifier("derived");
    edge.set_property("id", gql_col("prior", "id"));
    let mut target = node();
    target.set_identity(Some(gql_col("prior", "target")));
    pattern.add_element(node()).unwrap();
    pattern.add_element(edge).unwrap();
    pattern.add_element(target).unwrap();
    let mut second = Path::from_graph(graph());
    second.add_pattern(pattern);
    let mut ids = vec![];
    while first.next_match().unwrap() {
        let mut cursor = second
            .matches_for_input(first.match_value().unwrap().clone(), &mut resolver, None)
            .unwrap();
        let row = cursor.next().unwrap().unwrap();
        let MatchBinding::Link(value) = &row["derived"] else {
            panic!("expected Link")
        };
        ids.push(
            value.record.provenance().unwrap().links[0]
                .id
                .clone()
                .unwrap(),
        );
        assert!(cursor.next().is_none());
    }
    assert_eq!(ids, ["ab1", "ab2", "bc"]);
}

#[test]
fn one_match_reads_links_per_anchor_and_targets_per_candidate() {
    use crate::collections::dataset::dsl::functions::graph::{
        gql_arg, gql_col, matching, node as vertex, outgoing,
    };
    let query = matching(vertex("a"), [outgoing("r", vertex("b"))])
        .where_expr(gql_col("a", "id").eq(gql_arg("source")));
    let query = crate::gql_return!(query; id=gql_col("r","id"),source=gql_col("a","id"),target=gql_col("b","id"));
    let mut definition = physical_link(true);
    definition.set_statement(Some(Statement::new(query, graph())));
    let links = Arc::new(definition);
    let nodes = Arc::new(physical_node(true));
    let reads = || {
        (
            nodes.virtual_statement().lock().unwrap().execution_count(),
            links.virtual_statement().lock().unwrap().execution_count(),
        )
    };
    let mut resolver =
        DataResolver::from_definitions(nodes.clone(), links.clone()).with_provenance();
    let mut start = node();
    start.set_identifier("a");
    let mut edge = link();
    edge.set_identifier("r");
    edge.set_property("source", gql_col("a", "id"));
    let mut end = node();
    end.set_identifier("b");
    end.set_property("id", gql_col("r", "target"));
    let mut pattern = Pattern::new();
    pattern.add_element(start).unwrap();
    pattern.add_element(edge).unwrap();
    pattern.add_element(end).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern);
    let mut cursor = path.matches_with_resolver(&mut resolver, None).unwrap();
    assert_eq!(reads(), (1, 0));
    let mut seen = Vec::new();
    for expected in [(2, 1), (3, 1), (4, 2)] {
        let row = cursor.next().unwrap().unwrap();
        assert_eq!(reads(), expected);
        let MatchBinding::Link(r) = &row["r"] else {
            panic!()
        };
        let MatchBinding::Node(b) = &row["b"] else {
            panic!()
        };
        seen.push((
            r.record.provenance().unwrap().links[0].id.clone().unwrap(),
            b.provenance().unwrap().nodes[0].id.clone().unwrap(),
        ));
    }
    assert!(cursor.next().is_none());
    assert_eq!(reads(), (4, 3));
    assert_eq!(
        seen,
        vec![
            ("ab1".to_owned(), "b".to_owned()),
            ("ab2".to_owned(), "b".to_owned()),
            ("bc".to_owned(), "c".to_owned())
        ]
    );
    drop(cursor);
    let signal = resolver.source_context().signal();
    let mut cursor = path.matches_with_resolver(&mut resolver, None).unwrap();
    assert!(cursor.next().unwrap().is_ok());
    signal.cancel();
    assert!(cursor.next().unwrap().is_err());
    assert!(cursor.next().is_none());
}

#[test]
fn one_match_preflights_dependencies_and_rebinds_sibling_patterns() {
    use crate::collections::dataset::dsl::functions::graph::gql_col;
    let nodes = Arc::new(physical_node(true));
    let mut resolver = DataResolver::from_definitions(nodes.clone(), Arc::new(physical_link(true)));
    let mut first = Pattern::new();
    let mut a = node();
    a.set_identifier("a");
    first.add_element(a).unwrap();
    let mut second = Pattern::new();
    let mut b = node();
    b.set_identifier("b");
    b.set_property("name", gql_col("a", "name"));
    second.add_element(b).unwrap();
    let mut path = Path::from_graph(graph());
    path.set_patterns(Patterns::new(vec![second.clone(), first.clone()]));
    let err = path
        .matches_with_resolver(&mut resolver, None)
        .err()
        .unwrap();
    assert!(err.to_string().contains("a.name"));
    assert_eq!(
        nodes.virtual_statement().lock().unwrap().execution_count(),
        0
    );
    path.set_patterns(Patterns::new(vec![first, second]));
    let rows = path
        .matches_with_resolver(&mut resolver, None)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 3);
    for row in rows {
        let (MatchBinding::Node(a), MatchBinding::Node(b)) = (&row["a"], &row["b"]) else {
            panic!()
        };
        assert_eq!(a.id().unwrap(), b.id().unwrap());
    }
}
