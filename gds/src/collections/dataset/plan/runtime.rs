use std::collections::BTreeMap;

use crate::collections::dataframe::GDSExpr as Expr;

use crate::collections::dataframe::GDSFrameError;
use crate::collections::dataset::lab::protocol::dataop::DatasetDataOpExpr;
use crate::collections::dataset::{BaseFrame, Dataset, DatasetSplit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalMode {
    Preview,
    Fit,
}

#[derive(Debug, thiserror::Error)]
pub enum PlanError {
    #[error("plan error: {0}")]
    Message(String),

    /// A control-plane step (`split`, `batch`, `dataop`) reached tabular
    /// lowering. These steps are authoring hints read by reports and streaming;
    /// the Polars kernel cannot realize them, so they are refused rather than
    /// silently dropped.
    #[error("plan step {index} (`{step}`) is control-plane and cannot be lowered to Polars")]
    ControlPlaneStep { index: usize, step: &'static str },

    #[error("Plan source {actual} differs from expected Dataset {expected}")]
    SourceMismatch { expected: String, actual: String },
    #[error("Plan inference at step {step} is not warranted: {reason}")]
    Inference { step: usize, reason: String },
    #[error("the Plan does not resolve against the admitted Features: {reason}{refused}")]
    Unresolved { reason: String, refused: String },

    #[error(transparent)]
    Frame(#[from] GDSFrameError),
}

#[derive(Debug, Clone)]
pub struct PlanEnv {
    datasets: BTreeMap<String, (Dataset, Option<BaseFrame>)>,
    preview_rows: usize,
}

impl Default for PlanEnv {
    fn default() -> Self {
        Self {
            datasets: BTreeMap::new(),
            preview_rows: 1_000,
        }
    }
}

impl PlanEnv {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_preview_rows(mut self, n: usize) -> Self {
        self.preview_rows = n.max(1);
        self
    }

    pub fn bind_dataset(mut self, name: impl Into<String>, ds: Dataset) -> Self {
        self.datasets.insert(name.into(), (ds, None));
        self
    }

    /// Resolve a Plan variable to a query result while preserving its execution Path.
    pub fn bind_base(mut self, name: impl Into<String>, base: BaseFrame) -> Self {
        let dataset = Dataset::new(base.dataframe().clone());
        self.datasets.insert(name.into(), (dataset, Some(base)));
        self
    }

    pub fn get_dataset(&self, name: &str) -> Option<&Dataset> {
        self.datasets.get(name).map(|(dataset, _)| dataset)
    }

    pub(super) fn get_base(&self, name: &str) -> Option<&BaseFrame> {
        self.datasets.get(name)?.1.as_ref()
    }

    pub fn preview_rows(&self) -> usize {
        self.preview_rows
    }
}

#[derive(Debug, Clone)]
pub enum PlanSource {
    Var(String),
    Value(Dataset),
    /// Executed appearance together with its replayable BaseFrame computation.
    Base(crate::collections::dataset::base_frame::BaseFrame),
}

impl PlanSource {
    pub fn var(name: impl Into<String>) -> Self {
        Self::Var(name.into())
    }

    pub fn value(dataset: Dataset) -> Self {
        Self::Value(dataset)
    }
}

#[derive(Debug, Clone)]
pub enum Step {
    Filter(Expr),
    Select(Vec<Expr>),
    WithColumns(Vec<Expr>),
    Item(Expr),
    /// Keep these columns, named by Feature or source column. Carries no Polars
    /// expression: the Feature-based form of `Select`.
    Project(Vec<String>),
    /// Keep the rows where this boolean Feature is true. Carries no Polars
    /// expression: the Feature-based form of `Filter`.
    SelectWhere(String),
    /// From a true row judgment of `premise`, infer a true `output` judgment at `general_sort`.
    /// The MetaFrame must validate the taxonomy before lowering this step.
    InferSubsort {
        premise: String,
        general_sort: String,
        output: String,
    },
    Split(DatasetSplit),
    Batch(usize),
    DataOp(DatasetDataOpExpr),
}

impl Step {
    /// Steps a Feature may carry through Plan admission. `Batch` is a
    /// streaming hint; it does not change the tabular result.
    pub(crate) fn is_additive_feature_step(&self) -> bool {
        matches!(self, Step::WithColumns(_) | Step::Item(_) | Step::Batch(_))
    }

    pub fn kind_name(&self) -> &'static str {
        match self {
            Step::Filter(_) => "filter",
            Step::Select(_) => "select",
            Step::WithColumns(_) => "with_columns",
            Step::Item(_) => "item",
            Step::Project(_) => "project",
            Step::SelectWhere(_) => "select_where",
            Step::InferSubsort { .. } => "infer_subsort",
            Step::Split(_) => "split",
            Step::Batch(_) => "batch",
            Step::DataOp(_) => "dataop",
        }
    }

    pub fn is_tabular_kernel_step(&self) -> bool {
        matches!(
            self,
            Step::Filter(_)
                | Step::Select(_)
                | Step::WithColumns(_)
                | Step::Item(_)
                | Step::Project(_)
                | Step::SelectWhere(_)
                | Step::InferSubsort { .. }
        )
    }

    pub fn is_control_plane_step(&self) -> bool {
        matches!(self, Step::Split(_) | Step::Batch(_) | Step::DataOp(_))
    }
}
