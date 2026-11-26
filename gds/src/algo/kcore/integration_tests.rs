//! K-Core Decomposition integration tests

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;

    use crate::algo::kcore::KCOREAlgorithmSpec;
    use crate::algo::kcore::KCoreComputationRuntime;
    use crate::algo::kcore::KCoreConfig;
    use crate::config::GraphStoreConfig;
    use crate::procedures::GraphFacade;
    use crate::projection::eval::algorithm::AlgorithmSpec;
    use crate::projection::RelationshipType;
    use crate::types::graph::{MappedNodeId, RelationshipTopology, SimpleIdMap};
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore, GraphName,
    };
    use crate::types::schema::{Direction, MutableGraphSchema};
    use serde_json::json;

    fn node(value: u64) -> MappedNodeId {
        MappedNodeId::new(value)
    }

    #[test]
    fn kcore_algorithm_spec_parses_and_validates_config() {
        let spec = KCOREAlgorithmSpec::new("test_graph".to_string());

        let parsed = spec.parse_config(&json!({})).unwrap();
        let config: KCoreConfig = serde_json::from_value(parsed).unwrap();
        assert_eq!(config.concurrency, 4);

        let error = spec.parse_config(&json!({ "concurrency": 0 })).unwrap_err();
        assert!(error.to_string().contains("concurrency"));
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
            .add_relationship_type(rel_type.clone(), Direction::Undirected);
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
    fn kcore_triggers_rebuild_on_sparse_graph() {
        // Force remainingNodes < ceil(REBUILD_CONSTANT * nodeCount) at the start:
        // - 197 isolated nodes (degree 0 => core 0, not counted as remaining)
        // - 3-node clique (degree 2 => remaining = 3)
        // For nodeCount=200, rebuildLimit=ceil(0.02*200)=4, so rebuild runs immediately.

        let node_count = 200usize;
        let a = 197usize;
        let b = 198usize;
        let c = 199usize;

        let neighbors = move |node: usize| -> Vec<usize> {
            if node == a {
                vec![b, c]
            } else if node == b {
                vec![a, c]
            } else if node == c {
                vec![a, b]
            } else {
                Vec::new()
            }
        };

        let mut runtime = KCoreComputationRuntime::new().concurrency(4);
        let result = runtime.compute(node_count, neighbors);

        assert_eq!(runtime.rebuild_count(), 1);
        assert_eq!(result.degeneracy, 2);

        // Isolated nodes are 0-core.
        for v in 0..197 {
            assert_eq!(result.core_values[v], 0);
        }
        // Clique nodes are 2-core.
        assert_eq!(result.core_values[a], 2);
        assert_eq!(result.core_values[b], 2);
        assert_eq!(result.core_values[c], 2);
    }

    #[test]
    fn kcore_returns_a_cancellation_error() {
        use crate::task::concurrency::TerminationFlag;
        use crate::task::progress::NoopProgressTracker;

        let error = KCoreComputationRuntime::new()
            .compute_with_controls(
                2,
                |_| panic!("a cancelled run must not read adjacency"),
                &mut NoopProgressTracker,
                &TerminationFlag::stop_running(),
            )
            .unwrap_err();
        assert!(error.contains("terminated"));
    }

    #[test]
    fn kcore_triangle_is_2_core() {
        let outgoing = vec![
            vec![node(1), node(2)],
            vec![node(0), node(2)],
            vec![node(0), node(1)],
        ];
        let store = store_from_outgoing(outgoing);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.kcore().run().unwrap();

        assert_eq!(result.degeneracy, 2);
        assert_eq!(result.core_values, vec![2, 2, 2]);
    }

    #[test]
    fn kcore_path_is_1_core() {
        let outgoing = vec![
            vec![node(1)],
            vec![node(0), node(2)],
            vec![node(1), node(3)],
            vec![node(2)],
        ];
        let store = store_from_outgoing(outgoing);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.kcore().run().unwrap();

        assert_eq!(result.degeneracy, 1);
        assert_eq!(result.core_values, vec![1, 1, 1, 1]);
    }

    #[test]
    fn kcore_isolated_node_is_0_core() {
        let outgoing = vec![vec![]];
        let store = store_from_outgoing(outgoing);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.kcore().run().unwrap();

        assert_eq!(result.degeneracy, 0);
        assert_eq!(result.core_values, vec![0]);
    }

    #[test]
    fn kcore_mixed_component_shapes() {
        let outgoing = vec![
            vec![node(1)],
            vec![node(0)],
            vec![node(3), node(4)],
            vec![node(2), node(4)],
            vec![node(2), node(3)],
            vec![],
        ];
        let store = store_from_outgoing(outgoing);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.kcore().run().unwrap();

        assert_eq!(result.degeneracy, 2);
        assert_eq!(result.core_values, vec![1, 1, 2, 2, 2, 0]);
    }

    #[test]
    fn kcore_large_sparse_graph_with_dense_tail() {
        let sparse_count = 500usize;
        let clique_size = 10usize;
        let node_count = sparse_count + clique_size;
        let mut outgoing = vec![Vec::new(); node_count];

        for source in sparse_count..node_count {
            for target in sparse_count..node_count {
                if source != target {
                    outgoing[source].push(
                        MappedNodeId::try_from(target)
                            .expect("fixture target must fit the mapped ID domain"),
                    );
                }
            }
        }

        let store = store_from_outgoing(outgoing);
        let graph = GraphFacade::new(Arc::new(store));

        let result = graph.kcore().run().unwrap();

        assert_eq!(result.degeneracy, 9);
        for node in 0..sparse_count {
            assert_eq!(result.core_values[node], 0);
        }
        for node in sparse_count..node_count {
            assert_eq!(result.core_values[node], 9);
        }
    }
}
