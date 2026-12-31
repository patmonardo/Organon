//! Can this Structure interpret the named predicate over its witnessed documents?
//!
//! A unary interpretation retains the Feature judgment and its document
//! selection. Every document must have a determinate Boolean value.

use super::{CorpusSelection, InterpretationError, Language, Structure, UnaryInterpretation};
use crate::collections::dataset::core::frame::{Grounded, Judgment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

impl<'s, 'p> Judgment<'s, 'p> for Language {
    type Subject = &'s Structure;
    type Predicate = &'p str;
    type Standing = UnaryInterpretation<'s>;
    type Error = InterpretationError;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        subject.interpret_unary(predicate)
    }
}

impl<'a> Grounded<'a> for UnaryInterpretation<'_> {
    type Scope = &'a CorpusSelection;
    type Ground = &'a FeatureJudgment;

    fn scope(&'a self) -> Self::Scope {
        self.selection()
    }

    fn ground(&'a self) -> Self::Ground {
        self.judgment()
    }
}

/// The realized values of one Feature, with the Model and stage that made them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatureJudgment {
    pub model: String,
    pub feature: String,
    pub stage_end: String,
    pub data_type: String,
    pub values: BTreeMap<String, Option<String>>,
    /// The rule and source identity for a judgment derived by Logic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inference: Option<SubsortInference>,
}

/// What must be checked again to warrant a saved subsort conclusion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubsortInference {
    pub premise_id: String,
    pub premise_fingerprint: String,
    pub attribute: String,
    pub specific: String,
    pub general: String,
    pub taxonomy_fingerprint: String,
}

impl Structure {
    pub(super) fn project(
        &self,
        keep: impl Fn(&str) -> bool,
    ) -> Option<(FeatureJudgment, CorpusSelection)> {
        let (judgment, selection) = (self.feature_judgment()?, self.selection()?);
        let selection = selection.clone().only(keep);
        let mut judgment = judgment.clone();
        judgment
            .values
            .retain(|key, _| selection.documents().contains_key(key));
        Some((judgment, selection))
    }
}
