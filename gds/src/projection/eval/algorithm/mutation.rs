//! Writing an algorithm's per-node result to the graph in mutate mode.
//!
//! A mutate run reads two mode parameters from the caller's configuration:
//! `mutateProperty`, the name to write under, and optionally `nodeLabels`, the
//! labels the property is added for (all labels when absent). Every spec's
//! `mutate_node_property` block ends in one of these calls.

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::Value;

use super::AlgorithmError;
use crate::collections::backends::vec::{VecDouble, VecLong};
use crate::projection::NodeLabel;
use crate::types::prelude::GraphStore;
use crate::types::properties::node::{
    DefaultDoubleNodePropertyValues, DefaultLongNodePropertyValues, NodePropertyValues,
};

/// The `mutateProperty` a mutate run writes under.
pub fn mutate_property(config: &Value) -> Result<&str, AlgorithmError> {
    config
        .get("mutateProperty")
        .and_then(Value::as_str)
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| AlgorithmError::Execution("mutate requires a mutateProperty".to_string()))
}

fn mutate_labels<G: GraphStore>(graph_store: &G, config: &Value) -> HashSet<NodeLabel> {
    config
        .get("nodeLabels")
        .and_then(Value::as_array)
        .map(|labels| {
            labels
                .iter()
                .filter_map(|label| label.as_str().map(|name| NodeLabel::of(name.to_string())))
                .collect()
        })
        .unwrap_or_else(|| graph_store.node_labels())
}

fn check_len<G: GraphStore>(
    graph_store: &G,
    property: &str,
    len: usize,
) -> Result<usize, AlgorithmError> {
    let node_count = graph_store.node_count();
    if len != node_count {
        return Err(AlgorithmError::Execution(format!(
            "cannot write `{property}`: {len} values for {node_count} nodes"
        )));
    }
    Ok(node_count)
}

fn add<G: GraphStore>(
    graph_store: &mut G,
    config: &Value,
    property: &str,
    values: Arc<dyn NodePropertyValues>,
) -> Result<(), AlgorithmError> {
    let labels = mutate_labels(graph_store, config);
    graph_store
        .add_node_property(labels, property.to_string(), values)
        .map_err(|error| AlgorithmError::Execution(error.to_string()))
}

/// Write one floating-point value per node under `property`.
pub fn mutate_doubles<G: GraphStore>(
    graph_store: &mut G,
    config: &Value,
    property: &str,
    values: Vec<f64>,
) -> Result<usize, AlgorithmError> {
    let node_count = check_len(graph_store, property, values.len())?;
    let values =
        DefaultDoubleNodePropertyValues::from_collection(VecDouble::from(values), node_count);
    add(graph_store, config, property, Arc::new(values))?;
    Ok(node_count)
}

/// Write one integer per node under `property`, such as a community id.
pub fn mutate_longs<G: GraphStore>(
    graph_store: &mut G,
    config: &Value,
    property: &str,
    values: Vec<i64>,
) -> Result<usize, AlgorithmError> {
    let node_count = check_len(graph_store, property, values.len())?;
    let values = DefaultLongNodePropertyValues::from_collection(VecLong::from(values), node_count);
    add(graph_store, config, property, Arc::new(values))?;
    Ok(node_count)
}

/// Community and component ids as the integers a node property holds.
pub fn ids_as_longs(ids: &[u64]) -> Result<Vec<i64>, AlgorithmError> {
    ids.iter()
        .map(|&id| {
            i64::try_from(id).map_err(|_| {
                AlgorithmError::Execution(format!("id {id} does not fit a long property"))
            })
        })
        .collect()
}
