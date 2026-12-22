//! Collections selects a named graph and publishes successful GraphFrame results.
//! The GraphFrame DSL owns the operations and has no catalog or server dependency.
use crate::applications::request::{require_str, require_string_vec};
use crate::applications::response::{err, ok};
use crate::collections::graphframe::{
    commands::{
        configs::{
            GraphGenerationConfig, GraphGenerationRelationshipConfig, MutateLabelConfig,
            NativeProjectionConfig, SamplingConfig,
        },
        GraphSnapshotError,
    },
    GraphFrame,
};
use crate::projection::{NodeLabel, RelationshipType};
use crate::types::catalog::GraphCatalog;
use crate::types::graph_store::{DatabaseId, GraphStore};
use serde_json::{json, Value};
use std::sync::Arc;

pub(in crate::applications) fn dispatch(
    op: &str,
    request: &Value,
    db: &DatabaseId,
    graphs: impl FnOnce() -> Arc<dyn GraphCatalog>,
) -> Option<Value> {
    Some(match op {
        "graphPut" => put(op, request, db, graphs().as_ref()),
        "dropNodeProperties" => handle_drop_node_properties(op, request, graphs().as_ref()),
        "dropRelationships" => handle_drop_relationships(op, request, graphs().as_ref()),
        "dropGraphProperty" => handle_drop_graph_property(op, request, graphs().as_ref()),
        "mutateLabel" => handle_mutate_label(op, request, graphs().as_ref()),
        "writeNodeProperties" => handle_write_node_properties(op, request, graphs().as_ref()),
        "writeRelationshipProperties" => {
            handle_write_relationship_properties(op, request, graphs().as_ref())
        }
        "writeRelationships" => handle_write_relationships(op, request, graphs().as_ref()),
        "writeNodeLabel" => handle_write_node_label(op, request, graphs().as_ref()),
        "streamGraphProperty" => handle_stream_graph_property(op, request, graphs().as_ref()),
        "streamNodeProperties" => handle_stream_node_properties(op, request, graphs().as_ref()),
        "streamRelationshipProperties" => {
            handle_stream_relationship_properties(op, request, graphs().as_ref())
        }
        "streamRelationships" => handle_stream_relationships(op, request, graphs().as_ref()),
        "generateGraph" => handle_generate_graph(op, request, db, graphs().as_ref()),
        "sampleGraph" => handle_sample_graph(op, request, graphs().as_ref()),
        "estimateCommonNeighbourAwareRandomWalk" => {
            handle_estimate_common_neighbour_aware_random_walk(op, request, graphs().as_ref())
        }
        "subGraphProject" => handle_sub_graph_project(op, request, graphs().as_ref()),
        "estimateNativeProject" => {
            handle_estimate_native_project(op, request, db, graphs().as_ref())
        }
        _ => return None,
    })
}

fn get_bool(request: &Value, key: &str, default: bool) -> bool {
    request
        .get(key)
        .and_then(|v| v.as_bool())
        .unwrap_or(default)
}

fn optional_string_vec(request: &Value, key: &str) -> Vec<String> {
    request
        .get(key)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::trim))
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

pub(in crate::applications) fn put(
    op: &str,
    request: &Value,
    db: &DatabaseId,
    catalog: &dyn GraphCatalog,
) -> Value {
    let Some(name) = request.get("graphName").and_then(Value::as_str) else {
        return err(op, "INVALID_REQUEST", "Missing required field: graphName");
    };
    let Some(snapshot) = request.get("snapshot") else {
        return err(op, "INVALID_REQUEST", "Missing required field: snapshot");
    };
    let frame = match GraphFrame::from_snapshot(name, db, snapshot) {
        Ok(frame) => frame,
        Err(GraphSnapshotError::Invalid(e)) => return err(op, "INVALID_REQUEST", e),
        Err(GraphSnapshotError::Property(e)) => return err(op, "ERROR", e),
    };
    let data = json!({"graphName":name,"nodeCount":frame.store().node_count(),"relationshipCount":frame.store().relationship_count()});
    catalog.set(name, frame.store().clone());
    ok(op, data)
}

fn resolve_frame(op: &str, catalog: &dyn GraphCatalog, name: &str) -> Result<GraphFrame, Value> {
    let store = catalog
        .get(name)
        .ok_or_else(|| err(op, "CATALOG_ERROR", format!("Graph not found: {name}")))?;
    GraphFrame::from_store(store).map_err(|e| err(op, "CATALOG_ERROR", e.to_string()))
}

fn handle_drop_node_properties(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let node_properties = match require_string_vec(op, request, "nodeProperties") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let fail_if_missing = get_bool(request, "failIfMissing", false);

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    if fail_if_missing {
        for key in node_properties.iter() {
            if !frame.store().has_node_property(key) {
                return err(op, "NOT_FOUND", format!("Unknown node property '{key}'"));
            }
        }
    }

    match frame.drop_node_properties(&node_properties, fail_if_missing) {
        Ok((updated, removed)) => {
            catalog.set(graph_name, updated.store().clone());
            ok(
                op,
                json!({
                    "graphName": graph_name,
                    "nodeProperties": node_properties,
                    "removed": removed,
                }),
            )
        }
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_drop_relationships(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let relationship_type = match require_str(op, request, "relationshipType") {
        Ok(v) => v,
        Err(e) => return e,
    };

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    if !frame
        .store()
        .has_relationship_type(&RelationshipType::of(relationship_type))
    {
        return err(
            op,
            "NOT_FOUND",
            format!("Unknown relationship type '{relationship_type}'"),
        );
    }

    match frame.drop_relationships(&RelationshipType::of(relationship_type)) {
        Ok((updated, deletion_result)) => {
            catalog.set(graph_name, updated.store().clone());

            let deleted_relationships = deletion_result.deleted_relationship_count().unwrap_or(0);
            let deleted_nodes = deletion_result.deleted_node_count().unwrap_or(0);

            ok(
                op,
                json!({
                    "graphName": graph_name,
                    "relationshipType": relationship_type,
                    "deletedRelationshipCount": deleted_relationships,
                    "deletedNodeCount": deleted_nodes,
                }),
            )
        }
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_drop_graph_property(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let graph_property = match require_str(op, request, "graphProperty") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let fail_if_missing = get_bool(request, "failIfMissing", false);

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.drop_graph_property(graph_property, fail_if_missing) {
        Ok((updated, removed)) => {
            catalog.set(graph_name, updated.store().clone());

            ok(
                op,
                json!({
                    "graphName": graph_name,
                    "graphProperty": graph_property,
                    "removed": removed,
                }),
            )
        }
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_mutate_label(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let node_label = match require_str(op, request, "nodeLabel") {
        Ok(v) => v,
        Err(e) => return e,
    };

    let cfg_value = match request.get("mutateLabelConfig") {
        Some(v) => v,
        None => return err(op, "INVALID_REQUEST", "mutateLabelConfig missing"),
    };

    let config = match MutateLabelConfig::from_json(cfg_value) {
        Ok(c) => c,
        Err(e) => return err(op, "INVALID_REQUEST", e),
    };

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    let count = match frame.estimate_label_mutation(&config.node_filter) {
        Ok(count) => count,
        Err(e) => return err(op, "INVALID_REQUEST", e),
    };
    ok(
        op,
        json!({
            "graphName":graph_name, "nodeLabel":node_label, "nodeLabelsWritten":count,
            "nodeCount":0, "mutateMillis":0, "configuration":{}
        }),
    )
}

fn handle_write_node_properties(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let node_properties = match require_string_vec(op, request, "nodeProperties") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let node_labels = optional_string_vec(request, "nodeLabels")
        .into_iter()
        .map(|s| NodeLabel::of(s.as_str()))
        .collect::<Vec<_>>();

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.count_node_property_writes(&node_properties, &node_labels) {
        Ok(result) => match serde_json::to_value(result) {
            Ok(v) => ok(op, v),
            Err(e) => err(op, "SERIALIZATION_ERROR", e.to_string()),
        },
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_write_relationship_properties(
    op: &str,
    request: &Value,
    catalog: &dyn GraphCatalog,
) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let relationship_properties = match require_string_vec(op, request, "relationshipProperties") {
        Ok(v) => v,
        Err(e) => return e,
    };

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.count_relationship_property_writes(&relationship_properties) {
        Ok(result) => match serde_json::to_value(result) {
            Ok(v) => ok(op, v),
            Err(e) => err(op, "SERIALIZATION_ERROR", e.to_string()),
        },
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_write_relationships(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let relationship_type = match require_str(op, request, "relationshipType") {
        Ok(v) => v,
        Err(e) => return e,
    };

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.count_relationship_writes(relationship_type) {
        Ok(result) => match serde_json::to_value(result) {
            Ok(v) => ok(op, v),
            Err(e) => err(op, "SERIALIZATION_ERROR", e.to_string()),
        },
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_write_node_label(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let node_labels = match require_string_vec(op, request, "nodeLabels") {
        Ok(v) => v,
        Err(e) => return e,
    };

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.count_node_label_writes(&node_labels) {
        Ok(result) => match serde_json::to_value(result) {
            Ok(v) => ok(op, v),
            Err(e) => err(op, "SERIALIZATION_ERROR", e.to_string()),
        },
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_stream_graph_property(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let graph_property = match require_str(op, request, "graphProperty") {
        Ok(v) => v,
        Err(e) => return e,
    };

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.stream_graph_property(graph_property) {
        Ok(results) => ok(op, json!({ "graphName": graph_name, "results": results })),
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_stream_node_properties(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let node_properties = match require_string_vec(op, request, "nodeProperties") {
        Ok(v) => v,
        Err(e) => return e,
    };
    if node_properties.is_empty() {
        return err(op, "INVALID_REQUEST", "nodeProperties must not be empty");
    }
    let node_labels = optional_string_vec(request, "nodeLabels")
        .into_iter()
        .map(|s| NodeLabel::of(s.as_str()))
        .collect::<Vec<_>>();
    let list_node_labels = get_bool(request, "listNodeLabels", false);

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.stream_node_properties(&node_properties, &node_labels, list_node_labels) {
        Ok(results) => ok(op, json!({ "graphName": graph_name, "results": results })),
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_stream_relationship_properties(
    op: &str,
    request: &Value,
    catalog: &dyn GraphCatalog,
) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let relationship_properties = match require_string_vec(op, request, "relationshipProperties") {
        Ok(v) => v,
        Err(e) => return e,
    };
    if relationship_properties.is_empty() {
        return err(
            op,
            "INVALID_REQUEST",
            "relationshipProperties must not be empty",
        );
    }
    let relationship_types = optional_string_vec(request, "relationshipTypes")
        .into_iter()
        .map(|s| RelationshipType::of(s.as_str()))
        .collect::<Vec<_>>();

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.stream_relationship_properties(&relationship_properties, &relationship_types) {
        Ok(results) => ok(op, json!({ "graphName": graph_name, "results": results })),
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_stream_relationships(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let relationship_types = optional_string_vec(request, "relationshipTypes")
        .into_iter()
        .map(|s| RelationshipType::of(s.as_str()))
        .collect::<Vec<_>>();

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    match frame.stream_relationships(&relationship_types) {
        Ok(results) => ok(op, json!({ "graphName": graph_name, "results": results })),
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_generate_graph(
    op: &str,
    request: &Value,
    db: &DatabaseId,
    catalog: &dyn GraphCatalog,
) -> Value {
    let generation_cfg = match request.get("generationConfig") {
        Some(v) => v,
        None => return err(op, "INVALID_REQUEST", "generationConfig missing"),
    };

    let cfg = match parse_generation_config(generation_cfg) {
        Ok(c) => c,
        Err(e) => return err(op, "INVALID_REQUEST", e),
    };

    match GraphFrame::generate(db, &cfg) {
        Ok((frame, res)) => {
            catalog.set(&res.graph_name, frame.store().clone());
            ok(
                op,
                json!({
                    "graphName": res.graph_name,
                    "nodesGenerated": res.nodes_generated,
                    "relationshipsGenerated": res.relationships_generated,
                    "generateMillis": res.generate_millis,
                }),
            )
        }
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn parse_generation_config(value: &Value) -> Result<GraphGenerationConfig, String> {
    let graph_name = value
        .get("graphName")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let node_count = value.get("nodeCount").and_then(|v| v.as_u64());
    let node_labels = optional_string_vec(value, "nodeLabels");
    let relationships = value
        .get("relationships")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let relationship_type = item
                        .get("relationshipType")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())?;
                    let probability = item
                        .get("probability")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.1);
                    Some(GraphGenerationRelationshipConfig {
                        relationship_type: relationship_type.to_string(),
                        probability,
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let directed = value.get("directed").and_then(|v| v.as_bool());
    let inverse_indexed = value.get("inverseIndexed").and_then(|v| v.as_bool());
    let seed = value.get("seed").and_then(|v| v.as_u64());

    Ok(GraphGenerationConfig {
        graph_name,
        node_count,
        node_labels,
        relationships,
        directed,
        inverse_indexed,
        seed,
    })
}

fn handle_sample_graph(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let origin_graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let sampling_cfg_value = match request.get("samplingConfig") {
        Some(v) => v,
        None => &serde_json::Value::Null,
    };

    let cfg = parse_sampling_config(sampling_cfg_value);

    let frame = match resolve_frame(op, catalog, origin_graph_name) {
        Ok(frame) => frame,
        Err(e) => return e,
    };
    match frame.sample(origin_graph_name, &cfg) {
        Ok((frame, res)) => {
            catalog.set(&res.graph_name, frame.store().clone());
            ok(
                op,
                json!({
                    "graphName": res.graph_name,
                    "originNodeCount": res.origin_node_count,
                    "sampledNodeCount": res.sampled_node_count,
                    "originRelationshipCount": res.origin_relationship_count,
                    "sampledRelationshipCount": res.sampled_relationship_count,
                }),
            )
        }
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn parse_sampling_config(value: &Value) -> SamplingConfig {
    SamplingConfig {
        sample_node_count: value
            .get("sampleNodeCount")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize),
        sample_ratio: value.get("sampleRatio").and_then(|v| v.as_f64()),
        sampled_graph_name: value
            .get("sampledGraphName")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        seed: value.get("seed").and_then(|v| v.as_u64()),
    }
}

fn handle_estimate_common_neighbour_aware_random_walk(
    op: &str,
    request: &Value,
    catalog: &dyn GraphCatalog,
) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let config = request
        .get("configuration")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let frame = match resolve_frame(op, catalog, graph_name) {
        Ok(s) => s,
        Err(e) => return e,
    };

    let res = match frame.estimate_common_neighbour_aware_random_walk(&config) {
        Ok(res) => res,
        Err(e) => return err(op, "CATALOG_ERROR", e),
    };
    ok(op, json!({ "graphName": graph_name, "estimate": res }))
}

fn handle_sub_graph_project(op: &str, request: &Value, catalog: &dyn GraphCatalog) -> Value {
    let graph_name = match require_str(op, request, "graphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let origin_graph_name = match require_str(op, request, "originGraphName") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let node_filter = match require_str(op, request, "nodeFilter") {
        Ok(v) => v,
        Err(e) => return e,
    };
    let relationship_filter = match require_str(op, request, "relationshipFilter") {
        Ok(v) => v,
        Err(e) => return e,
    };

    let cfg_value = request
        .get("configuration")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let sample_node_count = cfg_value
        .get("sampleNodeCount")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize);
    let sample_ratio = cfg_value.get("sampleRatio").and_then(|v| v.as_f64());
    let seed = cfg_value.get("seed").and_then(|v| v.as_u64());

    let frame = match resolve_frame(op, catalog, origin_graph_name) {
        Ok(frame) => frame,
        Err(e) => return e,
    };
    match frame.project_subgraph(
        graph_name,
        origin_graph_name,
        node_filter,
        relationship_filter,
        sample_node_count,
        sample_ratio,
        seed,
    ) {
        Ok((frame, res)) => {
            catalog.set(&res.graph_name, frame.store().clone());
            ok(op, json!(res))
        }
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn handle_estimate_native_project(
    op: &str,
    request: &Value,
    db: &DatabaseId,
    catalog: &dyn GraphCatalog,
) -> Value {
    let projection_cfg_value = match request.get("projectionConfig") {
        Some(v) => v,
        None => return err(op, "INVALID_REQUEST", "projectionConfig missing"),
    };

    let cfg = match parse_native_projection_config(projection_cfg_value) {
        Ok(c) => c,
        Err(e) => return err(op, "INVALID_REQUEST", e),
    };

    let source = match cfg
        .source_graph_name
        .as_deref()
        .map(|name| resolve_frame(op, catalog, name))
        .transpose()
    {
        Ok(source) => source,
        Err(e) => return e,
    };
    match GraphFrame::project_native(source.as_ref(), db, &cfg) {
        Ok((frame, res)) => {
            catalog.set(&res.graph_name, frame.store().clone());
            ok(
                op,
                json!({
                    "graphName": res.graph_name,
                    "nodeCount": res.node_count,
                    "relationshipCount": res.relationship_count,
                    "projectMillis": res.project_millis,
                }),
            )
        }
        Err(e) => err(op, "CATALOG_ERROR", e),
    }
}

fn parse_native_projection_config(value: &Value) -> Result<NativeProjectionConfig, String> {
    let graph_name = value
        .get("graphName")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "projectionConfig.graphName is required".to_string())?
        .to_string();

    let source_graph_name = value
        .get("sourceGraphName")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let relationship_types = optional_string_vec(value, "relationshipTypes");
    let node_labels = optional_string_vec(value, "nodeLabels");
    let node_properties = optional_string_vec(value, "nodeProperties");
    let relationship_properties = optional_string_vec(value, "relationshipProperties");

    let relationship_property_selectors = value
        .get("relationshipPropertySelectors")
        .and_then(|v| v.as_object())
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect::<std::collections::HashMap<String, String>>()
        })
        .unwrap_or_default();

    let weight_property = value
        .get("weightProperty")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let fictitious_loading = value
        .get("fictitiousLoading")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    Ok(NativeProjectionConfig {
        graph_name,
        source_graph_name,
        relationship_types,
        node_labels,
        node_properties,
        relationship_properties,
        relationship_property_selectors,
        weight_property,
        fictitious_loading,
    })
}
