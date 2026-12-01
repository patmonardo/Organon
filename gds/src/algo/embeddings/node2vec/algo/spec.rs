//! Node2Vec Algorithm Specification
//!
//! Node2Vec is a **node embedding** algorithm that:
//! 1) generates a corpus of node sequences via **biased random walks**, and
//! 2) trains a **skip-gram** model with **negative sampling** (Word2Vec-style)
//!    to produce a dense vector per node.
//!
//! The key idea is that the walk bias can interpolate between:
//! - **BFS-like** walks (stay near the start node → community similarity)
//! - **DFS-like** walks (explore outward → structural similarity)
//!
//! In classic Node2Vec notation:
//! - `returnFactor` is $p$ (return/backtracking control)
//! - `inOutFactor` is $q$ (in-out / BFS-vs-DFS control)

use crate::config::validation::ConfigError;
use crate::core::LogLevel;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::projection::RelationshipType;
use serde::{Deserialize, Serialize};

use super::Node2VecComputationRuntime;
use super::Node2VecStorageRuntime;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node2VecConfig {
    /// Relationship types to use; empty means all.
    #[serde(default, alias = "relationship_types")]
    pub relationship_types: Vec<String>,

    /// How many random walks to start from each `sourceNodes` entry.
    ///
    /// More walks → better coverage / stability, but more work.
    #[serde(
        default = "Node2VecConfig::default_walks_per_node",
        alias = "walks_per_node"
    )]
    pub walks_per_node: usize,

    /// Length of each walk (number of visited nodes).
    ///
    /// Longer walks capture more distant relationships, but increase training cost.
    #[serde(default = "Node2VecConfig::default_walk_length", alias = "walk_length")]
    pub walk_length: usize,

    /// Return factor ($p$ in the Node2Vec paper).
    ///
    /// Controls how much the walk **backtracks** to the previous node.
    /// - Larger $p$ → *discourage* immediate return (less backtracking)
    /// - Smaller $p$ → *encourage* immediate return (more backtracking)
    #[serde(
        default = "Node2VecConfig::default_return_factor",
        alias = "return_factor"
    )]
    pub return_factor: f64,

    /// In-out factor ($q$ in the Node2Vec paper).
    ///
    /// Controls BFS-vs-DFS character of the walk:
    /// - $q > 1$ tends to stay close (BFS-ish)
    /// - $q < 1$ tends to explore outward (DFS-ish)
    #[serde(
        default = "Node2VecConfig::default_in_out_factor",
        alias = "in_out_factor"
    )]
    pub in_out_factor: f64,

    /// Subsampling factor for frequent nodes in the walk corpus.
    ///
    /// This is analogous to Word2Vec subsampling: it can down-weight extremely frequent
    /// nodes so they don't dominate training.
    #[serde(
        default = "Node2VecConfig::default_positive_sampling_factor",
        alias = "positive_sampling_factor"
    )]
    pub positive_sampling_factor: f64,

    /// Exponent applied to the node-frequency distribution for negative sampling.
    ///
    /// Word2Vec commonly uses 0.75.
    #[serde(
        default = "Node2VecConfig::default_negative_sampling_exponent",
        alias = "negative_sampling_exponent"
    )]
    pub negative_sampling_exponent: f64,

    /// Initial SGD learning rate.
    #[serde(
        default = "Node2VecConfig::default_initial_learning_rate",
        alias = "initial_learning_rate"
    )]
    pub initial_learning_rate: f64,

    /// Minimum SGD learning rate (floor for decay schedule).
    #[serde(
        default = "Node2VecConfig::default_min_learning_rate",
        alias = "min_learning_rate"
    )]
    pub min_learning_rate: f64,

    /// Number of training iterations over the walk corpus.
    #[serde(default = "Node2VecConfig::default_iterations")]
    pub iterations: usize,

    /// Skip-gram context window size.
    ///
    /// For each position in the walk, predicts nearby nodes within this window.
    #[serde(default = "Node2VecConfig::default_window_size", alias = "window_size")]
    pub window_size: usize,

    /// Number of negative samples per positive (center, context) pair.
    #[serde(
        default = "Node2VecConfig::default_negative_sampling_rate",
        alias = "negative_sampling_rate"
    )]
    pub negative_sampling_rate: usize,

    /// Size of the embedding vector per node.
    #[serde(
        default = "Node2VecConfig::default_embedding_dimension",
        alias = "embedding_dimension"
    )]
    pub embedding_dimension: usize,

    /// Embedding initialization strategy.
    #[serde(
        default = "Node2VecConfig::default_embedding_initializer",
        alias = "embedding_initializer"
    )]
    pub embedding_initializer: EmbeddingInitializerConfig,

    /// Optional subset of nodes to start walks from.
    ///
    /// When empty/not provided, walks start from **all** nodes.
    /// When non-empty, only those nodes seed walks (useful for sampling or debugging).
    #[serde(default, alias = "source_nodes")]
    pub source_nodes: Vec<i64>,

    /// Concurrency for walk generation + training.
    #[serde(default = "Node2VecConfig::default_concurrency")]
    pub concurrency: usize,

    /// Controls how often termination is checked during walk generation.
    ///
    /// Larger values reduce overhead; smaller values make cancellation more responsive.
    #[serde(
        default = "Node2VecConfig::default_walk_buffer_size",
        alias = "walk_buffer_size"
    )]
    pub walk_buffer_size: usize,

    /// Optional random seed for determinism.
    #[serde(default, alias = "random_seed")]
    pub random_seed: Option<u64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[derive(Default)]
pub enum EmbeddingInitializerConfig {
    #[default]
    Uniform,
    Normalized,
}

impl Node2VecConfig {
    fn default_walks_per_node() -> usize {
        10
    }
    fn default_walk_length() -> usize {
        80
    }
    fn default_return_factor() -> f64 {
        1.0
    }
    fn default_in_out_factor() -> f64 {
        1.0
    }
    fn default_positive_sampling_factor() -> f64 {
        0.001
    }
    fn default_negative_sampling_exponent() -> f64 {
        0.75
    }
    fn default_initial_learning_rate() -> f64 {
        0.025
    }
    fn default_min_learning_rate() -> f64 {
        0.0001
    }
    fn default_iterations() -> usize {
        1
    }
    fn default_window_size() -> usize {
        10
    }
    fn default_negative_sampling_rate() -> usize {
        5
    }
    fn default_embedding_dimension() -> usize {
        128
    }
    fn default_embedding_initializer() -> EmbeddingInitializerConfig {
        EmbeddingInitializerConfig::Uniform
    }
    fn default_concurrency() -> usize {
        num_cpus::get().max(1)
    }
    fn default_walk_buffer_size() -> usize {
        8_192
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.walks_per_node == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "walksPerNode".to_string(),
                reason: "walksPerNode must be > 0".to_string(),
            });
        }
        if self.walk_length == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "walkLength".to_string(),
                reason: "walkLength must be > 0".to_string(),
            });
        }
        if self.embedding_dimension == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "embeddingDimension".to_string(),
                reason: "embeddingDimension must be > 0".to_string(),
            });
        }
        if self.window_size == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "windowSize".to_string(),
                reason: "windowSize must be > 0".to_string(),
            });
        }
        if self.iterations == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "iterations".to_string(),
                reason: "iterations must be > 0".to_string(),
            });
        }
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "concurrency must be > 0".to_string(),
            });
        }
        if self.walk_buffer_size == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "walkBufferSize".to_string(),
                reason: "walkBufferSize must be > 0".to_string(),
            });
        }
        if !self.return_factor.is_finite() || self.return_factor <= 0.0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "returnFactor".to_string(),
                reason: "returnFactor must be finite and > 0".to_string(),
            });
        }
        if !self.in_out_factor.is_finite() || self.in_out_factor <= 0.0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "inOutFactor".to_string(),
                reason: "inOutFactor must be finite and > 0".to_string(),
            });
        }
        if !self.positive_sampling_factor.is_finite() || self.positive_sampling_factor <= 0.0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "positiveSamplingFactor".to_string(),
                reason: "positiveSamplingFactor must be finite and > 0".to_string(),
            });
        }
        if !self.negative_sampling_exponent.is_finite() || self.negative_sampling_exponent <= 0.0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "negativeSamplingExponent".to_string(),
                reason: "negativeSamplingExponent must be finite and > 0".to_string(),
            });
        }
        if !self.initial_learning_rate.is_finite()
            || !self.min_learning_rate.is_finite()
            || self.initial_learning_rate <= 0.0
            || self.min_learning_rate <= 0.0
            || self.min_learning_rate > self.initial_learning_rate
        {
            return Err(ConfigError::InvalidParameter {
                parameter: "learningRate".to_string(),
                reason: "learning rates must be finite, positive, and minLearningRate must not exceed initialLearningRate".to_string(),
            });
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for Node2VecConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        Node2VecConfig::validate(self)
    }
}

impl Default for Node2VecConfig {
    fn default() -> Self {
        Self {
            relationship_types: Vec::new(),
            walks_per_node: Self::default_walks_per_node(),
            walk_length: Self::default_walk_length(),
            return_factor: Self::default_return_factor(),
            in_out_factor: Self::default_in_out_factor(),
            positive_sampling_factor: Self::default_positive_sampling_factor(),
            negative_sampling_exponent: Self::default_negative_sampling_exponent(),
            initial_learning_rate: Self::default_initial_learning_rate(),
            min_learning_rate: Self::default_min_learning_rate(),
            iterations: Self::default_iterations(),
            window_size: Self::default_window_size(),
            negative_sampling_rate: Self::default_negative_sampling_rate(),
            embedding_dimension: Self::default_embedding_dimension(),
            embedding_initializer: Self::default_embedding_initializer(),
            source_nodes: Vec::new(),
            concurrency: Self::default_concurrency(),
            walk_buffer_size: Self::default_walk_buffer_size(),
            random_seed: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node2VecResult {
    pub embeddings: Vec<Vec<f64>>,
    pub loss_per_iteration: Vec<f64>,
    pub embedding_dimension: usize,
    pub node_count: usize,
}

define_algorithm_spec! {
    name: "node2vec",
    output_type: Node2VecResult,
    config_type: Node2VecConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config_input, context| {
        let config: Node2VecConfig = serde_json::from_value(config_input.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Failed to parse Node2Vec config: {e}")))?;


        context.log(
            LogLevel::Info,
            &format!(
                "Running Node2Vec: nodes={}, dim={}, walksPerNode={}, walkLength={}, iters={}",
                graph_store.node_count(),
                config.embedding_dimension,
                config.walks_per_node,
                config.walk_length,
                config.iterations,
            ),
        );

        let rel_types: std::collections::HashSet<RelationshipType> =
            RelationshipType::list_of(config.relationship_types.clone()).into_iter().collect();
        let graph_view = graph_store
            .get_graph_with_types_and_orientation(&rel_types, Orientation::Natural)
            .map_err(|e| AlgorithmError::InvalidGraph(format!("Failed to obtain graph view: {e}")))?;

        let storage = Node2VecStorageRuntime::new();
        let result = Node2VecComputationRuntime::run(graph_view, &config, &storage)?;
        Ok(result)
    }
}

// Macro generates NODE2VECAlgorithmSpec; provide stable alias.
pub type Node2VecAlgorithmSpec = NODE2VECAlgorithmSpec;
