//! FormServer translates linked operations and request inputs into typed
//! graph instructions. FormRuntime relates AppFrame's work and its return
//! to those same operations.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::graph::GraphReturn;
use super::preparation::compile_graph;
use super::{AppFrame, FormVmOperationKind, LinkedExecutableForm};
use crate::collections::graphframe::GraphExecutionIntent;
use crate::projection::eval::algorithm::ExecutionMode;
use crate::shell::{ShellComponent, ShellComponentKind};
use crate::task::frame::TaskFrame;
use crate::task::job::TaskJobState;
use crate::task::ledger::TaskCallRecord;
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

/// Execution state for a linked Form, including the receipts used in judgment.
pub struct FormRuntime {
    app_frame: AppFrame,
    evidence_expectation: Option<FormRuntimeEvidenceExpectation>,
    task_submission: Option<FormTaskSubmissionPlan>,
    task_job_receipt: Option<FormTaskJobReceipt>,
    pub receipts: Vec<FormVmOperationReceipt>,
}

/// Retain the public name used by callers of `prepare_linked_form`.
pub type FormVmRuntimePreparation = FormRuntime;

impl FormRuntime {
    pub fn app_frame(&self) -> &AppFrame {
        &self.app_frame
    }

    pub fn graph_intent(&self) -> Option<&GraphExecutionIntent> {
        self.app_frame.graph_intent()
    }

    pub fn task_frame(&self) -> Option<&TaskFrame<GraphExecutionIntent>> {
        self.app_frame.task_frame()
    }

    pub fn task_submission(&self) -> Option<&FormTaskSubmissionPlan> {
        self.task_submission.as_ref()
    }

    pub fn task_job_receipt(&self) -> Option<&FormTaskJobReceipt> {
        self.task_job_receipt.as_ref()
    }

    pub(super) fn take_job_receipt(&mut self) -> Option<FormTaskJobReceipt> {
        self.task_job_receipt.take()
    }

    pub fn evidence_expectation(&self) -> Option<&FormRuntimeEvidenceExpectation> {
        self.evidence_expectation.as_ref()
    }

    /// Hand the planned TaskFrame over for submission, once.
    pub fn submit(&mut self) -> Option<TaskFrame<GraphExecutionIntent>> {
        let submission = self.task_submission.as_mut()?;
        let task_frame = self.app_frame.take_task()?;
        submission.submitted = true;
        Some(task_frame)
    }

    /// Record what the submitted TaskFrame returned to the Form Server.
    pub fn record_return(&mut self, graph_return: &GraphReturn) -> &FormTaskJobReceipt {
        let receipt = &graph_return.receipt;
        // The ledger records execution chronology. The Form addresses
        // operators by declaration index, even when a producer ran first.
        let mut calls = receipt.calls();
        calls.sort_by_key(|call| call.index);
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
        // Several declarations can name the same task. Its one submission
        // discharges every ExecuteTask instruction in the linked Form.
        if let Some(submission) = &self.task_submission {
            for operation_receipt in self
                .receipts
                .iter_mut()
                .filter(|receipt| receipt.operation == "execute_task")
            {
                operation_receipt.status = FormVmOperationStatus::Executed;
                operation_receipt.evidence_reference = format!(
                    "{}:{}:submitted=true",
                    submission.runtime, submission.task_name
                );
            }
        }
        self.task_job_receipt.insert(FormTaskJobReceipt {
            job_id: receipt.job_id().to_string(),
            task_name: receipt.task_name().to_string(),
            owner: receipt.owner().to_string(),
            state: receipt.state().as_str().to_string(),
            succeeded: receipt.state() == TaskJobState::Succeeded,
            error: receipt.error().map(ToOwned::to_owned),
            calls,
            persisted_graph: graph_return.persisted_as.clone(),
            trace: receipt.trace(),
            pipeline_outputs,
        })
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
    /// The catalog name the Form Server wrote the resulting graph under.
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

/// Low-level entry for clients that already hold a linked executable.
pub fn prepare_linked_form(
    executable: &LinkedExecutableForm,
    default_input: &Value,
    op_inputs: &HashMap<String, Value>,
    execution_mode: ExecutionMode,
    owner: &str,
    catalog: &dyn GraphCatalog,
) -> Result<FormRuntime, String> {
    let graph = compile_graph(executable, default_input, op_inputs, execution_mode, None)?;
    let app_frame = AppFrame::from_program(graph, catalog)?;
    FormRuntime::new(executable, owner, app_frame)
}

impl FormRuntime {
    /// Attach each declaration's evidence to the one graph or task it addresses.
    pub(super) fn new(
        executable: &LinkedExecutableForm,
        owner: &str,
        app_frame: AppFrame,
    ) -> Result<Self, String> {
        let task_frame = app_frame.task_frame();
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
                    let graph_name = app_frame
                        .graph_name()
                        .ok_or("DetermineGraph requires a graph name")?;
                    let planned = app_frame
                        .graph_intent()
                        .ok_or("DetermineGraph requires graph work")?;
                    receipts.push(receipt(
                        operation.sequence,
                        "determine_graph",
                        FormVmOperationStatus::Prepared,
                        "graph_plan",
                        &format!("{binding}:{graph_name}:{}", planned.objective().identity()),
                    ));
                    let return_contract = planned.return_contract();
                    evidence_expectation = Some(FormRuntimeEvidenceExpectation {
                        return_policy: if return_contract.requires_persistence() {
                            "persisted"
                        } else {
                            "ephemeral"
                        }
                        .to_string(),
                        expected_outputs: return_contract.outputs().to_vec(),
                    });
                }
                FormVmOperationKind::ConstituteTask { binding } => {
                    let planned = task_frame.ok_or_else(|| {
                        "TaskFrame constitution requires a prior GraphFrame plan".to_string()
                    })?;
                    let task_reference = planned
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
                    let planned = task_frame.ok_or_else(|| {
                        "Task execution requires a prior GraphFrame plan".to_string()
                    })?;
                    let submission = FormTaskSubmissionPlan {
                        runtime: runtime.clone(),
                        task_name: planned
                            .task_name()
                            .unwrap_or("graphframe::formvm::anonymous")
                            .to_string(),
                        owner: owner.to_string(),
                        submitted: false,
                    };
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
                FormVmOperationKind::InvokeOperator { service, operator } => {
                    receipts.push(receipt(
                        operation.sequence,
                        "invoke_operator",
                        FormVmOperationStatus::Delegated,
                        service,
                        operator,
                    ));
                }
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

        Ok(Self {
            app_frame,
            evidence_expectation,
            task_submission,
            task_job_receipt: None,
            receipts,
        })
    }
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

/// Shell Components use `shell.<name>`. Preserve the earlier Procedure spelling
/// for GML and already published host-bound Oculus workflows.
pub fn form_pipeline_component(operator: &str) -> Option<ShellComponent> {
    let name = operator
        .strip_prefix("shell.")
        .or_else(|| operator.strip_prefix("procedure."))?;
    ShellComponent::named(name).filter(|component| {
        component.kind() == ShellComponentKind::Pipeline
            && (operator.starts_with("shell.")
                || (!name.starts_with("analytics.") && component.graph_workflow().is_none()))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use serde_json::json;

    use std::sync::Arc;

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
    fn prepares_the_form_plan_and_records_the_return_the_server_takes_back() {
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
            catalog.as_ref(),
        )
        .expect("linked Form should prepare runtime frames");

        let evidence_expectation = preparation
            .evidence_expectation()
            .expect("the plan should declare its return expectation");
        assert_eq!(evidence_expectation.return_policy, "ephemeral");
        assert_eq!(
            evidence_expectation.expected_outputs,
            vec!["graphframe.compute.result"]
        );
        assert!(!evidence_expectation.requires_persisted_artifact());
        let task_frame = preparation
            .task_frame()
            .expect("TaskFrame should be constituted");
        assert_eq!(task_frame.program().program().len(), 1);
        assert_eq!(
            task_frame.program().program().calls()[0].component().name(),
            "pagerank"
        );
        assert_eq!(task_frame.workflow().frames().len(), 2);
        assert!(preparation.receipts.iter().any(|receipt| {
            receipt.operation == "determine_graph"
                && receipt.status == FormVmOperationStatus::Prepared
                && receipt.evidence_kind == "graph_plan"
        }));
        let submission = preparation
            .task_submission()
            .expect("task submission should be planned");
        assert_eq!(submission.runtime, "task-daemon");
        assert!(!submission.submitted);

        let task_frame = preparation.submit().expect("the TaskFrame is submitted");
        assert!(
            preparation.submit().is_none(),
            "a TaskFrame is submitted once"
        );
        let graph_return = crate::form::FormServer::new()
            .run_graph(
                task_frame,
                "organon",
                catalog,
                crate::task::concurrency::TerminationFlag::running_true(),
            )
            .expect("the TaskDaemon should accept the TaskFrame");
        let job = preparation.record_return(&graph_return).clone();
        assert!(job.succeeded, "task failed: {:?}", job.error);
        assert!(!job.job_id.is_empty());
        assert_eq!(job.calls.len(), 1);
        assert!(job.persisted_graph.is_none());
        assert!(preparation.task_submission().unwrap().submitted);
        assert!(preparation.receipts.iter().any(|receipt| {
            receipt.operation == "execute_task" && receipt.status == FormVmOperationStatus::Executed
        }));
    }
}
