//! BaseFrame's GQL Component API.
//!
//! Author a pattern with [`node`], [`outgoing`] or [`incoming`] and [`matching`].
//! Use [`BaseFrame::match_pattern`] for local sources or [`BaseFrame::gql`]
//! for a bound [`Statement`]. Both return the same three Components.
//! Inspect the result with [`BaseFrame::node`], the deferred computation with
//! [`BaseFrame::link`] and the replayable plan with [`BaseFrame::path`].

use super::compute::Runner;
use crate::collections::dataframe::pl::PolarsResult;

pub use super::{
    base::BaseFrame,
    gql_ir::{AstNode, LinkPattern, NodePattern},
    gql_match::MatchError,
    graph_source::{GraphSources, LinkSource, NodeSource},
    kg::KnowledgeGraph,
    source_provider::{CancellationToken, SourceArguments, SourceError, SourceResult, SourceValue},
    statement::Statement,
};
pub use crate::collections::dataset::{
    dsl::functions::graph::{gql_arg, gql_col, incoming, matching, node, outgoing},
    link::component::Link,
    node::component::Node,
    path::component::Path,
};
pub use crate::gql_return;

/// Shell registers this operation for both native Statements and graph workflows.
pub const GQL_COMPONENT: &str = "analytics.gql";

impl BaseFrame {
    /// Execute one Statement with its bound sources and provider overrides.
    /// Arguments and cancellation apply only to this invocation.
    pub fn gql(
        statement: &Statement,
        args: Option<&SourceArguments>,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<Self> {
        let mut runner = Runner::new(statement.clone(), args.cloned());
        if let Some(signal) = signal {
            runner = runner.with_signal(signal.clone());
        }
        runner.run()?;
        runner.into_base()
    }

    /// Lower a local MATCH against the supplied sources and collect its result.
    pub fn match_pattern(pattern: &AstNode, sources: &GraphSources) -> Result<Self, MatchError> {
        let link = Link::match_pattern(pattern, sources)?;
        Ok(Self::collect_link(link)?)
    }

    /// Realize an existing Link. Deriving both the Path and its Node here keeps
    /// the result paired with the computation that actually produced it.
    pub fn collect_link(link: Link) -> PolarsResult<Self> {
        let path = Path::from_link(&link);
        let node = path.collect()?;
        Ok(Self::from_components(node, link, path))
    }
}
