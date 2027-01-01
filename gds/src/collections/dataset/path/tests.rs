use super::{
    component::Path,
    pattern::{Pattern, PatternItem},
    patterns::Patterns,
};
use crate::collections::dataframe::{
    col, lit,
    pl::{DataFrame, NamedFrom, Series},
    GDSDataFrame,
};
use crate::collections::dataset::{
    base_frame::{
        gql_ir::Direction,
        graph_source::{GraphSources, LinkSource, NodeSource},
    },
    core::{
        frame::{Concept, ConceptDriver, ConceptFrames},
        table::Table,
    },
    link::{component::Link, hops::Hops, scope::LinkScope},
    node::component::Node,
};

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
                Series::new("weight".into(), [1_i64, 2, 3]).into(),
            ],
        )
        .unwrap(),
    );
    GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    )
}
fn node(identifier: &str, id: Option<&str>) -> Node {
    let mut node = Node::new(GDSDataFrame::new(DataFrame::empty()));
    node.set_identifier(identifier);
    node.set_label("Person");
    if let Some(id) = id {
        node.set_identity(Some(lit(id.to_owned())));
    }
    node
}
fn link(direction: Direction) -> Link {
    let mut link = Link::new(GDSDataFrame::new(DataFrame::empty()).lazy());
    link.set_type("KNOWS");
    link.set_direction(direction);
    link
}
fn pattern(start: &str, end: &str, direction: Direction) -> Pattern {
    let mut pattern = Pattern::new();
    pattern.add_element(node(start, Some("a"))).unwrap();
    pattern.add_element(link(direction)).unwrap();
    pattern.add_element(node(end, None)).unwrap();
    pattern
}
fn node_ids(pattern: &super::pattern::PatternValue) -> Vec<String> {
    pattern
        .nodes()
        .map(|node| node.id().unwrap().to_owned())
        .collect()
}

#[test]
fn definition_view_preserves_order_and_does_not_consume_the_match_cursor() {
    use crate::collections::dataset::dsl::functions::graph::{
        matching, node as query_node, outgoing,
    };
    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern("start", "end", Direction::Outgoing));
    assert!(path.next_match().unwrap());
    let frames = path.frames().unwrap();
    let fingerprint = frames.fingerprint();
    let definition = <Path as ConceptDriver>::graph_sources(&frames, "definition")
        .unwrap()
        .collect_graph()
        .unwrap();
    assert!(definition.nodes().row_count() > 3);
    let query = crate::gql_return!(matching(query_node("a"), [
        outgoing("r", query_node("b")).with_type("NEXT"),
    ]); a.position as before, b.position as after);
    let result = frames.query::<Path>("definition", query, None).unwrap();
    let rows =
        crate::collections::dataset::core::table::Rows::of("path", "result", result.dataframe());
    assert_eq!(rows.u64("before").unwrap(), [0, 1]);
    assert_eq!(rows.u64("after").unwrap(), [1, 2]);
    assert_eq!(frames.fingerprint(), fingerprint);
    assert!(path.next_match().unwrap());
    assert!(!path.next_match().unwrap());
    let mut restored = Path::from_frames(&frames).unwrap();
    let mut count = 0;
    while restored.next_match().unwrap() {
        count += 1;
    }
    assert_eq!(count, 2);
}

#[test]
fn definition_view_retains_occurrences_types_hops_and_constraint_names() {
    use crate::collections::dataset::dsl::functions::graph::{
        matching, node as query_node, outgoing,
    };
    let mut path = Path::from_graph(graph());
    let mut chain = Pattern::new();
    let mut start = node("repeated", None);
    start.set_property("name", lit("Ada"));
    assert!(start.conceive().pattern.properties.contains_key("name"));
    chain.add_element(start.clone()).unwrap();
    let mut edge = link(Direction::Incoming);
    edge.set_hops(Hops { min: 2, max: -1 });
    assert_eq!(edge.conceive().hops.min, 2);
    assert_eq!(edge.conceive().types, ["KNOWS"]);
    chain.add_element(edge).unwrap();
    chain.add_element(start).unwrap();
    path.add_pattern(chain);
    path.set_optional_match(true);
    let frames = path.frames().unwrap();
    let query =
        crate::gql_return!(matching(query_node("n").with_label("NodePattern"), []); n.name as name);
    assert_eq!(
        frames
            .query::<Path>("definition", query, None)
            .unwrap()
            .row_count(),
        2
    );
    let query = crate::gql_return!(matching(query_node("l").with_label("LinkPattern"), [
        outgoing("r", query_node("t").with_label("LinkType")).with_type("HAS_TYPE"),
    ]); l.direction as direction, l.min as min, l.max as max, t.name as kind);
    let result = frames
        .query::<Path>("definition", query.clone(), None)
        .unwrap();
    let rows =
        crate::collections::dataset::core::table::Rows::of("path", "result", result.dataframe());
    assert_eq!(rows.text("direction").unwrap(), ["incoming"]);
    assert_eq!(rows.u64("min").unwrap(), [2]);
    assert_eq!(rows.opt_i64("max").unwrap(), [Some(-1)]);
    assert_eq!(rows.text("kind").unwrap(), ["KNOWS"]);
    assert!(frames
        .query::<Path>("unknown", query.clone(), None)
        .is_err());
    let malformed = frames.replacing(
        "pattern_0_elements",
        Table::new("path")
            .u64("position", vec![0, 2, 1])
            .text("kind", ["node", "link", "node"])
            .build()
            .unwrap(),
    );
    assert!(malformed.query::<Path>("definition", query, None).is_err());
    let query = crate::gql_return!(matching(query_node("p").with_label("PropertyConstraint"), []); p.name as name);
    assert_eq!(
        frames
            .query::<Path>("definition", query, None)
            .unwrap()
            .row_count(),
        2
    );
}

#[test]
fn definition_view_handles_a_plain_plan_without_executing_it() {
    use crate::collections::dataset::dsl::functions::graph::{matching, node as query_node};
    // The deferred strict cast fails when collected. Inspecting its definition
    // must neither execute that plan nor require graph sources/patterns.
    let data = Table::new("path")
        .text("value", ["not a number"])
        .build()
        .unwrap();
    let link = Link::new(data.lazy().with_columns_exprs(vec![
        col("value").strict_cast(crate::collections::dataframe::pl::DataType::Int64),
    ]));
    let path = Path::from_link(&link);
    let content = path.conceive();
    assert!(content.operation.patterns().patterns().is_empty());
    assert!(std::ptr::eq(content.plan, path.plan()));
    assert!(link.column().is_none());
    assert!(path.collect().is_err());
    let frames = path.frames().unwrap();
    let graph = <Path as ConceptDriver>::graph_sources(&frames, "definition")
        .unwrap()
        .collect_graph()
        .unwrap();
    assert_eq!(graph.nodes().row_count(), 2);
    assert_eq!(graph.links().row_count(), 1);
    let query = crate::gql_return!(matching(query_node("p").with_label("Path"), []); p.has_graph as has_graph);
    assert_eq!(
        frames
            .query::<Path>("definition", query, None)
            .unwrap()
            .row_count(),
        1
    );
}

#[test]
fn pattern_chains_node_and_link_cursors_and_publishes_ordered_values() {
    let mut pattern = pattern("a", "b", Direction::Outgoing);
    pattern.add_element(link(Direction::Outgoing)).unwrap();
    pattern.add_element(node("c", None)).unwrap();
    pattern.fetch_data(&graph()).unwrap();
    let matches: Vec<_> = pattern.traverse().collect::<Result<_, _>>().unwrap();
    assert_eq!(matches.len(), 2);
    for value in matches {
        assert_eq!(node_ids(&value), ["a", "b", "c"]);
        match &value.elements[1] {
            PatternItem::Link(link) => {
                assert_eq!(link.start_node.as_ref().unwrap().id().unwrap(), "a");
                assert_eq!(link.end_node.as_ref().unwrap().id().unwrap(), "b");
            }
            _ => panic!("expected a Link between Nodes"),
        }
    }
    assert!(pattern.value().is_none());
}

#[test]
fn cloned_link_templates_get_distinct_occurrences_and_cannot_reuse_one_edge() {
    let template = link(Direction::Outgoing);
    let mut pattern = Pattern::new();
    pattern.add_element(node("a", Some("a"))).unwrap();
    pattern.add_element(template.clone()).unwrap();
    pattern.add_element(node("b", None)).unwrap();
    let mut incoming = template;
    incoming.set_direction(Direction::Incoming);
    pattern.add_element(incoming).unwrap();
    pattern.add_element(node("a", None)).unwrap();
    pattern.fetch_data(&graph()).unwrap();
    let matches: Vec<_> = pattern.traverse().collect::<Result<_, _>>().unwrap();
    assert_eq!(matches.len(), 2); // ab1 then ab2, or ab2 then ab1; never the same edge twice.
    for value in matches {
        assert_eq!(node_ids(&value), ["a", "b", "a"]);
        let ids: Vec<_> = value
            .elements
            .iter()
            .filter_map(|item| match item {
                PatternItem::Link(link) => Some(link.record.id()),
                _ => None,
            })
            .collect();
        assert_ne!(ids[0], ids[1]);
    }
}

#[test]
fn multiple_patterns_share_node_bindings_and_match_uniqueness_scope() {
    let first = pattern("a", "b", Direction::Outgoing);
    let mut second = Pattern::new();
    second.add_element(node("b", None)).unwrap();
    second.add_element(link(Direction::Incoming)).unwrap();
    second.add_element(node("a", None)).unwrap();
    let mut patterns = Patterns::new(vec![first, second]);
    patterns.initialize(&graph()).unwrap();
    let matches: Vec<_> = patterns.traverse().collect::<Result<_, _>>().unwrap();
    assert_eq!(matches.len(), 2);
    for value in matches {
        assert_eq!(node_ids(&value[0]), ["a", "b"]);
        assert_eq!(node_ids(&value[1]), ["b", "a"]);
        let id = |value: &super::pattern::PatternValue| match &value.elements[1] {
            PatternItem::Link(link) => link.record.id().to_owned(),
            _ => unreachable!(),
        };
        assert_ne!(id(&value[0]), id(&value[1]));
    }
}

#[test]
fn dropping_a_traversal_and_errors_release_all_uniqueness_claims() {
    let mut first_pattern = pattern("a", "b", Direction::Outgoing);
    first_pattern
        .add_element(link(Direction::Outgoing))
        .unwrap();
    first_pattern.add_element(node("c", None)).unwrap();
    let scope = LinkScope::default();
    first_pattern.set_relationship_scope(scope.clone());
    first_pattern.fetch_data(&graph()).unwrap();
    let key;
    {
        let mut traversal = first_pattern.traverse();
        let value = traversal.next().unwrap().unwrap();
        let record = match &value.elements[1] {
            PatternItem::Link(link) => &link.record,
            _ => unreachable!(),
        };
        key = link(Direction::Outgoing).uniqueness_key(record);
        assert!(!scope.claim(&key));
    }
    assert!(scope.claim(&key));
    scope.release(&key);
    let mut broken = pattern("a", "b", Direction::Outgoing);
    let mut bad = link(Direction::Outgoing);
    bad.set_property("weight", col("undefined_expression_input"));
    broken.add_element(bad).unwrap();
    broken.add_element(node("c", None)).unwrap();
    broken.set_relationship_scope(scope.clone());
    broken.fetch_data(&graph()).unwrap();
    assert!(broken.next().is_err());
    assert!(scope.claim(&key));
}

#[test]
fn singleton_patterns_validate_labels_constraints_and_chain_shape() {
    let mut pattern = Pattern::new();
    let mut start = node("p", None);
    start.set_property("name", lit("Ben"));
    pattern.add_element(start).unwrap();
    assert!(pattern.add_element(node("q", None)).is_err());
    pattern.fetch_data(&graph()).unwrap();
    assert!(pattern.next().unwrap());
    assert_eq!(node_ids(pattern.value().unwrap()), ["b"]);
    assert!(!pattern.next().unwrap());
    pattern.reset();
    assert!(pattern.next().unwrap());
    let mut unsupported = Pattern::new();
    unsupported.add_element(node("a", None)).unwrap();
    let mut multi = link(Direction::Outgoing);
    multi.set_hops(Hops { min: 3, max: 2 });
    unsupported.add_element(multi).unwrap();
    unsupported.add_element(node("b", None)).unwrap();
    assert!(unsupported
        .next()
        .unwrap_err()
        .to_string()
        .contains("variable-hop"));
}

#[test]
fn bounded_variable_hops_keep_parallel_paths_and_resume_at_each_depth() {
    use super::match_operation::MatchBinding;

    let mut pattern = Pattern::new();
    pattern.set_identifier(Some("route".into()));
    pattern.add_element(node("start", Some("a"))).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("r");
    edge.set_hops(Hops { min: 1, max: 2 });
    pattern.add_element(edge).unwrap();
    pattern.add_element(node("end", None)).unwrap();

    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern);
    path.initialize_patterns().unwrap();
    for _ in 0..2 {
        let mut routes = Vec::new();
        while path.next_match().unwrap() {
            let row = path.match_value().unwrap();
            let MatchBinding::Path(route) = &row["route"] else {
                panic!("expected a bound path");
            };
            let edges = match &row["r"] {
                MatchBinding::Link(edge) => std::slice::from_ref(edge),
                MatchBinding::Links(edges) => edges,
                _ => panic!("expected bound Links"),
            };
            assert_eq!(route.length(), edges.len());
            for (edge, hop) in edges.iter().zip(route.relationships()) {
                assert_eq!(edge.record.id(), hop.record.id());
                assert!(hop.start_node.is_some() && hop.end_node.is_some());
            }
            routes.push((
                node_ids(route),
                edges
                    .iter()
                    .map(|edge| edge.record.id().to_owned())
                    .collect::<Vec<_>>(),
            ));
        }
        assert_eq!(
            routes,
            [
                (vec!["a", "b"], vec!["ab1"]),
                (vec!["a", "b", "c"], vec!["ab1", "bc"]),
                (vec!["a", "b"], vec!["ab2"]),
                (vec!["a", "b", "c"], vec!["ab2", "bc"]),
            ]
            .map(|(nodes, links)| (
                nodes.into_iter().map(str::to_owned).collect(),
                links.into_iter().map(str::to_owned).collect(),
            ))
        );
        path.reset_patterns();
    }
}

#[test]
fn zero_hop_binds_both_nodes_without_a_link_or_duplicate_path_node() {
    use super::match_operation::MatchBinding;

    let mut pattern = Pattern::new();
    pattern.set_identifier(Some("route".into()));
    pattern.add_element(node("start", None)).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("r");
    edge.set_hops(Hops { min: 0, max: 2 });
    pattern.add_element(edge).unwrap();
    pattern.add_element(node("end", None)).unwrap();

    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern);
    path.initialize_patterns().unwrap();

    let mut routes = Vec::new();
    while path.next_match().unwrap() {
        let row = path.match_value().unwrap();
        let MatchBinding::Path(route) = &row["route"] else {
            panic!("expected a bound path");
        };
        let MatchBinding::Node(end) = &row["end"] else {
            panic!("expected a bound destination");
        };
        let ids = node_ids(route);
        assert_eq!(route.length() + 1, ids.len());
        assert_eq!(ids.last().unwrap(), end.id().unwrap());
        assert_eq!(matches!(row["r"], MatchBinding::Null), ids.len() == 1);
        routes.push(ids.join(""));
    }

    assert_eq!(routes, ["a", "ab", "abc", "ab", "abc", "b", "bc", "c"]);
}

#[test]
fn unbounded_hops_stop_extending_cycles_and_resume_sibling_branches() {
    let links = crate::tbl_def!(
        (id: ["ab", "ba", "bc", "cd"]),
        (source: ["a", "b", "b", "c"]),
        (target: ["b", "a", "c", "d"]),
        (kind: ["KNOWS", "KNOWS", "KNOWS", "KNOWS"]),
    )
    .unwrap();
    let nodes = crate::tbl_def!(
        (id: ["a", "b", "c", "d"]),
        (label: ["Person", "Person", "Person", "Person"]),
    )
    .unwrap();
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    );
    let mut resolver =
        crate::collections::dataset::base_frame::data_resolver::DataResolver::new(&sources);
    let mut pattern = Pattern::new();
    pattern.add_element(node("start", Some("a"))).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_hops(Hops { min: 2, max: -1 });
    pattern.add_element(edge).unwrap();
    pattern.add_element(node("end", None)).unwrap();

    pattern.set_identifier(Some("route".into()));
    let mut path = Path::from_graph(sources);
    path.add_pattern(pattern);
    for (expected_nodes, expected_links) in [
        (vec!["a", "b", "a"], vec!["ab", "ba"]),
        (vec!["a", "b", "c"], vec!["ab", "bc"]),
        (vec!["a", "b", "c", "d"], vec!["ab", "bc", "cd"]),
    ] {
        assert!(path.next_match().unwrap());
        let values = path.pattern_values();
        assert_eq!(node_ids(&values[0]), expected_nodes);
        let links: Vec<_> = values[0]
            .elements
            .iter()
            .filter_map(|item| match item {
                PatternItem::Link(link) => Some(link.record.id()),
                PatternItem::Node(_) => None,
            })
            .collect();
        assert_eq!(links, expected_links);
    }
    assert!(!path.next_match().unwrap());
    use crate::collections::dataset::{Grounded, Judgment};
    let cursor = Path::judge((&mut resolver, None), &path).unwrap();
    assert!(cursor.scope().input.is_empty());
    assert_eq!(cursor.ground().patterns().patterns().len(), 1);
    use crate::collections::dataset::Syllogism;
    use super::match_operation::MatchBinding;
    let mut cursor = cursor;
    for expected in ["aba", "abc", "abcd"] {
        let step = Path::infer(cursor, "route").unwrap();
        let Some(MatchBinding::Path(route)) = step.conclusion() else {
            panic!("missing route")
        };
        assert_eq!(node_ids(route).join(""), expected);
        (cursor, _, _) = step.into_parts();
    }
    assert!(Path::infer(cursor, "route").unwrap().conclusion().is_none());
    let stats = resolver.source_context().stats();
    assert_eq!((stats.scans, stats.expansions), (0, 4));
}

#[test]
fn saved_walk_properties_preserve_weight_and_order() {
    use super::walk::PathWalk;

    let sources = graph();
    let mut pattern = pattern("start", "end", Direction::Outgoing);
    pattern.fetch_data(&sources).unwrap();
    assert!(pattern.next().unwrap());
    let walk =
        PathWalk::from_match("first", "people", pattern.value().unwrap(), Some("weight")).unwrap();
    assert_eq!(walk.length(), 1);
    assert_eq!(walk.total_weight(), Some(1.0));
    assert_eq!(walk.steps()[0].node_id, "a");
    assert_eq!(walk.steps()[1].incoming_link_id.as_deref(), Some("ab1"));

    let mut path = Path::from_graph(sources.clone());
    path.add_walk(walk.clone()).unwrap();
    assert!(path.add_walk(walk.clone()).is_err());
    let frames = path.frames().unwrap();
    let restored = Path::from_frames(&frames).unwrap();
    assert_eq!(restored.walks()["first"], walk);
    let graph = sources.collect_graph().unwrap();
    restored.walks()["first"]
        .validate_in("people", &graph)
        .unwrap();
    assert!(restored.walks()["first"]
        .validate_in("other", &graph)
        .is_err());
}

#[test]
fn path_round_trips_managed_graph_and_pattern_definitions_and_restarts_cursors() {
    let mut path = Path::from_graph(graph());
    let mut pattern = Pattern::new();
    pattern.set_identifier(Some("route".into()));
    pattern.add_element(node("a", Some("a"))).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("r");
    edge.set_property("weight", lit(1_i64));
    pattern.add_element(edge).unwrap();
    let mut end = node("b", None);
    end.set_property("name", lit("Ben"));
    pattern.add_element(end).unwrap();
    path.add_pattern(pattern);
    assert!(path.next_match().unwrap());
    let frames = path.frames().unwrap();
    assert!(frames.get("graph_nodes").is_some());
    assert!(frames.get("pattern_0_element_1_data").is_some());
    let mut restored = Path::from_frames(&frames).unwrap();
    assert_eq!(
        restored.patterns().patterns()[0].identifier(),
        Some("route")
    );
    assert!(restored.pattern_values().is_empty());
    assert_eq!(
        restored.frames().unwrap().fingerprint(),
        frames.fingerprint()
    );
    assert!(restored.next_match().unwrap());
    assert_eq!(node_ids(&restored.pattern_values()[0]), ["a", "b"]);
    assert!(!restored.next_match().unwrap());
    restored.reset_patterns();
    assert!(restored.next_match().unwrap());
    assert_eq!(restored.validate_graph().unwrap().nodes().row_count(), 3);
}

#[test]
fn path_refuses_missing_or_malformed_managed_object_frames() {
    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern("a", "b", Direction::Outgoing));
    let frames = path.frames().unwrap();
    let mut missing = ConceptFrames::new();
    for (name, frame) in frames.iter() {
        if name != "pattern_0_element_0_appearance" {
            missing = missing.with(name, frame.clone());
        }
    }
    assert!(Path::from_frames(&missing)
        .err()
        .unwrap()
        .to_string()
        .contains("appearance"));
    let reordered = frames.replacing(
        "pattern_0_elements",
        Table::new("path")
            .u64("position", vec![1, 0, 2])
            .text("kind", ["node", "link", "node"])
            .build()
            .unwrap(),
    );
    assert!(Path::from_frames(&reordered)
        .err()
        .unwrap()
        .to_string()
        .contains("positions"));
    let extra = frames.replacing("unregistered_object", GDSDataFrame::new(DataFrame::empty()));
    assert!(Path::from_frames(&extra)
        .err()
        .unwrap()
        .to_string()
        .contains("unrecognized"));
}

#[test]
fn managed_index_refuses_missing_entries_and_unsafe_or_duplicate_names() {
    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern("a", "b", Direction::Outgoing));
    let frames = path.frames().unwrap();
    for names in [
        vec!["../outside"],
        vec!["graph_nodes", "graph_nodes"],
        vec!["plan"],
    ] {
        let malformed = frames.replacing(
            "objects",
            Table::new("path").text("name", names).build().unwrap(),
        );
        assert!(Path::from_frames(&malformed)
            .err()
            .unwrap()
            .to_string()
            .contains("object frame names"));
    }
    let omitted = frames.replacing(
        "objects",
        Table::new("path")
            .text("name", ["managed"])
            .build()
            .unwrap(),
    );
    assert!(Path::from_frames(&omitted)
        .err()
        .unwrap()
        .to_string()
        .contains("index does not match"));
}

#[test]
fn cloning_an_active_path_starts_a_fresh_independent_match() {
    let mut path = Path::from_graph(graph());
    path.add_pattern(pattern("a", "b", Direction::Outgoing));
    assert!(path.next_match().unwrap());
    let mut clone = path.clone();
    assert!(clone.pattern_values().is_empty());
    let mut count = 0;
    while clone.next_match().unwrap() {
        count += 1;
    }
    assert_eq!(count, 2);
    assert!(path.next_match().unwrap());
    assert!(!path.next_match().unwrap());
}

#[test]
fn per_element_sources_survive_without_a_bound_graph_and_clones_resume_fresh() {
    let sources = graph();
    let mut definition = pattern("a", "b", Direction::Outgoing);
    definition.fetch_data(&sources).unwrap();
    let stage = Link::new(sources.nodes.scan());
    let mut path = Path::from_link(&stage);
    path.add_pattern(definition);
    let frames = path.frames().unwrap();
    assert!(frames.get("graph_nodes").is_none());
    let mut restored = Path::from_frames(&frames).unwrap();
    assert!(restored.graph_sources().is_none());
    let mut count = 0;
    while restored.next_match().unwrap() {
        count += 1;
    }
    assert_eq!(count, 2);
}

// FlowQuery Match operation cases, exercised through the current Components.
fn named_pattern(kind: &str) -> Pattern {
    let mut definition = Pattern::new();
    definition.add_element(node("a", None)).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("r");
    edge.set_type(kind);
    definition.add_element(edge).unwrap();
    definition.add_element(node("b", None)).unwrap();
    definition
}
fn input_node(id: &str) -> super::match_operation::MatchRow {
    use super::match_operation::{MatchBinding, MatchRow};
    let mut data =
        crate::collections::dataset::base_frame::data_resolver::DataResolver::new(&graph())
            .get_node_data()
            .unwrap();
    assert!(data.find(id, 0));
    MatchRow::from([("a".into(), MatchBinding::Node(data.current(0).unwrap()))])
}
fn binding_id(row: &super::match_operation::MatchRow, name: &str) -> Option<String> {
    use super::match_operation::MatchBinding;
    match &row[name] {
        MatchBinding::Node(node) => Some(node.id().unwrap().to_owned()),
        MatchBinding::Link(link) => Some(link.record.id().to_owned()),
        MatchBinding::Null => None,
        MatchBinding::Path(_) | MatchBinding::Links(_) => panic!("expected an entity binding"),
    }
}

#[test]
fn optional_match_correlates_per_input_preserves_duplicates_and_emits_one_miss() {
    use super::match_operation::Match;
    let mut operation = Match::new(vec![named_pattern("KNOWS")], true);
    operation.initialize(&graph()).unwrap();
    let mut result = Vec::new();
    for id in ["a", "a", "c"] {
        operation.bind_input(input_node(id));
        result.extend(operation.run().collect::<Result<Vec<_>, _>>().unwrap());
    }
    assert_eq!(result.len(), 5); // two a inputs each produce two parallel Links.
    assert_eq!(
        result
            .iter()
            .filter(|row| binding_id(row, "a").as_deref() == Some("a"))
            .count(),
        4
    );
    let miss = result.last().unwrap();
    assert_eq!(binding_id(miss, "a").as_deref(), Some("c"));
    assert_eq!(binding_id(miss, "b"), None);
    assert_eq!(binding_id(miss, "r"), None);
    assert!(operation.value().is_none()); // Dropped iterator clears the live binding.
    operation.set_optional(false);
    operation.bind_input(input_node("c"));
    assert!(!operation.next().unwrap());
}

#[test]
fn optional_match_null_extends_the_whole_failed_chain_without_partial_bindings() {
    use super::match_operation::{Match, MatchBinding};
    let mut definition = named_pattern("KNOWS");
    definition.set_identifier(Some("route".into()));
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("s");
    definition.add_element(edge).unwrap();
    let mut end = node("c", None);
    end.set_property("name", lit("Nobody"));
    definition.add_element(end).unwrap();
    let mut operation = Match::new(vec![definition], true);
    operation.initialize(&graph()).unwrap();
    operation.bind_input(input_node("a"));
    assert!(operation.next().unwrap());
    let row = operation.value().unwrap();
    assert_eq!(binding_id(row, "a").as_deref(), Some("a"));
    for name in ["b", "c", "r", "s", "route"] {
        assert!(matches!(row[name], MatchBinding::Null));
    }
    assert!(operation.patterns().values().is_empty());
    assert!(!operation.next().unwrap());
}

#[test]
fn optional_match_combines_all_patterns_before_deciding_to_emit_a_null_row() {
    use super::match_operation::{Match, MatchBinding};
    let first = named_pattern("KNOWS");
    let mut missing = Pattern::new();
    missing.add_element(node("c", Some("c"))).unwrap();
    let mut absent = link(Direction::Outgoing);
    absent.set_identifier("s");
    absent.set_type("MISSING");
    missing.add_element(absent).unwrap();
    missing.add_element(node("d", None)).unwrap();
    let mut operation = Match::new(vec![first, missing], true);
    operation.initialize(&graph()).unwrap();
    operation.bind_input(input_node("a"));
    let rows = operation.run().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(rows.len(), 1);
    for name in ["b", "c", "d", "r", "s"] {
        assert!(matches!(rows[0][name], MatchBinding::Null));
    }
}

#[test]
fn optional_match_preserves_an_incoming_null_and_does_not_rebind_it() {
    use super::match_operation::{Match, MatchBinding, MatchRow};
    let mut operation = Match::new(vec![named_pattern("KNOWS")], true);
    operation.initialize(&graph()).unwrap();
    operation.bind_input(MatchRow::from([("a".into(), MatchBinding::Null)]));
    let rows = operation.run().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(rows.len(), 1);
    assert!(rows[0]
        .values()
        .all(|value| matches!(value, MatchBinding::Null)));
    operation.set_optional(false);
    assert!(!operation.next().unwrap());
}

#[test]
fn successive_match_clauses_can_reuse_links_and_preserve_prior_link_bindings() {
    use super::match_operation::Match;
    let mut first = Match::new(vec![named_pattern("KNOWS")], false);
    first.initialize(&graph()).unwrap();
    first.bind_input(input_node("a"));
    let prior = first.run().collect::<Result<Vec<_>, _>>().unwrap();
    let mut second_pattern = Pattern::new();
    second_pattern.add_element(node("a", None)).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("s");
    second_pattern.add_element(edge).unwrap();
    second_pattern.add_element(node("b", None)).unwrap();
    let mut second = Match::new(vec![second_pattern], true);
    second.initialize(&graph()).unwrap();
    let mut result = Vec::new();
    for row in prior {
        second.bind_input(row);
        result.extend(second.run().collect::<Result<Vec<_>, _>>().unwrap());
    }
    assert_eq!(result.len(), 4);
    assert_eq!(
        result
            .iter()
            .filter(|row| binding_id(row, "r") == binding_id(row, "s"))
            .count(),
        2
    );
}

#[test]
fn optional_match_uses_path_and_persists_its_mode_without_query_inputs() {
    use super::match_operation::MatchBinding;
    let mut path = Path::from_graph(graph());
    path.add_pattern(named_pattern("MISSING"));
    path.set_optional_match(true);
    path.bind_match_input(input_node("a"));
    assert!(path.next_match().unwrap());
    assert_eq!(
        binding_id(path.match_value().unwrap(), "a").as_deref(),
        Some("a")
    );
    assert!(matches!(
        path.match_value().unwrap()["b"],
        MatchBinding::Null
    ));
    let frames = path.frames().unwrap();
    assert!(frames.get("match").is_some());
    let mut restored = Path::from_frames(&frames).unwrap();
    assert!(restored.optional_match());
    assert!(restored.match_operation().input().is_empty());
    assert!(restored.next_match().unwrap());
    assert!(restored
        .match_value()
        .unwrap()
        .values()
        .all(|value| matches!(value, MatchBinding::Null)));
    assert!(!restored.next_match().unwrap());
    // Managed frames written before Match existed default to ordinary MATCH.
    let mut legacy = ConceptFrames::new();
    for (name, frame) in frames.iter() {
        if name != "match" && name != "objects" {
            legacy = legacy.with(name, frame.clone());
        }
    }
    let names: std::collections::BTreeSet<_> = legacy
        .names()
        .filter(|name| *name != "plan")
        .map(str::to_owned)
        .collect();
    legacy = legacy.with(
        "objects",
        Table::new("path").text("name", names).build().unwrap(),
    );
    assert!(!Path::from_frames(&legacy).unwrap().optional_match());
}

#[test]
fn match_refuses_conflicting_variable_types_and_unsupported_bound_link_references() {
    use super::match_operation::{Match, MatchBinding};
    let mut operation = Match::new(vec![named_pattern("KNOWS")], false);
    operation.initialize(&graph()).unwrap();
    operation.bind_input(input_node("a"));
    assert!(operation.next().unwrap());
    let row = operation.value().unwrap().clone();
    operation.bind_input(row);
    assert!(operation
        .next()
        .unwrap_err()
        .to_string()
        .contains("bound Link references"));
    operation.bind_input(super::match_operation::MatchRow::from([(
        "r".into(),
        MatchBinding::Null,
    )]));
    assert!(!operation.next().unwrap());
    let mut conflicting = Pattern::new();
    conflicting.add_element(node("same", None)).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("same");
    conflicting.add_element(edge).unwrap();
    conflicting.add_element(node("b", None)).unwrap();
    assert!(Match::new(vec![conflicting], false).verify().is_err());
}

#[test]
fn optional_link_preserves_each_input_and_replay_leaves_the_cursor_alone() {
    use crate::collections::dataset::{
        base_frame::{compute::Runner, gql_ir::AstNode, statement::Statement},
        dsl::functions::graph::{matching, node as role, outgoing},
    };
    let nodes = crate::tbl_def!(
        (id: ["t", "run", "walk"]),
        (label: ["Token", "Lemma", "Lemma"]),
        (_graph: ["text", "lexicon", "lexicon"]),
    )
    .unwrap();
    // Two occurrences per endpoint pair. Only run has local evidence.
    let links = crate::tbl_def!(
        (id: ["a", "b", "c", "d", "x", "y", "wrong-source", "wrong-target"]),
        (source: ["t", "t", "t", "t", "t", "t", "t", "t"]),
        (target: ["run", "run", "walk", "walk", "run", "run", "walk", "walk"]),
        (kind: ["CANDIDATE", "CANDIDATE", "CANDIDATE", "CANDIDATE", "EVIDENCE", "EVIDENCE", "EVIDENCE", "EVIDENCE"]),
        (_leftGraph: ["text", "text", "text", "text", "text", "text", "other", "text"]),
        (_rightGraph: ["lexicon", "lexicon", "lexicon", "lexicon", "lexicon", "lexicon", "lexicon", "other"]),
    ).unwrap();
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    );
    let optional = AstNode::OptionalLink {
        input: Box::new(matching(
            role("a"),
            [outgoing("r", role("b")).with_type("CANDIDATE")],
        )),
        source: "a".into(),
        target: "b".into(),
        variable: "s".into(),
        kind: Some("EVIDENCE".into()),
    };
    let query = crate::gql_return!(optional; r.id as candidate, s.id as evidence);
    let mut runner = Runner::new(Statement::new(query, sources.clone()), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let clause = |name: &str, kind: &str| {
        let mut pattern = Pattern::new();
        let mut token = node("a", None);
        token.set_label("Token");
        let mut lemma = node("b", None);
        lemma.set_label("Lemma");
        let mut edge = link(Direction::Outgoing);
        edge.set_type(kind);
        edge.set_identifier(name);
        pattern.add_element(token).unwrap();
        pattern.add_element(edge).unwrap();
        pattern.add_element(lemma).unwrap();
        pattern
    };
    let mut upstream = Path::from_graph(sources.clone());
    upstream.add_pattern(clause("r", "CANDIDATE"));
    let mut path = base.path().clone();
    path.bind_graph(sources);
    path.set_optional_match(true);
    path.add_pattern(clause("s", "EVIDENCE"));
    let mut walked = Vec::new();
    while upstream.next_match().unwrap() {
        path.bind_match_input(upstream.match_value().unwrap().clone());
        while path.next_match().unwrap() {
            if walked.is_empty() {
                assert_eq!(
                    path.collect().unwrap().fingerprint(),
                    base.node().fingerprint()
                );
            }
            let row = path.match_value().unwrap();
            walked.push((binding_id(row, "r").unwrap(), binding_id(row, "s")));
        }
    }
    let expected = [
        ("a", Some("x")),
        ("a", Some("y")),
        ("b", Some("x")),
        ("b", Some("y")),
        ("c", None),
        ("d", None),
    ];
    assert_eq!(walked.len(), expected.len());
    let candidates = base.node().property("candidate").unwrap();
    let evidence = base.node().property("evidence").unwrap();
    assert_eq!(runner.provenance().len(), expected.len());
    for (i, (r, s)) in expected.into_iter().enumerate() {
        assert_eq!((walked[i].0.as_str(), walked[i].1.as_deref()), (r, s));
        assert_eq!(candidates.str().unwrap().get(i), Some(r));
        assert_eq!(evidence.str().unwrap().get(i), s);
        assert_eq!(
            runner.provenance()[i].binding("s").unwrap().id.as_deref(),
            s
        );
    }
}

#[test]
fn dependent_reverse_traversal_keeps_claims_and_releases_them_on_backtracking() {
    use crate::collections::dataset::{
        base_frame::data_resolver::DataResolver, dsl::functions::graph::gql_col,
    };
    let mut chain = Pattern::new();
    chain.add_element(node("a", None)).unwrap();
    let mut forward = link(Direction::Outgoing);
    forward.set_identifier("r");
    forward.set_property("source", gql_col("a", "id"));
    chain.add_element(forward).unwrap();
    chain.add_element(node("b", None)).unwrap();
    let mut reverse = link(Direction::Incoming);
    reverse.set_identifier("s");
    reverse.set_property("target", gql_col("b", "id"));
    chain.add_element(reverse).unwrap();
    chain.add_element(node("a", None)).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(chain);
    let mut resolver = DataResolver::new(&graph());
    let rows = path
        .matches_with_resolver(&mut resolver, None)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let pairs: Vec<_> = rows
        .iter()
        .map(|row| (binding_id(row, "r").unwrap(), binding_id(row, "s").unwrap()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("ab1".to_owned(), "ab2".to_owned()),
            ("ab2".to_owned(), "ab1".to_owned())
        ]
    );
}

#[test]
fn selective_endpoint_reverses_only_the_walk_and_preserves_parallel_links() {
    use super::{match_operation::MatchBinding, pattern::PatternElement};
    use crate::collections::dataset::{
        base_frame::{
            data_resolver::{DataResolver, TraversalStart},
            source_provider::{SourceArguments, SourceValue},
        },
        dsl::functions::graph::gql_arg,
    };
    for (direction, first, last) in [
        (Direction::Outgoing, "a", "c"),
        (Direction::Incoming, "c", "a"),
    ] {
        let mut chain = Pattern::new();
        chain.add_element(node("x", None)).unwrap();
        for (alias, name) in [("r", "y"), ("s", "z")] {
            let mut edge = link(direction);
            edge.set_identifier(alias);
            chain.add_element(edge).unwrap();
            let mut end = node(name, None);
            if name == "z" {
                end.set_identity(Some(gql_arg("end")));
            }
            chain.add_element(end).unwrap();
        }
        let args = SourceArguments::from([("end".into(), SourceValue::String(last.into()))]);
        let mut path = Path::from_graph(graph());
        path.add_pattern(chain);
        let run = |enabled| {
            let mut resolver = DataResolver::new(&graph()).with_reordering(enabled);
            let cursor = path
                .matches_with_resolver(&mut resolver, Some(&args))
                .unwrap();
            assert_eq!(
                cursor.traversal_plan(0).map(|p| p.start),
                enabled.then_some(TraversalStart::Last)
            );
            let mut pairs = Vec::new();
            for row in cursor {
                let row = row.unwrap();
                for (alias, start, end) in [("r", first, "b"), ("s", "b", last)] {
                    let MatchBinding::Link(edge) = &row[alias] else {
                        panic!("missing link")
                    };
                    assert_eq!(edge.start_node.as_ref().unwrap().id().unwrap(), start);
                    assert_eq!(edge.end_node.as_ref().unwrap().id().unwrap(), end);
                    let stored = if direction == Direction::Outgoing {
                        (start, end)
                    } else {
                        (end, start)
                    };
                    assert_eq!((edge.record.source(), edge.record.target()), stored);
                }
                assert_eq!(binding_id(&row, "x").as_deref(), Some(first));
                assert_eq!(binding_id(&row, "z").as_deref(), Some(last));
                pairs.push((
                    binding_id(&row, "r").unwrap(),
                    binding_id(&row, "s").unwrap(),
                ));
            }
            let stats = resolver.source_context().stats();
            assert_eq!(stats.scans, usize::from(!enabled));
            if enabled {
                assert_eq!(stats.expansions, 2);
            }
            pairs.sort();
            pairs
        };
        let actual = run(true);
        assert_eq!(actual, run(false));
        assert_eq!(actual.len(), 2);
        assert_ne!(actual[0], actual[1]);
        assert!(
            matches!(&path.patterns().patterns()[0].chain()[1], PatternElement::Link(edge) if edge.direction()==direction)
        );
    }
}

#[test]
fn named_paths_and_repeated_nodes_keep_authored_order() {
    use crate::collections::dataset::base_frame::data_resolver::DataResolver;
    for named in [true, false] {
        let mut chain = Pattern::new();
        if named {
            chain.set_identifier(Some("p".into()));
        }
        chain.add_element(node("x", None)).unwrap();
        chain.add_element(link(Direction::Outgoing)).unwrap();
        chain
            .add_element(node(if named { "y" } else { "x" }, Some("b")))
            .unwrap();
        let mut path = Path::from_graph(graph());
        path.add_pattern(chain);
        let mut resolver = DataResolver::new(&graph());
        let cursor = path.matches_with_resolver(&mut resolver, None).unwrap();
        assert!(cursor.traversal_plan(0).is_none());
        let rows = cursor.collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(rows.len(), if named { 2 } else { 0 });
        for row in rows {
            let super::match_operation::MatchBinding::Path(value) = &row["p"] else {
                panic!("missing path")
            };
            assert_eq!(node_ids(value), ["a", "b"]);
        }
    }
}

#[test]
fn pushable_name_starts_at_the_last_node_and_keeps_the_complete_scan_separate() {
    use crate::collections::dataset::{
        base_frame::{
            data_resolver::{DataResolver, TraversalStart},
            source_provider::{SourceArguments, SourceValue},
        },
        dsl::functions::graph::gql_arg,
    };
    let mut end = node("y", None);
    end.set_property("name", gql_arg("name"));
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("r");
    let mut chain = Pattern::new();
    chain.add_element(node("x", None)).unwrap();
    chain.add_element(edge).unwrap();
    chain.add_element(end).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(chain);
    for enabled in [true, false] {
        let mut resolver = DataResolver::new(&graph()).with_reordering(enabled);
        let args = SourceArguments::from([("name".into(), SourceValue::String("Ben".into()))]);
        let cursor = path
            .matches_with_resolver(&mut resolver, Some(&args))
            .unwrap();
        assert_eq!(
            cursor.traversal_plan(0).map(|p| (p.start, p.pushed_terms)),
            enabled.then_some((TraversalStart::Last, (0, 1)))
        );
        let rows = cursor.collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(
            rows.iter()
                .map(|row| binding_id(row, "r").unwrap())
                .collect::<Vec<_>>(),
            ["ab1", "ab2"]
        );
        if enabled {
            // One Ben, two parallel Links and a single distinct Ada lookup.
            assert_eq!(resolver.source_context().stats().rows, 4);
        }
        assert_eq!(
            resolver
                .get_node_data_with_args(Some(&args))
                .unwrap()
                .records()
                .row_count(),
            3
        );
    }
}

#[test]
fn identity_outranks_pushable_properties_and_multiple_terms_do_not_break_ties() {
    use crate::collections::dataset::base_frame::data_resolver::{DataResolver, TraversalStart};
    let mut first = node("x", None);
    first.set_property("name", lit("Ada"));
    let mut last = node("y", None);
    last.set_property("name", lit("Ben"));
    last.set_property("label", lit("Person"));
    let resolver = DataResolver::new(&graph());
    let plan = resolver
        .plan_traversal(&first, &last, None)
        .unwrap()
        .unwrap();
    assert_eq!(plan.pushed_terms, (1, 2));
    assert_eq!(plan.start, TraversalStart::First);
    last.set_identity(Some(lit("b")));
    let plan = resolver
        .plan_traversal(&first, &last, None)
        .unwrap()
        .unwrap();
    assert_eq!(plan.start, TraversalStart::Last);
    assert!(plan.last_pinned);
}

#[test]
fn link_expansion_keeps_filtered_empty_and_complete_neighborhoods_separate() {
    use crate::collections::dataset::base_frame::data_resolver::DataResolver;
    for (direction, anchor) in [(Direction::Outgoing, "a"), (Direction::Incoming, "b")] {
        let mut resolver = DataResolver::new(&graph());
        let run = |resolver: &mut DataResolver, weight| {
            let mut edge = link(direction);
            edge.set_identifier("r");
            if let Some(value) = weight {
                edge.set_property("weight", value);
            }
            let mut chain = Pattern::new();
            chain.add_element(node("x", Some(anchor))).unwrap();
            chain.add_element(edge).unwrap();
            chain.add_element(node("y", None)).unwrap();
            let mut path = Path::from_graph(graph());
            path.add_pattern(chain);
            path.matches_with_resolver(resolver, None)
                .unwrap()
                .map(|row| binding_id(&row.unwrap(), "r").unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(run(&mut resolver, Some(lit(1_i64))), ["ab1"]);
        // One anchor, one Link and one endpoint reached the provider boundary.
        assert_eq!(resolver.source_context().stats().rows, 3);
        assert_eq!(run(&mut resolver, Some(lit(1_i64))), ["ab1"]);
        assert_eq!(resolver.source_context().stats().expansions, 1);
        assert!(run(&mut resolver, Some(lit("1"))).is_empty());
        assert!(run(&mut resolver, Some(lit("1"))).is_empty());
        assert_eq!(resolver.source_context().stats().expansions, 2);
        assert_eq!(run(&mut resolver, None), ["ab1", "ab2"]);
        assert_eq!(run(&mut resolver, Some(lit(2_i64))), ["ab2"]);
        assert_eq!(run(&mut resolver, None), ["ab1", "ab2"]);
        let stats = resolver.source_context().stats();
        assert_eq!((stats.expansions, stats.lookups, stats.rows), (4, 2, 6));
    }
}

#[test]
fn reversed_walk_pushes_parameterized_link_equality_at_the_second_hop() {
    use crate::collections::dataset::{
        base_frame::{
            data_resolver::{DataResolver, TraversalStart},
            source_provider::{SourceArguments, SourceValue},
        },
        dsl::functions::graph::gql_arg,
    };
    let mut chain = Pattern::new();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("r");
    edge.set_property("weight", gql_arg("weight"));
    chain.add_element(node("x", None)).unwrap();
    chain.add_element(edge).unwrap();
    chain.add_element(node("y", None)).unwrap();
    chain.add_element(link(Direction::Outgoing)).unwrap();
    chain.add_element(node("z", Some("c"))).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(chain);
    let mut resolver = DataResolver::new(&graph());
    let args = SourceArguments::from([("weight".into(), SourceValue::Number(2.0))]);
    let cursor = path
        .matches_with_resolver(&mut resolver, Some(&args))
        .unwrap();
    assert_eq!(
        cursor.traversal_plan(0).unwrap().start,
        TraversalStart::Last
    );
    let rows = cursor.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(binding_id(&rows[0], "r").as_deref(), Some("ab2"));
    assert_eq!(resolver.source_context().stats().rows, 5);
}

#[test]
fn endpoint_prefetch_separates_filtered_labels_misses_and_complete_lookups() {
    use crate::collections::dataset::base_frame::data_resolver::DataResolver;
    let mut resolver = DataResolver::new(&graph());
    let mut run = |target: Node| {
        let mut edge = link(Direction::Outgoing);
        edge.set_identifier("r");
        let mut chain = Pattern::new();
        chain.add_element(node("x", Some("a"))).unwrap();
        chain.add_element(edge).unwrap();
        chain.add_element(target).unwrap();
        let mut path = Path::from_graph(graph());
        path.add_pattern(chain);
        let ids = path
            .matches_with_resolver(&mut resolver, None)
            .unwrap()
            .map(|row| binding_id(&row.unwrap(), "r").unwrap())
            .collect::<Vec<_>>();
        (ids, resolver.source_context().stats())
    };
    // Neither parallel Link reaches c. No target request is needed.
    let (ids, stats) = run(node("y", Some("c")));
    assert!(ids.is_empty());
    assert_eq!((stats.lookups, stats.rows), (1, 3));
    let mut miss = node("y", None);
    miss.set_property("name", lit("Cy"));
    for _ in 0..2 {
        let (ids, stats) = run(miss.clone());
        assert!(ids.is_empty());
        assert_eq!((stats.lookups, stats.rows), (2, 3));
    }
    let mut other = node("y", None);
    other.set_label("Other");
    let (ids, stats) = run(other);
    assert!(ids.is_empty());
    assert_eq!((stats.lookups, stats.rows), (3, 3));
    let mut hit = node("y", None);
    hit.set_property("name", lit("Ben"));
    for target in [hit, node("y", None)] {
        let (ids, stats) = run(target);
        assert_eq!(ids, ["ab1", "ab2"]);
        assert_eq!(stats.expansions, 1);
    }
    let mut broad = node("y", None);
    broad.set_labels(vec![]);
    let (ids, stats) = run(broad);
    assert_eq!(ids, ["ab1", "ab2"]);
    assert_eq!((stats.lookups, stats.rows), (6, 6));
}

#[test]
fn reversed_second_hop_prefetch_uses_the_authored_first_nodes_argument() {
    use crate::collections::dataset::{
        base_frame::{
            data_resolver::{DataResolver, TraversalStart},
            source_provider::{SourceArguments, SourceValue},
        },
        dsl::functions::graph::gql_arg,
    };
    let mut first = node("x", None);
    first.set_property("name", gql_arg("speaker"));
    let mut chain = Pattern::new();
    chain.add_element(first).unwrap();
    chain.add_element(link(Direction::Outgoing)).unwrap();
    chain.add_element(node("y", None)).unwrap();
    chain.add_element(link(Direction::Outgoing)).unwrap();
    chain.add_element(node("z", Some("c"))).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(chain);
    for (speaker, expected, returned) in [("Ben", 0, 5), ("Ada", 2, 6)] {
        let args = SourceArguments::from([("speaker".into(), SourceValue::String(speaker.into()))]);
        let mut resolver = DataResolver::new(&graph());
        let cursor = path
            .matches_with_resolver(&mut resolver, Some(&args))
            .unwrap();
        assert_eq!(
            cursor.traversal_plan(0).unwrap().start,
            TraversalStart::Last
        );
        let rows = cursor.collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(rows.len(), expected);
        let stats = resolver.source_context().stats();
        assert_eq!(
            (stats.expansions, stats.lookups, stats.rows),
            (2, 3, returned)
        );
    }
}

#[test]
fn deeper_windows_batch_siblings_without_sharing_link_claims() {
    use crate::collections::dataset::base_frame::data_resolver::DataResolver;
    // Two parallel mentions of t and one of u. The same token ID has three
    // occurrences, so a two-row window ends in the middle of one Link.
    let nodes = GDSDataFrame::new(
        DataFrame::new(
            5,
            vec![
                Series::new("id".into(), ["s", "t", "t", "t", "u"]).into(),
                Series::new(
                    "label".into(),
                    ["Sentence", "Token", "Token", "Token", "Token"],
                )
                .into(),
                Series::new("form".into(), ["sentence", "one", "two", "three", "four"]).into(),
            ],
        )
        .unwrap(),
    );
    let links = GDSDataFrame::new(
        DataFrame::new(
            3,
            vec![
                Series::new("id".into(), ["r1", "r2", "r3"]).into(),
                Series::new("source".into(), ["s", "s", "s"]).into(),
                Series::new("target".into(), ["t", "u", "t"]).into(),
                Series::new("kind".into(), ["MENTIONS"; 3]).into(),
            ],
        )
        .unwrap(),
    );
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    );
    let mut chain = Pattern::new();
    let mut start = node("s", Some("s"));
    start.set_label("Sentence");
    chain.add_element(start).unwrap();
    for (alias, direction, target, label) in [
        ("a", Direction::Outgoing, "token", "Token"),
        ("b", Direction::Incoming, "s", "Sentence"),
        ("c", Direction::Outgoing, "other", "Token"),
    ] {
        let mut edge = link(direction);
        edge.set_type("MENTIONS");
        edge.set_identifier(alias);
        chain.add_element(edge).unwrap();
        let mut end = node(target, None);
        end.set_label(label);
        chain.add_element(end).unwrap();
    }
    let mut path = Path::from_graph(sources.clone());
    path.add_pattern(chain);
    for (limit, expansions) in [(1, 14), (2, 11), (100, 8)] {
        let mut resolver = DataResolver::new(&sources)
            .with_cache_capacity(0)
            .with_max_batch_size(limit)
            .unwrap();
        let mut seen = Vec::new();
        for result in path.matches_with_resolver(&mut resolver, None).unwrap() {
            let row = result.unwrap();
            let super::match_operation::MatchBinding::Node(token) = &row["token"] else {
                panic!()
            };
            let form = token.property("form").unwrap();
            seen.push(format!(
                "{}:{}:{}:{}",
                binding_id(&row, "a").unwrap(),
                form.extract_str().unwrap(),
                binding_id(&row, "b").unwrap(),
                binding_id(&row, "c").unwrap()
            ));
        }
        assert_eq!(
            seen,
            [
                "r1:one:r3:r2",
                "r1:two:r3:r2",
                "r1:three:r3:r2",
                "r3:one:r1:r2",
                "r3:two:r1:r2",
                "r3:three:r1:r2"
            ]
        );
        assert_eq!(resolver.source_context().stats().expansions, expansions);
    }
    let mut resolver = DataResolver::new(&sources)
        .with_cache_capacity(0)
        .with_max_batch_size(2)
        .unwrap();
    let mut cursor = path.matches_with_resolver(&mut resolver, None).unwrap();
    assert!(cursor.next().unwrap().is_ok());
    drop(cursor);
    assert_eq!(resolver.source_context().stats().expansions, 3);
}

#[test]
fn range_checks_properties_from_the_minimum_and_keeps_prefix_evidence() {
    use super::match_operation::{MatchBinding, MatchRow};
    use crate::collections::dataset::base_frame::data_resolver::DataResolver;
    let evidence = |row: &MatchRow| {
        let MatchBinding::Path(route) = &row["route"] else {
            panic!()
        };
        let MatchBinding::Links(edges) = &row["r"] else {
            panic!()
        };
        assert_eq!(node_ids(route), ["a", "b", "c"]);
        assert_eq!(edges.len(), 2);
        assert_eq!(edges[0].end_node.as_ref().unwrap().id().unwrap(), "b");
        assert_eq!(edges[1].record.id(), "bc");
        edges[0].record.id().to_owned()
    };
    for (minimum, weight, expected) in [
        (2, 3_i64, vec!["ab1", "ab2"]),
        (1, 3, vec![]),
        (2, 1, vec![]),
    ] {
        let mut chain = Pattern::new();
        chain.set_identifier(Some("route".into()));
        chain.add_element(node("x", Some("a"))).unwrap();
        let mut edge = link(Direction::Outgoing);
        edge.set_hops(Hops {
            min: minimum,
            max: 2,
        });
        edge.set_identifier("r");
        edge.set_property("weight", lit(weight));
        chain.add_element(edge).unwrap();
        let mut end = node("y", Some("c"));
        end.set_property("name", lit("Cy"));
        chain.add_element(end).unwrap();
        let mut path = Path::from_graph(graph());
        path.add_pattern(chain);
        let mut resolver = DataResolver::new(&graph());
        let actual = path
            .matches_with_resolver(&mut resolver, None)
            .unwrap()
            .map(|row| evidence(&row.unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        let stats = resolver.source_context().stats();
        assert_eq!(stats.scans, 0);
        assert_eq!(stats.expansions, if minimum == 1 { 1 } else { 2 });
        assert_eq!(
            stats.rows,
            match (minimum, weight) {
                (1, _) => 1,
                (2, 3) => 6,
                _ => 4,
            }
        );
        let mut eager = Vec::new();
        while path.next_match().unwrap() {
            eager.push(evidence(path.match_value().unwrap()));
        }
        assert_eq!(eager, actual);
    }
}

#[test]
fn provider_range_yields_zero_before_expanding_and_resumes_incoming_branches() {
    use super::match_operation::MatchBinding;
    use crate::collections::dataset::base_frame::data_resolver::DataResolver;
    let mut chain = Pattern::new();
    chain.set_identifier(Some("route".into()));
    chain.add_element(node("x", Some("c"))).unwrap();
    let mut edge = link(Direction::Incoming);
    edge.set_hops(Hops { min: 0, max: 2 });
    edge.set_identifier("r");
    chain.add_element(edge).unwrap();
    chain.add_element(node("y", None)).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(chain);
    let mut resolver = DataResolver::new(&graph());
    let first = path
        .matches_with_resolver(&mut resolver, None)
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert!(matches!(first["r"], MatchBinding::Null));
    assert_eq!(resolver.source_context().stats().expansions, 0);
    let routes = path
        .matches_with_resolver(&mut resolver, None)
        .unwrap()
        .map(|row| {
            let row = row.unwrap();
            let MatchBinding::Path(route) = &row["route"] else {
                panic!()
            };
            node_ids(route).join("")
        })
        .collect::<Vec<_>>();
    assert_eq!(routes, ["c", "cb", "cba", "cba"]);
    let stats = resolver.source_context().stats();
    assert_eq!((stats.scans, stats.expansions), (0, 2));
}

#[test]
fn provider_range_between_fixed_hops_descends_through_a_rejected_destination() {
    use crate::collections::dataset::base_frame::data_resolver::DataResolver;
    let nodes = crate::tbl_def!(
        (id: ["s","t","l","m","g"]),
        (label: ["Sentence","Token","Lemma","Meaning","Gloss"]),
    )
    .unwrap();
    let edges = crate::tbl_def!(
        (id: ["st","tl","lm","mg"]),
        (source: ["s","t","l","m"]),
        (target: ["t","l","m","g"]),
        (kind: ["CONTAINS","DENOTES","DENOTES","EXPLAINS"]),
    )
    .unwrap();
    let graph = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(edges.lazy()).unwrap(),
    );
    let mut chain = Pattern::new();
    chain.set_identifier(Some("route".into()));
    let mut start = node("s", Some("s"));
    start.set_label("Sentence");
    chain.add_element(start).unwrap();
    for (kind, label) in [
        ("CONTAINS", "Token"),
        ("DENOTES", "Meaning"),
        ("EXPLAINS", "Gloss"),
    ] {
        let mut edge = link(Direction::Outgoing);
        edge.set_type(kind);
        if kind == "DENOTES" {
            edge.set_hops(Hops { min: 1, max: 2 });
        }
        chain.add_element(edge).unwrap();
        let mut end = node(label, None);
        end.set_label(label);
        chain.add_element(end).unwrap();
    }
    let mut resolver = DataResolver::new(&graph).with_cache_capacity(0);
    let mut path = Path::from_graph(graph);
    path.add_pattern(chain);
    let rows = path
        .matches_with_resolver(&mut resolver, None)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
    let super::match_operation::MatchBinding::Path(route) = &rows[0]["route"] else {
        panic!()
    };
    assert_eq!(node_ids(route), ["s", "t", "l", "m", "g"]);
    let stats = resolver.source_context().stats();
    assert_eq!((stats.scans, stats.expansions, stats.lookups), (0, 4, 5));
}

#[test]
fn live_where_selects_the_endpoint_and_rechecks_link_conditions_without_leaking() {
    use crate::collections::dataset::{
        base_frame::{
            data_resolver::{DataResolver, TraversalStart},
            source_provider::{SourceArguments, SourceValue},
        },
        dsl::functions::graph::{gql_arg, gql_col, gql_in, gql_split},
    };
    let mut path = Path::from_graph(graph());
    path.add_pattern(named_pattern("KNOWS"));
    let args = SourceArguments::from([("floor".to_owned(), SourceValue::String("Ada".into()))]);
    let predicate = gql_arg("floor")
        .lt(gql_col("b", "name"))
        .and(gql_in(
            gql_col("b", "name"),
            gql_split(lit("Ben,Ben"), lit(",")),
        ))
        .and(gql_col("r", "weight").gt(lit(1_i64)));
    let mut resolver = DataResolver::new(&graph());
    let cursor = path
        .matches_where(&mut resolver, Some(&args), &predicate)
        .unwrap();
    let plan = cursor.traversal_plan(0).unwrap();
    assert_eq!(
        (plan.start, plan.pushed_terms),
        (TraversalStart::Last, (0, 2))
    );
    let rows = cursor.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(binding_id(&rows[0], "r").as_deref(), Some("ab2"));
    assert_eq!(resolver.source_context().stats().rows, 4);
    assert_eq!(
        path.matches_with_resolver(&mut resolver, None)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn optional_where_null_extends_only_when_no_complete_match_passes() {
    use crate::collections::dataset::{
        base_frame::data_resolver::DataResolver, dsl::functions::graph::gql_col,
    };
    let mut path = Path::from_graph(graph());
    path.add_pattern(named_pattern("KNOWS"));
    path.set_optional_match(true);
    path.bind_match_input(input_node("a"));
    let mut resolver = DataResolver::new(&graph());
    let miss = gql_col("b", "name").gt(lit("Ben"));
    let rows = path
        .matches_where(&mut resolver, None, &miss)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(binding_id(&rows[0], "a").as_deref(), Some("a"));
    assert_eq!(binding_id(&rows[0], "b"), None);
    assert_eq!(binding_id(&rows[0], "r"), None);
    // All three start rows, two parallel Links and Ben reached the resolver.
    assert_eq!(resolver.source_context().stats().rows, 6);
    let hit = gql_col("r", "weight").eq(lit(2_i64));
    let rows = path
        .matches_where(&mut resolver, None, &hit)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(binding_id(&rows[0], "r").as_deref(), Some("ab2"));
}

#[test]
fn node_where_pins_an_id_but_keeps_disjunctions_local_and_checks_scope_first() {
    use crate::collections::dataset::{
        base_frame::data_resolver::DataResolver,
        dsl::functions::graph::{gql_arg, gql_col},
    };
    let mut chain = Pattern::new();
    chain.add_element(node("n", None)).unwrap();
    let mut path = Path::from_graph(graph());
    path.add_pattern(chain);
    let mut resolver = DataResolver::new(&graph());
    for invalid in [
        gql_col("other", "id").eq(lit("a")),
        gql_col("n", "id").eq(gql_arg("unknown")),
        gql_col("n", "id").count(),
    ] {
        assert!(path.matches_where(&mut resolver, None, &invalid).is_err());
    }
    assert_eq!(resolver.source_context().stats().rows, 0);
    let by_id = lit("b").eq(gql_col("n", "id"));
    let rows = path
        .matches_where(&mut resolver, None, &by_id)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(binding_id(&rows[0], "n").as_deref(), Some("b"));
    let stats = resolver.source_context().stats();
    assert_eq!((stats.scans, stats.lookups, stats.rows), (0, 1, 1));
    let either = by_id.or(gql_col("n", "name").eq(lit("Cy")));
    let rows = path
        .matches_where(&mut resolver, None, &either)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(resolver.source_context().stats().rows, 4);
}

#[test]
fn token_lemma_walk_agrees_with_statement_witnesses_and_replay() {
    use crate::collections::dataset::{
        base_frame::{compute::Runner, kg::KnowledgeGraph, statement::Statement},
        dsl::functions::graph::{incoming, matching, node as query_node, outgoing},
    };
    let nodes = crate::tbl_def!(
        (id: ["t1", "t2", "run"]),
        (label: ["Token", "Token", "Lemma"]),
        (form: ["runs", "ran", "run"]),
    )
    .unwrap();
    let links = crate::tbl_def!(
        (id: ["a", "b", "c"]),
        (source: ["t1", "t1", "t2"]),
        (target: ["run", "run", "run"]),
        (kind: ["HAS_LEMMA", "HAS_LEMMA", "HAS_LEMMA"]),
    )
    .unwrap();
    let sources = KnowledgeGraph::new(nodes, links).unwrap().sources();

    // Leave a Token through one analysis and return to it through another.
    let mut token = Node::new(GDSDataFrame::new(DataFrame::empty()));
    token.set_identifier("t");
    token.set_identity(Some(lit("t1")));
    token.set_label("Token");
    token.set_property("form", lit("runs"));
    let mut lemma = Node::new(GDSDataFrame::new(DataFrame::empty()));
    lemma.set_identifier("m");
    lemma.set_label("Lemma");
    let mut forward = Link::new(GDSDataFrame::new(DataFrame::empty()).lazy());
    forward.set_direction(Direction::Outgoing);
    forward.set_type("HAS_LEMMA");
    forward.set_identifier("r");
    let mut backward = Link::new(GDSDataFrame::new(DataFrame::empty()).lazy());
    backward.set_direction(Direction::Incoming);
    backward.set_type("HAS_LEMMA");
    backward.set_identifier("s");
    let mut chain = Pattern::new();
    chain.add_element(token.clone()).unwrap();
    chain.add_element(forward).unwrap();
    chain.add_element(lemma).unwrap();
    chain.add_element(backward).unwrap();
    chain.add_element(token).unwrap();
    let mut live = Path::from_graph(sources.clone());
    live.add_pattern(chain);
    let mut walked = Vec::new();
    while live.next_match().unwrap() {
        let row = live.match_value().unwrap();
        walked.push(["t", "r", "m", "s"].map(|name| binding_id(row, name).unwrap()));
    }
    walked.sort();
    assert_eq!(walked, [["t1", "a", "run", "b"], ["t1", "b", "run", "a"]]);

    let start = query_node("t")
        .with_label("Token")
        .with_identity(lit("t1"))
        .with_property("form", lit("runs"));
    let pattern = matching(
        start,
        [
            outgoing("r", query_node("m").with_label("Lemma")).with_type("HAS_LEMMA"),
            incoming("s", query_node("t")).with_type("HAS_LEMMA"),
        ],
    );
    let query =
        crate::gql_return!(pattern; t.id as token, r.id as first, m.id as lemma, s.id as second);
    let mut runner = Runner::new(Statement::new(query, sources), None).with_provenance();
    runner.run().unwrap();
    let base = runner.base().unwrap();
    let mut projected = Vec::new();
    for (i, evidence) in runner.provenance().iter().enumerate() {
        let ids =
            ["t", "r", "m", "s"].map(|name| evidence.binding(name).unwrap().id.clone().unwrap());
        for (name, id) in ["token", "first", "lemma", "second"].into_iter().zip(&ids) {
            assert_eq!(
                base.node().property(name).unwrap().str().unwrap().get(i),
                Some(id.as_str())
            );
        }
        projected.push(ids);
    }
    projected.sort();
    assert_eq!(projected, walked);
    assert_eq!(
        base.path().collect().unwrap().fingerprint(),
        base.node().fingerprint()
    );
}

#[test]
fn missing_label_metadata_falls_back_per_node_in_both_execution_modes() {
    use crate::collections::dataset::base_frame::{kg::KnowledgeGraph, write_set::WriteSet};
    use crate::collections::dataset::dsl::functions::graph::node as query_node;
    use serde_json::json;
    let data = DataFrame::new(
        3,
        vec![
            Series::new("id".into(), ["t1", "m", "t2"]).into(),
            Series::new(
                "_labels".into(),
                [
                    None,
                    Some(Series::new("".into(), ["Lemma"])),
                    Some(Series::new("".into(), ["Token"])),
                ],
            )
            .into(),
            Series::new("_label".into(), ["Token", "Token", "Lemma"]).into(),
            Series::new("form".into(), ["runs", "run", "ran"]).into(),
        ],
    )
    .unwrap();
    let mut tokens = Node::new(GDSDataFrame::new(data));
    tokens.set_label("Token");
    let mut live = Vec::new();
    while tokens.next().unwrap() {
        live.push(tokens.value().unwrap().id().unwrap().to_owned());
    }
    assert_eq!(live, ["t1", "t2"]);
    let plan = tokens
        .matching(&query_node("t").with_label("Token"))
        .unwrap();
    let selected = Path::from_link(&plan).collect().unwrap();
    assert_eq!(
        selected
            .property("id")
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        live
    );

    // MERGE must find t1 rather than insert a duplicate. Label edits must
    // preserve its fallback label until the final explicit removal.
    let mut graph = KnowledgeGraph::new(
        tokens.into_dataframe(),
        KnowledgeGraph::empty().unwrap().links().clone(),
    )
    .unwrap();
    let mut writes = WriteSet::default();
    writes
        .add(json!({"op":"mergeNode","label":"Token","key":{"form":"runs"},"ref":"$t"}))
        .unwrap();
    writes
        .add(json!({"op":"addLabels","label":"Verb","target":"$t"}))
        .unwrap();
    let outcome = writes.apply_to(&mut graph).unwrap();
    assert_eq!(outcome.ids["$t"], "t1");
    assert_eq!(graph.nodes().row_count(), 3);
    let labels = |graph: &KnowledgeGraph| {
        Node::new(graph.nodes().clone())
            .column()
            .get(0)
            .unwrap()
            .labels()
            .unwrap()
    };
    assert_eq!(labels(&graph), ["Token", "Verb"]);

    // A second label on t1 must not cause the any-label cursor to emit it twice.
    let mut cursor = Node::new(graph.nodes().clone());
    cursor.set_labels(vec!["Token".into(), "Verb".into()]);
    for (all, expected) in [(false, vec!["t1", "t2"]), (true, vec!["t1"])] {
        cursor.reset();
        cursor.set_all_labels(all);
        let mut ids = Vec::new();
        while cursor.next().unwrap() {
            ids.push(cursor.value().unwrap().id().unwrap().to_owned());
        }
        assert_eq!(ids, expected);
    }

    let mut remove = WriteSet::default();
    remove
        .add(json!({"op":"removeLabels","labels":["Token","Verb"],"target":"t1"}))
        .unwrap();
    remove.apply_to(&mut graph).unwrap();
    assert!(labels(&graph).is_empty());
}

#[test]
fn scoped_link_ids_agree_on_a_return_walk_to_the_same_token() {
    use crate::collections::dataset::{
        base_frame::statement::Statement,
        dsl::functions::graph::{incoming, matching, node as role, outgoing},
    };
    let nodes = crate::tbl_def!(
        (id: ["t", "t", "run"]),
        (label: ["Token", "Token", "Lemma"]),
        (_graph: ["text", "other", "lexicon"]),
    )
    .unwrap();
    // Three distinct analyses share a local ID. The fourth starts at a
    // different Token with the same ID and cannot complete a return walk.
    let links = crate::tbl_def!(
        (id: ["1", "1", "1", "1"]),
        (source: ["t", "t", "t", "t"]),
        (target: ["run", "run", "run", "run"]),
        (_leftGraph: ["text", "text", "text", "other"]),
        (_rightGraph: ["lexicon", "lexicon", "lexicon", "lexicon"]),
        (_graph: ["one", "two", "one", "three"]),
        (kind: ["LEMMA", "LEMMA", "STEM", "LEMMA"]),
        (tag: ["a", "b", "c", "d"]),
    )
    .unwrap();
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy()).unwrap(),
        LinkSource::from_lazy(links.lazy()).unwrap(),
    );
    let mut chain = Pattern::new();
    let mut token = node("t", None);
    token.set_label("Token");
    let mut lemma = node("m", None);
    lemma.set_label("Lemma");
    chain.add_element(token.clone()).unwrap();
    for (name, direction, end) in [
        ("r", Direction::Outgoing, lemma),
        ("s", Direction::Incoming, token),
    ] {
        let mut edge = link(direction);
        edge.set_types(vec![]);
        edge.set_identifier(name);
        chain.add_element(edge).unwrap();
        chain.add_element(end).unwrap();
    }
    let mut path = Path::from_graph(sources.clone());
    path.add_pattern(chain);
    let mut walked = 0;
    while path.next_match().unwrap() {
        walked += 1;
    }
    assert_eq!(walked, 6);

    let pattern = matching(
        role("t").with_label("Token"),
        [outgoing("r", role("m")), incoming("s", role("t"))],
    );
    let query = crate::gql_return!(pattern; r.tag as first, s.tag as second);
    let rows = Statement::new(query, sources).run(None, None).unwrap();
    let tags = |name| {
        rows.dataframe()
            .column(name)
            .unwrap()
            .str()
            .unwrap()
            .no_null_iter()
    };
    let mut pairs = tags("first").zip(tags("second")).collect::<Vec<_>>();
    pairs.sort_unstable();
    assert_eq!(
        pairs,
        [
            ("a", "b"),
            ("a", "c"),
            ("b", "a"),
            ("b", "c"),
            ("c", "a"),
            ("c", "b")
        ]
    );
}
