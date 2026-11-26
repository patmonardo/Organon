//! IndexInverse storage runtime.
//!
//! Translation source: `org.neo4j.gds.indexInverse.InverseRelationships`.
//! Builds a graph store with inverse relationship indices populated.

use super::spec::{IndexInverseConfig, IndexInverseResult, IndexInverseStats};
use super::IndexInverseComputationRuntime;
use crate::types::graph_store::{GraphName, GraphStore, ShellStoreControl};

pub struct IndexInverseStorageRuntime {
    concurrency: usize,
}

impl IndexInverseStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    /// Index the selected types in a successor store.
    pub fn compute<Store>(
        &self,
        graph_store: &Store,
        config: &IndexInverseConfig,
        computation: &mut IndexInverseComputationRuntime,
    ) -> Result<IndexInverseResult<Store>, String>
    where
        Store: GraphStore + ShellStoreControl,
    {
        let selected = computation.selected_types(graph_store, config)?;
        let new_store = graph_store
            .with_inverse_indices_filtered(
                GraphName::new(&config.mutate_graph_name),
                selected.as_ref(),
            )
            .map_err(|error| error.to_string())?;

        Ok(IndexInverseResult {
            graph_name: config.mutate_graph_name.clone(),
            node_count: GraphStore::node_count(&new_store) as u64,
            relationship_count: GraphStore::relationship_count(&new_store) as u64,
            graph_store: new_store,
        })
    }

    pub(crate) fn stats(
        graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
        config: &IndexInverseConfig,
    ) -> Result<IndexInverseStats, String> {
        IndexInverseComputationRuntime::new().selected_types(graph_store, config)?;
        Ok(IndexInverseStats {
            graph_name: config.mutate_graph_name.clone(),
            node_count: graph_store.node_count() as u64,
            relationship_count: graph_store.relationship_count() as u64,
        })
    }

    pub fn concurrency(&self) -> usize {
        self.concurrency
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::GraphStoreConfig;
    use crate::types::graph::degrees::Degrees;
    use crate::types::graph::SimpleIdMap;
    use crate::types::graph::{MappedNodeId, RelationshipTopology};
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore,
    };
    use crate::types::schema::{
        Direction, GraphSchema, MutableGraphSchema, NodeLabel, RelationshipType,
    };
    use std::collections::HashMap;

    fn build_store() -> DefaultGraphStore {
        let cfg = GraphStoreConfig::default();
        let graph_name = GraphName::new("g");
        let db_info = DatabaseInfo::new(
            DatabaseId::new("test-db"),
            DatabaseLocation::remote("localhost", 7687, None, None),
        );
        let capabilities = Capabilities::default();

        let mut schema = MutableGraphSchema::empty();
        schema.node_schema_mut().add_label(NodeLabel::all_nodes());
        let rel1 = RelationshipType::of("R1");
        let rel2 = RelationshipType::of("R2");
        schema
            .relationship_schema_mut()
            .add_relationship_type(rel1.clone(), Direction::Directed);
        schema
            .relationship_schema_mut()
            .add_relationship_type(rel2.clone(), Direction::Directed);
        let schema: GraphSchema = schema.build();

        let id_map = SimpleIdMap::from_original_ids([0, 1, 2]);

        let outgoing_r1 = vec![vec![MappedNodeId::new(1)], vec![], vec![]];
        let outgoing_r2 = vec![vec![MappedNodeId::new(2)], vec![], vec![]];
        let mut topologies = HashMap::new();
        topologies.insert(rel1, RelationshipTopology::new(outgoing_r1, None));
        topologies.insert(rel2, RelationshipTopology::new(outgoing_r2, None));

        DefaultGraphStore::new(
            cfg,
            graph_name,
            db_info,
            schema,
            capabilities,
            id_map,
            topologies,
        )
    }

    #[test]
    fn filters_selected_relationship_types() {
        let store = build_store();
        let mut computation = IndexInverseComputationRuntime::new();
        let runtime = IndexInverseStorageRuntime::new(2);

        let config = IndexInverseConfig {
            relationship_types: vec!["R1".to_string()],
            concurrency: 2,
            mutate_graph_name: "g_inv".to_string(),
        };

        let result = runtime.compute(&store, &config, &mut computation).unwrap();
        let graph = result.graph_store.graph();

        assert_eq!(result.graph_name, "g_inv");
        assert_eq!(result.relationship_count, 2);
        let other = RelationshipType::of("R2");
        assert!(GraphStore::has_relationship_type(
            &result.graph_store,
            &other
        ));
        // Only R1 is inverse indexed; node 1 has one inverse edge, node 2 has none.
        assert_eq!(graph.degree_inverse(MappedNodeId::new(1)).unwrap(), 1);
        assert_eq!(graph.degree_inverse(MappedNodeId::new(2)).unwrap(), 0);
    }
}
