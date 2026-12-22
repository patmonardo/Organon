//! Inline GraphFrame topology. No catalog or persistent graph is opened.
use crate::collections::graphframe::GraphFrame;
use crate::projection::RelationshipType;
use crate::types::graph_store::DatabaseId;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeSet, error::Error};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Program {
    snapshot: Snapshot,
    relationship_types: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    nodes: Vec<u64>,
    relationships: Vec<Edge>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Edge {
    source: u64,
    target: u64,
    #[serde(rename = "type")]
    kind: String,
}

pub(super) fn collect(program: Program) -> Result<Value, Box<dyn Error>> {
    let Program {
        mut snapshot,
        relationship_types,
    } = program;
    if !(1..=256).contains(&snapshot.nodes.len())
        || snapshot.nodes.iter().any(|&id| id > 9_007_199_254_740_991)
        || snapshot.relationships.len() > 2048
        || relationship_types.len() > 64
    {
        return Err("Expected 1–256 safe node IDs, up to 2048 edges and 64 filters".into());
    }
    let requested: BTreeSet<_> = relationship_types.iter().map(|s| s.trim()).collect();
    for edge in &mut snapshot.relationships {
        edge.kind = edge.kind.trim().to_owned();
    }
    let kinds: BTreeSet<_> = snapshot
        .relationships
        .iter()
        .map(|e| e.kind.as_str())
        .collect();
    if kinds
        .union(&requested)
        .any(|s| s.is_empty() || s.encode_utf16().count() > 64)
    {
        return Err("Expected relationship types of length 1–64".into());
    }

    let frame = GraphFrame::from_snapshot("inline", &DatabaseId::new("inline"), &json!(snapshot))?;
    // An empty stream filter means all types. A disjoint selection means no rows.
    let rows = if requested.is_empty() || requested.contains("*") {
        frame.stream_relationships(&[])?
    } else {
        let types: Vec<_> = kinds
            .intersection(&requested)
            .map(|s| RelationshipType::of(*s))
            .collect();
        if types.is_empty() {
            Vec::new()
        } else {
            frame.stream_relationships(&types)?
        }
    };
    Ok(json!({"nodeCount":frame.node_count()?, "rows":rows}))
}
