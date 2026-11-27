use super::LinkPredictionTrainConfig;
use crate::projection::eval::pipeline::link_pipeline::LinkPredictionSplitConfig;
use crate::projection::{NodeLabel, Orientation, RelationshipType};
use crate::types::graph::{Graph, MappedNodeId};
use crate::types::graph_store::{DefaultGraphStore, GraphStore};
use rand::rngs::StdRng;
use rand::seq::{IteratorRandom, SliceRandom};
use rand::{Rng, SeedableRng};
use std::collections::{BTreeSet, HashSet};

pub struct LinkPredictionRelationshipSampler;

pub(crate) type LinkPair = (MappedNodeId, MappedNodeId);

/// Preserve source/target label roles while visiting each unordered pair once.
pub(crate) struct LinkEndpoints {
    sources: Vec<MappedNodeId>,
    targets: Vec<MappedNodeId>,
}

impl LinkEndpoints {
    pub(crate) fn new(
        store: &DefaultGraphStore,
        source: &str,
        target: &str,
    ) -> Result<Self, String> {
        let graph = store.get_graph();
        let resolve = |name: &str| {
            let label = NodeLabel::of(name);
            if name != "*" && !store.has_node_label(&label) {
                return Err(format!("Unknown Link Prediction node label {name}"));
            }
            Ok((0..graph.node_count())
                .map(|i| MappedNodeId::try_from(i).expect("mapped node index"))
                .filter(|id| name == "*" || graph.has_label(*id, &label))
                .collect())
        };
        Ok(Self {
            sources: resolve(source)?,
            targets: resolve(target)?,
        })
    }

    fn orient(&self, (a, b): LinkPair) -> Option<LinkPair> {
        let eligible = |src, dst| {
            self.sources.binary_search(&src).is_ok() && self.targets.binary_search(&dst).is_ok()
        };
        if a == b {
            return None;
        }
        let (first, second) = if a < b { (a, b) } else { (b, a) };
        if eligible(first, second) {
            Some((first, second))
        } else if eligible(second, first) {
            Some((second, first))
        } else {
            None
        }
    }

    pub(crate) fn pairs(&self) -> impl Iterator<Item = LinkPair> + '_ {
        self.sources.iter().copied().flat_map(move |src| {
            self.targets.iter().copied().filter_map(move |dst| {
                (self.orient((src, dst)) == Some((src, dst))).then_some((src, dst))
            })
        })
    }
}

pub(crate) fn known_pairs(graph: &dyn Graph, endpoints: &LinkEndpoints) -> BTreeSet<LinkPair> {
    let mut known = BTreeSet::new();
    for i in 0..graph.node_count() {
        let source = MappedNodeId::try_from(i).expect("mapped node index");
        for edge in graph.stream_relationships(source, graph.default_property_value()) {
            if let Some(pair) = endpoints.orient((source, edge.target_id())) {
                known.insert(pair);
            }
        }
    }
    known
}

pub(crate) struct LinkTrainingSplit {
    pub train: Vec<(LinkPair, bool)>,
    pub test: Vec<(LinkPair, bool)>,
    pub feature_input: Vec<LinkPair>,
}

impl LinkPredictionRelationshipSampler {
    pub(crate) fn split_and_sample_relationships(
        store: &DefaultGraphStore,
        config: &LinkPredictionTrainConfig,
        split: &LinkPredictionSplitConfig,
    ) -> Result<LinkTrainingSplit, String> {
        split.validate().map_err(|error| error.to_string())?;
        let target_type = RelationshipType::of(config.target_relationship_type());
        if store
            .schema()
            .relationship_schema()
            .directions()
            .get(&target_type)
            != Some(&crate::types::schema::Direction::Undirected)
        {
            return Err(format!(
                "Target Link type {target_type} must be materialized as UNDIRECTED"
            ));
        }
        let endpoints = LinkEndpoints::new(
            store,
            config.source_node_label(),
            config.target_node_label(),
        )?;
        let type_view = |name: &str| {
            store
                .get_graph_with_types_and_orientation(
                    &HashSet::from([RelationshipType::of(name)]),
                    Orientation::Natural,
                )
                .map_err(|error| error.to_string())
        };
        let known = known_pairs(
            type_view(config.target_relationship_type())?.as_ref(),
            &endpoints,
        );
        let mut rng = config
            .random_seed()
            .map_or_else(StdRng::from_entropy, StdRng::seed_from_u64);
        let mut positive: Vec<_> = known.iter().copied().collect();
        positive.shuffle(&mut rng);
        let test_count = (positive.len() as f64 * split.test_fraction()) as usize;
        let train_count = ((positive.len() - test_count) as f64 * split.train_fraction()) as usize;
        if test_count == 0 || train_count == 0 || test_count + train_count >= positive.len() {
            return Err(
                "Link Prediction requires nonempty train, test, and feature-input Link sets".into(),
            );
        }
        let feature_input = positive.split_off(test_count + train_count);
        let train_positive = positive.split_off(test_count);
        let test_positive = positive;

        let (mut negative, test_negatives) = if let Some(name) = split.negative_relationship_type()
        {
            let explicit = known_pairs(type_view(name)?.as_ref(), &endpoints);
            if explicit.iter().any(|pair| known.contains(pair)) {
                return Err(format!(
                    "Negative Link type {name} overlaps the target Link type"
                ));
            }
            let test_fraction = test_count as f64 / (test_count + train_count) as f64;
            let test_negatives = (explicit.len() as f64 * test_fraction) as usize;
            (explicit.into_iter().collect::<Vec<_>>(), test_negatives)
        } else {
            let test_negatives = (test_count as f64 * split.negative_sampling_ratio()) as usize;
            let train_negatives = (train_count as f64 * split.negative_sampling_ratio()) as usize;
            let total = test_negatives
                .checked_add(train_negatives)
                .ok_or("Negative sample count overflow")?;
            let candidate_capacity = endpoints
                .sources
                .len()
                .saturating_mul(endpoints.targets.len());
            if test_negatives == 0 || train_negatives == 0 || total > candidate_capacity {
                return Err(
                    "Link Prediction requires available negative examples in both splits".into(),
                );
            }
            let mut sampled = HashSet::new();
            let mut samples = Vec::new();
            for _ in 0..total.saturating_mul(20) {
                if samples.len() == total {
                    break;
                }
                let source = endpoints.sources[rng.gen_range(0..endpoints.sources.len())];
                let target = endpoints.targets[rng.gen_range(0..endpoints.targets.len())];
                let pair = (source, target);
                if endpoints.orient(pair) == Some(pair)
                    && !known.contains(&pair)
                    && sampled.insert(pair)
                {
                    samples.push(pair);
                }
            }
            if samples.len() < total {
                let extra = endpoints
                    .pairs()
                    .filter(|pair| !known.contains(pair) && !sampled.contains(pair))
                    .choose_multiple(&mut rng, total - samples.len());
                samples.extend(extra);
            }
            if samples.len() != total {
                return Err(format!(
                    "Requested {total} distinct negative examples, found {}",
                    samples.len()
                ));
            }
            (samples, test_negatives)
        };
        if test_negatives == 0 || test_negatives == negative.len() {
            return Err("Link Prediction requires negative examples in both splits".into());
        }
        negative.shuffle(&mut rng);
        let train_negative = negative.split_off(test_negatives);
        let labeled = |positives: Vec<LinkPair>, negatives: Vec<LinkPair>| {
            positives
                .into_iter()
                .map(|pair| (pair, true))
                .chain(negatives.into_iter().map(|pair| (pair, false)))
                .collect()
        };
        Ok(LinkTrainingSplit {
            train: labeled(train_positive, train_negative),
            test: labeled(test_positive, negative),
            feature_input,
        })
    }
}
