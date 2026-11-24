//! Parser-free graph authoring over BaseFrame's existing typed query IR.
//! Helpers construct values; Statement and Runner own execution.
use crate::collections::dataframe::{col, GDSExpr};
use crate::collections::dataset::base_frame::gql_ir::{
    AstNode, Direction, LinkPattern, NodePattern,
};

/// A property in a graph/LOAD binding. Compose with normal Polars scalar
/// operators and supported functions. Binding variables must not contain dots.
pub fn gql_col(variable: &str, property: &str) -> GDSExpr {
    col(&format!("{variable}.{property}"))
}

/// A statement argument inside a graph expression; supplied at each execution.
/// The variable name `$args` is reserved for this purpose.
pub fn gql_arg(name: &str) -> GDSExpr {
    col(&format!("$args.{name}"))
}

/// An unlabelled node pattern; use `with_label` and `with_property` to constrain it.
pub fn node(variable: impl Into<String>) -> NodePattern {
    NodePattern::new(variable, None)
}

/// Follow a named outgoing Link to its target node pattern.
pub fn outgoing(variable: impl Into<String>, target: NodePattern) -> LinkPattern {
    LinkPattern {
        variable: Some(variable.into()),
        label: None,
        direction: Direction::Outgoing,
        target,
    }
}

/// Follow a named incoming Link to the node at its stored source endpoint.
pub fn incoming(variable: impl Into<String>, target: NodePattern) -> LinkPattern {
    LinkPattern {
        direction: Direction::Incoming,
        ..outgoing(variable, target)
    }
}

/// MATCH a start node and an ordered sequence of Link patterns.
pub fn matching(start: NodePattern, links: impl IntoIterator<Item = LinkPattern>) -> AstNode {
    AstNode::Match {
        start,
        links: links.into_iter().collect(),
    }
}
