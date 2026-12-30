//! Plan decisions and their grounds.

use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::feature::{format_featstruct, FeatureFrames};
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
    pub(crate) fn from_label(label: &str) -> Option<Self> {
        [
            Self::ContradictsEssence,
            Self::Unrealizable,
            Self::Deferred,
            Self::Inappropriate,
            Self::DependsOnRefused,
            Self::IllTypedDependency,
        ]
        .into_iter()
        .find(|reason| reason.as_str() == label)
    }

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
    /// Read the recorded decisions, including proposals omitted from replay.
    pub(crate) fn from_saved(features: &FeatureFrames) -> Result<Self, FrameError> {
        let mut admission = Self::default();
        for entry in &features.features {
            if entry.status == "admitted" {
                admission.admitted.push(entry.name.clone());
            } else {
                let malformed = || {
                    FrameError::refused("feature", format!("invalid refusal for `{}`", entry.name))
                };
                admission.refused.push(Refusal {
                    feature: entry.name.clone(),
                    reason: RefusalReason::from_label(&entry.status).ok_or_else(malformed)?,
                    ground: entry.ground.clone().ok_or_else(malformed)?,
                });
            }
        }
        Ok(admission)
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
                    match &executed.featstruct {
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
}
