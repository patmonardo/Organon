//! FlowQuery `NodeData` / `Data` cursor behavior over a Polars-backed Object.
//! Adapted from Microsoft FlowQuery; MIT notice: FLOWQUERY-LICENSE.

use super::object::{NodeObject, NodeRecord};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataset::base_frame::data::Data;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{
        pl::{DataFrame, NamedFrom, Series},
        GDSDataFrame,
    };

    #[test]
    fn find_keeps_duplicate_candidates_and_independent_hop_positions() {
        let object = NodeObject::from_dataframe(GDSDataFrame::new(
            DataFrame::new(3, vec![Series::new("id".into(), ["a", "a", "b"]).into()]).unwrap(),
        ));
        let mut data = NodeData::new(object).unwrap();
        assert!(data.current(0).is_none());
        assert!(data.find("a", 0));
        assert_eq!(data.current(0).unwrap().row(), 0);
        assert!(data.find("a", 0));
        assert_eq!(data.current(0).unwrap().row(), 1);
        assert!(data.find("a", 1));
        assert_eq!(data.current(1).unwrap().row(), 0);
        assert!(!data.find("a", 0));
        assert!(data.current(0).is_none());
        data.reset();
        assert!(data.next(0));
        assert_eq!(data.current(0).unwrap().row(), 0);
        assert!(data.next(0));
        assert_eq!(data.current(0).unwrap().row(), 1);
        assert!(data.next(0));
        assert_eq!(data.current(0).unwrap().row(), 2);
        assert!(!data.next(0));
        assert_eq!(data.current(0).unwrap().row(), 2); // FQ retains the last sequential row.
        data.reset();
        assert!(data.find("a", 0));
        assert!(data.next(0));
        assert_eq!(data.current(0).unwrap().row(), 1);
        assert!(data.find("b", 0));
        assert!(!data.next(0));
    }
}

/// FQ NodeData composes the shared Data cursor and the typed Node Object.
#[derive(Clone)]
pub struct NodeData {
    object: NodeObject,
    data: Data,
}
impl NodeData {
    pub fn new(object: NodeObject) -> PolarsResult<Self> {
        let mut data = Data::new(object.dataframe().clone());
        data.build_index("id", 0)?;
        Ok(Self { object, data })
    }
    pub fn object(&self) -> &NodeObject {
        &self.object
    }
    pub fn records(&self) -> &crate::collections::dataframe::GDSDataFrame {
        self.data.records()
    }
    pub fn reset(&mut self) {
        self.data.reset();
    }
    pub fn next(&mut self, hop: usize) -> bool {
        self.data.next(hop)
    }
    pub fn find(&mut self, id: &str, hop: usize) -> bool {
        self.data.find(id, hop, Some("id"))
    }
    pub fn current(&self, hop: usize) -> Option<NodeRecord> {
        self.data
            .current(hop)
            .map(|row| NodeRecord::new(self.object.clone(), row))
    }
}
