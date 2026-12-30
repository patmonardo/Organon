//! Compose a graph pattern with sources, arguments and prior bindings.

use super::component::Link;
use crate::collections::dataset::base_frame::{
    gql_ir::AstNode as QueryAstNode,
    gql_match::{lower_query, MatchError},
    graph_source::GraphSources,
};

impl Link {
    /// Own the deferred Polars computation for an internal graph pattern.
    pub fn match_pattern(
        pattern: &QueryAstNode,
        sources: &GraphSources,
    ) -> Result<Self, MatchError> {
        Ok(Self::new(lower_query(pattern, sources)?))
    }

    /// Parameterized statement lowering, shared with VirtualStatement.
    pub fn match_pattern_with_args(
        pattern: &QueryAstNode,
        sources: &GraphSources,
        args: Option<&crate::collections::dataset::base_frame::source_provider::SourceArguments>,
    ) -> Result<Self, MatchError> {
        Ok(Self::new(
            crate::collections::dataset::base_frame::gql_match::lower_query_with_args(
                pattern, sources, args,
            )?,
        ))
    }

    pub fn match_pattern_with_bindings(
        pattern: &QueryAstNode,
        sources: &GraphSources,
        args: Option<&crate::collections::dataset::base_frame::source_provider::SourceArguments>,
        records: &crate::collections::dataset::base_frame::bindings::BindingFrames,
    ) -> Result<Self, MatchError> {
        Ok(Self::new(
            crate::collections::dataset::base_frame::gql_match::lower_query_with_bindings(
                pattern,
                sources,
                args,
                Some(records),
            )?,
        ))
    }
}
