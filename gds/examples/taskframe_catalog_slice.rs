//! How does a Task discover a registered pipeline?
//!
//! Read the Task Workbench index for example names, then run Shell catalog
//! operations through TaskDaemon. The first job registers a pipeline and
//! the second job checks the catalog under the same owner.
//!
//! Run with `cargo run -p gds --example taskframe_catalog_slice`.

#[path = "support/taskframe.rs"]
mod lesson;

use gds::collections::graphframe::{GraphFrame, GraphProcedureExpr};
use gds::shell::{ShellComponentMode, ShellProcedureResult};
use gds::task::{
    concurrency::TerminationFlag, job::TaskJobState, workbench::task_workbench_tracks,
};

fn main() -> lesson::ExampleResult {
    let projected = lesson::chain()?;
    let frame = GraphFrame::from_store(projected.store())?;
    let name = "taskframe-catalog-classifier";
    let pipeline_call = |component| {
        GraphProcedureExpr::new(component, ShellComponentMode::Invoke)
            .with_input("pipelineName", name)
    };
    let create = lesson::run(
        frame
            .procedure(pipeline_call("create_node_classification_pipeline"))
            .compile_task_frame(1)?,
        projected.store(),
        TerminationFlag::running_true(),
    )?;
    assert_eq!(
        create.state(),
        TaskJobState::Succeeded,
        "{:?}",
        create.error()
    );
    let lookup = lesson::run(
        frame
            .procedure(pipeline_call("pipeline_exists"))
            .compile_task_frame(1)?,
        projected.store(),
        TerminationFlag::running_true(),
    )?;
    assert_eq!(
        lookup.state(),
        TaskJobState::Succeeded,
        "{:?}",
        lookup.error()
    );
    let output = lookup.output().ok_or("missing catalog receipt")?;
    let ShellProcedureResult::PipelineExists(rows) = output.invocations()[0].result() else {
        return Err("expected a pipeline existence result".into());
    };
    let [entry] = rows.as_slice() else {
        return Err("expected one catalog entry".into());
    };
    assert!(entry.exists);
    assert_eq!(entry.pipeline_name, name);

    let mut summary = String::from("Task Workbench examples\n");
    for track in task_workbench_tracks() {
        summary.push_str(&format!(
            "{} — {} ({})\n",
            track.title, track.focus, track.exemplar
        ));
    }
    summary.push_str(&format!(
        "Pipeline lookup returned {} with type {}.\n",
        entry.pipeline_name, entry.pipeline_type
    ));
    print!("{summary}");
    let folder = "task/workbench/taskframe_catalog_slice";
    lesson::fixture(folder, "00-task-workbench-catalog.txt", &summary)?;
    lesson::fixture(folder, "README.txt", "Run taskframe_catalog_slice to inspect the example index and observe a pipeline catalog lookup performed by a Shell task.\n")
}
