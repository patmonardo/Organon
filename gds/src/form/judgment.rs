//! How a Form judges a run.
//!
//! Each runnable operator is judged by the outcome of its own Shell call. The
//! return contract states which evidence a returned Form must hold, and the
//! organic-unity check asks whether the run's parts agree with one another.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::evaluation::{FormPreEvalTrace, MonadicEvaluationSlot, MonadicEvaluationState};
use super::runtime::{form_pipeline_component, FormRuntimeEvidenceExpectation, FormTaskJobReceipt};
use super::{FormEvidenceContract, FormReturnContract, FormVmOperation, FormVmOperationKind};
use crate::task::ledger::TaskCallOutcome;

/// The binding every executed operator reports: it ran as a Shell call in a
/// TaskDaemon job.
pub const TASK_BINDING: &str = "graph_task_daemon";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FormApplyPrint {
    pub executed: Vec<FormExecution>,
    pub failed: Vec<FormFailure>,
    pub skipped: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormExecution {
    pub pattern: String,
    pub op: String,
    pub binding: String,
    pub response: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormFailure {
    pub pattern: String,
    pub op: String,
    pub binding: String,
    pub response: Value,
}

/// Whether an operator becomes a Shell call: algorithm operators and
/// `procedure.<component>` pipeline operators do.
pub fn is_runnable_operator(service: &str, operator: &str) -> bool {
    service == "form.algorithms" || form_pipeline_component(operator).is_some()
}

/// The Shell Component name an operator lowers to.
pub fn operator_component(operator: &str) -> String {
    if let Some(component) = form_pipeline_component(operator) {
        return component.name().to_string();
    }
    for prefix in ["algo.", "algorithm.", "applications.algorithms."] {
        if let Some(name) = operator.strip_prefix(prefix) {
            return name.to_string();
        }
    }
    operator.to_string()
}

/// Report each runnable operator by the outcome of its own Shell call.
///
/// Operators lower to Shell calls in order, so the n-th runnable operator is
/// the n-th call in the receipt. An operator whose call completed or failed
/// was executed; one whose call was skipped or canceled was not. When the job
/// ended before the Shell reported a call, the operator fails with the job's
/// error. Without a receipt no operator ran.
pub fn judge_operators(
    operations: &[FormVmOperation],
    receipt: Option<&FormTaskJobReceipt>,
) -> FormApplyPrint {
    let mut apply = FormApplyPrint::default();
    let receipt_json = receipt.map(|receipt| {
        let mut summary = serde_json::to_value(receipt).unwrap_or_else(|error| {
            json!({
                "jobId": receipt.job_id,
                "state": receipt.state,
                "serializationError": error.to_string(),
            })
        });
        if let Some(summary) = summary.as_object_mut() {
            // The job owns the output rows. Operator summaries carry the
            // receipt metadata so the same rows are returned only once.
            summary.remove("pipelineOutputs");
        }
        summary
    });

    let mut calls = receipt.into_iter().flat_map(|receipt| receipt.calls.iter());
    for operation in operations {
        let FormVmOperationKind::InvokeOperator { service, operator } = &operation.kind else {
            if let FormVmOperationKind::DeferredCompatibility { pattern } = &operation.kind {
                apply.skipped.push(pattern.clone());
            }
            continue;
        };
        let (Some(receipt), true) = (receipt, is_runnable_operator(service, operator)) else {
            apply.skipped.push(operator.clone());
            continue;
        };

        let op = operator_component(operator);
        let call = calls.next();
        let outcome = call.map(|call| call.outcome);
        if matches!(
            outcome,
            Some(TaskCallOutcome::Skipped | TaskCallOutcome::Canceled)
        ) {
            apply.skipped.push(operator.clone());
            continue;
        }
        let detail = match call {
            Some(call) => call.detail.clone(),
            None => receipt.error.clone(),
        };
        let response = json!({
            "ok": outcome == Some(TaskCallOutcome::Completed),
            "op": op,
            "outcome": outcome.map(TaskCallOutcome::as_str).unwrap_or("not_reported"),
            "detail": detail,
            "taskJobReceipt": receipt_json.clone(),
        });
        apply.executed.push(FormExecution {
            pattern: operator.clone(),
            op: op.clone(),
            binding: TASK_BINDING.to_string(),
            response: response.clone(),
        });
        if outcome != Some(TaskCallOutcome::Completed) {
            apply.failed.push(FormFailure {
                pattern: operator.clone(),
                op,
                binding: TASK_BINDING.to_string(),
                response,
            });
        }
    }
    apply
}

/// The return contract a Form's own operations declare, if it returns at all.
pub fn form_return_contract(
    operations: &[FormVmOperation],
    task_managed: bool,
    runtime_expectation: Option<&FormRuntimeEvidenceExpectation>,
) -> Option<FormReturnContract> {
    let return_binding = operations
        .iter()
        .find_map(|operation| match &operation.kind {
            FormVmOperationKind::ReturnForm { binding } => Some(binding.clone()),
            _ => None,
        })?;
    let evidence_binding = operations
        .iter()
        .find_map(|operation| match &operation.kind {
            FormVmOperationKind::CollectEvidence { binding } => Some(binding.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "formvm.lifecycle-evidence".to_string());
    let mut required_kinds = vec![
        "executed_operations".to_string(),
        "failed_operations".to_string(),
    ];
    if operations
        .iter()
        .any(|operation| matches!(operation.kind, FormVmOperationKind::CollectEvidence { .. }))
    {
        required_kinds.push("evidence_contract".to_string());
    }
    if task_managed {
        required_kinds.extend([
            "graph_plan".to_string(),
            "task_frame".to_string(),
            "task_daemon_submission".to_string(),
            "task_job".to_string(),
        ]);
    }
    let requires_persisted_artifact = runtime_expectation
        .is_some_and(FormRuntimeEvidenceExpectation::requires_persisted_artifact);
    if requires_persisted_artifact {
        // The Form Server's own catalog write, and the Dataset's artifact.
        required_kinds.push("graph_catalog_entry".to_string());
        required_kinds.push("dataset_artifact".to_string());
    }
    Some(FormReturnContract {
        binding: return_binding,
        require_successful_execution: true,
        evidence: FormEvidenceContract {
            binding: evidence_binding,
            required_kinds,
            expected_outputs: runtime_expectation
                .map(|expectation| expectation.expected_outputs.clone())
                .unwrap_or_default(),
            requires_persisted_artifact,
        },
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormEvalPrint {
    pub selected_forms: Vec<String>,
    pub patterns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrganicUnityStatus {
    Coherent,
    Illusory,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrganicUnityReport {
    pub status: OrganicUnityStatus,
    pub reasons: Vec<String>,
}

impl OrganicUnityReport {
    /// Whether the run's given forms, operators and verdict agree.
    pub fn evaluate(
        eval: &FormEvalPrint,
        apply: &FormApplyPrint,
        pre_eval: &FormPreEvalTrace,
        evaluation_slot: &MonadicEvaluationSlot,
        ok: bool,
    ) -> Self {
        let mut reasons = Vec::new();

        if pre_eval.given_forms.is_empty() {
            reasons.push("No given-form decomposition was produced".to_string());
        }

        let selected: std::collections::HashSet<&str> =
            eval.selected_forms.iter().map(String::as_str).collect();

        for gf in &pre_eval.given_forms {
            if !selected.contains(gf.application_form.as_str()) {
                reasons.push(format!(
                    "Given-form '{}' is not present in selected forms",
                    gf.application_form
                ));
            }

            if gf.effect_entity.trim().is_empty()
                || gf.effect_property.trim().is_empty()
                || gf.effect_aspect.trim().is_empty()
            {
                reasons.push(format!(
                    "Given-form '{}' has an incomplete principled-effect decomposition",
                    gf.application_form
                ));
            }

            if gf.monadic_evaluation != evaluation_slot.state {
                reasons.push(format!(
                    "Given-form '{}' monadic state is out of sync with evaluation slot",
                    gf.application_form
                ));
            }
        }

        for executed in &apply.executed {
            if executed.binding.trim().is_empty() {
                reasons.push(format!(
                    "Pattern '{}' has no binding provenance",
                    executed.pattern
                ));
            }
        }

        if ok && !apply.failed.is_empty() {
            reasons.push("Print marked ok but failed executions are present".to_string());
        }

        match evaluation_slot.state {
            MonadicEvaluationState::Succeeded if !ok => {
                reasons.push("Monadic slot is Succeeded while print is not ok".to_string())
            }
            MonadicEvaluationState::Failed if ok => {
                reasons.push("Monadic slot is Failed while print is ok".to_string())
            }
            _ => {}
        }

        Self {
            status: if reasons.is_empty() {
                OrganicUnityStatus::Coherent
            } else {
                OrganicUnityStatus::Illusory
            },
            reasons,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_graph_outflow_requires_observed_dataset_artifact() {
        let operations = vec![
            FormVmOperation::new(
                0,
                Some("dataset.evidence".to_string()),
                Some("organon".to_string()),
                FormVmOperationKind::CollectEvidence {
                    binding: "dataset.evidence-return".to_string(),
                },
            ),
            FormVmOperation::new(
                1,
                Some("form.return".to_string()),
                Some("organon".to_string()),
                FormVmOperationKind::ReturnForm {
                    binding: "eval-form.organic-unity".to_string(),
                },
            ),
        ];
        let expectation = FormRuntimeEvidenceExpectation {
            return_policy: "persisted".to_string(),
            expected_outputs: vec!["graphframe.dataset.graph".to_string()],
        };

        let contract = form_return_contract(&operations, true, Some(&expectation))
            .expect("return operation should define a contract");

        assert!(contract.evidence.requires_persisted_artifact);
        assert_eq!(
            contract.evidence.expected_outputs,
            vec!["graphframe.dataset.graph"]
        );
        for kind in ["graph_catalog_entry", "dataset_artifact"] {
            assert!(contract.evidence.required_kinds.contains(&kind.to_string()));
        }
    }

    #[test]
    fn without_a_receipt_no_operator_ran() {
        let operations = vec![
            FormVmOperation::new(
                0,
                Some("algo.pagerank".to_string()),
                None,
                FormVmOperationKind::InvokeOperator {
                    service: "form.algorithms".to_string(),
                    operator: "algo.pagerank".to_string(),
                },
            ),
            FormVmOperation::new(
                1,
                Some("base.normalize".to_string()),
                None,
                FormVmOperationKind::DeferredCompatibility {
                    pattern: "base.normalize".to_string(),
                },
            ),
        ];

        let apply = judge_operators(&operations, None);

        assert!(apply.executed.is_empty());
        assert!(apply.failed.is_empty());
        assert_eq!(apply.skipped, vec!["algo.pagerank", "base.normalize"]);
    }
}
