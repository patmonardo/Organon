//! AppFrame coordinates one linked Form's GraphFrame and TaskFrame.
//!
//! Preparation resolves the input graph and compiles the task without starting
//! a job. The frame borrows the server that will register and judge the run.
//! Dropping a prepared frame abandons the plan without creating a managed run.

use std::sync::Arc;

use super::evaluation::{appearance_from_input, FormEvalError, FormEvalResult};
use super::runtime::{prepare_bound_form, FormVmRuntimePreparation};
use super::{FormPrint, FormRequest, FormServer, FormServerError, FormVmEvidenceRef, LogicBinding};
use crate::collections::dataset::core::DatasetOrb;
use crate::collections::graphframe::GraphExecutionIntent;
use crate::shell::OculusPipeline;
use crate::task::frame::TaskFrame;
use crate::types::catalog::GraphCatalog;

/// A single-use controller. The selected Logic belongs to the linked Form,
/// including when the Form requires no graph work at all.
#[must_use = "preparation alone does not run the Form"]
pub struct AppFrame<'server> {
    server: &'server FormServer,
    evaluation: FormEvalResult,
    preparation: FormVmRuntimePreparation,
    catalog: Arc<dyn GraphCatalog>,
    owner: String,
}

impl<'server> AppFrame<'server> {
    pub(super) fn prepare(
        server: &'server FormServer,
        request: FormRequest,
        catalog: Arc<dyn GraphCatalog>,
        oculus: Option<OculusPipeline>,
    ) -> Result<Self, FormServerError> {
        let FormRequest {
            program,
            default_input,
            op_inputs,
            username,
            execution_mode,
        } = request;
        let evaluation =
            server.evaluate_with_appearance(program, appearance_from_input(&default_input))?;
        let preparation = prepare_bound_form(
            &evaluation.executable,
            &default_input,
            &op_inputs,
            execution_mode,
            &username,
            catalog.as_ref(),
            oculus,
        )
        .map_err(FormServerError::Runtime)?;
        Ok(Self {
            server,
            evaluation,
            preparation,
            catalog,
            owner: username,
        })
    }

    /// Inspect the same linked executable and lifecycle that will be run.
    pub fn evaluation(&self) -> &FormEvalResult {
        &self.evaluation
    }

    pub fn logic_binding(&self) -> Option<&LogicBinding> {
        self.evaluation.executable.features.logic_binding.as_ref()
    }

    /// The exact graph snapshot and Shell plan selected during preparation.
    pub fn graph_intent(&self) -> Option<&GraphExecutionIntent> {
        self.preparation.graph_intent()
    }

    /// The GraphFrame's execution intent is the program of this TaskFrame.
    pub fn task_frame(&self) -> Option<&TaskFrame<GraphExecutionIntent>> {
        self.preparation.task_frame()
    }

    pub fn run(self) -> Result<FormPrint, FormServerError> {
        self.run_with_dataset().map(|(print, _)| print)
    }

    /// Submit the prepared work once and return any native Oculus Dataset.
    pub fn run_with_dataset(self) -> Result<(FormPrint, Option<DatasetOrb>), FormServerError> {
        let Self {
            server,
            mut evaluation,
            mut preparation,
            catalog,
            owner,
        } = self;
        evaluation
            .vm_lifecycle
            .begin_evaluation()
            .map_err(|error| FormServerError::Evaluate(FormEvalError::Lifecycle(error)))?;

        let mut dataset = None;
        if let Some(task) = preparation.submit() {
            // Validate the job before registering a controllable run. A rejected
            // TaskFrame must never leave a permanently active registry entry.
            let job = task.into_job(owner).map_err(|error| {
                FormServerError::Runtime(format!("the TaskDaemon rejected the TaskFrame: {error}"))
            })?;
            let termination = server.activate(&evaluation)?;
            let returned = server.run_graph_job(job, catalog, termination);
            preparation.record_return(&returned);
            dataset = returned
                .receipt
                .output()
                .and_then(|run| run.dataset.clone());
        }

        let lifecycle = &mut evaluation.vm_lifecycle;
        for receipt in &preparation.receipts {
            lifecycle.record_operation_mediation(
                receipt.operation_sequence,
                FormVmEvidenceRef::new(
                    receipt.evidence_kind.clone(),
                    receipt.evidence_reference.clone(),
                ),
            );
        }
        if let Some(receipt) = preparation.task_job_receipt() {
            if let Some(name) = &receipt.persisted_graph {
                lifecycle.add_evidence(FormVmEvidenceRef::new("graph_catalog_entry", name.clone()));
            }
            lifecycle
                .record_task_observation(
                    receipt.job_id.clone(),
                    receipt.state.clone(),
                    receipt.calls.len(),
                )
                .map_err(|error| FormServerError::Evaluate(FormEvalError::Lifecycle(error)))?;
        }

        let print = server.finish(evaluation, preparation)?;
        Ok((print, dataset))
    }
}
