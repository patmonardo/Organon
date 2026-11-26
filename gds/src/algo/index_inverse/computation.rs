//! IndexInverse computation runtime.
//!
//! Builds per-relationship-type outgoing/incoming adjacency from a graph view.

use crate::projection::RelationshipType;
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;

use super::IndexInverseConfig;

#[derive(Default, Clone)]
pub struct IndexInverseComputationRuntime;

impl IndexInverseComputationRuntime {
    pub fn new() -> Self {
        Self
    }

    pub(crate) fn selected_types(
        &self,
        graph_store: &(impl GraphStoreRead + ?Sized),
        config: &IndexInverseConfig,
    ) -> Result<Option<HashSet<RelationshipType>>, String> {
        config.validate()?;
        if config.relationship_types.is_empty() {
            return Ok(None);
        }
        let mut all = false;
        let mut selected = HashSet::new();
        for name in &config.relationship_types {
            if name == "*" {
                all = true;
            } else {
                let kind = RelationshipType::of(name);
                if !graph_store.has_relationship_type(&kind) {
                    return Err(format!("Unknown relationship type '{name}'"));
                }
                selected.insert(kind);
            }
        }
        Ok((!all).then_some(selected))
    }

    pub fn build_topology(
        &self,
        graph: &dyn Graph,
    ) -> (Vec<Vec<MappedNodeId>>, Vec<Vec<MappedNodeId>>) {
        let node_count = graph.node_count();
        let fallback = graph.default_property_value();

        let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];
        let mut incoming: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];

        for src in 0..node_count {
            let Ok(source) = MappedNodeId::try_from(src) else {
                continue;
            };
            for cursor in graph.stream_relationships(source, fallback) {
                let tgt = cursor.target_id();
                outgoing[src].push(tgt);
                if let Some(incoming_row) = tgt.to_usize().and_then(|index| incoming.get_mut(index))
                {
                    incoming_row.push(source);
                }
            }
        }

        for adj in incoming.iter_mut() {
            adj.sort_unstable();
        }

        (outgoing, incoming)
    }
}
