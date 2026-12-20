//! Shell Components: the work a Shell call can name.
//!
//! An algorithm Component is an entry of Eval/Algorithm's catalog; its name
//! and modes are the spec's own. Pipeline Components name GML or Analytics
//! operations. Analytics can select a native Frame, a graph query or a plugin.

use std::fmt;

use super::PipelineIntension;

use crate::collections::dataset::base_frame::api::GQL_COMPONENT;
use crate::collections::dataset::core::DatasetPluginOperation;
use crate::collections::graphframe::plugins::{GraphWorkflow, GRAPH_WORKFLOWS};
use crate::projection::eval::algorithm::{algorithm, algorithms, ExecutionMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShellComponentKind {
    /// Runs an `AlgorithmSpec` through `ProcedureExecutor`.
    Algorithm,
    /// Runs a GML or Oculus pipeline operation.
    Pipeline,
}

impl ShellComponentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Algorithm => "algorithm",
            Self::Pipeline => "pipeline",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShellComponent {
    name: &'static str,
    kind: ShellComponentKind,
    modes: &'static [ExecutionMode],
    oculus: Option<DatasetPluginOperation>,
}

static PIPELINES: &[ShellComponent] = &[
    ShellComponent::pipeline("node_classification.train", &[ExecutionMode::Train]),
    ShellComponent::pipeline(
        "node_classification.predict",
        &[ExecutionMode::Stream, ExecutionMode::MutateNodeProperty],
    ),
    ShellComponent::pipeline("node_regression.train", &[ExecutionMode::Train]),
    ShellComponent::pipeline(
        "node_regression.predict",
        &[ExecutionMode::Stream, ExecutionMode::MutateNodeProperty],
    ),
    ShellComponent::pipeline("link_prediction.train", &[ExecutionMode::Train]),
    ShellComponent::pipeline("link_prediction.predict", &[ExecutionMode::Stream]),
    ShellComponent::oculus("analytics.sml", DatasetPluginOperation::Execute),
    ShellComponent::oculus("analytics.hol", DatasetPluginOperation::Execute),
    ShellComponent::oculus("analytics.inspect", DatasetPluginOperation::Execute),
    ShellComponent::oculus("analytics.validate", DatasetPluginOperation::Validate),
    ShellComponent::oculus("analytics.compile", DatasetPluginOperation::Compile),
    ShellComponent::oculus("analytics.execute", DatasetPluginOperation::Execute),
    ShellComponent::oculus("analytics.materialize", DatasetPluginOperation::Materialize),
];

// Existing Forms key their inputs and receipts by the requested name. Only
// advertise the public names, and limit aliases to previously shipped calls.
const LEGACY_NAMES: &[(&str, &str)] = &[
    ("oculus.validate", "analytics.validate"),
    ("oculus.compile", "analytics.compile"),
    ("oculus.execute", "analytics.execute"),
    ("oculus.materialize", "analytics.materialize"),
    ("oculus.gql", GQL_COMPONENT),
];

impl ShellComponent {
    const fn pipeline(name: &'static str, modes: &'static [ExecutionMode]) -> Self {
        Self {
            name,
            kind: ShellComponentKind::Pipeline,
            modes,
            oculus: None,
        }
    }

    const fn oculus(name: &'static str, operation: DatasetPluginOperation) -> Self {
        Self {
            oculus: Some(operation),
            ..Self::pipeline(name, &[ExecutionMode::Stream])
        }
    }

    pub fn intension(self) -> Option<PipelineIntension> {
        match self.kind {
            ShellComponentKind::Algorithm => None,
            ShellComponentKind::Pipeline if self.oculus.is_some() => {
                Some(PipelineIntension::Analytic)
            }
            ShellComponentKind::Pipeline => Some(PipelineIntension::Synthetic),
        }
    }

    pub(crate) fn requires_analysis(self) -> bool {
        matches!(
            self.name,
            "analytics.sml" | "analytics.hol" | "analytics.inspect"
        )
    }

    pub(crate) fn graph_workflow(self) -> Option<&'static GraphWorkflow> {
        let name = self.canonical_name();
        GRAPH_WORKFLOWS.iter().find(|spec| spec.name == name)
    }

    fn pipelines() -> impl Iterator<Item = Self> {
        PIPELINES.iter().copied().chain(
            GRAPH_WORKFLOWS
                .iter()
                .map(|spec| Self::oculus(spec.name, DatasetPluginOperation::Execute)),
        )
    }

    pub fn oculus_operation(self) -> Option<DatasetPluginOperation> {
        self.oculus
    }

    /// The Component with this name, if the Shell can run it.
    pub fn named(name: &str) -> Option<Self> {
        if let Some(entry) = algorithm(name) {
            return Some(Self {
                name: entry.name(),
                kind: ShellComponentKind::Algorithm,
                modes: entry.modes(),
                oculus: None,
            });
        }
        if let Some(&(legacy, public)) = LEGACY_NAMES.iter().find(|(old, _)| *old == name) {
            let component = Self::pipelines().find(|c| c.name == public)?;
            return Some(Self {
                name: legacy,
                ..component
            });
        }
        Self::pipelines().find(|component| component.name == name)
    }

    /// The registry and manual always list a Component under its public name.
    pub fn canonical_name(self) -> &'static str {
        LEGACY_NAMES
            .iter()
            .find(|(old, _)| *old == self.name)
            .map_or(self.name, |(_, public)| *public)
    }

    /// Every Component: the algorithms in catalog order, then the pipelines.
    pub fn all() -> Vec<Self> {
        algorithms()
            .iter()
            .map(|entry| Self {
                name: entry.name(),
                kind: ShellComponentKind::Algorithm,
                modes: entry.modes(),
                oculus: None,
            })
            .chain(Self::pipelines())
            .collect()
    }

    pub fn name(self) -> &'static str {
        self.name
    }

    pub fn kind(self) -> ShellComponentKind {
        self.kind
    }

    pub fn modes(self) -> &'static [ExecutionMode] {
        self.modes
    }

    pub fn supports(self, mode: ExecutionMode) -> bool {
        self.modes.contains(&mode)
    }
}

impl fmt::Display for ShellComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}
