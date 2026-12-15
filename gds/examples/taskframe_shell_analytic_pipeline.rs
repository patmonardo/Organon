//! How does a Form run a synthetic GML pipeline?
//!
//! The historic example name refers to graph analytics. Here the Form asks
//! for prediction first. Its model dependency determines execution order.
//!
//! The Dataset provides Node identities and the observed class. The native
//! Procedure builds a recipe with FastRP and logistic regression. A Form
//! then binds that recipe to a graph through GraphFrame. TaskFrame gives
//! the work to TaskDaemon, and Shell calls the existing train and stream
//! Procedures. With the graph absent, runtime preparation refuses the same
//! request. With the graph available, the Form judges the returned evidence.
//! The Agent workflow exercises conceptual validity through these two checks
//! and empirical adequacy through held-out labels on the Dataset fixture.
//!
//! Run with `cargo run -p gds --example taskframe_shell_analytic_pipeline`.

use std::collections::HashMap;
use std::sync::Arc;

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use gds::form::{
    ApplicationForm, Context, FormRequest, FormServer, FormServerError, FormShape,
    FormTerminalDisposition, Morph, ProgramSpec, Shape, Specification,
};
use gds::procedures::pipelines::{
    AnyMap, LocalPipelinesProcedureFacade, NodeClassificationStreamResult, PipelinesProcedureFacade,
};
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph::OriginalNodeId;
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStore};
use gds::types::user::User;
use serde_json::{json, Value};

const GRAPH: &str = "analytic-groups";
const PIPELINE: &str = "cluster-by-links";
const MODEL: &str = "analytic-classifier";
const OWNER: &str = "analytic-lesson";
const GROUP_SIZE: usize = 12;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let projection =
        sources()?.collect_graph_store(GraphSnapshotIdentity::new(GRAPH, "lesson", 0))?;
    let store = projection.store();
    let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    graphs.set(GRAPH, Arc::clone(&store));
    println!(
        "Dataset projected {} Nodes and {} Links.",
        store.node_count(),
        store.relationship_count()
    );

    let builder =
        LocalPipelinesProcedureFacade::for_graph_catalog(User::from(OWNER), Arc::clone(&graphs));
    let classification = builder.node_classification();
    classification.create_pipeline(PIPELINE);
    classification.add_node_property(
        PIPELINE,
        "fastRP",
        config(json!({
            "mutateProperty": "embedding",
            "embeddingDimension": 16,
            "nodeSelfInfluence": 0.0,
            "iterationWeights": [1.0, 1.0, 1.0],
            "randomSeed": 42,
        }))?,
    );
    classification.select_features(PIPELINE, json!(["embedding"]));
    classification.add_logistic_regression(PIPELINE, AnyMap::new());
    classification.configure_split(
        PIPELINE,
        config(json!({"testFraction": 0.25, "validationFolds": 3}))?,
    );
    println!("Procedure registered {PIPELINE} with FastRP as its feature step.");

    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec![
                "procedure.node_classification.predict".into(),
                "procedure.node_classification.train".into(),
            ]),
        ),
        Specification::new("analytic.node-classification".into(), None, HashMap::new()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".into()],
    );
    let mut request = FormRequest::new(program, OWNER);
    request.default_input = json!({"graphName": GRAPH, "concurrency": 1});
    request.op_inputs = HashMap::from([
        (
            "node_classification.train".into(),
            json!({
                "pipeline": PIPELINE,
                "modelName": MODEL,
                "targetProperty": "cluster",
                "metrics": ["ACCURACY"],
                "randomSeed": 42,
                "concurrency": 1,
            }),
        ),
        (
            "node_classification.predict".into(),
            json!({
                "modelName": MODEL,
                "includePredictedProbabilities": true,
                "concurrency": 1,
            }),
        ),
    ]);

    let form_server = FormServer::new();
    println!("\n1. Can the Form act without its graph?");
    let empty_catalog = Arc::new(InMemoryGraphCatalog::new());
    match form_server.run(request.clone(), empty_catalog) {
        Err(FormServerError::Runtime(reason))
            if reason.contains(&format!("graph `{GRAPH}` was not found for FormVM")) =>
        {
            println!("  Runtime preparation refused the request. {reason}");
        }
        Err(error) => return Err(error.into()),
        Ok(_) => return Err("Form accepted a request with an absent graph".into()),
    }

    println!("\n2. Run the same Form with its graph available.");
    let returned = form_server.run(request, Arc::clone(&graphs))?;
    let task = returned
        .task_job_receipt
        .as_ref()
        .ok_or("Form returned no Task receipt")?;
    if !task.succeeded {
        return Err(format!("Task {} {}: {:?}", task.job_id, task.state, task.error).into());
    }
    assert_eq!(task.owner, OWNER);
    assert_eq!(task.calls.len(), 2);
    assert_eq!(
        returned.run_report.terminal_disposition,
        FormTerminalDisposition::Succeeded
    );
    let return_judgment = returned
        .run_report
        .return_judgment
        .as_ref()
        .ok_or("missing Form return judgment")?;
    assert!(return_judgment.satisfied);
    assert_eq!(returned.apply.executed.len(), 2);
    let graph_plan = returned
        .run_report
        .graph_plans
        .first()
        .ok_or("missing graph plan")?;
    let task_frame = returned
        .run_report
        .task_frames
        .first()
        .ok_or("missing TaskFrame")?;
    assert!(form_server
        .inspect_run_report(&returned.run_report.run_id)
        .is_some());

    println!("GraphFrame determined {graph_plan}.");
    println!("TaskFrame constituted {task_frame}.");
    println!(
        "TaskDaemon returned job {} with state {}.",
        task.job_id, task.state
    );
    println!("\n3. Does the returned evidence satisfy the Form?");
    let return_contract = returned
        .run_report
        .return_contract
        .as_ref()
        .ok_or("missing Form return contract")?;
    println!(
        "  Required evidence kinds: {}",
        return_contract.evidence.required_kinds.join(", ")
    );
    println!("  {}", return_judgment.rationale);
    let ledger = form_server
        .task_daemon()
        .status(&task.job_id.clone().into())
        .ok_or("missing TaskDaemon ledger")?;
    let calls = ledger.calls();
    assert_eq!(
        calls.iter().map(|call| call.index).collect::<Vec<_>>(),
        [1, 0]
    );
    println!("  The Form requests prediction first. TaskDaemon executed in dependency order.");
    for call in &calls {
        println!(
            "  call {} {} {}: {}",
            call.index,
            call.component,
            call.mode,
            call.outcome.as_str()
        );
    }

    let [prediction, training] = task.pipeline_outputs.as_slice() else {
        return Err("expected training and prediction outputs".into());
    };
    assert_eq!(training.component, "node_classification.train");
    assert_eq!(prediction.component, "node_classification.predict");
    let accuracy = training.rows[0]["modelInfo"]["modelInfo"]["metrics"]["ACCURACY"]["test"]
        .as_f64()
        .ok_or("missing held-out accuracy")?;
    let rows: Vec<NodeClassificationStreamResult> =
        serde_json::from_value(prediction.rows.clone())?;
    assert_eq!(rows.len(), store.node_count());
    let graph = store.get_graph();
    println!(
        "Shell returned {} predictions. Held-out accuracy on this fixture was {accuracy:.3}.",
        rows.len()
    );
    for row in rows.iter().step_by(GROUP_SIZE) {
        let mapped = graph
            .to_mapped_node_id(OriginalNodeId::new(row.node_id))
            .ok_or("missing mapped Node ID")?;
        let id = projection
            .dataset_node_id(mapped)
            .ok_or("missing Dataset Node ID")?;
        println!(
            "  {id} → class {} {:?}",
            row.predicted_class, row.predicted_probabilities
        );
    }
    assert!(!graphs
        .get(GRAPH)
        .ok_or("missing catalog graph")?
        .has_node_property("embedding"));
    Ok(())
}

fn sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
    let ids = (0..2 * GROUP_SIZE)
        .map(|i| format!("node-{i:02}"))
        .collect::<Vec<_>>();
    let classes = (0..ids.len())
        .map(|i| (i / GROUP_SIZE) as i64)
        .collect::<Vec<_>>();
    let nodes = TableBuilder::new()
        .with_string_column("id", &ids)
        .with_i64_column("cluster", &classes)
        .build()?;
    let mut link_ids = Vec::new();
    let mut sources = Vec::new();
    let mut targets = Vec::new();
    for (source, id) in ids.iter().enumerate() {
        let start = source / GROUP_SIZE * GROUP_SIZE;
        for offset in 1..GROUP_SIZE {
            let target = start + (source + offset) % GROUP_SIZE;
            link_ids.push(format!("{source}-{target}"));
            sources.push(id.clone());
            targets.push(ids[target].clone());
        }
    }
    let links = TableBuilder::new()
        .with_string_column("id", &link_ids)
        .with_string_column("source", &sources)
        .with_string_column("target", &targets)
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    ))
}

fn config(value: Value) -> serde_json::Result<AnyMap> {
    serde_json::from_value(value)
}
