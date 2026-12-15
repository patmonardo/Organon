//! Shell Components: the work a Shell call can name.
//!
//! An algorithm Component is an entry of Eval/Algorithm's catalog; its name
//! and modes are the spec's own. Pipeline Components name GML or Oculus
//! operations. The bound Oculus plugin determines which operations it supports.

use std::fmt;

use super::PipelineIntension;

use crate::collections::dataset::core::DatasetPluginOperation;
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
    ShellComponent::oculus("oculus.validate", DatasetPluginOperation::Validate),
    ShellComponent::oculus("oculus.compile", DatasetPluginOperation::Compile),
    ShellComponent::oculus("oculus.execute", DatasetPluginOperation::Execute),
    ShellComponent::oculus("oculus.materialize", DatasetPluginOperation::Materialize),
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
        PIPELINES
            .iter()
            .copied()
            .find(|component| component.name == name)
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
            .chain(PIPELINES.iter().copied())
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
