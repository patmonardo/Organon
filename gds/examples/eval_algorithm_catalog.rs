//! How does Eval run an algorithm it knows only by name?
//!
//! Every algorithm spec declares its name and modes through
//! `define_algorithm_spec!`, and Eval/Algorithm keeps one catalog of them.
//! An entry checks a configuration without a graph and runs the spec through
//! `ProcedureExecutor`. Running PageRank by name gives the same scores as
//! running its spec type directly; a mutate run returns a changed copy of the
//! graph and leaves the original alone.
//!
//! Run with `cargo run -p gds --example eval_algorithm_catalog`.

use std::sync::Arc;

use gds::algo::pagerank::{PAGERANKAlgorithmSpec, PageRankResult};
use gds::projection::eval::algorithm::{
    algorithm, algorithms, ExecutionContext, ExecutionMode, ProcedureExecutor,
};
use gds::types::graph_store::{DefaultGraphStore, GraphStore};
use gds::types::random::{RandomGraphConfig, RandomRelationshipConfig};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Arc::new(DefaultGraphStore::random(&RandomGraphConfig {
        seed: Some(4),
        node_count: 25,
        relationships: vec![RandomRelationshipConfig::new("CITES", 0.2)],
        ..RandomGraphConfig::default()
    })?);

    let mutating = algorithms()
        .iter()
        .filter(|entry| entry.supports(ExecutionMode::MutateNodeProperty))
        .map(|entry| entry.name())
        .collect::<Vec<_>>();
    println!(
        "The catalog holds {} algorithms; these declare mutate: {}.",
        algorithms().len(),
        mutating.join(", ")
    );

    let pagerank = algorithm("pagerank").ok_or("pagerank is cataloged")?;
    // One worker keeps the summation order, and so every bit, the same.
    let config = json!({"max_iterations": 30, "damping_factor": 0.85, "concurrency": 1});
    pagerank.check(&config)?;
    let by_name = pagerank.run(&graph, &config, ExecutionMode::Stream)?;
    let by_name: PageRankResult = serde_json::from_value(by_name.output)?;

    let mut spec = PAGERANKAlgorithmSpec::new(String::new());
    let mut executor =
        ProcedureExecutor::new(ExecutionContext::new("lesson"), ExecutionMode::Stream);
    let by_type = executor.compute_on_shared_graph(&mut spec, &config, graph.as_ref())?;
    assert_eq!(by_name.scores, by_type.scores);
    println!(
        "PageRank by name and by spec type agree on all {} scores after {} iterations.",
        by_name.scores.len(),
        by_name.ran_iterations
    );

    let mutated = pagerank.run(
        &graph,
        &json!({"mutateProperty": "rank"}),
        ExecutionMode::MutateNodeProperty,
    )?;
    let successor = mutated
        .successor
        .ok_or("mutate returns the changed graph")?;
    assert!(successor.has_node_property("rank"));
    assert!(!graph.has_node_property("rank"));
    println!("Mutate wrote `rank` to a copy; the original graph has no `rank`.");

    let refusal = pagerank.check(&json!({"maxIteration": 30})).unwrap_err();
    println!("A misspelled key is refused before any graph is read: {refusal}");
    Ok(())
}
