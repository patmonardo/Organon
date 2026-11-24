//! BaseFrame's Path Component.

use super::{
    match_operation::{Match, MatchRow},
    pattern::{error, Pattern, PatternValue},
    patterns::Patterns,
};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::{GDSDataFrame, GDSIrPlan, GDSPlan};
use crate::collections::dataset::base_frame::graph_source::GraphSources;
use crate::collections::dataset::link::component::Link;
use crate::collections::dataset::node::component::Node;

/// Owns the lowered execution plan of a BaseFrame stage.
#[derive(Clone)]
pub struct Path {
    plan: GDSPlan,
    sources: Option<GraphSources>,
    operation: Match,
    initialized: bool,
}

impl Path {
    pub(crate) fn new(plan: GDSPlan) -> Self {
        Self {
            plan,
            sources: None,
            operation: Match::default(),
            initialized: false,
        }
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
