//! Initial internal graph-query representation, constructed independently of text parsing.
//! GraphFrame's external parser is one consumer. Lowering and execution remain separate.

#[derive(Debug, Clone, PartialEq)]
pub struct NodePattern {
    pub variable: String,
    pub label: Option<String>,
    /// Equality constraints in this node source's column vocabulary.
    pub properties: std::collections::BTreeMap<String, crate::collections::dataframe::GDSExpr>,
    pub identity: Option<crate::collections::dataframe::GDSExpr>,
}

impl NodePattern {
    pub fn new(variable: impl Into<String>, label: Option<String>) -> Self {
        Self {
            variable: variable.into(),
            label,
            properties: Default::default(),
            identity: None,
        }
    }
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn set_property(
        &mut self,
        name: impl Into<String>,
        expression: crate::collections::dataframe::GDSExpr,
    ) {
        self.properties.insert(name.into(), expression);
    }
    pub fn property(&self, name: &str) -> Option<&crate::collections::dataframe::GDSExpr> {
        self.properties.get(name)
    }
    pub fn with_property(
        mut self,
        name: impl Into<String>,
        expression: crate::collections::dataframe::GDSExpr,
    ) -> Self {
        self.set_property(name, expression);
        self
    }
    pub fn with_identity(mut self, expression: crate::collections::dataframe::GDSExpr) -> Self {
        self.identity = Some(expression);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Outgoing,
    Incoming,
}

impl Direction {
    /// Stored endpoint at which a traversal starts.
    pub fn anchor_column(self) -> &'static str {
        match self {
            Self::Outgoing => "source",
            Self::Incoming => "target",
        }
    }

    /// Stored endpoint reached by that traversal; storage direction is unchanged.
    pub fn next_column(self) -> &'static str {
        match self {
            Self::Outgoing => "target",
            Self::Incoming => "source",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinkPattern {
    pub variable: Option<String>,
    pub label: Option<String>,
    pub direction: Direction,
    pub target: NodePattern,
}

impl LinkPattern {
    pub fn with_type(mut self, kind: impl Into<String>) -> Self {
        self.label = Some(kind.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    pub variable: String,
    pub name: String,
}

impl Property {
    pub fn new(variable: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            variable: variable.into(),
            name: name.into(),
        }
    }
    pub fn alias(self, alias: impl Into<String>) -> ReturnItem {
        ReturnItem {
            property: self,
            alias: alias.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchQuery {
    pub start: NodePattern,
    pub links: Vec<LinkPattern>,
    pub projection: Property,
}

/// One FQ RETURN property with an explicit result-column name.
#[derive(Debug, Clone, PartialEq)]
pub struct ReturnItem {
    pub property: Property,
    pub alias: String,
}

/// One computed row expression and its explicit result-column name.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionItem {
    pub expression: crate::collections::dataframe::GDSExpr,
    pub alias: String,
}

impl ExpressionItem {
    pub fn new(
        expression: crate::collections::dataframe::GDSExpr,
        alias: impl Into<String>,
    ) -> Self {
        Self {
            expression,
            alias: alias.into(),
        }
    }
}

/// A typed query tree. A Match establishes graph bindings; Project reads a
/// property from its input. These nodes describe work, not cursor state.
#[derive(Debug, Clone, PartialEq)]
pub enum AstNode {
    /// LOAD of a Polars record-valued LET binding AS variable.
    LoadBinding { name: String, variable: String },
    Match {
        start: NodePattern,
        links: Vec<LinkPattern>,
    },
    /// One optional directed Link between two already-bound nodes. Its fresh
    /// Link variable is null when no candidate satisfies the whole pattern.
    OptionalLink {
        input: Box<AstNode>,
        source: String,
        target: String,
        variable: String,
        kind: Option<String>,
    },
    /// A post-match binding test (`IS NULL`, or `IS NOT NULL` when negated).
    IsNull {
        input: Box<AstNode>,
        variable: String,
        negated: bool,
    },
    Project {
        input: Box<AstNode>,
        property: Property,
    },
    Return {
        input: Box<AstNode>,
        columns: Vec<ReturnItem>,
    },
    /// Row-preserving computed RETURN, using graph-qualified Polars expressions.
    ReturnExpressions {
        input: Box<AstNode>,
        columns: Vec<ExpressionItem>,
    },
    /// WHERE evaluated after its input establishes graph or record bindings.
    Where {
        input: Box<AstNode>,
        predicate: crate::collections::dataframe::GDSExpr,
    },
    /// The initial parameter-expression slice: property = $args.argument.
    ArgumentEquals {
        input: Box<AstNode>,
        property: Property,
        argument: String,
    },
}

impl AstNode {
    /// Filter matched graph/record rows using the graph-qualified expression DSL.
    pub fn where_expr(self, predicate: crate::collections::dataframe::GDSExpr) -> Self {
        Self::Where {
            input: Box::new(self),
            predicate,
        }
    }

    /// Project computed row expressions. Aggregation/grouping is a separate operation.
    pub fn returning_exprs(self, columns: impl IntoIterator<Item = ExpressionItem>) -> Self {
        Self::ReturnExpressions {
            input: Box::new(self),
            columns: columns.into_iter().collect(),
        }
    }

    /// RETURN named properties from this query's bindings.
    pub fn returning(self, columns: impl IntoIterator<Item = ReturnItem>) -> Self {
        Self::Return {
            input: Box::new(self),
            columns: columns.into_iter().collect(),
        }
    }
    /// Direct children in query-tree order. Match patterns are typed payloads.
    pub fn children(&self) -> impl Iterator<Item = &AstNode> {
        match self {
            Self::Match { .. } | Self::LoadBinding { .. } => None,
            Self::Project { input, .. }
            | Self::OptionalLink { input, .. }
            | Self::IsNull { input, .. }
            | Self::Return { input, .. }
            | Self::ReturnExpressions { input, .. }
            | Self::Where { input, .. }
            | Self::ArgumentEquals { input, .. } => Some(input.as_ref()),
        }
        .into_iter()
    }
}

impl From<MatchQuery> for AstNode {
    fn from(query: MatchQuery) -> Self {
        Self::Project {
            input: Box::new(Self::Match {
                start: query.start,
                links: query.links,
            }),
            property: query.projection,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_a_query_tree_without_an_external_parser() {
        let query = MatchQuery {
            start: NodePattern {
                variable: "a".into(),
                label: Some("A".into()),
                properties: Default::default(),
                identity: None,
            },
            links: vec![LinkPattern {
                variable: Some("r".into()),
                label: Some("KNOWS".into()),
                direction: Direction::Outgoing,
                target: NodePattern {
                    variable: "b".into(),
                    label: None,
                    properties: Default::default(),
                    identity: None,
                },
            }],
            projection: Property {
                variable: "b".into(),
                name: "name".into(),
            },
        };
        let tree = AstNode::from(query);
        let child = tree.children().next().unwrap();
        match child {
            AstNode::Match { start, links } => {
                assert_eq!(start.variable, "a");
                assert_eq!(links[0].target.variable, "b");
                assert_eq!(links[0].variable.as_deref(), Some("r"));
            }
            _ => panic!("expected Match input"),
        }
        assert_eq!(child.children().count(), 0);
    }
}
