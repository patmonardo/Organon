//! Plan's dry run of a proposed Model Form.

use crate::collections::dataset::core::taxonomy::{Compatibility, TaxonomyError};
use crate::collections::dataset::model::appropriateness::{MeaningSchema, SchemaDiff};

use super::component::Plan;
use super::prep::ModelEssence;

/// What a proposed Form would change in the current Model and Features.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormProposal {
    pub diff: SchemaDiff,
    pub newly_inappropriate: Vec<String>,
    pub newly_appropriate: Vec<String>,
}

impl FormProposal {
    pub fn compatibility(&self) -> Compatibility {
        if self.newly_inappropriate.is_empty() {
            self.diff.compatibility()
        } else {
            Compatibility::Breaking
        }
    }
}

impl Plan {
    /// Check the consequences of a new Form without changing this stage.
    pub(crate) fn propose_form(
        &self,
        essence: &ModelEssence,
        current: Option<&MeaningSchema>,
        newer: &MeaningSchema,
    ) -> Result<FormProposal, TaxonomyError> {
        let diff = match current {
            Some(current) => newer.diff(current)?,
            None => SchemaDiff {
                changes: Vec::new(),
                taxonomy: None,
            },
        };
        let (mut newly_inappropriate, mut newly_appropriate) = (Vec::new(), Vec::new());
        for (index, marked) in essence.features.iter().enumerate() {
            let Some(mark) = &marked.featstruct else { continue };
            let label = marked
                .feature
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("feature-{index}"));
            let was = current.is_none_or(|current| current.admits(mark));
            let now = newer.admits(mark);
            if was && !now {
                newly_inappropriate.push(label);
            } else if !was && now {
                newly_appropriate.push(label);
            }
        }
        Ok(FormProposal {
            diff,
            newly_inappropriate,
            newly_appropriate,
        })
    }
}
