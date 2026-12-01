//! GraphFrame's dispatch to the Task system.
//!
//! GraphFrame compiles a graph program into a TaskFrame. The daemon runs that
//! TaskFrame's job, and `GraphStageEvaluator` does the work of each declared
//! stage in order: seed settles the graph view, compute runs the Shell plan,
//! and persist puts the resulting graph into the catalog. Every stage and
//! every Shell call is reported to the job's ledger.

use std::sync::Arc;

use super::inference::{GraphInferenceConfig, GraphInferenceError, GraphInferenceWorker};
use super::lazy::GraphExecutionIntent;
use super::task::{COMPUTE_STAGE, PERSIST_STAGE, SEED_STAGE};
use crate::projection::Orientation;
use crate::shell::{ShellError, ShellEvaluator, ShellRun};
use crate::task::concurrency::TerminationFlag;
use crate::task::daemon::TaskDaemon;
use crate::task::evaluator::{TaskEvaluator, TaskExecutionContext};
use crate::task::frame::TaskFrame;
use crate::task::job::TaskJobReceipt;
use crate::task::ledger::TaskObservation;
use crate::task::spec::TaskSpecError;
use crate::types::catalog::GraphCatalog;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GraphStageError {
    #[error("selected GraphFrame views require a GraphStore view adapter")]
    SelectedViewUnsupported,

    #[error(transparent)]
    Shell(#[from] ShellError),

    #[error("the persist stage has no catalog to write to")]
    NoPersistCatalog,

    #[error("the persist stage has no output graph name; name one with persist_as")]
    NoPersistName,

    #[error("the persist stage ran before the compute stage")]
    PersistBeforeCompute,

    #[error("unknown GraphFrame stage `{0}`")]
    UnknownStage(String),
}

impl GraphStageError {
    pub fn classification(&self) -> &'static str {
        match self {
            Self::SelectedViewUnsupported => "objective",
            Self::Shell(error) => error.classification(),
            Self::NoPersistCatalog | Self::NoPersistName => "persistence",
            Self::PersistBeforeCompute | Self::UnknownStage(_) => "workflow",
        }
    }
}

/// Does the work of every stage of a GraphFrame TaskFrame.
pub struct GraphStageEvaluator<'a> {
    shell: &'a ShellEvaluator,
    catalog: Option<Arc<dyn GraphCatalog>>,
}

impl<'a> GraphStageEvaluator<'a> {
    pub fn new(shell: &'a ShellEvaluator) -> Self {
        Self {
            shell,
            catalog: None,
        }
    }

    /// The catalog the persist stage writes to.
    pub fn with_catalog(mut self, catalog: Arc<dyn GraphCatalog>) -> Self {
        self.catalog = Some(catalog);
        self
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

    fn persist(
        &self,
        intent: &GraphExecutionIntent,
        run: &ShellRun,
        context: &TaskExecutionContext<'_>,
    ) -> Result<(), GraphStageError> {
        let catalog = self
            .catalog
            .as_ref()
            .ok_or(GraphStageError::NoPersistCatalog)?;
        let name = intent.persist_as().ok_or(GraphStageError::NoPersistName)?;
        catalog.set(name, Arc::clone(&run.graph));
        context.observe(TaskObservation::Evidence {
            kind: "graph_catalog_entry".to_string(),
            reference: name.to_string(),
        });
        Ok(())
    }
}

impl TaskEvaluator<GraphExecutionIntent> for GraphStageEvaluator<'_> {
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
                SEED_STAGE => self.seed(intent),
                COMPUTE_STAGE => self
                    .shell
                    .run_observed(intent.program(), Arc::clone(intent.store()), context)
                    .map(|result| run = Some(result))
                    .map_err(GraphStageError::from),
                PERSIST_STAGE => match &run {
                    Some(run) => self.persist(intent, run, context),
                    None => Err(GraphStageError::PersistBeforeCompute),
                },
                _ => Err(GraphStageError::UnknownStage(name.clone())),
            };
            context.observe(TaskObservation::StageEnded { stage: name });
            outcome?;
        }
        Ok(run.unwrap_or_else(|| ShellRun {
            calls: Vec::new(),
            graph: Arc::clone(intent.store()),
        }))
    }
}

#[derive(Clone, Default)]
pub struct GraphTaskDaemon {
    daemon: TaskDaemon,
    catalog: Option<Arc<dyn GraphCatalog>>,
}

impl GraphTaskDaemon {
    pub fn new() -> Self {
        Self::default()
    }

    /// The catalog persist stages write to.
    pub fn with_catalog(mut self, catalog: Arc<dyn GraphCatalog>) -> Self {
        self.catalog = Some(catalog);
        self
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
        let mut stages = GraphStageEvaluator::new(shell);
        if let Some(catalog) = &self.catalog {
            stages = stages.with_catalog(Arc::clone(catalog));
        }
        Ok(self.daemon.run(job, &stages, termination))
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
    use crate::task::job::TaskJobState;
    use crate::task::ledger::TaskCallOutcome;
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

    fn run(frame: TaskFrame<GraphExecutionIntent>) -> TaskJobReceipt<ShellRun> {
        GraphTaskDaemon::new()
            .run(
                frame,
                "organon",
                &ShellEvaluator::new("organon"),
                TerminationFlag::running_true(),
            )
            .unwrap()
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
                    .with_input("node_property", "rank")
                    .with_input("top_k", 2),
            )
            .persist_as("ranked")
            .compile_task_frame(1)
            .unwrap();
        let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());

        let receipt = GraphTaskDaemon::new()
            .with_catalog(Arc::clone(&catalog))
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
        assert_eq!(
            stages_in_ledger(&receipt),
            vec![SEED_STAGE, COMPUTE_STAGE, PERSIST_STAGE]
        );
        let run = receipt.output().unwrap();
        assert!(run.graph.has_node_property("rank"));
        assert!(!store.has_node_property("rank"));
        assert!(!run.calls[1].output.is_null());
        let persisted = catalog.get("ranked").expect("persist writes the graph");
        assert!(Arc::ptr_eq(&persisted, &run.graph));
        assert!(receipt.trace().contains(&format!(
            "#{} evidence graph_catalog_entry ranked",
            receipt
                .ledger()
                .entries()
                .iter()
                .position(|entry| matches!(&entry.observation, TaskObservation::Evidence { .. }))
                .unwrap()
        )));
    }

    #[test]
    fn a_mutating_plan_without_a_catalog_fails_at_its_persist_stage() {
        let frame = GraphFrame::from_store(store())
            .unwrap()
            .procedure(
                GraphProcedureExpr::new("pagerank", ExecutionMode::MutateNodeProperty)
                    .with_input("mutateProperty", "rank"),
            )
            .persist_as("ranked")
            .compile_task_frame(1)
            .unwrap();

        let receipt = run(frame);

        assert_eq!(receipt.state(), TaskJobState::Failed);
        assert_eq!(
            receipt.error(),
            Some("the persist stage has no catalog to write to")
        );
        assert_eq!(receipt.calls()[0].outcome, TaskCallOutcome::Completed);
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
