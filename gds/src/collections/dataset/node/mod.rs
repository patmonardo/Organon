//! Node Component: an identified, DataFrame-backed collection of nodes.
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::knowledge_graph::{strings, KnowledgeGraphError};
use std::collections::HashSet;

pub mod component;
mod frames;

/// Node records live in the DataFrame; other columns retain their properties.
#[derive(Debug, Clone)]
pub struct Node {
    dataframe: GDSDataFrame,
}

/// One node's identity and row in the Node Component's DataFrame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeEntry {
    id: String,
    row: usize,
}
impl NodeEntry {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn row(&self) -> usize {
        self.row
    }
}
impl Node {
    /// Require a non-null, unique string `id` column.
    pub fn new(dataframe: GDSDataFrame) -> Result<Self, KnowledgeGraphError> {
        let ids = strings(&dataframe, "id", "nodes")?;
        let mut seen = HashSet::new();
        for id in &ids {
            if !seen.insert(id) {
                return Err(KnowledgeGraphError::DuplicateId {
                    kind: "node",
                    id: id.clone(),
                });
            }
        }
        Ok(Self { dataframe })
    }
    pub fn dataframe(&self) -> &GDSDataFrame {
        &self.dataframe
    }
    pub fn get(&self, id: &str) -> Result<Option<NodeEntry>, KnowledgeGraphError> {
        Ok(strings(&self.dataframe, "id", "nodes")?
            .into_iter()
            .enumerate()
            .find(|(_, value)| value == id)
            .map(|(row, id)| NodeEntry { id, row }))
    }
}
