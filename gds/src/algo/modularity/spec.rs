use super::ModularityStorageRuntime;
use crate::config::validation::ConfigError;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::TaskProgressTracker;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModularityConfig {
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,

    /// Node property holding each node's community id. Required.
    #[serde(rename = "communityProperty", alias = "community_property")]
    pub community_property: String,

    #[serde(default, alias = "relationship_types")]
    pub relationship_types: Vec<String>,

    #[serde(default, alias = "relationship_weight_property")]
    pub relationship_weight_property: Option<String>,
}

fn default_concurrency() -> usize {
    4
}

impl Default for ModularityConfig {
    fn default() -> Self {
        Self {
            concurrency: default_concurrency(),
            community_property: String::new(),
            relationship_types: Vec::new(),
            relationship_weight_property: None,
        }
    }
}

impl ModularityConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "concurrency must be positive".to_string(),
            });
        }
        if self.community_property.trim().is_empty() {
            return Err(ConfigError::InvalidParameter {
                parameter: "communityProperty".to_string(),
                reason: "must name a node property holding community ids".to_string(),
            });
        }
        if self
            .relationship_weight_property
            .as_deref()
            .is_some_and(|property| property.trim().is_empty())
        {
            return Err(ConfigError::InvalidParameter {
                parameter: "relationshipWeightProperty".to_owned(),
                reason: "property name must be non-empty".to_owned(),
            });
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for ModularityConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        ModularityConfig::validate(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CommunityModularity {
    pub community_id: u64,
    pub modularity: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModularityResult {
    pub node_count: usize,
    /// Sum of adjacency weights between labeled nodes ($2m$ for an undirected graph).
    pub total_relationship_weight: f64,
    pub total_modularity: f64,
    pub community_count: usize,
    pub community_modularities: Vec<CommunityModularity>,
    pub execution_time: Duration,
}

/// Statistics for modularity computation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModularityStats {
    pub node_count: usize,
    pub total_modularity: f64,
    pub community_count: usize,
    pub execution_time_ms: u64,
}

/// Summary of a mutate operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModularityMutationSummary {
    pub nodes_updated: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Summary of a write operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModularityWriteSummary {
    pub nodes_written: u64,
    pub property_name: String,
    pub execution_time_ms: u64,
}

/// Mutate result for modularity: summary + updated store.
#[derive(Debug, Clone)]
pub struct ModularityMutateResult {
    pub summary: ModularityMutationSummary,
    pub updated_store: Arc<crate::types::prelude::DefaultGraphStore>,
}

/// Modularity result builder (facade adapter).
pub struct ModularityResultBuilder {
    result: ModularityResult,
}

impl ModularityResultBuilder {
    pub fn new(result: ModularityResult) -> Self {
        Self { result }
    }

    pub fn stats(&self) -> ModularityStats {
        ModularityStats {
            node_count: self.result.node_count,
            total_modularity: self.result.total_modularity,
            community_count: self.result.community_count,
            execution_time_ms: self.result.execution_time.as_millis() as u64,
        }
    }

    pub fn execution_time_ms(&self) -> u64 {
        self.result.execution_time.as_millis() as u64
    }
}

define_algorithm_spec! {
    name: "modularity",
    output_type: ModularityResult,
    config_type: ModularityConfig,
    projection_hint: Dense,
    modes: [Stream, Stats],

    execute: |_self, graph_store, config, _context| {
        let parsed: ModularityConfig = serde_json::from_value(config.clone())
            .map_err(|e| AlgorithmError::Execution(format!("Config parsing failed: {e}")))?;
        let storage = ModularityStorageRuntime::for_config(graph_store, &parsed)?;
        let mut progress = TaskProgressTracker::with_concurrency(
            storage.progress_task(),
            parsed.concurrency,
        );
        storage.execute(&parsed, &mut progress, &TerminationFlag::running_true())
    }
}
