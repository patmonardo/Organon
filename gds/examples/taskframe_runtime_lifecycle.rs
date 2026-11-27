//! What does TaskDaemon return when a job succeeds, fails, or is canceled?
//!
//! Use the same Dataset traversal for success and cancellation. Then send
//! a malformed BFS call to show how a Shell binding error becomes a failed
//! receipt. Each receipt exposes its own terminal state and evidence.
//!
//! Run with `cargo run -p gds --example taskframe_runtime_lifecycle`.

#[path = "support/taskframe.rs"]
mod lesson;

use gds::collections::graphframe::{GraphFrame, GraphProcedureExpr};
use gds::shell::ShellComponentMode;
use gds::task::{concurrency::TerminationFlag, job::TaskJobState};

fn main() -> lesson::ExampleResult {
    let projected = lesson::chain()?;
    let frame = lesson::traversal_frame(&projected)?;
    let succeeded = lesson::run(
        frame.clone(),
        projected.store(),
        TerminationFlag::running_true(),
    )?;
    let canceled = lesson::run(frame, projected.store(), TerminationFlag::stop_running())?;
    let malformed = GraphFrame::from_store(projected.store())?
        .procedure(GraphProcedureExpr::new("bfs", ShellComponentMode::Stream))
        .compile_task_frame(1)?;
    let failed = lesson::run(
        malformed,
        projected.store(),
        TerminationFlag::running_true(),
    )?;

    assert_eq!(succeeded.state(), TaskJobState::Succeeded);
    assert_eq!(
        succeeded
            .output()
            .ok_or("missing traversal output")?
            .invocations()
            .len(),
        1
    );
    assert_eq!(canceled.state(), TaskJobState::Canceled);
    assert!(canceled.output().is_none());
    assert_eq!(canceled.trace().len(), 2);
    assert_eq!(failed.state(), TaskJobState::Failed);
    assert!(failed.output().is_none());
    let error = failed.error().ok_or("missing failed-job error")?;
    assert!(error.contains("source"));

    let summary = format!(
        "Traversal: {:?}, one Shell result\nPre-canceled traversal: {:?}, no Shell evaluation\nMalformed traversal: {:?}, {error}\n",
        succeeded.state(), canceled.state(), failed.state()
    );
    print!("{summary}");
    let folder = "task/workbench/taskframe_runtime_lifecycle";
    lesson::fixture(folder, "00-runtime-lifecycle.txt", &summary)?;
    lesson::fixture(folder, "README.txt", "Run taskframe_runtime_lifecycle to compare the success, failure, and cancellation receipts for a Shell traversal.\n")
}
