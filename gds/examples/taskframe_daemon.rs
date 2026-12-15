//! What does the TaskDaemon know about its jobs?
//!
//! The TaskDaemon is the job controller. It keeps every job it is given under
//! its id: accepted, running, then succeeded, failed or canceled. Run two
//! graph jobs through the Form Server, a traversal that succeeds and a
//! Dijkstra call the Shell refuses for want of a source node, and list what
//! the server's daemon knows about them. Then start a long graph job on a thread of its own,
//! read its status while it runs, and stop it by id. The call in flight
//! finishes; the calls after it are canceled, and the job's ledger records
//! the stop request.
//!
//! Run with `cargo run -p gds --example taskframe_daemon`.

#[path = "support/taskframe.rs"]
mod lesson;

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use gds::collections::graphframe::{GraphFrame, GraphProcedureExpr, GraphStageEvaluator};
use gds::form::FormServer;
use gds::projection::eval::algorithm::ExecutionMode;
use gds::shell::ShellEvaluator;
use gds::task::concurrency::TerminationFlag;
use gds::task::job::TaskJobState;
use gds::task::ledger::TaskCallOutcome;
use gds::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use gds::types::graph_store::DefaultGraphStore;
use gds::types::random::{RandomGraphConfig, RandomRelationshipConfig};

fn main() -> lesson::ExampleResult {
    let server = FormServer::new();
    #[cfg(unix)]
    if std::env::args().any(|arg| arg == "--watch") {
        let path = std::env::var_os("ORGANON_TASK_SOCKET")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("XDG_RUNTIME_DIR")
                    .map(|dir| std::path::PathBuf::from(dir).join("organon-jobs.sock"))
            })
            .ok_or("set ORGANON_TASK_SOCKET to a socket path in a private directory")?;
        let _monitor = gds::applications::services::task_monitor::TaskMonitor::bind(
            &path,
            server.task_daemon(),
        )?;
        println!(
            "TaskDaemon → {}. Open /jobs in the Dashboard.",
            path.display()
        );
        loop {
            run_jobs(&server, 4)?;
            // Give the Dashboard a graph whose estimated size changes during compute.
            let ranked = GraphFrame::from_store(lesson::chain()?.store())?
                .procedure(
                    GraphProcedureExpr::new("pagerank", ExecutionMode::MutateNodeProperty)
                        .with_input("mutateProperty", "rank"),
                )
                .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stats))
                .compile_task_frame(1)?;
            server.run_graph(
                ranked,
                lesson::OWNER,
                Arc::new(InMemoryGraphCatalog::new()),
                TerminationFlag::running_true(),
            )?;
            println!("Press Enter to run the jobs again, or q then Enter to quit.");
            let mut line = String::new();
            if std::io::stdin().read_line(&mut line)? == 0 || line.trim() == "q" {
                return Ok(());
            }
        }
    }
    run_jobs(&server, 1)
}

fn run_jobs(server: &FormServer, stop_after: usize) -> lesson::ExampleResult {
    let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
    let projected = lesson::chain()?;
    let misnamed = GraphFrame::from_store(projected.store())?
        .procedure(GraphProcedureExpr::new("dijkstra", ExecutionMode::Stream))
        .compile_task_frame(1)?;
    for frame in [lesson::traversal_frame(&projected)?, misnamed] {
        server.run_graph(
            frame,
            lesson::OWNER,
            Arc::clone(&catalog),
            TerminationFlag::running_true(),
        )?;
    }
    println!("1. The Form Server's daemon after two graph jobs:");
    let jobs = server.task_daemon().jobs();
    let jobs = &jobs[jobs.len() - 2..];
    for job in jobs {
        println!(
            "  {}",
            job.to_string().replacen(job.job_id.as_string(), "<job>", 1)
        );
    }
    assert_eq!(jobs[0].state, TaskJobState::Succeeded);
    assert_eq!(jobs[1].state, TaskJobState::Failed);
    println!(
        "  the failed job's error: {}",
        jobs[1].error.as_deref().unwrap_or("none")
    );

    println!("\n2. A long job, started on a thread of its own and stopped by id:");
    let large = Arc::new(DefaultGraphStore::random(&RandomGraphConfig {
        seed: Some(7),
        node_count: 2_000,
        relationships: vec![RandomRelationshipConfig::new("LINK", 0.005)],
        ..RandomGraphConfig::default()
    })?);
    let mut plan = GraphFrame::from_store(large)?.plan();
    for _ in 0..6 {
        plan = plan.procedure(
            GraphProcedureExpr::new("pagerank", ExecutionMode::Stats)
                .with_input("maxIterations", 200)
                .with_input("tolerance", 1e-300),
        );
    }
    let job = plan.compile_task_frame(1)?.into_job(lesson::OWNER)?;
    let daemon = server.task_daemon();
    let handle = daemon.spawn(
        job,
        GraphStageEvaluator::new(ShellEvaluator::new(lesson::OWNER)),
        TerminationFlag::running_true(),
    )?;
    let job_id = handle.job_id().clone();

    // Leave at least one call pending when the daemon receives the stop.
    let running = loop {
        let status = daemon.status(&job_id).ok_or("the daemon lost the job")?;
        if status.calls().len() >= stop_after || status.state.is_terminal() {
            break status;
        }
        thread::sleep(Duration::from_millis(1));
    };
    assert_eq!(
        running.state,
        TaskJobState::Running,
        "the job ended: {:?}",
        running.error
    );
    println!(
        "  while running: {}, in {}",
        running.state.as_str(),
        running.stage.as_deref().unwrap_or("no stage")
    );
    let before = daemon.stop(&job_id)?;
    println!("  stop requested while the job was {}", before.as_str());
    let receipt = handle.wait();

    assert_eq!(receipt.state(), TaskJobState::Canceled);
    let calls = receipt.calls();
    let completed = calls
        .iter()
        .filter(|call| call.outcome == TaskCallOutcome::Completed)
        .count();
    let canceled = calls
        .iter()
        .filter(|call| call.outcome == TaskCallOutcome::Canceled)
        .count();
    assert!(completed >= 1 && canceled >= 1);
    assert_eq!(completed + canceled, 6);
    println!(
        "  ended {}: {completed} call(s) completed, {canceled} canceled",
        receipt.state().as_str()
    );
    let stop_entry = receipt
        .trace()
        .into_iter()
        .find(|line| line.ends_with("stop requested"))
        .ok_or("the ledger has no stop request")?;
    println!("  the ledger records it: {stop_entry}");
    println!("  the daemon now holds {} jobs.", daemon.jobs().len());
    Ok(())
}
