//! Read-only TSJSON observation of an existing TaskDaemon. One local connection
//! reads one snapshot. No commands are accepted and the evaluator never waits
//! for a Dashboard client.

use crate::applications::response::ok;
use crate::task::{TaskDaemon, TaskJobStatus, TaskObservation};
use serde_json::{json, Value};

const HISTORY: usize = 50;
const EVENTS: usize = 48;
const COMPONENTS: usize = 64;

/// Preview and observation use the same limit and declaration indices.
/// A partial graph would leave dangling prerequisite references.
pub(super) fn component_plan(components: &[crate::task::ledger::TaskComponent]) -> Value {
    json!({
        "version": 1,
        "componentCount": components.len(),
        "components": (components.len() <= COMPONENTS).then_some(components),
    })
}

/// Expose execution facts, excluding evaluator payloads, notes, evidence
/// references, failure messages and call details.
fn job(status: TaskJobStatus) -> Value {
    use TaskObservation::*;
    let entries = status.ledger.entries();
    let events: Vec<_> = entries.iter().rev().filter_map(|entry| {
        let observation = match &entry.observation {
            Note { .. } | Evidence { .. } | ComponentPlan { .. } | GraphStore { .. } => return None,
            JobFailed { class, .. } => json!({"event":"job_failed","class":class}),
            CallEnded { index, component, mode, outcome, .. } =>
                json!({"event":"call_ended","index":index,"component":component,"mode":mode,"outcome":outcome}),
            JobBegun | JobEnded { .. } | StageBegun { .. } | StageEnded { .. }
            | CallBegun { .. } | StopRequested => json!(entry.observation),
        };
        Some(json!({
            "sequence": entry.sequence,
            "atMs": entry.at.as_millis(),
            "observation": observation
        }))
    }).take(EVENTS).collect();
    let mut result = json!({
        "id": status.job_id.as_string(),
        "owner": status.owner,
        "task": status.task_name,
        "state": status.state.as_str(),
        "stage": status.stage,
        "stopRequested": status.stop_requested,
        "calls": entries.iter().filter(|e| matches!(e.observation, CallEnded { .. })).count(),
        "events": events,
    });
    // The compiled plan and measured stores outlive the rolling event window.
    for entry in entries {
        match &entry.observation {
            ComponentPlan { components } => {
                result["gdsl"] = component_plan(components);
            }
            GraphStore {
                output,
                nodes,
                relationships,
                estimated_bytes,
            } => {
                let phase = if *output { "output" } else { "input" };
                result["graphStore"][phase] = json!({
                    "nodes": nodes, "relationships": relationships, "estimatedBytes": estimated_bytes,
                });
            }
            _ => {}
        }
    }
    result
}

/// Newest first, including every live job and a bounded history of ended jobs.
pub fn snapshot(daemon: &TaskDaemon) -> Value {
    let statuses = daemon.jobs();
    let total = statuses.len();
    let mut ended = 0;
    let jobs: Vec<_> = statuses
        .into_iter()
        .rev()
        .filter(|status| {
            if status.state.is_terminal() {
                ended += 1;
                ended <= HISTORY
            } else {
                true
            }
        })
        .map(job)
        .collect();
    ok(
        "task.snapshot",
        json!({
            "version": 1, "pid": std::process::id(), "omitted": total - jobs.len(), "jobs": jobs,
        }),
    )
}

#[cfg(unix)]
pub use local::TaskMonitor;

#[cfg(unix)]
mod local {
    use super::*;
    use std::io::{self, ErrorKind, Write};
    use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    /// Hold this guard while serving snapshots. Use a socket in a private directory.
    pub struct TaskMonitor {
        path: PathBuf,
        inode: u64,
        stop: mpsc::Sender<()>,
        worker: Option<thread::JoinHandle<()>>,
    }

    impl TaskMonitor {
        pub fn bind(path: impl AsRef<Path>, daemon: &TaskDaemon) -> io::Result<Self> {
            let path = path.as_ref();
            // A killed session can leave a socket behind. Never displace a
            // listener or unlink an ordinary file.
            if let Ok(meta) = path.symlink_metadata() {
                if meta.file_type().is_socket()
                    && matches!(UnixStream::connect(path), Err(e) if e.kind() == ErrorKind::ConnectionRefused)
                {
                    std::fs::remove_file(path)?;
                }
            }
            let listener = UnixListener::bind(path)?;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
            let inode = path.metadata()?.ino();
            listener.set_nonblocking(true)?;
            let daemon = daemon.clone();
            let (stop, shutdown) = mpsc::channel();
            let worker = thread::Builder::new()
                .name("task-snapshot".into())
                .spawn(move || loop {
                    match listener.accept() {
                        Ok((mut client, _)) => {
                            if client
                                .set_write_timeout(Some(Duration::from_secs(1)))
                                .is_ok()
                            {
                                let _ = client.write_all(snapshot(&daemon).to_string().as_bytes());
                            }
                        }
                        Err(e) if e.kind() == ErrorKind::WouldBlock => {
                            if !matches!(
                                shutdown.recv_timeout(Duration::from_millis(40)),
                                Err(mpsc::RecvTimeoutError::Timeout)
                            ) {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                    if shutdown.try_recv().is_ok() {
                        break;
                    }
                })?;
            Ok(Self {
                path: path.to_owned(),
                inode,
                stop,
                worker: Some(worker),
            })
        }
    }

    impl Drop for TaskMonitor {
        fn drop(&mut self) {
            let _ = self.stop.send(());
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
            if self
                .path
                .symlink_metadata()
                .is_ok_and(|meta| meta.ino() == self.inode)
            {
                let _ = std::fs::remove_file(&self.path);
            }
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    #[test]
    fn the_monitor_separates_computed_stores_from_plans_and_failed_calls() {
        use crate::collections::graphframe::{GraphFrame, GraphProcedureExpr};
        use crate::form::FormServer;
        use crate::projection::eval::algorithm::ExecutionMode;
        use crate::task::concurrency::TerminationFlag;
        use crate::types::catalog::{GraphMemoryUsage, InMemoryGraphCatalog};
        use crate::types::graph_store::DefaultGraphStore;
        use crate::types::random::RandomGraphConfig;
        use std::sync::Arc;

        let server = FormServer::new();
        let store = Arc::new(DefaultGraphStore::random(&RandomGraphConfig::seeded(5)).unwrap());
        let input = GraphMemoryUsage::estimate(&store);
        let run = |frame| {
            server
                .run_graph(
                    frame,
                    "test",
                    Arc::new(InMemoryGraphCatalog::new()),
                    TerminationFlag::running_true(),
                )
                .unwrap();
            snapshot(server.task_daemon())["data"]["jobs"][0].take()
        };
        let ranked = GraphFrame::from_store(Arc::clone(&store))
            .unwrap()
            .procedure(
                GraphProcedureExpr::new("pagerank", ExecutionMode::MutateNodeProperty)
                    .with_input("mutateProperty", "private-rank"),
            )
            .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stats))
            .compile_task_frame(1)
            .unwrap();
        let job = run(ranked);
        assert_eq!(job["state"], "succeeded");
        assert_eq!(job["gdsl"]["components"][1]["requires"], json!([0]));
        assert!(!job.to_string().contains("private-rank"));
        assert_eq!(
            job["graphStore"]["input"],
            json!({
                "nodes":input.nodes, "relationships":input.relationships, "estimatedBytes":input.bytes
            })
        );
        assert_eq!(
            job["graphStore"]["output"]["estimatedBytes"],
            input.bytes + 8 * input.nodes
        );

        let mut plan = GraphFrame::from_store(store).unwrap().plan();
        for _ in 0..COMPONENTS {
            plan = plan.procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stats));
        }
        let failed = plan
            .procedure(GraphProcedureExpr::new("dijkstra", ExecutionMode::Stream))
            .compile_task_frame(1)
            .unwrap();
        let job = run(failed);
        assert_eq!(job["state"], "failed");
        assert_eq!(job["events"].as_array().unwrap().len(), EVENTS);
        assert_eq!(
            job["gdsl"],
            json!({"version":1, "componentCount":COMPONENTS+1, "components":null})
        );
        assert_eq!(job["graphStore"]["input"]["estimatedBytes"], input.bytes);
        assert!(job["graphStore"].get("output").is_none());
    }

    #[test]
    fn a_reader_gets_one_snapshot_and_cannot_displace_an_active_monitor() {
        let path = std::env::temp_dir().join(format!("jobs-{}.sock", uuid::Uuid::new_v4()));
        let daemon = TaskDaemon::new();
        let monitor = TaskMonitor::bind(&path, &daemon).unwrap();
        assert!(TaskMonitor::bind(&path, &TaskDaemon::new()).is_err());
        let read = UnixStream::connect(&path).unwrap();
        let response: Value = serde_json::from_reader(read).unwrap();
        assert_eq!(response, snapshot(&daemon));
        drop(monitor);
        assert!(!path.exists());
    }
}
