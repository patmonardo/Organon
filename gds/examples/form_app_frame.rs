//! Inspect a Contact Form before handing its graph work to TaskDaemon.
//! Run with `cargo run -p gds --example form_app_frame`.

use std::sync::Arc;

use gds::form::{
    ApplicationForm, FormRequest, FormServer, FormShape, Morph, ProgramSpec, Specification,
};
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph_store::DefaultGraphStore;
use gds::types::random::RandomGraphConfig;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = FormServer::new();
    let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    let contact = ApplicationForm::new(
        "Contact".into(),
        "contacts".into(),
        vec!["email: string".into()],
        vec![],
        Default::default(),
    );
    let mut program = ProgramSpec::new(
        FormShape {
            morph: Morph::new(vec!["form.return".into()]),
            ..Default::default()
        },
        Specification::new("form.program".into(), None, Default::default()),
        vec![Specification::new(
            "MVC".into(),
            Some("1".into()),
            Default::default(),
        )],
        vec![contact],
        vec!["Contact".into()],
    )
    .with_logic("MVC");

    let plain = server.prepare(
        FormRequest::new(program.clone(), "astra"),
        Arc::clone(&catalog),
    )?;
    assert!(plain.app_frame().task_frame().is_none());
    println!(
        "Contact selected {} and requested no graph work.",
        plain.logic_binding().unwrap().name
    );
    assert!(plain.run()?.ok);
    assert!(server.task_daemon().jobs().is_empty());

    // Add one operator to the same Form. The store here is a synthetic
    // contact graph. MVC identifies the SDSL and does no field validation yet.
    let contacts = DefaultGraphStore::random(&RandomGraphConfig::seeded(84))?;
    catalog.set("contacts", Arc::new(contacts));
    program
        .form
        .morph
        .patterns
        .insert(0, "algo.pagerank".into());
    let mut request = FormRequest::new(program, "astra");
    request.default_input = json!({"graphName": "contacts"});
    let prepared = server.prepare(request, catalog)?;
    let run_id = prepared.evaluation().vm_lifecycle.run_id.clone();
    let frame = prepared.app_frame();
    let intent = frame.graph_intent().ok_or("expected graph work")?;
    let task = frame.task_frame().ok_or("expected a TaskFrame")?;
    assert!(std::ptr::eq(intent, task.program()));
    println!(
        "FormServer prepared the Form for {run_id} under {}.",
        prepared.logic_binding().unwrap().name
    );
    println!(
        "  GraphFrame determined the intent for {}.",
        intent.program().calls()[0].component().name()
    );
    println!(
        "  TaskFrame uses that intent across {} stages. TaskDaemon has no jobs yet.",
        task.workflow().frames().len()
    );
    assert!(server.task_daemon().jobs().is_empty());

    let print = prepared.run()?;
    assert_eq!(print.run_report.run_id.as_str(), run_id);
    let receipt = print.task_job_receipt.ok_or("expected a job receipt")?;
    println!("  TaskDaemon job {} {}.", receipt.job_id, receipt.state);
    println!(
        "  FormServer recorded {:?} for {run_id}.",
        print.run_report.terminal_disposition
    );
    assert!(print.ok);
    assert_eq!(server.task_daemon().jobs().len(), 1);
    Ok(())
}
