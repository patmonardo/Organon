//! The Form Server: it runs Forms and keeps their runs.
//!
//! One run evaluates the Form, decides its GraphFrame plan, hands the
//! constituted TaskFrame to the TaskDaemon and takes the return back (see
//! `graph`), collects evidence, judges the return, and records the run so it
//! can be inspected or controlled by id.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::evaluation::{
    appearance_from_input, FormContract, FormEvalError, FormEvalRequest, FormEvalResult,
    FormEvaluator, FormPreEvalTrace, MonadicEvaluationSlot, MonadicEvaluationState,
};
use super::evidence::{
    DeferredFormEvidenceProvider, FormEvidenceCollectionRequest, FormEvidenceProvider,
};
use super::judgment::{
    form_return_contract, judge_operators, FormApplyPrint, FormEvalPrint, OrganicUnityReport,
};
use super::runtime::{prepare_bound_form, FormTaskJobReceipt, FormVmOperationReceipt};
use super::{
    FormControlCommand, FormControlReceipt, FormLinkReport, FormRunId, FormRunRegistry,
    FormRunRegistryError, FormRunReport, FormTerminalDisposition, FormVmEvidenceRef,
    FormVmLifecycle, FormVmOperation, InMemoryFormRunRegistry, ManagedFormRun, ProgramSpec,
};
use crate::collections::dataset::core::DatasetOrb;
use crate::projection::eval::algorithm::ExecutionMode;
use crate::shell::OculusPipeline;
use crate::task::concurrency::TerminationFlag;
use crate::task::daemon::TaskDaemon;
use crate::types::catalog::GraphCatalog;

pub struct FormServer {
    evaluator: FormEvaluator,
    run_registry: Arc<dyn FormRunRegistry>,
    evidence_provider: Arc<dyn FormEvidenceProvider>,
    task_daemon: TaskDaemon,
}

impl FormServer {
    pub fn new() -> Self {
        Self::with_run_registry(Arc::new(InMemoryFormRunRegistry::new()))
    }

    pub fn with_run_registry(run_registry: Arc<dyn FormRunRegistry>) -> Self {
        Self {
            evaluator: FormEvaluator::new(),
            run_registry,
            evidence_provider: Arc::new(DeferredFormEvidenceProvider),
            task_daemon: TaskDaemon::new(),
        }
    }

    pub fn with_evidence_provider(mut self, provider: Arc<dyn FormEvidenceProvider>) -> Self {
        self.evidence_provider = provider;
        self
    }

    /// Run graph jobs on `daemon`, sharing its job table with whoever else
    /// holds it.
    pub fn with_task_daemon(mut self, daemon: TaskDaemon) -> Self {
        self.task_daemon = daemon;
        self
    }

    /// The daemon that runs this server's graph jobs: ask it for their
    /// status, or to stop one.
    pub fn task_daemon(&self) -> &TaskDaemon {
        &self.task_daemon
    }

    pub fn inspect_run(&self, run_id: &FormRunId) -> Option<ManagedFormRun> {
        self.run_registry.get(run_id)
    }

    pub fn inspect_run_report(&self, run_id: &FormRunId) -> Option<FormRunReport> {
        self.run_registry.get(run_id).map(|run| run.report())
    }

    /// Applies an operational control command to a managed Form run.
    ///
    /// The returned receipt records whether the command crossed the lifecycle
    /// boundary; rejected commands are still rationally inspectable outcomes.
    pub fn control_run(
        &self,
        run_id: &FormRunId,
        command: FormControlCommand,
    ) -> Result<FormControlReceipt, FormRunRegistryError> {
        self.run_registry.control(run_id, command)
    }

    /// Evaluate a Form without running it.
    pub fn evaluate(&self, program: ProgramSpec) -> Result<FormEvalResult, FormServerError> {
        self.evaluator
            .evaluate(FormEvalRequest::new(program))
            .map_err(FormServerError::Evaluate)
    }

    /// Run a Form once: evaluate, execute through the triad, judge, record.
    pub fn run(
        &self,
        request: FormRequest,
        catalog: Arc<dyn GraphCatalog>,
    ) -> Result<FormPrint, FormServerError> {
        self.run_bound(request, catalog, None)
            .map(|(print, _)| print)
    }

    /// Bind the host's Oculus workflows for this run only. The Form print
    /// carries JSON receipts. A successful Shell run also returns its native
    /// Dataset when at least one Oculus Component ran.
    pub fn run_with_oculus(
        &self,
        request: FormRequest,
        catalog: Arc<dyn GraphCatalog>,
        pipeline: OculusPipeline,
    ) -> Result<(FormPrint, Option<DatasetOrb>), FormServerError> {
        self.run_bound(request, catalog, Some(pipeline))
    }

    fn run_bound(
        &self,
        request: FormRequest,
        catalog: Arc<dyn GraphCatalog>,
        oculus: Option<OculusPipeline>,
    ) -> Result<(FormPrint, Option<DatasetOrb>), FormServerError> {
        let FormRequest {
            program,
            default_input,
            op_inputs,
            username,
            execution_mode,
        } = request;

        let appearance = appearance_from_input(&default_input);
        let eval = self
            .evaluator
            .evaluate_with_appearance(FormEvalRequest::new(program), appearance.clone())
            .map_err(FormServerError::Evaluate)?;

        let mut vm_lifecycle = eval.vm_lifecycle;
        let linked_form = LinkedFormPrint {
            form_id: eval.linked_form_id,
            operations: eval.vm_operations,
            link_report: eval.link_report,
        };
        vm_lifecycle
            .begin_evaluation()
            .map_err(|error| FormServerError::Evaluate(FormEvalError::Lifecycle(error)))?;

        let mut runtime_preparation = prepare_bound_form(
            &eval.executable,
            &default_input,
            &op_inputs,
            execution_mode,
            &username,
            catalog.as_ref(),
            oculus,
        )
        .map_err(FormServerError::Runtime)?;

        let task_managed = runtime_preparation.task_submission().is_some();
        let termination = TerminationFlag::running_true();
        if task_managed {
            self.run_registry
                .register_active(
                    ManagedFormRun::active(linked_form.form_id.clone(), vm_lifecycle.clone()),
                    termination.clone(),
                )
                .map_err(|error| {
                    FormServerError::Runtime(format!(
                        "run registry rejected active Form: {error:?}"
                    ))
                })?;
        }

        // The Form Server hands its TaskFrame over and takes the return back
        // as its own activity, through the same method as any GraphFrame plan.
        let mut dataset = None;
        let mut graph_return = None;
        let task_job_receipt = match runtime_preparation.submit() {
            Some(task_frame) => {
                let returned = self
                    .run_graph(task_frame, &username, catalog, termination)
                    .map_err(|error| {
                        FormServerError::Runtime(format!(
                            "the TaskDaemon rejected the TaskFrame: {error}"
                        ))
                    })?;
                let receipt = runtime_preparation.record_return(&returned).clone();
                dataset = returned
                    .receipt
                    .output()
                    .and_then(|run| run.dataset.clone());
                graph_return = Some(returned);
                Some(receipt)
            }
            None => None,
        };
        for receipt in &runtime_preparation.receipts {
            vm_lifecycle.record_operation_mediation(
                receipt.operation_sequence,
                FormVmEvidenceRef::new(
                    receipt.evidence_kind.clone(),
                    receipt.evidence_reference.clone(),
                ),
            );
        }
        if let Some(name) = graph_return.and_then(|returned| returned.persisted_as) {
            vm_lifecycle.add_evidence(FormVmEvidenceRef::new("graph_catalog_entry", name));
        }
        if let Some(receipt) = &task_job_receipt {
            vm_lifecycle
                .record_task_observation(
                    receipt.job_id.clone(),
                    receipt.state.clone(),
                    receipt.calls.len(),
                )
                .map_err(|error| FormServerError::Evaluate(FormEvalError::Lifecycle(error)))?;
        }

        let apply = judge_operators(&eval.executable.operations, task_job_receipt.as_ref());

        let completion_evidence = [
            FormVmEvidenceRef::new("executed_operations", apply.executed.len().to_string()),
            FormVmEvidenceRef::new("failed_operations", apply.failed.len().to_string()),
        ];
        for evidence in &completion_evidence {
            vm_lifecycle.add_evidence(evidence.clone());
        }
        let return_contract = form_return_contract(
            &eval.executable.operations,
            task_managed,
            runtime_preparation.evidence_expectation(),
        );
        // A provider error must reach the caller after the registry has
        // recorded the terminal Form and its already completed job.
        let mut collection_error = None;
        if let Some(contract) = &return_contract {
            let collected = self
                .evidence_provider
                .collect(&FormEvidenceCollectionRequest {
                    run_id: FormRunId::new(vm_lifecycle.run_id.clone()),
                    linked_form_id: linked_form.form_id.clone(),
                    binding: contract.evidence.binding.clone(),
                    task_job_id: task_job_receipt
                        .as_ref()
                        .map(|receipt| receipt.job_id.clone()),
                });
            match collected {
                Ok(references) => {
                    for evidence in references {
                        vm_lifecycle.add_evidence(evidence);
                    }
                }
                Err(error) => collection_error = Some(error),
            }
        }
        let return_judgment = return_contract.as_ref().map(|contract| {
            contract.judge_collection(
                apply.failed.is_empty(),
                &vm_lifecycle.evidence,
                collection_error.is_none(),
            )
        });
        let canceled = task_job_receipt
            .as_ref()
            .is_some_and(|receipt| receipt.state == "canceled");
        let return_satisfied = return_judgment
            .as_ref()
            .is_none_or(|judgment| judgment.satisfied);
        let terminal_succeeded = !canceled && apply.failed.is_empty() && return_satisfied;
        let terminal_disposition = FormTerminalDisposition::determine(
            canceled,
            task_job_receipt.as_ref().map(|receipt| receipt.succeeded),
            apply.failed.is_empty(),
            return_satisfied,
            vm_lifecycle.fault.is_some(),
        );
        let monadic_state = if terminal_succeeded {
            MonadicEvaluationState::Succeeded
        } else {
            MonadicEvaluationState::Failed
        };
        if canceled {
            vm_lifecycle
                .cancel()
                .map_err(|error| FormServerError::Evaluate(FormEvalError::Lifecycle(error)))?;
        } else {
            vm_lifecycle
                .complete_evaluation(terminal_succeeded, std::iter::empty())
                .map_err(|error| FormServerError::Evaluate(FormEvalError::Lifecycle(error)))?;
        }

        let mut pre_eval = eval.pre_eval;
        pre_eval.set_monadic_state(monadic_state.clone());
        let eval_print = FormEvalPrint {
            selected_forms: eval.plan.selected_forms,
            patterns: eval.plan.patterns,
        };
        let evaluation_slot = MonadicEvaluationSlot {
            state: monadic_state,
        };
        let organic_unity = OrganicUnityReport::evaluate(
            &eval_print,
            &apply,
            &pre_eval,
            &evaluation_slot,
            terminal_succeeded,
        );

        let receipts_of = |kind: &str| -> Vec<String> {
            runtime_preparation
                .receipts
                .iter()
                .filter(|receipt| receipt.evidence_kind == kind)
                .map(|receipt| receipt.evidence_reference.clone())
                .collect()
        };
        let managed_run = ManagedFormRun::returned(
            linked_form.form_id.clone(),
            vm_lifecycle.clone(),
            receipts_of("graph_plan"),
            receipts_of("task_frame"),
            receipts_of("task_daemon_submission"),
            task_job_receipt
                .iter()
                .map(|receipt| receipt.job_id.clone())
                .collect(),
            return_contract,
            return_judgment,
            terminal_disposition,
        );
        let run_report = managed_run.report();
        let recorded = if task_managed {
            self.run_registry.replace(managed_run)
        } else {
            self.run_registry.register(managed_run)
        };
        recorded.map_err(|error| {
            FormServerError::Runtime(format!("run registry rejected Form: {error:?}"))
        })?;
        if let Some(error) = collection_error {
            return Err(FormServerError::Runtime(format!(
                "evidence provider failed to collect Form references: {error}"
            )));
        }

        let print = FormPrint {
            ok: terminal_succeeded,
            eval: eval_print,
            apply,
            contract: eval.contract,
            pre_eval,
            evaluation_slot,
            organic_unity,
            vm_lifecycle,
            linked_form,
            operation_receipts: runtime_preparation.receipts,
            task_job_receipt,
            run_report,
        };
        Ok((print, dataset))
    }

    /// Run a Form for an agent inside a RootAgent's projection world.
    pub fn run_in_session(
        &self,
        session: &FormSession,
        program: ProgramSpec,
        catalog: Arc<dyn GraphCatalog>,
    ) -> Result<FormPrint, FormServerError> {
        let mut request = FormRequest::new(program, session.agent.clone());
        request.execution_mode = session.execution_mode;
        request.default_input = session.default_input();
        self.run(request, catalog)
    }
}

impl Default for FormServer {
    fn default() -> Self {
        Self::new()
    }
}

/// Projection world established by a RootAgent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootProjectionContext {
    pub projection_id: String,
    pub graph_name: String,
    pub root_agent: String,
    pub pipeline_path: Vec<String>,
}

impl RootProjectionContext {
    pub fn new(
        projection_id: impl Into<String>,
        graph_name: impl Into<String>,
        root_agent: impl Into<String>,
    ) -> Self {
        Self {
            projection_id: projection_id.into(),
            graph_name: graph_name.into(),
            root_agent: root_agent.into(),
            pipeline_path: vec![
                "codegen".to_string(),
                "factory".to_string(),
                "eval".to_string(),
            ],
        }
    }

    pub fn with_pipeline_path(mut self, pipeline_path: Vec<String>) -> Self {
        self.pipeline_path = pipeline_path;
        self
    }
}

/// An agent's session within one projection world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormSession {
    pub projection: RootProjectionContext,
    pub agent: String,
    pub execution_mode: ExecutionMode,
}

impl FormSession {
    pub fn new(projection: RootProjectionContext, agent: impl Into<String>) -> Self {
        Self {
            projection,
            agent: agent.into(),
            execution_mode: ExecutionMode::Stream,
        }
    }

    fn default_input(&self) -> Value {
        json!({
            "graphName": self.projection.graph_name,
            "projectionId": self.projection.projection_id,
            "rootAgent": self.projection.root_agent,
            "pipelinePath": self.projection.pipeline_path,
        })
    }
}

#[derive(Debug, Clone)]
pub struct FormRequest {
    pub program: ProgramSpec,
    /// Inputs every operator receives; `graphName` names the graph the Form
    /// runs on.
    pub default_input: Value,
    /// Configuration per Shell Component name.
    pub op_inputs: HashMap<String, Value>,
    pub username: String,
    pub execution_mode: ExecutionMode,
}

impl FormRequest {
    pub fn new(program: ProgramSpec, username: impl Into<String>) -> Self {
        Self {
            program,
            default_input: json!({}),
            op_inputs: HashMap::new(),
            username: username.into(),
            execution_mode: ExecutionMode::Stream,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormPrint {
    pub ok: bool,
    pub eval: FormEvalPrint,
    pub apply: FormApplyPrint,
    pub contract: FormContract,
    pub pre_eval: FormPreEvalTrace,
    pub evaluation_slot: MonadicEvaluationSlot,
    pub organic_unity: OrganicUnityReport,
    pub vm_lifecycle: FormVmLifecycle,
    pub linked_form: LinkedFormPrint,
    pub operation_receipts: Vec<FormVmOperationReceipt>,
    pub task_job_receipt: Option<FormTaskJobReceipt>,
    pub run_report: FormRunReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedFormPrint {
    pub form_id: String,
    pub operations: Vec<FormVmOperation>,
    pub link_report: FormLinkReport,
}

#[derive(Debug)]
pub enum FormServerError {
    Evaluate(FormEvalError),
    Runtime(String),
}

impl fmt::Display for FormServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluate(error) => write!(f, "Form evaluation failed: {error}"),
            Self::Runtime(message) => write!(f, "Form runtime failed: {message}"),
        }
    }
}

impl Error for FormServerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Evaluate(error) => Some(error),
            Self::Runtime(_) => None,
        }
    }
}
