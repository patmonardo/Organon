//! What does each stage of a graph job do, and what happens to its return?
//!
//! GraphFrame turns a graph program into a TaskFrame of two stages. The seed
//! stage settles the graph view and the compute stage runs the Shell plan.
//! Here PageRank writes a `rank` property that K-Nearest Neighbors reads in
//! the next call. The job returns the ranked graph; it does not write the
//! catalog. The Form Server, taking the return back, persists the graph under
//! the name the program gave. The ledger shows every stage and call; the
//! catalog write is the Form Server's, not the job's.
//!
//! Run with `cargo run -p gds --example graphframe_stages`.

use std::sync::Arc;

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use gds::collections::graphframe::{GraphFrame, GraphProcedureExpr};
use gds::form::FormServer;
use gds::projection::eval::algorithm::ExecutionMode;
use gds::task::{concurrency::TerminationFlag, job::TaskJobState};
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph_store::{GraphSnapshotIdentity, GraphStore};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let projection =
        sources()?.collect_graph_store(GraphSnapshotIdentity::new("roads", "lesson", 0))?;
    let roads = projection.store();
    let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    graphs.set("roads", Arc::clone(&roads));

    let task_frame = GraphFrame::from_store(Arc::clone(&roads))?
        .procedure(
            GraphProcedureExpr::new("pagerank", ExecutionMode::MutateNodeProperty)
                .with_input("mutateProperty", "rank"),
        )
        .procedure(
            GraphProcedureExpr::new("knn", ExecutionMode::Stream)
                .with_input("node_property", "rank")
                .with_input("topK", 1),
        )
        .persist_as("roads-ranked")
        .compile_task_frame(1)?;
    println!("TaskFrame {}:", task_frame.task_name().unwrap_or("unnamed"));
    for stage in task_frame.workflow().frames() {
        println!("  {} → {:?}", stage.pipeline(), stage.io_spec().outputs());
    }

    let returned = FormServer::new().run_graph(
        task_frame,
        "stages-lesson",
        Arc::clone(&graphs),
        TerminationFlag::running_true(),
    )?;
    let receipt = &returned.receipt;
    assert_eq!(
        receipt.state(),
        TaskJobState::Succeeded,
        "{:?}",
        receipt.error()
    );
    println!("\nThe job's ledger:");
    for line in receipt.trace() {
        println!("  {line}");
    }

    assert_eq!(returned.persisted_as.as_deref(), Some("roads-ranked"));
    println!("\nThe Form Server took the return back and persisted it as roads-ranked.");
    let ranked = graphs.get("roads-ranked").ok_or("nothing was persisted")?;
    assert!(ranked.has_node_property("rank"));
    assert!(!roads.has_node_property("rank"));
    let neighbors = receipt.output().ok_or("missing output")?.calls[1].output["rows"]
        .as_array()
        .map(Vec::len)
        .unwrap_or_default();
    println!(
        "\nroads-ranked has a rank property; roads does not. KNN paired {neighbors} Nodes by rank."
    );
    Ok(())
}

fn sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
    let names = |values: &[&str]| {
        values
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<_>>()
    };
    let towns = ["ash", "birch", "cedar", "dale", "elm", "fir"];
    let nodes = TableBuilder::new()
        .with_string_column("id", &names(&towns))
        .build()?;
    let roads = [
        ("ash", "birch"),
        ("birch", "cedar"),
        ("cedar", "ash"),
        ("dale", "elm"),
        ("elm", "fir"),
        ("fir", "dale"),
        ("cedar", "dale"),
    ];
    let links = TableBuilder::new()
        .with_string_column(
            "id",
            &roads
                .iter()
                .map(|(from, to)| format!("{from}-{to}"))
                .collect::<Vec<_>>(),
        )
        .with_string_column(
            "source",
            &roads
                .iter()
                .map(|(from, _)| from.to_string())
                .collect::<Vec<_>>(),
        )
        .with_string_column(
            "target",
            &roads
                .iter()
                .map(|(_, to)| to.to_string())
                .collect::<Vec<_>>(),
        )
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    ))
}
