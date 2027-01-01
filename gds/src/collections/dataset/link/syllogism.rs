//! Compose a graph pattern with sources, arguments and prior bindings.

use super::component::Link;
use crate::collections::dataframe::pl::{PolarsError, PolarsResult};
use crate::collections::dataset::base_frame::{
    gql_ir::AstNode as QueryAstNode,
    gql_match::{lower_query, MatchError},
    graph_source::{GraphSources, LinkSource, NodeSource},
};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::{base_frame::RecordJudgment, node::object::NodeValue};

impl<'s, 'p> Syllogism<'s, 'p> for Link {
    type Mediation = RecordJudgment<'p, &'p NodeValue>;
    type Conclusion = Endpoint<'s>;
    type InferenceError = PolarsError;

    /// Follow the matched Link from a matched Node in the anchor graph.
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        let (link, direction) = premise.record();
        let anchor = mediation.record();
        if !premise.holds()
            || !mediation.holds()
            || anchor.namespace() != link.endpoint_namespace(direction, true)
            || anchor.id()? != link.anchor_id(direction)
        {
            return Err(PolarsError::ComputeError(
                "no matching Link from this anchor".into(),
            ));
        }
        let conclusion = Endpoint {
            graph: link.endpoint_namespace(direction, false),
            id: link.next_id(direction),
        };
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

/// Identity is local to the graph reached by the traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Endpoint<'a> {
    pub graph: &'a str,
    pub id: &'a str,
}

impl Link {
    /// Use this computation as the Node table of another MATCH without collecting it.
    pub fn graph_nodes(&self) -> PolarsResult<NodeSource> {
        NodeSource::from_lazy(self.lazyframe().clone())
    }

    /// Use the computed relationships in another MATCH. The result schema must
    /// include string `id`, `source` and `target` columns.
    pub fn graph_links(&self) -> PolarsResult<LinkSource> {
        LinkSource::from_lazy(self.lazyframe().clone())
    }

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
