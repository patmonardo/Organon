//! Language structure and the document-grounded modules it produces.

use crate::collections::dataset::feature::featstruct::FeatStruct;
use super::module::{CorpusSelection, FeatureJudgment, LanguageModule};

/// Structural content and, when realized from a Feature, its document domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Structure {
    featstruct: Option<FeatStruct>,
    realization: Option<(FeatureJudgment, CorpusSelection)>,
}

impl Structure {
    pub fn new(value: FeatStruct) -> Self {
        Self { featstruct: Some(value), realization: None }
    }

    pub(crate) fn from_realized_feature(
        featstruct: Option<FeatStruct>,
        judgment: FeatureJudgment,
        selection: CorpusSelection,
    ) -> Self {
        Self { featstruct, realization: Some((judgment, selection)) }
    }

    pub fn featstruct(&self) -> Option<&FeatStruct> {
        self.featstruct.as_ref()
    }

    /// The realized Feature values, indexed by document in the Structure's domain.
    pub fn feature_judgment(&self) -> Option<&FeatureJudgment> {
        self.realization.as_ref().map(|(judgment, _)| judgment)
    }

    /// Produce a module over the entire realized document domain.
    pub fn module(&self, id: impl Into<String>) -> Option<LanguageModule> {
        let (judgment, selection) = self.realization.as_ref()?;
        Some(LanguageModule::from_feature_judgment(id, judgment.clone(), selection.clone()))
    }

    /// Produce a module for the selected documents in this Structure's domain.
    pub fn module_where(
        &self,
        id: impl Into<String>,
        keep: impl Fn(&str) -> bool,
    ) -> Option<LanguageModule> {
        let (judgment, selection) = self.realization.as_ref()?;
        let selection = selection.clone().only(keep);
        let mut judgment = judgment.clone();
        judgment.values.retain(|key, _| selection.documents().contains_key(key));
        Some(LanguageModule::from_feature_judgment(id, judgment, selection))
    }

    pub(crate) fn with_featstruct(&self, value: FeatStruct) -> Self {
        let mut result = self.clone();
        result.featstruct = Some(value);
        result
    }
}
