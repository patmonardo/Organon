use super::polars_source::PolarsSourceProvider;
use super::{
    data_resolver::DataResolver,
    database::Database,
    default_graph::DefaultGraph,
    graph_source::{GraphSources, LinkSource, NodeSource},
    source_access::{materialize, LinkSourceAccess, NodeSourceAccess},
    source_context::SourceContext,
    source_provider::*,
};
use crate::collections::dataframe::{
    pl::{DataFrame, NamedFrom, PolarsError, Series},
    GDSDataFrame,
};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

fn nodes() -> GDSDataFrame {
    GDSDataFrame::new(
        DataFrame::new(
            3,
            vec![
                Series::new("id".into(), ["a", "b", "c"]).into(),
                Series::new("label".into(), ["Person", "Person", "Other"]).into(),
                Series::new("age".into(), [Some(20_i64), Some(30), None]).into(),
            ],
        )
        .unwrap(),
    )
}
fn links() -> GDSDataFrame {
    GDSDataFrame::new(
        DataFrame::new(
            3,
            vec![
                Series::new("id".into(), ["ab1", "ab2", "bc"]).into(),
                Series::new("source".into(), ["a", "a", "b"]).into(),
                Series::new("target".into(), ["b", "b", "c"]).into(),
                Series::new("kind".into(), ["KNOWS", "FOLLOWS", "KNOWS"]).into(),
            ],
        )
        .unwrap(),
    )
}
fn sources() -> GraphSources {
    GraphSources::new(
        NodeSource::from_lazy(nodes().lazy()).unwrap(),
        LinkSource::from_lazy(links().lazy()).unwrap(),
    )
}
fn ids(frame: &GDSDataFrame) -> Vec<String> {
    frame
        .get_column("id")
        .unwrap()
        .str()
        .unwrap()
        .into_no_null_iter()
        .map(str::to_owned)
        .collect()
}
#[derive(Default)]
struct Counts {
    opens: AtomicUsize,
    closes: AtomicUsize,
    scans: AtomicUsize,
    lookups: AtomicUsize,
    expands: AtomicUsize,
}
#[derive(Clone, Copy)]
enum Behavior {
    Broad,
    Unsupported,
    DeferredUnsupported,
    Failure,
    EmptyPages,
    Malformed,
}
struct Provider {
    counts: Arc<Counts>,
    behavior: Behavior,
    cacheable: bool,
    close_fails: bool,
}
impl Provider {
    fn new(behavior: Behavior) -> Arc<Self> {
        Arc::new(Self {
            counts: Arc::new(Counts::default()),
            behavior,
            cacheable: false,
            close_fails: false,
        })
    }
    fn pages(&self, frame: GDSDataFrame) -> SourceResult<SourcePages> {
        match self.behavior {
            Behavior::EmptyPages => Ok(Box::new(
                vec![
                    Ok(GDSDataFrame::new(DataFrame::empty())),
                    Ok(frame),
                    Ok(GDSDataFrame::new(DataFrame::empty())),
                ]
                .into_iter(),
            )),
            Behavior::Malformed => Ok(Box::new(
                vec![Ok(GDSDataFrame::new(
                    DataFrame::new(1, vec![Series::new("bad".into(), ["a"]).into()]).unwrap(),
                ))]
                .into_iter(),
            )),
            _ => Ok(Box::new(vec![Ok(frame)].into_iter())),
        }
    }
    fn optional(&self, frame: GDSDataFrame) -> SourceResult<SourcePages> {
        match self.behavior {
            Behavior::Unsupported => Err(SourceError::Unsupported("declined".into())),
            Behavior::DeferredUnsupported => Ok(Box::new(
                vec![
                    Ok(frame.slice(0, 1)),
                    Err(SourceError::Unsupported("deferred decline".into())),
                ]
                .into_iter(),
            )),
            Behavior::Failure => Err(SourceError::Backend(PolarsError::ComputeError(
                "backend exploded".into(),
            ))),
            _ => self.pages(frame),
        }
    }
    fn base(&self) -> BaseSourceCapabilities {
        BaseSourceCapabilities {
            cacheable: self.cacheable,
            max_batch_size: Some(1),
            ..BaseSourceCapabilities::default()
        }
    }
}
impl SourceProvider for Provider {
    fn name(&self) -> &str {
        "test source"
    }
    fn open_read_context(&self) -> SourceResult<ReadSnapshot> {
        self.counts.opens.fetch_add(1, Ordering::SeqCst);
        Ok(Arc::new(7_usize))
    }
    fn close_read_context(&self, snapshot: ReadSnapshot) -> SourceResult<()> {
        assert_eq!(snapshot.downcast_ref::<usize>(), Some(&7));
        self.counts.closes.fetch_add(1, Ordering::SeqCst);
        if self.close_fails {
            Err(SourceError::Response("close failed".into()))
        } else {
            Ok(())
        }
    }
}
impl NodeSourceProvider for Provider {
    fn capabilities(&self) -> NodeSourceCapabilities {
        NodeSourceCapabilities {
            base: self.base(),
            lookup: true,
        }
    }
    fn scan(
        &self,
        request: NodeScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        context.signal.check()?;
        assert_eq!(context.snapshot.downcast_ref::<usize>(), Some(&7));
        assert!(request.options.predicate.is_none()); // No predicate capability advertised.
        self.counts.scans.fetch_add(1, Ordering::SeqCst);
        self.pages(nodes())
    }
    fn lookup(
        &self,
        request: NodeLookupRequest,
        _: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        assert_eq!(request.ids.len(), 1);
        self.counts.lookups.fetch_add(1, Ordering::SeqCst);
        self.optional(nodes())
    }
}
impl LinkSourceProvider for Provider {
    fn capabilities(&self) -> LinkSourceCapabilities {
        LinkSourceCapabilities {
            base: self.base(),
            expand_source: true,
            expand_target: true,
        }
    }
    fn scan(&self, _: LinkScanRequest, _: SourceReadContext) -> SourceResult<SourcePages> {
        self.counts.scans.fetch_add(1, Ordering::SeqCst);
        self.pages(links())
    }
    fn expand(
        &self,
        request: LinkExpandRequest,
        _: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        assert_eq!(request.ids.len(), 1);
        self.counts.expands.fetch_add(1, Ordering::SeqCst);
        self.optional(links())
    }
}

#[test]
fn native_provider_pages_lookup_and_both_stored_endpoint_sides_are_rechecked() {
    let provider = Arc::new(PolarsSourceProvider::new(sources()));
    let node_provider: Arc<dyn NodeSourceProvider> = provider.clone();
    let link_provider: Arc<dyn LinkSourceProvider> = provider;
    let mut context = SourceContext::default();
    let mut request = NodeScanRequest::default();
    request.options.page_size = 1;
    let pages: Vec<_> = context
        .scan_nodes(&node_provider, request.clone())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(pages.len(), 3);
    assert!(pages.iter().all(|page| page.row_count() == 1));
    let access = NodeSourceAccess::new(node_provider).unwrap();
    assert_eq!(
        ids(&access
            .lookup(
                &mut context,
                &["b".into(), "b".into()],
                &request,
                Some("virtual")
            )
            .unwrap()),
        ["b"]
    );
    request.label = Some("Person".into());
    assert_eq!(
        ids(&access.scan(&mut context, &request, None).unwrap()),
        ["a", "b"]
    );
    let access = LinkSourceAccess::new(link_provider).unwrap();
    assert_eq!(
        ids(&access
            .expand(
                &mut context,
                &["a".into()],
                EndpointSide::Source,
                &LinkScanRequest::default(),
                None
            )
            .unwrap()),
        ["ab1", "ab2"]
    );
    assert_eq!(
        ids(&access
            .expand(
                &mut context,
                &["b".into()],
                EndpointSide::Target,
                &LinkScanRequest::default(),
                None
            )
            .unwrap()),
        ["ab1", "ab2"]
    );
    assert_eq!(context.stats().lookups, 1);
    assert_eq!(context.stats().expansions, 2);
}

#[test]
fn contexts_open_once_for_both_provider_interfaces_and_close_exactly_once() {
    let provider = Provider::new(Behavior::Broad);
    let counts = provider.counts.clone();
    let mut context = SourceContext::default();
    let nodes = NodeSourceAccess::new(provider.clone()).unwrap();
    let links = LinkSourceAccess::new(provider).unwrap();
    nodes
        .scan(&mut context, &NodeScanRequest::default(), None)
        .unwrap();
    links
        .scan(&mut context, &LinkScanRequest::default())
        .unwrap();
    assert_eq!(counts.opens.load(Ordering::SeqCst), 1);
    context.close().unwrap();
    context.close().unwrap();
    drop(context);
    assert_eq!(counts.closes.load(Ordering::SeqCst), 1);
}

#[test]
fn access_splits_distinct_ids_and_filters_broad_provider_answers() {
    let provider = Provider::new(Behavior::Broad);
    let counts = provider.counts.clone();
    let access = NodeSourceAccess::new(provider.clone()).unwrap();
    let mut context = SourceContext::default();
    let rows = access
        .lookup(
            &mut context,
            &["a".into(), "b".into(), "a".into()],
            &NodeScanRequest::default(),
            None,
        )
        .unwrap();
    assert_eq!(ids(&rows), ["a", "b"]);
    assert_eq!(counts.lookups.load(Ordering::SeqCst), 2);
    let links = LinkSourceAccess::new(provider).unwrap();
    assert_eq!(
        ids(&links
            .expand(
                &mut context,
                &["a".into(), "b".into()],
                EndpointSide::Source,
                &LinkScanRequest::default(),
                None
            )
            .unwrap()),
        ["ab1", "ab2", "bc"]
    );
    assert_eq!(counts.expands.load(Ordering::SeqCst), 2);
}

#[test]
fn only_unsupported_falls_back_including_a_decline_after_a_partial_page() {
    for behavior in [Behavior::Unsupported, Behavior::DeferredUnsupported] {
        let provider = Provider::new(behavior);
        let counts = provider.counts.clone();
        let node = NodeSourceAccess::new(provider.clone()).unwrap();
        let link = LinkSourceAccess::new(provider).unwrap();
        let mut context = SourceContext::default();
        assert_eq!(
            ids(&node
                .lookup(
                    &mut context,
                    &["a".into(), "b".into()],
                    &NodeScanRequest::default(),
                    None
                )
                .unwrap()),
            ["a", "b"]
        );
        assert_eq!(
            ids(&link
                .expand(
                    &mut context,
                    &["a".into(), "b".into()],
                    EndpointSide::Source,
                    &LinkScanRequest::default(),
                    None
                )
                .unwrap()),
            ["ab1", "ab2", "bc"]
        );
        assert_eq!(counts.scans.load(Ordering::SeqCst), 2);
    }
    let provider = Provider::new(Behavior::Failure);
    let counts = provider.counts.clone();
    let access = NodeSourceAccess::new(provider).unwrap();
    assert!(matches!(
        access.lookup(
            &mut SourceContext::default(),
            &["a".into()],
            &NodeScanRequest::default(),
            None
        ),
        Err(SourceError::Backend(_))
    ));
    assert_eq!(counts.scans.load(Ordering::SeqCst), 0);
}

#[test]
fn empty_pages_do_not_end_reads_and_malformed_records_are_refused() {
    let provider: Arc<dyn NodeSourceProvider> = Provider::new(Behavior::EmptyPages);
    let mut context = SourceContext::default();
    assert_eq!(
        materialize(
            context
                .scan_nodes(&provider, NodeScanRequest::default())
                .unwrap(),
            false
        )
        .unwrap()
        .row_count(),
        3
    );
    assert_eq!(context.stats().pages, 3);
    let bad: Arc<dyn NodeSourceProvider> = Provider::new(Behavior::Malformed);
    let mut pages = context
        .scan_nodes(&bad, NodeScanRequest::default())
        .unwrap();
    assert!(matches!(
        pages.next().unwrap(),
        Err(SourceError::Response(_))
    ));
    assert!(pages.next().is_none());
}

#[test]
fn cancellation_stops_outstanding_pages_and_cached_resolver_reads() {
    let provider: Arc<dyn NodeSourceProvider> = Provider::new(Behavior::EmptyPages);
    let mut context = SourceContext::default();
    let mut pages = context
        .scan_nodes(&provider, NodeScanRequest::default())
        .unwrap();
    assert_eq!(pages.next().unwrap().unwrap().row_count(), 0);
    context.signal().cancel();
    assert!(matches!(pages.next().unwrap(), Err(SourceError::Cancelled)));
    assert!(pages.next().is_none());
    let mut resolver = DataResolver::new(&sources());
    resolver.get_node_data().unwrap();
    resolver.get_node_data().unwrap();
    assert_eq!(resolver.source_context().stats().scans, 1);
    resolver.close().unwrap();
    assert!(resolver.get_node_data().is_err());
}

#[test]
fn resolver_honors_noncacheable_sources_and_closes_all_reads_on_close_errors() {
    let first = Arc::new(Provider {
        counts: Arc::new(Counts::default()),
        behavior: Behavior::Broad,
        cacheable: false,
        close_fails: true,
    });
    let second = Provider::new(Behavior::Broad);
    let first_count = first.counts.clone();
    let second_count = second.counts.clone();
    let mut resolver = DataResolver::from_providers(first, second).unwrap();
    resolver.get_node_data().unwrap();
    resolver.get_node_data().unwrap();
    resolver.get_link_data().unwrap();
    assert_eq!(first_count.scans.load(Ordering::SeqCst), 2);
    assert!(resolver.close().is_err());
    assert_eq!(first_count.closes.load(Ordering::SeqCst), 1);
    assert_eq!(second_count.closes.load(Ordering::SeqCst), 1);
    drop(resolver);
    assert_eq!(first_count.closes.load(Ordering::SeqCst), 1);
}

fn compare(op: PredicateOperator, property: &str, value: SourceValue) -> SourcePredicate {
    SourcePredicate::Compare {
        op,
        property: property.into(),
        value,
    }
}
fn filtered(frame: GDSDataFrame, predicate: SourcePredicate) -> GDSDataFrame {
    let mut plan = frame.lazy();
    let expression = predicate.expression(&mut plan).unwrap();
    plan.filter(expression).collect().unwrap().into()
}
#[test]
fn source_predicates_keep_nulls_booleans_and_incomparable_values_like_fq() {
    assert_eq!(
        ids(&filtered(
            nodes(),
            compare(PredicateOperator::Eq, "age", SourceValue::Number(20.0))
        )),
        ["a", "c"]
    );
    assert_eq!(
        ids(&filtered(
            nodes(),
            compare(PredicateOperator::Gt, "age", SourceValue::Number(25.0))
        )),
        ["b", "c"]
    );
    assert_eq!(
        filtered(
            nodes(),
            compare(PredicateOperator::Eq, "absent", SourceValue::Number(20.0))
        )
        .row_count(),
        0
    );
    assert_eq!(
        filtered(
            nodes(),
            compare(PredicateOperator::Gt, "absent", SourceValue::Number(20.0))
        )
        .row_count(),
        3
    );
    assert_eq!(
        ids(&filtered(
            nodes(),
            SourcePredicate::In {
                property: "age".into(),
                values: Vec::new()
            }
        )),
        ["c"]
    );
    let flags = GDSDataFrame::new(
        DataFrame::new(
            3,
            vec![Series::new("flag".into(), [Some(true), Some(false), None]).into()],
        )
        .unwrap(),
    );
    assert_eq!(
        filtered(
            flags,
            compare(PredicateOperator::Eq, "flag", SourceValue::Bool(true))
        )
        .row_count(),
        3
    );
    let provider = Provider::new(Behavior::Broad);
    let access = NodeSourceAccess::new(provider).unwrap();
    let mut request = NodeScanRequest::default();
    request.options.predicate = Some(compare(
        PredicateOperator::Eq,
        "age",
        SourceValue::Number(20.0),
    ));
    assert_eq!(
        ids(&access
            .scan(&mut SourceContext::default(), &request, None)
            .unwrap()),
        ["a", "c"]
    );
}

#[test]
fn capability_version_batch_limits_and_unsafe_string_pushdown_are_checked() {
    let mut caps = BaseSourceCapabilities::default();
    caps.version = 2;
    assert!(caps.validate().is_err());
    caps.version = 1;
    caps.max_batch_size = Some(0);
    assert!(caps.validate().is_err());
    caps.max_batch_size = None;
    caps.transactions = true;
    assert!(caps.validate().is_err());
    let caps = PredicateCapabilities {
        operators: vec![PredicateOperator::Gt],
        properties: None,
        string_ordering: Some(StringOrdering::Codepoint),
    };
    assert!(caps
        .pushed(&compare(
            PredicateOperator::Gt,
            "name",
            SourceValue::String("a".into())
        ))
        .is_some());
    assert!(caps
        .pushed(&compare(
            PredicateOperator::Gt,
            "name",
            SourceValue::String("😀".into())
        ))
        .is_none());
    let provider = Provider::new(Behavior::Broad);
    let counts = provider.counts.clone();
    let mut context = SourceContext::default();
    let provider: Arc<dyn NodeSourceProvider> = provider;
    assert!(matches!(
        context.lookup_nodes(
            &provider,
            NodeLookupRequest {
                scan: NodeScanRequest::default(),
                ids: vec!["a".into(), "b".into()]
            }
        ),
        Err(SourceError::Request(_))
    ));
    assert_eq!(counts.opens.load(Ordering::SeqCst), 0);
    let mut request = NodeScanRequest::default();
    request.options.page_size = 0;
    assert!(matches!(
        context.scan_nodes(&provider, request),
        Err(SourceError::Request(_))
    ));
}

#[test]
fn named_graph_registry_keeps_id_namespaces_and_endpoint_overrides_distinct() {
    let default = DefaultGraph::new("default", sources()).unwrap();
    let mut graph_sources = sources();
    graph_sources.links = LinkSource::from_lazy(
        GDSDataFrame::new(
            DataFrame::new(
                3,
                vec![
                    Series::new("id".into(), ["ab1", "ab2", "bc"]).into(),
                    Series::new("source".into(), ["a", "a", "b"]).into(),
                    Series::new("target".into(), ["b", "b", "c"]).into(),
                    Series::new("kind".into(), ["KNOWS", "FOLLOWS", "KNOWS"]).into(),
                    Series::new("_leftGraph".into(), ["external", "hr", "hr"]).into(),
                ],
            )
            .unwrap(),
        )
        .lazy(),
    )
    .unwrap();
    let named = DefaultGraph::new("hr", graph_sources).unwrap();
    assert!(default.is_default());
    assert!(!named.is_default());
    assert!(!named.writable());
    assert!(!named.transactional());
    let mut database = Database::default();
    database.bind_graph("default", Some(default)).unwrap();
    database.bind_graph("hr", Some(named.clone())).unwrap();
    assert!(database.default_graph().is_some());
    assert_eq!(database.graphs().len(), 2);
    assert!(database.bind_graph("wrong", Some(named.clone())).is_err());
    let mut context = SourceContext::default();
    let nodes = NodeSourceAccess::new(named.node_provider()).unwrap();
    assert_eq!(
        nodes
            .scan(&mut context, &NodeScanRequest::default(), Some("hr"))
            .unwrap()
            .row_count(),
        3
    );
    assert_eq!(
        nodes
            .scan(&mut context, &NodeScanRequest::default(), Some("default"))
            .unwrap()
            .row_count(),
        0
    );
    let links = LinkSourceAccess::new(named.link_provider()).unwrap();
    assert_eq!(
        ids(&links
            .expand(
                &mut context,
                &["a".into()],
                EndpointSide::Source,
                &LinkScanRequest::default(),
                Some("external")
            )
            .unwrap()),
        ["ab1"]
    );
    assert_eq!(
        ids(&links
            .expand(
                &mut context,
                &["a".into()],
                EndpointSide::Source,
                &LinkScanRequest::default(),
                Some("hr")
            )
            .unwrap()),
        ["ab2"]
    );
    database.bind_graph("default", None).unwrap();
    assert!(database.default_graph().is_none());
    assert!(DefaultGraph::new("virtual", sources()).is_err());
}

#[test]
fn a_named_graph_feeds_path_match_and_survives_the_existing_object_frames() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        core::frame::ConceptDriver,
        link::component::Link,
        node::component::Node,
        path::{component::Path, match_operation::MatchBinding, pattern::Pattern},
    };
    let graph = DefaultGraph::new("hr", sources()).unwrap();
    let mut resolver =
        DataResolver::from_providers(graph.node_provider(), graph.link_provider()).unwrap();
    let mut start = Node::new(GDSDataFrame::new(DataFrame::empty()));
    start.set_identifier("a");
    start.set_label("Person");
    start.set_identity(Some(lit("a")));
    let mut edge = Link::new(GDSDataFrame::new(DataFrame::empty()).lazy());
    edge.set_identifier("r");
    edge.set_type("KNOWS");
    let mut end = Node::new(GDSDataFrame::new(DataFrame::empty()));
    end.set_identifier("b");
    end.set_label("Person");
    let mut pattern = Pattern::new();
    pattern.add_element(start).unwrap();
    pattern.add_element(edge).unwrap();
    pattern.add_element(end).unwrap();
    let mut path = Path::from_link(&Link::new(graph.graph_sources().nodes.scan()));
    path.add_pattern(pattern);
    path.initialize_patterns_with_resolver(&mut resolver)
        .unwrap();
    resolver.close().unwrap();
    // Match and reconstruction both use the materialized candidates.
    assert!(path.next_match().unwrap());
    match &path.match_value().unwrap()["b"] {
        MatchBinding::Node(node) => {
            assert_eq!(node.id().unwrap(), "b");
            assert_eq!(node.namespace(), "hr");
        }
        _ => panic!("expected named-graph Node"),
    }
    let frames = path.frames().unwrap();
    let mut restored = Path::from_frames(&frames).unwrap();
    assert!(restored.next_match().unwrap());
    match &restored.match_value().unwrap()["a"] {
        MatchBinding::Node(node) => assert_eq!(node.namespace(), "hr"),
        _ => unreachable!(),
    }
    assert!(!restored.next_match().unwrap());
}

#[test]
fn definition_metadata_labels_and_types_override_compatibility_columns() {
    let frame = GDSDataFrame::new(
        DataFrame::new(
            1,
            vec![
                Series::new("id".into(), ["a"]).into(),
                Series::new("_label".into(), ["Person"]).into(),
                Series::new("label".into(), ["Wrong"]).into(),
            ],
        )
        .unwrap(),
    );
    let mut request = NodeScanRequest::default();
    request.label = Some("Person".into());
    assert_eq!(
        super::source_access::node_labels(frame, &request)
            .unwrap()
            .row_count(),
        1
    );
    let frame = GDSDataFrame::new(
        DataFrame::new(
            1,
            vec![
                Series::new("id".into(), ["ab"]).into(),
                Series::new("source".into(), ["a"]).into(),
                Series::new("target".into(), ["b"]).into(),
                Series::new("_type".into(), ["KNOWS"]).into(),
                Series::new("kind".into(), ["Wrong"]).into(),
            ],
        )
        .unwrap(),
    );
    let request = LinkScanRequest {
        kind: Some("KNOWS".into()),
        ..LinkScanRequest::default()
    };
    assert_eq!(
        super::source_access::link_kind(frame.lazy(), &request)
            .unwrap()
            .collect()
            .unwrap()
            .height(),
        1
    );
    let object =
        crate::collections::dataset::link::object::LinkObject::from_dataframe(frame).unwrap();
    let mut data = crate::collections::dataset::link::data::LinkData::new(object);
    assert!(data.find("a", 0, super::gql_ir::Direction::Outgoing));
    assert_eq!(data.current(0).unwrap().kind(), Some("KNOWS"));
}

#[test]
fn bound_graph_responses_refuse_null_link_types() {
    use crate::collections::dataframe::{
        col, lit,
        pl::{DataType, Scalar},
    };
    let mut sources = sources();
    sources.links = LinkSource::from_lazy(sources.links.scan().with_columns_exprs(vec![
        lit(Scalar::null(DataType::String)).alias("kind"),
        col("id"),
    ]))
    .unwrap();
    let graph = DefaultGraph::new("default", sources).unwrap();
    let access = LinkSourceAccess::new(graph.link_provider()).unwrap();
    assert!(matches!(
        access.scan(&mut SourceContext::default(), &LinkScanRequest::default()),
        Err(SourceError::Response(_))
    ));
}

mod runner_lifetime {
    use super::super::{
        compute::{BindingOperation, Runner},
        gql_ir::{AstNode, Property},
        statement::Statement,
        statement_source::StatementSourceProvider,
        virtual_statement::VirtualStatement,
    };
    use super::*;
    use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
    use std::sync::Mutex;

    fn select(provider: Arc<dyn NodeSourceProvider>) -> Statement {
        let mut local = sources();
        local.nodes = NodeSource::from_lazy(nodes().slice(0, 0).lazy()).unwrap();
        Statement::new(
            matching(node("n"), []).returning([Property::new("n", "id").alias("id")]),
            local,
        )
        .with_node_provider(provider)
    }

    #[test]
    fn collection_only_subquery_does_not_open_a_link_provider() {
        use crate::collections::dataframe::lit;
        use crate::collections::dataset::dsl::functions::graph::gql_range;
        let provider = Provider::new(Behavior::Broad);
        let query = matching(node("a"), [])
            .where_exists(AstNode::OuterRow.unwind(gql_range(lit(1i64), lit(2i64)), "i"))
            .returning([Property::new("a", "id").alias("id")]);
        let mut runner = Runner::new(
            Statement::new(query, sources()).with_link_provider(provider.clone()),
            None,
        );
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().row_count(), 3);
        assert_eq!(provider.counts.opens.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn links_used_only_inside_exists_share_the_outer_snapshot() {
        let provider = Provider::new(Behavior::Broad);
        let mut local = sources();
        local.links = LinkSource::from_lazy(links().slice(0, 0).lazy()).unwrap();
        let query = matching(node("a"), [])
            .where_exists(matching(node("a"), [outgoing("r", node("b"))]))
            .returning([Property::new("a", "id").alias("id")]);
        let statement = Statement::new(query, local)
            .with_node_provider(provider.clone())
            .with_link_provider(provider.clone());
        let mut runner = Runner::new(statement, None);
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().row_count(), 2);
        assert_eq!(runner.source_stats().scans, 2);
        assert_eq!(provider.counts.opens.load(Ordering::SeqCst), 1);
        assert_eq!(provider.counts.closes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn one_snapshot_across_let_nodes_and_links_and_fresh_on_rerun() {
        let provider = Provider::new(Behavior::Broad);
        let query = matching(node("a"), [outgoing("r", node("b"))])
            .returning([Property::new("r", "id").alias("id")]);
        let statement = Statement::new(query, sources())
            .with_node_provider(provider.clone())
            .with_link_provider(provider.clone());
        let mut runner = Runner::program(
            [BindingOperation::bind(
                "ids",
                select(provider.clone()).with_link_provider(provider.clone()),
            )],
            statement,
            None,
        );
        for attempt in 1..=2 {
            runner.run().unwrap();
            let stats = runner.source_stats();
            assert_eq!((stats.scans, stats.pages, stats.rows), (3, 3, 9));
            assert_eq!(runner.results().unwrap().row_count(), 3);
            runner.base().unwrap().path().collect().unwrap();
            assert_eq!(provider.counts.opens.load(Ordering::SeqCst), attempt);
            assert_eq!(provider.counts.closes.load(Ordering::SeqCst), attempt);
            assert_eq!(provider.counts.scans.load(Ordering::SeqCst), attempt * 3);
            runner.signal().check().unwrap();
        }
        runner.cancel();
        assert!(matches!(runner.run(), Err(SourceError::Cancelled)));
        assert_eq!(runner.source_stats().scans, 0);
        assert!(runner.base().is_none());
    }

    #[test]
    fn refresh_and_virtual_scan_borrow_outer_context() {
        let provider = Provider::new(Behavior::Broad);
        let mut definition = VirtualStatement::default();
        definition.set_statement(Some(select(provider.clone())));
        let virtual_provider = Arc::new(StatementSourceProvider::for_node(
            Arc::new(Mutex::new(definition)),
            None,
        ));
        let load = AstNode::LoadBinding {
            name: "ids".into(),
            variable: "row".into(),
        }
        .returning([Property::new("row", "id").alias("id")]);
        let mut runner = Runner::program(
            [
                BindingOperation::refreshable("ids", select(provider.clone()), 60000),
                BindingOperation::Refresh("ids".into()),
                BindingOperation::bind(
                    "copy",
                    Statement::new(load, sources()).with_node_provider(provider.clone()),
                ),
            ],
            select(virtual_provider),
            None,
        );
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["a", "b", "c"]);
        assert_eq!(runner.source_stats().scans, 4);
        assert_eq!(provider.counts.scans.load(Ordering::SeqCst), 3);
        assert_eq!(provider.counts.opens.load(Ordering::SeqCst), 1);
        assert_eq!(provider.counts.closes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn cleanup_failure_prevents_publication_and_preserves_primary_error() {
        for behavior in [Behavior::Broad, Behavior::Malformed] {
            let mut provider = Provider::new(behavior);
            Arc::get_mut(&mut provider).unwrap().close_fails = true;
            let mut runner = Runner::new(select(provider.clone()), None);
            let error = runner.run().unwrap_err().to_string();
            let malformed = matches!(behavior, Behavior::Malformed);
            assert!(
                error.contains(if malformed {
                    "missing `id`"
                } else {
                    "close failed"
                }),
                "{error}"
            );
            assert_eq!(runner.plan().is_some(), !malformed);
            assert!(runner.base().is_none());
            assert_eq!(provider.counts.closes.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn parent_cancellation_reaches_open_pages_and_close_only_cancels_child() {
        let parent = CancellationToken::default();
        let provider: Arc<dyn NodeSourceProvider> = Provider::new(Behavior::Broad);
        let mut context = SourceContext::for_run(&parent);
        let mut pages = context
            .scan_nodes(&provider, NodeScanRequest::default())
            .unwrap();
        parent.cancel();
        assert!(matches!(pages.next(), Some(Err(SourceError::Cancelled))));
        let parent = CancellationToken::default();
        let mut context = SourceContext::for_run(&parent);
        let child = context.signal();
        context.close().unwrap();
        parent.check().unwrap();
        assert!(matches!(child.check(), Err(SourceError::Cancelled)));
    }

    #[test]
    fn recursive_virtual_scan_fails_and_definition_can_be_corrected() {
        let definition = Arc::new(Mutex::new(VirtualStatement::default()));
        let provider = Arc::new(StatementSourceProvider::for_node(definition.clone(), None));
        definition
            .lock()
            .unwrap()
            .set_statement(Some(select(provider.clone())));
        let mut runner = Runner::new(select(provider), None);
        let error = runner.run().unwrap_err();
        definition
            .lock()
            .unwrap()
            .set_statement(Some(select(Provider::new(Behavior::Broad))));
        assert!(error.to_string().contains("cyclic virtual statement"));
        assert!(runner.base().is_none());
        runner.run().unwrap();
        assert_eq!(runner.results().unwrap().row_count(), 3);
    }
}
