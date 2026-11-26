//! IndexInverse specification and configuration.
//! Mirrors the Java `InverseRelationshipsConfig`/parameters.

use super::IndexInverseStorageRuntime;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::types::graph_store::DefaultGraphStore;
use serde::{Deserialize, Serialize};

/// Configuration for building inverse relationship indices.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IndexInverseConfig {
    /// Relationship types to process ("*" or empty = all types).
    #[serde(alias = "relationship_types")]
    pub relationship_types: Vec<String>,
    /// Concurrency hint (currently unused by the sequential runtime).
    pub concurrency: usize,
    /// Target graph name for the output store.
    #[serde(alias = "mutate_graph_name")]
    pub mutate_graph_name: String,
}

impl Default for IndexInverseConfig {
    fn default() -> Self {
        Self {
            relationship_types: vec!["*".to_string()],
            concurrency: 4,
            mutate_graph_name: "index_inverse".to_string(),
        }
    }
}

impl IndexInverseConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.concurrency == 0 {
            return Err("concurrency must be greater than zero".into());
        }
        if self.mutate_graph_name.trim().is_empty() {
            return Err("mutateGraphName must be provided".into());
        }
        if self
            .relationship_types
            .iter()
            .any(|name| name.trim().is_empty())
        {
            return Err("relationshipTypes contains an empty name".into());
        }
        Ok(())
    }
}

/// Result of building inverse relationship indices.
#[derive(Debug, Clone)]
pub struct IndexInverseResult<Store = DefaultGraphStore> {
    /// Name assigned to the output graph.
    pub graph_name: String,
    /// Node count of the output graph.
    pub node_count: u64,
    /// Relationship count of the output graph.
    pub relationship_count: u64,
    /// Graph store containing inverse indices.
    pub graph_store: Store,
}

/// Statistics for IndexInverse computation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexInverseStats {
    pub graph_name: String,
    pub node_count: u64,
    pub relationship_count: u64,
}

define_algorithm_spec! {
    name: "index_inverse",
    output_type: IndexInverseStats,
    config_type: IndexInverseConfig,
    projection_hint: Dense,
    modes: [Stats],

    execute: |_self, graph_store, config, _context| {
        let parsed: IndexInverseConfig = serde_json::from_value(config.clone())
            .map_err(|error| AlgorithmError::Execution(format!("Config parsing failed: {error}")))?;
        IndexInverseStorageRuntime::stats(graph_store, &parsed).map_err(AlgorithmError::Execution)
    }
}

impl INDEX_INVERSEAlgorithmSpec {
    pub fn graph_name(&self) -> &str {
        &self.graph_name
    }
}

pub type IndexInverseAlgorithmSpec = INDEX_INVERSEAlgorithmSpec;
