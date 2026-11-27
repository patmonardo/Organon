//! A small graph shared by the TaskFrame workbench examples.

#![allow(dead_code)] // Each Cargo example imports the operations it demonstrates.

use std::{fs, path::Path, sync::Arc};

use gds::collections::dataframe::TableBuilder;
use gds::collections::dataset::base_frame::graph_source::{
    GraphSources, GraphStoreProjection, LinkSource, NodeSource,
};
use gds::collections::graphframe::{GraphExecutionIntent, GraphFrame, GraphProcedureExpr};
use gds::procedures::{pipelines::LocalPipelinesProcedureFacade, GraphFacade};
use gds::shell::{ShellComponentMode, ShellProcedureEvaluator, ShellProcedurePlanResult};
use gds::task::{
    concurrency::TerminationFlag, daemon::TaskDaemon, frame::TaskFrame, job::TaskJobReceipt,
};
use gds::types::{
    catalog::InMemoryGraphCatalog,
    graph::MappedNodeId,
    graph_store::{DefaultGraphStore, GraphSnapshotIdentity},
    user::User,
};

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
    GraphProcedureExpr::new("bfs", ShellComponentMode::Stream)
        .with_input("sourceNode", source.get())
        .with_input("trackPaths", true)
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

pub fn run(
    frame: TaskFrame<GraphExecutionIntent>,
    store: Arc<DefaultGraphStore>,
    termination: TerminationFlag,
) -> ExampleResult<TaskJobReceipt<ShellProcedurePlanResult>> {
    let graphs = Arc::new(InMemoryGraphCatalog::new());
    let pipelines = LocalPipelinesProcedureFacade::for_graph_catalog(User::from(OWNER), graphs);
    let shell = ShellProcedureEvaluator::new(GraphFacade::new(store), pipelines);
    Ok(TaskDaemon::new().run(frame.into_job(OWNER)?, &shell, termination))
}

pub fn fixture(folder: &str, filename: &str, body: &str) -> ExampleResult {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(folder);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(filename), body)?;
    Ok(())
}
