//! Kernel / Agent study of conceptual validity. Prepare the actual Doctrine
//! Form and inspect its AppFrame. Only an explicit fit executes the Plan.
use gds::form::{
    ApplicationForm, Context, FormRequest, FormServer, FormShape, Morph, ProgramSpec, Shape,
    Specification,
};
use gds::types::{
    catalog::{GraphCatalog, InMemoryGraphCatalog},
    graph_store::DefaultGraphStore,
    random::RandomGraphConfig,
};
use serde_json::{json, Value};
use std::sync::Arc;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MODEL: &str = include_str!("../../Doctrine/DATASET/model.json");

fn run(model: Value, fit: bool) -> Result<Value> {
    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec!["shell.analytics.sml".into()]),
        ),
        Specification::new("frame.analysis".into(), None, Default::default()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".into()],
    );
    let mut request = FormRequest::new(program, "reader");
    request.default_input = json!({"graphName":"doctrine"});
    request
        .op_inputs
        .insert("analytics.sml".into(), json!({"model":model}));
    // FormServer requires a graph binding. SML reads only model.values.
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    catalog.set(
        "doctrine",
        Arc::new(DefaultGraphStore::random(&RandomGraphConfig {
            node_count: 1,
            seed: Some(1),
            relationships: vec![],
            ..Default::default()
        })?),
    );
    let server = FormServer::new();
    let app = server.prepare(request, catalog)?;
    let review = app
        .graph_intent()
        .ok_or("missing graph intent")?
        .pipeline_graph()
        .model_review()
        .ok_or("missing SML review")?;
    let mut response = json!({"model":model,"review":review});
    if fit {
        let (print, _) = app.run_with_dataset()?;
        let job = print.task_job_receipt.ok_or("missing receipt")?;
        if !job.succeeded {
            return Err(format!("Fit failed: {:?}", job.error).into());
        }
        response["receipt"] = job
            .pipeline_outputs
            .first()
            .ok_or("missing SML output")?
            .rows["result"]
            .clone();
    }
    Ok(response)
}

mod design;
#[path = "../dataset_mvc/form_target.rs"]
mod form_target;
mod nlp;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, dir] if flag == "--generate" => {
            design::Design::parse(&std::fs::read_to_string("doctrine.gdsl")?)?.build(dir, true)
        }
        [flag] if flag == "--verify-installed" => {
            form_target::verify_installed(std::path::Path::new("."), "Doctrine.Application")
        }
        [flag] if flag == "--check" => {
            design::Design::parse(&std::fs::read_to_string("doctrine.gdsl")?)?.build(".", false)
        }
        [op] if op == "analyze" => {
            let input = serde_json::from_reader(std::io::stdin().lock())?;
            println!("{}", design::analyze(input)?);
            Ok(())
        }
        [op, sort] if matches!(op.as_str(), "review" | "fit") => {
            println!("{}", design::evaluate(sort, op == "fit")?);
            Ok(())
        }
        _ => Err("Expected --generate NEW_DIRECTORY, --check, --verify-installed, review SORT, fit SORT or analyze".into()),
    }
}
