//! Can Node features rank unseen Links?
//!
//! The Dataset contains observed Links within two groups. We use the
//! undirected projection for prediction and combine a numeric group signal
//! with a FastRP embedding. Eval computes the embedding from the feature
//! split before training the classifier on Links and sampled non-Links.
//!
//! Run with `cargo run -p gds --example proc_pipeline_link_prediction`.

use std::sync::Arc;

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use gds::procedures::pipelines::{
    AnyMap, LocalPipelinesProcedureFacade, PipelineModelStore, PipelinesProcedureFacade,
    RequestScopedDependencies,
};
use gds::procedures::GraphFacade;
use gds::projection::eval::pipeline::PipelineCatalog;
use gds::projection::RelationshipType;
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph::OriginalNodeId;
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStore};
use gds::types::user::User;
use serde_json::{json, Value};

const GRAPH: &str = "observed-links";
const PIPELINE: &str = "missing-links";
const MODEL: &str = "link-model";
const GROUP_SIZE: usize = 12;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let projection =
        sources()?.collect_graph_store(GraphSnapshotIdentity::new(GRAPH, "lesson", 0))?;
    let mut undirected = GraphFacade::new(projection.store())
        .to_undirected()
        .relationship_type("OBSERVED")
        .mutate_relationship_type("KNOWS")
        .concurrency(1)
        .to_store(GRAPH)?;
    undirected.delete_relationships(&RelationshipType::of("OBSERVED"))?;
    let store = Arc::new(undirected);
    let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    graphs.set(GRAPH, Arc::clone(&store));
    let pipelines = Arc::new(PipelineCatalog::new());
    let models = Arc::new(PipelineModelStore::new());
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
    let builder = request();
    let link = builder.link_prediction();
    link.create_pipeline(PIPELINE);
    link.add_node_property(
        PIPELINE,
        "fastRP",
        config(json!({"mutateProperty": "embedding", "embeddingDimension": 8, "randomSeed": 42}))?,
    );
    link.add_feature(
        PIPELINE,
        "HADAMARD",
        config(json!({"nodeProperties": ["groupSignal", "embedding"]}))?,
    );
    link.add_logistic_regression(PIPELINE, config(json!({"maxEpochs": 100}))?);
    link.configure_split(
        PIPELINE,
        config(json!({"testFraction": 0.25, "trainFraction": 0.5, "validationFolds": 3}))?,
    );
    let result = link.train(
        GRAPH,
        config(json!({
            "pipeline": PIPELINE,
            "modelName": MODEL,
            "targetRelationshipType": "KNOWS",
            "randomSeed": 42,
            "concurrency": 1,
        }))?,
    );
    let metric = &result[0].base.model_info["modelInfo"]["metrics"]["AUCPR"];
    println!("Held-out AUCPR: {}", metric["test"]);

    let rows = request().link_prediction().stream(
        GRAPH,
        config(json!({"modelName": MODEL, "topN": 8, "concurrency": 1}))?,
    );
    let graph = store.get_graph();
    for row in &rows {
        let source = graph
            .to_mapped_node_id(OriginalNodeId::new(row.node1))
            .ok_or("unknown source")?;
        let target = graph
            .to_mapped_node_id(OriginalNodeId::new(row.node2))
            .ok_or("unknown target")?;
        assert!(!graph.exists(source, target) && !graph.exists(target, source));
        let a = projection
            .dataset_node_id(source)
            .ok_or("missing Dataset source")?;
        let b = projection
            .dataset_node_id(target)
            .ok_or("missing Dataset target")?;
        println!("{a} ↔ {b}  {:.3}", row.probability);
    }
    assert_eq!(rows.len(), 8);
    assert!(!graphs.get(GRAPH).unwrap().has_node_property("embedding"));
    Ok(())
}

fn sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
    let ids = (0..2 * GROUP_SIZE)
        .map(|i| format!("node-{i:02}"))
        .collect::<Vec<_>>();
    let signal = (0..ids.len())
        .map(|i| if i < GROUP_SIZE { -1.0 } else { 1.0 })
        .collect::<Vec<_>>();
    let nodes = TableBuilder::new()
        .with_string_column("id", &ids)
        .with_f64_column("groupSignal", &signal)
        .build()?;
    let mut link_ids = Vec::new();
    let mut sources = Vec::new();
    let mut targets = Vec::new();
    for (source, id) in ids.iter().enumerate() {
        let group_start = source / GROUP_SIZE * GROUP_SIZE;
        for offset in [1, 2] {
            let target = group_start + (source + offset) % GROUP_SIZE;
            link_ids.push(format!("{source}-{target}"));
            sources.push(id.clone());
            targets.push(ids[target].clone());
        }
    }
    let kinds = vec!["OBSERVED".to_owned(); link_ids.len()];
    let links = TableBuilder::new()
        .with_string_column("id", &link_ids)
        .with_string_column("source", &sources)
        .with_string_column("target", &targets)
        .with_string_column("kind", &kinds)
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    ))
}

fn config(value: Value) -> serde_json::Result<AnyMap> {
    serde_json::from_value(value)
}
