use super::GraphFrame;
use crate::projection::RelationshipType;
use crate::types::graph_store::{DeletionResult, GraphStore};

impl GraphFrame {
    /// Return a successor and the number of removed property columns.
    pub fn drop_node_properties(
        &self,
        keys: &[String],
        fail_if_missing: bool,
    ) -> Result<(Self, u64), String> {
        let mut next = self.whole_store()?.clone();
        let mut removed = 0;
        for key in keys {
            if !next.has_node_property(key) {
                if fail_if_missing && !self.store().has_node_property(key) {
                    return Err(format!("Unknown node property '{key}'"));
                }
                continue;
            }
            next.remove_node_property(key).map_err(|e| e.to_string())?;
            removed += 1;
        }
        Ok((self.successor(next)?, removed))
    }

    pub fn drop_graph_property(
        &self,
        key: &str,
        fail_if_missing: bool,
    ) -> Result<(Self, u64), String> {
        let mut next = self.whole_store()?.clone();
        if !next.has_graph_property(key) {
            return if fail_if_missing {
                Err(format!("Graph property '{key}' does not exist"))
            } else {
                Ok((self.clone(), 0))
            };
        }
        next.remove_graph_property(key).map_err(|e| e.to_string())?;
        Ok((self.successor(next)?, 1))
    }

    pub fn drop_relationships(
        &self,
        kind: &RelationshipType,
    ) -> Result<(Self, DeletionResult), String> {
        let mut next = self.whole_store()?.clone();
        let deleted = next.delete_relationships(kind).map_err(|e| {
            format!(
                "Failed to delete relationships of type '{}': {e}",
                kind.name()
            )
        })?;
        Ok((self.successor(next)?, deleted))
    }

    /// Legacy dry run. Filters are only syntax checked and all nodes are counted.
    pub fn estimate_label_mutation(&self, filter: &str) -> Result<usize, String> {
        if filter.trim().is_empty() || filter.contains("INVALID") {
            return Err(format!("Invalid node filter syntax: {filter}"));
        }
        self.node_count().map_err(|e| e.to_string())
    }
}
