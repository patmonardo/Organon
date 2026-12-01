//! What does the TaskDaemon know about a job that fails partway?
//!
//! The Shell does the work and reports each call; the daemon keeps those
//! reports as the job's ledger and returns them in the receipt whatever the
//! job's end. Here the first call completes, the second asks for a model
//! that was never trained, and the third never runs. The receipt says so
//! call by call, with how long each call that ran took.
//!
//! Run with `cargo run -p gds --example taskframe_ledger`.

#[path = "support/taskframe.rs"]
mod lesson;

use gds::collections::graphframe::{GraphFrame, GraphProcedureExpr};
use gds::projection::eval::algorithm::ExecutionMode;
use gds::task::{concurrency::TerminationFlag, job::TaskJobState, ledger::TaskCallOutcome};

fn main() -> lesson::ExampleResult {
    let projected = lesson::chain()?;
    let frame = GraphFrame::from_store(projected.store())?
        .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stats))
        .procedure(
            GraphProcedureExpr::new("node_classification.predict", ExecutionMode::Stream)
                .with_input("modelName", "never-trained"),
        )
        .procedure(GraphProcedureExpr::new("pagerank", ExecutionMode::Stream))
        .compile_task_frame(1)?;

    let receipt = lesson::run(frame, TerminationFlag::running_true())?;
    assert_eq!(receipt.state(), TaskJobState::Failed);
    println!("Job {} ended {:?}.", receipt.job_id(), receipt.state());
    for line in receipt.trace() {
        println!("  {line}");
    }

    println!("\nCall by call:");
    let calls = receipt.calls();
    for call in &calls {
        println!(
            "  {} {:<28} {:<7} {:<9} {}",
            call.index,
            call.component,
            call.mode,
            call.outcome.as_str(),
            call.duration
                .map(|duration| format!("{} µs", duration.as_micros()))
                .unwrap_or_else(|| "did not run".to_string())
        );
    }
    let outcomes: Vec<_> = calls.iter().map(|call| call.outcome).collect();
    assert_eq!(
        outcomes,
        [
            TaskCallOutcome::Completed,
            TaskCallOutcome::Failed,
            TaskCallOutcome::Skipped
        ]
    );
    assert_eq!(calls[1].detail.as_deref(), receipt.error());
    assert!(receipt.output().is_none());
    Ok(())
}
