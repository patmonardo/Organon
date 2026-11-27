// Feature and label extraction for link prediction.

use super::{link_prediction_relationship_sampler::LinkPair, FeaturesAndLabels};
use crate::projection::eval::pipeline::link_pipeline::{LinkFeatureExtractor, LinkFeatureStep};
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::types::graph::{Graph, MappedNodeId};

/// Label value for POSITIVE relationships (relationship exists).
pub const POSITIVE: i32 = 1;

/// Label value for NEGATIVE relationships (relationship does not exist).
pub const NEGATIVE: i32 = 0;

/// Extract features and labels for link prediction training.
///
/// # Arguments
/// * `graph` - The graph containing relationships to extract from
/// * `feature_steps` - List of link feature steps to apply
/// * `concurrency` - Number of parallel workers
/// * `termination_flag` - Allows early termination
///
/// # Returns
/// Result containing `FeaturesAndLabels` or error.
pub fn extract_features_and_labels(
    graph: &dyn Graph,
    feature_steps: Vec<Box<dyn LinkFeatureStep>>,
    _concurrency: Concurrency,
    termination_flag: &TerminationFlag,
) -> Result<FeaturesAndLabels, String> {
    if !graph.has_relationship_property() {
        return Err("Link training examples require a 0/1 relationship label property".into());
    }
    let extractor = LinkFeatureExtractor::of(graph, feature_steps);
    let pairs = (0..graph.node_count()).flat_map(|index| {
        let source = MappedNodeId::try_from(index).expect("mapped node index");
        graph
            .stream_relationships_weighted(source, f64::NAN)
            .map(move |edge| {
                let label = match edge.weight() {
                    0.0 => NEGATIVE,
                    1.0 => POSITIVE,
                    other => return Err(format!("Expected a 0/1 Link label, got {other}")),
                };
                Ok(((source, edge.target_id()), label))
            })
    });
    extract_labeled_pairs(&extractor, pairs, termination_flag)
}

pub(crate) fn extract_labeled_pairs(
    extractor: &LinkFeatureExtractor,
    pairs: impl Iterator<Item = Result<(LinkPair, i32), String>>,
    termination_flag: &TerminationFlag,
) -> Result<FeaturesAndLabels, String> {
    let mut features = Vec::with_capacity(pairs.size_hint().0);
    let mut labels = Vec::with_capacity(features.capacity());
    for pair in pairs {
        if !termination_flag.running() {
            return Err("Link feature extraction terminated".into());
        }
        let ((source, target), label) = pair?;
        let row = extractor.extract_features_for_pair(source, target);
        if row.iter().any(|value| !value.is_finite()) {
            return Err("Link features must be finite".into());
        }
        features.push(row);
        labels.push(label);
    }
    Ok(FeaturesAndLabels::new(features, labels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_constants() {
        assert_eq!(POSITIVE, 1);
        assert_eq!(NEGATIVE, 0);
    }

    #[test]
    fn test_features_and_labels_creation() {
        let labels = vec![POSITIVE, NEGATIVE, POSITIVE, NEGATIVE];
        let fal = FeaturesAndLabels::new(vec![vec![0.0]; 4], labels.clone());

        assert_eq!(fal.size(), 4);
        assert_eq!(fal.labels(), &labels);
    }
}
