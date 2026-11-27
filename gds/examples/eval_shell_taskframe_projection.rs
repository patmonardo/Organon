//! What does Eval receive when GraphFrame projects a Shell plan into TaskFrame?
//!
//! Inspect the objective and return contract before running the traversal.
//! Then compile the same plan with a reversed view and observe the
//! runtime's current view-adapter boundary through the failure receipt.
//!
//! Run with `cargo run -p gds --example eval_shell_taskframe_projection`.

#[path = "support/taskframe.rs"]
mod lesson;

use gds::collections::graphframe::GraphFrame;
use gds::projection::{eval::workbench::projection_eval_workbench_track, Orientation};
use gds::task::{concurrency::TerminationFlag, job::TaskJobState};

fn main() -> lesson::ExampleResult {
    let track =
        projection_eval_workbench_track("pe-shell-taskframe-projection").ok_or("missing track")?;
    let projected = lesson::chain()?;
    let source = projected
        .mapped_node_id("seed")
        .ok_or("missing seed Node")?;
    let frame = GraphFrame::from_store(projected.store())?;
    let plan = frame.procedure(lesson::bfs(source));
    let task = plan.compile_task_frame(1)?;
    let intent = task.program();
    assert_eq!(intent.objective(), task.objective());
    assert_eq!(intent.return_contract(), task.return_contract());
    let mut summary = format!(
        "{}\nTrack: {}\nObjective: {}\nShell component: {}\nReturn policy: {:?}\nExpected output: {:?}\n",
        track.title, track.id, task.objective().identity(), intent.program().calls()[0].component.as_str(),
        task.return_contract().policy(), task.return_contract().outputs()
    );

    let natural = lesson::run(task, projected.store(), TerminationFlag::running_true())?;
    assert_eq!(
        natural.state(),
        TaskJobState::Succeeded,
        "{:?}",
        natural.error()
    );
    let result_count = natural
        .output()
        .ok_or("missing natural-view output")?
        .invocations()
        .len();
    assert_eq!(result_count, 1);
    let reverse_task = plan.orient(Orientation::Reverse).compile_task_frame(1)?;
    assert_eq!(
        reverse_task.program().view_spec().orientation(),
        Orientation::Reverse
    );
    let reverse = lesson::run(
        reverse_task,
        projected.store(),
        TerminationFlag::running_true(),
    )?;
    assert_eq!(reverse.state(), TaskJobState::Failed);
    assert!(reverse.output().is_none());
    let view_error = reverse.error().ok_or("missing view-adapter error")?;
    assert!(view_error.contains("view adapter"));
    summary.push_str(&format!(
        "Natural view: {result_count} Shell result\nReversed view: {view_error}\n"
    ));
    print!("{summary}");
    lesson::fixture(
        "collections/eval/eval_shell_taskframe_projection",
        "00-shell-taskframe-projection.txt",
        &summary,
    )
}
