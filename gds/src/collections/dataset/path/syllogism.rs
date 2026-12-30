//! Carry a matched row into another clause or collect a plan into a Node.

use super::component::Path;
use super::match_operation::{CorrelatedRows, MatchRow};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataset::base_frame::{
    data_resolver::DataResolver, source_provider::SourceArguments,
};
use crate::collections::dataset::node::component::Node;

impl Path {
    /// Execute this Path as the next MATCH clause for an upstream graph row.
    /// The template and any existing traversal remain unchanged.
    pub fn matches_for_input(
        &self,
        input: MatchRow,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<CorrelatedRows> {
        self.match_operation().run_for_input(input, resolver, args)
    }
    /// Execute the lowered plan and return the Node that appeared.
    pub fn collect(&self) -> PolarsResult<Node> {
        self.plan().collect_frame().map(Node::new)
    }
}
