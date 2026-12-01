//! The Form's runtime: GraphFrame determines, TaskFrame constitutes, the
//! TaskDaemon runs the job with the Shell.
//!
//! Each linked FormVM operation is prepared here. `DetermineGraph` compiles the
//! Form's operators into a GraphFrame processing contract, `ConstituteTask`
//! reads the TaskFrame it carries, and `ExecuteTask` runs that TaskFrame and
//! keeps the receipt.

use std::collections::HashMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::judgment::{is_runnable_operator, operator_component};
use super::{FormVmOperationKind, LinkedExecutableForm};
use crate::collections::graphframe::feature_grammar::{
    validate_graph_feature_grammar, GraphFeatureCardinality, GraphFeatureGrammarForm,
    GraphFeatureRule, GraphFeatureStratum, GraphFeatureValueType,
};
use crate::collections::graphframe::{
    GraphAgentProcessingContract, GraphAutomationProfile, GraphFeatureGrammarExpr, GraphFrame,
    GraphModelExpr, GraphPlanExpr, GraphProcedureExpr, GraphTaskDaemon,
};
use crate::projection::eval::algorithm::ExecutionMode;
use crate::shell::{ShellComponent, ShellComponentKind, ShellEvaluator};
use crate::task::concurrency::TerminationFlag;
use crate::task::job::TaskJobState;
use crate::task::ledger::{TaskCallRecord, TaskObservation};
use crate::types::catalog::GraphCatalog;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormVmOperationStatus {
    Prepared,
    Delegated,
    Deferred,
    Executed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormVmOperationReceipt {
    pub operation_sequence: u64,
    pub operation: String,
    pub status: FormVmOperationStatus,
    pub evidence_kind: String,
    pub evidence_reference: String,
}

pub struct FormVmRuntimePreparation {
    graph_contract: Option<GraphAgentProcessingContract>,
    evidence_expectation: Option<FormRuntimeEvidenceExpectation>,
    task_submission: Option<FormTaskSubmissionPlan>,
    task_job_receipt: Option<FormTaskJobReceipt>,
    pub receipts: Vec<FormVmOperationReceipt>,
}

impl FormVmRuntimePreparation {
    pub fn graph_contract(&self) -> Option<&GraphAgentProcessingContract> {
        self.graph_contract.as_ref()
    }

    pub fn task_frame(
        &self,
    ) -> Option<&crate::task::frame::TaskFrame<crate::collections::graphframe::GraphExecutionIntent>>
    {
        self.graph_contract
            .as_ref()
            .map(GraphAgentProcessingContract::task_frame)
    }

    pub fn task_submission(&self) -> Option<&FormTaskSubmissionPlan> {
        self.task_submission.as_ref()
    }

    pub fn task_job_receipt(&self) -> Option<&FormTaskJobReceipt> {
        self.task_job_receipt.as_ref()
    }

    pub fn evidence_expectation(&self) -> Option<&FormRuntimeEvidenceExpectation> {
        self.evidence_expectation.as_ref()
    }

    pub fn execute_task(
        &mut self,
        graph_name: &str,
        catalog: Arc<dyn GraphCatalog>,
        termination: TerminationFlag,
    ) -> Result<Option<&FormTaskJobReceipt>, String> {
        let Some(submission_plan) = self.task_submission.as_mut() else {
            return Ok(None);
        };
        let contract = self.graph_contract.take().ok_or_else(|| {
            "Task execution requires an owned Graph processing contract".to_string()
        })?;
        if catalog.get(graph_name).is_none() {
            return Err(format!(
                "graph `{graph_name}` was not found for task execution"
            ));
        }
        let (_, task_frame, _, _, _) = contract.into_parts();
        let shell = ShellEvaluator::new(submission_plan.owner.as_str());
        let receipt = GraphTaskDaemon::new()
            .with_catalog(Arc::clone(&catalog))
            .run(
                task_frame,
                submission_plan.owner.clone(),
                &shell,
                termination,
            )
            .map_err(|error| format!("Graph task daemon rejected the TaskFrame: {error}"))?;
        submission_plan.submitted = true;
        let pipeline_outputs = receipt
            .output()
            .map(|run| {
                run.calls
                    .iter()
                    .filter(|call| {
                        ShellComponent::named(call.component).is_some_and(|component| {
                            component.kind() == ShellComponentKind::Pipeline
                        })
                    })
                    .map(|call| FormTaskPipelineOutput {
                        component: call.component.to_owned(),
                        rows: call.output.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.task_job_receipt = Some(FormTaskJobReceipt {
            job_id: receipt.job_id().to_string(),
            task_name: receipt.task_name().to_string(),
            owner: receipt.owner().to_string(),
            state: receipt.state().as_str().to_string(),
            succeeded: receipt.state() == TaskJobState::Succeeded,
            error: receipt.error().map(ToOwned::to_owned),
            calls: receipt.calls(),
            persisted_graph: receipt.ledger().entries().iter().find_map(|entry| {
                match &entry.observation {
                    TaskObservation::Evidence { kind, reference }
                        if kind == "graph_catalog_entry" =>
                    {
                        Some(reference.clone())
                    }
                    _ => None,
                }
            }),
            trace: receipt.trace(),
            pipeline_outputs,
        });
        if let Some(operation_receipt) = self
            .receipts
            .iter_mut()
            .find(|receipt| receipt.operation == "execute_task")
        {
            operation_receipt.status = FormVmOperationStatus::Executed;
            operation_receipt.evidence_reference = format!(
                "{}:{}:submitted=true",
                submission_plan.runtime, submission_plan.task_name
            );
        }
        Ok(self.task_job_receipt.as_ref())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormRuntimeEvidenceExpectation {
    pub return_policy: String,
    pub expected_outputs: Vec<String>,
}

impl FormRuntimeEvidenceExpectation {
    pub fn requires_persisted_artifact(&self) -> bool {
        self.return_policy == "persisted"
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormTaskJobReceipt {
    pub job_id: String,
    pub task_name: String,
    pub owner: String,
    pub state: String,
    pub succeeded: bool,
    pub error: Option<String>,
    /// The outcome of each Shell call, in plan order.
    pub calls: Vec<TaskCallRecord>,
    /// The catalog name the persist stage wrote the resulting graph under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persisted_graph: Option<String>,
    pub trace: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pipeline_outputs: Vec<FormTaskPipelineOutput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormTaskPipelineOutput {
    pub component: String,
    pub rows: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormTaskSubmissionPlan {
    pub runtime: String,
    pub task_name: String,
    pub owner: String,
    pub submitted: bool,
}

pub trait FormTaskRuntime: Send + Sync {
    fn prepare(
        &self,
        contract: &GraphAgentProcessingContract,
        runtime: &str,
        owner: &str,
    ) -> Result<FormTaskSubmissionPlan, String>;
}

#[derive(Debug, Clone, Default)]
pub struct DeferredGraphTaskRuntime;

impl FormTaskRuntime for DeferredGraphTaskRuntime {
    fn prepare(
        &self,
        contract: &GraphAgentProcessingContract,
        runtime: &str,
        owner: &str,
    ) -> Result<FormTaskSubmissionPlan, String> {
        Ok(FormTaskSubmissionPlan {
            runtime: runtime.to_string(),
            task_name: contract
                .task_frame()
                .task_name()
                .unwrap_or("graphframe::formvm::anonymous")
                .to_string(),
            owner: owner.to_string(),
            submitted: false,
        })
    }
}

pub struct GraphFormRuntimeRequest<'a> {
    pub executable: &'a LinkedExecutableForm,
    pub graph_name: &'a str,
    pub default_input: &'a Value,
    pub op_inputs: &'a HashMap<String, Value>,
    pub execution_mode: ExecutionMode,
    pub catalog: Arc<dyn GraphCatalog>,
}

pub trait GraphFormRuntimeProvider: Send + Sync {
    fn compile(
        &self,
        request: GraphFormRuntimeRequest<'_>,
    ) -> Result<GraphAgentProcessingContract, String>;
}

#[derive(Debug, Clone, Default)]
pub struct DefaultGraphFormRuntimeProvider;

impl GraphFormRuntimeProvider for DefaultGraphFormRuntimeProvider {
    fn compile(
        &self,
        request: GraphFormRuntimeRequest<'_>,
    ) -> Result<GraphAgentProcessingContract, String> {
        let store = request
            .catalog
            .get(request.graph_name)
            .ok_or_else(|| format!("graph `{}` was not found for FormVM", request.graph_name))?;
        let frame = GraphFrame::from_store(store)
            .map_err(|error| format!("GraphFrame determination failed: {error}"))?;
        let grammar_name = format!("formvm.{}", request.executable.form_id);
        let mut plan = frame
            .plan()
            .push_expr(GraphModelExpr::new(format!(
                "{}.runtime-model",
                request.executable.form_id
            )))
            .push_expr(GraphFeatureGrammarExpr::new(grammar_name.clone()).with_version("v1"))
            .push_expr(GraphPlanExpr::new(format!(
                "{}.runtime-plan",
                request.executable.form_id
            )));
        let mut has_algorithms = false;
        let mut has_pipelines = false;
        for candidate in &request.executable.operations {
            let FormVmOperationKind::InvokeOperator { service, operator } = &candidate.kind else {
                continue;
            };
            if !is_runnable_operator(service, operator) {
                continue;
            }
            let (name, default_mode) = if service == "form.algorithms" {
                has_algorithms = true;
                (operator_component(operator), request.execution_mode)
            } else if let Some(component) = form_pipeline_component(operator) {
                has_pipelines = true;
                let mode = if component.supports(request.execution_mode) {
                    request.execution_mode
                } else {
                    component.modes()[0]
                };
                (component.name().to_owned(), mode)
            } else {
                continue;
            };
            // An operator's inputs may name its own mode; the rest is its
            // Component's configuration.
            let inputs = request.op_inputs.get(&name).and_then(Value::as_object);
            let mode = match inputs.and_then(|inputs| inputs.get("mode")) {
                Some(Value::String(mode)) => ExecutionMode::from_name(mode)
                    .ok_or_else(|| format!("operator `{name}` names unknown mode `{mode}`"))?,
                Some(other) => {
                    return Err(format!(
                        "operator `{name}` mode must be a name, not {other}"
                    ))
                }
                None => default_mode,
            };
            let mut procedure = GraphProcedureExpr::new(name.clone(), mode);
            for (key, value) in inputs.into_iter().flatten() {
                if key != "mode" {
                    procedure = procedure.with_input(key, value.clone());
                }
            }
            plan = plan.procedure(procedure);
        }
        if let Some(name) = request
            .default_input
            .get("outputGraphName")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            plan = plan.persist_as(name);
        }
        let profile = match (has_algorithms, has_pipelines) {
            (true, true) => GraphAutomationProfile::AgentHybrid,
            (false, true) => GraphAutomationProfile::AgentPipelines,
            _ => GraphAutomationProfile::AgentAnalytics,
        };

        let grammar = validate_graph_feature_grammar(
            GraphFeatureGrammarForm::new(grammar_name, "v1").with_feature_rule(
                GraphFeatureRule::new(
                    GraphFeatureStratum::Graph,
                    "formvm_runtime",
                    GraphFeatureValueType::Symbolic,
                    true,
                    GraphFeatureCardinality::One,
                ),
            ),
        )
        .map_err(|error| format!("GraphFrame feature grammar failed: {error}"))?;
        let concurrency = request
            .default_input
            .get("concurrency")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(1)
            .max(1);
        plan.compile_agent_processing_contract(&grammar, profile, concurrency)
            .map_err(|error| format!("GraphFrame processing-contract compilation failed: {error}"))
    }
}

pub fn prepare_linked_form(
    executable: &LinkedExecutableForm,
    default_input: &Value,
    op_inputs: &HashMap<String, Value>,
    execution_mode: ExecutionMode,
    owner: &str,
    catalog: Arc<dyn GraphCatalog>,
) -> Result<FormVmRuntimePreparation, String> {
    prepare_linked_form_with_provider(
        executable,
        default_input,
        op_inputs,
        execution_mode,
        owner,
        catalog,
        &DefaultGraphFormRuntimeProvider,
        &DeferredGraphTaskRuntime,
    )
}

pub fn prepare_linked_form_with_provider(
    executable: &LinkedExecutableForm,
    default_input: &Value,
    op_inputs: &HashMap<String, Value>,
    execution_mode: ExecutionMode,
    owner: &str,
    catalog: Arc<dyn GraphCatalog>,
    graph_provider: &dyn GraphFormRuntimeProvider,
    task_runtime: &dyn FormTaskRuntime,
) -> Result<FormVmRuntimePreparation, String> {
    let mut graph_contract = None;
    let mut evidence_expectation = None;
    let mut task_submission = None;
    let mut receipts = Vec::new();

    for operation in &executable.operations {
        match &operation.kind {
            FormVmOperationKind::EstablishPrinciple => receipts.push(receipt(
                operation.sequence,
                "establish_principle",
                FormVmOperationStatus::Prepared,
                "pure_form_principle",
                &executable.form_id,
            )),
            FormVmOperationKind::ProjectApplication { application_form } => {
                receipts.push(receipt(
                    operation.sequence,
                    "project_application",
                    FormVmOperationStatus::Prepared,
                    "application_form",
                    application_form,
                ));
            }
            FormVmOperationKind::DetermineGraph { binding } => {
                let graph_name = graph_name(default_input)?;
                let contract = graph_provider.compile(GraphFormRuntimeRequest {
                    executable,
                    graph_name,
                    default_input,
                    op_inputs,
                    execution_mode,
                    catalog: catalog.clone(),
                })?;
                receipts.push(receipt(
                    operation.sequence,
                    "determine_graph",
                    FormVmOperationStatus::Prepared,
                    "graph_processing_contract",
                    &format!(
                        "{binding}:{graph_name}:{}",
                        contract.transmission_spec().objective_identity
                    ),
                ));
                evidence_expectation = Some(FormRuntimeEvidenceExpectation {
                    return_policy: contract.transmission_spec().return_policy.clone(),
                    expected_outputs: contract.transmission_spec().expected_outputs.clone(),
                });
                graph_contract = Some(contract);
            }
            FormVmOperationKind::ConstituteTask { binding } => {
                let contract = graph_contract.as_ref().ok_or_else(|| {
                    "TaskFrame constitution requires a prior Graph processing contract".to_string()
                })?;
                let task_reference = contract
                    .task_frame()
                    .task_name()
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("{binding}:anonymous"));
                receipts.push(receipt(
                    operation.sequence,
                    "constitute_task",
                    FormVmOperationStatus::Prepared,
                    "task_frame",
                    &task_reference,
                ));
            }
            FormVmOperationKind::ExecuteTask { runtime } => {
                let contract = graph_contract.as_ref().ok_or_else(|| {
                    "Task execution requires a prior Graph processing contract".to_string()
                })?;
                let submission = task_runtime.prepare(contract, runtime, owner)?;
                receipts.push(receipt(
                    operation.sequence,
                    "execute_task",
                    FormVmOperationStatus::Deferred,
                    "task_daemon_submission",
                    &format!(
                        "{}:{}:submitted={}",
                        submission.runtime, submission.task_name, submission.submitted
                    ),
                ));
                task_submission = Some(submission);
            }
            FormVmOperationKind::InvokeOperator { service, operator } => receipts.push(receipt(
                operation.sequence,
                "invoke_operator",
                FormVmOperationStatus::Delegated,
                service,
                operator,
            )),
            FormVmOperationKind::CollectEvidence { binding } => receipts.push(receipt(
                operation.sequence,
                "collect_evidence",
                FormVmOperationStatus::Prepared,
                "evidence_contract",
                binding,
            )),
            FormVmOperationKind::ReturnForm { binding } => receipts.push(receipt(
                operation.sequence,
                "return_form",
                FormVmOperationStatus::Prepared,
                "return_contract",
                binding,
            )),
            FormVmOperationKind::DeferredCompatibility { pattern } => receipts.push(receipt(
                operation.sequence,
                "deferred_compatibility",
                FormVmOperationStatus::Deferred,
                "compatibility_pattern",
                pattern,
            )),
        }
    }

    Ok(FormVmRuntimePreparation {
        graph_contract,
        evidence_expectation,
        task_submission,
        task_job_receipt: None,
        receipts,
    })
}

fn receipt(
    operation_sequence: u64,
    operation: &str,
    status: FormVmOperationStatus,
    evidence_kind: &str,
    evidence_reference: &str,
) -> FormVmOperationReceipt {
    FormVmOperationReceipt {
        operation_sequence,
        operation: operation.to_string(),
        status,
        evidence_kind: evidence_kind.to_string(),
        evidence_reference: evidence_reference.to_string(),
    }
}

fn graph_name(default_input: &Value) -> Result<&str, String> {
    default_input
        .get("graphName")
        .or_else(|| default_input.get("graph_name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| "DetermineGraph requires default_input.graphName".to_string())
}

/// The pipeline Component a `procedure.<component>` pattern names.
pub fn form_pipeline_component(operator: &str) -> Option<ShellComponent> {
    let name = operator
        .strip_prefix("procedure.")
        .or_else(|| operator.strip_prefix("shell."))?;
    ShellComponent::named(name).filter(|component| component.kind() == ShellComponentKind::Pipeline)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use serde_json::json;

    use super::*;
    use crate::form::{
        ApplicationForm, Context, FormLinker, FormShape, Morph, ProgramSpec, Shape, Specification,
    };
    use crate::types::catalog::InMemoryGraphCatalog;
    use crate::types::graph_store::DefaultGraphStore;
    use crate::types::random::RandomGraphConfig;

    fn linked_organon() -> LinkedExecutableForm {
        let program = ProgramSpec::new(
            FormShape::new(
                Shape::default(),
                Context::default(),
                Morph::new(vec!["algo.pagerank".to_string()]),
            ),
            Specification::new("form.organon".to_string(), None, HashMap::new()),
            vec![],
            vec![ApplicationForm::organon()],
            vec!["organon".to_string()],
        );
        FormLinker::new()
            .link(&program, Some("graph://runtime".to_string()))
            .expect("Organon Form should link")
    }

    #[test]
    fn prepares_real_graph_intent_and_task_frame_from_linked_operations() {
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set(
            "runtime",
            Arc::new(
                DefaultGraphStore::random(&RandomGraphConfig::seeded(42))
                    .expect("random graph should build"),
            ),
        );

        let mut preparation = prepare_linked_form(
            &linked_organon(),
            &json!({"graphName": "runtime", "concurrency": 2}),
            &HashMap::new(),
            ExecutionMode::Stream,
            "organon",
            catalog.clone(),
        )
        .expect("linked Form should prepare runtime frames");

        let contract = preparation
            .graph_contract()
            .expect("Graph processing contract should be determined");
        let evidence_expectation = preparation
            .evidence_expectation()
            .expect("GraphFrame should declare its empirical return expectation");
        assert_eq!(evidence_expectation.return_policy, "ephemeral");
        assert_eq!(
            evidence_expectation.expected_outputs,
            vec!["graphframe.compute.result"]
        );
        assert!(!evidence_expectation.requires_persisted_artifact());
        let intent = contract.task_frame().program();
        assert_eq!(intent.program().len(), 1);
        assert_eq!(intent.program().calls()[0].component().name(), "pagerank");

        let task_frame = preparation
            .task_frame()
            .expect("TaskFrame should be constituted");
        assert_eq!(task_frame.workflow().frames().len(), 2);
        assert!(preparation.receipts.iter().any(|receipt| {
            receipt.operation == "determine_graph"
                && receipt.status == FormVmOperationStatus::Prepared
                && receipt.evidence_kind == "graph_processing_contract"
        }));
        let submission = preparation
            .task_submission()
            .expect("task submission should be planned");
        assert_eq!(submission.runtime, "graph-task-daemon");
        assert!(!submission.submitted);

        let job = preparation
            .execute_task("runtime", catalog, TerminationFlag::running_true())
            .expect("task daemon should accept linked Form")
            .expect("task receipt should be produced");
        assert!(job.succeeded, "task failed: {:?}", job.error);
        assert!(!job.job_id.is_empty());
        assert_eq!(job.calls.len(), 1);
        assert!(preparation.task_submission().unwrap().submitted);
        assert!(preparation.receipts.iter().any(|receipt| {
            receipt.operation == "constitute_task"
                && receipt.status == FormVmOperationStatus::Prepared
        }));
    }
}
