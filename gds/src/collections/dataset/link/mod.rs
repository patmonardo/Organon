//! Link Component: identified directed links, backed by a DataFrame.
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::knowledge_graph::{strings, KnowledgeGraphError};
use std::collections::HashSet;

pub mod component;
mod frames;

#[derive(Debug, Clone)]
pub struct Link {
    dataframe: GDSDataFrame,
}

/// One Link's identity, directed endpoints and source DataFrame row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEntry {
    id: String,
    source: String,
    target: String,
    row: usize,
}
impl LinkEntry {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn target(&self) -> &str {
        &self.target
    }
    pub fn row(&self) -> usize {
        self.row
    }
}
impl Link {
    /// Require unique non-null string `id` and non-null string endpoints.
    /// Endpoint existence is checked by the KnowledgeGraph joining Components.
    pub fn new(dataframe: GDSDataFrame) -> Result<Self, KnowledgeGraphError> {
        let ids = strings(&dataframe, "id", "links")?;
        strings(&dataframe, "source", "links")?;
        strings(&dataframe, "target", "links")?;
        let mut seen = HashSet::new();
        for id in &ids {
            if !seen.insert(id) {
                return Err(KnowledgeGraphError::DuplicateId {
                    kind: "link",
                    id: id.clone(),
                });
            }
        }
        Ok(Self { dataframe })
    }
    pub fn dataframe(&self) -> &GDSDataFrame {
        &self.dataframe
    }
    pub fn entries(&self) -> Result<Vec<LinkEntry>, KnowledgeGraphError> {
        let ids = strings(&self.dataframe, "id", "links")?;
        let sources = strings(&self.dataframe, "source", "links")?;
        let targets = strings(&self.dataframe, "target", "links")?;
        Ok(ids
            .into_iter()
            .zip(sources)
            .zip(targets)
            .enumerate()
            .map(|(row, ((id, source), target))| LinkEntry {
                id,
                source,
                target,
                row,
            })
            .collect())
    }
    pub fn get(&self, id: &str) -> Result<Option<LinkEntry>, KnowledgeGraphError> {
        Ok(self.entries()?.into_iter().find(|link| link.id == id))
    }
}
