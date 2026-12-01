//! Canonical Form-to-Shell mediation for a single algorithm call.

use std::sync::Arc;

use serde::Serialize;
use serde_json::json;
use serde_json::Value;

use crate::projection::eval::algorithm::ExecutionMode;
use crate::shell::{ShellComponent, ShellComponentKind, ShellEvaluator, ShellPlan};
use crate::types::catalog::GraphCatalog;

#[derive(Debug, Clone)]
pub struct FormBusSubmission {
    pub graph_name: String,
    pub operation: String,
    pub payload: Value,
    pub execution_mode: ExecutionMode,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormBusReceipt {
    pub service: &'static str,
    pub runtime: &'static str,
    pub operation: String,
    pub graph_name: String,
    pub component: &'static str,
    pub mode: &'static str,
}

#[derive(Debug, Default)]
pub struct FormBusNexus;

impl FormBusNexus {
    /// Run one algorithm Component through the Shell on a catalog graph.
    pub fn execute(
        submission: &FormBusSubmission,
        catalog: Arc<dyn GraphCatalog>,
    ) -> Result<Value, FormBusNexusError> {
        let plan = Self::compile_plan(submission)?;
        let graph = catalog
            .get(&submission.graph_name)
            .ok_or_else(|| FormBusNexusError::GraphNotFound(submission.graph_name.clone()))?;
        let run = ShellEvaluator::new("form")
            .run(&plan, graph)
            .map_err(|error| FormBusNexusError::Shell(error.to_string()))?;
        let call = run
            .calls
            .first()
            .ok_or(FormBusNexusError::MissingInvocation)?;
        let receipt = FormBusReceipt {
            service: "form.shell",
            runtime: "ShellEvaluator",
            operation: submission.operation.clone(),
            graph_name: submission.graph_name.clone(),
            component: call.component,
            mode: call.mode,
        };

        Ok(json!({
            "ok": true,
            "op": submission.operation,
            "result": call.output,
            "busReceipt": receipt,
        }))
    }

    pub fn compile_plan(submission: &FormBusSubmission) -> Result<ShellPlan, FormBusNexusError> {
        let operation = submission.operation.to_ascii_lowercase();
        match ShellComponent::named(&operation) {
            Some(component) if component.kind() == ShellComponentKind::Algorithm => {}
            _ => {
                return Err(FormBusNexusError::UnsupportedOperation(
                    submission.operation.clone(),
                ))
            }
        }
        let mut builder = ShellPlan::new()
            .call(&operation, submission.execution_mode)
            .map_err(|error| FormBusNexusError::Plan(error.to_string()))?;

        let payload = submission
            .payload
            .as_object()
            .ok_or(FormBusNexusError::InvalidPayload)?;
        for (key, value) in payload {
            if key != "op" && key != "graphName" && key != "graph_name" {
                builder = builder.with(key, value.clone());
            }
        }

        Ok(builder.finish())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FormBusNexusError {
    #[error("Form Bus payload must be a JSON object")]
    InvalidPayload,

    #[error("Form Bus operation `{0}` is not an algorithm Component")]
    UnsupportedOperation(String),

    #[error("graph `{0}` was not found for Form Bus execution")]
    GraphNotFound(String),

    #[error("could not compile Shell plan: {0}")]
    Plan(String),

    #[error("Shell execution failed: {0}")]
    Shell(String),

    #[error("Shell plan produced no call output")]
    MissingInvocation,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::types::catalog::InMemoryGraphCatalog;
    use crate::types::prelude::DefaultGraphStore;
    use crate::types::random::RandomGraphConfig;
    use crate::types::random::RandomRelationshipConfig;

    use super::*;

    #[test]
    fn compiles_a_submission_into_a_one_call_shell_plan() {
        let submission = FormBusSubmission {
            graph_name: "social".to_string(),
            operation: "pagerank".to_string(),
            payload: json!({
                "op": "pagerank",
                "graphName": "social",
                "max_iterations": 12,
                "damping_factor": 0.9,
            }),
            execution_mode: ExecutionMode::Stream,
        };

        let plan = FormBusNexus::compile_plan(&submission).unwrap();

        assert_eq!(plan.len(), 1);
        let call = &plan.calls()[0];
        assert_eq!(call.component().name(), "pagerank");
        assert_eq!(call.mode(), ExecutionMode::Stream);
        assert_eq!(call.config().get("max_iterations"), Some(&json!(12)));
        assert_eq!(call.config().get("damping_factor"), Some(&json!(0.9)));
        assert_eq!(call.config().get("graphName"), None);
    }

    #[test]
    fn rejects_a_mode_the_spec_does_not_declare() {
        let submission = FormBusSubmission {
            graph_name: "social".to_string(),
            operation: "pagerank".to_string(),
            payload: json!({}),
            execution_mode: ExecutionMode::Train,
        };

        let error = FormBusNexus::compile_plan(&submission).unwrap_err();

        assert!(matches!(error, FormBusNexusError::Plan(message) if message.contains("train")));
    }

    #[test]
    fn executes_through_the_shell_and_emits_a_receipt() {
        let config = RandomGraphConfig {
            seed: Some(7),
            node_count: 8,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        let catalog = Arc::new(InMemoryGraphCatalog::new());
        catalog.set(
            "social",
            Arc::new(DefaultGraphStore::random(&config).unwrap()),
        );
        let submission = FormBusSubmission {
            graph_name: "social".to_string(),
            operation: "pagerank".to_string(),
            payload: json!({"max_iterations": 12}),
            execution_mode: ExecutionMode::Stream,
        };

        let response = FormBusNexus::execute(&submission, catalog).unwrap();

        assert_eq!(response["ok"], true);
        assert_eq!(response["result"]["scores"].as_array().unwrap().len(), 8);
        assert_eq!(response["busReceipt"]["service"], "form.shell");
        assert_eq!(response["busReceipt"]["runtime"], "ShellEvaluator");
        assert_eq!(response["busReceipt"]["component"], "pagerank");
        assert_eq!(response["busReceipt"]["mode"], "stream");
    }

    #[test]
    fn reports_missing_graph_before_shell_invocation() {
        let submission = FormBusSubmission {
            graph_name: "missing".to_string(),
            operation: "pagerank".to_string(),
            payload: json!({}),
            execution_mode: ExecutionMode::Stream,
        };

        let error =
            FormBusNexus::execute(&submission, Arc::new(InMemoryGraphCatalog::new())).unwrap_err();

        assert!(matches!(error, FormBusNexusError::GraphNotFound(name) if name == "missing"));
    }
}
