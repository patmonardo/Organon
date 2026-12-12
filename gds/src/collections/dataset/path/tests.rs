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
        frame::{ConceptDriver, ConceptFrames},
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
        .elements
        .iter()
        .filter_map(|item| match item {
            PatternItem::Node(node) => Some(node.id().unwrap().to_owned()),
            _ => None,
        })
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
    chain.add_element(start.clone()).unwrap();
    let mut edge = link(Direction::Incoming);
    edge.set_hops(Hops { min: 2, max: -1 });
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
            for edge in edges {
                assert!(edge.start_node.is_some() && edge.end_node.is_some());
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
    let mut pattern = Pattern::new();
    pattern.add_element(node("start", Some("a"))).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_hops(Hops { min: 2, max: -1 });
    pattern.add_element(edge).unwrap();
    pattern.add_element(node("end", None)).unwrap();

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
fn revised_optional_clause_agrees_with_the_early_polars_optional_link_subset() {
    use super::match_operation::Match;
    use crate::collections::dataset::base_frame::gql_ir::{
        AstNode, LinkPattern, NodePattern, Property,
    };
    let sources = graph();
    let inner = AstNode::Match {
        start: NodePattern::new("a", None).with_identity(lit("a")),
        links: vec![
            LinkPattern {
                variable: None,
                label: Some("KNOWS".into()),
                direction: Direction::Outgoing,
                target: NodePattern::new("b", None),
            },
            LinkPattern {
                variable: None,
                label: Some("KNOWS".into()),
                direction: Direction::Outgoing,
                target: NodePattern::new("c", None),
            },
        ],
    };
    let optional = AstNode::OptionalLink {
        input: Box::new(inner),
        source: "a".into(),
        target: "c".into(),
        variable: "r".into(),
        kind: Some("KNOWS".into()),
    };
    let projected = AstNode::Project {
        input: Box::new(optional),
        property: Property {
            variable: "r".into(),
            name: "id".into(),
        },
    };
    let expected = projected
        .lower_sources(&sources)
        .unwrap()
        .collect()
        .unwrap();
    assert_eq!(expected.height(), 2);
    assert_eq!(expected.columns()[0].null_count(), 2);
    let mut upstream = named_pattern("KNOWS");
    upstream.add_element(link(Direction::Outgoing)).unwrap();
    upstream.add_element(node("c", None)).unwrap();
    let mut first = Match::new(vec![upstream], false);
    first.initialize(&sources).unwrap();
    first.bind_input(input_node("a"));
    let mut definition = Pattern::new();
    definition.add_element(node("a", None)).unwrap();
    let mut edge = link(Direction::Outgoing);
    edge.set_identifier("s");
    definition.add_element(edge).unwrap();
    definition.add_element(node("c", None)).unwrap();
    let mut optional = Match::new(vec![definition], true);
    optional.initialize(&sources).unwrap();
    let mut actual = Vec::new();
    for row in first.run() {
        optional.bind_input(row.unwrap());
        actual.extend(optional.run().collect::<Result<Vec<_>, _>>().unwrap());
    }
    assert_eq!(actual.len(), expected.height());
    assert!(actual.iter().all(|row| binding_id(row, "s").is_none()));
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
