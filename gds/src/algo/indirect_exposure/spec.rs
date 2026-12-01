//! Indirect Exposure specification.
//! Translation source: `org.neo4j.gds.indirectExposure.IndirectExposureConfig`.

use super::IndirectExposureStorageRuntime;
use crate::config::validation::ConfigError;
use crate::define_algorithm_spec;
use crate::projection::eval::algorithm::AlgorithmError;
use serde::{Deserialize, Serialize};

/// Configuration for indirect exposure.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndirectExposureConfig {
    /// Name of the boolean/flag node property indicating sanctioned nodes
    /// (1 = sanctioned). Required.
    #[serde(alias = "sanctioned_property")]
    pub sanctioned_property: String,
    /// Optional relationship weight property name. When given, each
    /// transfer is scaled by its relationship's weight and each node's total
    /// is its weighted out-degree; when absent, unweighted degrees are used.
    #[serde(default, alias = "relationship_weight_property")]
    pub relationship_weight_property: Option<String>,
    /// Maximum Pregel iterations (supersteps).
    #[serde(default = "default_max_iterations", alias = "max_iterations")]
    pub max_iterations: usize,
    /// Concurrency hint for Pregel execution.
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

fn default_max_iterations() -> usize {
    20
}

fn default_concurrency() -> usize {
    4
}

impl Default for IndirectExposureConfig {
    fn default() -> Self {
        Self {
            sanctioned_property: "sanctioned".to_string(),
            relationship_weight_property: None,
            max_iterations: default_max_iterations(),
            concurrency: default_concurrency(),
        }
    }
}

impl IndirectExposureConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.sanctioned_property.trim().is_empty() {
            return Err(ConfigError::InvalidParameter {
                parameter: "sanctioned_property".to_string(),
                reason: "sanctioned_property must be provided".to_string(),
            });
        }
        if self.max_iterations == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "max_iterations".to_string(),
                reason: "max_iterations must be greater than 0".to_string(),
            });
        }
        if self.concurrency == 0 {
            return Err(ConfigError::InvalidParameter {
                parameter: "concurrency".to_string(),
                reason: "concurrency must be greater than 0".to_string(),
            });
        }
        Ok(())
    }
}

impl crate::config::ValidatedConfig for IndirectExposureConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        IndirectExposureConfig::validate(self)
    }
}

/// Result of indirect exposure computation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndirectExposureResult {
    pub exposures: Vec<f64>,
    pub roots: Vec<i64>,
    pub parents: Vec<i64>,
    pub hops: Vec<i64>,
    pub iterations_ran: usize,
    pub did_converge: bool,
}

define_algorithm_spec! {
    name: "indirect_exposure",
    output_type: IndirectExposureResult,
    config_type: IndirectExposureConfig,
    projection_hint: Dense,
    modes: [Stats],

    execute: |_self, graph_store, config, _context| {
        let parsed: IndirectExposureConfig = serde_json::from_value(config.clone())
            .map_err(|error| AlgorithmError::Execution(format!("Config parsing failed: {error}")))?;
        IndirectExposureStorageRuntime::execute(graph_store, &parsed)
    }
}

impl INDIRECT_EXPOSUREAlgorithmSpec {
    pub fn graph_name(&self) -> &str {
        &self.graph_name
    }
}

pub type IndirectExposureAlgorithmSpec = INDIRECT_EXPOSUREAlgorithmSpec;
