//! How does a Dataset graph become a runnable TaskFrame?
//!
//! Project three named Nodes and two Links, bind a Shell traversal to that
//! graph, and inspect the seed and compute stages that TaskDaemon receives.
//!
//! Run with `cargo run -p gds --example taskframe_shell_frame_seed`.

#[path = "support/taskframe.rs"]
mod lesson;

use gds::shell::ShellProcedureResult;
use gds::task::{concurrency::TerminationFlag, job::TaskJobState};
use gds::types::graph::MappedNodeId;

fn main() -> lesson::ExampleResult {
    let projected = lesson::chain()?;
    let frame = lesson::traversal_frame(&projected)?;
    let stages: Vec<_> = frame
        .workflow()
        .frames()
        .iter()
        .map(|stage| stage.pipeline().to_owned())
        .collect();
    assert_eq!(
        stages,
        ["pipeline::GraphFrameSeed", "pipeline::GraphFrameCompute"]
    );
    let mut summary = format!(
        "Graph objective: {}\nTaskFrame stages: {}\n",
        frame.objective().identity(),
        stages.join(" → ")
    );
    let job = lesson::run(frame, projected.store(), TerminationFlag::running_true())?;
    assert_eq!(job.state(), TaskJobState::Succeeded, "{:?}", job.error());
    let output = job.output().ok_or("missing Shell output")?;
    let ShellProcedureResult::BfsStream(rows) = output.invocations()[0].result() else {
        return Err("expected a BFS stream".into());
    };
    let observed = rows
        .iter()
        .map(|row| {
            projected
                .dataset_node_id(MappedNodeId::new(row.target))
                .map(|id| (id, row.cost))
                .ok_or("unknown Node ID")
        })
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(observed, [("seed", 0.0), ("review", 1.0), ("return", 2.0)]);
    summary.push_str(&format!("Task outcome: {:?}\n", job.state()));
    for (node, depth) in observed {
        summary.push_str(&format!("Visited {node} at depth {depth}.\n"));
    }
    print!("{summary}");

    let folder = "task/workbench/taskframe_shell_frame_seed";
    lesson::fixture(folder, "00-frame-summary.txt", &summary)?;
    lesson::fixture(folder, "README.txt", "Run taskframe_shell_frame_seed to project a Dataset graph, inspect the TaskFrame stages, and read BFS visits and depths under their Dataset Node IDs.\n")
}
