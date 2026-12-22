use super::results::{
    GraphStreamGraphPropertiesResult, GraphStreamNodePropertiesResult,
    GraphStreamRelationshipPropertiesResult, TopologyResult,
};
use crate::projection::{NodeLabel, RelationshipType};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStore;
use crate::types::properties::{
    graph::GraphPropertyValues, node::NodePropertyValues, PropertyValues,
};
use crate::types::ValueType;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

use super::GraphFrame;
impl GraphFrame {
    pub fn stream_graph_property(
        &self,
        graph_property: &str,
    ) -> Result<Vec<GraphStreamGraphPropertiesResult>, String> {
        let graph_store = self.store().as_ref();
        if !graph_store.has_graph_property(graph_property) {
            return Err(format!("Graph property '{graph_property}' does not exist"));
        }

        let value_type = graph_store
            .graph_property_type(graph_property)
            .map_err(|e| e.to_string())?;
        let values = graph_store
            .graph_property_values(graph_property)
            .map_err(|e| e.to_string())?;

        let property_value = graph_property_values_to_json(value_type, values.as_ref());
        Ok(vec![GraphStreamGraphPropertiesResult::new(
            graph_property.to_string(),
            property_value,
        )])
    }

    pub fn stream_node_properties(
        &self,
        node_properties: &[String],
        node_labels: &[NodeLabel],
        list_node_labels: bool,
    ) -> Result<Vec<GraphStreamNodePropertiesResult>, String> {
        // DefaultGraph parity: stream from the Graph view.
        let graph = self.graph().map_err(|e| e.to_string())?;
        let mut out: Vec<GraphStreamNodePropertiesResult> = Vec::new();

        let label_filter: HashSet<NodeLabel> = node_labels.iter().cloned().collect();
        // Java parity: ElementProjection.PROJECT_ALL is "*".
        // We also treat NodeLabel::all_nodes() ("__ALL__") as wildcard.
        let filter_all = label_filter.contains(&NodeLabel::all_nodes())
            || label_filter.contains(&NodeLabel::of("*"));

        for mapped_index in 0..graph.node_count() {
            let mapped_node_id = MappedNodeId::try_from(mapped_index)
                .map_err(|_| "Graph node count exceeds mapped ID space".to_string())?;
            if !label_filter.is_empty() && !filter_all {
                let labels = graph.node_labels(mapped_node_id);
                let any_match = labels.iter().any(|l| label_filter.contains(l));
                if !any_match {
                    continue;
                }
            }

            let original_id = graph
                .to_original_node_id(mapped_node_id)
                .ok_or_else(|| format!("No original node ID for mapped node {mapped_node_id}"))?;

            let node_labels: Vec<String> = if list_node_labels {
                graph
                    .node_labels(mapped_node_id)
                    .into_iter()
                    .map(|l: NodeLabel| l.name().to_string())
                    .collect()
            } else {
                Vec::new()
            };

            for prop_key in node_properties.iter() {
                let pv: Option<std::sync::Arc<dyn NodePropertyValues>> =
                    graph.node_properties(prop_key.as_str());
                let value = match pv {
                    None => serde_json::Value::Null,
                    Some(values) => match values.value_type() {
                        ValueType::Long => values
                            .long_value(mapped_node_id.get())
                            .ok()
                            .map(|v| serde_json::Value::Number(serde_json::Number::from(v)))
                            .unwrap_or(serde_json::Value::Null),
                        ValueType::Double => values
                            .double_value(mapped_node_id.get())
                            .ok()
                            .and_then(|v| {
                                serde_json::Number::from_f64(v).map(serde_json::Value::Number)
                            })
                            .unwrap_or(serde_json::Value::Null),
                        _ => {
                            // Note: array/object node property values are deferred until stable JSON encoding exists.
                            serde_json::Value::Null
                        }
                    },
                };

                out.push(GraphStreamNodePropertiesResult::new(
                    original_id.get(),
                    prop_key.clone(),
                    value,
                    node_labels.clone(),
                ));
            }
        }

        Ok(out)
    }

    pub fn stream_relationship_properties(
        &self,
        relationship_properties: &[String],
        relationship_types: &[RelationshipType],
    ) -> Result<Vec<GraphStreamRelationshipPropertiesResult>, String> {
        let graph_store = self.store().as_ref();
        let mut out: Vec<GraphStreamRelationshipPropertiesResult> = Vec::new();

        let types = self.stream_types(relationship_types);
        for rel_type in types.into_iter() {
            for prop_key in relationship_properties.iter() {
                if !graph_store.has_relationship_property(&rel_type, prop_key.as_str()) {
                    continue;
                }

                let mut type_filter: HashSet<RelationshipType> = HashSet::new();
                type_filter.insert(rel_type.clone());
                let mut selectors: HashMap<RelationshipType, String> = HashMap::new();
                selectors.insert(rel_type.clone(), prop_key.clone());

                let graph = graph_store
                    .get_graph_view(
                        &self
                            .view_spec()
                            .clone()
                            .with_relationship_types(type_filter)
                            .with_relationship_property_selectors(selectors),
                    )
                    .map_err(|e| e.to_string())?;

                let value_type = graph_store
                    .relationship_property_type(&rel_type, prop_key.as_str())
                    .map_err(|e| e.to_string())?;

                for mapped_index in 0..graph.node_count() {
                    let mapped_source = MappedNodeId::try_from(mapped_index)
                        .map_err(|_| "Graph node count exceeds mapped ID space".to_string())?;
                    let original_source =
                        graph.to_original_node_id(mapped_source).ok_or_else(|| {
                            format!("No original node ID for mapped node {mapped_source}")
                        })?;
                    for cursor in graph.stream_relationships(mapped_source, f64::NAN) {
                        let mapped_target = cursor.target_id();
                        let original_target =
                            graph.to_original_node_id(mapped_target).ok_or_else(|| {
                                format!("No original node ID for mapped node {mapped_target}")
                            })?;
                        let pv = cursor.property();

                        let value = match value_type {
                            ValueType::Double => serde_json::Number::from_f64(pv)
                                .map(serde_json::Value::Number)
                                .unwrap_or(serde_json::Value::Null),
                            _ => serde_json::Value::Number(serde_json::Number::from(pv as i64)),
                        };

                        out.push(GraphStreamRelationshipPropertiesResult::new(
                            original_source.get(),
                            original_target.get(),
                            rel_type.name().to_string(),
                            prop_key.clone(),
                            value,
                        ));
                    }
                }
            }
        }

        Ok(out)
    }

    pub fn stream_relationships(
        &self,
        relationship_types: &[RelationshipType],
    ) -> Result<Vec<TopologyResult>, String> {
        let graph_store = self.store().as_ref();
        let mut out: Vec<TopologyResult> = Vec::new();

        let types = self.stream_types(relationship_types);
        for rel_type in types.into_iter() {
            let mut filter: HashSet<RelationshipType> = HashSet::new();
            filter.insert(rel_type.clone());

            let graph = graph_store
                .get_graph_view(
                    &self
                        .view_spec()
                        .clone()
                        .with_relationship_types(filter)
                        .with_relationship_property_selectors(HashMap::new()),
                )
                .map_err(|e| e.to_string())?;

            // Stream outgoing relationships for each mapped node id.
            for mapped_index in 0..graph.node_count() {
                let mapped_source = MappedNodeId::try_from(mapped_index)
                    .map_err(|_| "Graph node count exceeds mapped ID space".to_string())?;
                let source_original =
                    graph.to_original_node_id(mapped_source).ok_or_else(|| {
                        format!("No original node ID for mapped node {mapped_source}")
                    })?;
                for cursor in graph.stream_relationships(mapped_source, f64::NAN) {
                    let target_mapped = cursor.target_id();
                    let target_original =
                        graph.to_original_node_id(target_mapped).ok_or_else(|| {
                            format!("No original node ID for mapped node {target_mapped}")
                        })?;
                    out.push(TopologyResult::new(
                        source_original.get(),
                        target_original.get(),
                        rel_type.name().to_string(),
                    ));
                }
            }
        }

        Ok(out)
    }

    fn stream_types(&self, requested: &[RelationshipType]) -> Vec<RelationshipType> {
        let allowed = self.relationship_types();
        if requested.is_empty() || requested.iter().any(|t| t.name() == "*") {
            let mut all: Vec<_> = allowed.into_iter().collect();
            all.sort_by(|a, b| a.name().cmp(b.name()));
            all
        } else {
            requested
                .iter()
                .filter(|t| self.view_spec().relationship_types().is_empty() || allowed.contains(t))
                .cloned()
                .collect()
        }
    }
}
fn graph_property_values_to_json(value_type: ValueType, values: &dyn GraphPropertyValues) -> Value {
    match value_type {
        ValueType::Long => {
            let collected: Vec<i64> = values.long_values().collect();
            match collected.as_slice() {
                [] => Value::Null,
                [one] => json!(*one),
                many => json!(many),
            }
        }
        ValueType::Double => {
            let collected: Vec<f64> = values.double_values().collect();
            match collected.as_slice() {
                [] => Value::Null,
                [one] => json!(*one),
                many => json!(many),
            }
        }
        ValueType::LongArray => {
            let collected: Vec<Vec<i64>> = values.long_array_values().collect();
            match collected.as_slice() {
                [] => Value::Null,
                [one] => json!(one),
                many => json!(many),
            }
        }
        ValueType::DoubleArray => {
            let collected: Vec<Vec<f64>> = values.double_array_values().collect();
            match collected.as_slice() {
                [] => Value::Null,
                [one] => json!(one),
                many => json!(many),
            }
        }
        ValueType::FloatArray => {
            let collected: Vec<Vec<f32>> = values.float_array_values().collect();
            match collected.as_slice() {
                [] => Value::Null,
                [one] => json!(one),
                many => json!(many),
            }
        }
        _ => Value::Null,
    }
}
