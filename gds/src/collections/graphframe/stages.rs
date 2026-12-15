//! The work of each stage of a GraphFrame TaskFrame.
//!
//! `GraphStageEvaluator` is what the TaskDaemon runs for a graph job: seed
//! settles the graph view and compute runs the Shell plan, reporting every
//! stage and every Shell call to the job's ledger. The job returns the
//! resulting graph; it does not write the catalog. Taking that return back,
//! and persisting it, is the Form Server's own activity.

use std::sync::Arc;

use super::lazy::GraphExecutionIntent;
use super::task::{COMPUTE_STAGE, SEED_STAGE};
use crate::projection::Orientation;
use crate::shell::{ShellError, ShellEvaluator, ShellRun};
use crate::task::evaluator::{TaskEvaluator, TaskExecutionContext};
use crate::task::ledger::{TaskComponent, TaskObservation};
use crate::types::catalog::GraphMemoryUsage;
use crate::types::graph_store::DefaultGraphStore;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GraphStageError {
    #[error("selected GraphFrame views require a GraphStore view adapter")]
    SelectedViewUnsupported,

    #[error(transparent)]
    Shell(#[from] ShellError),

    #[error("unknown GraphFrame stage `{0}`")]
    UnknownStage(String),
}

impl GraphStageError {
    pub fn classification(&self) -> &'static str {
        match self {
            Self::SelectedViewUnsupported => "objective",
            Self::Shell(error) => error.classification(),
            Self::UnknownStage(_) => "workflow",
        }
    }
}

/// Does the work of every stage of a GraphFrame TaskFrame.
///
/// It owns its Shell, so a graph job can run on a thread of its own
/// (`TaskDaemon::spawn`).
pub struct GraphStageEvaluator {
    shell: ShellEvaluator,
}

impl GraphStageEvaluator {
    pub fn new(shell: ShellEvaluator) -> Self {
        Self { shell }
    }

    fn seed(&self, intent: &GraphExecutionIntent) -> Result<(), GraphStageError> {
        let view = intent.view_spec();
        if !view.relationship_types().is_empty()
            || !view.relationship_property_selectors().is_empty()
            || view.orientation() != Orientation::Natural
        {
            return Err(GraphStageError::SelectedViewUnsupported);
        }
        Ok(())
    }
}

fn store_sample(store: &DefaultGraphStore, output: bool) -> TaskObservation {
    let usage = GraphMemoryUsage::estimate(store);
    TaskObservation::GraphStore {
        output,
        nodes: usage.nodes,
        relationships: usage.relationships,
        estimated_bytes: usage.bytes,
    }
}

impl GraphExecutionIntent {
    /// Read the compiled graph without exporting its inputs or plugin bindings.
    pub(crate) fn component_plan(&self) -> Vec<TaskComponent> {
        let graph = self.pipeline_graph();
        graph
            .execution_order()
            .iter()
            .map(|&index| {
                let call = &self.program().calls()[index];
                TaskComponent {
                    index,
                    component: call.component().name().into(),
                    mode: call.mode().as_str().into(),
                    intension: call.component().intension().map(|i| i.as_str().into()),
                    requires: graph.dependencies().above(&index).copied().collect(),
                }
            })
            .collect()
    }
}

impl TaskEvaluator<GraphExecutionIntent> for GraphStageEvaluator {
    type Output = ShellRun;
    type Error = GraphStageError;

    fn error_classification(&self, error: &Self::Error) -> &'static str {
        error.classification()
    }

    fn evaluate(
        &self,
        intent: &GraphExecutionIntent,
        context: &TaskExecutionContext<'_>,
    ) -> Result<Self::Output, Self::Error> {
        let mut run = None;
        for stage in context.spec().workflow().frames() {
            let name = stage.pipeline().to_string();
            context.observe(TaskObservation::StageBegun {
                stage: name.clone(),
            });
            let outcome = match name.as_str() {
                SEED_STAGE => self.seed(intent).map(|()| {
                    context.observe(TaskObservation::ComponentPlan {
                        components: intent.component_plan(),
                    });
                    context.observe(store_sample(intent.store(), false));
                }),
                COMPUTE_STAGE => self
                    .shell
                    .run_pipeline_observed(
                        intent.program(),
                        intent.pipeline_graph(),
                        Arc::clone(intent.store()),
                        context,
                    )
                    .map(|result| {
                        context.observe(store_sample(&result.graph, true));
                        run = Some(result);
                    })
                    .map_err(GraphStageError::from),
                _ => Err(GraphStageError::UnknownStage(name.clone())),
            };
            context.observe(TaskObservation::StageEnded { stage: name });
            outcome?;
        }
        Ok(run.unwrap_or_else(|| ShellRun {
            calls: Vec::new(),
            dataset: None,
            graph: Arc::clone(intent.store()),
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::collections::graphframe::frame::GraphFrame;
    use crate::collections::graphframe::GraphProcedureExpr;
    use crate::projection::eval::algorithm::ExecutionMode;
    use crate::projection::RelationshipType;
    use crate::task::concurrency::TerminationFlag;
    use crate::task::daemon::TaskDaemon;
    use crate::task::frame::TaskFrame;
    use crate::task::job::{TaskJobReceipt, TaskJobState};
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

    fn run(frame: TaskFrame<GraphExecutionIntent>) -> TaskJobReceipt<ShellRun> {
        TaskDaemon::default().run(
            frame.into_job("organon").unwrap(),
            &GraphStageEvaluator::new(ShellEvaluator::new("organon")),
            TerminationFlag::running_true(),
        )
    }

    fn stages_in_ledger(receipt: &TaskJobReceipt<ShellRun>) -> Vec<String> {
        receipt
            .ledger()
            .entries()
            .iter()
            .filter_map(|entry| match &entry.observation {
                TaskObservation::StageBegun { stage } => Some(stage.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn runs_a_graph_program_through_its_stages() {
        let store = store();
        let frame = GraphFrame::from_store(Arc::clone(&store))
            .unwrap()
            .procedure(GraphProcedureExpr::new("pagerank", ExecutionMode::Stream))
            .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stats))
            .compile_task_frame(1)
            .unwrap();

        let receipt = run(frame);

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert_eq!(stages_in_ledger(&receipt), vec![SEED_STAGE, COMPUTE_STAGE]);
        let calls = receipt.calls();
        assert_eq!(
            calls
                .iter()
                .map(|call| (
                    call.stage.as_deref(),
                    call.component.as_str(),
                    call.mode.as_str(),
                    call.outcome
                ))
                .collect::<Vec<_>>(),
            vec![
                (
                    Some(COMPUTE_STAGE),
                    "pagerank",
                    "stream",
                    TaskCallOutcome::Completed
                ),
                (
                    Some(COMPUTE_STAGE),
                    "wcc",
                    "stats",
                    TaskCallOutcome::Completed
                ),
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
                    .with_input("nodeProperty", "rank")
                    .with_input("topK", 2),
            )
            .persist_as("ranked")
            .compile_task_frame(1)
            .unwrap();

        let receipt = run(frame);

        assert_eq!(
            receipt.state(),
            TaskJobState::Succeeded,
            "{:?}",
            receipt.error()
        );
        // Even a plan that names an output graph runs only seed and compute;
        // the job returns the graph and leaves persisting it to the Form Server.
        assert_eq!(stages_in_ledger(&receipt), vec![SEED_STAGE, COMPUTE_STAGE]);
        let run = receipt.output().unwrap();
        assert!(run.graph.has_node_property("rank"));
        assert!(!store.has_node_property("rank"));
        assert!(!run.calls[1].output.is_null());
    }

    #[test]
    fn a_selected_view_fails_at_the_seed_stage_before_any_call() {
        let frame = GraphFrame::from_store(store())
            .unwrap()
            .select_relationship_type(RelationshipType::of("REL"))
            .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stream))
            .compile_task_frame(1)
            .unwrap();

        let receipt = run(frame);

        assert_eq!(receipt.state(), TaskJobState::Failed);
        assert_eq!(stages_in_ledger(&receipt), vec![SEED_STAGE]);
        assert!(receipt.calls().is_empty());
        assert!(receipt
            .trace()
            .iter()
            .any(|line| line.contains("job failed (objective)")));
    }

    #[test]
    fn a_call_that_fails_its_check_leaves_every_call_unrun() {
        let frame = GraphFrame::from_store(store())
            .unwrap()
            .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stream))
            .procedure(GraphProcedureExpr::new("dijkstra", ExecutionMode::Stream))
            .compile_task_frame(1)
            .unwrap();

        let receipt = run(frame);

        assert_eq!(receipt.state(), TaskJobState::Failed);
        let calls = receipt.calls();
        let wcc = calls.iter().find(|call| call.index == 0).unwrap();
        let dijkstra = calls.iter().find(|call| call.index == 1).unwrap();
        assert_eq!(wcc.outcome, TaskCallOutcome::Skipped);
        assert_eq!(dijkstra.outcome, TaskCallOutcome::Failed);
        assert!(calls.iter().all(|call| call.duration.is_none()));
        assert!(receipt
            .trace()
            .iter()
            .any(|line| line.contains("job failed (configuration)")));
    }
}
