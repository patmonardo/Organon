//! A Path can be formed from a deferred Link or a graph’s sources.

use super::component::Path;
use crate::collections::dataset::{base_frame::graph_source::GraphSources, link::component::Link};

impl Path {
    pub fn from_link(link: &Link) -> Self {
        Self::new(link.lazyframe().plan())
    }

    /// An abstract graph is its Node/Link sources, which may remain lazy.
    /// The stage plan initially scans the graph's nodes; pattern execution
    /// is exposed separately through next_match and Pattern values.
    pub fn from_graph(sources: GraphSources) -> Self {
        let mut path = Self::new(sources.nodes.scan().plan());
        path.bind_graph(sources);
        path
    }
}
