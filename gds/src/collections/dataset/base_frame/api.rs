//! BaseFrame's GQL Component API.
//!
//! Author a pattern with [`node`] and [`matching`]. Choose [`outgoing`], [`incoming`]
//! or [`undirected`] for each Link. Use [`shortest_path`] or [`all_shortest_paths`]
//! to select by hop count. Test a [`gql_pattern`] against the current
//! bindings with [AstNode::where_patterns]. Use [GraphPattern::project]
//! to collect values with [AstNode::with_comprehension] or [gql_return!].
//! Use [`BaseFrame::match_pattern`] for local sources or [`BaseFrame::gql`]
//! for a bound [`Statement`]. Both return the same three Components.
//! Inspect the result with [`BaseFrame::node`], the deferred computation with
//! [`BaseFrame::link`] and the replayable plan with [`BaseFrame::path`].

use super::compute::Runner;
use crate::collections::dataframe::{pl::PolarsResult, GDSDataFrame, GDSLazyFrame, GDSPlan};
use std::fmt;

pub use super::{
    base::BaseFrame,
    gql_ir::{
        AggregateItem, AstNode, ExpressionItem, GraphPattern, InvalidPercentile, LinkPattern,
        NodePattern, OrderItem, PatternComprehension, PatternExpressions, Percentile, Projection,
        ProjectionItem, Reducer,
    },
    gql_match::MatchError,
    graph_source::{GraphSources, LinkSource, NodeSource},
    kg::KnowledgeGraph,
    source_provider::{CancellationToken, SourceArguments, SourceError, SourceResult, SourceValue},
    statement::Statement,
};
pub use crate::collections::dataset::{
    dsl::functions::graph::{
        all_shortest_paths, gql_arg, gql_col, gql_count, gql_count_rows, gql_keys, gql_pattern,
        gql_var, incoming, matching, node, outgoing, shortest_path, undirected,
    },
    link::component::Link,
    node::component::Node,
    path::component::Path,
};
pub use crate::{gql_return, gql_with};

/// Shell registers this operation for both native Statements and graph workflows.
pub const GQL_COMPONENT: &str = "analytics.gql";

/// The three physical objects already held by a BaseFrame. A materialized
/// stage can have further Plan steps on its Path beyond the Link computation.
pub struct BaseFrameInspection<'a> {
    pub dataframe: &'a GDSDataFrame,
    pub lazyframe: &'a GDSLazyFrame,
    pub plan: &'a GDSPlan,
}

impl fmt::Display for BaseFrameInspection<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "BaseFrame — realization")?;
        writeln!(
            f,
            "  Node (DataFrame): {} row(s)",
            self.dataframe.row_count()
        )?;
        for (name, dtype) in self.dataframe.schema().iter() {
            writeln!(f, "    {name}: {dtype}")?;
        }
        writeln!(f, "  Link (LazyFrame): {:?}", self.lazyframe.plan().kinds())?;
        write!(f, "  Path (Plan): {:?}", self.plan.kinds())
    }
}

impl BaseFrame {
    /// Borrow the DataFrame, LazyFrame and Plan without collecting or replaying.
    pub fn inspect(&self) -> BaseFrameInspection<'_> {
        BaseFrameInspection {
            dataframe: self.dataframe(),
            lazyframe: self.lazyframe(),
            plan: self.plan(),
        }
    }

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
