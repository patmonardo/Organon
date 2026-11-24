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
fn unsupported_json_binding_loads_fail_explicitly_and_cancellation_prevents_refresh() {
    use super::{bindings::Bindings, compute::Runner};
    let mut bindings = Bindings::default();
    bindings
        .set("people", serde_json::json!([{"id":"a","name":"Ada"}]))
        .unwrap();
    let mut runner = Runner::new(load_statement("people"), None);
    assert!(matches!(
        runner.run_with_bindings(&mut bindings),
        Err(SourceError::Unsupported(_))
    ));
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
