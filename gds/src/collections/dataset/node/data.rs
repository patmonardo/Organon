//! FlowQuery `NodeData` / `Data` cursor behavior over a Polars-backed Object.
//! Adapted from Microsoft FlowQuery; MIT notice: FLOWQUERY-LICENSE.

use super::object::{NodeColumn, NodeObject, NodeRecord};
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
    column: NodeColumn,
    data: Data,
}
impl NodeData {
    pub fn new(object: NodeObject) -> PolarsResult<Self> {
        Self::from_column(NodeColumn::new(object))
    }
    pub(crate) fn from_column(column: NodeColumn) -> PolarsResult<Self> {
        let mut data = Data::new(column.dataframe().clone());
        data.build_index("id", 0)?;
        Ok(Self { column, data })
    }
    pub(crate) fn column(&self) -> &NodeColumn {
        &self.column
    }
    pub fn object(&self) -> &NodeObject {
        self.column.object()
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
    pub(crate) fn lookup(&mut self, id: &str, origin: &str) -> Option<NodeRecord> {
        self.data.rewind_lookup(id, 0, "id");
        while self.find(id, 0) {
            let record = self.current(0).expect("bound candidate");
            if record.namespace() == origin {
                return Some(record);
            }
        }
        None
    }
    pub fn current(&self, hop: usize) -> Option<NodeRecord> {
        self.data.current(hop).and_then(|row| self.column.get(row))
    }
}
