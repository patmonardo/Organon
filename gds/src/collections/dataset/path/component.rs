//! BaseFrame's Path Component.

use super::{
    match_operation::{CorrelatedRows, Match, MatchRow, ResolvedRows},
    pattern::{error, Pattern, PatternValue},
    patterns::Patterns,
    walk::PathWalk,
};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::{GDSDataFrame, GDSExpr, GDSIrPlan, GDSPlan};
use crate::collections::dataset::base_frame::{
    data_resolver::DataResolver, graph_source::GraphSources, source_provider::SourceArguments,
};
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::link::component::Link;
use crate::collections::dataset::node::component::Node;

use std::collections::BTreeMap;

/// Owns execution, MATCH definitions, and saved walks for a BaseFrame stage.
#[derive(Clone)]
pub struct Path {
    plan: GDSPlan,
    sources: Option<GraphSources>,
    operation: Match,
    initialized: bool,
    pub(super) walks: BTreeMap<String, PathWalk>,
}

impl Path {
    pub(crate) fn new(plan: GDSPlan) -> Self {
        Self {
            plan,
            sources: None,
            operation: Match::default(),
            initialized: false,
            walks: BTreeMap::new(),
        }
    }

    pub fn walks(&self) -> &BTreeMap<String, PathWalk> {
        &self.walks
    }

    pub fn add_walk(&mut self, walk: PathWalk) -> Result<(), FrameError> {
        if self.walks.contains_key(walk.id()) {
            return Err(FrameError::refused(
                "path",
                format!("duplicate walk ID {}", walk.id()),
            ));
        }
        self.walks.insert(walk.id().to_owned(), walk);
        Ok(())
    }

    pub fn from_link(link: &Link) -> Self {
        Self::new(link.lazyframe().plan())
    }

    /// Execute the lowered plan and return the Node that appeared.
    pub fn collect(&self) -> PolarsResult<Node> {
        self.plan
            .lazy()
            .collect()
            .map(GDSDataFrame::new)
            .map(Node::new)
    }

    pub fn optimized(&self) -> PolarsResult<GDSIrPlan> {
        self.plan.optimized()
    }

    pub fn plan(&self) -> &GDSPlan {
        &self.plan
    }

    pub(crate) fn into_plan(self) -> GDSPlan {
        self.plan
    }
}

impl Path {
    /// An abstract graph is its Node/Link sources, which may remain lazy.
    /// The stage plan initially scans the graph's nodes; pattern execution
    /// is exposed separately through next_match and Pattern values.
    pub fn from_graph(sources: GraphSources) -> Self {
        let mut path = Self::new(sources.nodes.scan().plan());
        path.bind_graph(sources);
        path
    }
    pub fn bind_graph(&mut self, sources: GraphSources) {
        self.operation.reset();
        self.sources = Some(sources);
        self.initialized = false;
    }
    pub fn graph_sources(&self) -> Option<&GraphSources> {
        self.sources.as_ref()
    }
    pub fn patterns(&self) -> &Patterns {
        self.operation.patterns()
    }
    pub fn set_patterns(&mut self, patterns: Patterns) {
        self.operation.reset();
        self.operation.set_patterns(patterns);
        self.initialized = false;
    }
    pub fn add_pattern(&mut self, pattern: Pattern) {
        self.operation.add_pattern(pattern);
        self.initialized = false;
    }
    pub fn initialize_patterns(&mut self) -> PolarsResult<()> {
        if let Some(sources) = &self.sources {
            self.operation.initialize(sources)?;
        } else {
            // Reconstructed patterns can carry their own persisted sources.
            self.operation.reset();
        }
        self.operation.verify()?;
        self.initialized = true;
        Ok(())
    }
    /// Materialize the Match's candidates using a caller-owned resolver.
    /// The caller can close it after this call and continue matching in RAM.
    pub fn initialize_patterns_with_resolver(
        &mut self,
        resolver: &mut DataResolver,
    ) -> PolarsResult<()> {
        self.initialize_patterns_with_args(resolver, None)
    }
    /// Stage a new caller scope. Failed initialization preserves the previous Match.
    pub fn initialize_patterns_with_args(
        &mut self,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<()> {
        self.operation.initialize_with_args(resolver, args)?;
        self.initialized = true;
        Ok(())
    }
    /// Traverse a single MATCH with left-to-right dependencies. Keep the
    /// resolver open until this cursor is exhausted or dropped.
    pub fn matches_with_resolver<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
    ) -> PolarsResult<ResolvedRows<'a>> {
        self.operation.run_with_resolver(resolver, args)
    }
    /// Apply a scalar WHERE to this execution only. OPTIONAL yields a null
    /// extension when no complete candidate satisfies the expression.
    pub fn matches_where<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
        predicate: &GDSExpr,
    ) -> PolarsResult<ResolvedRows<'a>> {
        self.operation.run_filtered(resolver, args, Some(predicate))
    }

    /// Execute this Path as the next MATCH clause for an upstream graph row.
    /// The template and any existing traversal remain unchanged.
    pub fn matches_for_input(
        &self,
        input: MatchRow,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<CorrelatedRows> {
        self.operation.run_for_input(input, resolver, args)
    }
    pub fn match_operation(&self) -> &Match {
        &self.operation
    }
    pub fn optional_match(&self) -> bool {
        self.operation.optional()
    }
    pub fn set_optional_match(&mut self, optional: bool) {
        self.operation.set_optional(optional);
    }
    pub fn bind_match_input(&mut self, row: MatchRow) {
        self.operation.bind_input(row);
    }
    pub fn match_value(&self) -> Option<&MatchRow> {
        self.operation.value()
    }
    pub fn next_match(&mut self) -> PolarsResult<bool> {
        if !self.initialized {
            self.initialize_patterns()?;
        }
        self.operation.next()
    }
    pub fn pattern_values(&self) -> Vec<PatternValue> {
        self.operation.patterns().values()
    }
    pub fn reset_patterns(&mut self) {
        self.operation.reset();
    }
    pub fn validate_graph(
        &self,
    ) -> Result<
        crate::collections::dataset::base_frame::kg::KnowledgeGraph,
        crate::collections::dataset::base_frame::kg::KnowledgeGraphError,
    > {
        self.sources
            .as_ref()
            .ok_or_else(|| {
                crate::collections::dataset::base_frame::kg::KnowledgeGraphError::DataFrame(error(
                    "Path has no graph sources",
                ))
            })?
            .collect_graph()
    }
}
