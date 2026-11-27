//! Can Link structure help predict a numeric Node property?
//!
//! The fixture gives both groups the same range of `input` values and adds
//! a different offset to the target in each group. The regression reads
//! both the scalar input and the FastRP vector. A new prediction request
//! uses the fitted model on the same graph with its target column removed.
//!
//! Run with `cargo run -p gds --example proc_pipeline_node_regression`.

use std::sync::Arc;

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use gds::procedures::pipelines::{
    AnyMap, LocalPipelinesProcedureFacade, PipelineModelStore, PipelinesProcedureFacade,
    RequestScopedDependencies,
};
use gds::projection::eval::pipeline::PipelineCatalog;
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph::OriginalNodeId;
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStore};
use gds::types::user::User;
use serde_json::{json, Value};

const GROUP_SIZE: usize = 24;
const PIPELINE: &str = "value-from-links";
const MODEL: &str = "value-model";
const TARGET: &str = "observedValue";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let projected =
        graph_sources()?.collect_graph_store(GraphSnapshotIdentity::new("groups", "lesson", 0))?;
    let original = projected.store();
    let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    let pipelines = Arc::new(PipelineCatalog::new());
    let models = Arc::new(PipelineModelStore::new());
    graphs.set("train", Arc::clone(&original));

    let request = || {
        LocalPipelinesProcedureFacade::new(
            RequestScopedDependencies::with_runtime_dependencies(
                User::from("alice"),
                Arc::clone(&graphs),
                Arc::clone(&models),
            ),
            Arc::clone(&pipelines),
        )
    };
    let build = request();
    let regression = build.node_regression();
    regression.create_pipeline(PIPELINE);
    regression.add_node_property(
        PIPELINE,
        "gds.fastrp.mutate",
        config(json!({
            "mutateProperty": "embedding",
            "embeddingDimension": 16,
            "nodeSelfInfluence": 0.0,
            "iterationWeights": [1.0, 1.0, 1.0],
            "randomSeed": 42,
        }))?,
    );
    regression.select_features(PIPELINE, json!(["input", "embedding"]));
    regression.add_linear_regression(
        PIPELINE,
        config(json!({
            "penalty": 0.0,
            "maxEpochs": 500,
            "learningRate": 0.05,
        }))?,
    );
    regression.configure_split(
        PIPELINE,
        config(json!({
            "testFraction": 0.25,
            "validationFolds": 3,
        }))?,
    );

    let trained = regression.train(
        "train",
        config(json!({
            "pipeline": PIPELINE,
            "modelName": MODEL,
            "targetProperty": TARGET,
            "metrics": ["ROOT_MEAN_SQUARED_ERROR"],
            "randomSeed": 42,
            "concurrency": 1,
        }))?,
    );
    let rmse = trained
        .first()
        .and_then(|result| result.base.model_info.get("modelInfo"))
        .and_then(|info| info["metrics"]["ROOT_MEAN_SQUARED_ERROR"]["test"].as_f64())
        .ok_or("missing held-out RMSE")?;
    println!("Held-out RMSE on this graph: {rmse:.4}");

    let mut scoring = original.as_ref().clone();
    scoring.remove_node_property(TARGET)?;
    assert!(!scoring.has_node_property(TARGET));
    graphs.set("score", Arc::new(scoring));
    let prediction = request();
    let rows = prediction.node_regression().stream(
        "score",
        config(json!({
            "modelName": MODEL,
            "concurrency": 1,
        }))?,
    );
    assert_eq!(rows.len(), original.node_count());
    assert!(rows.iter().all(|row| row.predicted_value.is_finite()));
    assert!(!graphs.get("train").unwrap().has_node_property("embedding"));
    assert!(!graphs.get("score").unwrap().has_node_property("embedding"));

    let graph = original.get_graph();
    println!(
        "A fresh request scored {} nodes without the target property.",
        rows.len()
    );
    for row in rows.iter().step_by(GROUP_SIZE) {
        let mapped = graph
            .to_mapped_node_id(OriginalNodeId::new(row.node_id))
            .ok_or("missing mapped ID")?;
        let id = projected
            .dataset_node_id(mapped)
            .ok_or("missing Dataset ID")?;
        println!("{id} → {:.3}", row.predicted_value);
    }
    Ok(())
}

fn graph_sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
    let ids = (0..2 * GROUP_SIZE)
        .map(|i| format!("node-{i:02}"))
        .collect::<Vec<_>>();
    let inputs = (0..ids.len())
        .map(|i| (i % GROUP_SIZE) as f64 / (GROUP_SIZE - 1) as f64)
        .collect::<Vec<_>>();
    let targets = inputs
        .iter()
        .enumerate()
        .map(|(i, x)| 3.0 + 4.0 * x + 8.0 * (i / GROUP_SIZE) as f64)
        .collect::<Vec<_>>();
    let nodes = TableBuilder::new()
        .with_string_column("id", &ids)
        .with_f64_column("input", &inputs)
        .with_f64_column(TARGET, &targets)
        .build()?;

    let mut link_ids = Vec::new();
    let mut sources = Vec::new();
    let mut targets = Vec::new();
    for (source, id) in ids.iter().enumerate() {
        let group_start = source / GROUP_SIZE * GROUP_SIZE;
        for offset in 1..GROUP_SIZE {
            let target = group_start + (source + offset) % GROUP_SIZE;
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
