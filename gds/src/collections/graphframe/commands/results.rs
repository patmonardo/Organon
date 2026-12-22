use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Result for graph generation operations.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationResult {
    pub graph_name: String,
    pub nodes_generated: u64,
    pub relationships_generated: u64,
    pub generate_millis: u64,
}

impl GenerationResult {
    pub fn new(
        graph_name: String,
        nodes_generated: u64,
        relationships_generated: u64,
        generate_millis: u64,
    ) -> Self {
        Self {
            graph_name,
            nodes_generated,
            relationships_generated,
            generate_millis,
        }
    }
}

/// Result for graph sampling operations.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SamplingResult {
    pub graph_name: String,
    pub origin_node_count: u64,
    pub sampled_node_count: u64,
    pub origin_relationship_count: u64,
    pub sampled_relationship_count: u64,
}

impl SamplingResult {
    pub fn new(
        graph_name: String,
        origin_node_count: u64,
        sampled_node_count: u64,
        origin_relationship_count: u64,
        sampled_relationship_count: u64,
    ) -> Self {
        Self {
            graph_name,
            origin_node_count,
            sampled_node_count,
            origin_relationship_count,
            sampled_relationship_count,
        }
    }
}

/// Result for projection operations.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectionResult {
    pub graph_name: String,
    pub node_count: u64,
    pub relationship_count: u64,
    pub project_millis: u64,
}

impl ProjectionResult {
    pub fn new(
        graph_name: String,
        node_count: u64,
        relationship_count: u64,
        project_millis: u64,
    ) -> Self {
        Self {
            graph_name,
            node_count,
            relationship_count,
            project_millis,
        }
    }
}

/// Result for topology operations.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyResult {
    pub source_node_id: i64,
    pub target_node_id: i64,
    pub relationship_type: String,
}

impl TopologyResult {
    pub fn new(source_node_id: i64, target_node_id: i64, relationship_type: String) -> Self {
        Self {
            source_node_id,
            target_node_id,
            relationship_type,
        }
    }
}

impl std::fmt::Display for TopologyResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "TopologyResult({}, {}, type: {})",
            self.source_node_id, self.target_node_id, self.relationship_type
        )
    }
}

/// Summary for write operations (node/relationship/property counts).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
    pub nodes_written: u64,
    pub relationships_written: u64,
    pub properties_written: u64,
}

impl WriteResult {
    pub fn new(nodes_written: u64, relationships_written: u64, properties_written: u64) -> Self {
        Self {
            nodes_written,
            relationships_written,
            properties_written,
        }
    }
}

/// Result for streaming multiple node properties.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphStreamNodePropertiesResult {
    pub node_id: i64,
    pub node_property: String,
    pub property_value: Value,
    pub node_labels: Vec<String>,
}

impl GraphStreamNodePropertiesResult {
    pub fn new(
        node_id: i64,
        node_property: String,
        property_value: Value,
        node_labels: Vec<String>,
    ) -> Self {
        Self {
            node_id,
            node_property,
            property_value,
            node_labels,
        }
    }
}

/// Result for streaming multiple relationship properties.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphStreamRelationshipPropertiesResult {
    pub source_node_id: i64,
    pub target_node_id: i64,
    pub relationship_type: String,
    pub relationship_property: String,
    pub property_value: Value,
}

/// Result for streaming graph properties.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphStreamGraphPropertiesResult {
    pub graph_property: String,
    pub property_value: Value,
}

impl GraphStreamGraphPropertiesResult {
    pub fn new(graph_property: String, property_value: Value) -> Self {
        Self {
            graph_property,
            property_value,
        }
    }
}

impl GraphStreamRelationshipPropertiesResult {
    pub fn new(
        source_node_id: i64,
        target_node_id: i64,
        relationship_type: String,
        relationship_property: String,
        property_value: Value,
    ) -> Self {
        Self {
            source_node_id,
            target_node_id,
            relationship_type,
            relationship_property,
            property_value,
        }
    }
}

/// Result for sub-graph projection (filtering an existing graph into a new one).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphFilterResult {
    pub graph_name: String,
    pub from_graph_name: String,
    pub node_filter: String,
    pub relationship_filter: String,
    pub node_count: u64,
    pub relationship_count: u64,
    pub filter_millis: u64,
}

impl GraphFilterResult {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        graph_name: String,
        from_graph_name: String,
        node_filter: String,
        relationship_filter: String,
        node_count: u64,
        relationship_count: u64,
        filter_millis: u64,
    ) -> Self {
        Self {
            graph_name,
            from_graph_name,
            node_filter,
            relationship_filter,
            node_count,
            relationship_count,
            filter_millis,
        }
    }
}

/// Memory estimate result.
///
/// Rust pass-1: a compact, JSON-friendly estimate that we can compute without DB loaders.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryEstimateResult {
    pub bytes_min: u64,
    pub bytes_max: u64,
    pub bytes_estimate: u64,
    pub human_readable: String,
    pub details: HashMap<String, Value>,
}

impl MemoryEstimateResult {
    pub fn new(bytes_estimate: u64, details: HashMap<String, Value>) -> Self {
        Self {
            bytes_min: bytes_estimate,
            bytes_max: bytes_estimate,
            bytes_estimate,
            human_readable: format_bytes(bytes_estimate),
            details,
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GiB", b / GB)
    } else if b >= MB {
        format!("{:.2} MiB", b / MB)
    } else if b >= KB {
        format!("{:.2} KiB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}
