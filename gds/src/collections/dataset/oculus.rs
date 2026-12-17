//! Oculus can evaluate a single Frame or mediate a Dataset Concept.
//!
//! [GQL](OculusHandle::gql) and [SML](OculusHandle::sml) take prepared Rust
//! representations and return the Frame's own result. The caller decides
//! whether to continue. [Mediation](OculusHandle::mediate) checks a Concept
//! envelope and dispatches a registered plugin through Dataset Core.

use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::{
    source_provider::{CancellationToken, SourceArguments, SourceResult},
    statement::Statement,
    BaseFrame,
};
use crate::collections::dataset::core::bus::{ConceptEnvelope, ConceptReceipt};
use crate::collections::dataset::core::{
    DatasetLanguagePlugin, DatasetOrb, DatasetPluginError, DatasetPluginErrorClass,
    DatasetPluginRequest,
};
use crate::collections::dataset::meta_frame::{
    MetaFrame, MetaFrameError, MetaFrameMaterialization,
};
use crate::collections::dataset::plan::{EvalMode, PlanEnv};
use std::sync::Arc;

/// Compatibility name for the receipt returned by the Concept Bus.
pub type OculusEvaluation = ConceptReceipt;

#[derive(Debug)]
pub struct OculusDataFrameMediation {
    dataset: DatasetOrb,
    output: GDSDataFrame,
    evaluation: OculusEvaluation,
}

impl OculusDataFrameMediation {
    pub fn dataset(&self) -> &DatasetOrb {
        &self.dataset
    }

    pub fn output(&self) -> &GDSDataFrame {
        &self.output
    }

    pub fn evaluation(&self) -> &OculusEvaluation {
        &self.evaluation
    }

    pub fn into_parts(self) -> (DatasetOrb, GDSDataFrame, OculusEvaluation) {
        (self.dataset, self.output, self.evaluation)
    }
}

/// Direct Frame evaluation and Concept mediation share a stateless handle.
#[derive(Debug, Default, Clone, Copy)]
pub struct OculusHandle {
    kernel: OculusKernel,
}

impl OculusHandle {
    pub fn new() -> Self {
        Self::default()
    }

    /// Run a GQL statement against its bound sources. The result keeps the
    /// Node, Link and Path together for inspection, replay or `Plan::from_base`.
    pub fn gql(
        &self,
        statement: &Statement,
        args: Option<&SourceArguments>,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<BaseFrame> {
        statement.run_base(args, signal)
    }

    /// Evaluate the internal Model, Feature and Plan IR (SML) on the Plan's
    /// source. Admission, refusals and execution history belong to this stage.
    /// For a Corpus-bound judgment use `LogicFrame::open` with the prepared
    /// MetaFrame so that source identity is checked before execution.
    pub fn sml(
        &self,
        frame: &MetaFrame,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<MetaFrameMaterialization, MetaFrameError> {
        frame.materialize(env, mode)
    }

    /// Mediate a registered plugin request and return its Concept receipt.
    pub fn evaluate(
        &self,
        dataset: &mut DatasetOrb,
        request: &DatasetPluginRequest,
    ) -> Result<OculusEvaluation, DatasetPluginError> {
        self.mediate(dataset, ConceptEnvelope::from_request(request.clone()))
    }

    /// Mediate one typed envelope over an already-established Dataset world.
    pub fn mediate(
        &self,
        dataset: &mut DatasetOrb,
        envelope: ConceptEnvelope,
    ) -> Result<ConceptReceipt, DatasetPluginError> {
        self.kernel.mediate(dataset, &envelope)
    }

    pub fn register_plugin(
        &self,
        dataset: &mut DatasetOrb,
        plugin: Arc<dyn DatasetLanguagePlugin>,
    ) -> Result<(), DatasetPluginError> {
        self.kernel.register_plugin(dataset, plugin)
    }

    /// Execute the public `DataFrame -> DatasetOrb -> DataFrame` algebra.
    pub fn mediate_dataframe(
        &self,
        dataset_name: impl Into<String>,
        frame: GDSDataFrame,
        plugin: Arc<dyn DatasetLanguagePlugin>,
        request: &DatasetPluginRequest,
    ) -> Result<OculusDataFrameMediation, DatasetPluginError> {
        let mut dataset = DatasetOrb::named(dataset_name, frame);
        self.register_plugin(&mut dataset, plugin)?;
        let evaluation =
            self.mediate(&mut dataset, ConceptEnvelope::from_request(request.clone()))?;
        let output = if let Some(artifact_id) = &request.output_artifact_id {
            dataset
                .artifact(artifact_id)
                .ok_or_else(|| {
                    DatasetPluginError::new(
                        DatasetPluginErrorClass::MissingArtifact,
                        format!("requested output artifact {artifact_id} was not produced"),
                    )
                })?
                .table()
                .clone()
        } else {
            dataset.table().clone()
        };

        Ok(OculusDataFrameMediation {
            dataset,
            output,
            evaluation,
        })
    }
}

/// Private evaluator authority. Plugins and Dataset Core cannot invoke its
/// internal laws directly; they meet it only through `OculusHandle`.
#[derive(Debug, Default, Clone, Copy)]
struct OculusKernel;

impl OculusKernel {
    fn register_plugin(
        &self,
        dataset: &mut DatasetOrb,
        plugin: Arc<dyn DatasetLanguagePlugin>,
    ) -> Result<(), DatasetPluginError> {
        if plugin.language_id().is_empty() || plugin.capabilities().operations.is_empty() {
            return Err(DatasetPluginError::new(
                DatasetPluginErrorClass::InvalidPayload,
                "Oculus requires a named language and at least one plugin operation",
            ));
        }
        dataset.register_plugin(plugin)
    }

    fn mediate(
        &self,
        dataset: &mut DatasetOrb,
        envelope: &ConceptEnvelope,
    ) -> Result<ConceptReceipt, DatasetPluginError> {
        if envelope.correlation_id().is_empty() {
            return Err(DatasetPluginError::new(
                DatasetPluginErrorClass::InvalidPayload,
                "Oculus requires a non-empty Concept correlation identity",
            ));
        }
        let request = envelope.request();
        if !request.concept.is_determinate() {
            return Err(DatasetPluginError::new(
                DatasetPluginErrorClass::InvalidPayload,
                "Oculus requires determinate <Model,Feature,Plan> and <Corpus,LM,Logic> moments",
            ));
        }

        let response = dataset.dispatch(request)?;
        let mediation_trace = vec![
            format!(
                "rational={}:{}:{}",
                request.concept.rational.model.as_str(),
                request
                    .concept
                    .rational
                    .features
                    .iter()
                    .map(|feature| feature.as_str())
                    .collect::<Vec<_>>()
                    .join("|"),
                request.concept.rational.plan.as_str()
            ),
            format!(
                "empirical={}:{}:{}",
                request.concept.empirical.corpus.as_str(),
                request.concept.empirical.language_model.as_str(),
                request.concept.empirical.logic.as_str()
            ),
            format!(
                "judgment={}",
                if response.report.passed {
                    "admitted"
                } else {
                    "refused"
                }
            ),
        ];

        Ok(ConceptReceipt::new(envelope, response, mediation_trace))
    }
}
