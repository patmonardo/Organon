//! GraphFrame's dispatch to the Task system.
//!
//! GraphFrame compiles a graph program into a TaskFrame. The daemon runs that
//! TaskFrame's job with the Shell as its evaluator and returns the receipt,
//! whose ledger records every call the Shell made.

use super::inference::{GraphInferenceConfig, GraphInferenceError, GraphInferenceWorker};

use crate::collections::graphframe::lazy::GraphExecutionIntent;
use crate::shell::{ShellEvaluator, ShellRun};
use crate::task::concurrency::TerminationFlag;
use crate::task::daemon::TaskDaemon;
use crate::task::frame::TaskFrame;
use crate::task::job::TaskJobReceipt;
use crate::task::spec::TaskSpecError;

#[derive(Debug, Clone, Copy, Default)]
pub struct GraphTaskDaemon {
    daemon: TaskDaemon,
}

impl GraphTaskDaemon {
    pub fn new() -> Self {
        Self {
            daemon: TaskDaemon::new(),
        }
    }

    pub fn task_daemon(&self) -> TaskDaemon {
        self.daemon
    }

    /// Starts an opt-in in-process inference worker for this runtime.
    pub fn start_inference(
        &self,
        config: GraphInferenceConfig,
    ) -> Result<GraphInferenceWorker, GraphInferenceError> {
        GraphInferenceWorker::start(self.daemon, config)
    }

    /// Run a GraphFrame's TaskFrame for `owner`, with the Shell doing the work.
    pub fn run(
        &self,
        task_frame: TaskFrame<GraphExecutionIntent>,
        owner: impl Into<String>,
        shell: &ShellEvaluator,
        termination: TerminationFlag,
    ) -> Result<TaskJobReceipt<ShellRun>, TaskSpecError> {
        let job = task_frame.into_job(owner)?;
        Ok(self.daemon.run(job, shell, termination))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::collections::graphframe::frame::GraphFrame;
    use crate::collections::graphframe::GraphProcedureExpr;
    use crate::projection::eval::algorithm::ExecutionMode;
    use crate::task::job::TaskJobState;
    use crate::task::ledger::TaskCallOutcome;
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

    #[test]
    fn runs_a_graph_program_through_the_shell() {
        let store = store();
        let frame = GraphFrame::from_store(Arc::clone(&store))
            .unwrap()
            .procedure(GraphProcedureExpr::new("pagerank", ExecutionMode::Stream))
            .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stats))
            .compile_task_frame(1)
            .unwrap();

        let receipt = GraphTaskDaemon::new()
            .run(
                frame,
                "organon",
                &ShellEvaluator::new("organon"),
                TerminationFlag::running_true(),
            )
            .unwrap();

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        let calls = receipt.calls();
        assert_eq!(
            calls
                .iter()
                .map(|call| (call.component.as_str(), call.mode.as_str(), call.outcome))
                .collect::<Vec<_>>(),
            vec![
                ("pagerank", "stream", TaskCallOutcome::Completed),
                ("wcc", "stats", TaskCallOutcome::Completed),
            ]
        );
        let run = receipt.output().unwrap();
        let scores = run.calls[0].output["scores"].as_array().unwrap();
        assert_eq!(scores.len(), store.node_count());
        assert!(Arc::ptr_eq(&run.graph, &store));
    }

    #[test]
    fn a_mutate_call_hands_its_graph_to_the_calls_after_it() {
        let store = store();
        let frame = GraphFrame::from_store(Arc::clone(&store))
            .unwrap()
            .procedure(
                GraphProcedureExpr::new("pagerank", ExecutionMode::MutateNodeProperty)
                    .with_input("mutateProperty", "rank"),
            )
            .procedure(
                GraphProcedureExpr::new("knn", ExecutionMode::Stream)
                    .with_input("node_property", "rank")
                    .with_input("top_k", 2),
            )
            .compile_task_frame(1)
            .unwrap();

        let receipt = GraphTaskDaemon::new()
            .run(
                frame,
                "organon",
                &ShellEvaluator::new("organon"),
                TerminationFlag::running_true(),
            )
            .unwrap();

        assert_eq!(
            receipt.state(),
            TaskJobState::Succeeded,
            "{:?}",
            receipt.error()
        );
        let run = receipt.output().unwrap();
        assert!(run.graph.has_node_property("rank"));
        assert!(!store.has_node_property("rank"));
        assert!(!run.calls[1].output.is_null());
    }
}
