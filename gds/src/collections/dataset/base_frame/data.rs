//! FlowQuery graph/data.ts: IndexEntry, Layer and Data over Polars rows.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Graph identity indexes use non-null strings; Data.current returns a row
//! position, which NodeData/LinkData turn into their typed Object records.

use crate::collections::dataframe::{
    pl::{PolarsError, PolarsResult},
    GDSDataFrame,
};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

#[derive(Debug)]
pub struct IndexEntry {
    positions: Arc<RwLock<Vec<usize>>>,
    index: isize,
}
impl IndexEntry {
    pub fn new(positions: Vec<usize>) -> Self {
        Self {
            positions: Arc::new(RwLock::new(positions)),
            index: -1,
        }
    }
    pub fn add(&mut self, position: usize) {
        self.positions
            .write()
            .expect("IndexEntry positions")
            .push(position);
    }
    pub fn position(&self) -> Option<usize> {
        usize::try_from(self.index).ok().and_then(|index| {
            self.positions
                .read()
                .expect("IndexEntry positions")
                .get(index)
                .copied()
        })
    }
    pub fn reset(&mut self) {
        self.index = -1;
    }
    pub fn next(&mut self) -> bool {
        if self.index < self.positions.read().expect("IndexEntry positions").len() as isize - 1 {
            self.index += 1;
            true
        } else {
            false
        }
    }
}
/// FQ clone shares positions but starts a fresh cursor. Arc/RwLock preserves
/// the TS array's shared add behavior without making Components thread-local.
impl Clone for IndexEntry {
    fn clone(&self) -> Self {
        Self {
            positions: self.positions.clone(),
            index: -1,
        }
    }
}

pub struct Layer {
    // Preserve Map insertion order: _find without an index name uses the first.
    indexes: Vec<(String, HashMap<String, IndexEntry>)>,
    current: isize,
}
impl Default for Layer {
    fn default() -> Self {
        Self {
            indexes: Vec::new(),
            current: -1,
        }
    }
}
impl Clone for Layer {
    fn clone(&self) -> Self {
        Self {
            indexes: self.indexes.clone(),
            current: -1,
        }
    }
}
impl Layer {
    pub fn index(&mut self, name: &str) -> &mut HashMap<String, IndexEntry> {
        let position = self
            .indexes
            .iter()
            .position(|(key, _)| key == name)
            .unwrap_or_else(|| {
                self.indexes.push((name.to_owned(), HashMap::new()));
                self.indexes.len() - 1
            });
        &mut self.indexes[position].1
    }
    pub fn indexes(&self) -> &[(String, HashMap<String, IndexEntry>)] {
        &self.indexes
    }
    pub fn current(&self) -> isize {
        self.current
    }
    pub fn set_current(&mut self, current: isize) {
        self.current = current;
    }
}

/// Immutable Polars records, named indexes and a separate cursor layer per hop.
/// Cloning shares records/index positions and starts independent fresh cursors.
pub struct Data {
    records: GDSDataFrame,
    layers: HashMap<usize, Layer>,
}
impl Clone for Data {
    fn clone(&self) -> Self {
        Self {
            records: self.records.clone(),
            layers: self.layers.clone(),
        }
    }
}
impl Data {
    pub fn new(records: GDSDataFrame) -> Self {
        Self {
            records,
            layers: HashMap::from([(0, Layer::default())]),
        }
    }
    pub fn records(&self) -> &GDSDataFrame {
        &self.records
    }
    pub fn build_index(&mut self, key: &str, level: usize) -> PolarsResult<()> {
        let mut index = HashMap::new();
        for (position, value) in self.records.get_column(key)?.str()?.into_iter().enumerate() {
            let value = value.ok_or_else(|| {
                PolarsError::ComputeError(
                    format!("Data index `{key}` is null at row {position}").into(),
                )
            })?;
            index
                .entry(value.to_owned())
                .or_insert_with(|| IndexEntry::new(Vec::new()))
                .add(position);
        }
        *self.layer(level).index(key) = index;
        Ok(())
    }
    pub fn layer(&mut self, level: usize) -> &mut Layer {
        if !self.layers.contains_key(&level) {
            let first = self.layers.get(&0).expect("Data has layer zero").clone();
            self.layers.insert(level, first);
        }
        self.layers.get_mut(&level).expect("initialized")
    }
    pub fn find(&mut self, key: &str, level: usize, index_name: Option<&str>) -> bool {
        let end = self.records.row_count() as isize;
        let layer = self.layer(level);
        let index = match index_name {
            Some(name) => Some(layer.index(name)),
            None => layer.indexes.first_mut().map(|(_, index)| index),
        };
        let position = index
            .and_then(|index| index.get_mut(key))
            .and_then(|entry| if entry.next() { entry.position() } else { None });
        layer.current = position.map_or(end, |row| row as isize);
        position.is_some()
    }
    pub(crate) fn rewind_lookup(&mut self, key: &str, level: usize, index: &str) {
        if let Some(entry) = self.layer(level).index(index).get_mut(key) {
            entry.reset();
        }
    }
    pub fn reset(&mut self) {
        for layer in self.layers.values_mut() {
            layer.current = -1;
            for (_, index) in &mut layer.indexes {
                for entry in index.values_mut() {
                    entry.reset();
                }
            }
        }
    }
    pub fn next(&mut self, level: usize) -> bool {
        let last = self.records.row_count() as isize - 1;
        let layer = self.layer(level);
        if layer.current < last {
            layer.current += 1;
            true
        } else {
            false
        }
    }
    pub fn current(&self, level: usize) -> Option<usize> {
        let position = usize::try_from(self.layers.get(&level)?.current).ok()?;
        (position < self.records.row_count()).then_some(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    fn records() -> GDSDataFrame {
        GDSDataFrame::new(
            DataFrame::new(
                3,
                vec![
                    Series::new("id".into(), ["a", "a", "b"]).into(),
                    Series::new("other".into(), ["x", "y", "x"]).into(),
                ],
            )
            .unwrap(),
        )
    }
    #[test]
    fn index_entry_clone_resets_cursor_and_shares_added_positions() {
        let mut entry = IndexEntry::new(vec![2]);
        assert_eq!(entry.position(), None);
        assert!(entry.next());
        assert_eq!(entry.position(), Some(2));
        let mut clone = entry.clone();
        assert_eq!(clone.position(), None);
        entry.add(5);
        assert!(clone.next());
        assert_eq!(clone.position(), Some(2));
        assert!(clone.next());
        assert_eq!(clone.position(), Some(5));
        assert!(!clone.next());
        assert_eq!(clone.position(), Some(5));
        assert!(entry.next());
        assert_eq!(entry.position(), Some(5));
        clone.reset();
        assert!(clone.next());
        assert_eq!(clone.position(), Some(2));
    }
    #[test]
    fn named_indexes_default_order_layers_reset_and_mixed_cursor_operations_follow_fq() {
        let mut data = Data::new(records());
        data.build_index("other", 0).unwrap();
        data.build_index("id", 0).unwrap();
        assert_eq!(data.current(0), None);
        assert!(data.find("x", 0, None));
        assert_eq!(data.current(0), Some(0));
        assert!(data.find("x", 0, None));
        assert_eq!(data.current(0), Some(2));
        assert!(data.find("x", 1, None));
        assert_eq!(data.current(1), Some(0));
        assert!(!data.find("x", 0, None));
        assert_eq!(data.current(0), None);
        assert!(data.find("a", 0, Some("id")));
        assert_eq!(data.current(0), Some(0));
        assert!(data.next(0));
        assert_eq!(data.current(0), Some(1));
        assert!(data.next(0));
        assert!(!data.next(0));
        assert_eq!(data.current(0), Some(2));
        assert!(!data.find("missing", 0, Some("id")));
        assert_eq!(data.current(0), None);
        assert!(!data.next(0));
        data.reset();
        assert_eq!(data.current(0), None);
        assert_eq!(data.current(1), None);
        assert!(data.find("a", 0, Some("id")));
        assert_eq!(data.current(0), Some(0));
        assert!(data.find("x", 1, None));
        assert_eq!(data.current(1), Some(0));
        let mut clone = data.clone();
        assert_eq!(clone.current(0), None);
        assert!(clone.find("a", 0, Some("id")));
        assert_eq!(clone.current(0), Some(0));
        assert!(data.find("a", 0, Some("id")));
        assert_eq!(data.current(0), Some(1));
    }
    #[test]
    fn empty_records_and_unknown_indexes_have_no_current_row() {
        let mut data = Data::new(GDSDataFrame::new(DataFrame::empty()));
        assert!(!data.next(0));
        assert_eq!(data.current(0), None);
        assert!(!data.find("a", 3, Some("id")));
        assert_eq!(data.current(3), None);
    }
}
