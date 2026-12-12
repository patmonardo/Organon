//! FlowQuery DataResolver's eager-data role for explicit Polars graph sources.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Each query owns a fixed source pair or a snapshot of Database bindings. Reads use
//! provider access and a query-scoped SourceContext before entering DataCache.

pub(crate) mod arguments;
mod catalog;

use super::database::Database;
use super::polars_source::PolarsSourceProvider;
use super::{
    compute::{Provenance, RowProvenance},
    data_cache::DataCache,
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
        object::{NodeColumn, NodeObject},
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
pub struct DataResolver {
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
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        })
    }
    /// Pin the catalog for this query. Source reads still happen on demand.
    pub fn from_database(database: &Database) -> Self {
        Self {
            inputs: Inputs::Catalog(database.clone()),
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        }
    }
    /// Resolve an explicitly selected pair from Database.
    pub fn from_definitions(node: Arc<PhysicalNode>, link: Arc<PhysicalLink>) -> Self {
        Self {
            inputs: Inputs::Pair(NodeInput::Definition(node), LinkInput::Definition(link)),
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        }
    }
    /// Rerun virtual definitions and retain producing rows on Node and Link values.
    pub fn with_provenance(mut self) -> Self {
        self.data_cache = DataCache::new(true);
        self
    }
    pub fn source_context(&self) -> &SourceContext {
        &self.context
    }
    pub fn close(&mut self) -> SourceResult<()> {
        self.context.close()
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
