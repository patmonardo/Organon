//! FlowQuery DataResolver's eager-data role for explicit Polars graph sources.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Each resolver belongs to one query and one source binding. Database name
//! resolution across heterogeneous definitions remains pending. Reads use
//! provider access and a query-scoped SourceContext before entering DataCache.

use super::polars_source::PolarsSourceProvider;
use super::{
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
use crate::collections::dataset::{link::physical::PhysicalLink, node::physical::PhysicalNode};
use crate::collections::dataset::{
    link::{data::LinkData, object::LinkObject},
    node::{data::NodeData, object::NodeObject},
};
use std::sync::Arc;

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
            Self::Definition(_) => true,
        }
    }
    fn read(
        &self,
        context: &mut SourceContext,
        args: Option<&SourceArguments>,
    ) -> SourceResult<GDSDataFrame> {
        match self {
            Self::Provider(access) => {
                let mut request = NodeScanRequest::default();
                request.options.args = args.cloned();
                access.scan(context, &request, None)
            }
            Self::Definition(node) => {
                let records = node.data(args, false, Some(context))?;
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
            Self::Definition(_) => true,
        }
    }
    fn read(
        &self,
        context: &mut SourceContext,
        args: Option<&SourceArguments>,
    ) -> SourceResult<GDSDataFrame> {
        match self {
            Self::Provider(access) => {
                let mut request = LinkScanRequest::default();
                request.options.args = args.cloned();
                access.scan(context, &request)
            }
            Self::Definition(link) => {
                let records = link.data(args, false, Some(context))?;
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

pub struct DataResolver {
    nodes: NodeInput,
    links: LinkInput,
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
            nodes: NodeInput::Provider(NodeSourceAccess::new(nodes)?),
            links: LinkInput::Provider(LinkSourceAccess::new(links)?),
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        })
    }
    /// Resolve an explicitly selected pair from Database. Automatic label/type
    /// candidate selection and heterogeneous definition unions are still pending.
    pub fn from_definitions(node: Arc<PhysicalNode>, link: Arc<PhysicalLink>) -> Self {
        Self {
            nodes: NodeInput::Definition(node),
            links: LinkInput::Definition(link),
            context: SourceContext::default(),
            data_cache: DataCache::default(),
        }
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
        self.context
            .signal()
            .check()
            .map_err(SourceError::into_polars)?;
        let (nodes, context) = (&self.nodes, &mut self.context);
        let records = if nodes.cacheable() {
            self.data_cache.get(
                "nodes",
                |_| nodes.read(context, args).map_err(SourceError::into_polars),
                args.is_some(),
            )?
        } else {
            nodes
                .read(context, args)
                .map_err(SourceError::into_polars)?
        };
        NodeData::new(NodeObject::from_dataframe(records))
    }
    pub fn get_link_data(&mut self) -> PolarsResult<LinkData> {
        self.get_link_data_with_args(None)
    }
    pub fn get_link_data_with_args(
        &mut self,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<LinkData> {
        self.context
            .signal()
            .check()
            .map_err(SourceError::into_polars)?;
        let (links, context) = (&self.links, &mut self.context);
        let records = if links.cacheable() {
            self.data_cache.get(
                "links",
                |_| links.read(context, args).map_err(SourceError::into_polars),
                args.is_some(),
            )?
        } else {
            links
                .read(context, args)
                .map_err(SourceError::into_polars)?
        };
        let object = LinkObject::from_dataframe(records)
            .map_err(|error| PolarsError::ComputeError(error.to_string().into()))?;
        Ok(LinkData::new(object))
    }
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
