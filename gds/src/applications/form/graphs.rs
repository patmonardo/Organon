//! Inspect and remove named graphs in the caller's Form Catalog.
use crate::applications::request::{require_str, require_string_vec};
use crate::applications::response::{err, ok};
use crate::types::catalog::GraphCatalog;
use serde_json::{json, Value};

pub(in crate::applications) fn dispatch(
    op: &str,
    request: &Value,
    graphs: &dyn GraphCatalog,
) -> Option<Value> {
    Some(match op {
        "listGraphs" => list(op, request, graphs),
        "graphExists" | "graphMemoryUsage" | "dropGraph" | "dropGraphs" => {
            named(op, request, graphs).unwrap_or_else(|error| error)
        }
        _ => return None,
    })
}

fn list(op: &str, request: &Value, graphs: &dyn GraphCatalog) -> Value {
    let filter = request["graphName"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let degrees = request["includeDegreeDistribution"]
        .as_bool()
        .unwrap_or(false);
    let entries: Vec<_> = graphs.list(filter, degrees).into_iter().map(|graph| {
        let mut entry = json!({"name":graph.name, "nodeCount":graph.node_count, "relationshipCount":graph.relationship_count});
        if let Some(distribution) = graph.degree_distribution {
            entry["degreeDistribution"] = json!(distribution);
        }
        entry
    }).collect();
    ok(op, json!({"entries": entries}))
}

fn named(op: &str, request: &Value, graphs: &dyn GraphCatalog) -> Result<Value, Value> {
    let names = if op == "dropGraphs" {
        require_string_vec(op, request, "graphNames")?
    } else {
        let name = require_str(op, request, "graphName")?;
        if op == "graphExists" {
            return Ok(ok(
                op,
                json!({"graphName": name, "exists": graphs.get(name).is_some()}),
            ));
        }
        if op == "graphMemoryUsage" {
            // The original API reports zero usage for a missing graph.
            let (bytes, nodes, relationships) = graphs
                .size_of(name)
                .map(|m| (m.bytes, m.nodes, m.relationships))
                .unwrap_or_default();
            return Ok(ok(
                op,
                json!({"graphName": name, "memoryUsage":format!("{bytes} bytes"),
                "sizeInBytes":bytes, "nodeCount":nodes, "relationshipCount":relationships}),
            ));
        }
        vec![name.to_owned()]
    };
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let strict = request["failIfMissing"].as_bool().unwrap_or(false);
    let dropped = GraphCatalog::drop(graphs, &names, strict)
        .map_err(|e| err(op, "CATALOG_ERROR", e.to_string()))?;
    let entries: Vec<_> = dropped
        .into_iter()
        .map(|g| {
            json!({
                "name": g.name, "nodeCount": g.node_count, "relationshipCount":g.relationship_count
            })
        })
        .collect();
    Ok(ok(op, json!({"dropped": entries})))
}
