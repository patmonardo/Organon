//! A Path can be formed from a deferred Link or a graph’s sources.

use super::component::Path;
use super::match_operation::Match;
use crate::collections::dataframe::GDSPlan;
use crate::collections::dataset::core::frame::Concept;
use crate::collections::dataset::{base_frame::graph_source::GraphSources, link::component::Link};

impl Concept for Path {
    type Driver = Self;
    type Content<'a> = PathContent<'a>;

    fn conceive(&self) -> Self::Content<'_> {
        PathContent {
            plan: self.plan(),
            operation: self.match_operation(),
        }
    }
}

/// The tabular plan and the MATCH definition, before traversing a row.
#[derive(Clone, Copy)]
pub struct PathContent<'a> {
    pub plan: &'a GDSPlan,
    pub operation: &'a Match,
}

impl Path {
    pub fn from_link(link: &Link) -> Self {
        Self::new(link.conceive().computation.plan())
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
