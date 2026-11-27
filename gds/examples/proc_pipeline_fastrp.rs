//! Can a node classifier learn from graph structure alone?
//!
//! Two groups of nodes share the same within-group `ADJACENT` pattern. The
//! graph also contains `CROSS_GROUP` Links. FastRP uses only `ADJACENT` to
//! make a vector per node. The classifier takes that vector as its only
//! feature and uses `cluster` as the supervised target.
//!
//! Run with `cargo run -p gds --example proc_pipeline_fastrp`.

use std::sync::Arc;

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node};
use gds::gql_return;
use gds::procedures::pipelines::{
    AnyMap, LocalPipelinesProcedureFacade, PipelinesProcedureFacade, RequestScopedDependencies,
};
use gds::projection::eval::pipeline::PipelineCatalog;
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph::OriginalNodeId;
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStore};
use gds::types::user::User;
use serde_json::json;

const GROUP_SIZE: usize = 24;
const GRAPH_NAME: &str = "linked-groups";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sources = graph_sources()?;
    let query = gql_return!(matching(node("n"), []); n.id as id, n.cluster as cluster);
    let table = Statement::new(query, sources.clone()).run(None, None)?;
    println!("GQL reads Node identities and their known cluster assignments.");
    println!("{}\n", table.slice(0, 4).dataframe());

    let snapshot =
        sources.collect_graph_store(GraphSnapshotIdentity::new(GRAPH_NAME, "lesson", 0))?;
    let store = snapshot.store();
    println!(
        "Project the Node and Link tables as a graph with {} nodes and {} relationships.",
        store.node_count(),
        store.relationship_count()
    );
    let graphs = Arc::new(InMemoryGraphCatalog::new());
    graphs.set(GRAPH_NAME, Arc::clone(&store));
    let facade = LocalPipelinesProcedureFacade::new(
        RequestScopedDependencies::with_graph_catalog(User::from("alice"), graphs.clone()),
        Arc::new(PipelineCatalog::new()),
    );

    let classification = facade.node_classification();
    classification.create_pipeline("cluster-from-links");
    classification.add_node_property(
        "cluster-from-links",
        "gds.fastrp.mutate",
        config([
            ("mutateProperty", json!("embedding")),
            ("embeddingDimension", json!(16)),
            ("nodeSelfInfluence", json!(0.0)),
            ("iterationWeights", json!([1.0, 1.0, 1.0])),
            ("randomSeed", json!(42)),
        ]),
    );
    classification.select_features("cluster-from-links", json!(["embedding"]));
    classification.add_logistic_regression("cluster-from-links", AnyMap::new());
    classification.configure_split(
        "cluster-from-links",
        config([("testFraction", json!(0.25)), ("validationFolds", json!(3))]),
    );

    println!("Build the pipeline with one FastRP step and one selected feature.");
    println!("Train on ADJACENT Links and reuse that Link scope when predicting.");
    println!("Each selected node supplies a 16-value embedding row to logistic regression.");
    println!("FastRP embeds the whole graph before the pipeline holds out labels for evaluation.");
    let trained = classification.train(
        GRAPH_NAME,
        config([
            ("pipeline", json!("cluster-from-links")),
            ("modelName", json!("cluster-model")),
            ("targetProperty", json!("cluster")),
            ("relationshipTypes", json!(["ADJACENT"])),
            ("metrics", json!(["ACCURACY"])),
            ("randomSeed", json!(42)),
            ("concurrency", json!(1)),
        ]),
    );
    let model = trained.first().ok_or("missing trained model")?;
    let held_out = model
        .base
        .model_info
        .get("modelInfo")
        .and_then(|info| info["metrics"]["ACCURACY"]["test"].as_f64())
        .ok_or("missing held-out accuracy")?;
    println!("Held-out accuracy on this synthetic graph: {held_out:.3}");

    let predictions = classification.stream(
        GRAPH_NAME,
        config([
            ("modelName", json!("cluster-model")),
            ("includePredictedProbabilities", json!(true)),
            ("concurrency", json!(1)),
        ]),
    );
    println!("Stream scores using the trained model, then recover the Dataset node identities.");
    let graph = store.get_graph();
    for row in predictions.iter().step_by(GROUP_SIZE - 1).take(3) {
        let mapped = graph
            .to_mapped_node_id(OriginalNodeId::new(row.node_id))
            .ok_or("missing mapped node ID")?;
        let id = snapshot
            .dataset_node_id(mapped)
            .ok_or("missing Dataset node ID")?;
        println!(
            "  {id} → cluster {} {:?}",
            row.predicted_class, row.predicted_probabilities
        );
    }
    assert_eq!(predictions.len(), GROUP_SIZE * 2);
    assert!(predictions.iter().all(|row| row
        .predicted_probabilities
        .as_ref()
        .is_some_and(|probabilities| probabilities.len() == 2)));
    let catalog_graph = graphs.get(GRAPH_NAME).ok_or("missing catalog graph")?;
    assert!(!catalog_graph.has_node_property("embedding"));
    println!("The original graph snapshot kept its source properties.");

    Ok(())
}

fn graph_sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
    let ids = (0..2 * GROUP_SIZE)
        .map(|id| format!("node-{id:02}"))
        .collect::<Vec<_>>();
    let clusters = (0..2 * GROUP_SIZE)
        .map(|id| (id / GROUP_SIZE) as i64)
        .collect::<Vec<_>>();
    let nodes = TableBuilder::new()
        .with_string_column("id", &ids)
        .with_i64_column("cluster", &clusters)
        .build()?;
    let mut link_ids = Vec::new();
    let mut sources = Vec::new();
    let mut targets = Vec::new();
    let mut kinds = Vec::new();
    for (source, id) in ids.iter().enumerate() {
        let group = source / GROUP_SIZE;
        let offset = source % GROUP_SIZE;
        for neighbor in [1, 2, GROUP_SIZE - 1, GROUP_SIZE - 2] {
            let target = group * GROUP_SIZE + (offset + neighbor) % GROUP_SIZE;
            link_ids.push(format!("{source}-{target}"));
            sources.push(id.clone());
            targets.push(ids[target].clone());
            kinds.push("ADJACENT".to_owned());
        }
        let target = (source + GROUP_SIZE) % ids.len();
        link_ids.push(format!("{source}-{target}"));
        sources.push(id.clone());
        targets.push(ids[target].clone());
        kinds.push("CROSS_GROUP".to_owned());
    }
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

fn config<const N: usize>(entries: [(&str, serde_json::Value); N]) -> AnyMap {
    entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}
