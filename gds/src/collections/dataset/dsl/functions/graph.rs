//! Parser-free graph authoring over BaseFrame's existing typed query IR.
//! These functions only construct values; Statement and Runner own execution.
use crate::collections::dataset::base_frame::gql_ir::{
    AstNode, Direction, LinkPattern, NodePattern,
};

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
