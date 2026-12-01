//! What does the Form Server keep about a run?
//!
//! Run a Form that ranks and partitions a graph. The server records the run
//! under its own id: the graph contract GraphFrame determined, the TaskFrame
//! and job that ran it, the evidence the run gathered and the judgment of its
//! return. The record can be read back by id after the request is gone. A
//! command to cancel the returned run is answered, and refused, by receipt.
//!
//! Run with `cargo run -p gds --example form_run_report`.

use std::collections::HashMap;
use std::sync::Arc;

use gds::form::{
    ApplicationForm, Context, FormControlCommand, FormRequest, FormServer, FormShape,
    FormTerminalDisposition, Morph, OrganicUnityStatus, ProgramSpec, Shape, Specification,
};
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph_store::DefaultGraphStore;
use gds::types::random::{RandomGraphConfig, RandomRelationshipConfig};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    graphs.set(
        "citations",
        Arc::new(DefaultGraphStore::random(&RandomGraphConfig {
            seed: Some(7),
            node_count: 40,
            relationships: vec![RandomRelationshipConfig::new("CITES", 0.15)],
            ..RandomGraphConfig::default()
        })?),
    );

    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec!["algo.pagerank".into(), "algo.wcc".into()]),
        ),
        Specification::new("lesson.run-report".into(), None, HashMap::new()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".into()],
    );
    let mut request = FormRequest::new(program, "report-lesson");
    request.default_input = json!({"graphName": "citations"});
    request.op_inputs = HashMap::from([
        ("pagerank".into(), json!({"max_iterations": 20})),
        ("wcc".into(), json!({"mode": "stats"})),
    ]);

    let server = FormServer::new();
    let print = server.run(request, graphs)?;
    let run_id = print.run_report.run_id.clone();

    let report = server
        .inspect_run_report(&run_id)
        .ok_or("the server lost the run")?;
    assert_eq!(report, print.run_report);
    assert_eq!(
        report.terminal_disposition,
        FormTerminalDisposition::Succeeded
    );
    println!("{}", report.summary);
    println!("  graph contract: {}", report.graph_contracts.join(", "));
    println!("  TaskFrame:      {}", report.task_frames.join(", "));
    println!("  task job:       {}", report.task_jobs.join(", "));
    println!("  evidence:");
    for record in &report.evidence_records {
        println!(
            "    {:<26} {:?}/{:?} {}",
            record.kind, record.authority, record.status, record.reference
        );
    }
    let judgment = report
        .return_judgment
        .as_ref()
        .ok_or("an Organon Form judges its return")?;
    assert!(judgment.satisfied);
    println!("  return: {}", judgment.rationale);
    assert_eq!(print.organic_unity.status, OrganicUnityStatus::Coherent);

    let receipt = server.control_run(&run_id, FormControlCommand::Cancel)?;
    assert!(!receipt.accepted);
    println!(
        "\nCancel {}: accepted={}, {:?} → {:?}. {}",
        receipt.run_id.as_str(),
        receipt.accepted,
        receipt.previous_state,
        receipt.current_state,
        receipt.message
    );
    Ok(())
}
