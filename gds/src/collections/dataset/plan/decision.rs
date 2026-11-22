//! Planner decisions and their grounds.

use crate::collections::dataframe::pl::{Column, DataFrame, PolarsResult};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::feature::featstruct::format_featstruct;
use crate::collections::dataset::plan::exec::{Execution, ExecutionAction};

/// Why a Feature did not appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    /// Its mark contradicts the Model's essence.
    ContradictsEssence,
    /// It is not additive, or does not resolve against the frame.
    Unrealizable,
    /// Preparation could not decide it, so it was deferred.
    Deferred,
    /// Its mark is not appropriate to the Model's meaning schema: ill-typed in the
    /// Model. The Form is checked before the Essence, so a mark that is both
    /// inappropriate and contradictory is reported as this.
    Inappropriate,
    /// A Feature it reads a column from was refused, so the column is not there. The
    /// ground names the Feature and why it was refused.
    DependsOnRefused,
    /// It reads a column as one sort, but the Feature that provides it promises a
    /// broader one: the dependency is ill typed under the Model's Form.
    IllTypedDependency,
}

impl RefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ContradictsEssence => "contradicts-essence",
            Self::Unrealizable => "unrealizable",
            Self::Deferred => "deferred",
            Self::Inappropriate => "inappropriate",
            Self::DependsOnRefused => "depends-on-refused",
            Self::IllTypedDependency => "ill-typed-dependency",
        }
    }
}

/// One Feature that did not appear, with the reason and its ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub feature: String,
    pub reason: RefusalReason,
    pub ground: String,
}

/// What was admitted and what was refused, with reasons. The refusals are the
/// MetaFrame's record of determinate nonappearance: they are kept, not dropped,
/// and [`Admission::refusals_frame`] makes them queryable with Polars.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Admission {
    admitted: Vec<String>,
    refused: Vec<Refusal>,
}

impl Admission {
    pub(crate) fn history_refusals_frame<'a>(
        history: impl IntoIterator<Item = (&'a str, &'a Self)>,
    ) -> PolarsResult<GDSDataFrame> {
        let mut stage = Vec::new();
        let mut model = Vec::new();
        let mut feature = Vec::new();
        let mut reason = Vec::new();
        let mut ground = Vec::new();
        for (index, (model_id, admission)) in history.into_iter().enumerate() {
            for refusal in admission.refused() {
                stage.push(index as i64);
                model.push(model_id.to_owned());
                feature.push(refusal.feature.clone());
                reason.push(refusal.reason.as_str().to_string());
                ground.push(refusal.ground.clone());
            }
        }
        Ok(GDSDataFrame::new(DataFrame::new_infer_height(vec![
            Column::new("stage".into(), stage),
            Column::new("model".into(), model),
            Column::new("feature".into(), feature),
            Column::new("reason".into(), reason),
            Column::new("ground".into(), ground),
        ])?))
    }

    pub(crate) fn from_execution(execution: &Execution) -> Self {
        let mut admission = Self::default();
        for (index, executed) in execution.features.iter().enumerate() {
            let feature = executed
                .name
                .clone()
                .unwrap_or_else(|| format!("feature-{index}"));
            let refusal = match executed.action {
                ExecutionAction::AppliedRequired | ExecutionAction::AppliedContingent => {
                    admission.admitted.push(feature);
                    continue;
                }
                ExecutionAction::SkippedImpossible => (
                    RefusalReason::ContradictsEssence,
                    match &executed.structure {
                        Some(mark) => {
                            format!("{}: {}", executed.derivation.note, format_featstruct(mark))
                        }
                        None => executed.derivation.note.clone(),
                    },
                ),
                ExecutionAction::SkippedUnrealizable => (
                    RefusalReason::Unrealizable,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedInappropriate => (
                    RefusalReason::Inappropriate,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedDependency => (
                    RefusalReason::DependsOnRefused,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedIllTyped => (
                    RefusalReason::IllTypedDependency,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedDeferred => {
                    (RefusalReason::Deferred, executed.derivation.note.clone())
                }
            };
            admission.refused.push(Refusal {
                feature,
                reason: refusal.0,
                ground: refusal.1,
            });
        }
        admission
    }

    pub fn admitted(&self) -> &[String] {
        &self.admitted
    }

    pub fn refused(&self) -> &[Refusal] {
        &self.refused
    }

    pub fn is_admitted(&self, feature: &str) -> bool {
        self.admitted.iter().any(|name| name == feature)
    }

    /// The refusals as a DataFrame with columns `feature`, `reason`, `ground`.
    pub fn refusals_frame(&self) -> PolarsResult<GDSDataFrame> {
        let column = |name: &str, values: Vec<String>| Column::new(name.into(), values);
        let frame = DataFrame::new_infer_height(vec![
            column(
                "feature",
                self.refused.iter().map(|r| r.feature.clone()).collect(),
            ),
            column(
                "reason",
                self.refused
                    .iter()
                    .map(|r| r.reason.as_str().to_string())
                    .collect(),
            ),
            column(
                "ground",
                self.refused.iter().map(|r| r.ground.clone()).collect(),
            ),
        ])?;
        Ok(GDSDataFrame::new(frame))
    }
}
