//! How does one Shell call's result reach the next call?
//!
//! A mutate call runs on a copy of the graph and leaves that copy, with its
//! new property, as the graph the following calls run on. Here FastRP writes
//! an `embedding` property and K-Means clusters the Nodes by it. The graph
//! the plan was given keeps no embedding. Each output decodes into its spec's
//! own result type.
//!
//! Run with `cargo run -p gds --example shell_successor_graph`.

#[path = "support/shell_guide.rs"]
mod shell_guide;

use std::sync::Arc;

use gds::algo::kmeans::KMeansResult;
use gds::shell::ShellEvaluator;
use gds::types::graph_store::{DefaultGraphStore, GraphStore};
use gds::types::random::{RandomGraphConfig, RandomRelationshipConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let given = Arc::new(DefaultGraphStore::random(&RandomGraphConfig {
        seed: Some(11),
        node_count: 30,
        relationships: vec![RandomRelationshipConfig::new("LINK", 0.2)],
        ..RandomGraphConfig::default()
    })?);

    // The manual and the evaluator use the same ordered calls and settings.
    let guide = shell_guide::guides()?
        .into_iter()
        .find(|g| g.id == "cluster")
        .ok_or("missing cluster guide")?;
    let plan = guide.plan()?;
    println!("{}\n{}", guide.title, guide.input);
    for step in &guide.calls {
        println!("  {} · {}", step.name, step.purpose);
    }
    let [embed, cluster] = plan.calls() else {
        return Err("cluster expects an embedding step followed by K-Means".into());
    };
    let property = embed
        .config()
        .get("mutateProperty")
        .and_then(|v| v.as_str())
        .ok_or("cluster requires a vector property")?;
    if cluster
        .config()
        .get("nodeProperty")
        .and_then(|v| v.as_str())
        != Some(property)
    {
        return Err("K-Means must read the property written by FastRP".into());
    }
    println!("Expected output\n  {}", guide.output);
    let run = ShellEvaluator::new("successor-lesson").run(&plan, Arc::clone(&given))?;

    for call in &run.calls {
        let summary = match call.output.as_object() {
            Some(fields) => fields.keys().cloned().collect::<Vec<_>>().join(", "),
            None => call.output.to_string(),
        };
        println!("{} {} → {summary}", call.component, call.mode);
    }
    assert!(run.graph.has_node_property(property));
    assert!(!given.has_node_property(property));
    println!("Only the working graph has the {property} property.");

    let clusters: KMeansResult = run.calls.last().ok_or("missing K-Means result")?.decode()?;
    let mut sizes = vec![0usize; clusters.centers.len()];
    for community in &clusters.communities {
        *sizes
            .get_mut(*community as usize)
            .ok_or("unknown cluster ID")? += 1;
    }
    assert_eq!(sizes.iter().sum::<usize>(), given.node_count());
    println!(
        "K-Means placed the {} Nodes in clusters of {:?}.",
        given.node_count(),
        sizes
    );
    Ok(())
}
