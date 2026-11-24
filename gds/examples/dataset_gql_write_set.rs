//! Apply FlowQuery write batches to in-memory Polars graph Frames, then query.
//! cargo run -p gds --example dataset_gql_write_set
use gds::collections::dataframe::GDSDataFrame;
use gds::collections::dataset::base_frame::{
    kg::KnowledgeGraph, statement::Statement, write_set::WriteSet,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use gds::gql_return;
use serde_json::json;

fn query(graph: &KnowledgeGraph) -> Result<GDSDataFrame, Box<dyn std::error::Error>> {
    let query = matching(
        node("m").with_label("Model"),
        [outgoing("r", node("f").with_label("Feature")).with_type("USES")],
    );
    let query = gql_return!(query; m.name as model, r.note as note, f.name as feature);
    Ok(Statement::new(query, graph.sources()).run(None, None)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    assert_eq!(result.row_count(), 1);
    println!("MATCH / RETURN:\n{}", result.dataframe());

    let mut updates = WriteSet::default();
    updates.add(json!({"op":"setProperties", "target":model_id, "label":"Model", "properties":{"name":"revised tagger"}}))?;
    updates.add(json!({"op":"setProperties", "target":link_id, "type":"USES", "properties":{"note":"revised"}}))?;
    updates.apply_to(&mut graph)?;
    let result = query(&graph)?;
    assert_eq!(
        result.get_column("model")?.str()?.get(0),
        Some("revised tagger")
    );
    println!("UPDATE batch / MATCH:\n{}", result.dataframe());

    let mut refused = WriteSet::default();
    refused.add(json!({"op":"deleteNode", "target":model_id}))?;
    assert!(refused.apply_to(&mut graph).is_err());
    assert_eq!(graph.nodes().row_count(), 2);
    println!("Deleting the Model alone is refused: its USES link still exists.");

    let mut deletes = WriteSet::default();
    deletes.add(json!({"op":"deleteRelationship", "target":link_id, "type":"USES"}))?;
    deletes.add(json!({"op":"deleteNode", "target":model_id}))?;
    deletes.apply_to(&mut graph)?;
    assert_eq!(query(&graph)?.row_count(), 0);
    println!(
        "DELETE batch: {} node, {} links remain",
        graph.nodes().row_count(),
        graph.links().row_count()
    );
    println!("All changes were applied in RAM. Saving Frames remains an explicit step.");
    Ok(())
}
