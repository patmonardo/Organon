// Phase 3.2: LinkFeatureExtractor - Core feature extraction orchestrator

use super::{LinkFeatureAppender, LinkFeatureStep};
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use rayon::prelude::*;

/// Core feature extraction orchestrator for link prediction.
///
/// Responsible for extracting features on a specific graph.
/// **Instances should not be reused between different graphs.**
///
/// # Architecture
///
/// ```text
/// LinkFeatureExtractor
///   ├─ linkFeatureAppenders: Vec<Box<dyn LinkFeatureAppender>>
///   ├─ featureDimension: usize (sum of all appender dimensions)
///   └─ isSymmetric: bool (all appenders symmetric?)
///
/// Static API:
///   - of(graph, steps) → creates extractor for graph
///   - extractFeatures(graph, steps, concurrency, ...) → parallel extraction
///
/// Instance API:
///   - extractFeatures(source, target) → extract for single pair
///   - featureDimension() → total dimension
///   - isSymmetric() → symmetry flag
/// ```
///
/// # Parallel Extraction
///
/// The static `extractFeatures()` method uses:
/// - **DegreePartition**: Partitions relationships by degree
/// - **RunWithConcurrency**: Parallel execution of BatchLinkFeatureExtractor tasks
/// - **ProgressTracker**: Progress reporting
/// - **TerminationFlag**: Graceful cancellation
///
/// Returns **Features** object (wraps HugeObjectArray<double[]>).
///
/// # Example
///
/// ```text
/// // Create extractor for graph
/// let steps = vec![
///     Box::new(HadamardFeatureStep::new(vec!["embedding".to_string()])),
///     Box::new(CosineFeatureStep::new(vec!["features".to_string()])),
/// ];
/// let extractor = LinkFeatureExtractor::of(&graph, steps);
///
/// // Extract single pair
/// let features = extractor.extract_features(source_id, target_id);
///
/// // Or parallel extraction for all relationships
/// let all_features = LinkFeatureExtractor::extract_features(
///     &graph, steps, concurrency, progress, termination
/// );
/// ```
pub struct LinkFeatureExtractor {
    /// Link feature appenders (one per LinkFeatureStep)
    link_feature_appenders: Vec<Box<dyn LinkFeatureAppender>>,

    /// Total feature dimension (sum of all appender dimensions)
    feature_dimension: usize,

    /// True if all appenders are symmetric
    is_symmetric: bool,
}

impl LinkFeatureExtractor {
    /// Creates a LinkFeatureExtractor from LinkFeatureSteps and a graph.
    ///
    /// # Arguments
    ///
    /// * `graph` - Graph to extract features from
    /// * `link_feature_steps` - List of feature extraction steps
    ///
    /// # Returns
    ///
    /// LinkFeatureExtractor ready to extract features.
    pub fn of(graph: &dyn Graph, link_feature_steps: Vec<Box<dyn LinkFeatureStep>>) -> Self {
        // Create appenders from steps
        let link_feature_appenders: Vec<Box<dyn LinkFeatureAppender>> = link_feature_steps
            .into_iter()
            .map(|step| step.link_feature_appender(graph))
            .collect();

        // Calculate total dimension
        let feature_dimension = link_feature_appenders
            .iter()
            .map(|appender| appender.dimension())
            .sum();

        // Check if all appenders are symmetric
        let is_symmetric = link_feature_appenders
            .iter()
            .all(|appender| appender.is_symmetric());

        Self {
            link_feature_appenders,
            feature_dimension,
            is_symmetric,
        }
    }

    /// Extract features for all relationships in graph (parallel).
    ///
    /// Collects all relationships from the graph and processes them in parallel using Rayon.
    ///
    /// # Arguments
    ///
    /// * `graph` - Graph to extract from
    /// * `link_feature_steps` - Feature extraction steps
    /// * `concurrency` - Concurrency level (currently unused, Rayon manages threading)
    /// * `termination_flag` - Cancellation signal
    ///
    /// # Returns
    ///
    /// Vector of feature vectors, one per relationship.
    pub fn extract_features(
        graph: &dyn Graph,
        link_feature_steps: Vec<Box<dyn LinkFeatureStep>>,
        _concurrency: Concurrency,
        termination_flag: &TerminationFlag,
    ) -> Vec<Vec<f64>> {
        // Create extractor instance
        let extractor = Self::of(graph, link_feature_steps);

        // Collect all relationships as (source, target) pairs
        let mut relationships = Vec::new();
        for source_index in 0..graph.node_count() {
            let source = MappedNodeId::try_from(source_index)
                .expect("graph node count exceeds the mapped node ID domain");
            let relationships_iter =
                graph.stream_relationships(source, graph.default_property_value());
            for cursor in relationships_iter {
                let target = cursor.target_id();
                relationships.push((source, target));
            }
        }

        // Process relationships in parallel
        let features: Vec<Vec<f64>> = relationships
            .into_par_iter()
            .map(|(source, target)| {
                // Check termination flag periodically
                if !termination_flag.running() {
                    return vec![0.0; extractor.feature_dimension];
                }
                extractor.extract_features_for_pair(source, target)
            })
            .collect();

        features
    }

    /// Returns the total feature dimension.
    pub fn feature_dimension(&self) -> usize {
        self.feature_dimension
    }

    /// Extract features for a single (source, target) pair.
    ///
    /// Allocates a feature array and calls each appender sequentially to fill it.
    ///
    /// # Arguments
    ///
    /// * `source` - Source node ID
    /// * `target` - Target node ID
    ///
    /// # Returns
    ///
    /// Feature array of length `feature_dimension`.
    pub fn extract_features_for_pair(
        &self,
        source: MappedNodeId,
        target: MappedNodeId,
    ) -> Vec<f64> {
        let mut features_for_link = vec![0.0; self.feature_dimension];
        let mut feature_offset = 0;

        for appender in &self.link_feature_appenders {
            appender.append_features(source, target, &mut features_for_link, feature_offset);
            feature_offset += appender.dimension();
        }

        features_for_link
    }

    /// Returns true if all appenders are symmetric.
    ///
    /// If symmetric, `extract(a, b) == extract(b, a)`, allowing optimizations like
    /// caching of (a, b) for use with (b, a) in undirected graphs.
    pub fn is_symmetric(&self) -> bool {
        self.is_symmetric
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::backends::vec::VecDoubleArray;
    use crate::projection::eval::pipeline::link_pipeline::link_functions::{
        CosineFeatureStep, HadamardFeatureStep,
    };
    use crate::projection::RelationshipType;
    use crate::types::graph_store::{DefaultGraphStore, GraphStore};
    use crate::types::properties::node::DefaultDoubleArrayNodePropertyValues;
    use crate::types::random::RandomGraphConfig;
    use crate::types::schema::Direction;
    use std::sync::Arc;

    fn graph_with_features() -> Arc<dyn Graph> {
        let mut store = DefaultGraphStore::random(&RandomGraphConfig {
            node_count: 3,
            relationships: vec![],
            seed: Some(42),
            ..RandomGraphConfig::default()
        })
        .unwrap()
        .with_added_relationship_type_preserve_name(
            RelationshipType::of("LINK"),
            vec![
                vec![MappedNodeId::new(1)],
                vec![MappedNodeId::new(2)],
                vec![],
            ],
            Direction::Directed,
        )
        .unwrap();

        for (name, rows) in [
            ("embedding", [[1.0, 2.0], [3.0, 4.0], [-1.0, 2.0]]),
            ("direction", [[1.0, 0.0], [0.0, 1.0], [0.0, 1.0]]),
        ] {
            let rows = rows
                .into_iter()
                .map(|row| Some(row.to_vec()))
                .collect::<Vec<_>>();
            let values = DefaultDoubleArrayNodePropertyValues::from_collection(
                VecDoubleArray::from(rows),
                store.node_count(),
            );
            store
                .add_node_property(store.node_labels(), name, Arc::new(values))
                .unwrap();
        }
        store.graph()
    }

    fn hadamard() -> Box<dyn LinkFeatureStep> {
        Box::new(HadamardFeatureStep::new(vec!["embedding".into()]))
    }

    fn combined_steps() -> Vec<Box<dyn LinkFeatureStep>> {
        vec![
            hadamard(),
            Box::new(CosineFeatureStep::new(vec!["direction".into()])),
        ]
    }

    #[test]
    fn extractor_uses_the_property_width() {
        let graph = graph_with_features();
        let extractor = LinkFeatureExtractor::of(graph.as_ref(), vec![hadamard()]);

        assert_eq!(extractor.feature_dimension(), 2);
    }

    #[test]
    fn extractor_appends_each_step_in_order() {
        let graph = graph_with_features();
        let extractor = LinkFeatureExtractor::of(graph.as_ref(), combined_steps());

        assert_eq!(extractor.feature_dimension(), 3);
        assert_eq!(
            extractor.extract_features_for_pair(MappedNodeId::new(1), MappedNodeId::new(2)),
            [-3.0, 8.0, 1.0]
        );
    }

    #[test]
    fn extractor_computes_hadamard_for_one_pair() {
        let graph = graph_with_features();
        let extractor = LinkFeatureExtractor::of(graph.as_ref(), vec![hadamard()]);

        assert_eq!(
            extractor.extract_features_for_pair(MappedNodeId::new(0), MappedNodeId::new(1)),
            [3.0, 8.0]
        );
    }

    #[test]
    fn symmetric_steps_give_the_same_features_in_both_directions() {
        let graph = graph_with_features();
        let extractor = LinkFeatureExtractor::of(graph.as_ref(), combined_steps());
        let source = MappedNodeId::new(0);
        let target = MappedNodeId::new(1);

        assert!(extractor.is_symmetric());
        assert_eq!(
            extractor.extract_features_for_pair(source, target),
            extractor.extract_features_for_pair(target, source)
        );
    }

    #[test]
    fn batch_extraction_produces_one_row_per_relationship() {
        let graph = graph_with_features();
        let features = LinkFeatureExtractor::extract_features(
            graph.as_ref(),
            combined_steps(),
            Concurrency::of(2),
            &TerminationFlag::running_true(),
        );

        assert_eq!(features, [vec![3.0, 8.0, 0.0], vec![-3.0, 8.0, 1.0]]);
    }
}
