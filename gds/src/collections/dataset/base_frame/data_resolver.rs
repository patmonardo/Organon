//! FlowQuery DataResolver's eager-data role for explicit Polars graph sources.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Each query owns a fixed source pair or a snapshot of Database bindings. Reads use
//! provider access and a query-scoped SourceContext before entering DataCache.

pub(crate) mod arguments;
mod catalog;
pub(super) use catalog::union_records;

use super::database::Database;
use super::polars_source::PolarsSourceProvider;
use super::{
    compute::{Provenance, RowProvenance},
    data_cache::{CacheStats, DataCache, Operation},
    gql_ir::Direction,
    graph_source::GraphSources,
    source_access::{LinkSourceAccess, NodeSourceAccess},
    source_context::SourceContext,
    source_provider::*,
};
use crate::collections::dataframe::{
    lit,
    pl::{PolarsError, PolarsResult},
    GDSDataFrame,
};
use crate::collections::dataset::{link::component::Link, node::component::Node};
use crate::collections::dataset::{link::physical::PhysicalLink, node::physical::PhysicalNode};
use crate::collections::dataset::{
    link::{
        data::LinkData,
        object::{LinkColumn, LinkObject},
    },
    node::{
        data::NodeData,
        object::{NodeColumn, NodeObject, NodeRecord},
    },
};
use std::sync::Arc;

/// Row order, including duplicate IDs, is the identity of a materialized occurrence.
#[derive(Clone, Default)]
pub(crate) struct RowSources(Arc<[Option<Arc<RowProvenance>>]>);

impl std::fmt::Debug for RowSources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RowSources").field(&self.0.len()).finish()
    }
}
impl RowSources {
    pub(crate) fn get(&self, row: usize) -> Option<&RowProvenance> {
        self.0.get(row)?.as_deref()
    }
}

struct ResolvedFrame {
    records: GDSDataFrame,
    sources: Vec<Option<Arc<RowProvenance>>>,
}

impl ResolvedFrame {
    fn load(
        cache: &mut DataCache,
        key: &str,
        cacheable: bool,
        has_args: bool,
        read: impl FnOnce(Option<&mut Provenance>) -> SourceResult<GDSDataFrame>,
    ) -> PolarsResult<Self> {
        let mut rows = Provenance::new();
        let load = |trace: bool| read(trace.then_some(&mut rows)).map_err(SourceError::into_polars);
        let records = if cacheable {
            cache.get(key, load, has_args)?
        } else {
            load(cache.provenance())?
        };
        Ok(Self {
            records,
            sources: rows.into_iter().map(Some).collect(),
        })
    }
}

fn traced_definition(
    definition: &Arc<std::sync::Mutex<super::virtual_statement::VirtualStatement>>,
    args: Option<&SourceArguments>,
    context: &mut SourceContext,
    rows: &mut Provenance,
) -> SourceResult<GDSDataFrame> {
    let (records, evidence) = context.capture_binding(|context| {
        super::statement_source::run_definition(definition, args, context)
    })?;
    if records.row_count() != evidence.len() {
        return Err(SourceError::Response(
            "virtual provenance row count mismatch".into(),
        ));
    }
    *rows = evidence;
    Ok(records)
}

enum NodeInput {
    Provider(NodeSourceAccess),
    Definition(Arc<PhysicalNode>),
}
enum LinkInput {
    Provider(LinkSourceAccess),
    Definition(Arc<PhysicalLink>),
}
impl NodeInput {
    fn cacheable(&self) -> bool {
        match self {
            Self::Provider(access) => access.cacheable(),
            Self::Definition(definition) => definition
                .provider()
                .is_none_or(|provider| provider.capabilities().base.cacheable),
        }
    }
    fn read(
        &self,
        context: &mut SourceContext,
        args: Option<&SourceArguments>,
        trace: Option<&mut Provenance>,
    ) -> SourceResult<GDSDataFrame> {
        match self {
            Self::Provider(access) => {
                let mut request = NodeScanRequest::default();
                request.options.args = args.cloned();
                access.scan(context, &request, None)
            }
            Self::Definition(node) => {
                let records = match trace {
                    Some(rows)
                        if node
                            .virtual_statement()
                            .lock()
                            .expect("VirtualStatement")
                            .statement()
                            .is_some() =>
                    {
                        traced_definition(node.virtual_statement(), args, context, rows)?
                    }
                    _ => node.data(args, false, Some(context))?,
                };
                match node.node().label() {
                    Some(label) => Ok(records
                        .lazy()
                        .with_columns_exprs(vec![lit(label.to_owned()).alias("_label")])
                        .collect()?
                        .into()),
                    None => Ok(records),
                }
            }
        }
    }
}
impl LinkInput {
    fn cacheable(&self) -> bool {
        match self {
            Self::Provider(access) => access.cacheable(),
            Self::Definition(definition) => definition
                .provider()
                .is_none_or(|provider| provider.capabilities().base.cacheable),
        }
    }
    fn read(
        &self,
        context: &mut SourceContext,
        args: Option<&SourceArguments>,
        trace: Option<&mut Provenance>,
    ) -> SourceResult<GDSDataFrame> {
        match self {
            Self::Provider(access) => {
                let mut request = LinkScanRequest::default();
                request.options.args = args.cloned();
                access.scan(context, &request)
            }
            Self::Definition(link) => {
                let records = match trace {
                    Some(rows)
                        if link
                            .virtual_statement()
                            .lock()
                            .expect("VirtualStatement")
                            .statement()
                            .is_some() =>
                    {
                        traced_definition(link.virtual_statement(), args, context, rows)?
                    }
                    _ => link.data(args, false, Some(context))?,
                };
                match link.link().link_type() {
                    Some(kind) => Ok(records
                        .lazy()
                        .with_columns_exprs(vec![lit(kind.to_owned()).alias("_type")])
                        .collect()?
                        .into()),
                    None => Ok(records),
                }
            }
        }
    }
}

enum Inputs {
    Pair(NodeInput, LinkInput),
    Catalog(Database),
}
/// The endpoints are always reported in authored order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraversalStart {
    First,
    Last,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraversalPlan {
    pub start: TraversalStart,
    pub first_pinned: bool,
    pub last_pinned: bool,
    /// Static property terms accepted by the Node provider, in authored order.
    pub pushed_terms: (usize, usize),
    /// Estimated candidate counts, used only to break a tie.
    pub estimates: Option<(usize, usize)>,
}

pub struct DataResolver {
    reorder: bool,
    inputs: Inputs,
    context: SourceContext,
    data_cache: DataCache,
}
impl DataResolver {
    pub fn new(sources: &GraphSources) -> Self {
        let provider = Arc::new(PolarsSourceProvider::new(sources.clone()));
        Self::from_providers(provider.clone(), provider)
            .expect("native Polars capabilities are valid")
    }
    pub fn from_providers(
        nodes: Arc<dyn NodeSourceProvider>,
        links: Arc<dyn LinkSourceProvider>,
    ) -> SourceResult<Self> {
        Ok(Self {
            inputs: Inputs::Pair(
                NodeInput::Provider(NodeSourceAccess::new(nodes)?),
                LinkInput::Provider(LinkSourceAccess::new(links)?),
            ),
            reorder: true,
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        })
    }
    /// Pin the catalog for this query. Source reads still happen on demand.
    pub fn from_database(database: &Database) -> Self {
        Self {
            inputs: Inputs::Catalog(database.clone()),
            reorder: true,
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        }
    }
    /// Resolve an explicitly selected pair from Database.
    pub fn from_definitions(node: Arc<PhysicalNode>, link: Arc<PhysicalLink>) -> Self {
        Self {
            inputs: Inputs::Pair(NodeInput::Definition(node), LinkInput::Definition(link)),
            reorder: true,
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        }
    }
    /// Rerun virtual definitions and retain producing rows on Node and Link values.
    pub fn with_provenance(mut self) -> Self {
        self.data_cache.capture();
        self
    }
    /// Bound completed reads by retained rows. Zero disables resolver reuse.
    pub fn with_cache_capacity(mut self, rows: usize) -> Self {
        self.data_cache.set_capacity(rows);
        self
    }
    pub fn cache_stats(&self) -> CacheStats {
        self.data_cache.stats()
    }
    pub fn clear_cache(&mut self) {
        self.data_cache.clear();
    }
    /// Bound lookahead and provider request sizes for this query.
    pub fn with_max_batch_size(mut self, size: usize) -> SourceResult<Self> {
        self.context.set_max_batch_size(size)?;
        Ok(self)
    }
    pub fn source_context(&self) -> &SourceContext {
        &self.context
    }
    pub fn close(&mut self) -> SourceResult<()> {
        self.clear_cache();
        self.context.close()
    }
    pub(crate) fn can_expand_hop(&self, direction: Direction) -> bool {
        matches!(&self.inputs, Inputs::Pair(NodeInput::Provider(nodes), LinkInput::Provider(links))
            if nodes.can_lookup() && links.can_expand(EndpointSide::anchor(direction)))
    }

    /// Disable endpoint reordering when authored enumeration order matters.
    pub fn with_reordering(mut self, enabled: bool) -> Self {
        self.reorder = enabled;
        self
    }

    fn pinned_id(node: &Node, args: Option<&SourceArguments>) -> PolarsResult<Option<String>> {
        use crate::collections::dataframe::{pl::LiteralValue, GDSExpr};
        if let Some(expr) = node.identity().or_else(|| node.get_property("id")) {
            if let GDSExpr::Literal(LiteralValue::Scalar(value)) =
                arguments::bind_local(expr, args)?
            {
                return Ok(value.as_any_value().extract_str().map(str::to_owned));
            }
        }
        Ok(node.where_terms.iter().find_map(|term| match term {
            SourcePredicate::Compare {
                op: PredicateOperator::Eq,
                property,
                value: SourceValue::String(id),
            } if property == "id" => Some(id.clone()),
            _ => None,
        }))
    }

    /// Only filter on terms the provider accepts. The component still
    /// evaluates the complete property map on every surviving record.
    fn static_predicate(
        properties: &std::collections::BTreeMap<String, crate::collections::dataframe::GDSExpr>,
        args: Option<&SourceArguments>,
        capabilities: Option<PredicateCapabilities>,
        hints: &[SourcePredicate],
    ) -> PolarsResult<Option<SourcePredicate>> {
        let Some(capabilities) = capabilities else {
            return Ok(None);
        };
        let mut terms = Vec::new();
        for (property, expr) in properties {
            let Some(value) = arguments::literal_value(&arguments::bind_local(expr, args)?) else {
                continue;
            };
            terms.push(SourcePredicate::Compare {
                op: PredicateOperator::Eq,
                property: property.clone(),
                value,
            });
        }
        terms.extend_from_slice(hints);
        Ok(capabilities.pushed(&SourcePredicate::And(terms)))
    }

    /// Use the same capability-filtered terms for ranking, estimates, scans and prefetch.
    /// Node::matches_record still checks the entire authored pattern.
    fn node_request(
        nodes: &NodeSourceAccess,
        node: &Node,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<NodeScanRequest> {
        let mut request = NodeScanRequest::default();
        request.options.args = args.cloned();
        if let [label] = node.labels() {
            request.label = Some(label.clone());
        } else if node.all_labels() {
            request.labels = node.labels().to_vec();
        }
        request.options.predicate = Self::static_predicate(
            node.properties(),
            args,
            nodes.predicates(),
            &node.where_terms,
        )?;
        Ok(request)
    }

    pub(crate) fn plan_traversal(
        &self,
        first: &Node,
        last: &Node,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<Option<TraversalPlan>> {
        let Inputs::Pair(NodeInput::Provider(nodes), _) = &self.inputs else {
            return Ok(None);
        };
        if !self.reorder {
            return Ok(None);
        }
        let first_pinned = Self::pinned_id(first, args)?.is_some();
        let last_pinned = Self::pinned_id(last, args)?.is_some();
        let first_request = Self::node_request(nodes, first, args)?;
        let last_request = Self::node_request(nodes, last, args)?;
        let count = |request: &NodeScanRequest| match &request.options.predicate {
            Some(SourcePredicate::And(terms)) => terms.len(),
            Some(_) => 1,
            None => 0,
        };
        let pushed_terms = (count(&first_request), count(&last_request));
        // FlowQuery gives any number of pushable terms the same rank.
        let score = |pinned: bool, terms: usize| if pinned { 2 } else { usize::from(terms > 0) };
        let first_score = score(first_pinned, pushed_terms.0);
        let last_score = score(last_pinned, pushed_terms.1);
        let estimates = if first_score == last_score {
            nodes
                .estimate(&first_request)
                .zip(nodes.estimate(&last_request))
        } else {
            None
        };
        let start = if last_score > first_score || estimates.is_some_and(|(a, b)| b < a) {
            TraversalStart::Last
        } else {
            TraversalStart::First
        };
        Ok(Some(TraversalPlan {
            start,
            first_pinned,
            last_pinned,
            pushed_terms,
            estimates,
        }))
    }

    pub(crate) fn resolve_start(
        &mut self,
        node: &Node,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<NodeData> {
        if let Inputs::Pair(NodeInput::Provider(nodes), _) = &self.inputs {
            if let Some(id) = Self::pinned_id(node, args)? {
                return self.lookup_anchor(id, node.graph(), args);
            }
            let request = Self::node_request(nodes, node, args)?;
            if request.options.predicate.is_some() {
                // A restricted scan cannot populate the complete Node table cache.
                let records = nodes
                    .scan(&mut self.context, &request, node.graph())
                    .map_err(SourceError::into_polars)?;
                return NodeData::new(NodeObject::from_dataframe(records));
            }
        }
        self.resolve_node(Some(node), args)
    }

    /// A complete identity lookup also supplies the zero-length alternative.
    pub(crate) fn lookup_anchor(
        &mut self,
        id: String,
        origin: Option<&str>,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<NodeData> {
        let Inputs::Pair(NodeInput::Provider(nodes), _) = &self.inputs else {
            unreachable!("provider lookup")
        };
        let mut request = NodeScanRequest::default();
        request.options.args = args.cloned();
        self.context
            .signal()
            .check()
            .map_err(SourceError::into_polars)?;
        let records = self.data_cache.keyed(
            Operation::lookup(&request),
            origin,
            args,
            &[id],
            nodes.cacheable(),
            |ids| {
                nodes
                    .lookup(&mut self.context, ids, &request, origin)
                    .map_err(SourceError::into_polars)
            },
        )?;
        NodeData::new(NodeObject::from_dataframe(records))
    }

    /// Expand in stored endpoint order, then prefetch distinct endpoint IDs.
    /// Only the Link cursor drives traversal order and multiplicity.
    pub(crate) fn expand_hop(
        &mut self,
        anchors: &[NodeRecord],
        link: &Link,
        target: &Node,
        level: usize,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<(LinkData, NodeData)> {
        let Inputs::Pair(NodeInput::Provider(nodes), LinkInput::Provider(links)) = &self.inputs
        else {
            unreachable!("only provider pairs plan expansion")
        };
        let direction = link.direction();
        let mut request = LinkScanRequest::default();
        request.options.args = args.cloned();
        if link.hops().reaches_minimum(level) {
            request.options.predicate =
                Self::static_predicate(link.properties(), args, links.predicates(), &[])?;
        }
        if let [kind] = link.types() {
            request.kind = Some(kind.clone());
        }
        let ids = anchors
            .iter()
            .map(|a| a.id().map(str::to_owned))
            .collect::<PolarsResult<Vec<_>>>()?;
        // With mixed origins the Link cursor checks the stored endpoint
        // namespace for each anchor. A common origin can be filtered earlier.
        let origin = anchors
            .first()
            .map(NodeRecord::namespace)
            .filter(|origin| anchors.iter().all(|a| a.namespace() == *origin));
        self.context
            .signal()
            .check()
            .map_err(SourceError::into_polars)?;
        let side = EndpointSide::anchor(direction);
        let records = self.data_cache.keyed(
            Operation::expand(side, &request),
            origin,
            args,
            &ids,
            links.cacheable(),
            |pending| {
                links
                    .expand(&mut self.context, pending, side, &request, origin)
                    .map_err(SourceError::into_polars)
            },
        )?;
        let object = LinkObject::from_dataframe(records)
            .map_err(|err| PolarsError::ComputeError(err.to_string().into()))?;
        let edges = LinkData::new(object);
        // Avoid looking up targets of same-ID anchors from unrelated graphs.
        let qualified = origin.is_none().then(|| {
            anchors
                .iter()
                .zip(&ids)
                .map(|(anchor, id)| (anchor.namespace(), id.as_str()))
                .collect::<std::collections::HashSet<_>>()
        });
        // A pinned target can only match that ID. Keep every Link occurrence
        // for replay, including parallel Links sharing the same endpoint.
        // Before the final level even a rejected endpoint may lead onward.
        let (pinned, request) = if link.hops().can_extend(level) {
            let mut request = NodeScanRequest::default();
            request.options.args = args.cloned();
            (None, request)
        } else {
            (
                Self::pinned_id(target, args)?,
                Self::node_request(nodes, target, args)?,
            )
        };
        let ids = edges
            .column()
            .iter()
            .filter(|edge| {
                qualified.as_ref().is_none_or(|keys| {
                    keys.contains(&(
                        edge.endpoint_namespace(direction, true),
                        edge.anchor_id(direction),
                    ))
                })
            })
            .filter(|edge| {
                pinned
                    .as_deref()
                    .is_none_or(|id| id == edge.next_id(direction))
            })
            .map(|edge| edge.next_id(direction).to_owned())
            .collect::<Vec<_>>();
        // One expansion can span several destination namespaces. Node::find
        // checks each endpoint's own namespace when replaying the Link rows.
        self.context
            .signal()
            .check()
            .map_err(SourceError::into_polars)?;
        let records = self.data_cache.keyed(
            Operation::lookup(&request),
            None,
            args,
            &ids,
            nodes.cacheable(),
            |pending| {
                nodes
                    .lookup(&mut self.context, pending, &request, None)
                    .map_err(SourceError::into_polars)
            },
        )?;
        Ok((edges, NodeData::new(NodeObject::from_dataframe(records))?))
    }

    pub fn get_node_data(&mut self) -> PolarsResult<NodeData> {
        self.get_node_data_with_args(None)
    }
    pub fn get_node_data_with_args(
        &mut self,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<NodeData> {
        self.resolve_node(None, args)
    }
    pub fn resolve_node(
        &mut self,
        node: Option<&Node>,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<NodeData> {
        self.context
            .signal()
            .check()
            .map_err(SourceError::into_polars)?;
        let records = match &self.inputs {
            Inputs::Pair(input, _) => {
                let derived = if matches!(input, NodeInput::Definition(_)) {
                    arguments::extract(
                        node.filter(|n| !n.labels().is_empty())
                            .map(Node::properties),
                        args,
                    )?
                } else {
                    None
                };
                read_node(
                    input,
                    "nodes",
                    derived.as_ref().or(args),
                    &mut self.context,
                    &mut self.data_cache,
                )?
            }
            Inputs::Catalog(db) => {
                catalog::nodes(db, node, args, &mut self.context, &mut self.data_cache)?
            }
        };
        let mut column = NodeColumn::new(NodeObject::from_dataframe(records.records));
        column.sources = RowSources(records.sources.into());
        NodeData::from_column(column)
    }
    pub fn get_link_data(&mut self) -> PolarsResult<LinkData> {
        self.get_link_data_with_args(None)
    }
    pub fn get_link_data_with_args(
        &mut self,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<LinkData> {
        self.resolve_link(None, None, None, args)
    }
    /// Endpoints follow pattern order. Incoming traversal reverses their stored roles.
    pub fn resolve_link(
        &mut self,
        link: Option<&Link>,
        left: Option<&Node>,
        right: Option<&Node>,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<LinkData> {
        self.context
            .signal()
            .check()
            .map_err(SourceError::into_polars)?;
        let records = match &self.inputs {
            Inputs::Pair(_, input) => {
                let derived = if matches!(input, LinkInput::Definition(_)) {
                    arguments::extract(link.map(Link::properties), args)?
                } else {
                    None
                };
                read_link(
                    input,
                    "links",
                    derived.as_ref().or(args),
                    &mut self.context,
                    &mut self.data_cache,
                )?
            }
            Inputs::Catalog(db) => catalog::links(
                db,
                link,
                left,
                right,
                args,
                &mut self.context,
                &mut self.data_cache,
            )?,
        };
        let object = LinkObject::from_dataframe(records.records)
            .map_err(|error| PolarsError::ComputeError(error.to_string().into()))?;
        let mut column = LinkColumn::new(object);
        column.sources = RowSources(records.sources.into());
        Ok(LinkData::from_column(column))
    }
}

fn read_node(
    input: &NodeInput,
    key: &str,
    args: Option<&SourceArguments>,
    context: &mut SourceContext,
    cache: &mut DataCache,
) -> PolarsResult<ResolvedFrame> {
    ResolvedFrame::load(cache, key, input.cacheable(), args.is_some(), |trace| {
        input.read(context, args, trace)
    })
}

fn read_link(
    input: &LinkInput,
    key: &str,
    args: Option<&SourceArguments>,
    context: &mut SourceContext,
    cache: &mut DataCache,
) -> PolarsResult<ResolvedFrame> {
    ResolvedFrame::load(cache, key, input.cacheable(), args.is_some(), |trace| {
        input.read(context, args, trace)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{
        col,
        pl::{DataFrame, DataType, NamedFrom, Series},
        GDSDataFrame,
    };
    use crate::collections::dataset::base_frame::{
        gql_ir::Direction,
        graph_source::{LinkSource, NodeSource},
    };
    use crate::collections::dataset::node::component::Node;
    use crate::collections::dataset::path::{pattern::Pattern, patterns::Patterns};

    fn graph() -> GraphSources {
        let nodes = GDSDataFrame::new(
            DataFrame::new(2, vec![Series::new("id".into(), ["a", "b"]).into()]).unwrap(),
        );
        let links = GDSDataFrame::new(
            DataFrame::new(
                1,
                vec![
                    Series::new("id".into(), ["ab"]).into(),
                    Series::new("source".into(), ["a"]).into(),
                    Series::new("target".into(), ["b"]).into(),
                ],
            )
            .unwrap(),
        );
        GraphSources::new(
            NodeSource::from_lazy(nodes.lazy()).unwrap(),
            LinkSource::from_lazy(links.lazy()).unwrap(),
        )
    }
    #[test]
    fn resolved_data_has_independent_cursors_over_the_same_query_records() {
        let mut resolver = DataResolver::new(&graph());
        let mut first = resolver.get_node_data().unwrap();
        assert!(first.find("a", 0));
        assert!(!first.find("a", 0));
        let mut second = resolver.get_node_data().unwrap();
        assert!(second.find("a", 0));
        assert_eq!(second.current(0).unwrap().id().unwrap(), "a");
        let mut edges = resolver.get_link_data().unwrap();
        assert!(edges.find("a", 0, Direction::Outgoing));
        let mut another = resolver.get_link_data().unwrap();
        assert!(another.find("b", 0, Direction::Incoming));
        assert_eq!(another.current(0).unwrap().id(), "ab");
        assert!(!edges.find("a", 0, Direction::Outgoing));
    }
    #[test]
    fn node_only_patterns_do_not_materialize_an_unused_failing_link_source() {
        let mut sources = graph();
        let bad = sources.links.scan().with_columns_exprs(vec![col("id")
            .strict_cast(DataType::Int64)
            .alias("invalid_number")]);
        sources.links = LinkSource::from_lazy(bad).unwrap();
        let mut resolver = DataResolver::new(&sources);
        assert!(resolver.get_node_data().is_ok());
        assert!(resolver.get_link_data().is_err());
        let mut pattern = Pattern::new();
        pattern
            .add_element(Node::new(GDSDataFrame::new(DataFrame::empty())))
            .unwrap();
        let mut patterns = Patterns::new(vec![pattern]);
        patterns.initialize(&sources).unwrap();
        assert!(patterns.next().unwrap());
        assert!(patterns.next().unwrap());
        assert!(!patterns.next().unwrap());
    }
}
