//! A small graph shared by the TaskFrame workbench examples.

#![allow(dead_code)] // Each Cargo example imports the operations it demonstrates.

use std::{fs, path::Path, sync::Arc};

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{
    GraphSources, GraphStoreProjection, LinkSource, NodeSource,
};
use gds::collections::graphframe::{GraphExecutionIntent, GraphFrame, GraphProcedureExpr};
use gds::form::FormServer;
use gds::projection::eval::algorithm::ExecutionMode;
use gds::shell::ShellRun;
use gds::task::{concurrency::TerminationFlag, frame::TaskFrame, job::TaskJobReceipt};
use gds::types::catalog::InMemoryGraphCatalog;
use gds::types::{graph::MappedNodeId, graph_store::GraphSnapshotIdentity};

pub const OWNER: &str = "taskframe-lesson";
pub type ExampleResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub fn chain() -> ExampleResult<GraphStoreProjection> {
    let names = |values: &[&str]| {
        values
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<_>>()
    };
    let nodes = TableBuilder::new()
        .with_string_column("id", &names(&["seed", "review", "return"]))
        .build()?;
    let links = TableBuilder::new()
        .with_string_column("id", &names(&["seed-review", "review-return"]))
        .with_string_column("source", &names(&["seed", "review"]))
        .with_string_column("target", &names(&["review", "return"]))
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    )
    .collect_graph_store(GraphSnapshotIdentity::new("taskframe-chain", "lesson", 0))?)
}

pub fn bfs(source: MappedNodeId) -> GraphProcedureExpr {
    GraphProcedureExpr::new("bfs", ExecutionMode::Stream)
        .with_input("source_node", source.get())
        .with_input("track_paths", true)
}

pub fn traversal_frame(
    projected: &GraphStoreProjection,
) -> ExampleResult<TaskFrame<GraphExecutionIntent>> {
    let start = projected
        .mapped_node_id("seed")
        .ok_or("missing seed Node")?;
    Ok(GraphFrame::from_store(projected.store())?
        .procedure(bfs(start))
        .compile_task_frame(1)?)
}

/// Hand a TaskFrame to the Form Server and return the TaskDaemon's receipt.
pub fn run(
    frame: TaskFrame<GraphExecutionIntent>,
    termination: TerminationFlag,
) -> ExampleResult<TaskJobReceipt<ShellRun>> {
    let catalog = Arc::new(InMemoryGraphCatalog::new());
    Ok(FormServer::new()
        .run_graph(frame, OWNER, catalog, termination)?
        .receipt)
}

pub fn fixture(folder: &str, filename: &str, body: &str) -> ExampleResult {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(filename), body)?;
    Ok(())
}
