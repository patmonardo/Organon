//! FlowQuery RelationshipReference: reuse a live Link's row at a given hop.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::{component::Link, match_collector::LinkBinding};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataset::base_frame::ast_node::AstNode;
use std::{cell::RefCell, rc::Rc};

pub struct LinkReference {
    link: Link,
    reference: Rc<RefCell<Link>>,
}
impl LinkReference {
    pub fn new(mut link: Link, reference: Rc<RefCell<Link>>) -> Self {
        link.reset();
        Self { link, reference }
    }
    pub fn link(&self) -> &Link {
        &self.link
    }
    pub fn reference(&self) -> &Rc<RefCell<Link>> {
        &self.reference
    }
    /// FQ's reference reads currentRecord(hop); it never rescans LinkData.
    /// Target Node continuation is deferred with the traversal driver.
    pub fn find(&mut self, _id: &str, hop: usize, origin: Option<&str>) -> PolarsResult<bool> {
        let record = self.reference.borrow().current_record(hop);
        self.link.reset();
        let Some(record) = record else {
            return Ok(false);
        };
        if origin
            .is_some_and(|origin| origin != record.endpoint_namespace(self.link.direction(), true))
        {
            return Ok(false);
        }
        // FQ RelationshipReference.find does not compare the passed id. It
        // reuses the already-bound row; retain that behavior explicitly.
        self.link.set_frame(hop, record.clone());
        self.link.push_match(record, "");
        Ok(true)
    }
}
impl AstNode for LinkReference {
    type Value = LinkBinding;
    fn value(&self) -> Option<&LinkBinding> {
        self.link.value()
    }
}
