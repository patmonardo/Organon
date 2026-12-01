//! Can one Form embed a graph, train a classifier on the embedding, and predict?
//!
//! Two groups of densely linked Nodes come from Dataset tables. A Form names
//! three operators: FastRP in mutate mode, then the classifier's training and
//! prediction. GraphFrame compiles them into one Shell plan and TaskFrame
//! runs it as one job. FastRP's call leaves a graph with an `embedding`
//! property, and the training and prediction calls run on that graph. The
//! graph the Form was given never changes.
//!
//! The Form's report says which Shell call produced the accuracy figure.
//!
//! Run with `cargo run -p gds --example form_pipeline_fastrp`.

use std::collections::HashMap;
use std::sync::Arc;

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use gds::form::{
    ApplicationForm, Context, FormRequest, FormServer, FormShape, FormTerminalDisposition, Morph,
    ProgramSpec, Shape, Specification,
};
use gds::procedures::pipelines::{AnyMap, LocalPipelinesProcedureFacade, PipelinesProcedureFacade};
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph::OriginalNodeId;
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStore};
use gds::types::user::User;
use serde_json::json;

const GRAPH: &str = "fastrp-groups";
const OWNER: &str = "fastrp-lesson";
const PIPELINE: &str = "cluster-from-fastrp";
const MODEL: &str = "fastrp-classifier";
const GROUP_SIZE: usize = 16;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let projection =
        sources()?.collect_graph_store(GraphSnapshotIdentity::new(GRAPH, "lesson", 0))?;
    let given = projection.store();
    let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    graphs.set(GRAPH, Arc::clone(&given));

    // The recipe reads a feature the Form's first call will write.
    let pipelines =
        LocalPipelinesProcedureFacade::for_graph_catalog(User::from(OWNER), Arc::clone(&graphs));
    let classification = pipelines.node_classification();
    classification.create_pipeline(PIPELINE);
    classification.select_features(PIPELINE, json!(["embedding"]));
    classification.add_logistic_regression(PIPELINE, AnyMap::new());
    classification.configure_split(
        PIPELINE,
        serde_json::from_value(json!({"testFraction": 0.25, "validationFolds": 3}))?,
    );

    let program = ProgramSpec::new(
        FormShape::new(
            Shape::default(),
            Context::default(),
            Morph::new(vec![
                "algo.fastrp".into(),
                "procedure.node_classification.train".into(),
                "procedure.node_classification.predict".into(),
            ]),
        ),
        Specification::new("lesson.fastrp-classification".into(), None, HashMap::new()),
        vec![],
        vec![ApplicationForm::organon()],
        vec!["organon".into()],
    );
    let mut request = FormRequest::new(program, OWNER);
    request.default_input = json!({"graphName": GRAPH});
    request.op_inputs = HashMap::from([
        (
            "fastrp".into(),
            json!({
                "mode": "mutate",
                "mutateProperty": "embedding",
                "embeddingDimension": 16,
                "iterationWeights": [1.0, 1.0, 1.0],
                "nodeSelfInfluence": 0.0,
                "randomSeed": 42,
                "concurrency": 1,
            }),
        ),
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
            json!({"modelName": MODEL, "concurrency": 1}),
        ),
    ]);

    let server = FormServer::new();
    let print = server.run(request, Arc::clone(&graphs))?;
    let receipt = print
        .task_job_receipt
        .as_ref()
        .ok_or("the Form returned no Task receipt")?;
    assert!(receipt.succeeded, "{:?}", receipt.error);
    assert_eq!(
        print.run_report.terminal_disposition,
        FormTerminalDisposition::Succeeded
    );

    println!("The Form linked these operations:");
    for operation in &print.linked_form.operations {
        println!("  {:?}", operation.kind);
    }
    println!("\nTaskDaemon job {} reported:", receipt.job_id);
    for line in &receipt.trace {
        println!("  {line}");
    }

    let [training, prediction] = receipt.pipeline_outputs.as_slice() else {
        return Err("expected training and prediction outputs".into());
    };
    let accuracy = training.rows[0]["modelInfo"]["modelInfo"]["metrics"]["ACCURACY"]["test"]
        .as_f64()
        .ok_or("missing held-out accuracy")?;
    let witness = receipt
        .calls
        .iter()
        .find(|call| call.component == training.component)
        .ok_or("no Shell call produced the training output")?;
    println!(
        "\nHeld-out accuracy {accuracy:.3} comes from call {} ({} {}) in job {}.",
        witness.index, witness.component, witness.mode, receipt.job_id
    );

    let predictions = prediction.rows.as_array().ok_or("predictions are rows")?;
    assert_eq!(predictions.len(), given.node_count());
    let graph = given.get_graph();
    let mut correct = 0;
    for row in predictions {
        let original = row["nodeId"].as_i64().ok_or("missing nodeId")?;
        let mapped = graph
            .to_mapped_node_id(OriginalNodeId::new(original))
            .ok_or("unknown Node")?;
        let id = projection
            .dataset_node_id(mapped)
            .ok_or("missing Dataset ID")?;
        if row["predictedClass"].as_i64() == Some(cluster_of(id)) {
            correct += 1;
        }
    }
    println!(
        "{correct} of {} predictions match the Dataset's cluster column.",
        predictions.len()
    );
    assert!(correct * 4 >= predictions.len() * 3);
    assert!(!given.has_node_property("embedding"));
    assert!(!graphs
        .get(GRAPH)
        .ok_or("missing catalog graph")?
        .has_node_property("embedding"));
    println!("The given graph still has no embedding property.");
    Ok(())
}

/// The Dataset's cluster for a Node ID such as `node-17`.
fn cluster_of(id: &str) -> i64 {
    let index: usize = id.trim_start_matches("node-").parse().unwrap_or(0);
    (index / GROUP_SIZE) as i64
}

fn sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
    let ids = (0..2 * GROUP_SIZE)
        .map(|i| format!("node-{i:02}"))
        .collect::<Vec<_>>();
    let clusters = (0..ids.len())
        .map(|i| (i / GROUP_SIZE) as i64)
        .collect::<Vec<_>>();
    let nodes = TableBuilder::new()
        .with_string_column("id", &ids)
        .with_i64_column("cluster", &clusters)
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
