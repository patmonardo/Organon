//! FastRP Algorithm Specification
//!
//! Implements the `AlgorithmSpec` contract for the executor runtime.

use crate::collections::backends::vec::VecDoubleArray;
use crate::config::validation::ConfigError;
use crate::core::LogLevel;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::NodeLabel;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use crate::types::properties::node::{DefaultDoubleArrayNodePropertyValues, NodePropertyValues};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Arc;

use super::FastRPComputationRuntime;
use super::FastRPStorageRuntime;

// ============================================================================
// Configuration
// ============================================================================

/// FastRP configuration.
///
/// JSON field naming is Java GDS aligned (camelCase).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastRPConfig {
    /// Node feature properties to include in the embedding tail (optional).
    #[serde(default, alias = "feature_properties")]
    pub feature_properties: Vec<String>,

    /// Relationship types to use; empty or `["*"]` means all.
    #[serde(default, alias = "relationship_types")]
    pub relationship_types: Vec<String>,

    /// Iteration weights. Length controls number of propagation steps.
    #[serde(
        default = "FastRPConfig::default_iteration_weights",
        alias = "iteration_weights"
    )]
    pub iteration_weights: Vec<f32>,

    /// Total embedding dimension.
    #[serde(
        default = "FastRPConfig::default_embedding_dimension",
        alias = "embedding_dimension"
    )]
    pub embedding_dimension: usize,

    /// Dimension reserved for projected property features at the tail.
    #[serde(default, alias = "property_dimension")]
    pub property_dimension: usize,

    /// Relationship weight property to use (optional).
    #[serde(default, alias = "relationship_weight_property")]
    pub relationship_weight_property: Option<String>,

    /// Normalization exponent applied to degree during initialization.
    #[serde(default, alias = "normalization_strength")]
    pub normalization_strength: f32,

    /// Contribution of the initial random vector into the final embedding.
    #[serde(
        default = "FastRPConfig::default_node_self_influence",
        alias = "node_self_influence"
    )]
    pub node_self_influence: f32,

    /// Number of parallel workers used by node initialization and propagation.
    #[serde(default = "FastRPConfig::default_concurrency")]
    pub concurrency: usize,

    /// Minimum partition size hint retained for Java API parity.
    #[serde(
        default = "FastRPConfig::default_min_batch_size",
        alias = "min_batch_size"
    )]
    pub min_batch_size: usize,

    /// Optional random seed.
    #[serde(default, alias = "random_seed")]
    pub random_seed: Option<u64>,
}

impl FastRPConfig {
    fn default_embedding_dimension() -> usize {
        128
    }

    fn default_iteration_weights() -> Vec<f32> {
        // Keep this conservative/minimal: two propagation steps.
        vec![1.0, 1.0]
    }

    fn default_node_self_influence() -> f32 {
        1.0
    }

    fn default_concurrency() -> usize {
        num_cpus::get().max(1)
    }

    fn default_min_batch_size() -> usize {
        10_000
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.embedding_dimension == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "embeddingDimension".to_string(),
                reason: "embeddingDimension must be > 0".to_string(),
            });
        }
        if self.property_dimension > self.embedding_dimension {
            return Err(ConfigError::InvalidParameter {
                parameter: "propertyDimension".to_string(),
                reason: "propertyDimension must be <= embeddingDimension".to_string(),
            });
        }
        if self.iteration_weights.is_empty() {
            return Err(ConfigError::InvalidParameter {
                parameter: "iterationWeights".to_string(),
                reason: "iterationWeights must be non-empty".to_string(),
            });
        }
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "concurrency must be > 0".to_string(),
            });
        }
        if self.min_batch_size == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "minBatchSize".to_string(),
                reason: "minBatchSize must be > 0".to_string(),
            });
        }
        if self
            .iteration_weights
            .iter()
            .any(|weight| !weight.is_finite())
        {
            return Err(ConfigError::InvalidParameter {
                parameter: "iterationWeights".to_string(),
                reason: "iterationWeights must contain only finite values".to_string(),
            });
        }
        if !self.normalization_strength.is_finite() {
            return Err(ConfigError::InvalidParameter {
                parameter: "normalizationStrength".to_string(),
                reason: "normalizationStrength must be finite".to_string(),
            });
        }
        if !self.node_self_influence.is_finite() {
            return Err(ConfigError::InvalidParameter {
                parameter: "nodeSelfInfluence".to_string(),
                reason: "nodeSelfInfluence must be finite".to_string(),
            });
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for FastRPConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        FastRPConfig::validate(self)
    }
}

impl Default for FastRPConfig {
    fn default() -> Self {
        Self {
            feature_properties: Vec::new(),
            relationship_types: Vec::new(),
            iteration_weights: Self::default_iteration_weights(),
            embedding_dimension: Self::default_embedding_dimension(),
            property_dimension: 0,
            relationship_weight_property: None,
            normalization_strength: 0.0,
            node_self_influence: Self::default_node_self_influence(),
            concurrency: Self::default_concurrency(),
            min_batch_size: Self::default_min_batch_size(),
            random_seed: None,
        }
    }
}

// ============================================================================
// Result
// ============================================================================

/// FastRP result: per-node embeddings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastRPResult {
    pub embeddings: Vec<Vec<f64>>,
}

// ============================================================================
// Algorithm Spec
// ============================================================================

define_algorithm_spec! {
    name: "fastrp",
    output_type: FastRPResult,
    config_type: FastRPConfig,
    projection_hint: Dense,
    modes: [Stream, Stats, MutateNodeProperty],

    execute: |_self, graph_store, config_input, context| {
        // `parse_config` has already validated this configuration.
        let config: FastRPConfig = serde_json::from_value(config_input.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Failed to parse FastRP config: {e}")))?;

        context.log(
            LogLevel::Info,
            &format!(
                "Running FastRP: nodes={}, dim={}, iters={}",
                graph_store.node_count(),
                config.embedding_dimension,
                config.iteration_weights.len(),
            ),
        );

        let rel_types: HashSet<RelationshipType> =
            if config.relationship_types.is_empty() || config.relationship_types.as_slice() == ["*"] {
                graph_store.relationship_types()
            } else {
                RelationshipType::list_of(config.relationship_types.clone()).into_iter().collect()
            };
        let selectors: std::collections::HashMap<RelationshipType, String> = rel_types
            .iter()
            .filter_map(|t| config.relationship_weight_property.clone().map(|name| (t.clone(), name)))
            .collect();
        let graph_view = graph_store
            .get_graph_with_types_selectors_and_orientation(&rel_types, &selectors, Orientation::Natural)
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Failed to obtain graph view: {e}")))?;

        let storage = FastRPStorageRuntime::new();
        let feature_extractors = storage
            .feature_extractors(graph_view.as_ref(), &config.feature_properties)
            .map_err(AlgorithmError::Execution)?;
        let result = FastRPComputationRuntime::run(graph_view, &config, feature_extractors)?;

        Ok(result)
    },

    mutate_node_property: |_self, graph_store, config, result| {
        let mutate_property = config
            .get("mutateProperty")
            .and_then(|v| v.as_str())
            .ok_or_else(|| AlgorithmError::Execution("Missing mutateProperty".to_string()))?;

        let labels: HashSet<NodeLabel> = config
            .get("nodeLabels")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| NodeLabel::of(s.to_string())))
                    .collect()
            })
            .unwrap_or_else(|| graph_store.node_labels());

        let node_count = graph_store.node_count();
        if result.embeddings.len() != node_count {
            return Err(AlgorithmError::Execution(format!(
                "fastrp returned {} embeddings for {} nodes",
                result.embeddings.len(),
                node_count
            )));
        }

        let dense: Vec<Option<Vec<f64>>> = result.embeddings.clone().into_iter().map(Some).collect();
        let backend = VecDoubleArray::from(dense);
        let values = DefaultDoubleArrayNodePropertyValues::<VecDoubleArray>::from_collection(
            backend, node_count,
        );
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        graph_store
            .add_node_property(labels, mutate_property.to_string(), values)
            .map_err(|e| AlgorithmError::Execution(e.to_string()))?;

        Ok(node_count)
    }
}

// The `define_algorithm_spec!` macro generates `FASTRPAlgorithmSpec`.
// Provide a stable alias with conventional casing.
pub type FastRPAlgorithmSpec = FASTRPAlgorithmSpec;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::eval::algorithm::{AlgorithmSpec, ExecutionContext};
    use crate::types::graph_store::{DefaultGraphStore, GraphStore};
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};
    use serde_json::json;

    #[test]
    fn fastrp_uses_selected_relationship_types() {
        let graph_config = RandomGraphConfig {
            node_count: 16,
            relationships: vec![
                RandomRelationshipConfig::new("ADJACENT", 0.3),
                RandomRelationshipConfig::new("OTHER", 1.0),
            ],
            seed: Some(7),
            ..RandomGraphConfig::default()
        };
        let store = DefaultGraphStore::random(&graph_config).unwrap();
        let graph = store
            .get_graph_with_types_and_orientation(
                &HashSet::from([RelationshipType::of("ADJACENT")]),
                Orientation::Natural,
            )
            .unwrap();
        let mut input = json!({
            "embeddingDimension": 8,
            "randomSeed": 42,
            "concurrency": 1,
        });
        let config = serde_json::from_value(input.clone()).unwrap();
        let expected = FastRPComputationRuntime::run(graph, &config, vec![]).unwrap();
        let context = ExecutionContext::empty();
        let spec = FastRPAlgorithmSpec::new("fastrp".to_owned());

        let unfiltered = spec
            .execute(&store, &input, &context)
            .unwrap()
            .into_result();
        input["relationshipTypes"] = json!(["ADJACENT"]);
        let filtered = spec
            .execute(&store, &input, &context)
            .unwrap()
            .into_result();

        assert_eq!(filtered.embeddings, expected.embeddings);
        assert_ne!(filtered.embeddings, unfiltered.embeddings);
    }
}
