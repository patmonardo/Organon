use super::NegativeSampler;
use super::NEGATIVE;
use crate::projection::factory::RelationshipsBuilder;
use crate::types::graph::id_map::MappedNodeId;
use crate::types::graph::Graph;
use crate::types::graph::IdMap;
use rand::rngs::StdRng;
use rand::Rng;
use rand::SeedableRng;
use std::collections::HashSet;
use std::sync::Arc;

const MAX_RETRIES: usize = 20;

pub struct RandomNegativeSampler {
    graph: Arc<dyn Graph>,
    test_sample_count: usize,
    train_sample_count: usize,
    valid_source_nodes: Arc<dyn IdMap>,
    valid_target_nodes: Arc<dyn IdMap>,
    rng: StdRng,
}

impl RandomNegativeSampler {
    pub fn new(
        graph: Arc<dyn Graph>,
        test_sample_count: usize,
        train_sample_count: usize,
        valid_source_nodes: Arc<dyn IdMap>,
        valid_target_nodes: Arc<dyn IdMap>,
        random_seed: Option<u64>,
    ) -> Self {
        let rng = match random_seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_entropy(),
        };

        Self {
            graph,
            test_sample_count,
            train_sample_count,
            valid_source_nodes,
            valid_target_nodes,
            rng,
        }
    }

    fn random_node_id(rng: &mut StdRng, upper_bound: usize) -> Option<MappedNodeId> {
        MappedNodeId::try_from(rng.gen_range(0..upper_bound)).ok()
    }

    fn samples_per_node(
        rng: &mut StdRng,
        max_samples: usize,
        remaining_samples: f64,
        remaining_nodes: usize,
    ) -> usize {
        if remaining_nodes == 0 || max_samples == 0 {
            return 0;
        }
        let samples_on_average = remaining_samples / remaining_nodes as f64;
        let whole_samples = samples_on_average.floor() as usize;
        let extra_sample = if Self::sample(rng, samples_on_average - whole_samples as f64) {
            1
        } else {
            0
        };
        max_samples.min(whole_samples.saturating_add(extra_sample))
    }

    fn sample(rng: &mut StdRng, probability: f64) -> bool {
        let clamped = probability.clamp(0.0, 1.0);
        rng.gen_bool(clamped)
    }
}

impl NegativeSampler for RandomNegativeSampler {
    fn produce_negative_samples(
        &self,
        test_set_builder: &mut dyn RelationshipsBuilder,
        train_set_builder: &mut dyn RelationshipsBuilder,
    ) {
        let mut remaining_test_samples = self.test_sample_count;
        let mut remaining_train_samples = self.train_sample_count;
        let mut remaining_valid_source_nodes = self.valid_source_nodes.node_count();
        let mut rng = self.rng.clone();
        let mut sampled_pairs = HashSet::new();
        let undirected = self.graph.characteristics().is_undirected();
        let node_count = self.graph.node_count();
        if node_count == 0 {
            return;
        }

        for node_index in 0..node_count {
            let Ok(node_id) = MappedNodeId::try_from(node_index) else {
                return;
            };

            let Some(original_id) = self.graph.to_original_node_id(node_id) else {
                continue;
            };

            if !self.valid_source_nodes.contains_original_id(original_id) {
                continue;
            }

            let mut neighbors = HashSet::with_capacity(self.graph.degree(node_id));
            for cursor in self
                .graph
                .stream_relationships(node_id, self.graph.default_property_value())
            {
                if cursor.target_id() != node_id {
                    neighbors.insert(cursor.target_id());
                }
            }
            let max_negatives = node_count.saturating_sub(1).saturating_sub(neighbors.len());
            let negative_edge_count = Self::samples_per_node(
                &mut rng,
                max_negatives,
                remaining_test_samples as f64 + remaining_train_samples as f64,
                remaining_valid_source_nodes,
            );
            remaining_valid_source_nodes -= 1;

            for _ in 0..negative_edge_count {
                if remaining_test_samples == 0 && remaining_train_samples == 0 {
                    return;
                }

                for _ in 0..MAX_RETRIES {
                    let Some(negative_target) = Self::random_node_id(&mut rng, node_count) else {
                        break;
                    };
                    if negative_target == node_id || neighbors.contains(&negative_target) {
                        continue;
                    }

                    let Some(negative_original) = self.graph.to_original_node_id(negative_target)
                    else {
                        continue;
                    };
                    if !self
                        .valid_target_nodes
                        .contains_original_id(negative_original)
                    {
                        continue;
                    }

                    let Some(source_root) = self.graph.to_root_node_id(node_id) else {
                        break;
                    };
                    let Some(target_root) = self.graph.to_root_node_id(negative_target) else {
                        continue;
                    };
                    // Keep an undirected edge unique even when the next source can
                    // sample it in reverse. Emit it in the eligible source-to-target order.
                    let pair = if undirected && source_root > target_root {
                        (target_root, source_root)
                    } else {
                        (source_root, target_root)
                    };
                    if !sampled_pairs.insert(pair) {
                        continue;
                    }

                    let total_remaining =
                        remaining_test_samples as f64 + remaining_train_samples as f64;
                    let probability = remaining_test_samples as f64 / total_remaining;
                    let source = u64::from(source_root);
                    let target = u64::from(target_root);
                    if Self::sample(&mut rng, probability) {
                        remaining_test_samples -= 1;
                        test_set_builder.add_from_internal(source, target, NEGATIVE);
                    } else {
                        remaining_train_samples -= 1;
                        train_set_builder.add_from_internal(source, target, NEGATIVE);
                    }
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::splitting::InMemoryRelationshipsBuilder;
    use crate::projection::{Orientation, RelationshipType};
    use crate::types::graph::id_map::SimpleIdMap;
    use crate::types::graph_store::{DefaultGraphStore, GraphStore};
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    #[test]
    fn seeded_negative_pairs_are_unique_across_train_and_test() {
        for directed in [true, false] {
            let graph = DefaultGraphStore::random(&RandomGraphConfig {
                node_count: 3,
                relationships: vec![RandomRelationshipConfig::new("REL", 0.0)],
                directed,
                seed: Some(42),
                ..Default::default()
            })
            .unwrap()
            .get_graph();
            assert_eq!(graph.characteristics().is_undirected(), !directed);
            let ids: Arc<dyn IdMap> = Arc::new(SimpleIdMap::from_original_ids([0, 1, 2]));
            let sampler = RandomNegativeSampler::new(graph, 3, 3, ids.clone(), ids, Some(42));
            let sample = || {
                let mut test = InMemoryRelationshipsBuilder::new(
                    RelationshipType::of("TEST"),
                    Orientation::Natural,
                    None,
                );
                let mut train = InMemoryRelationshipsBuilder::new(
                    RelationshipType::of("TRAIN"),
                    Orientation::Natural,
                    None,
                );
                sampler.produce_negative_samples(&mut test, &mut train);
                let pairs = |builder: InMemoryRelationshipsBuilder| {
                    builder
                        .sources()
                        .iter()
                        .copied()
                        .zip(builder.targets().iter().copied())
                        .collect::<Vec<_>>()
                };
                (pairs(test), pairs(train))
            };
            let (test, train) = sample();
            assert_eq!((test.clone(), train.clone()), sample());
            assert!(!test.is_empty() && !train.is_empty());

            let mut seen = HashSet::new();
            for (source, target) in test.into_iter().chain(train) {
                assert_ne!(source, target);
                let pair = if !directed && source > target {
                    (target, source)
                } else {
                    (source, target)
                };
                assert!(seen.insert(pair), "duplicate negative pair {pair:?}");
            }
            assert_eq!(seen.len(), if directed { 6 } else { 3 });
        }
    }
}
