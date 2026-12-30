//! A Feature becomes a proposed judgment when we say what it is about.
//! The author can supply a partial structural mark. The Model's Form
//! discriminates that mark. Plan decides its standing among other judgments.

use super::{FeatStruct, Feature, FeatureEntry, MediatorProvenance};
use crate::collections::dataset::model::{FormationError, MeaningSchema, TypedFormation};

/// Whether the Model requires the structural constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatStructRequirement {
    Required,
    Optional,
}

/// What the judgment is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Subject {
    /// An assertion that contributes to the Model's accumulated essence.
    #[default]
    Model,
    /// A test of each row, checked against the essence without extending it.
    Row,
}

/// A proposed judgment before Plan assigns a modality. A FeatStruct gives
/// partial structural content. The Feature name addresses the proposal.
#[derive(Debug, Clone)]
pub struct JudgmentInput {
    pub feature: Feature,
    /// Partial structural content to check under the Form.
    pub featstruct: Option<FeatStruct>,
    pub requirement: FeatStructRequirement,
    /// What the mark is said of; [`Subject::Model`] unless set.
    pub subject: Subject,
    pub provenance: Option<MediatorProvenance>,
}

impl JudgmentInput {
    pub fn contingent(feature: Feature) -> Self {
        Self {
            feature,
            featstruct: None,
            requirement: FeatStructRequirement::Optional,
            subject: Subject::Model,
            provenance: None,
        }
    }

    pub fn optional(feature: Feature, featstruct: FeatStruct) -> Self {
        Self {
            featstruct: Some(featstruct),
            ..Self::contingent(feature)
        }
    }

    pub fn required(feature: Feature, featstruct: FeatStruct) -> Self {
        Self {
            requirement: FeatStructRequirement::Required,
            ..Self::optional(feature, featstruct)
        }
    }

    /// Apply this Feature's structural constraint to each row ([`Subject::Row`]).
    pub fn of_each_row(mut self) -> Self {
        self.subject = Subject::Row;
        self
    }

    pub fn with_provenance(mut self, provenance: MediatorProvenance) -> Self {
        self.provenance = Some(provenance);
        self
    }

    /// Read the proposed mark under a Form before preparing a Plan.
    pub fn discriminate<'a>(
        &'a self,
        form: &'a MeaningSchema,
    ) -> Result<TypedFormation<'a>, FormationError> {
        discriminate(
            form,
            self.feature.name().unwrap_or("<unnamed>"),
            self.featstruct.as_ref(),
        )
    }
}

impl FeatureEntry {
    /// Read a saved mark under a Form without changing its recorded standing.
    pub fn discriminate<'a>(
        &'a self,
        form: &'a MeaningSchema,
    ) -> Result<TypedFormation<'a>, FormationError> {
        discriminate(form, &self.name, self.featstruct.as_ref())
    }
}

pub(crate) fn discriminate<'a>(
    form: &'a MeaningSchema,
    name: &str,
    mark: Option<&'a FeatStruct>,
) -> Result<TypedFormation<'a>, FormationError> {
    form.discriminate(mark.ok_or_else(|| FormationError::MissingMark(name.into()))?)
}
