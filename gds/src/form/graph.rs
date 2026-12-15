//! The Form Server's GraphFrame: graph work leaves and returns through it.
//!
//! The Form Server decides the plan, and its GraphFrame is itself. A
//! GraphFrame plan compiles to a TaskFrame; `FormServer::run_graph` hands that
//! TaskFrame to its TaskDaemon, where the Shell does the work of its seed and
//! compute stages, and takes the return back as the Form Server's own
//! activity. When the plan names an output graph, the Form Server writes the
//! returned graph to its catalog; no TaskFrame stage writes the catalog.
//!
//! Forms and plans built directly on a `GraphFrame` share the same submission
//! and publication path, including Forms with a bound Oculus pipeline.

use std::sync::Arc;

use super::service::FormServer;
use crate::collections::graphframe::{GraphExecutionIntent, GraphStageEvaluator};
use crate::shell::{OculusPipeline, ShellEvaluator, ShellRun};
use crate::task::concurrency::TerminationFlag;
use crate::task::frame::TaskFrame;
use crate::task::job::{TaskJobReceipt, TaskJobState};
use crate::task::spec::TaskSpecError;
use crate::types::catalog::GraphCatalog;

/// What graph work returns to the Form Server.
pub struct GraphReturn {
    /// The TaskDaemon's receipt: the job's state, its ledger and, when the job
    /// succeeded, the Shell run with the resulting graph.
    pub receipt: TaskJobReceipt<ShellRun>,
    /// The catalog name the Form Server wrote the resulting graph under.
    pub persisted_as: Option<String>,
}

impl FormServer {
    /// Run a GraphFrame plan's TaskFrame for `owner` and take its return back.
    ///
    /// The resulting graph is persisted only when the job succeeded and its
    /// plan named an output graph.
    pub fn run_graph(
        &self,
        task_frame: TaskFrame<GraphExecutionIntent>,
        owner: &str,
        catalog: Arc<dyn GraphCatalog>,
        termination: TerminationFlag,
    ) -> Result<GraphReturn, TaskSpecError> {
        self.run_graph_bound(task_frame, owner, catalog, termination, None)
    }

    pub(super) fn run_graph_bound(
        &self,
        task_frame: TaskFrame<GraphExecutionIntent>,
        owner: &str,
        catalog: Arc<dyn GraphCatalog>,
        termination: TerminationFlag,
        oculus: Option<OculusPipeline>,
    ) -> Result<GraphReturn, TaskSpecError> {
        let output_name = task_frame.program().persist_as().map(str::to_owned);
        let job = task_frame.into_job(owner)?;
        let mut shell = ShellEvaluator::new(owner);
        if let Some(pipeline) = oculus {
            shell = shell.with_oculus(pipeline);
        }
        let stages = GraphStageEvaluator::new(shell);
        let receipt = self.task_daemon().run(job, &stages, termination);

        let persisted_as = match (output_name, receipt.output()) {
            (Some(name), Some(run)) if receipt.state() == TaskJobState::Succeeded => {
                catalog.set(&name, Arc::clone(&run.graph));
                Some(name)
            }
            _ => None,
        };
        Ok(GraphReturn {
            receipt,
            persisted_as,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::graphframe::{GraphFrame, GraphProcedureExpr};
    use crate::projection::eval::algorithm::ExecutionMode;
    use crate::types::catalog::InMemoryGraphCatalog;
    use crate::types::graph_store::{DefaultGraphStore, GraphStore};
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn store() -> Arc<DefaultGraphStore> {
        Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig {
                seed: Some(21),
                node_count: 10,
                relationships: vec![RandomRelationshipConfig::new("REL", 0.6)],
                ..RandomGraphConfig::default()
            })
            .unwrap(),
        )
    }

    fn ranking(store: &Arc<DefaultGraphStore>) -> crate::collections::graphframe::GraphFramePlan {
        GraphFrame::from_store(Arc::clone(store))
            .unwrap()
            .procedure(
                GraphProcedureExpr::new("pagerank", ExecutionMode::MutateNodeProperty)
                    .with_input("mutateProperty", "rank"),
            )
    }

    #[test]
    fn the_form_server_persists_the_returned_graph_under_the_output_name() {
        let store = store();
        let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
        let frame = ranking(&store)
            .persist_as("ranked")
            .compile_task_frame(1)
            .unwrap();

        let graph_return = FormServer::new()
            .run_graph(
                frame,
                "organon",
                Arc::clone(&catalog),
                TerminationFlag::running_true(),
            )
            .unwrap();

        assert_eq!(graph_return.receipt.state(), TaskJobState::Succeeded);
        assert_eq!(graph_return.persisted_as.as_deref(), Some("ranked"));
        let run = graph_return.receipt.output().unwrap();
        let persisted = catalog
            .get("ranked")
            .expect("the Form Server writes the graph");
        assert!(Arc::ptr_eq(&persisted, &run.graph));
        assert!(persisted.has_node_property("rank"));
        assert!(!store.has_node_property("rank"));
    }

    #[test]
    fn the_form_servers_daemon_knows_every_graph_job_it_ran() {
        let store = store();
        let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
        let server = FormServer::new();
        let mut job_ids = Vec::new();
        for frame in [
            ranking(&store).compile_task_frame(1).unwrap(),
            ranking(&store)
                .procedure(GraphProcedureExpr::new("dijkstra", ExecutionMode::Stream))
                .compile_task_frame(1)
                .unwrap(),
        ] {
            let graph_return = server
                .run_graph(
                    frame,
                    "organon",
                    Arc::clone(&catalog),
                    TerminationFlag::running_true(),
                )
                .unwrap();
            job_ids.push(graph_return.receipt.job_id().clone());
        }

        let jobs = server.task_daemon().jobs();
        assert_eq!(
            jobs.iter().map(|job| &job.job_id).collect::<Vec<_>>(),
            job_ids.iter().collect::<Vec<_>>()
        );
        assert_eq!(jobs[0].state, TaskJobState::Succeeded);
        assert_eq!(jobs[0].calls().len(), 1);
        assert_eq!(jobs[1].state, TaskJobState::Failed);
        assert_eq!(jobs[1].owner, "organon");
    }

    #[test]
    fn an_unnamed_or_failed_return_is_not_persisted() {
        let store = store();
        let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
        let server = FormServer::new();
        let unnamed = ranking(&store).compile_task_frame(1).unwrap();
        let failing = ranking(&store)
            .procedure(GraphProcedureExpr::new("dijkstra", ExecutionMode::Stream))
            .persist_as("ranked")
            .compile_task_frame(1)
            .unwrap();

        for frame in [unnamed, failing] {
            let graph_return = server
                .run_graph(
                    frame,
                    "organon",
                    Arc::clone(&catalog),
                    TerminationFlag::running_true(),
                )
                .unwrap();
            assert!(graph_return.persisted_as.is_none());
        }
        assert!(catalog.list(None, false).is_empty());
    }
}
