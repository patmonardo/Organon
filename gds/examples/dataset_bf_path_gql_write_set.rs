//! Apply FlowQuery write batches to in-memory Polars graph Frames, then query.
//!
//! Question: What changes in RAM, and what survives on disk?
//! A write batch changes the live graph. A separately saved pair of tables records that state for later inspection.
//! cargo run -p gds --example dataset_bf_path_gql_write_set
use gds::collections::dataframe::GDSDataFrame;
use gds::collections::dataset::base_frame::{
    kg::KnowledgeGraph, statement::Statement, write_set::WriteSet,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use gds::collections::io::parquet;
use gds::gql_return;
use serde_json::json;
use std::path::Path;

fn query(graph: &KnowledgeGraph) -> Result<GDSDataFrame, Box<dyn std::error::Error>> {
    let query = matching(
        node("m").with_label("Model"),
        [outgoing("r", node("f").with_label("Feature")).with_type("USES")],
    );
    let query = gql_return!(query; m.name as model, r.note as note, f.name as feature);
    Ok(Statement::new(query, graph.sources()).run(None, None)?)
}

fn save_snapshot(
    graph: &KnowledgeGraph,
    directory: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir(directory)?;
    parquet::write_table(&directory.join("nodes.parquet"), graph.nodes())?;
    parquet::write_table(&directory.join("links.parquet"), graph.links())?;
    Ok(())
}

fn reopen(directory: &Path) -> Result<KnowledgeGraph, Box<dyn std::error::Error>> {
    Ok(KnowledgeGraph::new(
        parquet::read_table(&directory.join("nodes.parquet"))?,
        parquet::read_table(&directory.join("links.parquet"))?,
    )?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What changes in RAM, and what survives on disk?\n");

    let directory =
        std::env::temp_dir().join(format!("organon-gql-snapshots-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&directory)?;
    let mut graph = KnowledgeGraph::empty()?;
    let mut writes = WriteSet::default();
    let model = writes.new_ref();
    let feature = writes.new_ref();
    let link = writes.new_ref();
    writes.add(json!({
        "op": "createNode", "ref": model,
        "labels": ["Model"], "properties": {"name": "tagger"}
    }))?;
    writes.add(json!({
        "op": "createNode", "ref": feature,
        "labels": ["Feature"], "properties": {"name": "pos"}
    }))?;
    writes.add(json!({
        "op": "createRelationship", "ref": link,
        "type": "USES", "start": model, "end": feature, "properties": {"note": "initial"}
    }))?;
    let created = writes.apply_to(&mut graph)?;
    let model_id = created.ids[&model].as_str().ok_or("missing Model ID")?;
    let link_id = created.ids[&link].as_str().ok_or("missing Link ID")?;
    println!(
        "CREATE batch: {} nodes, {} link",
        graph.nodes().row_count(),
        graph.links().row_count()
    );
    let result = query(&graph)?;
    save_snapshot(&graph, &directory.join("created"))?;
    println!("MATCH / RETURN:\n{}", result.dataframe());

    let mut updates = WriteSet::default();
    updates.add(json!({"op":"setProperties", "target":model_id, "label":"Model", "properties":{"name":"revised tagger"}}))?;
    updates.add(json!({"op":"setProperties", "target":link_id, "type":"USES", "properties":{"note":"revised"}}))?;
    updates.apply_to(&mut graph)?;
    let result = query(&graph)?;
    save_snapshot(&graph, &directory.join("updated"))?;
    println!("UPDATE batch / MATCH:\n{}", result.dataframe());

    let mut refused = WriteSet::default();
    refused.add(json!({"op":"deleteNode", "target":model_id}))?;
    match refused.apply_to(&mut graph) {
        Err(error) => {
            println!("Deleting the Model alone is refused because its Link remains: {error}")
        }
        Ok(_) => return Err("expected the dangling Link to prevent deletion".into()),
    }
    println!("Read after refusal:\n{}", query(&graph)?.dataframe());

    let mut deletes = WriteSet::default();
    deletes.add(json!({"op":"deleteRelationship", "target":link_id, "type":"USES"}))?;
    deletes.add(json!({"op":"deleteNode", "target":model_id}))?;
    deletes.apply_to(&mut graph)?;
    println!("DELETE / MATCH in RAM:\n{}", query(&graph)?.dataframe());
    save_snapshot(&graph, &directory.join("deleted"))?;
    println!(
        "DELETE batch: {} node, {} links remain",
        graph.nodes().row_count(),
        graph.links().row_count()
    );
    drop(graph);
    for snapshot in ["created", "updated", "deleted"] {
        let saved = reopen(&directory.join(snapshot))?;
        println!(
            "Reopened {snapshot} snapshot:\n{}",
            query(&saved)?.dataframe()
        );
    }
    println!("Saved tables under {}", directory.display());
    println!("These are analytical snapshots. Each pair is saved explicitly, without a database transaction.");
    println!("For Component-owned records and stage continuity, see dataset_mf_gql_saved.");
    Ok(())
}
