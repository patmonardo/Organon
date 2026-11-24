//! FQ NodeReference: reuse the live value supplied by another AST participant.
//! Adapted from Microsoft FlowQuery; MIT notice: FLOWQUERY-LICENSE.

use super::{component::Node, object::NodeRecord};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataset::base_frame::ast_node::AstNode;
use std::cell::RefCell;
use std::rc::Rc;

/// Rc/RefCell is the Rust spelling of a shared, mutable reference in this
/// single-threaded query cursor. It is not part of persisted BaseFrame state.
pub struct NodeReference {
    node: Node,
    reference: Rc<RefCell<dyn AstNode<Value = NodeRecord>>>,
}

impl NodeReference {
    pub fn new(mut node: Node, reference: Rc<RefCell<dyn AstNode<Value = NodeRecord>>>) -> Self {
        node.set_value(None);
        Self { node, reference }
    }
    pub fn node(&self) -> &Node {
        &self.node
    }
    pub fn reference(&self) -> &Rc<RefCell<dyn AstNode<Value = NodeRecord>>> {
        &self.reference
    }
    /// FQ references reuse their source's binding; they do not rescan NodeData.
    pub fn next(&mut self) -> bool {
        let value = self.reference.borrow().value().cloned();
        let found = value.is_some();
        self.node.set_value(value);
        found
    }
    pub fn find(&mut self, id: &str, origin: Option<&str>) -> PolarsResult<bool> {
        let value = self.reference.borrow().value().cloned();
        if let Some(record) = value {
            if record.id()? == id && origin.is_none_or(|origin| origin == record.namespace()) {
                self.node.set_value(Some(record));
                return Ok(true);
            }
        }
        self.node.set_value(None);
        Ok(false)
    }
}

impl AstNode for NodeReference {
    type Value = NodeRecord;
    fn value(&self) -> Option<&NodeRecord> {
        self.node.value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{
        pl::{DataFrame, NamedFrom, Series},
        GDSDataFrame,
    };

    #[test]
    fn reference_reads_the_live_binding_and_checks_identity_and_origin() {
        let source = Rc::new(RefCell::new(Node::new(GDSDataFrame::new(
            DataFrame::new(
                2,
                vec![
                    Series::new("id".into(), ["a", "b"]).into(),
                    Series::new("_graph".into(), ["team", "team"]).into(),
                ],
            )
            .unwrap(),
        ))));
        let base = source.borrow().clone();
        let mut reference = NodeReference::new(base, source.clone());
        assert!(!reference.next());
        assert!(source.borrow_mut().next().unwrap());
        assert!(reference.find("a", Some("team")).unwrap());
        assert_eq!(reference.value().unwrap().id().unwrap(), "a");
        assert!(!reference.find("a", Some("other")).unwrap());
        assert!(source.borrow_mut().next().unwrap());
        assert!(reference.next());
        assert_eq!(reference.value().unwrap().id().unwrap(), "b");
        assert!(!reference.find("a", None).unwrap());
        assert!(!source.borrow_mut().next().unwrap());
        assert!(!reference.next());
    }
}
