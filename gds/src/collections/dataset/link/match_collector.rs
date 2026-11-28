//! FlowQuery RelationshipMatchCollector: match stack and cycle detection.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::object::LinkRecord;
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::node::object::NodeRecord;

#[derive(Debug, Clone)]
pub struct LinkMatchRecord {
    pub kind: Option<String>,
    pub start_node: Option<NodeRecord>,
    pub end_node: Option<NodeRecord>,
    pub properties: GDSDataFrame,
    pub record: LinkRecord,
}

/// FQ returns null, a single match, or an array according to stack depth.
#[derive(Debug, Clone)]
pub enum LinkBinding {
    Single(LinkMatchRecord),
    Multiple(Vec<LinkMatchRecord>),
}

/// Compatibility name for the single or multiple MATCH binding.
pub type LinkValue = LinkBinding;

#[derive(Clone, Default)]
pub struct LinkMatchCollector {
    matches: Vec<LinkMatchRecord>,
    node_ids: Vec<String>,
}
impl LinkMatchCollector {
    pub fn push(
        &mut self,
        record: LinkRecord,
        traversal_id: &str,
        kind: Option<&str>,
        start_node: Option<NodeRecord>,
    ) {
        self.matches.push(LinkMatchRecord {
            kind: record.kind().or(kind).map(str::to_owned),
            start_node,
            end_node: None,
            properties: record.properties(),
            record,
        });
        self.node_ids.push(traversal_id.to_owned());
    }
    pub fn set_end_node(&mut self, node: Option<NodeRecord>) {
        if let Some(last) = self.matches.last_mut() {
            last.end_node = node;
        }
    }
    pub fn pop(&mut self) -> Option<LinkMatchRecord> {
        self.node_ids.pop();
        self.matches.pop()
    }
    pub fn matches(&self) -> &[LinkMatchRecord] {
        &self.matches
    }
    pub fn value(&self) -> Option<LinkBinding> {
        match self.matches.as_slice() {
            [] => None,
            [single] => Some(LinkBinding::Single(single.clone())),
            matches => Some(LinkBinding::Multiple(matches.to_vec())),
        }
    }
    pub fn is_circular(&self, next_id: &str) -> bool {
        self.node_ids.iter().any(|id| id == next_id)
    }
}
