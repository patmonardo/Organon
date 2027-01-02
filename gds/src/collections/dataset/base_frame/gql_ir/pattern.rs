//! Scalar tests and list comprehensions over one Path. Tests reference
//! bound names. Comprehensions can also bind local Nodes, Links and a Path.
//! Both share the correlated plan, provider, replay and witness rules.
use super::{AstNode, LinkPattern, NodePattern, PathSegment, ProjectionItem, SubqueryValue};
use crate::collections::dataframe::{col, GDSExpr};

#[derive(Clone, Debug, PartialEq)]
pub struct GraphPattern(AstNode);

impl From<LinkPattern> for PathSegment {
    fn from(link: LinkPattern) -> Self {
        link.fixed()
    }
}

// The internal names live only in the branch, never in the author's scope.
const ANONYMOUS: &str = "\0pattern.node.";
const TEMP: &str = "\0pattern.value.";

pub(crate) fn anonymous(name: &str) -> bool {
    name.starts_with(ANONYMOUS)
}

pub(crate) fn temporary(name: &str) -> bool {
    name.starts_with(TEMP)
}

/// Build one Path. Empty names denote independent anonymous positions.
/// Predicates and size require every named entity to be bound already.
/// Use GraphPattern::project to introduce local names in a comprehension.
pub fn gql_pattern(
    mut start: NodePattern,
    links: impl IntoIterator<Item = impl Into<PathSegment>>,
) -> GraphPattern {
    let mut segments: Vec<_> = links.into_iter().map(Into::into).collect();
    for (i, node) in std::iter::once(&mut start)
        .chain(segments.iter_mut().map(|s| &mut s.link.target))
        .enumerate()
    {
        if node.variable.is_empty() {
            node.variable = format!("{ANONYMOUS}{i}");
        }
    }
    for segment in &mut segments {
        if segment.link.variable.as_deref() == Some("") {
            segment.link.variable = None;
        }
    }
    GraphPattern(if segments.iter().all(|s| s.hops.is_none()) {
        AstNode::Match {
            start,
            links: segments.into_iter().map(|s| s.link).collect(),
        }
    } else {
        AstNode::MatchRanges {
            alias: "\0pattern.path".into(),
            start,
            segments,
        }
    })
}

/// One list element per qualifying match, in traversal order.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternComprehension {
    pattern: GraphPattern,
    projection: GDSExpr,
    predicate: Option<GDSExpr>,
}

impl GraphPattern {
    /// Project each match, preserving duplicate values and null elements.
    pub fn project(self, projection: GDSExpr) -> PatternComprehension {
        PatternComprehension {
            pattern: self,
            projection,
            predicate: None,
        }
    }
}

impl PatternComprehension {
    /// Apply the local WHERE before evaluating the projection.
    pub fn where_expr(mut self, predicate: GDSExpr) -> Self {
        self.predicate = Some(match self.predicate {
            Some(previous) => previous.and(predicate),
            None => predicate,
        });
        self
    }

    /// Give the matched Path a local name for the predicate and projection.
    pub fn named_path(mut self, name: impl Into<String>) -> Self {
        let name = name.into();
        match &mut self.pattern.0 {
            AstNode::MatchRanges { alias, .. } | AstNode::NamedPath { alias, .. } => *alias = name,
            _ => self.pattern.0 = self.pattern.0.named_path(name),
        }
        self
    }

    fn into_branch(self) -> (GraphPattern, SubqueryValue) {
        let mut pattern = self.pattern;
        if let Some(predicate) = self.predicate {
            pattern.0 = pattern.0.where_expr(predicate);
        }
        (pattern, SubqueryValue::Comprehension(self.projection))
    }
}

/// Values inside one WHERE or RETURN. Expressions compose with normal
/// Polars comparisons, Boolean operators and Dataset scalar functions.
#[derive(Default)]
pub struct PatternExpressions(Vec<(GraphPattern, SubqueryValue)>);

impl PatternExpressions {
    fn value(&mut self, pattern: GraphPattern, value: SubqueryValue) -> GDSExpr {
        let slot = self.0.len();
        self.0.push((pattern, value));
        col(&format!("$with.{TEMP}{slot}"))
    }

    fn bind(self, mut input: AstNode) -> AstNode {
        for (slot, (pattern, value)) in self.0.into_iter().enumerate() {
            input = input.subquery(pattern.0, value, format!("{TEMP}{slot}"));
        }
        input
    }

    /// Use a comprehension as a list expression within this clause.
    pub fn collect(&mut self, list: PatternComprehension) -> GDSExpr {
        let (pattern, value) = list.into_branch();
        self.value(pattern, value)
    }

    pub fn exists(&mut self, pattern: GraphPattern) -> GDSExpr {
        self.value(pattern, SubqueryValue::PatternExists)
    }

    pub fn size(&mut self, pattern: GraphPattern) -> GDSExpr {
        self.value(pattern, SubqueryValue::PatternSize)
    }
}

impl AstNode {
    /// Filter the current rows with a graph predicate.
    pub fn where_pattern(self, pattern: GraphPattern) -> Self {
        self.where_patterns(|p| p.exists(pattern))
    }

    /// Combine pattern tests and scalar expressions in one WHERE.
    pub fn where_patterns(self, build: impl FnOnce(&mut PatternExpressions) -> GDSExpr) -> Self {
        let mut expressions = PatternExpressions::default();
        let predicate = build(&mut expressions);
        expressions.bind(self).where_expr(predicate)
    }

    /// Compose pattern expressions directly in RETURN.
    pub fn returning_patterns<I: IntoIterator>(
        self,
        build: impl FnOnce(&mut PatternExpressions) -> I,
    ) -> Self
    where
        I::Item: Into<ProjectionItem>,
    {
        let mut expressions = PatternExpressions::default();
        let columns = build(&mut expressions);
        expressions.bind(self).returning_projection(columns)
    }

    /// Name a comprehension result for later expressions via gql_var.
    pub fn with_comprehension(self, list: PatternComprehension, alias: impl Into<String>) -> Self {
        let (pattern, value) = list.into_branch();
        self.subquery(pattern.0, value, alias)
    }

    /// Bind a scalar pattern predicate for a later expression via gql_var.
    pub fn with_pattern(self, pattern: GraphPattern, alias: impl Into<String>) -> Self {
        self.subquery(pattern.0, SubqueryValue::PatternExists, alias)
    }

    /// Bind size(pattern), counting every matching Link sequence.
    pub fn with_pattern_size(self, pattern: GraphPattern, alias: impl Into<String>) -> Self {
        self.subquery(pattern.0, SubqueryValue::PatternSize, alias)
    }
}
