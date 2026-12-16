//! A Shell call selects a host-bound workflow or a built-in graph query.
//! Both return an Oculus receipt. Native plugins and payloads stay in the Kernel.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::ShellCall;
use crate::collections::dataset::core::bus::{ConceptEnvelope, ConceptJudgment};
use crate::collections::dataset::core::{DatasetOrb, DatasetPluginOperation, DatasetPluginRequest};
use crate::collections::dataset::oculus::OculusHandle;
use crate::collections::graphframe::plugins::PreparedWorkflow;
use crate::types::graph_store::DefaultGraphStore;

#[derive(Clone)]
pub struct OculusPipeline {
    dataset: DatasetOrb,
    workflows: BTreeMap<String, ConceptEnvelope>,
}

pub(super) enum OculusCall<'a> {
    Bound {
        initial: &'a DatasetOrb,
        envelope: &'a ConceptEnvelope,
    },
    Graph {
        initial: Option<&'a DatasetOrb>,
        workflow: Box<dyn PreparedWorkflow>,
    },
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
                return Err("empty Analytics workflow ID".into());
            }
            if workflows.insert(id.clone(), envelope).is_some() {
                return Err(format!("duplicate Analytics workflow {id:?}"));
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
            .ok_or_else(|| format!("unbound Analytics workflow {id:?}"))?;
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
        Ok(OculusCall::Bound {
            initial: &self.dataset,
            envelope,
        })
    }
}

impl<'a> OculusCall<'a> {
    pub(super) fn prepare(
        call: &ShellCall,
        operation: DatasetPluginOperation,
        pipeline: Option<&'a OculusPipeline>,
    ) -> Result<Self, String> {
        if let Some(spec) = call.component().graph_workflow() {
            return Ok(Self::Graph {
                initial: pipeline.map(|p| &p.dataset),
                workflow: (spec.prepare)(call.config())?,
            });
        }
        pipeline
            .ok_or("no Analytics pipeline bound")?
            .prepare(call, operation)
    }

    pub(super) fn mediate(
        &self,
        world: &mut Option<DatasetOrb>,
        graph: &DefaultGraphStore,
    ) -> Result<Value, String> {
        let envelope = match self {
            Self::Bound { initial, envelope } => {
                world.get_or_insert_with(|| (*initial).clone());
                (*envelope).clone()
            }
            Self::Graph { initial, workflow } => {
                if world.is_none() {
                    *world = initial.cloned();
                }
                workflow.bind(graph, world)?
            }
        };
        let dataset = world
            .as_mut()
            .ok_or("Analytics binding did not supply a Dataset")?;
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
                        return Err(format!(
                            "Analytics did not produce requested artifact {id:?}"
                        ));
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
        let mut output = json!({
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
        });
        if let Self::Graph { workflow, .. } = self {
            if judgment == "admitted" {
                output["result"] = workflow.result(dataset)?;
            }
        }
        Ok(output)
    }
}
