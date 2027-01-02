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
        .no_null_iter()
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
    AgePredicate,
    LinkIdPredicate,
    Unsupported,
    DeferredUnsupported,
    Failure,
    CancelAtEnd,
    EmptyPages,
    Malformed,
}
struct Provider {
    counts: Arc<Counts>,
    behavior: Behavior,
    lookup: bool,
    cacheable: bool,
    close_fails: bool,
    cancel_on_open: Option<CancellationToken>,
}
impl Provider {
    fn new(behavior: Behavior) -> Arc<Self> {
        Arc::new(Self {
            counts: Arc::new(Counts::default()),
            behavior,
            lookup: true,
            cacheable: false,
            close_fails: false,
            cancel_on_open: None,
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
        if let Some(signal) = &self.cancel_on_open {
            signal.cancel();
        }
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
    fn estimate(&self, request: &NodeScanRequest) -> Option<usize> {
        match request.label.as_deref()? {
            "Person" => Some(2),
            "Other" => Some(1),
            _ => None,
        }
    }

    fn capabilities(&self) -> NodeSourceCapabilities {
        NodeSourceCapabilities {
            base: BaseSourceCapabilities {
                predicates: matches!(self.behavior, Behavior::AgePredicate).then(|| {
                    PredicateCapabilities {
                        operators: vec![PredicateOperator::Eq],
                        properties: Some(vec!["age".into()]),
                        ..Default::default()
                    }
                }),
                ..self.base()
            },
            lookup: self.lookup,
        }
    }
    fn scan(
        &self,
        request: NodeScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        context.signal.check()?;
        assert_eq!(context.snapshot.downcast_ref::<usize>(), Some(&7));
        if matches!(self.behavior, Behavior::AgePredicate) {
            assert_eq!(
                request.options.predicate,
                Some(SourcePredicate::And(vec![compare(
                    PredicateOperator::Eq,
                    "age",
                    SourceValue::Number(30.0)
                )]))
            );
        } else {
            assert!(request.options.predicate.is_none());
        }
        self.counts.scans.fetch_add(1, Ordering::SeqCst);
        if matches!(self.behavior, Behavior::CancelAtEnd) {
            let first = std::iter::once(Ok(nodes().slice(0, 1)));
            return Ok(Box::new(first.chain(std::iter::from_fn(move || {
                context.signal.cancel();
                None
            }))));
        }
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
            base: BaseSourceCapabilities {
                predicates: matches!(self.behavior, Behavior::LinkIdPredicate).then(|| {
                    PredicateCapabilities {
                        operators: vec![PredicateOperator::Eq],
                        properties: Some(vec!["id".into()]),
                        ..Default::default()
                    }
                }),
                ..self.base()
            },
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
        if matches!(self.behavior, Behavior::LinkIdPredicate) {
            assert_eq!(
                request.scan.options.predicate,
                Some(SourcePredicate::And(vec![compare(
                    PredicateOperator::Eq,
                    "id",
                    SourceValue::String("ab1".into())
                )]))
            );
        }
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
fn cancellation_during_open_closes_the_snapshot_without_dispatching_a_scan() {
    let mut context = SourceContext::default();
    let mut provider = Provider::new(Behavior::Broad);
    Arc::get_mut(&mut provider).unwrap().cancel_on_open = Some(context.signal());
    let counts = provider.counts.clone();
    let provider: Arc<dyn LinkSourceProvider> = provider;
    assert!(matches!(
        context.scan_links(&provider, LinkScanRequest::default()),
        Err(SourceError::Cancelled)
    ));
    context.close().unwrap();
    assert_eq!(counts.opens.load(Ordering::SeqCst), 1);
    assert_eq!(counts.closes.load(Ordering::SeqCst), 1);
    assert_eq!(counts.scans.load(Ordering::SeqCst), 0);
    assert_eq!(context.stats().scans, 0);
}

#[test]
fn cancellation_at_end_of_stream_cannot_cache_a_partial_node_table() {
    let mut provider = Provider::new(Behavior::CancelAtEnd);
    Arc::get_mut(&mut provider).unwrap().cacheable = true;
    let mut resolver = DataResolver::from_providers(provider.clone(), provider.clone()).unwrap();
    assert!(resolver.get_node_data().is_err());
    assert_eq!(resolver.source_context().stats().rows, 1);
    assert_eq!(resolver.cache_stats().weight, 0);
    resolver.close().unwrap();
    assert_eq!(provider.counts.closes.load(Ordering::SeqCst), 1);
}

#[test]
fn resolver_honors_noncacheable_sources_and_closes_all_reads_on_close_errors() {
    let first = Arc::new(Provider {
        lookup: true,
        counts: Arc::new(Counts::default()),
        behavior: Behavior::Broad,
        cacheable: false,
        close_fails: true,
        cancel_on_open: None,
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
        super::source_access::node_labels(frame.lazy(), &request)
            .unwrap()
            .collect()
            .unwrap()
            .height(),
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
        bindings::Bindings,
        compute::{BindingOperation, Runner},
        gql_ir::{AstNode, Property},
        statement::Statement,
        statement_source::StatementSourceProvider,
        virtual_statement::VirtualStatement,
    };
    use super::*;
    use crate::collections::dataset::dsl::functions::graph::{incoming, matching, node, outgoing};
    use std::sync::Mutex;

    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_arg, gql_binding, gql_col, gql_in, gql_split,
    };

    fn native_statement(query: AstNode) -> Statement {
        let provider = Arc::new(PolarsSourceProvider::new(sources()));
        Statement::new(query, sources())
            .with_node_provider(provider.clone())
            .with_link_provider(provider)
    }

    #[test]
    fn statement_rebinds_id_lookup_and_keeps_polars_and_provenance_in_agreement() {
        let query = matching(node("n"), [])
            .where_expr(gql_arg("who").eq(gql_col("n", "id")))
            .returning([Property::new("n", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(query), None).with_provenance();
        for id in ["b", "a"] {
            runner.set_args(Some(SourceArguments::from([(
                "who".into(),
                SourceValue::String(id.into()),
            )])));
            runner.run().unwrap();
            let stats = runner.source_stats();
            assert_eq!((stats.scans, stats.lookups, stats.rows), (0, 1, 1));
            assert_eq!(ids(runner.results().unwrap()), [id]);
            assert_eq!(runner.provenance()[0].nodes[0].id.as_deref(), Some(id));
        }
    }

    #[test]
    fn statement_argument_equality_uses_lookup_only_before_a_row_limit() {
        let query = matching(node("n"), []);
        for (input, expected, reads) in [
            (query.clone(), vec!["b"], (0, 1)),
            (query.limit(1), vec![], (1, 0)),
        ] {
            let filtered = AstNode::ArgumentEquals {
                input: Box::new(input),
                property: Property::new("n", "id"),
                argument: "who".into(),
            }
            .returning([Property::new("n", "id").alias("id")]);
            let args = SourceArguments::from([("who".into(), SourceValue::String("b".into()))]);
            let mut runner = Runner::new(native_statement(filtered), Some(args));
            runner.run().unwrap();
            assert_eq!(ids(runner.results().unwrap()), expected);
            let stats = runner.source_stats();
            assert_eq!((stats.scans, stats.lookups), reads);
        }
    }

    #[test]
    fn statement_does_not_move_a_where_across_limit_or_extract_one_side_of_or() {
        let query = matching(node("n"), []);
        let select_b = gql_col("n", "id").eq(lit("b"));
        let either = select_b.clone().or(gql_col("n", "id").eq(lit("c")));
        for (input, expected) in [
            (query.clone().limit(1).where_expr(select_b), vec![]),
            (query.where_expr(either), vec!["b", "c"]),
        ] {
            let mut runner = Runner::new(
                native_statement(input.returning([Property::new("n", "id").alias("id")])),
                None,
            );
            runner.run().unwrap();
            assert_eq!(ids(runner.results().unwrap()), expected);
            assert_eq!(runner.source_stats().rows, 3);
        }
    }

    #[test]
    fn statement_pushes_range_and_membership_and_rechecks_null_candidates() {
        let query = matching(node("n"), [])
            .where_expr(gql_binding("min").lt(gql_col("n", "age")).and(gql_in(
                gql_col("n", "id"),
                gql_split(lit("a,b,c"), lit(",")),
            )))
            .returning([Property::new("n", "id").alias("id")]);
        let mut runner = Runner::program(
            [BindingOperation::scalar("min", 20)],
            native_statement(query),
            None,
        );
        runner.run().unwrap();
        // The provider keeps the null age. The original WHERE rejects it.
        assert_eq!(runner.source_stats().rows, 2);
        assert_eq!(ids(runner.results().unwrap()), ["b"]);
    }

    #[test]
    fn statement_shared_tables_keep_both_endpoints_and_distinct_link_witnesses() {
        let pattern = matching(node("s"), [outgoing("r", node("t"))]);
        let target = gql_col("t", "id").eq(lit("b"));
        for (predicate, expected_rows) in [
            (target.clone(), 5),
            (target.and(gql_col("s", "id").eq(lit("a"))), 4),
        ] {
            let query = pattern
                .clone()
                .where_expr(predicate)
                .returning([Property::new("r", "id").alias("id")]);
            let mut runner = Runner::new(native_statement(query), None).with_provenance();
            runner.run().unwrap();
            assert_eq!(ids(runner.results().unwrap()), ["ab1", "ab2"]);
            assert_eq!(runner.source_stats().rows, expected_rows);
            assert_eq!(runner.source_stats().expansions, 1);
            let witnesses = runner
                .provenance()
                .iter()
                .map(|row| row.links[0].id.as_deref().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(witnesses, ["ab1", "ab2"]);
        }
    }

    #[test]
    fn statement_derives_start_ids_from_each_runs_node_snapshot() {
        let query = matching(node("s"), [outgoing("r", node("t"))])
            .where_expr(gql_col("s", "age").eq(gql_arg("age")))
            .returning([Property::new("r", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(query.clone()), None).with_provenance();
        for (age, expected) in [(20.0, vec!["ab1", "ab2"]), (30.0, vec!["bc"])] {
            let args = SourceArguments::from([("age".into(), SourceValue::Number(age))]);
            let mut local =
                Runner::new(Statement::new(query.clone(), sources()), Some(args.clone()));
            local.run().unwrap();
            runner.set_args(Some(args));
            runner.run().unwrap();
            let actual = ids(runner.results().unwrap());
            assert_eq!(actual, ids(local.results().unwrap()));
            assert_eq!(actual, expected);
            let witnesses = runner
                .provenance()
                .iter()
                .map(|row| row.links[0].id.as_deref().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(witnesses, expected);
            let stats = runner.source_stats();
            assert_eq!(
                (stats.scans, stats.expansions, stats.rows),
                (1, 1, 3 + expected.len())
            );
        }
    }

    #[test]
    fn statement_rechecks_nullable_target_after_derived_expansion() {
        let query = matching(node("s"), [outgoing("r", node("t"))])
            .where_expr(gql_col("t", "age").eq(lit(30_i64)))
            .returning([Property::new("r", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(query), None).with_provenance();
        runner.run().unwrap();
        // The conservative filter keeps c's null age. WHERE removes bc.
        let stats = runner.source_stats();
        assert_eq!((stats.scans, stats.expansions, stats.rows), (1, 1, 6));
        assert_eq!(ids(runner.results().unwrap()), ["ab1", "ab2"]);
        assert_eq!(runner.provenance().len(), 2);
    }

    #[test]
    fn statement_derives_shared_target_from_label_and_property() {
        let query = matching(
            node("s"),
            [
                outgoing(
                    "r",
                    node("t")
                        .with_label("Person")
                        .with_property("age", lit(30_i64)),
                ),
                incoming("q", node("u")),
            ],
        )
        .returning([Property::new("q", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(query), None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["ab2", "ab1"]);
        let stats = runner.source_stats();
        assert_eq!((stats.scans, stats.expansions, stats.rows), (1, 1, 5));
    }

    #[test]
    fn statement_derived_ids_respect_batch_limit_and_preserve_empty_result_schema() {
        for (label, expected) in [
            ("Person", vec!["KNOWS", "FOLLOWS", "KNOWS"]),
            ("Absent", vec![]),
        ] {
            let query = matching(node("s").with_label(label), [outgoing("r", node("t"))])
                .returning([Property::new("r", "kind").alias("id")]);
            let statement = Statement::new(query, sources())
                .with_node_provider(Arc::new(PolarsSourceProvider::new(sources())))
                .with_link_provider(Provider::new(Behavior::Broad));
            let mut runner = Runner::new(statement, None);
            runner.run().unwrap();
            assert_eq!(ids(runner.results().unwrap()), expected);
            let stats = runner.source_stats();
            assert_eq!((stats.scans, stats.expansions), (2, 0));
        }
    }

    #[test]
    fn empty_role_uses_the_override_link_schema_without_reading_pages() {
        let mut graph = sources();
        let links = DataFrame::new(
            1,
            vec![
                Series::new("id".into(), ["ab"]).into(),
                Series::new("source".into(), ["a"]).into(),
                Series::new("target".into(), ["b"]).into(),
                Series::new("weight".into(), [42_i64]).into(),
            ],
        )
        .unwrap();
        graph.links = LinkSource::from_lazy(GDSDataFrame::new(links).lazy()).unwrap();
        let provider = Arc::new(PolarsSourceProvider::new(graph));
        let input = matching(
            node("s").with_identity(lit("a")),
            [outgoing("r", node("t").with_label("Absent"))],
        );
        let make_runner = |query| {
            let statement = Statement::new(query, sources())
                .with_node_provider(provider.clone())
                .with_link_provider(provider.clone());
            Runner::new(statement, None).with_provenance()
        };
        let mut runner = make_runner(
            input
                .clone()
                .returning([Property::new("r", "weight").alias("weight")]),
        );
        runner.run().unwrap();
        let stats = runner.source_stats();
        assert_eq!(
            (stats.scans, stats.expansions, stats.pages, stats.rows),
            (1, 0, 1, 3)
        );
        assert!(runner.provenance().is_empty());
        let weight = runner.results().unwrap().get_column("weight").unwrap();
        assert_eq!(weight.i64().unwrap().len(), 0);

        // The authored local table has kind. The override does not.
        let mut invalid = make_runner(input.returning([Property::new("r", "kind").alias("kind")]));
        assert!(invalid.run().unwrap_err().to_string().contains("kind"));
        assert_eq!(invalid.source_stats().pages, 1);
    }

    #[test]
    fn empty_required_hop_keeps_global_count_and_has_no_link_witnesses() {
        use super::super::gql_ir::Reducer;
        let query = matching(
            node("s").with_identity(lit("a")),
            [
                outgoing("r", node("t").with_label("Absent")),
                outgoing("q", node("u")),
            ],
        )
        .aggregate([], [Reducer::Count.of(gql_col("q", "kind"), "n")]);
        let mut runner = Runner::new(native_statement(query), None).with_provenance();
        runner.run().unwrap();
        let n = runner.results().unwrap().get_column("n").unwrap();
        assert_eq!(n.u32().unwrap().get(0), Some(0));
        assert_eq!(runner.provenance().len(), 1);
        assert!(runner.provenance()[0].links.is_empty());
        let stats = runner.source_stats();
        assert_eq!((stats.scans, stats.expansions, stats.rows), (1, 0, 3));
    }

    #[test]
    fn empty_node_snapshot_skips_even_an_unconstrained_link_scan() {
        let mut graph = sources();
        graph.nodes = NodeSource::from_lazy(nodes().slice(0, 0).lazy()).unwrap();
        let query = matching(node("s"), [outgoing("r", node("t"))])
            .returning([Property::new("r", "kind").alias("id")]);
        let statement =
            native_statement(query).with_node_provider(Arc::new(PolarsSourceProvider::new(graph)));
        let mut runner = Runner::new(statement, None);
        runner.run().unwrap();
        assert!(ids(runner.results().unwrap()).is_empty());
        let stats = runner.source_stats();
        assert_eq!(
            (stats.scans, stats.expansions, stats.pages, stats.rows),
            (1, 0, 1, 0)
        );
    }

    #[test]
    fn statement_batches_distinct_start_ids_in_both_directions() {
        for (hop, list, expected) in [
            (outgoing("r", node("t")), "b,a,b", ["ab1", "ab2", "bc"]),
            (incoming("r", node("t")), "c,b,c", ["ab1", "ab2", "bc"]),
        ] {
            let query = matching(node("s"), [hop])
                .where_expr(gql_in(gql_col("s", "id"), gql_split(lit(list), lit(","))))
                .returning([Property::new("r", "id").alias("id")]);
            // Each request accepts one ID and returns every Link. Rechecks
            // must keep the two parallel witnesses exactly once.
            let statement =
                Statement::new(query, sources()).with_link_provider(Provider::new(Behavior::Broad));
            let mut runner = Runner::new(statement, None).with_provenance();
            runner.run().unwrap();
            assert_eq!(ids(runner.results().unwrap()), expected);
            let witnesses = runner
                .provenance()
                .iter()
                .map(|row| row.links[0].id.as_deref().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(witnesses, expected);
            let stats = runner.source_stats();
            assert_eq!((stats.scans, stats.expansions), (0, 2));
        }
    }

    #[test]
    fn statement_far_ids_require_a_single_ordered_expansion() {
        let query = matching(node("s"), [outgoing("r", node("t"))])
            .where_expr(gql_in(
                gql_col("t", "id"),
                gql_split(lit("c,b,c"), lit(",")),
            ))
            .returning([Property::new("r", "id").alias("id")]);
        let statement = Statement::new(query.clone(), sources())
            .with_link_provider(Provider::new(Behavior::Broad));
        let mut runner = Runner::new(statement, None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["ab1", "ab2", "bc"]);
        assert_eq!(
            (
                runner.source_stats().scans,
                runner.source_stats().expansions
            ),
            (1, 0)
        );

        // Interleave targets of the same starting Node. Grouping by ID
        // would change the first two rows observed by LIMIT.
        let records = GDSDataFrame::new(
            DataFrame::new(
                4,
                vec![
                    Series::new("id".into(), ["ac1", "aa", "ab", "ac2"]).into(),
                    Series::new("source".into(), ["a", "a", "a", "a"]).into(),
                    Series::new("target".into(), ["c", "a", "b", "c"]).into(),
                ],
            )
            .unwrap(),
        );
        let mut graph = sources();
        graph.links = LinkSource::from_lazy(records.lazy()).unwrap();
        let statement = Statement::new(query.limit(2), sources())
            .with_link_provider(Arc::new(PolarsSourceProvider::new(graph)));
        let mut runner = Runner::new(statement, None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["ac1", "ab"]);
        let stats = runner.source_stats();
        assert_eq!((stats.scans, stats.expansions, stats.rows), (0, 1, 3));
    }

    #[test]
    fn statement_unions_start_ids_across_hops_without_losing_the_second_link() {
        let query = matching(
            node("s").with_identity(lit("a")),
            [
                outgoing("r", node("t").with_identity(lit("b"))),
                outgoing("q", node("u")),
            ],
        )
        .returning([Property::new("q", "id").alias("id")]);
        let statement =
            Statement::new(query, sources()).with_link_provider(Provider::new(Behavior::Broad));
        let mut runner = Runner::new(statement, None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["bc", "bc"]);
        assert_eq!(runner.source_stats().expansions, 2);
    }

    #[test]
    fn statement_incoming_expansion_rebinds_and_keeps_link_terms() {
        let query = matching(node("s"), [incoming("r", node("t"))])
            .where_expr(
                gql_col("s", "id")
                    .eq(gql_arg("who"))
                    .and(gql_col("r", "kind").eq(lit("KNOWS"))),
            )
            .returning([Property::new("r", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(query), None).with_provenance();
        for (who, edge) in [("b", "ab1"), ("c", "bc")] {
            runner.set_args(Some(SourceArguments::from([(
                "who".into(),
                SourceValue::String(who.into()),
            )])));
            runner.run().unwrap();
            assert_eq!(ids(runner.results().unwrap()), [edge]);
            assert_eq!(runner.provenance()[0].links[0].id.as_deref(), Some(edge));
            let stats = runner.source_stats();
            assert_eq!((stats.scans, stats.expansions, stats.rows), (1, 1, 4));
        }
    }

    #[test]
    fn statement_expands_only_when_all_hops_share_a_stored_endpoint() {
        for (second, expansions) in [(incoming("q", node("u")), 1), (outgoing("q", node("u")), 0)] {
            let query = matching(
                node("s"),
                [outgoing("r", node("t").with_identity(lit("b"))), second],
            )
            .returning([Property::new("q", "id").alias("id")]);
            let mut local = Runner::new(Statement::new(query.clone(), sources()), None);
            local.run().unwrap();
            let mut runner = Runner::new(native_statement(query), None);
            runner.run().unwrap();
            let expected = ids(local.results().unwrap());
            assert_eq!(expected.len(), 2);
            assert_eq!(ids(runner.results().unwrap()), expected);
            assert_eq!(runner.source_stats().expansions, expansions);
        }
    }

    #[test]
    fn statement_expansion_rechecks_and_discards_partial_unsupported_pages() {
        let query = matching(
            node("s"),
            [incoming("r", node("t").with_identity(lit("b")))],
        )
        .returning([Property::new("r", "id").alias("id")]);
        for behavior in [
            Behavior::Broad,
            Behavior::DeferredUnsupported,
            Behavior::Failure,
        ] {
            let provider = Provider::new(behavior);
            let counts = provider.counts.clone();
            let statement = Statement::new(query.clone(), sources()).with_link_provider(provider);
            let mut runner = Runner::new(statement, None);
            let result = runner.run();
            if matches!(behavior, Behavior::Failure) {
                assert!(result.unwrap_err().to_string().contains("backend exploded"));
            } else {
                result.unwrap();
                assert_eq!(ids(runner.results().unwrap()), ["bc"]);
            }
            assert_eq!(counts.expands.load(Ordering::SeqCst), 1);
            assert_eq!(
                counts.scans.load(Ordering::SeqCst),
                usize::from(matches!(behavior, Behavior::DeferredUnsupported))
            );
        }
    }

    #[test]
    fn optional_link_and_nested_match_protect_other_uses_of_a_shared_source() {
        let input = matching(
            node("s").with_identity(lit("a")),
            [outgoing("r", node("t"))],
        )
        .where_expr(gql_col("r", "kind").eq(lit("FOLLOWS")));
        let direct = input
            .clone()
            .returning([Property::new("r", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(direct), None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["ab2"]);
        assert_eq!(runner.source_stats().rows, 4);
        // The first clause needs FOLLOWS, the second needs KNOWS.
        // Filtering the shared provider by the first clause loses ab1.
        let successive = input
            .clone()
            .then_match(node("s"), [outgoing("other", node("t")).with_type("KNOWS")])
            .returning([Property::new("other", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(successive), None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["ab1"]);
        assert_eq!(runner.source_stats().rows, 6);

        let optional = AstNode::OptionalLink {
            input: Box::new(input),
            source: "s".into(),
            target: "t".into(),
            variable: "other".into(),
            kind: Some("KNOWS".into()),
        }
        .returning([Property::new("other", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(optional), None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["ab1"]);
        assert_eq!(runner.source_stats().rows, 6);
        let nested = matching(node("s"), [])
            .where_expr(gql_col("s", "id").eq(lit("a")))
            .where_exists(matching(node("s"), [outgoing("r", node("t"))]))
            .returning([Property::new("s", "id").alias("id")]);
        let mut runner = Runner::new(native_statement(nested), None);
        runner.run().unwrap();
        assert_eq!(ids(runner.results().unwrap()), ["a"]);
        assert_eq!(runner.source_stats().rows, 6);
    }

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
    fn cancellation_after_a_partial_read_discards_staged_writes_and_bindings() {
        let provider = Provider::new(Behavior::CancelAtEnd);
        let mut graph = sources().collect_graph().unwrap();
        let mut bindings = Bindings::default();
        let mut runner = Runner::program(
            [
                BindingOperation::scalar("tag", "staged"),
                BindingOperation::Write(
                    serde_json::json!({"op":"createNode","ref":"$t","label":"Token"}),
                ),
            ],
            select(provider.clone()),
            None,
        )
        .with_provenance();

        assert!(matches!(
            runner.run_on_with_bindings(&mut graph, &mut bindings),
            Err(SourceError::Cancelled)
        ));
        assert_eq!(runner.source_stats().rows, 1);
        assert_eq!(provider.counts.closes.load(Ordering::SeqCst), 1);
        assert_eq!(graph.nodes().row_count(), 3);
        assert!(!bindings.has("tag"));
        assert!(runner.write_result().is_none());
        assert!(runner.write_provenance().is_empty());
        assert!(runner.base().is_none() && runner.plan().is_none());
    }

    #[test]
    fn provider_cleanup_failure_rolls_back_runner_writes() {
        let mut provider = Provider::new(Behavior::Broad);
        Arc::get_mut(&mut provider).unwrap().close_fails = true;
        let mut graph = sources().collect_graph().unwrap();
        let mut runner = Runner::program(
            [BindingOperation::Write(
                serde_json::json!({"op":"createNode","ref":"$t","label":"Token"}),
            )],
            select(provider),
            None,
        );
        assert!(runner
            .run_on(&mut graph)
            .unwrap_err()
            .to_string()
            .contains("close failed"));
        assert_eq!(graph.nodes().row_count(), 3);
        assert!(runner.write_result().is_none());
        assert!(runner.plan().is_none());
        assert!(runner.results().is_none());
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

#[test]
fn live_path_expands_from_the_stored_side_and_prefetches_parallel_targets_once() {
    use super::gql_ir::Direction;
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        link::component::Link,
        node::component::Node,
        path::{component::Path, match_operation::MatchBinding, pattern::Pattern},
    };
    for (direction, anchor, target) in [
        (Direction::Outgoing, "a", "b"),
        (Direction::Incoming, "b", "a"),
    ] {
        let mut start = Node::new(nodes());
        start.set_property("age", lit(if anchor == "a" { 20_i64 } else { 30_i64 }));
        let mut edge = Link::new(links().lazy());
        edge.set_direction(direction);
        edge.set_identifier("r");
        let mut end = Node::new(nodes());
        end.set_identifier("end");
        let mut chain = Pattern::new();
        chain.add_element(start).unwrap();
        chain.add_element(edge).unwrap();
        chain.add_element(end).unwrap();
        let mut path = Path::from_graph(sources());
        path.add_pattern(chain);
        for behavior in [
            Behavior::Broad,
            Behavior::DeferredUnsupported,
            Behavior::Failure,
        ] {
            let provider = Provider::new(behavior);
            let counts = provider.counts.clone();
            let mut resolver = DataResolver::from_providers(provider.clone(), provider).unwrap();
            let mut cursor = path.matches_with_resolver(&mut resolver, None).unwrap();
            assert_eq!(counts.scans.load(Ordering::SeqCst), 1);
            assert_eq!(counts.expands.load(Ordering::SeqCst), 0);
            assert_eq!(counts.lookups.load(Ordering::SeqCst), 0);
            if matches!(behavior, Behavior::Failure) {
                assert!(cursor
                    .next()
                    .unwrap()
                    .unwrap_err()
                    .to_string()
                    .contains("backend exploded"));
                assert!(cursor.next().is_none());
                assert_eq!(counts.scans.load(Ordering::SeqCst), 1);
                assert_eq!(counts.lookups.load(Ordering::SeqCst), 0);
            } else {
                let mut seen = Vec::new();
                for result in cursor.by_ref() {
                    let row = result.unwrap();
                    let MatchBinding::Node(node) = &row["end"] else {
                        panic!()
                    };
                    let MatchBinding::Link(link) = &row["r"] else {
                        panic!()
                    };
                    assert_eq!(node.id().unwrap(), target);
                    seen.push(link.record.id().to_owned());
                }
                assert_eq!(seen, ["ab1", "ab2"]);
                assert_eq!(counts.lookups.load(Ordering::SeqCst), 1);
                assert_eq!(
                    counts.scans.load(Ordering::SeqCst),
                    if matches!(behavior, Behavior::Broad) {
                        1
                    } else {
                        3
                    }
                );
            }
            assert_eq!(counts.expands.load(Ordering::SeqCst), 1);
            assert_eq!(counts.opens.load(Ordering::SeqCst), 1);
            drop(cursor);
            resolver.close().unwrap();
            assert_eq!(counts.closes.load(Ordering::SeqCst), 1);
        }
    }
}

#[test]
fn polars_hop_prefetch_preserves_link_order_and_destination_namespaces() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        link::component::Link,
        node::component::Node,
        path::{component::Path, match_operation::MatchBinding, pattern::Pattern},
    };
    let vertices = GDSDataFrame::new(
        DataFrame::new(
            4,
            vec![
                Series::new("id".into(), ["s", "a", "a", "b"]).into(),
                Series::new("_graph".into(), ["sentences", "one", "two", "one"]).into(),
            ],
        )
        .unwrap(),
    );
    let edges = GDSDataFrame::new(
        DataFrame::new(
            3,
            vec![
                Series::new("id".into(), ["r1", "r2", "r3"]).into(),
                Series::new("source".into(), ["s", "s", "s"]).into(),
                Series::new("target".into(), ["b", "a", "a"]).into(),
                Series::new("_leftGraph".into(), ["sentences"; 3]).into(),
                Series::new("_rightGraph".into(), ["one", "two", "one"]).into(),
            ],
        )
        .unwrap(),
    );
    let graph = GraphSources::new(
        NodeSource::from_lazy(vertices.lazy()).unwrap(),
        LinkSource::from_lazy(edges.lazy()).unwrap(),
    );
    let mut start = Node::new(vertices.clone());
    start.set_identity(Some(lit("s")));
    let mut end = Node::new(vertices);
    end.set_identifier("token");
    let mut pattern = Pattern::new();
    pattern.add_element(start).unwrap();
    pattern.add_element(Link::new(edges.lazy())).unwrap();
    pattern.add_element(end).unwrap();
    let mut resolver = DataResolver::new(&graph);
    let mut path = Path::from_graph(graph);
    path.add_pattern(pattern);
    let mut seen = Vec::new();
    for row in path.matches_with_resolver(&mut resolver, None).unwrap() {
        let row = row.unwrap();
        let MatchBinding::Node(node) = &row["token"] else {
            panic!()
        };
        seen.push(format!("{}:{}", node.namespace(), node.id().unwrap()));
    }
    assert_eq!(seen, ["one:b", "two:a", "one:a"]);
    let stats = resolver.source_context().stats();
    assert_eq!((stats.scans, stats.expansions, stats.lookups), (0, 1, 2));
}

#[test]
fn anchor_windows_preserve_occurrences_order_and_graph_local_ids() {
    use crate::collections::dataset::{
        link::component::Link,
        node::component::Node,
        path::{component::Path, match_operation::MatchBinding, pattern::Pattern},
    };
    // Two occurrences of s1 in the first corpus, one in the second. s3 has no tokens.
    let vertices = GDSDataFrame::new(
        DataFrame::new(
            8,
            vec![
                Series::new("id".into(), ["s1", "s1", "s1", "s2", "s3", "s4", "x", "y"]).into(),
                Series::new(
                    "label".into(),
                    [
                        "Sentence", "Sentence", "Sentence", "Sentence", "Sentence", "Sentence",
                        "Token", "Token",
                    ],
                )
                .into(),
                Series::new(
                    "_graph".into(),
                    ["one", "one", "two", "one", "one", "one", "words", "words"],
                )
                .into(),
            ],
        )
        .unwrap(),
    );
    let edges = GDSDataFrame::new(
        DataFrame::new(
            6,
            vec![
                Series::new("id".into(), ["d", "b", "a1", "c", "a2", "foreign"]).into(),
                Series::new("source".into(), ["s4", "s1", "s1", "s2", "s1", "s1"]).into(),
                Series::new("target".into(), ["y", "x", "x", "y", "x", "s4"]).into(),
                Series::new(
                    "_leftGraph".into(),
                    ["one", "two", "one", "one", "one", "other"],
                )
                .into(),
                Series::new("_rightGraph".into(), ["words"; 6]).into(),
            ],
        )
        .unwrap(),
    );
    let graph = GraphSources::new(
        NodeSource::from_lazy(vertices.lazy()).unwrap(),
        LinkSource::from_lazy(edges.lazy()).unwrap(),
    );
    let mut start = Node::new(vertices.clone());
    start.set_label("Sentence");
    start.set_identifier("s");
    let mut link = Link::new(edges.lazy());
    link.set_identifier("r");
    let mut end = Node::new(vertices);
    end.set_label("Token");
    end.set_identifier("t");
    let mut pattern = Pattern::new();
    pattern.add_element(start).unwrap();
    pattern.add_element(link).unwrap();
    pattern.add_element(end).unwrap();
    let mut path = Path::from_graph(graph.clone());
    path.add_pattern(pattern);
    assert!(DataResolver::new(&graph).with_max_batch_size(0).is_err());
    for (limit, expansions, lookups) in [(1, 6, 5), (4, 2, 2), (100, 1, 1)] {
        // Isolate batch request counts from cross-window cache hits.
        let mut resolver = DataResolver::new(&graph)
            .with_cache_capacity(0)
            .with_max_batch_size(limit)
            .unwrap();
        let mut seen = Vec::new();
        for row in path.matches_with_resolver(&mut resolver, None).unwrap() {
            let row = row.unwrap();
            let (MatchBinding::Node(s), MatchBinding::Link(r), MatchBinding::Node(t)) =
                (&row["s"], &row["r"], &row["t"])
            else {
                panic!()
            };
            seen.push(format!("{}:{}:{}", s.row(), r.record.id(), t.id().unwrap()));
        }
        assert_eq!(
            seen,
            ["0:a1:x", "0:a2:x", "1:a1:x", "1:a2:x", "2:b:x", "3:c:y", "5:d:y"]
        );
        let stats = resolver.source_context().stats();
        if limit == 100 {
            // Eight source rows, six edges, and only x and y prefetched.
            assert_eq!(stats.rows, 16);
        }
        assert_eq!(
            (stats.scans, stats.expansions, stats.lookups),
            (1, expansions, lookups)
        );
    }
    let mut resolver = DataResolver::new(&graph).with_max_batch_size(4).unwrap();
    assert!(path
        .matches_with_resolver(&mut resolver, None)
        .unwrap()
        .next()
        .unwrap()
        .is_ok());
    assert_eq!(resolver.source_context().stats().expansions, 1);
}

#[test]
fn provider_limit_splits_both_expansion_and_lookup_within_one_window() {
    use crate::collections::dataset::{
        link::component::Link,
        node::component::Node,
        path::{component::Path, pattern::Pattern},
    };
    let mut pattern = Pattern::new();
    pattern.add_element(Node::new(nodes())).unwrap();
    pattern.add_element(Link::new(links().lazy())).unwrap();
    pattern.add_element(Node::new(nodes())).unwrap();
    let mut path = Path::from_graph(sources());
    path.add_pattern(pattern);
    let provider = Provider::new(Behavior::Broad); // Accepts one ID per request.
    let mut resolver = DataResolver::from_providers(provider.clone(), provider)
        .unwrap()
        .with_max_batch_size(4)
        .unwrap();
    let rows = path
        .matches_with_resolver(&mut resolver, None)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 3);
    let stats = resolver.source_context().stats();
    assert_eq!((stats.expansions, stats.lookups), (3, 2));
}

#[test]
fn live_path_cache_reuses_only_completed_reads_in_the_same_query() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        link::component::Link,
        node::component::Node,
        path::{component::Path, match_operation::MatchBinding, pattern::Pattern},
    };
    let mut start = Node::new(nodes());
    start.set_identity(Some(lit("a")));
    let mut edge = Link::new(links().lazy());
    edge.set_identifier("r");
    let mut pattern = Pattern::new();
    pattern.add_element(start).unwrap();
    pattern.add_element(edge).unwrap();
    pattern.add_element(Node::new(nodes())).unwrap();
    let mut path = Path::from_graph(sources());
    path.add_pattern(pattern);
    let run = |resolver: &mut DataResolver| {
        let mut seen = Vec::new();
        for result in path.matches_with_resolver(resolver, None).unwrap() {
            let row = result.unwrap();
            let MatchBinding::Link(link) = &row["r"] else {
                panic!()
            };
            seen.push(link.record.id().to_owned());
        }
        assert_eq!(seen, ["ab1", "ab2"]);
    };
    let mut cached = DataResolver::new(&sources()).with_cache_capacity(4);
    run(&mut cached);
    run(&mut cached);
    let stats = cached.cache_stats();
    assert_eq!((stats.hits, stats.misses, stats.weight), (3, 3, 4));
    let reads = cached.source_context().stats();
    assert_eq!((reads.lookups, reads.expansions), (2, 1));
    cached.clear_cache();
    run(&mut cached);
    assert_eq!(cached.source_context().stats().expansions, 2);
    cached.close().unwrap();
    assert_eq!(cached.cache_stats().weight, 0);
    assert!(path.matches_with_resolver(&mut cached, None).is_err());
    let provider = Provider::new(Behavior::Broad);
    for mut uncached in [
        DataResolver::new(&sources()).with_cache_capacity(0),
        DataResolver::new(&sources()).with_provenance(),
        DataResolver::from_providers(provider.clone(), provider).unwrap(),
    ] {
        run(&mut uncached);
        run(&mut uncached);
        let reads = uncached.source_context().stats();
        assert_eq!((reads.lookups, reads.expansions), (4, 2));
        assert_eq!(uncached.cache_stats().hits, 0);
    }
}

#[test]
fn keyed_cache_fetches_only_missing_ids_and_separates_typed_scopes() {
    use super::data_cache::{DataCache, Operation};
    let mut cache = DataCache::default();
    let read = |cache: &mut DataCache,
                wanted: &[&str],
                expected: &[&str],
                args: Option<&SourceArguments>,
                origin: Option<&str>| {
        let wanted = wanted.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut called = false;
        let rows = cache
            .keyed(
                Operation::lookup(&NodeScanRequest::default()),
                origin,
                args,
                &wanted,
                true,
                |pending| {
                    called = true;
                    assert_eq!(pending, expected);
                    Ok(GDSDataFrame::new(DataFrame::new(
                        pending.len(),
                        vec![Series::new("id".into(), pending).into()],
                    )?))
                },
            )
            .unwrap();
        assert_eq!(called, !expected.is_empty());
        assert_eq!(ids(&rows), wanted);
    };
    read(&mut cache, &["a", "b"], &["a", "b"], None, None);
    read(&mut cache, &["b", "c", "a"], &["c"], None, None);
    read(&mut cache, &["c", "b"], &[], None, None);
    read(&mut cache, &["a"], &["a"], None, Some("corpus"));
    for value in [
        SourceValue::Number(1.0),
        SourceValue::String("1".into()),
        SourceValue::Bool(true),
    ] {
        let args = SourceArguments::from([("k".into(), value)]);
        read(&mut cache, &["a"], &["a"], Some(&args), None);
        read(&mut cache, &["a"], &[], Some(&args), None);
    }
    let wanted = ["a".to_owned()];
    for (side, kind) in [
        (EndpointSide::Source, "A"),
        (EndpointSide::Target, "A"),
        (EndpointSide::Source, "B"),
    ] {
        let request = LinkScanRequest {
            kind: Some(kind.to_owned()),
            ..Default::default()
        };
        let op = || Operation::expand(side, &request);
        cache
            .keyed(op(), None, None, &wanted, true, |_| Ok(links().slice(0, 0)))
            .unwrap();
        cache
            .keyed(op(), None, None, &wanted, true, |_| {
                panic!("empty expansion is a cache hit")
            })
            .unwrap();
    }
}

#[test]
fn row_budget_evicts_least_recent_reads_and_skips_oversized_results() {
    use super::data_cache::DataCache;
    let mut cache = DataCache::default();
    cache.set_capacity(3);
    cache.get("a", |_| Ok(nodes().slice(0, 2)), false).unwrap();
    cache.get("b", |_| Ok(nodes().slice(0, 0)), false).unwrap();
    cache.get("a", |_| panic!("a retained"), false).unwrap();
    cache.get("c", |_| Ok(nodes().slice(0, 1)), false).unwrap();
    assert_eq!(cache.stats().evictions, 1);
    cache.get("a", |_| panic!("a was touched"), false).unwrap();
    cache.get("b", |_| Ok(nodes().slice(0, 0)), false).unwrap();
    assert_eq!(cache.stats().evictions, 2);
    cache.set_capacity(1);
    cache.get("oversized", |_| Ok(nodes()), false).unwrap();
    cache
        .get("b", |_| panic!("oversized result displaced b"), false)
        .unwrap();
    assert_eq!(cache.stats().weight, 1);
}

#[test]
fn provider_estimates_break_endpoint_ties_only_when_both_are_known() {
    use super::{data_resolver::TraversalStart, gql_ir::Direction};
    use crate::collections::dataset::{
        link::component::Link,
        node::component::Node,
        path::{component::Path, pattern::Pattern},
    };
    for (label, estimates, start, count) in [
        ("Other", Some((2, 1)), TraversalStart::Last, 1),
        ("Person", Some((2, 2)), TraversalStart::First, 2),
        ("Unknown", None, TraversalStart::First, 0),
    ] {
        let mut first = Node::new(nodes());
        first.set_label("Person");
        let mut last = Node::new(nodes());
        last.set_label(label);
        let mut edge = Link::new(links().lazy());
        edge.set_direction(Direction::Outgoing);
        let mut chain = Pattern::new();
        chain.add_element(first).unwrap();
        chain.add_element(edge).unwrap();
        chain.add_element(last).unwrap();
        let mut path = Path::from_graph(sources());
        path.add_pattern(chain);
        let provider = Provider::new(Behavior::Broad);
        let mut resolver = DataResolver::from_providers(provider.clone(), provider).unwrap();
        let cursor = path.matches_with_resolver(&mut resolver, None).unwrap();
        let plan = cursor.traversal_plan(0).unwrap();
        assert_eq!((plan.estimates, plan.start), (estimates, start));
        assert_eq!(cursor.collect::<Result<Vec<_>, _>>().unwrap().len(), count);
    }
}

#[test]
fn only_supported_static_equalities_can_rank_or_restrict_a_start() {
    use super::data_resolver::TraversalStart;
    use crate::collections::dataframe::{lit, pl::NULL};
    use crate::collections::dataset::node::component::Node;
    let first = Node::new(nodes());
    let mut last = Node::new(nodes());
    last.set_property("age", lit(30_i64));
    let provider = Provider::new(Behavior::Broad);
    let mut broad = DataResolver::from_providers(provider.clone(), provider).unwrap();
    let plan = broad.plan_traversal(&first, &last, None).unwrap().unwrap();
    assert_eq!(
        (plan.start, plan.pushed_terms),
        (TraversalStart::First, (0, 0))
    );
    assert_eq!(
        ids(broad.resolve_start(&last, None).unwrap().records()),
        ["a", "b", "c"]
    );
    let mut native = DataResolver::new(&sources());
    let plan = native.plan_traversal(&first, &last, None).unwrap().unwrap();
    assert_eq!(
        (plan.start, plan.pushed_terms),
        (TraversalStart::Last, (0, 1))
    );
    // The source conservatively keeps null. Local Node matching rejects it.
    let candidates = native.resolve_start(&last, None).unwrap();
    assert_eq!(ids(candidates.records()), ["b", "c"]);
    assert_eq!(native.source_context().stats().rows, 2);
    assert_eq!(
        ids(native.get_node_data().unwrap().records()),
        ["a", "b", "c"]
    );
    last.set_resolved_data(candidates);
    assert!(last.next().unwrap());
    assert_eq!(last.value().unwrap().id().unwrap(), "b");
    assert!(!last.next().unwrap());
    last.set_property("age", lit(NULL));
    last.set_property("large", lit(9_007_199_254_740_993_i64));
    assert_eq!(
        native
            .plan_traversal(&first, &last, None)
            .unwrap()
            .unwrap()
            .pushed_terms,
        (0, 0)
    );
}

#[test]
fn standalone_node_uses_lookup_or_pushes_supported_properties_on_scan() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        node::component::Node,
        path::{component::Path, pattern::Pattern},
    };

    for (lookup, id, expected) in [
        (true, "b", 1),
        (false, "b", 1),
        (true, "a", 0),
        (false, "a", 0),
    ] {
        let mut node = Node::new(nodes());
        node.set_identity(Some(lit(id)));
        node.set_property("age", lit(30_i64));
        let mut pattern = Pattern::new();
        pattern.add_element(node).unwrap();
        let mut path = Path::from_graph(sources());
        path.add_pattern(pattern);
        let mut provider = Provider::new(Behavior::AgePredicate);
        Arc::get_mut(&mut provider).unwrap().lookup = lookup;
        let mut resolver = DataResolver::from_providers(provider.clone(), provider).unwrap();
        let rows = path
            .matches_with_resolver(&mut resolver, None)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(rows.len(), expected);
        let stats = resolver.source_context().stats();
        assert_eq!(
            (stats.scans, stats.lookups),
            if lookup { (0, 1) } else { (1, 0) }
        );
    }
}

#[test]
fn partial_provider_support_keeps_unpushed_constraints_local() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::node::component::Node;
    let provider = Provider::new(Behavior::AgePredicate);
    let mut resolver = DataResolver::from_providers(provider.clone(), provider).unwrap();
    let mut node = Node::new(nodes());
    node.set_property("age", lit(30_i64));
    node.set_property("id_hint", lit("unknown"));
    let plan = resolver
        .plan_traversal(&Node::new(nodes()), &node, None)
        .unwrap()
        .unwrap();
    assert_eq!(plan.pushed_terms, (0, 1));
    // The provider checks the request but returns all three records.
    let candidates = resolver.resolve_start(&node, None).unwrap();
    assert_eq!(ids(candidates.records()), ["b", "c"]);
    node.set_resolved_data(candidates);
    assert!(!node.next().unwrap());
}

#[test]
fn cached_expansion_rechecks_provider_rows_and_preserves_local_link_constraints() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        link::component::Link,
        node::component::Node,
        path::{component::Path, pattern::Pattern},
    };
    let mut provider = Provider::new(Behavior::LinkIdPredicate);
    Arc::get_mut(&mut provider).unwrap().cacheable = true;
    let mut resolver = DataResolver::from_providers(provider.clone(), provider).unwrap();
    // The provider accepts id but returns all Links. Only ab1 should enter
    // the cache. The local target constraint changes on the second traversal.
    for (target, expected) in [("c", 0), ("b", 1)] {
        let mut start = Node::new(nodes());
        start.set_identity(Some(lit("a")));
        let mut edge = Link::new(links().lazy());
        edge.set_property("id", lit("ab1"));
        edge.set_property("target", lit(target));
        let mut pattern = Pattern::new();
        pattern.add_element(start).unwrap();
        pattern.add_element(edge).unwrap();
        pattern.add_element(Node::new(nodes())).unwrap();
        let mut path = Path::from_graph(sources());
        path.add_pattern(pattern);
        let rows = path
            .matches_with_resolver(&mut resolver, None)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(rows.len(), expected);
        assert_eq!(resolver.cache_stats().weight, 3);
        assert_eq!(resolver.source_context().stats().expansions, 1);
    }
}

#[test]
fn live_where_checks_nulls_and_unadvertised_terms_after_a_broad_provider_read() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        dsl::functions::graph::gql_col,
        node::component::Node,
        path::{component::Path, pattern::Pattern},
    };
    let mut n = Node::new(nodes());
    n.set_identifier("n");
    let mut chain = Pattern::new();
    chain.add_element(n).unwrap();
    let mut path = Path::from_graph(sources());
    path.add_pattern(chain);
    // The mock advertises only age equality and checks the exact request.
    // It returns all three rows, including a null age for the Other label.
    let provider = Provider::new(Behavior::AgePredicate);
    let mut resolver = DataResolver::from_providers(provider.clone(), provider).unwrap();
    for (label, expected) in [("Other", 0), ("Person", 1)] {
        let expr = gql_col("n", "age")
            .eq(lit(30_i64))
            .and(gql_col("n", "label").eq(lit(label)));
        let rows = path
            .matches_where(&mut resolver, None, &expr)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(rows.len(), expected);
    }
    assert_eq!(resolver.source_context().stats().rows, 6);
}

#[test]
fn provider_requires_all_labels_before_paging_and_lookup() {
    let labels = ["Token", "Verb"].map(str::to_owned);
    let data = DataFrame::new(
        3,
        vec![
            Series::new("id".into(), ["a", "b", "c"]).into(),
            Series::new(
                "_labels".into(),
                [
                    Series::new("".into(), ["Token"]),
                    Series::new("".into(), ["Token", "Verb"]),
                    Series::new("".into(), ["Verb", "Token"]),
                ],
            )
            .into(),
            Series::new("label".into(), ["Verb", "Other", "Other"]).into(),
        ],
    )
    .unwrap();
    let mut graph = sources();
    graph.nodes = NodeSource::from_lazy(GDSDataFrame::new(data).lazy()).unwrap();
    let provider: Arc<dyn NodeSourceProvider> = Arc::new(PolarsSourceProvider::new(graph));
    let mut context = SourceContext::default();
    let mut request = NodeScanRequest::default();
    request.labels = labels.to_vec();
    request.options.page_size = 1;
    let rows = context
        .scan_nodes(&provider, request.clone())
        .unwrap()
        .map(|page| ids(&page.unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(rows, [vec!["b"], vec!["c"]]);
    let access = NodeSourceAccess::new(provider).unwrap();
    let found = access
        .lookup(&mut context, &["a".into(), "c".into()], &request, None)
        .unwrap();
    assert_eq!(ids(&found), ["c"]);
}

#[test]
fn entity_functions_in_live_where_use_the_bound_node() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        dsl::functions::graph::{gql_field, gql_id, gql_in, gql_keys, gql_labels, gql_properties},
        node::component::Node,
        path::{component::Path, pattern::Pattern},
    };
    let mut node = Node::new(nodes());
    node.set_identifier("n");
    let mut chain = Pattern::new();
    chain.add_element(node).unwrap();
    let mut path = Path::from_graph(sources());
    path.add_pattern(chain);
    let mut resolver = DataResolver::new(&sources());
    for (id, expected) in [("a", 0), ("b", 1), ("c", 0)] {
        let predicate = gql_id("n")
            .eq(lit(id))
            .and(gql_in(lit("Person"), gql_labels("n")))
            .and(gql_in(lit("age"), gql_keys("n")))
            .and(gql_field(gql_properties("n"), "age").eq(lit(30_i64)));
        let rows = path
            .matches_where(&mut resolver, None, &predicate)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(rows.len(), expected);
    }
}

#[test]
fn entity_functions_compare_link_and_node_properties_in_live_where() {
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        dsl::functions::graph::{cypher, gql_field, gql_properties},
        link::component::Link,
        node::component::Node,
        path::{component::Path, pattern::Pattern},
    };
    let mut data = links().dataframe().clone();
    data.with_column(Series::new("weight".into(), [30_i64, 29, 40]).into())
        .unwrap();
    let weighted = GDSDataFrame::new(data);
    let graph = GraphSources::new(
        NodeSource::from_lazy(nodes().lazy()).unwrap(),
        LinkSource::from_lazy(weighted.lazy()).unwrap(),
    );
    let mut edge = Link::new(weighted.lazy());
    edge.set_identifier("r");
    let mut target = Node::new(nodes());
    target.set_identifier("b");
    let mut chain = Pattern::new();
    chain.add_element(Node::new(nodes())).unwrap();
    chain.add_element(edge).unwrap();
    chain.add_element(target).unwrap();
    let mut path = Path::from_graph(graph.clone());
    path.add_pattern(chain);
    let mut resolver = DataResolver::new(&graph);
    let predicate = gql_field(gql_properties("r"), "weight")
        .gt_eq(gql_field(gql_properties("b"), "age"))
        .and(cypher::in_list(lit("weight"), cypher::keys("r")))
        .and(gql_field(cypher::start_node("r"), "age").eq(lit(20i64)))
        .and(gql_field(cypher::end_node("r"), "age").eq(lit(30i64)));
    let rows = path
        .matches_where(&mut resolver, None, &predicate)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
}

#[test]
fn named_path_range_provider_scans_include_intermediate_nodes_and_each_edge_once() {
    use super::{compute::Runner, statement::Statement};
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, gql_length, matching_range, node, outgoing,
    };
    let input = matching_range(
        "p",
        node("a").with_identity(lit("a")),
        outgoing("r", node("b").with_identity(lit("c"))).with_type("KNOWS"),
        0..=2,
    );
    let query = crate::gql_return!(input; id = gql_id("b"), hops = gql_length("p"));
    let provider = Provider::new(Behavior::Broad);
    let statement = Statement::new(query, sources())
        .with_node_provider(provider.clone())
        .with_link_provider(provider);
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    assert_eq!(ids(runner.results().unwrap()), ["c"]);
    let stats = runner.source_stats();
    assert_eq!((stats.scans, stats.rows), (2, 6));
    let row = &runner.provenance()[0];
    assert_eq!(
        row.nodes
            .iter()
            .map(|n| n.id.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["a", "b", "c"]
    );
    assert_eq!(
        row.links
            .iter()
            .map(|r| r.id.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["ab1", "bc"]
    );
}

#[test]
fn mixed_path_range_scans_fixed_links_even_if_the_range_is_always_empty() {
    use super::{compute::Runner, statement::Statement};
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, matching_range_between, node, outgoing,
    };
    let input = matching_range_between(
        "p",
        node("a").with_identity(lit("a")),
        [],
        outgoing("r", node("b")).with_type("MISSING"),
        0..=0,
        [
            outgoing("s", node("c")).with_type("KNOWS"),
            outgoing("t", node("d")).with_type("KNOWS"),
        ],
    );
    let query = crate::gql_return!(input; id = gql_id("d"));
    let provider = Provider::new(Behavior::Broad);
    let statement = Statement::new(query, sources())
        .with_node_provider(provider.clone())
        .with_link_provider(provider);
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    assert_eq!(ids(runner.results().unwrap()), ["c"]);
    assert_eq!(runner.source_stats().scans, 2);
    assert_eq!(runner.provenance()[0].links.len(), 2);
}

#[test]
fn optional_path_provider_keeps_targets_outside_the_start_label() {
    use super::{compute::Runner, statement::Statement};
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, gql_length, matching, node, outgoing,
    };
    let provider = Provider::new(Behavior::Broad);
    let walk = matching(node("a").with_label("Person"), []).optional_path(
        "p",
        node("a"),
        [outgoing("r", node("b").with_label("Other"))
            .with_type("KNOWS")
            .fixed()],
    );
    let query = crate::gql_return!(walk; id = gql_id("a"), hops = gql_length("p"));
    let statement = Statement::new(query, sources())
        .with_node_provider(provider.clone())
        .with_link_provider(provider);
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    assert_eq!(ids(runner.results().unwrap()), ["a", "b"]);
    let stats = runner.source_stats();
    assert_eq!((stats.scans, stats.rows), (2, 6));
    assert_eq!(runner.provenance()[0].binding("r").unwrap().id, None);
    assert_eq!(
        runner.provenance()[1].binding("r").unwrap().id.as_deref(),
        Some("bc")
    );
}

#[test]
fn unbounded_path_provider_keeps_intermediates_and_scans_each_source_once() {
    use super::{compute::Runner, statement::Statement};
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, matching_range, node, outgoing,
    };
    let walk = matching_range(
        "p",
        node("a").with_identity(lit("a")),
        outgoing("r", node("z").with_label("Other")).with_type("KNOWS"),
        1..,
    );
    let provider = Provider::new(Behavior::Broad);
    let statement = Statement::new(crate::gql_return!(walk; id = gql_id("z")), sources())
        .with_node_provider(provider.clone())
        .with_link_provider(provider);
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    let stats = runner.source_stats();
    assert_eq!((stats.scans, stats.rows), (2, 6));
    assert_eq!(ids(runner.results().unwrap()), ["c"]);
    assert_eq!(
        runner.provenance()[0]
            .links
            .iter()
            .map(|r| r.id.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["ab1", "bc"]
    );
}

#[test]
fn undirected_path_provider_keeps_links_on_both_sides_of_a_pinned_node() {
    use super::{compute::Runner, statement::Statement};
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::dsl::functions::graph::{gql_id, matching, node, undirected};

    let walk = matching(
        node("b").with_identity(lit("b")),
        [undirected("r", node("t")).with_type("KNOWS")],
    );
    let provider = Provider::new(Behavior::Broad);
    let statement = Statement::new(crate::gql_return!(walk; id = gql_id("t")), sources())
        .with_node_provider(provider.clone())
        .with_link_provider(provider);
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.source_stats().scans, 2);
    assert_eq!(ids(runner.results().unwrap()), ["a", "c"]);
    assert_eq!(runner.provenance()[0].links[0].path, ["b", "a"]);
    assert_eq!(runner.provenance()[1].links[0].path, ["b", "c"]);
}

#[test]
fn scalar_pattern_provider_keeps_anonymous_targets_and_reads_each_table_once() {
    use super::{compute::Runner, statement::Statement};
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, gql_pattern, matching, node, outgoing,
    };

    let walk = matching(node("a").with_label("Person"), []).where_pattern(gql_pattern(
        node("a"),
        [outgoing("", node("").with_label("Other")).with_type("KNOWS")],
    ));
    let provider = Provider::new(Behavior::Broad);
    let statement = Statement::new(crate::gql_return!(walk; id = gql_id("a")), sources())
        .with_node_provider(provider.clone())
        .with_link_provider(provider);
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.source_stats().scans, 2);
    assert_eq!(ids(runner.results().unwrap()), ["b"]);
    let trace = &runner.provenance()[0].subqueries[0];
    assert_eq!(trace.alias, None);
    assert_eq!(trace.witnesses[0].links[0].id.as_deref(), Some("bc"));
}

#[test]
fn pattern_comprehension_provider_keeps_local_targets_and_empty_rows() {
    use super::{compute::Runner, statement::Statement};
    use crate::collections::dataset::dsl::functions::graph::{
        gql_id, gql_pattern, matching, node, outgoing,
    };

    let people = matching(node("a").with_label("Person"), []);
    let others = gql_pattern(
        node("a"),
        [outgoing("r", node("b").with_label("Other")).with_type("KNOWS")],
    )
    .project(gql_id("b"));
    let query = crate::gql_return!(people; |p| id = gql_id("a"), others = p.collect(others));
    let provider = Provider::new(Behavior::Broad);
    let statement = Statement::new(query, sources())
        .with_node_provider(provider.clone())
        .with_link_provider(provider);
    let mut runner = Runner::new(statement, None).with_provenance();
    runner.run().unwrap();
    assert_eq!(runner.source_stats().scans, 2);
    let frame = runner.results().unwrap();
    assert_eq!(ids(frame), ["a", "b"]);
    let column = frame.get_column("others").unwrap();
    let lists = column.list().unwrap();
    assert!(lists.get_as_series(0).unwrap().is_empty());
    let other = lists.get_as_series(1).unwrap();
    assert_eq!(other.str().unwrap().get(0), Some("c"));
    assert!(runner.provenance()[0].subqueries[0].witnesses.is_empty());
    let found = &runner.provenance()[1].subqueries[0];
    assert_eq!(found.alias, None);
    assert_eq!(found.witnesses[0].links[0].id.as_deref(), Some("bc"));
}

#[test]
fn live_entity_equality_checks_kind_and_namespace_before_accepting_a_row() {
    use super::source_where::RowPredicate;
    use crate::collections::dataset::{
        dsl::functions::graph::gql_same_entity,
        link::{match_collector::LinkMatchRecord, object::LinkColumn},
        node::object::NodeColumn,
        path::match_operation::{MatchBinding, MatchRow},
    };
    let nodes =
        NodeColumn::from_dataframe(crate::tbl_def!((id:["x","x"]),(_graph:["one","two"])).unwrap());
    let links = LinkColumn::from_dataframe(crate::tbl_def!((id:["x","x"]),(source:["a","a"]),(target:["b","b"]),(kind:["USES","LIKES"])).unwrap()).unwrap();
    let link = |i| {
        let record = links.get(i).unwrap();
        MatchBinding::Link(LinkMatchRecord {
            kind: record.kind().map(str::to_owned),
            start_node: None,
            end_node: None,
            properties: record.properties(),
            record,
        })
    };
    let row = MatchRow::from([
        ("a".into(), MatchBinding::Node(nodes.get(0).unwrap())),
        ("b".into(), MatchBinding::Node(nodes.get(1).unwrap())),
        ("r".into(), link(0)),
        ("s".into(), link(1)),
        ("miss".into(), MatchBinding::Null),
    ]);
    let compare = |left, right| {
        RowPredicate::prepare(&gql_same_entity(left, right), None, |_| true)
            .unwrap()
            .accepts(&row)
    };
    assert!(compare("r", "r").unwrap());
    assert!(!compare("r", "s").unwrap());
    assert!(!compare("a", "b").unwrap());
    assert!(!compare("miss", "miss").unwrap());
    assert!(compare("a", "r").is_err());
}
