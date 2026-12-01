//! When does a Form refuse to run?
//!
//! A Form is checked before any of its work starts. It is refused when the
//! graph it names is absent, when an operator names no Shell Component, when
//! an operator asks for a mode its Component's spec does not declare, and
//! when an operator names a mode that does not exist. Each refusal says
//! which part of the Form was at fault.
//!
//! Run with `cargo run -p gds --example form_refusals`.

use std::collections::HashMap;
use std::sync::Arc;

use gds::form::{
    ApplicationForm, Context, FormRequest, FormServer, FormServerError, FormShape, Morph,
    ProgramSpec, Shape, Specification,
};
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph_store::DefaultGraphStore;
use gds::types::random::RandomGraphConfig;
use serde_json::{json, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    graphs.set(
        "present",
        Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(3))?),
    );
    let server = FormServer::new();
    let refuse = |label: &str, patterns: &[&str], graph: &str, inputs: Value| {
        let mut request = FormRequest::new(program(patterns), "refusal-lesson");
        request.default_input = json!({"graphName": graph});
        request.op_inputs = serde_json::from_value::<HashMap<String, Value>>(inputs)
            .expect("op inputs are an object");
        match server.run(request, Arc::clone(&graphs)) {
            Err(FormServerError::Runtime(reason)) => {
                println!("{label}\n  {reason}\n");
                Ok(reason)
            }
            Err(error) => Err(format!("{label}: unexpected error {error}")),
            Ok(_) => Err(format!("{label}: the Form ran")),
        }
    };

    let reason = refuse(
        "1. The Form names a graph that is not in the catalog.",
        &["algo.pagerank"],
        "absent",
        json!({}),
    )?;
    assert!(reason.contains("graph `absent` was not found"));

    let reason = refuse(
        "2. An operator names no Shell Component.",
        &["algo.pagerank", "algo.no_such_algorithm"],
        "present",
        json!({}),
    )?;
    assert!(reason.contains("unknown Shell Component `no_such_algorithm`"));

    let reason = refuse(
        "3. An operator asks for a mode its spec does not declare.",
        &["algo.pagerank"],
        "present",
        json!({"pagerank": {"mode": "train"}}),
    )?;
    assert!(reason.contains("does not support mode `train`"));

    let reason = refuse(
        "4. An operator names a mode that does not exist.",
        &["algo.pagerank"],
        "present",
        json!({"pagerank": {"mode": "fast"}}),
    )?;
    assert!(reason.contains("unknown mode `fast`"));
    Ok(())
}

fn program(patterns: &[&str]) -> ProgramSpec {
    ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(patterns.iter().map(|pattern| pattern.to_string()).collect()),
        ),
        Specification::new("lesson.refusals".into(), None, HashMap::new()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".into()],
    )
}
