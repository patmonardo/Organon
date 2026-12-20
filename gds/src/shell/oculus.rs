//! A Shell call selects a native Frame analysis, a plugin workflow or a graph query.
//! Native Objects stay in the Kernel. The Shell reports the outcome of each call.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::sml::PreparedModel;
use super::{FrameAnalysis, ShellCall};
use crate::collections::dataset::base_frame::api::GQL_COMPONENT;
use crate::collections::dataset::core::bus::{ConceptEnvelope, ConceptJudgment};
use crate::collections::dataset::core::{DatasetOrb, DatasetPluginOperation, DatasetPluginRequest};
use crate::collections::dataset::oculus::OculusHandle;
use crate::collections::graphframe::plugins::PreparedWorkflow;
use crate::types::graph_store::DefaultGraphStore;

#[derive(Clone)]
pub struct OculusPipeline {
    pub(super) dataset: DatasetOrb,
    analyses: BTreeMap<String, FrameAnalysis>,
    workflows: BTreeMap<String, ConceptEnvelope>,
}

pub(super) enum OculusCall<'a> {
    Model {
        initial: Option<&'a DatasetOrb>,
        model: std::sync::Arc<PreparedModel>,
    },
    Analysis {
        initial: &'a DatasetOrb,
        id: &'a str,
        analysis: &'a FrameAnalysis,
    },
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
        Ok(Self {
            dataset,
            workflows,
            analyses: BTreeMap::new(),
        })
    }

    /// Bind an analysis under its output name. No execution or writes occur here.
    pub fn with_analysis(
        mut self,
        id: impl Into<String>,
        analysis: FrameAnalysis,
    ) -> Result<Self, String> {
        let id = id.into();
        if id.trim().is_empty()
            || self.dataset.artifact(&id).is_some()
            || self.analyses.contains_key(&id)
        {
            return Err(format!("empty or occupied Analytics output {id:?}"));
        }
        self.analyses.insert(id, analysis);
        Ok(self)
    }

    pub(super) fn has_analyses(&self) -> bool {
        !self.analyses.is_empty()
    }

    pub(super) fn analysis_for<'a>(
        call: &ShellCall,
        pipeline: Option<&'a Self>,
    ) -> Result<Option<(&'a str, &'a FrameAnalysis)>, String> {
        let name = call.component().canonical_name();
        let bound_query = name == GQL_COMPONENT && call.config().contains_key("analysis");
        if !call.component().requires_analysis() && !bound_query {
            return Ok(None);
        }
        let key = call
            .config()
            .get("analysis")
            .and_then(Value::as_str)
            .filter(|_| call.config().len() == 1)
            .ok_or("expected only an analysis ID")?;
        let (id, analysis) = pipeline
            .and_then(|p| p.analyses.get_key_value(key))
            .ok_or_else(|| format!("unbound Analytics operation {key:?}"))?;
        if name != analysis.component() {
            return Err(format!("analysis {id:?} requires {}", analysis.component()));
        }
        Ok(Some((id, analysis)))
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
        compiled: Option<&std::sync::Arc<PreparedModel>>,
    ) -> Result<Self, String> {
        let model = match compiled {
            Some(model) => Some(model.clone()),
            None => PreparedModel::prepare(call)?.map(std::sync::Arc::new),
        };
        if let Some(model) = model {
            return Ok(Self::Model {
                initial: pipeline.map(|p| &p.dataset),
                model,
            });
        }
        if let Some((id, analysis)) = OculusPipeline::analysis_for(call, pipeline)? {
            let initial = &pipeline.ok_or("no Analytics pipeline bound")?.dataset;
            return Ok(Self::Analysis {
                initial,
                id,
                analysis,
            });
        }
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
            Self::Model { initial, model } => {
                if world.is_none() {
                    *world = initial.cloned();
                }
                return model.run(world);
            }
            Self::Analysis {
                initial,
                id,
                analysis,
            } => {
                return analysis.run(id, world.get_or_insert_with(|| (*initial).clone()));
            }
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
