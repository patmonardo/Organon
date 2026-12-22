//! Report write counts for a selected graph. There is no external database writer here.
use super::results::WriteResult;
use crate::projection::{NodeLabel, RelationshipType};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStore;

use super::GraphFrame;
impl GraphFrame {
    pub fn count_node_label_writes(&self, node_labels: &[String]) -> Result<WriteResult, String> {
        if node_labels.is_empty() {
            return Err("node_labels must not be empty".to_string());
        }

        let graph = self.graph().map_err(|e| e.to_string())?;

        let label_filter: std::collections::HashSet<NodeLabel> = node_labels
            .iter()
            .filter_map(|s| {
                let t = s.trim();
                if t.is_empty() {
                    None
                } else {
                    Some(NodeLabel::of(t))
                }
            })
            .collect();

        if label_filter.is_empty() {
            return Err("node_labels must not contain only empty labels".to_string());
        }

        let filter_all = label_filter.contains(&NodeLabel::all_nodes())
            || label_filter.contains(&NodeLabel::of("*"));

        let mut nodes_written: u64 = 0;
        for mapped_node_id in 0..graph.node_count() {
            let mapped_node_id = MappedNodeId::try_from(mapped_node_id)
                .expect("graph node count must fit mapped node IDs");
            if !filter_all {
                let labels = graph.node_labels(mapped_node_id);
                if !labels.iter().any(|l| label_filter.contains(l)) {
                    continue;
                }
            }
            nodes_written += 1;
        }

        Ok(WriteResult::new(nodes_written, 0, 0))
    }

    pub fn count_node_property_writes(
        &self,
        node_properties: &[String],
        node_labels: &[NodeLabel],
    ) -> Result<WriteResult, String> {
        let graph_store = self.whole_store()?;
        if node_properties.is_empty() {
            return Err("node_properties must not be empty".to_string());
        }

        for k in node_properties.iter() {
            let t = k.trim();
            if t.is_empty() {
                return Err("node_properties must not contain empty property names".to_string());
            }
            if !graph_store.has_node_property(t) {
                return Err(format!("Unknown node property '{t}'"));
            }
        }

        let graph = self.graph().map_err(|e| e.to_string())?;

        let label_filter: std::collections::HashSet<NodeLabel> =
            node_labels.iter().cloned().collect();
        let filter_all = label_filter.is_empty()
            || label_filter.contains(&NodeLabel::all_nodes())
            || label_filter.contains(&NodeLabel::of("*"));

        let mut nodes_written: u64 = 0;
        for mapped_node_id in 0..graph.node_count() {
            let mapped_node_id = MappedNodeId::try_from(mapped_node_id)
                .expect("graph node count must fit mapped node IDs");
            if !filter_all {
                let labels = graph.node_labels(mapped_node_id);
                if !labels.iter().any(|l| label_filter.contains(l)) {
                    continue;
                }
            }
            nodes_written += 1;
        }

        let properties_written = nodes_written * node_properties.len() as u64;
        Ok(WriteResult::new(nodes_written, 0, properties_written))
    }

    pub fn count_relationship_property_writes(
        &self,
        relationship_properties: &[String],
    ) -> Result<WriteResult, String> {
        let graph_store = self.whole_store()?;
        if relationship_properties.is_empty() {
            return Err("relationship_properties must not be empty".to_string());
        }

        for k in relationship_properties.iter() {
            let t = k.trim();
            if t.is_empty() {
                return Err(
                    "relationship_properties must not contain empty property names".to_string(),
                );
            }

            // Relationship properties are namespaced per relationship type; accept when present
            // for at least one type.
            let mut found = false;
            for rel_type in graph_store.relationship_types() {
                if graph_store.has_relationship_property(&rel_type, t) {
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(format!("Unknown relationship property '{t}'"));
            }
        }

        let relationships_written = graph_store.relationship_count() as u64;
        let properties_written = relationships_written * relationship_properties.len() as u64;

        Ok(WriteResult::new(
            0,
            relationships_written,
            properties_written,
        ))
    }

    pub fn count_relationship_writes(
        &self,
        relationship_type: &str,
    ) -> Result<WriteResult, String> {
        let graph_store = self.whole_store()?;
        let t = relationship_type.trim();
        if t.is_empty() {
            return Err("relationship_type must not be empty".to_string());
        }

        let rel_type = RelationshipType::of(t);
        if !graph_store.has_relationship_type(&rel_type) {
            return Err(format!("Unknown relationship type '{t}'"));
        }

        let relationships_written = graph_store.relationship_count_for_type(&rel_type) as u64;
        Ok(WriteResult::new(0, relationships_written, 0))
    }
}
