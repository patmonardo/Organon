//! The Shell's evaluator: it does the work of one Task stage.
//!
//! Every call is checked before any call runs. Calls then run in dependency order, each
//! on the graph the call before it left: a mutate call's successor graph
//! replaces the current graph for the calls after it, while the graph the
//! stage began with is never changed. Under a Task context the evaluator
//! reports each call's outcome to the daemon's ledger and keeps nothing of its
//! own between calls. Which stage it works in is its caller's business;
//! GraphFrame drives the stages of graph work.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use super::component::ShellComponentKind;
use super::oculus::{OculusCall, OculusPipeline};
use super::plan::{ShellCall, ShellPlan};
use super::PipelineGraph;
use crate::collections::dataset::core::DatasetOrb;
use crate::procedures::pipelines::{
    shared_in_memory_pipeline_catalog, shared_pipeline_model_store, AnyMap, PipelineApplications,
    PipelineModelStore, PipelineRepository,
};
use crate::projection::eval::algorithm::{algorithm, ExecutionMode};
use crate::projection::eval::pipeline::PipelineCatalog;
use crate::task::evaluator::TaskExecutionContext;
use crate::task::ledger::{TaskCallOutcome, TaskObservation};
use crate::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
use crate::types::graph_store::DefaultGraphStore;
use crate::types::user::User;

/// The name a pipeline call's graph has within its own request.
const PIPELINE_GRAPH: &str = "shell";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShellError {
    #[error("Shell evaluation was canceled")]
    Canceled,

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
    /// The run's Dataset, including admitted artifacts, when Oculus ran.
    pub dataset: Option<DatasetOrb>,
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
    oculus: Option<Arc<OculusPipeline>>,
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
            oculus: None,
        }
    }

    /// Each evaluation starts from the bound Dataset and owns its changes.
    pub fn with_oculus(mut self, pipeline: OculusPipeline) -> Self {
        self.oculus = Some(Arc::new(pipeline));
        self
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
        self.evaluate(plan, graph, None, None)
    }

    /// Run a plan as the work of a Task stage, reporting every call's outcome
    /// to the stage's context. The caller opens and closes the stage.
    pub fn run_observed(
        &self,
        plan: &ShellPlan,
        graph: Arc<DefaultGraphStore>,
        context: &TaskExecutionContext<'_>,
    ) -> Result<ShellRun, ShellError> {
        self.evaluate(plan, graph, Some(context), None)
    }

    /// GraphFrame supplies the graph it compiled for this plan.
    pub(crate) fn run_pipeline_observed(
        &self,
        plan: &ShellPlan,
        pipeline: &PipelineGraph,
        graph: Arc<DefaultGraphStore>,
        context: &TaskExecutionContext<'_>,
    ) -> Result<ShellRun, ShellError> {
        self.evaluate(plan, graph, Some(context), Some(pipeline))
    }

    /// Check a call's configuration without running it.
    pub fn check(&self, call: &ShellCall) -> Result<(), ShellError> {
        Self::prepare(call, self.oculus.as_deref(), None).map(|_| ())
    }

    fn prepare<'a>(
        call: &ShellCall,
        oculus: Option<&'a OculusPipeline>,
        model: Option<&Arc<super::sml::PreparedModel>>,
    ) -> Result<Option<OculusCall<'a>>, ShellError> {
        let component = call.component();
        let configuration = |message: String| ShellError::Configuration {
            component: component.name(),
            message,
        };
        if let Some(operation) = component.oculus_operation() {
            return OculusCall::prepare(call, operation, oculus, model)
                .map(Some)
                .map_err(configuration);
        }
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
        }?;
        Ok(None)
    }

    fn evaluate(
        &self,
        plan: &ShellPlan,
        mut graph: Arc<DefaultGraphStore>,
        context: Option<&TaskExecutionContext<'_>>,
        pipeline: Option<&PipelineGraph>,
    ) -> Result<ShellRun, ShellError> {
        // Direct Shell runs use the same named Frame dependencies as TaskD jobs.
        let compiled;
        let pipeline = if pipeline.is_none()
            && (self.oculus.as_ref().is_some_and(|p| p.has_analyses())
                || plan
                    .calls()
                    .iter()
                    .any(|call| call.component().requires_analysis()))
        {
            compiled = PipelineGraph::compile(plan, self.oculus.clone()).map_err(|e| {
                ShellError::Configuration {
                    component: "analytics",
                    message: e.to_string(),
                }
            })?;
            Some(&compiled)
        } else {
            pipeline
        };
        let calls = plan.calls();
        let oculus = pipeline
            .and_then(|p| p.oculus.as_deref())
            .or(self.oculus.as_deref());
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

        let mut prepared = Vec::with_capacity(calls.len());
        for (index, call) in calls.iter().enumerate() {
            match Self::prepare(call, oculus, pipeline.and_then(|p| p.models.get(&index))) {
                Ok(binding) => prepared.push(binding),
                Err(error) => {
                    // The Form pairs outcomes with operators in plan order,
                    // including calls skipped during configuration checks.
                    for step in 0..calls.len() {
                        if step == index {
                            report(step, TaskCallOutcome::Failed, Some(error.to_string()));
                        } else {
                            report(step, TaskCallOutcome::Skipped, None);
                        }
                    }
                    return Err(error);
                }
            }
        }

        let mut dataset = None;
        let mut outputs = vec![None; calls.len()];
        let ordered =
            |position: usize| pipeline.map_or(position, |p| p.execution_order()[position]);
        let mut pending = (0..calls.len()).map(ordered);
        while let Some(index) = pending.next() {
            let call = &calls[index];
            if context.is_some_and(|context| !context.is_running()) {
                for rest in std::iter::once(index).chain(pending) {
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
            let result = match &prepared[index] {
                Some(oculus) => oculus
                    .mediate(&mut dataset, &graph)
                    .map(|output| (output, None))
                    .map_err(|message| ShellError::Execution {
                        component: call.component().name(),
                        message,
                    }),
                None => self.execute(call, &graph),
            };
            match result {
                Ok((output, successor)) => {
                    report(
                        index,
                        TaskCallOutcome::Completed,
                        if call.component().oculus_operation().is_some() {
                            output["judgment"]
                                .as_str()
                                .or_else(|| output["frame"].as_str())
                                .map(|j| format!("Analytics {j}"))
                        } else {
                            describe(&output, successor.is_some())
                        },
                    );
                    if let Some(successor) = successor {
                        graph = successor;
                    }
                    outputs[index] = Some(ShellCallOutput {
                        component: call.component().name(),
                        mode: call.mode().as_str(),
                        output,
                    });
                }
                Err(error) => {
                    report(index, TaskCallOutcome::Failed, Some(error.to_string()));
                    for rest in pending {
                        report(rest, TaskCallOutcome::Skipped, None);
                    }
                    return Err(error);
                }
            }
        }

        Ok(ShellRun {
            dataset,
            calls: outputs
                .into_iter()
                .map(|output| output.expect("completed Shell call"))
                .collect(),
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

        // Some pipeline application paths still report failure by panicking.
        let output = catch_unwind(AssertUnwindSafe(|| {
            let g = PIPELINE_GRAPH;
            match (operation, mode) {
                ("node_classification.train", ExecutionMode::Train) => {
                    to_value(applications.node_classification_train(g, config))
                }
                ("node_classification.predict", ExecutionMode::Stream) => {
                    to_value(applications.node_classification_predict_stream(g, config)?)
                }
                ("node_classification.predict", ExecutionMode::MutateNodeProperty) => {
                    to_value(applications.node_classification_predict_mutate(g, config)?)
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

#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(
            error.to_string(),
            "node_classification.predict failed: Trained node classification model not found: shell-test/absent-model"
        );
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
