//! What can the Shell run, and what does it check before running anything?
//!
//! The Shell's Components include Eval algorithms, GML training and
//! prediction, and Analytics operations. A Component's name and modes are its spec's
//! own, so a plan can only ask for what the spec declares. Before any call
//! runs, the Shell checks every call's configuration against its spec,
//! including keys the spec would silently ignore.
//!
//! Run with `cargo run -p gds --example shell_components`.
//! Add `-- --list`, `-- --man fastrp`, `-- --check` or `-- --record` for Doctrine.

#[path = "support/shell_guide.rs"]
mod shell_guide;
#[path = "support/shell_manual.rs"]
mod shell_manual;

use std::sync::Arc;

use gds::projection::eval::algorithm::ExecutionMode;
use gds::shell::{ShellComponent, ShellComponentKind, ShellEvaluator, ShellPlan};
use gds::types::graph_store::DefaultGraphStore;
use gds::types::random::RandomGraphConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        return shell_manual::manual(&args);
    }
    let components = ShellComponent::all();
    let algorithms = components
        .iter()
        .filter(|component| component.kind() == ShellComponentKind::Algorithm)
        .count();
    let pipelines: Vec<_> = components
        .iter()
        .filter(|component| component.kind() == ShellComponentKind::Pipeline)
        .map(|component| component.name())
        .collect();
    println!(
        "{algorithms} algorithm Components and {} pipeline Components:",
        pipelines.len()
    );
    println!("  {}", pipelines.join(", "));

    for name in ["pagerank", "wcc", "node2vec", "node_classification.predict"] {
        let component = ShellComponent::named(name).ok_or("missing Component")?;
        let modes: Vec<_> = component.modes().iter().map(|mode| mode.as_str()).collect();
        println!("  {name}: {}", modes.join(", "));
    }

    println!("\nA plan can only ask for a declared mode:");
    let refused = ShellPlan::new()
        .call("node2vec", ExecutionMode::MutateNodeProperty)
        .unwrap_err();
    println!("  {refused}");

    println!("\nThe Shell checks every call before running any:");
    let graph = Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(5))?);
    let shell = ShellEvaluator::new("components-lesson");
    for (component, key, value) in [
        ("dijkstra", "relationship_weight_property", "cost"),
        ("knn", "top_k", "3"),
    ] {
        let plan = ShellPlan::new()
            .call("wcc", ExecutionMode::Stats)?
            .finish()
            .call(component, ExecutionMode::Stream)?
            .with(key, value)
            .with("nodeProperty", "score")
            .finish();
        let error = shell.run(&plan, Arc::clone(&graph)).unwrap_err();
        assert_eq!(error.classification(), "configuration");
        println!("  {error}");
    }
    Ok(())
}

#[test]
fn doctrine_matches_the_shell_registry() {
    shell_manual::manual(&["--check".into()]).unwrap();
}
