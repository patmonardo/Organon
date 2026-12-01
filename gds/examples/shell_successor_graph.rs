//! How does one Shell call's result reach the next call?
//!
//! A mutate call runs on a copy of the graph and leaves that copy, with its
//! new property, as the graph the following calls run on. Here FastRP writes
//! an `embedding` property and K-Means clusters the Nodes by it. The graph
//! the plan was given keeps no embedding. Each output decodes into its spec's
//! own result type.
//!
//! Run with `cargo run -p gds --example shell_successor_graph`.

use std::sync::Arc;

use gds::algo::kmeans::KMeansResult;
use gds::projection::eval::algorithm::ExecutionMode;
use gds::shell::{ShellEvaluator, ShellPlan};
use gds::types::graph_store::{DefaultGraphStore, GraphStore};
use gds::types::random::{RandomGraphConfig, RandomRelationshipConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let given = Arc::new(DefaultGraphStore::random(&RandomGraphConfig {
        seed: Some(11),
        node_count: 30,
        relationships: vec![RandomRelationshipConfig::new("LINK", 0.2)],
        ..RandomGraphConfig::default()
    })?);

    let plan = ShellPlan::new()
        .call("fastrp", ExecutionMode::MutateNodeProperty)?
        .with("mutateProperty", "embedding")
        .with("embeddingDimension", 8)
        .with("randomSeed", 7)
        .finish()
        .call("kmeans", ExecutionMode::Stream)?
        .with("nodeProperty", "embedding")
        .with("k", 3)
        .with("randomSeed", 7)
        .finish();
    let run = ShellEvaluator::new("successor-lesson").run(&plan, Arc::clone(&given))?;

    for call in &run.calls {
        let summary = match call.output.as_object() {
            Some(fields) => fields.keys().cloned().collect::<Vec<_>>().join(", "),
            None => call.output.to_string(),
        };
        println!("{} {} → {summary}", call.component, call.mode);
    }
    assert!(run.graph.has_node_property("embedding"));
    assert!(!given.has_node_property("embedding"));
    println!("The run's graph has an embedding property; the given graph does not.");

    let clusters: KMeansResult = run.calls[1].decode()?;
    let mut sizes = [0usize; 3];
    for community in &clusters.communities {
        sizes[*community as usize] += 1;
    }
    assert_eq!(sizes.iter().sum::<usize>(), given.node_count());
    println!(
        "K-Means placed the {} Nodes in clusters of {:?}.",
        given.node_count(),
        sizes
    );
    Ok(())
}
