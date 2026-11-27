use crate::collections::HugeObjectArray;
use crate::ml::core::features::{
    extract, extract_graph, feature_count, property_extractors, property_extractors_with_init,
    AnyFeatureExtractor, FeatureConsumer, HugeObjectArrayFeatureConsumer,
};
use crate::ml::core::tensor::Vector;
use crate::types::graph::Graph;
use once_cell::sync::OnceCell;
use std::sync::Arc;

/// This trait is implemented in base.rs as well, keeping this for re-export
pub use super::base::Features;

/// Dense in-memory feature storage
#[derive(Clone, Debug)]
pub struct DenseFeatures {
    data: Vec<Vec<f64>>,
}

/// The first dense feature row whose width differs from row zero.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Feature row {row} has width {actual}, expected {expected}")]
pub struct DenseFeatureWidthError {
    pub row: usize,
    pub expected: usize,
    pub actual: usize,
}

impl DenseFeatures {
    /// Build a dense feature store, panicking if the rows have different widths.
    #[track_caller]
    pub fn new(data: Vec<Vec<f64>>) -> Self {
        match Self::try_new(data) {
            Ok(features) => features,
            Err(error) => panic!("{error}"),
        }
    }

    /// Build a dense feature store, reporting the first row with a different width.
    pub fn try_new(data: Vec<Vec<f64>>) -> Result<Self, DenseFeatureWidthError> {
        if let Some(first_row) = data.first() {
            let expected = first_row.len();
            for (row, values) in data.iter().enumerate().skip(1) {
                let actual = values.len();
                if actual != expected {
                    return Err(DenseFeatureWidthError {
                        row,
                        expected,
                        actual,
                    });
                }
            }
        }
        Ok(Self { data })
    }

    #[track_caller]
    pub fn from_vectors(vectors: Vec<Vector>) -> Self {
        let data = vectors.into_iter().map(|v| v.to_vec()).collect();
        Self::new(data)
    }
}

impl Features for DenseFeatures {
    fn size(&self) -> usize {
        self.data.len()
    }

    fn get(&self, id: usize) -> &[f64] {
        &self.data[id]
    }
}

/// Features backed by a HugeObjectArray of feature vectors.
pub struct HugeArrayFeatures {
    features: HugeObjectArray<Vec<f64>>,
}

impl HugeArrayFeatures {
    fn new(features: HugeObjectArray<Vec<f64>>) -> Self {
        Self { features }
    }
}

impl Features for HugeArrayFeatures {
    fn size(&self) -> usize {
        self.features.size()
    }

    fn get(&self, id: usize) -> &[f64] {
        self.features.get(id)
    }

    fn feature_dimension(&self) -> usize {
        if self.size() > 0 {
            self.features.get(0).len()
        } else {
            0
        }
    }
}

/// Lazy feature extraction from graph properties
pub struct LazyFeatures {
    size: usize,
    feature_dimension: usize,
    producer: Arc<dyn Fn(usize) -> Vec<f64> + Send + Sync>,
    cache: Vec<OnceCell<Vec<f64>>>,
}

/// Lazy feature extraction from graph node properties.
pub struct LazyExtractedFeatures {
    graph: Arc<dyn Graph>,
    extractors: Vec<AnyFeatureExtractor>,
    feature_dimension: usize,
    cache: Vec<OnceCell<Vec<f64>>>,
}

impl LazyExtractedFeatures {
    fn new(
        graph: Arc<dyn Graph>,
        extractors: Vec<AnyFeatureExtractor>,
        feature_dimension: usize,
    ) -> Self {
        let cache = (0..graph.node_count()).map(|_| OnceCell::new()).collect();
        Self {
            graph,
            extractors,
            feature_dimension,
            cache,
        }
    }
}

impl Features for LazyExtractedFeatures {
    fn size(&self) -> usize {
        self.graph.node_count()
    }

    fn get(&self, id: usize) -> &[f64] {
        let cell = &self.cache[id];
        let feature_dimension = self.feature_dimension;
        let extractors = &self.extractors;
        cell.get_or_init(|| {
            let mut features = vec![0.0f64; feature_dimension];
            let mut consumer = VecFeatureConsumer::new(&mut features);
            extract(id as u64, id as u64, extractors, &mut consumer);
            features
        })
        .as_slice()
    }

    fn feature_dimension(&self) -> usize {
        self.feature_dimension
    }
}

/// Simple feature consumer that writes into a Vec<f64>
struct VecFeatureConsumer<'a> {
    features: &'a mut Vec<f64>,
}

impl<'a> VecFeatureConsumer<'a> {
    fn new(features: &'a mut Vec<f64>) -> Self {
        Self { features }
    }
}

impl<'a> FeatureConsumer for VecFeatureConsumer<'a> {
    fn accept_scalar(&mut self, _node_offset: u64, offset: usize, value: f64) {
        self.features[offset] = value;
    }

    fn accept_array(&mut self, _node_offset: u64, offset: usize, values: &[f64]) {
        self.features[offset..offset + values.len()].copy_from_slice(values);
    }
}

impl LazyFeatures {
    /// Create a lazily-computed feature store.
    ///
    /// This is intentionally graph-agnostic: callers provide a `producer` that
    /// maps an index to a feature vector. Values are cached on first access.
    pub fn new<F>(size: usize, feature_dimension: usize, producer: F) -> Self
    where
        F: Fn(usize) -> Vec<f64> + Send + Sync + 'static,
    {
        Self {
            size,
            feature_dimension,
            producer: Arc::new(producer),
            cache: (0..size).map(|_| OnceCell::new()).collect(),
        }
    }
}

impl Features for LazyFeatures {
    fn size(&self) -> usize {
        self.size
    }

    fn get(&self, id: usize) -> &[f64] {
        let cell = &self.cache[id];
        let feature_dimension = self.feature_dimension;
        cell.get_or_init(|| {
            let v = (self.producer)(id);
            if v.len() != feature_dimension {
                panic!(
                    "LazyFeatures producer returned dimension {}, expected {} (id={})",
                    v.len(),
                    feature_dimension,
                    id
                );
            }
            v
        })
        .as_slice()
    }

    fn feature_dimension(&self) -> usize {
        self.feature_dimension
    }
}

pub struct FeaturesFactory;

impl FeaturesFactory {
    /// Wrap a HugeObjectArray of feature vectors
    pub fn wrap_huge_array(features: HugeObjectArray<Vec<f64>>) -> Box<dyn Features> {
        Box::new(HugeArrayFeatures::new(features))
    }

    /// Wrap a single feature vector
    pub fn wrap_single(features: Vec<f64>) -> Box<dyn Features> {
        Box::new(DenseFeatures::new(vec![features]))
    }

    /// Wrap a list of feature vectors
    #[track_caller]
    pub fn wrap_list(features: Vec<Vec<f64>>) -> Box<dyn Features> {
        Box::new(DenseFeatures::new(features))
    }

    /// Construct a lazily-computed feature store with caching.
    pub fn wrap_lazy<F>(size: usize, feature_dimension: usize, producer: F) -> Box<dyn Features>
    where
        F: Fn(usize) -> Vec<f64> + Send + Sync + 'static,
    {
        Box::new(LazyFeatures::new(size, feature_dimension, producer))
    }

    /// Extract lazy features from graph properties.
    pub fn extract_lazy_features(
        graph: Arc<dyn Graph>,
        feature_properties: &[String],
    ) -> Box<dyn Features> {
        let extractors = property_extractors(&*graph, feature_properties);
        let feature_dimension = feature_count(&extractors);
        Box::new(LazyExtractedFeatures::new(
            graph,
            extractors,
            feature_dimension,
        ))
    }

    /// Extract lazy features from graph properties for an explicit node list.
    pub fn extract_lazy_features_for_node_ids(
        graph: Arc<dyn Graph>,
        feature_properties: &[String],
        node_ids: Vec<u64>,
    ) -> Box<dyn Features> {
        if node_ids.is_empty() {
            return Box::new(DenseFeatures::new(Vec::new()));
        }

        let init_node_id = node_ids[0];
        let extractors = property_extractors_with_init(&*graph, feature_properties, init_node_id);
        let feature_dimension = feature_count(&extractors);
        Self::wrap_lazy(node_ids.len(), feature_dimension, move |row_id| {
            let node_id = node_ids[row_id];
            let mut features = vec![0.0f64; feature_dimension];
            let mut consumer = VecFeatureConsumer::new(&mut features);
            extract(node_id, row_id as u64, &extractors, &mut consumer);
            features
        })
    }

    /// Extract eager features from graph properties.
    pub fn extract_eager_features(
        graph: Arc<dyn Graph>,
        feature_properties: &[String],
    ) -> Box<dyn Features> {
        let extractors = property_extractors(&*graph, feature_properties);
        let features_array = HugeObjectArray::new(graph.node_count());
        let features_array = extract_graph(&*graph, &extractors, features_array);
        Box::new(HugeArrayFeatures::new(features_array))
    }

    /// Extract eager features from graph properties for an explicit node list.
    pub fn extract_eager_features_for_node_ids(
        graph: Arc<dyn Graph>,
        feature_properties: &[String],
        node_ids: Vec<u64>,
    ) -> Box<dyn Features> {
        if node_ids.is_empty() {
            return Box::new(DenseFeatures::new(Vec::new()));
        }

        let init_node_id = node_ids[0];
        let extractors = property_extractors_with_init(&*graph, feature_properties, init_node_id);
        let feature_dim = feature_count(&extractors);
        let features_array = HugeObjectArray::new(node_ids.len());
        let mut consumer = HugeObjectArrayFeatureConsumer::new(features_array);
        consumer
            .features_mut()
            .set_all(|_| vec![0.0f64; feature_dim]);

        for (row_id, node_id) in node_ids.into_iter().enumerate() {
            extract(node_id, row_id as u64, &extractors, &mut consumer);
        }

        Box::new(HugeArrayFeatures::new(consumer.into_inner()))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DenseFeatureWidthError, DenseFeatures, Features, FeaturesFactory, LazyFeatures, Vector,
    };
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    #[test]
    fn dense_features_reports_the_first_row_with_a_different_width() {
        for actual in [1, 3] {
            let error = DenseFeatures::try_new(vec![vec![0.0; 2], vec![0.0; 2], vec![0.0; actual]])
                .unwrap_err();
            assert_eq!(
                error,
                DenseFeatureWidthError {
                    row: 2,
                    expected: 2,
                    actual
                }
            );
        }
    }

    #[test]
    fn dense_features_accepts_empty_and_zero_width_stores() {
        let empty = DenseFeatures::try_new(Vec::new()).unwrap();
        assert_eq!(empty.size(), 0);
        assert_eq!(empty.feature_dimension(), 0);

        let zero_width = DenseFeatures::try_new(vec![vec![], vec![]]).unwrap();
        assert_eq!(zero_width.size(), 2);
        assert_eq!(zero_width.feature_dimension(), 0);
        assert!(zero_width.get(1).is_empty());
    }

    #[test]
    #[should_panic(expected = "Feature row 1 has width 2, expected 1")]
    fn dense_features_from_vectors_rejects_ragged_rows() {
        DenseFeatures::from_vectors(vec![Vector::with_size(1), Vector::with_size(2)]);
    }

    #[test]
    #[should_panic(expected = "Feature row 1 has width 1, expected 0")]
    fn features_factory_wrap_list_rejects_ragged_rows() {
        FeaturesFactory::wrap_list(vec![vec![], vec![1.0]]);
    }

    #[test]
    fn lazy_features_caches_per_id() {
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_clone = Arc::clone(&calls);

        let features = LazyFeatures::new(3, 2, move |id| {
            calls_clone.fetch_add(1, Ordering::SeqCst);
            vec![id as f64, (id as f64) + 1.0]
        });

        assert_eq!(features.size(), 3);

        let a1 = features.get(1);
        let a2 = features.get(1);
        assert_eq!(a1, &[1.0, 2.0]);
        assert_eq!(a2, &[1.0, 2.0]);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        let _ = features.get(2);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    #[should_panic(expected = "expected 3")]
    fn lazy_features_validates_dimension() {
        let features = LazyFeatures::new(1, 3, |_id| vec![1.0, 2.0]);
        let _ = features.get(0);
    }

    #[test]
    #[should_panic(expected = "returned dimension 1, expected 0")]
    fn lazy_features_rejects_nonempty_rows_at_zero_width() {
        FeaturesFactory::wrap_lazy(1, 0, |_| vec![1.0]).get(0);
    }
}
