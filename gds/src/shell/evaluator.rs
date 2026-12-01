//! The Shell's evaluator: it does the work of one Task stage.
//!
//! Every call is checked before any call runs. Calls then run in order, each
//! on the graph the call before it left: a mutate call's successor graph
//! replaces the current graph for the calls after it, while the graph the
//! stage began with is never changed. Under a Task context the evaluator
//! reports each call's outcome to the daemon's ledger and keeps nothing of its
//! own between calls.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use super::component::ShellComponentKind;
use super::plan::{ShellCall, ShellPlan};
use crate::collections::graphframe::GraphExecutionIntent;
use crate::procedures::pipelines::{
    shared_in_memory_pipeline_catalog, shared_pipeline_model_store, AnyMap, PipelineApplications,
    PipelineModelStore, PipelineRepository,
};
use crate::projection::eval::algorithm::{algorithm, ExecutionMode};
use crate::projection::eval::pipeline::PipelineCatalog;
use crate::projection::Orientation;
use crate::task::evaluator::{TaskEvaluator, TaskExecutionContext};
use crate::task::ledger::{TaskCallOutcome, TaskObservation};
use crate::task::runtime::TaskFrameKind;
use crate::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use crate::types::graph_store::DefaultGraphStore;
use crate::types::user::User;

/// The name a pipeline call's graph has within its own request.
const PIPELINE_GRAPH: &str = "shell";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShellError {
    #[error("Shell evaluation was canceled")]
    Canceled,

    #[error("selected GraphFrame views require a GraphStore view adapter")]
    SelectedViewUnsupported,

    #[error("{component} configuration: {message}")]
    Configuration {
        component: &'static str,
        message: String,
    },

    #[error("{component} failed: {message}")]
    Execution {
        component: &'static str,
        message: String,
    },
}

impl ShellError {
    pub fn classification(&self) -> &'static str {
        match self {
            Self::Canceled => "cancellation",
            Self::SelectedViewUnsupported => "objective",
            Self::Configuration { .. } => "configuration",
            Self::Execution { .. } => "execution",
        }
    }
}

/// What one completed call returned.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellCallOutput {
    pub component: &'static str,
    pub mode: &'static str,
    pub output: Value,
}

impl ShellCallOutput {
    /// Read the output as the type its Component produced.
    pub fn decode<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        T::deserialize(&self.output)
    }
}

/// The outputs of a completed plan and the graph it left.
#[derive(Debug, Clone)]
pub struct ShellRun {
    pub calls: Vec<ShellCallOutput>,
    /// The graph after the last mutate call; the input graph when no call
    /// mutated.
    pub graph: Arc<DefaultGraphStore>,
}

impl ShellRun {
    pub fn len(&self) -> usize {
        self.calls.len()
    }

    pub fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }
}

#[derive(Clone)]
pub struct ShellEvaluator {
    user: User,
    pipeline_catalog: Arc<PipelineCatalog>,
    model_store: Arc<PipelineModelStore>,
}

impl ShellEvaluator {
    /// An evaluator acting for `user` against the shared pipeline and model
    /// stores.
    pub fn new(user: impl Into<User>) -> Self {
        Self::with_stores(
            user,
            shared_in_memory_pipeline_catalog(),
            shared_pipeline_model_store(),
        )
    }

    pub fn with_stores(
        user: impl Into<User>,
        pipeline_catalog: Arc<PipelineCatalog>,
        model_store: Arc<PipelineModelStore>,
    ) -> Self {
        Self {
            user: user.into(),
            pipeline_catalog,
            model_store,
        }
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    /// Run a plan outside any Task.
    pub fn run(
        &self,
        plan: &ShellPlan,
        graph: Arc<DefaultGraphStore>,
    ) -> Result<ShellRun, ShellError> {
        self.evaluate(plan, graph, None)
    }

    /// Check a call's configuration without running it.
    pub fn check(&self, call: &ShellCall) -> Result<(), ShellError> {
        let component = call.component();
        let configuration = |message: String| ShellError::Configuration {
            component: component.name(),
            message,
        };
        match component.kind() {
            ShellComponentKind::Algorithm => algorithm(component.name())
                .expect("Shell Components name catalog algorithms")
                .check(&Value::Object(call.config().clone()))
                .map_err(|error| configuration(error.to_string())),
            ShellComponentKind::Pipeline => {
                let required = if call.mode() == ExecutionMode::Train {
                    "pipeline"
                } else {
                    "modelName"
                };
                match call.config().get(required) {
                    Some(Value::String(value)) if !value.trim().is_empty() => Ok(()),
                    _ => Err(configuration(format!("`{required}` is required"))),
                }
            }
        }
    }

    fn evaluate(
        &self,
        plan: &ShellPlan,
        mut graph: Arc<DefaultGraphStore>,
        context: Option<&TaskExecutionContext<'_>>,
    ) -> Result<ShellRun, ShellError> {
        let calls = plan.calls();
        let report = |index: usize, outcome: TaskCallOutcome, detail: Option<String>| {
            if let Some(context) = context {
                context.observe(TaskObservation::CallEnded {
                    index,
                    component: calls[index].component().name().to_string(),
                    mode: calls[index].mode().as_str().to_string(),
                    outcome,
                    detail,
                });
            }
        };

        for (index, call) in calls.iter().enumerate() {
            if let Err(error) = self.check(call) {
                report(index, TaskCallOutcome::Failed, Some(error.to_string()));
                for other in (0..calls.len()).filter(|other| *other != index) {
                    report(other, TaskCallOutcome::Skipped, None);
                }
                return Err(error);
            }
        }

        let mut outputs = Vec::with_capacity(calls.len());
        for (index, call) in calls.iter().enumerate() {
            if context.is_some_and(|context| !context.is_running()) {
                for rest in index..calls.len() {
                    report(rest, TaskCallOutcome::Canceled, None);
                }
                return Err(ShellError::Canceled);
            }
            if let Some(context) = context {
                context.observe(TaskObservation::CallBegun {
                    index,
                    component: call.component().name().to_string(),
                    mode: call.mode().as_str().to_string(),
                });
            }
            match self.execute(call, &graph) {
                Ok((output, successor)) => {
                    report(
                        index,
                        TaskCallOutcome::Completed,
                        describe(&output, successor.is_some()),
                    );
                    if let Some(successor) = successor {
                        graph = successor;
                    }
                    outputs.push(ShellCallOutput {
                        component: call.component().name(),
                        mode: call.mode().as_str(),
                        output,
                    });
                }
                Err(error) => {
                    report(index, TaskCallOutcome::Failed, Some(error.to_string()));
                    for rest in index + 1..calls.len() {
                        report(rest, TaskCallOutcome::Skipped, None);
                    }
                    return Err(error);
                }
            }
        }

        Ok(ShellRun {
            calls: outputs,
            graph,
        })
    }

    fn execute(
        &self,
        call: &ShellCall,
        graph: &Arc<DefaultGraphStore>,
    ) -> Result<(Value, Option<Arc<DefaultGraphStore>>), ShellError> {
        let component = call.component();
        let failed = |message: String| ShellError::Execution {
            component: component.name(),
            message,
        };
        match component.kind() {
            ShellComponentKind::Algorithm => {
                let run = algorithm(component.name())
                    .expect("Shell Components name catalog algorithms")
                    .run(graph, &Value::Object(call.config().clone()), call.mode())
                    .map_err(|error| failed(error.to_string()))?;
                Ok((run.output, run.successor))
            }
            ShellComponentKind::Pipeline => self
                .execute_pipeline(component.name(), call.mode(), call.config(), graph)
                .map_err(failed),
        }
    }

    fn execute_pipeline(
        &self,
        operation: &str,
        mode: ExecutionMode,
        config: &Map<String, Value>,
        graph: &Arc<DefaultGraphStore>,
    ) -> Result<(Value, Option<Arc<DefaultGraphStore>>), String> {
        let graphs: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
        graphs.set(PIPELINE_GRAPH, Arc::clone(graph));
        let applications = PipelineApplications::new_with_runtime_dependencies(
            self.user.clone(),
            PipelineRepository::new(Arc::clone(&self.pipeline_catalog)),
            Arc::clone(&graphs),
            Arc::clone(&self.model_store),
        );
        let config: AnyMap = config
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();

        // The pipeline applications report failure by panicking.
        let output = catch_unwind(AssertUnwindSafe(|| {
            let g = PIPELINE_GRAPH;
            match (operation, mode) {
                ("node_classification.train", ExecutionMode::Train) => {
                    to_value(applications.node_classification_train(g, config))
                }
                ("node_classification.predict", ExecutionMode::Stream) => {
                    to_value(applications.node_classification_predict_stream(g, config))
                }
                ("node_classification.predict", ExecutionMode::MutateNodeProperty) => {
                    to_value(applications.node_classification_predict_mutate(g, config))
                }
                ("node_regression.train", ExecutionMode::Train) => {
                    to_value(applications.node_regression_train(g, config))
                }
                ("node_regression.predict", ExecutionMode::Stream) => {
                    to_value(applications.node_regression_predict_stream(g, config))
                }
                ("node_regression.predict", ExecutionMode::MutateNodeProperty) => {
                    to_value(applications.node_regression_predict_mutate(g, config))
                }
                ("link_prediction.train", ExecutionMode::Train) => {
                    to_value(applications.link_prediction_train(g, config))
                }
                ("link_prediction.predict", ExecutionMode::Stream) => {
                    to_value(applications.link_prediction_stream(g, config))
                }
                _ => Err(format!("{operation} has no {} operation", mode.as_str())),
            }
        }))
        .map_err(|panic| {
            panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|text| text.to_string()))
                .unwrap_or_else(|| format!("{operation} failed"))
        })??;

        let successor = mode
            .is_in_memory_mutation()
            .then(|| graphs.get(PIPELINE_GRAPH))
            .flatten();
        Ok((output, successor))
    }
}

fn to_value(rows: impl Serialize) -> Result<Value, String> {
    serde_json::to_value(rows).map_err(|error| format!("output did not serialize: {error}"))
}

/// A short account of an output for the ledger.
fn describe(output: &Value, mutated: bool) -> Option<String> {
    let mut parts = Vec::new();
    if let Value::Array(rows) = output {
        parts.push(format!("rows={}", rows.len()));
    }
    if mutated {
        parts.push("graph mutated".to_string());
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// The stage a Shell plan runs as: the workflow's compute stage when it has
/// one, otherwise its first stage.
fn compute_stage(context: &TaskExecutionContext<'_>) -> String {
    let stages = context.spec().workflow().frames();
    stages
        .iter()
        .find(|stage| stage.image_spec().kind() == TaskFrameKind::GraphAlgorithm)
        .or_else(|| stages.first())
        .map(|stage| stage.pipeline().to_string())
        .unwrap_or_else(|| "shell".to_string())
}

impl TaskEvaluator<GraphExecutionIntent> for ShellEvaluator {
    type Output = ShellRun;
    type Error = ShellError;

    fn error_classification(&self, error: &Self::Error) -> &'static str {
        error.classification()
    }

    fn evaluate(
        &self,
        intent: &GraphExecutionIntent,
        context: &TaskExecutionContext<'_>,
    ) -> Result<Self::Output, Self::Error> {
        let view = intent.view_spec();
        if !view.relationship_types().is_empty()
            || !view.relationship_property_selectors().is_empty()
            || view.orientation() != Orientation::Natural
        {
            return Err(ShellError::SelectedViewUnsupported);
        }

        let stage = compute_stage(context);
        context.observe(TaskObservation::StageBegun {
            stage: stage.clone(),
        });
        let result = self.evaluate(intent.program(), Arc::clone(intent.store()), Some(context));
        context.observe(TaskObservation::StageEnded { stage });
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::graphframe::{GraphFrame, GraphProcedureExpr};
    use crate::task::concurrency::TerminationFlag;
    use crate::task::daemon::TaskDaemon;
    use crate::task::job::TaskJobState;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn graph() -> Arc<DefaultGraphStore> {
        Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig {
                seed: Some(5),
                node_count: 8,
                relationships: vec![RandomRelationshipConfig::new("REL", 0.6)],
                ..RandomGraphConfig::default()
            })
            .unwrap(),
        )
    }

    #[test]
    fn a_call_that_fails_its_check_leaves_every_call_unrun() {
        let job = GraphFrame::from_store(graph())
            .unwrap()
            .procedure(GraphProcedureExpr::new("wcc", ExecutionMode::Stream))
            .procedure(GraphProcedureExpr::new("dijkstra", ExecutionMode::Stream))
            .compile_job("shell-test", 1)
            .unwrap();

        let receipt = TaskDaemon::new().run(
            job,
            &ShellEvaluator::new("shell-test"),
            TerminationFlag::running_true(),
        );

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

    #[test]
    fn a_pipeline_call_reports_a_missing_model_as_its_failure() {
        let plan = ShellPlan::new()
            .call("node_classification.predict", ExecutionMode::Stream)
            .unwrap()
            .with("modelName", "absent-model")
            .finish();

        let error = ShellEvaluator::new("shell-test")
            .run(&plan, graph())
            .unwrap_err();

        assert_eq!(error.classification(), "execution");
        assert!(error
            .to_string()
            .starts_with("node_classification.predict failed"));
    }

    #[test]
    fn a_pipeline_call_without_its_required_setting_is_refused() {
        let plan = ShellPlan::new()
            .call("node_classification.train", ExecutionMode::Train)
            .unwrap()
            .finish();

        let error = ShellEvaluator::new("shell-test")
            .run(&plan, graph())
            .unwrap_err();

        assert_eq!(
            error,
            ShellError::Configuration {
                component: "node_classification.train",
                message: "`pipeline` is required".to_string(),
            }
        );
    }
}
