//! What does a GraphFrame's view decide about the work it hands to TaskFrame?
//!
//! The view is part of the work's objective: two views of one graph are two
//! objectives. Inspect the objective and return contract before running a
//! traversal on the natural view. Then compile the same plan on a reversed
//! view: the seed stage refuses it before any call runs, because a selected
//! view still needs a GraphStore view adapter.
//!
//! Run with `cargo run -p gds --example graphframe_selected_view`.

#[path = "support/taskframe.rs"]
mod lesson;

use gds::collections::graphframe::GraphFrame;
use gds::projection::Orientation;
use gds::task::{concurrency::TerminationFlag, job::TaskJobState};

fn main() -> lesson::ExampleResult {
    let projected = lesson::chain()?;
    let source = projected
        .mapped_node_id("seed")
        .ok_or("missing seed Node")?;
    let frame = GraphFrame::from_store(projected.store())?;
    let plan = frame.procedure(lesson::bfs(source));
    let task = plan.compile_task_frame(1)?;
    let intent = task.program();
    let natural_objective = intent.objective().identity().to_string();
    assert_eq!(intent.objective(), task.objective());
    assert_eq!(intent.return_contract(), task.return_contract());
    let mut summary = format!(
        "Objective: {}\nShell component: {}\nReturn policy: {:?}\nExpected output: {:?}\n",
        task.objective().identity(),
        intent.program().calls()[0].component().name(),
        task.return_contract().policy(),
        task.return_contract().outputs()
    );

    let natural = lesson::run(task, TerminationFlag::running_true())?;
    assert_eq!(
        natural.state(),
        TaskJobState::Succeeded,
        "{:?}",
        natural.error()
    );
    let result_count = natural.output().ok_or("missing natural-view output")?.len();
    assert_eq!(result_count, 1);
    let reverse_task = plan.orient(Orientation::Reverse).compile_task_frame(1)?;
    let reverse_task_objective = reverse_task.objective().identity().to_string();
    assert_eq!(
        reverse_task.program().view_spec().orientation(),
        Orientation::Reverse
    );
    let reverse = lesson::run(reverse_task, TerminationFlag::running_true())?;
    assert_eq!(reverse.state(), TaskJobState::Failed);
    assert!(reverse.output().is_none());
    assert!(reverse.calls().is_empty());
    assert_ne!(
        reverse_task_objective, natural_objective,
        "two views are two objectives"
    );
    let view_error = reverse.error().ok_or("missing view-adapter error")?;
    assert!(view_error.contains("view adapter"));
    summary.push_str(&format!(
        "Natural view: {result_count} Shell result\nReversed view objective: {reverse_task_objective}\nReversed view: {view_error}\n"
    ));
    print!("{summary}");
    Ok(())
}
