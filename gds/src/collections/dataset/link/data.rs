//! FlowQuery RelationshipData: endpoint indexes and independent hop cursors.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::object::{LinkObject, LinkRecord};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::{data::Data, gql_ir::Direction};

/// FQ RelationshipData composes Data and indexes both stored endpoints.
#[derive(Clone)]
pub struct LinkData {
    object: LinkObject,
    data: Data,
}
impl LinkData {
    pub fn new(object: LinkObject) -> Self {
        let mut data = Data::new(object.dataframe().clone());
        data.build_index("source", 0)
            .expect("LinkObject validates source");
        data.build_index("target", 0)
            .expect("LinkObject validates target");
        Self { object, data }
    }
    pub fn object(&self) -> &LinkObject {
        &self.object
    }
    pub fn records(&self) -> &GDSDataFrame {
        self.data.records()
    }
    pub fn reset(&mut self) {
        self.data.reset();
    }
    pub fn next(&mut self, hop: usize) -> bool {
        self.data.next(hop)
    }
    pub fn find(&mut self, id: &str, hop: usize, direction: Direction) -> bool {
        self.data.find(id, hop, Some(direction.anchor_column()))
    }
    pub fn current(&self, hop: usize) -> Option<LinkRecord> {
        self.data
            .current(hop)
            .map(|row| LinkRecord::new(self.object.clone(), row))
    }
    pub fn properties(&self) -> Option<GDSDataFrame> {
        self.current(0).map(|record| record.properties())
    }
}
