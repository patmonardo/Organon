//! WCC Integration Tests
//!
//! These tests validate WCC behavior via the Graph facade and the current
//! in-memory DefaultGraphStore construction APIs.

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use crate::algo::wcc::WCCAlgorithmSpec;
    use crate::algo::wcc::WccConfig;
    use crate::config::GraphStoreConfig;
    use crate::procedures::GraphFacade;
    use crate::projection::eval::algorithm::AlgorithmSpec;
    use crate::projection::RelationshipType;
    use crate::types::graph::MappedNodeId;
    use crate::types::graph::RelationshipTopology;
    use crate::types::graph::SimpleIdMap;
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore, GraphName,
    };
    use crate::types::schema::{Direction, MutableGraphSchema};
    use serde_json::json;

    fn node(value: u64) -> MappedNodeId {
        MappedNodeId::new(value)
    }

    #[test]
    fn wcc_algorithm_spec_parses_and_validates_config() {
        let spec = WCCAlgorithmSpec::new("test_graph".to_string());

        let parsed = spec
            .parse_config(&json!({
                "minBatchSize": 32,
                "threshold": 0.5,
                "seedProperty": "seed"
            }))
            .unwrap();
        let config: WccConfig = serde_json::from_value(parsed).unwrap();
        assert_eq!(config.concurrency, 4);
        assert_eq!(config.min_batch_size, 32);
        assert_eq!(config.threshold, Some(0.5));
        assert_eq!(config.seed_property.as_deref(), Some("seed"));

        let error = spec
            .parse_config(&json!({ "minBatchSize": 0 }))
            .unwrap_err();
        assert!(error.to_string().contains("min_batch_size"));
    }

    fn store_from_outgoing(outgoing: Vec<Vec<MappedNodeId>>) -> DefaultGraphStore {
        let node_count = outgoing.len();

        let mut incoming: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];
        for (source, targets) in outgoing.iter().enumerate() {
            for &target in targets {
                let target = target
                    .to_usize()
                    .expect("fixture target must fit the dense index domain");
                if target < node_count {
                    incoming[target].push(
                        MappedNodeId::try_from(source)
                            .expect("fixture source must fit the mapped ID domain"),
                    );
                }
            }
        }

        let rel_type = RelationshipType::of("REL");

        let mut schema_builder = MutableGraphSchema::empty();
        schema_builder
            .relationship_schema_mut()
            .add_relationship_type(rel_type.clone(), Direction::Directed);
        let schema = schema_builder.build();

        let mut relationship_topologies = HashMap::new();
        relationship_topologies.insert(
            rel_type,
            RelationshipTopology::new(outgoing, Some(incoming)),
        );

        let original_ids: Vec<i64> = (0..node_count)
            .map(|node| i64::try_from(node).expect("fixture node must fit the original ID domain"))
            .collect();
        let id_map = SimpleIdMap::from_original_ids(original_ids);

        DefaultGraphStore::new(
            GraphStoreConfig::default(),
            GraphName::new("g"),
            DatabaseInfo::new(
                DatabaseId::new("db"),
                DatabaseLocation::remote("localhost", 7687, None, None),
            ),
            schema,
            Capabilities::default(),
            id_map,
            relationship_topologies,
        )
    }

    #[test]
    fn wcc_chain_is_single_component() {
        // 0 - 1 - 2 - 3
        let store = store_from_outgoing(vec![vec![node(1)], vec![node(2)], vec![node(3)], vec![]]);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.wcc().run().unwrap();
        assert_eq!(result.component_count, 1);
        assert_eq!(result.components.len(), 4);
        assert_eq!(result.components, vec![0, 0, 0, 0]);
        assert_eq!(result.components[0], result.components[1]);
        assert_eq!(result.components[1], result.components[2]);
        assert_eq!(result.components[2], result.components[3]);
    }

    #[test]
    fn wcc_two_components() {
        // 0 - 1 and 2 - 3
        let store = store_from_outgoing(vec![vec![node(1)], vec![], vec![node(3)], vec![]]);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.wcc().run().unwrap();
        assert_eq!(result.component_count, 2);
        assert_eq!(result.components.len(), 4);
        assert_eq!(result.components, vec![0, 0, 2, 2]);
        assert_eq!(result.components[0], result.components[1]);
        assert_eq!(result.components[2], result.components[3]);
        assert_ne!(result.components[0], result.components[2]);
    }

    #[test]
    fn wcc_isolated_nodes_each_form_component() {
        let store = store_from_outgoing(vec![vec![], vec![], vec![]]);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.wcc().run().unwrap();
        assert_eq!(result.component_count, 3);
        assert_eq!(result.components.len(), 3);
        assert_eq!(result.components, vec![0, 1, 2]);
        assert_ne!(result.components[0], result.components[1]);
        assert_ne!(result.components[1], result.components[2]);
    }

    #[test]
    fn wcc_empty_graph_has_no_components() {
        let store = store_from_outgoing(vec![]);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.wcc().run().unwrap();
        assert_eq!(result.component_count, 0);
        assert!(result.components.is_empty());
    }

    #[test]
    fn wcc_seed_property_initializes_components() {
        let mut store = store_from_outgoing(vec![vec![], vec![], vec![]]);
        store
            .add_node_property_i64("seed".to_string(), vec![7, 7, 9])
            .unwrap();
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.wcc().seed_property("seed").run().unwrap();
        assert_eq!(result.component_count, 2);
        assert_eq!(result.components, vec![7, 7, 9]);
        assert_eq!(result.components[0], result.components[1]);
        assert_ne!(result.components[0], result.components[2]);
    }

    #[test]
    fn wcc_resolves_seed_labels_after_parallel_unions() {
        let mut store = store_from_outgoing(vec![
            vec![node(1), node(2)],
            vec![node(0)],
            vec![node(3)],
            vec![],
            vec![],
            vec![],
        ]);
        store
            .add_node_property_i64("seed".into(), vec![9, 9, -1, 7, -1, -1])
            .unwrap();
        let graph = GraphFacade::new(Arc::new(store));

        for concurrency in [1, 4] {
            let result = graph
                .wcc()
                .seed_property("seed")
                .concurrency(concurrency)
                .run()
                .unwrap();
            assert_eq!(result.components, [7, 7, 7, 7, 10, 11]);
            assert_eq!(result.component_count, 3);
        }
    }

    #[test]
    fn wcc_stats_include_node_count() {
        let store = store_from_outgoing(vec![vec![node(1)], vec![], vec![node(3)], vec![]]);
        let graph = GraphFacade::new(Arc::new(store));

        let stats = graph.wcc().stats().unwrap();
        assert_eq!(stats.node_count, 4);
        assert_eq!(stats.component_count, 2);
    }
}
