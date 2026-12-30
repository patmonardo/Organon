//! Use the Node’s rows as the ground of a further match or graph computation.

use super::component::Node;
use crate::collections::dataframe::{pl::PolarsResult, GDSExpr};
use crate::collections::dataset::base_frame::{
    gql_ir::NodePattern,
    graph_source::{LinkSource, NodeSource},
};
use crate::collections::dataset::link::component::Link;

impl Node {
    /// Defer property additions/replacements through this Node's Link computation.
    pub fn with_properties(&self, properties: Vec<GDSExpr>) -> Link {
        Link::scan(self).with_properties(properties)
    }

    pub fn matching(&self, pattern: &NodePattern) -> PolarsResult<Link> {
        Link::scan(self).matching_node(pattern)
    }
    /// Interpret this appearance as the node table of a graph source pair.
    pub fn graph_nodes(&self) -> PolarsResult<NodeSource> {
        NodeSource::from_lazy(self.dataframe().lazy())
    }

    /// Interpret this appearance as a directed Link table (`id/source/target`).
    pub fn graph_links(&self) -> PolarsResult<LinkSource> {
        LinkSource::from_lazy(self.dataframe().lazy())
    }
}
