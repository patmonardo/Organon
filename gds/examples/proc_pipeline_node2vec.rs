//! Can a classifier use the neighborhoods that Node2Vec learns from walks?
//!
//! Project two densely connected groups from Dataset Node and Link tables. Fit Node2Vec once
//! on that graph and attach its vectors to an in-memory snapshot. Train and
//! predict on that snapshot so the classifier sees the same vector coordinates.
//! The holdout withholds cluster labels from the classifier within this graph.
//!
//! Run with `cargo run -p gds --example proc_pipeline_node2vec`.

use std::collections::HashSet;
use std::sync::Arc;

use gds::collections::backends::vec::VecDoubleArray;
use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use gds::procedures::pipelines::{
    AnyMap, LocalPipelinesProcedureFacade, PipelinesProcedureFacade, RequestScopedDependencies,
};
use gds::procedures::GraphFacade;
use gds::projection::eval::pipeline::PipelineCatalog;
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph::{MappedNodeId, OriginalNodeId};
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStore};
use gds::types::properties::node::DefaultDoubleArrayNodePropertyValues;
use gds::types::user::User;
use serde_json::json;

const GROUP_SIZE: usize = 24;
const GRAPH: &str = "walk-graph";
const EMBEDDING: &str = "walkEmbedding";
const PIPELINE: &str = "cluster-from-walks";
const MODEL: &str = "walk-classifier";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let projection =
        graph_sources()?.collect_graph_store(GraphSnapshotIdentity::new(GRAPH, "lesson", 0))?;
    let original = projection.store();

    // p and q bias the walk corpus. The classifier's cluster labels play no part here.
    let learned = GraphFacade::new(Arc::clone(&original))
        .node2vec()
        .return_factor(1.0)
        .in_out_factor(2.0)
        .walks_per_node(12)
        .walk_length(24)
        .window_size(5)
        .positive_sampling_factor(0.05)
        .embedding_dimension(16)
        .iterations(6)
        .concurrency(1)
        .random_seed(Some(42))
        .run()?;
    assert_eq!(learned.embeddings.len(), original.node_count());
    assert!(learned.embeddings.iter().all(|row| {
        row.len() == learned.embedding_dimension && row.iter().all(|value| value.is_finite())
    }));
    assert!(learned
        .loss_per_iteration
        .iter()
        .all(|loss| loss.is_finite()));
    println!(
        "Node2Vec fit {} vectors with {} entries each.",
        learned.node_count, learned.embedding_dimension
    );
    println!(
        "Skip-gram loss by iteration: {:?}",
        learned.loss_per_iteration
    );
    let first_id = projection
        .dataset_node_id(MappedNodeId::new(0))
        .ok_or("missing Dataset ID")?;
    println!(
        "First four coordinates for {first_id}: {:?}",
        &learned.embeddings[0][..4]
    );

    // Rows already follow the graph's mapped node order. Preserve that order
    // when turning the matrix into a Node property.
    let mut featured = original.as_ref().clone();
    let values = VecDoubleArray::from(learned.embeddings.into_iter().map(Some).collect::<Vec<_>>());
    let values =
        DefaultDoubleArrayNodePropertyValues::from_collection(values, featured.node_count());
    let labels: HashSet<_> = featured.node_labels();
    featured.add_node_property(labels, EMBEDDING.to_owned(), Arc::new(values))?;
    assert!(!original.has_node_property(EMBEDDING));

    let graphs = Arc::new(InMemoryGraphCatalog::new());
    graphs.set(GRAPH, Arc::new(featured));
    let facade = LocalPipelinesProcedureFacade::new(
        RequestScopedDependencies::with_graph_catalog(User::from("alice"), graphs),
        Arc::new(PipelineCatalog::new()),
    );
    let classification = facade.node_classification();
    classification.create_pipeline(PIPELINE);
    classification.select_features(PIPELINE, json!([EMBEDDING]));
    classification.add_logistic_regression(PIPELINE, AnyMap::new());
    classification.configure_split(
        PIPELINE,
        config(json!({"testFraction": 0.25, "validationFolds": 3}))?,
    );
    let trained = classification.train(
        GRAPH,
        config(json!({
            "pipeline": PIPELINE,
            "modelName": MODEL,
            "targetProperty": "cluster",
            "metrics": ["ACCURACY"],
            "randomSeed": 42,
            "concurrency": 1,
        }))?,
    );
    let accuracy = trained
        .first()
        .and_then(|result| result.base.model_info.get("modelInfo"))
        .and_then(|info| info["metrics"]["ACCURACY"]["test"].as_f64())
        .ok_or("missing held-out accuracy")?;
    println!("Classifier accuracy on held-out labels in this graph: {accuracy:.3}");

    let predictions = classification.stream(
        GRAPH,
        config(json!({
            "modelName": MODEL,
            "concurrency": 1,
        }))?,
    );
    assert_eq!(predictions.len(), original.node_count());
    let graph = original.get_graph();
    for row in predictions.iter().step_by(GROUP_SIZE) {
        let mapped = graph
            .to_mapped_node_id(OriginalNodeId::new(row.node_id))
            .ok_or("missing mapped ID")?;
        let id = projection
            .dataset_node_id(mapped)
            .ok_or("missing Dataset ID")?;
        println!("{id} → cluster {}", row.predicted_class);
    }
    Ok(())
}

fn graph_sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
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

fn config(value: serde_json::Value) -> serde_json::Result<AnyMap> {
    serde_json::from_value(value)
}
