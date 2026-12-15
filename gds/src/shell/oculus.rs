//! Typed Oculus inputs for one Shell plan. A call can select only a workflow
//! supplied by the host. Its payload, plugin and Concept stay in the Kernel.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::ShellCall;
use crate::collections::dataset::core::bus::{ConceptEnvelope, ConceptJudgment};
use crate::collections::dataset::core::{DatasetOrb, DatasetPluginOperation, DatasetPluginRequest};
use crate::collections::dataset::oculus::OculusHandle;

#[derive(Clone)]
pub struct OculusPipeline {
    dataset: DatasetOrb,
    workflows: BTreeMap<String, ConceptEnvelope>,
}

pub(super) struct OculusCall<'a> {
    initial: &'a DatasetOrb,
    envelope: &'a ConceptEnvelope,
}

impl OculusPipeline {
    /// Bind explicit requests against an established Dataset and its plugins.
    pub fn new(
        dataset: DatasetOrb,
        envelopes: impl IntoIterator<Item = ConceptEnvelope>,
    ) -> Result<Self, String> {
        let mut workflows = BTreeMap::new();
        for envelope in envelopes {
            let id = envelope.request().validation.workflow_id.clone();
            if id.trim().is_empty() {
                return Err("empty Oculus workflow ID".into());
            }
            if workflows.insert(id.clone(), envelope).is_some() {
                return Err(format!("duplicate Oculus workflow {id:?}"));
            }
        }
        Ok(Self { dataset, workflows })
    }

    pub(super) fn request_for(&self, call: &ShellCall) -> Option<&DatasetPluginRequest> {
        let id = call.config().get("workflow")?.as_str()?;
        let request = self.workflows.get(id)?.request();
        (Some(request.operation) == call.component().oculus_operation()).then_some(request)
    }

    pub(super) fn prepare(
        &self,
        call: &ShellCall,
        operation: DatasetPluginOperation,
    ) -> Result<OculusCall<'_>, String> {
        let id = call
            .config()
            .get("workflow")
            .and_then(Value::as_str)
            .filter(|_| call.config().len() == 1)
            .ok_or("expected only a workflow ID")?;
        let envelope = self
            .workflows
            .get(id)
            .ok_or_else(|| format!("unbound Oculus workflow {id:?}"))?;
        let request = envelope.request();
        if request.operation != operation {
            return Err(format!("workflow {id:?} requires {:?}", request.operation));
        }
        let plugin = self
            .dataset
            .plugins()
            .plugin(&request.plugin_id)
            .ok_or_else(|| format!("unregistered plugin {:?}", request.plugin_id))?;
        if plugin.language_id() != request.validation.language_id
            || !plugin.capabilities().supports(operation)
        {
            return Err(format!(
                "plugin {:?} cannot serve workflow {id:?}",
                request.plugin_id
            ));
        }
        Ok(OculusCall {
            initial: &self.dataset,
            envelope,
        })
    }
}

impl OculusCall<'_> {
    pub(super) fn mediate(&self, world: &mut Option<DatasetOrb>) -> Result<Value, String> {
        let dataset = world.get_or_insert_with(|| self.initial.clone());
        let envelope = self.envelope;
        let request = envelope.request();
        let receipt = OculusHandle::new()
            .mediate(dataset, envelope.clone())
            .map_err(|error| error.to_string())?;
        let response = receipt.response();
        let report = &response.report;
        let judgment = match receipt.judgment() {
            ConceptJudgment::Admitted => {
                if let Some(id) = &request.output_artifact_id {
                    if !receipt.produced_artifact_ids().contains(id) {
                        return Err(format!("Oculus did not produce requested artifact {id:?}"));
                    }
                }
                "admitted"
            }
            ConceptJudgment::Refused => "refused",
        };
        let diagnostics: Vec<_> = report
            .diagnostics
            .iter()
            .map(|item| {
                json!({
                    "level": format!("{:?}", item.level),
                    "code": item.code,
                    "message": item.message,
                })
            })
            .collect();
        Ok(json!({
            "workflow": request.validation.workflow_id,
            "pluginId": report.plugin_id,
            "correlationId": receipt.correlation_id().as_str(),
            "revision": receipt.revision().value(),
            "judgment": judgment,
            "summary": report.summary,
            "diagnostics": diagnostics,
            "facts": report.facts,
            "provenance": response.provenance,
            "artifactIds": receipt.produced_artifact_ids(),
            "mediationTrace": receipt.mediation_trace(),
        }))
    }
}
